//! A host and guests on this machine, over real sockets.
use net::guest::Guest;
use net::host::{Host, HostEvent};
use net::wire::Info;
use sim::city::City;
use sim::forces::Forces;
use sim::geom::P2;
use sim::survival::{SimInput, TickOutput, WorldSim};
use sim::walk::Ground;
use std::net::SocketAddr;
use std::sync::OnceLock;
use std::thread;
use std::time::{Duration, Instant};

struct Heihe {
    city: City,
    ground: Ground,
    forces: Forces,
}

fn heihe() -> &'static Heihe {
    static H: OnceLock<Heihe> = OnceLock::new();
    H.get_or_init(|| {
        let (city, _) = sim::load_heihe().expect("Heihe data");
        let forces = Forces::from_json(&std::fs::read_to_string(sim::data_dir().join("russia/forces.json")).unwrap()).unwrap();
        let ground = Ground::new_with_interiors(&city, &WorldSim::new(&city).interiors);
        Heihe { city, ground, forces }
    })
}

fn local(port: u16) -> SocketAddr {
    SocketAddr::from(([127, 0, 0, 1], port))
}

/// The host's game loop for `seconds` of game time, at 30 steps a second, as
/// fast as it goes; each guest polled after each frame.
fn run(host: &mut Host, sim: &mut WorldSim, guests: &mut [(&mut Guest, &mut WorldSim)], seconds: f32, events: &mut Vec<HostEvent>) -> TickOutput {
    let h = heihe();
    let still = SimInput { clock_running: true, ..Default::default() };
    let mut fx_seen = TickOutput::default();
    for _ in 0..(seconds * 30.0) as usize {
        events.extend(host.poll(sim, &h.ground));
        host.feed(sim);
        let out = sim.tick(&h.city, &h.ground, &h.forces, &still, 1.0 / 30.0);
        host.collect(&out);
        host.send_frame(sim, false, 1.0, true);
        thread::sleep(Duration::from_millis(2));
        for (g, w) in guests.iter_mut() {
            let p = g.poll(w);
            fx_seen.tracers.extend(p.fx.tracers);
            fx_seen.footstep |= p.mine.footstep;
            assert!(p.ended.is_none(), "the guest lost the host: {:?}", p.ended);
        }
    }
    fx_seen
}

fn join_while_hosting(host: &mut Host, sim: &mut WorldSim, name: &str) -> Result<(Guest, WorldSim), (String, String)> {
    let h = heihe();
    let addr = local(host.port());
    let name = name.to_string();
    let joining = thread::spawn(move || Guest::join(addr, &name));
    let t = Instant::now();
    while !joining.is_finished() {
        host.poll(sim, &h.ground);
        assert!(t.elapsed() < Duration::from_secs(30), "the join took too long");
        thread::sleep(Duration::from_millis(5));
    }
    joining.join().unwrap()
}

