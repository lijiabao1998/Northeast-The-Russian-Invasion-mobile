//! A player with no screen, to play against the real game on another device.
//!
//!   net_bot host [seconds]           open a room here and keep the world running;
//!                                    ends 0 once a guest joined and walked 3 m
//!   net_bot join <ip[:port]> [secs]  join a room and walk in circles; ends 0 once
//!                                    it walked 3 m in the host's world
//!   net_bot find [seconds]           list the rooms on the local networks
//!
//! Every line it prints starts with NEBOT. NORTHEAST_NAME sets its name.
use net::find::Finder;
use net::guest::Guest;
use net::host::{Host, HostEvent};
use sim::forces::Forces;
use sim::geom::P2;
use sim::survival::{SimInput, WorldSim};
use sim::walk::Ground;
use std::time::{Duration, Instant};

const STEP: f32 = 1.0 / 30.0;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let name = std::env::var("NORTHEAST_NAME").unwrap_or_else(|_| "机器人".into());
    let secs = |i: usize, d: u64| args.get(i).and_then(|s| s.parse::<u64>().ok()).unwrap_or(d);
    let ok = match args.first().map(String::as_str) {
        Some("host") => host(&name, secs(1, 600)),
        Some("join") => match args.get(1).and_then(|a| parse(a)) {
            Some(addr) => join(addr, &name, secs(2, 120)),
            None => {
                eprintln!("net_bot join <ip[:port]> [seconds]");
                false
            }
        },
        Some("find") => find(secs(1, 15)),
        _ => {
            eprintln!("net_bot host [seconds] | join <ip[:port]> [seconds] | find [seconds]");
            false
        }
    };
    std::process::exit(if ok { 0 } else { 1 });
}

fn parse(s: &str) -> Option<std::net::SocketAddr> {
    s.parse().ok().or_else(|| s.parse::<std::net::Ipv4Addr>().ok().map(|ip| std::net::SocketAddr::from((ip, net::GAME_PORT))))
}

fn world() -> (sim::city::City, Ground, Forces) {
    let (city, _) = sim::load_heihe().expect("Heihe data");
    let forces = Forces::from_json(&std::fs::read_to_string(sim::data_dir().join("russia/forces.json")).expect("forces.json")).expect("forces");
    let ground = Ground::new_with_interiors(&city, &sim::interior::build_interiors(&city));
    (city, ground, forces)
}

fn host(name: &str, secs: u64) -> bool {
    let (city, ground, forces) = world();
    let mut sim = WorldSim::new(&city);
    // NEBOT_LOCAL=1: this machine only (no beacons, no firewall question).
    let opened = if std::env::var("NEBOT_LOCAL").is_ok() {
        Host::open_on(name, std::net::SocketAddr::from(([127, 0, 0, 1], net::GAME_PORT)), false)
    } else {
        Host::open(name)
    };
    let mut host = match opened {
        Ok(h) => h,
        Err(e) => {
            println!("NEBOT host failed why={e}");
            return false;
        }
    };
    println!("NEBOT hosting name={name} addrs={} port={}", net::addrs::shown(), host.port());
    let still = SimInput { clock_running: true, ..Default::default() };
    let start = Instant::now();
    let mut joined: Vec<(u8, P2)> = Vec::new();
    let mut walked = false;
    let mut next = Instant::now();
    let mut said = Instant::now();
    while start.elapsed() < Duration::from_secs(secs) {
        for e in host.poll(&mut sim, &ground) {
            match e {
                HostEvent::Joined { id, name } => {
                    let at = sim.mates.iter().find(|m| m.id == id).map(|m| m.seat.at).unwrap_or_default();
                    println!("NEBOT joined id={id} name={name} at={:.1},{:.1}", at.x, at.y);
                    joined.retain(|j| j.0 != id);
                    joined.push((id, at));
                }
                HostEvent::Left { id, name } => println!("NEBOT left id={id} name={name}"),
                HostEvent::Refused { name, why_zh } => println!("NEBOT refused name={name} why={why_zh}"),
            }
        }
        host.feed(&mut sim);
        let out = sim.tick(&city, &ground, &forces, &still, STEP);
        host.collect(&out);
        host.send_frame(&mut sim, false, 1.0, false);
        for (id, from) in &joined {
            if let Some(m) = sim.mates.iter().find(|m| m.id == *id) {
                let d = m.seat.at.dist(*from);
                if d > 3.0 && !walked {
                    walked = true;
                    println!("NEBOT walked id={id} m={d:.1}");
                }
            }
        }
        if said.elapsed() > Duration::from_secs(5) {
            said = Instant::now();
            let who: Vec<String> = sim.mates.iter().filter(|m| m.present).map(|m| format!("{}@{:.1},{:.1}", m.name, m.seat.at.x, m.seat.at.y)).collect();
            println!("NEBOT state hour={:.3} players={} mates=[{}]", sim.hour, host.players(), who.join(" "));
        }
        if walked && std::env::var("NEBOT_STAY").is_err() {
            // Stay a little so the guest sees the world go on, then close the room.
            let until = Instant::now() + Duration::from_secs(3);
            while Instant::now() < until {
                host.poll(&mut sim, &ground);
                host.feed(&mut sim);
                let out = sim.tick(&city, &ground, &forces, &still, STEP);
                host.collect(&out);
                host.send_frame(&mut sim, false, 1.0, false);
                std::thread::sleep(Duration::from_millis(33));
            }
            host.close(Some(&mut sim), "机器人房主结束了测试。", "The bot host ended the test.");
            println!("NEBOT done");
            return true;
        }
        next += Duration::from_secs_f32(STEP);
        let now = Instant::now();
        if next > now {
            std::thread::sleep(next - now);
        } else {
            next = now;
        }
    }
    println!("NEBOT timeout joined={} walked={walked}", joined.len());
    walked
}

