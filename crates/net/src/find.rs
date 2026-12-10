//! Finding the rooms near: a host's beacons, and asking every address on each
//! local network whether a room is there.
//!
//! Beacons are quick but do not always get through: a phone's hotspot may drop
//! broadcasts, and a computer's firewall may stop them coming in. Asking each
//! address in turn (a TCP connection to `GAME_PORT`) gets through wherever
//! joining would, so the list is complete within a few seconds either way.

use crate::wire::{self, Info};
use crate::{addrs, BEACON_PORT, GAME_PORT};
use std::net::{Ipv4Addr, SocketAddr, TcpStream, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

/// A room heard of more recently than this is listed.
const FRESH: Duration = Duration::from_secs(12);
/// How long to wait for an address to answer when asking in turn.
const KNOCK: Duration = Duration::from_millis(350);
const WORKERS: usize = 48;

#[derive(Clone, Debug)]
pub struct Found {
    pub addr: SocketAddr,
    pub info: Info,
    pub seen: Instant,
}

pub struct Finder {
    found: Arc<Mutex<Vec<Found>>>,
    stop: Arc<AtomicBool>,
    scans: Arc<Mutex<u32>>,
}

fn upsert(found: &Mutex<Vec<Found>>, addr: SocketAddr, info: Info) {
    let mut f = found.lock().unwrap();
    // Two addresses of one host (a beacon on Wi-Fi and the loopback): keep both;
    // the screen shows each.
    match f.iter_mut().find(|r| r.addr == addr) {
        Some(r) => {
            r.info = info;
            r.seen = Instant::now();
        }
        None => f.push(Found { addr, info, seen: Instant::now() }),
    }
}

/// Asks `addr` whether a room is there.
pub fn probe(addr: SocketAddr, wait: Duration) -> Option<Info> {
    let mut s = TcpStream::connect_timeout(&addr, wait).ok()?;
    let _ = s.set_read_timeout(Some(Duration::from_millis(900)));
    let _ = s.set_write_timeout(Some(Duration::from_millis(900)));
    wire::write_msg(&mut s, wire::PROBE, b"{}").ok()?;
    match wire::read_msg(&mut s).ok()? {
        (wire::INFO, body) => wire::parse(&body).ok(),
        _ => None,
    }
}

impl Finder {
    /// Listens for beacons and asks every local address in turn.
    pub fn start() -> Finder {
        Self::start_with(true)
    }

    /// `hear`: also listen for beacons (tests leave it off: listening on a port
    /// makes Windows ask about its firewall).
    pub fn start_with(hear_beacons: bool) -> Finder {
        let found = Arc::new(Mutex::new(Vec::new()));
        let stop = Arc::new(AtomicBool::new(false));
        let scans = Arc::new(Mutex::new(0));
        if hear_beacons {
            let (found, stop) = (found.clone(), stop.clone());
            let _ = thread::Builder::new().name("coop-hear".into()).spawn(move || hear(found, stop));
        }
        {
            let (found, stop, scans) = (found.clone(), stop.clone(), scans.clone());
            let _ = thread::Builder::new().name("coop-scan".into()).spawn(move || {
                while !stop.load(Ordering::SeqCst) {
                    scan(&found, &stop);
                    *scans.lock().unwrap() += 1;
                    for _ in 0..60 {
                        if stop.load(Ordering::SeqCst) {
                            return;
                        }
                        thread::sleep(Duration::from_millis(100));
                    }
                }
            });
        }
        Finder { found, stop, scans }
    }

    /// The rooms heard of lately, nearest first (the loopback last).
    pub fn rooms(&self) -> Vec<Found> {
        let mut f: Vec<Found> = self.found.lock().unwrap().iter().filter(|r| r.seen.elapsed() < FRESH).cloned().collect();
        f.sort_by_key(|r| (r.addr.ip().is_loopback(), r.addr));
        f
    }

    /// How many times every local address has been asked.
    pub fn scans(&self) -> u32 {
        *self.scans.lock().unwrap()
    }
}

impl Drop for Finder {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
    }
}

fn hear(found: Arc<Mutex<Vec<Found>>>, stop: Arc<AtomicBool>) {
    let Ok(sock) = UdpSocket::bind(("0.0.0.0", BEACON_PORT)) else { return };
    let _ = sock.set_read_timeout(Some(Duration::from_millis(400)));
    let mut buf = [0u8; 2048];
    while !stop.load(Ordering::SeqCst) {
        if let Ok((n, from)) = sock.recv_from(&mut buf) {
            if let Some(body) = buf[..n].strip_prefix(wire::BEACON_MAGIC) {
                if let Ok(info) = wire::parse::<Info>(body) {
                    let addr = SocketAddr::new(from.ip(), info.port);
                    upsert(&found, addr, info);
                }
            }
        }
    }
}

fn scan(found: &Arc<Mutex<Vec<Found>>>, stop: &Arc<AtomicBool>) {
    let queue: Arc<Mutex<Vec<Ipv4Addr>>> = Arc::new(Mutex::new(addrs::scan_targets()));
    let workers: Vec<_> = (0..WORKERS)
        .filter_map(|_| {
            let (queue, found, stop) = (queue.clone(), found.clone(), stop.clone());
            thread::Builder::new()
                .name("coop-knock".into())
                .spawn(move || loop {
                    if stop.load(Ordering::SeqCst) {
                        return;
                    }
                    let Some(ip) = queue.lock().unwrap().pop() else { return };
                    let addr = SocketAddr::from((ip, GAME_PORT));
                    if let Some(info) = probe(addr, KNOCK) {
                        upsert(&found, addr, info);
                    }
                })
                .ok()
        })
        .collect();
    for w in workers {
        let _ = w.join();
    }
}
