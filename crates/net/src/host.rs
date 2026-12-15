//! The host's side: the room. The world is the host's `WorldSim`; this takes
//! players in and out of it, hands their input to the step, and sends the world
//! back out.
//!
//! The game calls, each frame: `poll` (who came, who went, what they pressed),
//! `feed` before its first step of the frame and `calm` before the others,
//! `collect` with each step's output, then `send_frame` (it sends twenty times a
//! second, whatever the frame rate).
//!
//! Each guest has a reader thread and a writer thread. The writer sends messages
//! that must arrive (the welcome, changed rooms, goodbye) in order, and of the
//! frames only the newest: a guest that falls behind skips frames rather than
//! falling further behind.

use crate::wire::{self, Bye, Hello, Info, InputMsg, Refused, Roster, SharedOut, Welcome};
use crate::{addrs, builds_agree, build_id, input, BEACON_PORT, FRAMES_PER_SECOND, GAME_PORT, NET_VERSION};
use sim::interior::Interior;
use sim::survival::{SimInput, TickOutput, WorldSim, MAX_MATES};
use sim::walk::Ground;
use std::collections::VecDeque;
use std::hash::{Hash, Hasher};
use std::io;
use std::net::{Shutdown, SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::{Duration, Instant};

/// A guest that says nothing for this long has gone (a phone put away, a
/// dropped Wi-Fi); their place is kept for when they come back.
const QUIET_LIMIT: Duration = Duration::from_secs(15);
/// Footprints go out with every this many frames.
const TRACKS_EVERY: u64 = 10;

#[derive(Clone, Debug, PartialEq)]
pub enum HostEvent {
    Joined { id: u8, name: String },
    Left { id: u8, name: String },
    Refused { name: String, why_zh: String },
}

#[derive(Default)]
struct OutState {
    reliable: VecDeque<(u8, Vec<u8>)>,
    frame: Option<(Arc<Vec<u8>>, TickOutput)>,
    closed: bool,
    /// The writer has stopped: everything before the close is sent.
    finished: bool,
}

struct Outbox {
    state: Mutex<OutState>,
    cv: Condvar,
}

impl Outbox {
    fn new() -> Arc<Self> {
        Arc::new(Self { state: Mutex::new(OutState::default()), cv: Condvar::new() })
    }

    fn push(&self, kind: u8, body: Vec<u8>) {
        self.state.lock().unwrap().reliable.push_back((kind, body));
        self.cv.notify_one();
    }

    /// The newest frame replaces one not sent yet; that one's footsteps and hits
    /// are kept.
    fn frame(&self, shared: Arc<Vec<u8>>, mut mine: TickOutput) {
        let mut st = self.state.lock().unwrap();
        if let Some((_, old)) = st.frame.take() {
            mine.footstep |= old.footstep;
            mine.door_action |= old.door_action;
            mine.player_hit |= old.player_hit;
        }
        st.frame = Some((shared, mine));
        drop(st);
        self.cv.notify_one();
    }

    fn close(&self) {
        self.state.lock().unwrap().closed = true;
        self.cv.notify_one();
    }

    fn is_closed(&self) -> bool {
        self.state.lock().unwrap().closed
    }

    fn finish(&self) {
        let mut st = self.state.lock().unwrap();
        st.closed = true;
        st.finished = true;
    }

    fn is_finished(&self) -> bool {
        self.state.lock().unwrap().finished
    }
}

enum Next {
    Reliable(u8, Vec<u8>),
    Frame(Arc<Vec<u8>>, TickOutput),
}

fn writer(mut stream: TcpStream, out: Arc<Outbox>) {
    loop {
        let next = {
            let mut st = out.state.lock().unwrap();
            loop {
                if let Some((k, b)) = st.reliable.pop_front() {
                    break Next::Reliable(k, b);
                }
                if st.closed {
                    drop(st);
                    let _ = stream.shutdown(Shutdown::Write);
                    out.finish();
                    return;
                }
                if let Some((shared, mine)) = st.frame.take() {
                    break Next::Frame(shared, mine);
                }
                st = out.cv.wait(st).unwrap();
            }
        };
        let sent = match next {
            Next::Reliable(k, b) => wire::write_msg(&mut stream, k, &b),
            Next::Frame(shared, mine) => wire::write_msg(&mut stream, wire::FRAME, &wire::frame_body(&shared, &mine)),
        };
        if sent.is_err() {
            out.finish();
            return;
        }
    }
}

fn reader(mut stream: TcpStream, tx: Sender<(u8, Vec<u8>)>) {
    while let Ok(m) = wire::read_msg(&mut stream) {
        if tx.send(m).is_err() {
            return;
        }
    }
}

struct Conn {
    id: u8,
    name: String,
    addr: SocketAddr,
    inbox: Mutex<Receiver<(u8, Vec<u8>)>>,
    out: Arc<Outbox>,
    stream: TcpStream,
    acc: SimInput,
    facing: Option<f32>,
    rooms_sent: Vec<u64>,
}

pub struct Host {
    pub name: String,
    port: u16,
    stop: Arc<AtomicBool>,
    info: Arc<Mutex<Info>>,
    hellos: Mutex<Receiver<(TcpStream, SocketAddr, Hello)>>,
    conns: Vec<Conn>,
    tick: u64,
    last_frame: Option<Instant>,
    fx: TickOutput,
    closed: bool,
}

/// A room's live part, as compared between frames: the temperature to a tenth
/// of a degree and the stove to five seconds, so a room is not sent again every
/// frame for cooling a little.
fn room_key(intr: &Interior) -> u64 {
    let mut l = intr.live();
    l.room_temp_c = (l.room_temp_c * 10.0).round() / 10.0;
    l.stove_fuel_s = (l.stove_fuel_s / 5.0).round() * 5.0;
    l.breach_alert = (l.breach_alert * 10.0).round() / 10.0;
    let mut h = std::hash::DefaultHasher::new();
    wire::json(&l).hash(&mut h);
    h.finish()
}

fn room_keys(sim: &WorldSim) -> Vec<u64> {
    sim.interiors.iter().map(room_key).collect()
}

impl Host {
    /// Opens a room on `GAME_PORT`, on every local network.
    pub fn open(name: &str) -> io::Result<Host> {
        Self::open_on(name, SocketAddr::from(([0, 0, 0, 0], GAME_PORT)), true)
    }

    /// Opens a room at `at` (tests: 127.0.0.1, port 0 for any free one), saying
    /// so on the local networks if `beacons`.
    pub fn open_on(name: &str, at: SocketAddr, beacons: bool) -> io::Result<Host> {
        let listener = TcpListener::bind(at)?;
        listener.set_nonblocking(true)?;
        let port = listener.local_addr()?.port();
        let stop = Arc::new(AtomicBool::new(false));
        let info = Arc::new(Mutex::new(Info {
            net: NET_VERSION,
            build: build_id().into(),
            host: name.into(),
            players: 1,
            max: 1 + MAX_MATES as u8,
            port,
        }));
        let (tx, hellos) = mpsc::channel();
        {
            let stop = stop.clone();
            let info = info.clone();
            thread::Builder::new().name("coop-listen".into()).spawn(move || listen(listener, stop, info, tx))?;
        }
        if beacons {
            let stop = stop.clone();
            let info = info.clone();
            thread::Builder::new().name("coop-beacon".into()).spawn(move || beacon(stop, info))?;
        }
        Ok(Host { name: name.into(), port, stop, info, hellos: Mutex::new(hellos), conns: Vec::new(), tick: 0, last_frame: None, fx: TickOutput::default(), closed: false })
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    /// Players in the game, the host counted.
    pub fn players(&self) -> usize {
        1 + self.conns.len()
    }

    /// Who is playing: the host first (id 0), then the guests.
    pub fn roster(&self) -> Roster {
        let mut r = vec![(0u8, self.name.clone())];
        r.extend(self.conns.iter().map(|c| (c.id, c.name.clone())));
        r
    }

    /// Where each guest is connected from.
    pub fn guests(&self) -> Vec<(u8, String, SocketAddr)> {
        self.conns.iter().map(|c| (c.id, c.name.clone(), c.addr)).collect()
    }

    /// Takes in who asked to join, and what the guests pressed; lets go of those
    /// who left or went quiet.
    pub fn poll(&mut self, sim: &mut WorldSim, ground: &Ground) -> Vec<HostEvent> {
        let mut ev = Vec::new();
        let hellos: Vec<_> = self.hellos.get_mut().unwrap().try_iter().collect();
        for (stream, addr, hello) in hellos {
            self.take_in(stream, addr, hello, sim, ground, &mut ev);
        }
        let mut gone = Vec::new();
        for (ci, c) in self.conns.iter_mut().enumerate() {
            loop {
                match c.inbox.get_mut().unwrap().try_recv() {
                    Ok((wire::INPUT, body)) => {
                        if let Ok(m) = wire::parse::<InputMsg>(&body) {
                            input::merge(&mut c.acc, &m.input);
                            c.facing = m.facing;
                        }
                    }
                    Ok((wire::LEAVE, _)) | Err(TryRecvError::Disconnected) => {
                        gone.push(ci);
                        break;
                    }
                    Ok(_) => {}
                    Err(TryRecvError::Empty) => break,
                }
            }
            if c.out.is_closed() && gone.last() != Some(&ci) {
                gone.push(ci);
            }
        }
        for ci in gone.into_iter().rev() {
            let c = self.conns.remove(ci);
            c.out.close();
            let _ = c.stream.shutdown(Shutdown::Read);
            sim.mate_left(c.id);
            ev.push(HostEvent::Left { id: c.id, name: c.name });
        }
        self.info.lock().unwrap().players = self.players() as u8;
        ev
    }

    fn take_in(&mut self, mut stream: TcpStream, addr: SocketAddr, hello: Hello, sim: &mut WorldSim, ground: &Ground, ev: &mut Vec<HostEvent>) {
        let mut name: String = hello.name.trim().chars().take(12).collect();
        if name.is_empty() {
            name = "队友".into();
        }
        let mut refuse = |zh: String, en: String, ev: &mut Vec<HostEvent>| {
            let _ = wire::write_msg(&mut stream, wire::REFUSED, &wire::json(&Refused { why_zh: zh.clone(), why_en: en }));
            ev.push(HostEvent::Refused { name: name.clone(), why_zh: zh });
        };
        if hello.net != NET_VERSION || !builds_agree(build_id(), &hello.build) {
            let short = |b: &str| b.chars().take(7).collect::<String>();
            refuse(
                format!("版本不同：房主是 {}，你是 {}。两边装同一次发布的版本再连。", short(build_id()), short(&hello.build)),
                format!("Different builds: the host has {}, you have {}.", short(build_id()), short(&hello.build)),
                ev,
            );
            return;
        }
        if self.closed || sim.dead {
            refuse("这一局已经结束了。".into(), "This game is over.".into(), ev);
            return;
        }
        // The same player again (their connection dropped and they came back
        // before it timed out): the old connection goes.
        if let Some(ci) = self.conns.iter().position(|c| c.name == name) {
            let c = self.conns.remove(ci);
            c.out.close();
            let _ = c.stream.shutdown(Shutdown::Both);
            sim.mate_left(c.id);
        }
        let Some(id) = sim.add_mate(&name, ground) else {
            refuse(
                format!("房间满了（最多 {} 人）。", 1 + MAX_MATES),
                format!("The room is full ({} players at most).", 1 + MAX_MATES),
                ev,
            );
            return;
        };
        let save = match sim::save::to_bytes(sim) {
            Ok(s) => s,
            Err(e) => {
                sim.mate_left(id);
                refuse(format!("房主存不下这一局：{e}"), e, ev);
                return;
            }
        };
        let _ = stream.set_nodelay(true);
        let _ = stream.set_read_timeout(Some(QUIET_LIMIT));
        let _ = stream.set_write_timeout(Some(Duration::from_secs(10)));
        let (Ok(r), Ok(w)) = (stream.try_clone(), stream.try_clone()) else {
            sim.mate_left(id);
            return;
        };
        let out = Outbox::new();
        out.push(wire::WELCOME, wire::welcome_body(&Welcome { id, host: self.name.clone() }, &save));
        let (tx, inbox) = mpsc::channel();
        {
            let out = out.clone();
            let _ = thread::Builder::new().name(format!("coop-to-{id}")).spawn(move || writer(w, out));
        }
        let _ = thread::Builder::new().name(format!("coop-from-{id}")).spawn(move || reader(r, tx));
        self.conns.push(Conn { id, name: name.clone(), addr, inbox: Mutex::new(inbox), out, stream, acc: SimInput::default(), facing: None, rooms_sent: room_keys(sim) });
        ev.push(HostEvent::Joined { id, name });
    }

    /// Before the first step of a frame: each guest's input, presses and all.
    pub fn feed(&mut self, sim: &mut WorldSim) {
        for c in &mut self.conns {
            if let Some(m) = sim.mate_mut(c.id) {
                m.input = c.acc.clone();
                if let Some(f) = c.facing {
                    if m.input.wish_move.len() < 0.05 && !m.seat.dead {
                        m.seat.facing = f;
                    }
                }
            }
            c.acc = input::held(&c.acc);
        }
    }

    /// Before each later step of the frame: only what the guests hold.
    pub fn calm(sim: &mut WorldSim) {
        for m in &mut sim.mates {
            m.input = input::held(&m.input);
        }
    }

    /// Each step's shots and blasts, for the next frame.
    pub fn collect(&mut self, fx: &TickOutput) {
        self.fx.tracers.extend(fx.tracers.iter().cloned());
        self.fx.explosions.extend(fx.explosions.iter().cloned());
        self.fx.breaks.extend(fx.breaks.iter().cloned());
        self.fx.impacts.extend(fx.impacts.iter().cloned());
        self.fx.mortar_whistle |= fx.mortar_whistle;
        self.fx.shout_stoy |= fx.shout_stoy;
        self.fx.door_breach_thud |= fx.door_breach_thud;
        self.fx.glass_break |= fx.glass_break;
        self.fx.tank_cannon |= fx.tank_cannon;
        self.fx.slab_collapse |= fx.slab_collapse;
        self.fx.sms_arrived |= false;
    }

    /// Sends the world to every guest, if a frame is due (twenty a second) or
    /// `now` is set. True if one was sent.
    pub fn send_frame(&mut self, sim: &mut WorldSim, paused: bool, speed: f32, now: bool) -> bool {
        let t = Instant::now();
        let due = self.last_frame.is_none_or(|l| t.duration_since(l).as_secs_f64() >= 1.0 / FRAMES_PER_SECOND);
        if self.conns.is_empty() {
            self.fx = TickOutput::default();
            return false;
        }
        if !(due || now) {
            return false;
        }
        self.last_frame = Some(t);
        self.tick += 1;
        let roster = self.roster();
        let rooms = std::mem::take(&mut sim.interiors);
        let with_tracks = self.tick % TRACKS_EVERY == 0;
        let tracks = if with_tracks { Vec::new() } else { std::mem::take(&mut sim.tracks) };
        let shared = wire::json(&SharedOut { tick: self.tick, tracks: with_tracks, paused, speed, roster: &roster, fx: &self.fx, world: sim });
        sim.interiors = rooms;
        if !with_tracks {
            sim.tracks = tracks;
        }
        let shared = Arc::new(wire::gz(&shared));
        let keys = room_keys(sim);
        for c in &mut self.conns {
            let changed: wire::Rooms = keys
                .iter()
                .enumerate()
                .filter(|(i, k)| c.rooms_sent.get(*i) != Some(*k))
                .map(|(i, _)| (i, sim.interiors[i].live()))
                .collect();
            if !changed.is_empty() {
                c.out.push(wire::ROOMS, wire::json(&changed));
                c.rooms_sent.clone_from(&keys);
            }
            let mine = sim.mate_mut(c.id).map(|m| std::mem::take(&mut m.out)).unwrap_or_default();
            c.out.frame(shared.clone(), mine);
        }
        self.fx = TickOutput::default();
        true
    }

    /// Closes the room: the guests are told why, and their players leave the world.
    pub fn close(&mut self, sim: Option<&mut WorldSim>, why_zh: &str, why_en: &str) {
        if self.closed {
            return;
        }
        self.closed = true;
        self.stop.store(true, Ordering::SeqCst);
        let bye = wire::json(&Bye { why_zh: why_zh.into(), why_en: why_en.into() });
        for c in &self.conns {
            c.out.push(wire::BYE, bye.clone());
            c.out.close();
        }
        // Give the writers a moment to send it, so a guest hears why even when the
        // host's program ends right after (net_bot does).
        let until = Instant::now() + Duration::from_millis(1500);
        while Instant::now() < until && !self.conns.iter().all(|c| c.out.is_finished()) {
            thread::sleep(Duration::from_millis(10));
        }
        if let Some(sim) = sim {
            for c in &self.conns {
                sim.mate_left(c.id);
            }
        }
        self.conns.clear();
    }
}

impl Drop for Host {
    fn drop(&mut self) {
        self.close(None, "房主关闭了房间。", "The host closed the room.");
    }
}

fn listen(listener: TcpListener, stop: Arc<AtomicBool>, info: Arc<Mutex<Info>>, tx: Sender<(TcpStream, SocketAddr, Hello)>) {
    while !stop.load(Ordering::SeqCst) {
        match listener.accept() {
            Ok((stream, addr)) => {
                let info = info.clone();
                let tx = tx.clone();
                let _ = thread::Builder::new().name("coop-hello".into()).spawn(move || hello(stream, addr, info, tx));
            }
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => thread::sleep(Duration::from_millis(40)),
            Err(_) => thread::sleep(Duration::from_millis(200)),
        }
    }
}

/// A new connection's first message: a probe (someone looking for rooms) gets an
/// answer; a hello goes to the game to be taken in.
fn hello(mut stream: TcpStream, addr: SocketAddr, info: Arc<Mutex<Info>>, tx: Sender<(TcpStream, SocketAddr, Hello)>) {
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));
    match wire::read_msg(&mut stream) {
        Ok((wire::PROBE, _)) => {
            let i = info.lock().unwrap().clone();
            let _ = wire::write_msg(&mut stream, wire::INFO, &wire::json(&i));
        }
        Ok((wire::HELLO, body)) => {
            if let Ok(h) = wire::parse::<Hello>(&body) {
                let _ = tx.send((stream, addr, h));
            }
        }
        _ => {}
    }
}

/// Once a second, on every local network: "a room is here".
fn beacon(stop: Arc<AtomicBool>, info: Arc<Mutex<Info>>) {
    let Ok(sock) = UdpSocket::bind(("0.0.0.0", 0)) else { return };
    let _ = sock.set_broadcast(true);
    while !stop.load(Ordering::SeqCst) {
        let mut msg = wire::BEACON_MAGIC.to_vec();
        msg.extend_from_slice(&wire::json(&*info.lock().unwrap()));
        for to in addrs::broadcast_targets() {
            let _ = sock.send_to(&msg, (to, BEACON_PORT));
        }
        for _ in 0..10 {
            if stop.load(Ordering::SeqCst) {
                return;
            }
            thread::sleep(Duration::from_millis(100));
        }
    }
}
