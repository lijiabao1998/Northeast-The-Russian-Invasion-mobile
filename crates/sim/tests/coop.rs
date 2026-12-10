//! Co-op: other players in the host's world (survival::Mate, survival::Seat).
use sim::city::City;
use sim::forces::Forces;
use sim::geom::P2;
use sim::survival::{hm, SimInput, Soldier, Squad, SquadState, TickOutput, WorldSim};
use sim::walk::Ground;
use std::sync::OnceLock;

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

fn step(sim: &mut WorldSim, seconds: f32) -> TickOutput {
    let h = heihe();
    let mut all = TickOutput::default();
    let still = SimInput { clock_running: true, ..Default::default() };
    for _ in 0..(seconds * 30.0) as usize {
        let out = sim.tick(&h.city, &h.ground, &h.forces, &still, 1.0 / 30.0);
        all.tracers.extend(out.tracers);
        all.player_hit |= out.player_hit;
    }
    all
}

fn mate(sim: &WorldSim, id: u8) -> &sim::survival::Mate {
    sim.mates.iter().find(|m| m.id == id).unwrap()
}

#[test]
fn a_mate_joins_beside_the_host_walks_and_keeps_their_place_when_they_leave() {
    let h = heihe();
    let mut sim = WorldSim::new(&h.city);
    let host_at = sim.player_at;
    assert_eq!(sim.add_mate("队友A", &h.ground), Some(1));
    let a = mate(&sim, 1).seat.at;
    assert!(a.dist(host_at) < 1.6, "joined {:.1} m from the host", a.dist(host_at));

    sim.mate_mut(1).unwrap().input.wish_move = P2::new(1.0, 0.0);
    step(&mut sim, 2.0);
    let walked = mate(&sim, 1).seat.at.dist(a);
    assert!(walked > 2.0, "the mate walked {walked:.2} m");
    assert!(sim.player_at.dist(host_at) < 0.01, "the host stood still");
    assert!(mate(&sim, 1).out.footstep, "their footsteps are theirs");

    let left_at = mate(&sim, 1).seat.at;
    sim.mate_left(1);
    step(&mut sim, 1.0);
    assert!(mate(&sim, 1).seat.at.dist(left_at) < 0.01, "one who left is not moved");
    assert_eq!(sim.add_mate("队友A", &h.ground), Some(1), "the same name comes back to the same place");
    assert!(mate(&sim, 1).present);
    assert!(mate(&sim, 1).input.wish_move.len() < 0.01, "and stands still until they ask");

    assert_eq!(sim.add_mate("队友B", &h.ground), Some(2));
    assert_eq!(sim.add_mate("队友C", &h.ground), Some(3));
    assert_eq!(sim.add_mate("队友D", &h.ground), None, "three mates at most");
}

fn squad_facing(at: P2, from: P2, state: SquadState) -> Squad {
    let facing = (at.y - from.y).atan2(at.x - from.x);
    let men = (0..3)
        .map(|i| Soldier {
            id: 9000 + i,
            at: from.add(P2::new(0.0, i as f32 * 1.5)),
            floor: 0,
            facing,
            hp: 100.0,
            optics: true,
            shot_cd: 0.0,
            speed: 0.0,
            phase: 0.0,
            in_cover: false,
            vault_t: 0.0,
            grenade_cd: 99.0,
        })
        .collect();
    Squad {
        target: 0,
        id: 8000,
        state,
        route_idx: 0,
        wp_idx: 0,
        wp_dir: 1,
        men,
        meter: 1.0,
        last_seen: at,
        lost_for: 0.0,
        timer: 0.0,
        ignore_for: 0.0,
        held_at: at,
        shouted: true,
        hostile: true,
        stuck_t: 0.0,
        last_lead_at: from,
    }
}

/// A spot on 中央街 far from where the host starts.
fn far_street(sim: &WorldSim) -> P2 {
    sim.doors.iter().map(|d| d.at).filter(|p| p.dist(sim.player_at) > 150.0).next().expect("a far shop door")
}

#[test]
fn a_squad_goes_after_the_mate_it_is_near_and_shoots_them_not_the_host() {
    let h = heihe();
    let mut sim = WorldSim::new(&h.city);
    sim.hour = hm(18, 30);
    sim.alert_stage = 2;
    sim.add_mate("队友A", &h.ground).unwrap();
    // The host goes far down the street; the mate stays out in the open.
    let far = far_street(&sim);
    sim.player_at = far;
    sim.mate_mut(1).unwrap().seat.inv.has_rifle = true;
    let at = mate(&sim, 1).seat.at;
    sim.squads.clear();
    sim.squads.push(squad_facing(at, at.add(P2::new(9.0, 0.0)), SquadState::Engage));

    // Step by step: once the mate is down the squad turns back to the host.
    let mut hurt_while_after = None;
    for _ in 0..300 {
        step(&mut sim, 1.0 / 30.0);
        if mate(&sim, 1).seat.body.hp < 100.0 || mate(&sim, 1).seat.dead {
            hurt_while_after = sim.squads.iter().find(|g| g.id == 8000).map(|g| g.target);
            break;
        }
    }
    assert_eq!(hurt_while_after, Some(1), "the squad was after the mate when it hit them");
    assert_eq!(sim.body.hp, 100.0, "the host, far away, was not hit");
}

