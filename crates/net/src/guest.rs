//! A guest's side: joined to a host, sending what is pressed, drawing the world
//! the host sends, from the guest's own place in it.

use crate::wire::{self, Bye, Hello, InputMsg, Refused, Roster, Rooms, Shared};
use crate::{build_id, input, NET_VERSION};
use sim::survival::{SimInput, TickOutput, WorldSim};
use std::io;
use std::net::{Shutdown, SocketAddr, TcpStream};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::Duration;

/// No frame for this long: the host is gone.
const HOST_QUIET: Duration = Duration::from_secs(10);
/// Input is sent at least this often, so the host knows the guest is there.
const KEEPALIVE: Duration = Duration::from_millis(500);

enum Incoming {
    Frame(Box<Shared>, TickOutput),
    Rooms(Rooms),
    Bye(Bye),
    Lost(String),
}

#[derive(Default)]
struct Slot {
    acc: SimInput,
    facing: Option<f32>,
    dirty: bool,
    leave: bool,
}

/// What `Guest::poll` brought in.
#[derive(Default)]
pub struct Polled {
    /// A new frame replaced the world.
    pub frame: bool,
    /// The shots and blasts since the last poll, everyone's.
    pub fx: TickOutput,
    /// This guest's own footsteps, doors and hits since the last poll.
    pub mine: TickOutput,
    /// The game is over for this guest: why (Chinese, English).
    pub ended: Option<(String, String)>,
}

pub struct Guest {
    pub id: u8,
    pub host: String,
    pub addr: SocketAddr,
    /// The host's clock, as of the last frame.
    pub paused: bool,
    pub speed: f32,
    pub roster: Roster,
    pub frames: u64,
    inbox: Mutex<Receiver<Incoming>>,
    slot: Arc<(Mutex<Slot>, Condvar)>,
    stream: TcpStream,
    ended: bool,
}

/// Why a join failed: (Chinese, English).
pub type JoinError = (String, String);

impl Guest {
    /// Joins the host at `addr` as `name`. Returns the guest and the world, seen
    /// from the guest's place in it. Blocks for up to about twenty seconds.
    pub fn join(addr: SocketAddr, name: &str) -> Result<(Guest, WorldSim), JoinError> {
        let fail = |zh: String, en: String| (zh, en);
        let mut stream = TcpStream::connect_timeout(&addr, Duration::from_secs(4))
            .map_err(|e| fail(format!("连不上 {addr}：{e}"), format!("Cannot reach {addr}: {e}")))?;
        let _ = stream.set_nodelay(true);
        let _ = stream.set_read_timeout(Some(Duration::from_secs(20)));
        let _ = stream.set_write_timeout(Some(Duration::from_secs(10)));
        let hello = Hello { net: NET_VERSION, build: build_id().into(), name: name.into() };
        wire::write_msg(&mut stream, wire::HELLO, &wire::json(&hello)).map_err(|e| fail(format!("连接断了：{e}"), format!("Lost the connection: {e}")))?;
        let (kind, body) = wire::read_msg(&mut stream).map_err(|e| fail(format!("房主没有回应：{e}"), format!("The host did not answer: {e}")))?;
        let (welcome, mut world) = match kind {
            wire::WELCOME => wire::split_welcome(&body).map_err(|e| fail(format!("收到的世界读不了：{e}"), format!("Could not read the world: {e}")))?,
            wire::REFUSED => {
                let r: Refused = wire::parse(&body).unwrap_or(Refused { why_zh: "房主拒绝了。".into(), why_en: "Refused.".into() });
                return Err((r.why_zh, r.why_en));
            }
            _ => return Err(fail("对方不是东北的房间。".into(), "That is not a Northeast room.".into())),
        };
        if !world.view_as(welcome.id) {
            return Err(fail("房主的世界里没有你的位置。".into(), "No place for you in the host's world.".into()));
        }
        let _ = stream.set_read_timeout(Some(HOST_QUIET));
        let (tx, inbox) = mpsc::channel();
        let r = stream.try_clone().map_err(|e| fail(format!("{e}"), format!("{e}")))?;
        let w = stream.try_clone().map_err(|e| fail(format!("{e}"), format!("{e}")))?;
        thread::Builder::new()
            .name("coop-from-host".into())
            .spawn(move || {
                let mut r = r;
                loop {
                    let m = match wire::read_msg(&mut r) {
                        Ok((wire::FRAME, body)) => match wire::split_frame(&body) {
                            Ok((shared, mine)) => Incoming::Frame(Box::new(shared), mine),
                            Err(e) => Incoming::Lost(format!("{e}")),
                        },
                        Ok((wire::ROOMS, body)) => match wire::parse::<Rooms>(&body) {
                            Ok(rooms) => Incoming::Rooms(rooms),
                            Err(e) => Incoming::Lost(format!("{e}")),
                        },
                        Ok((wire::BYE, body)) => Incoming::Bye(wire::parse(&body).unwrap_or(Bye { why_zh: "房主关闭了房间。".into(), why_en: "The host closed the room.".into() })),
                        Ok(_) => continue,
                        Err(e) => Incoming::Lost(format!("{e}")),
                    };
                    let last = matches!(m, Incoming::Bye(_) | Incoming::Lost(_));
                    if tx.send(m).is_err() || last {
                        return;
                    }
                }
            })
            .map_err(|e| fail(format!("{e}"), format!("{e}")))?;
        let slot: Arc<(Mutex<Slot>, Condvar)> = Arc::new((Mutex::new(Slot::default()), Condvar::new()));
        {
            let slot = slot.clone();
            thread::Builder::new()
                .name("coop-to-host".into())
                .spawn(move || send_loop(w, slot))
                .map_err(|e| fail(format!("{e}"), format!("{e}")))?;
        }
        let guest = Guest {
            id: welcome.id,
            host: welcome.host,
            addr,
            paused: false,
            speed: 1.0,
            roster: Vec::new(),
            frames: 0,
            inbox: Mutex::new(inbox),
            slot,
            stream,
            ended: false,
        };
        Ok((guest, world))
    }