fn join(addr: std::net::SocketAddr, name: &str, secs: u64) -> bool {
    println!("NEBOT joining addr={addr}");
    let (mut guest, mut sim) = match Guest::join(addr, name) {
        Ok(j) => j,
        Err((zh, en)) => {
            println!("NEBOT join failed why={en} zh={zh}");
            return false;
        }
    };
    let from = sim.player_at;
    println!("NEBOT joined id={} host={} at={:.1},{:.1} rooms={}", guest.id, guest.host, from.x, from.y, sim.interiors.len());
    let start = Instant::now();
    let mut walked = false;
    let t0 = sim.sim_time;
    while start.elapsed() < Duration::from_secs(secs) {
        // A new way every four seconds of the host's world (`sim_time`, seconds of
        // play; the hour runs 15 times faster), not this machine's: a host on the
        // emulator draws a frame a second and its world runs at a tenth of the
        // speed, so turning by the wall clock walks on the spot.
        let t = sim.sim_time - t0;
        let a = (t / 4.0).floor() as f32 * 1.3;
        guest.send(&SimInput { wish_move: P2::new(a.cos(), a.sin()), clock_running: true, ..Default::default() }, None);
        let p = guest.poll(&mut sim);
        if let Some((_, en)) = p.ended {
            println!("NEBOT ended why={en} frames={} walked={walked}", guest.frames);
            return walked;
        }
        let d = sim.player_at.dist(from);
        if d > 3.0 && !walked {
            walked = true;
            println!("NEBOT walked m={d:.1} frames={} roster={:?}", guest.frames, guest.roster);
            if std::env::var("NEBOT_STAY").is_err() {
                guest.leave();
                std::thread::sleep(Duration::from_millis(300));
                return true;
            }
        }
        std::thread::sleep(Duration::from_millis(33));
    }
    println!("NEBOT timeout frames={} walked={walked}", guest.frames);
    walked
}

fn find(secs: u64) -> bool {
    println!("NEBOT finding here={}", net::addrs::shown());
    let f = Finder::start();
    let start = Instant::now();
    let mut seen = 0;
    while start.elapsed() < Duration::from_secs(secs) {
        let rooms = f.rooms();
        if rooms.len() != seen {
            seen = rooms.len();
            for r in &rooms {
                println!("NEBOT room addr={} host={} players={}/{} build={}", r.addr, r.info.host, r.info.players, r.info.max, r.info.build);
            }
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    println!("NEBOT found={seen} scans={}", f.scans());
    seen > 0
}