#[test]
fn a_guest_joins_walks_and_both_sides_see_the_same_place() {
    let h = heihe();
    let mut sim = WorldSim::new(&h.city);
    let mut host = Host::open_on("房主", local(0), false).unwrap();

    let info: Info = net::find::probe(local(host.port()), Duration::from_secs(2)).expect("the room answers a probe");
    assert_eq!((info.host.as_str(), info.players, info.max), ("房主", 1, 4));

    let (mut guest, mut gworld) = join_while_hosting(&mut host, &mut sim, "小王").expect("joined");
    assert_eq!(guest.id, 1);
    assert_eq!(guest.host, "房主");
    assert_eq!(host.players(), 2);
    let start = gworld.player_at;
    assert!(start.dist(sim.player_at) < 1.6, "the guest starts beside the host");
    assert_eq!(gworld.interiors.len(), sim.interiors.len(), "the guest has every room");

    let mut ev = Vec::new();
    guest.send(&SimInput { wish_move: P2::new(1.0, 0.0), clock_running: true, ..Default::default() }, None);
    let fx = run(&mut host, &mut sim, &mut [(&mut guest, &mut gworld)], 2.0, &mut ev);
    let on_host = sim.mates.iter().find(|m| m.id == 1).unwrap().seat.at;
    assert!(on_host.dist(start) > 2.0, "the guest walked on the host: {:.2} m", on_host.dist(start));
    assert!(gworld.player_at.dist(on_host) < 0.6, "the guest sees where they are: {:.2} m off", gworld.player_at.dist(on_host));
    assert!(fx.footstep, "the guest hears their own feet");
    assert_eq!(gworld.seat_id, 1, "the guest's world is seen from their seat");
    assert_eq!(guest.roster, vec![(0, "房主".to_string()), (1, "小王".to_string())]);
    assert!(guest.frames > 10);

    // A room changes on the host: the guest gets it.
    let home = sim.home_index().unwrap();
    sim.interiors[home].curtains_closed = !sim.interiors[home].curtains_closed;
    run(&mut host, &mut sim, &mut [(&mut guest, &mut gworld)], 0.3, &mut ev);
    assert_eq!(gworld.interiors[home].curtains_closed, sim.interiors[home].curtains_closed);

    // The guest leaves; the host hears it and keeps their place.
    drop(guest);
    let t = Instant::now();
    while !ev.iter().any(|e| matches!(e, HostEvent::Left { id: 1, .. })) {
        ev.extend(host.poll(&mut sim, &h.ground));
        assert!(t.elapsed() < Duration::from_secs(10), "the host never heard the guest leave");
        thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(host.players(), 1);
    assert!(sim.mates.iter().any(|m| m.id == 1 && !m.present));
}

#[test]
fn a_guest_can_save_a_room_and_only_spends_their_own_water() {
    let h = heihe();
    let mut sim = WorldSim::new(&h.city);
    let home = sim.home_index().unwrap();
    let mut host = Host::open_on("房主", local(0), false).unwrap();
    let (mut guest, mut gworld) = join_while_hosting(&mut host, &mut sim, "小王").unwrap();
    let mut ev = Vec::new();
    let at = sim.interiors[home].front_door.inside;
    let seat = &mut sim.mate_mut(guest.id).unwrap().seat;
    seat.at = at;
    seat.inv.water = 2;
    let host_water = sim.inv.water;
    sim.ignite(home, 0);
    run(&mut host, &mut sim, &mut [(&mut guest, &mut gworld)], 1.2, &mut ev);
    assert!(gworld.fire_here().small());
    assert_eq!(gworld.fire_here(), sim::fire::Fire::Lit(1));
    guest.send(&SimInput { home: vec![sim::home::HomeCmd::Douse(home, 0)], ..Default::default() }, None);
    run(&mut host, &mut sim, &mut [(&mut guest, &mut gworld)], 0.6, &mut ev);
    assert!(gworld.fire_here().is_clear() && !sim.interiors[home].burning());
    assert_eq!(gworld.inv.water, 1);
    assert_eq!(sim.inv.water, host_water);
    sim.ignite(home, 0);
    sim.step_room_fires(600.0);
    run(&mut host, &mut sim, &mut [(&mut guest, &mut gworld)], 0.6, &mut ev);
    assert_eq!(gworld.fire_here(), sim::fire::Fire::Burnt);
    assert!(gworld.interiors[home].front_door.destroyed);
}

#[test]
fn a_guest_who_comes_back_gets_their_place_and_a_full_room_says_so() {
    let h = heihe();
    let mut sim = WorldSim::new(&h.city);
    let mut host = Host::open_on("房主", local(0), false).unwrap();
    let (a, _) = join_while_hosting(&mut host, &mut sim, "甲").unwrap();
    let (_b, _) = join_while_hosting(&mut host, &mut sim, "乙").unwrap();
    let (_c, _) = join_while_hosting(&mut host, &mut sim, "丙").unwrap();
    assert_eq!(host.players(), 4);
    let full = join_while_hosting(&mut host, &mut sim, "丁").err().expect("a fifth is refused");
    assert!(full.0.contains("满"), "{}", full.0);

    // 甲 drops and joins again: the same id, the same place.
    let a_id = a.id;
    sim.mate_mut(a_id).unwrap().seat.at = sim.player_at.add(P2::new(3.0, 0.0));
    let kept = sim.mates.iter().find(|m| m.id == a_id).unwrap().seat.at;
    drop(a);
    let (a2, w2) = join_while_hosting(&mut host, &mut sim, "甲").unwrap();
    assert_eq!(a2.id, a_id);
    assert!(w2.player_at.dist(kept) < 0.01, "back where they were");
    assert_eq!(host.players(), 4);
}

#[test]
fn the_host_closing_tells_the_guest_why() {
    let h = heihe();
    let mut sim = WorldSim::new(&h.city);
    let mut host = Host::open_on("房主", local(0), false).unwrap();
    let (mut guest, mut gworld) = join_while_hosting(&mut host, &mut sim, "小李").unwrap();
    host.close(Some(&mut sim), "房主回到了主菜单。", "The host went back to the menu.");
    let t = Instant::now();
    loop {
        let p = guest.poll(&mut gworld);
        if let Some((zh, _)) = p.ended {
            assert_eq!(zh, "房主回到了主菜单。");
            break;
        }
        assert!(t.elapsed() < Duration::from_secs(10), "the guest was never told");
        thread::sleep(Duration::from_millis(10));
    }
    assert!(sim.mates.iter().all(|m| !m.present));
    let _ = h;
}

#[test]
fn the_finder_lists_a_room_on_this_machine() {
    // The finder asks the real game port, so this host must be on it; skip if
    // another game here already holds it.
    let h = heihe();
    let mut sim = WorldSim::new(&h.city);
    let Ok(mut host) = Host::open_on("找我", local(net::GAME_PORT), false) else {
        eprintln!("the game port is taken; skipped");
        return;
    };
    let finder = net::find::Finder::start_with(false);
    let t = Instant::now();
    loop {
        host.poll(&mut sim, &h.ground);
        if finder.rooms().iter().any(|r| r.info.host == "找我") {
            break;
        }
        assert!(t.elapsed() < Duration::from_secs(40), "not found after {} scans", finder.scans());
        thread::sleep(Duration::from_millis(50));
    }
}

// Real socket and compressed world frames, including an edge-triggered transfer.
#[test]
fn a_guest_can_load_one_ration_and_see_the_parked_bike() {
    use sim::district::{Place,Plan,Task};
    let h=heihe();
    let mut sim=WorldSim::with_seed(&h.city,41);
    let mut host=Host::open_on("房主",local(0),false).unwrap();
    let (mut guest,mut world)=join_while_hosting(&mut host,&mut sim,"东子").unwrap();
    let id=guest.id as usize;
    let mut events=Vec::new();
    for (step,task) in [Task::Unfold,Task::Store(0),Task::Ride,Task::Park].into_iter().enumerate(){
        guest.send(&SimInput{errand:Some(Plan{task,place:Place::Bicycle}),..Default::default()},None);
        run(&mut host,&mut sim,&mut [(&mut guest,&mut world)],2.1,&mut events);
        assert_eq!(sim.district.players[id].completed,step as u32+1,"{task:?}");
        assert_eq!(world.errands().completed,step as u32+1);
        assert_eq!(world.errands().bike.stock,sim.district.players[id].bike.stock);
        assert_eq!(world.errands().bike.at,sim.district.players[id].bike.at);
        assert_eq!(world.errands().bike.riding,task==Task::Ride);
    }
    assert_eq!(world.inv.food,0);
    assert_eq!(world.errands().bike.stock,[1,0,0,0]);
    assert!(sim.errands().bike.at.is_none());
}