    /// What is pressed this frame (sent soon; presses are kept until sent).
    pub fn send(&self, input: &SimInput, facing: Option<f32>) {
        let (m, cv) = &*self.slot;
        let mut s = m.lock().unwrap();
        input::merge(&mut s.acc, input);
        s.facing = facing;
        s.dirty = true;
        cv.notify_one();
    }

    /// Takes in what the host sent: changed rooms, and the newest frame, which
    /// replaces `sim` (seen from this guest's place).
    pub fn poll(&mut self, sim: &mut WorldSim) -> Polled {
        let mut p = Polled::default();
        let mut newest: Option<Box<Shared>> = None;
        loop {
            match self.inbox.get_mut().unwrap().try_recv() {
                Ok(Incoming::Rooms(rooms)) => {
                    for (i, live) in rooms {
                        if let Some(r) = sim.interiors.get_mut(i) {
                            r.set_live(live);
                        }
                    }
                }
                Ok(Incoming::Frame(shared, mine)) => {
                    if let Some(old) = newest.take() {
                        add_fx(&mut p.fx, &old.fx);
                    }
                    p.mine.footstep |= mine.footstep;
                    p.mine.door_action |= mine.door_action;
                    p.mine.player_hit |= mine.player_hit;
                    newest = Some(shared);
                }
                Ok(Incoming::Bye(b)) => {
                    p.ended = Some((b.why_zh, b.why_en));
                    break;
                }
                Ok(Incoming::Lost(why)) => {
                    p.ended = Some((format!("和房主断开了（{why}）。"), format!("Lost the host ({why}).")));
                    break;
                }
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    if !self.ended {
                        p.ended = Some(("和房主断开了。".into(), "Lost the host.".into()));
                    }
                    break;
                }
            }
        }
        if let Some(shared) = newest {
            let shared = *shared;
            add_fx(&mut p.fx, &shared.fx);
            self.paused = shared.paused;
            self.speed = shared.speed;
            self.roster = shared.roster;
            self.frames += 1;
            let mut world = shared.world;
            world.interiors = std::mem::take(&mut sim.interiors);
            // What is past the walls is worked out here from the map, not sent.
            world.beyond = std::mem::take(&mut sim.beyond);
            if !shared.tracks {
                world.tracks = std::mem::take(&mut sim.tracks);
            }
            if world.view_as(self.id) {
                *sim = world;
                p.frame = true;
            } else {
                sim.interiors = world.interiors;
                p.ended = Some(("房主的世界里没有你的位置了。".into(), "No place for you in the host's world.".into()));
            }
        }
        if p.ended.is_some() {
            self.ended = true;
        }
        p
    }

    /// Says goodbye to the host.
    pub fn leave(&mut self) {
        let (m, cv) = &*self.slot;
        m.lock().unwrap().leave = true;
        cv.notify_one();
    }
}

impl Drop for Guest {
    fn drop(&mut self) {
        self.leave();
        let _ = self.stream.shutdown(Shutdown::Read);
    }
}

fn add_fx(into: &mut TickOutput, fx: &TickOutput) {
    into.tracers.extend(fx.tracers.iter().cloned());
    into.explosions.extend(fx.explosions.iter().cloned());
    into.breaks.extend(fx.breaks.iter().cloned());
    into.impacts.extend(fx.impacts.iter().cloned());
    into.mortar_whistle |= fx.mortar_whistle;
    into.shout_stoy |= fx.shout_stoy;
    into.door_breach_thud |= fx.door_breach_thud;
    into.glass_break |= fx.glass_break;
    into.tank_cannon |= fx.tank_cannon;
    into.slab_collapse |= fx.slab_collapse;
}

fn send_loop(mut stream: TcpStream, slot: Arc<(Mutex<Slot>, Condvar)>) {
    let (m, cv) = &*slot;
    loop {
        let (msg, leave) = {
            let mut s = m.lock().unwrap();
            if !s.dirty && !s.leave {
                s = cv.wait_timeout(s, KEEPALIVE).unwrap().0;
            }
            let msg = InputMsg { input: s.acc.clone(), facing: s.facing };
            s.acc = input::held(&s.acc);
            s.dirty = false;
            (msg, s.leave)
        };
        if leave {
            let _ = wire::write_msg(&mut stream, wire::LEAVE, b"{}");
            let _ = stream.shutdown(Shutdown::Write);
            return;
        }
        if wire::write_msg(&mut stream, wire::INPUT, &wire::json(&msg)).is_err() {
            return;
        }
    }
}

/// Reads the world as one message body for tests (a frame's shared part).
pub fn read_shared(body: &[u8]) -> io::Result<Shared> {
    Ok(wire::split_frame(body)?.0)
}