#[test]
fn a_blast_beside_a_mate_hurts_them_and_not_the_host_far_away() {
    let h = heihe();
    let mut sim = WorldSim::new(&h.city);
    sim.add_mate("队友A", &h.ground).unwrap();
    sim.player_at = far_street(&sim);
    let at = mate(&sim, 1).seat.at;
    let mut out = TickOutput::default();
    sim.explode_at(at.add(P2::new(1.0, 0.0)), 5.0, 60.0, false, &h.forces, false, &mut out);
    assert!(mate(&sim, 1).seat.body.hp < 100.0, "the mate was hurt");
    assert!(sim.seat_hit[1], "and the hit is theirs");
    assert!(!out.player_hit && sim.body.hp == 100.0, "the host was not");
}

#[test]
fn a_fallen_mate_drops_what_they_carried_and_gets_up_beside_the_host() {
    let h = heihe();
    let mut sim = WorldSim::new(&h.city);
    sim.add_mate("队友A", &h.ground).unwrap();
    let drops = sim.drops.len();
    let fell_at = {
        let m = sim.mate_mut(1).unwrap();
        m.seat.dead = true;
        m.seat.at
    };
    step(&mut sim, 1.0);
    assert!(mate(&sim, 1).fallen);
    assert_eq!(sim.drops.len(), drops + 1, "their rifle and magazine lie where they fell");
    assert!(sim.drops.last().unwrap().at.dist(fell_at) < 0.01);
    step(&mut sim, 31.0);
    let m = mate(&sim, 1);
    assert!(!m.seat.dead && !m.fallen, "up again");
    assert!(m.seat.at.dist(sim.player_at) < 1.6, "beside the host");
    assert_eq!(m.seat.body.hp, 100.0);
}

#[test]
fn the_night_passes_only_when_everyone_lies_down() {
    let h = heihe();
    let mut sim = WorldSim::new(&h.city);
    let home = sim.home_index().expect("a home");
    sim.player_at = sim.interiors[home].stairwell_world();
    sim.body.fatigue = 90.0;
    sim.add_mate("队友A", &h.ground).unwrap();
    step(&mut sim, 0.2);
    assert_eq!(sim.active_interior, Some(home), "the host is at home");

    let sleep = SimInput { toggle_sleep: true, ..Default::default() };
    sim.tick(&h.city, &h.ground, &h.forces, &sleep, 1.0 / 30.0);
    assert!(!sim.sleeping, "not while the mate is up");
    assert!(sim.subtitle_zh.contains("队友A"), "the host is told who: {}", sim.subtitle_zh);

    sim.mate_mut(1).unwrap().input.toggle_sleep = true;
    step(&mut sim, 1.0 / 30.0);
    sim.mate_mut(1).unwrap().input.toggle_sleep = false;
    assert!(mate(&sim, 1).wants_sleep);
    sim.tick(&h.city, &h.ground, &h.forces, &sleep, 1.0 / 30.0);
    assert!(sim.sleeping, "everyone lay down: {}", sim.subtitle_zh);

    sim.mate_mut(1).unwrap().input.toggle_sleep = true;
    step(&mut sim, 1.0 / 30.0);
    assert!(!sim.sleeping, "a mate's J wakes everyone");
    assert!(!mate(&sim, 1).wants_sleep);
}

#[test]
fn a_saved_world_keeps_its_mates_and_a_guest_sees_it_from_their_own_seat() {
    let h = heihe();
    let mut sim = WorldSim::new(&h.city);
    sim.add_mate("队友A", &h.ground).unwrap();
    sim.mate_mut(1).unwrap().seat.at = sim.player_at.add(P2::new(3.0, 0.0));
    let back = sim::save::from_bytes(&sim::save::to_bytes(&sim).unwrap()).unwrap();
    assert_eq!(back.mates.len(), 1);
    assert_eq!(back.mates[0].name, "队友A");

    let host_at = sim.player_at;
    let mate_at = mate(&sim, 1).seat.at;
    assert!(sim.view_as(1));
    assert_eq!(sim.seat_id, 1);
    assert!(sim.player_at.dist(mate_at) < 0.01, "the guest's own place is the player's");
    assert!(sim.mates[0].seat.at.dist(host_at) < 0.01, "and the host is the one beside");
    assert_eq!(sim.mates[0].seat.id, 0);
    assert!(sim.view_as(1));
    assert_eq!(sim.seat_id, 0);
    assert!(sim.player_at.dist(host_at) < 0.01);
}

#[test]
fn a_room_is_its_fixed_walls_and_its_live_part_and_nothing_else() {
    let h = heihe();
    let sim = WorldSim::new(&h.city);
    let room = &sim.interiors[sim.home_index().unwrap()];
    let all: std::collections::BTreeSet<String> = serde_json::to_value(room).unwrap().as_object().unwrap().keys().cloned().collect();
    let live: std::collections::BTreeSet<String> = serde_json::to_value(room.live()).unwrap().as_object().unwrap().keys().cloned().collect();
    let fixed: std::collections::BTreeSet<String> = sim::interior::INTERIOR_FIXED.iter().map(|s| s.to_string()).collect();
    assert!(live.is_disjoint(&fixed));
    let both: std::collections::BTreeSet<String> = live.union(&fixed).cloned().collect();
    assert_eq!(all, both, "a new field of Interior goes in INTERIOR_FIXED or InteriorLive");

    let mut other = WorldSim::new(&h.city);
    let mut changed = sim.interiors.clone();
    changed[0].room_temp_c += 3.0;
    changed[0].curtains_closed = !changed[0].curtains_closed;
    other.interiors[0].set_live(changed[0].live());
    assert_eq!(serde_json::to_value(&other.interiors[0]).unwrap(), serde_json::to_value(&changed[0]).unwrap());
}
