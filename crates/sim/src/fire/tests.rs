use super::*;
use crate::home::HomeCmd;
use crate::routine::{Routine, Stop};
use crate::survival::{hm, SimInput, TickOutput, WakeReason};
use crate::walls::tests::{heihe, home_and_next_door};

fn step(sim: &mut WorldSim, input: SimInput) -> TickOutput {
    let h = heihe();
    sim.tick(&h.city, &h.ground, &h.forces, &input, 0.1)
}

#[test]
fn the_first_evening_has_one_fire_and_no_replay_on_later_saves() {
    let (mut s, home, _, _) = home_and_next_door();
    let mut late = s.clone();
    late.hour = hm(43, 45);
    late.step_calendar(&mut TickOutput::default());
    assert!(!late.interiors.iter().any(Interior::burning));

    s.hour = hm(19, 45);
    s.step_calendar(&mut TickOutput::default());
    assert!(!s.interiors[home].burning());
    let mut fires = s.interiors.iter().enumerate().filter(|(_, r)| r.burning());
    let (i, r) = fires.next().expect("one flat on fire");
    assert_eq!(r.name, "隔壁那户");
    assert!(fires.next().is_none());
    s.active_interior = Some(i);
    s.inv.water = 1;
    s.home_cmd(&HomeCmd::Douse(i, 0));
    s.step_calendar(&mut TickOutput::default());
    assert!(!s.interiors.iter().any(Interior::burning));
}

#[test]
fn only_an_open_party_wall_carries_fire_and_not_a_tick_early() {
    let (mut s, home, next, c) = home_and_next_door();
    assert!(s.ignite(home, 0));
    let mut solid = s.clone();
    crate::walls::knock(&mut s.interiors[home], s.beyond.get(home), 0, c.side, c.i).unwrap();
    let mut boarded = s.clone();
    boarded.interiors[home].scars.last_mut().unwrap().plugged = true;
    let mut other_side = s.clone();
    let Beyond::Room(_, side) = s.beyond[home].at(c.side, c.i) else {
        panic!("party wall")
    };
    let at = crate::walls::cell_point(&s.interiors[home], &c, 0.0);
    crate::walls::open_twin(&mut other_side.interiors[next], side, 0, at, 1, true).unwrap();
    other_side.interiors[next].scars.last_mut().unwrap().plugged = true;
    for sim in [&mut solid, &mut boarded, &mut other_side, &mut s] {
        sim.step_room_fires((FULL - 1) as f32);
        assert!(!sim.interiors[next].burning());
        sim.step_room_fires(1.0);
    }
    assert!(!solid.interiors[next].burning());
    assert!(!boarded.interiors[next].burning());
    assert!(!other_side.interiors[next].burning());
    assert_eq!(s.interiors[next].floors[0].fire, Fire::Lit(0));
}

#[test]
fn the_door_prompt_and_t_action_agree_on_entering_the_burning_flat() {
    let (mut s, _, _, _) = home_and_next_door();
    s.fire_next_door();
    let i = s.interiors.iter().position(Interior::burning).unwrap();
    s.player_at = s.interiors[i].front_door.outside;
    s.inv.water = 0;
    s.inv.scrap = 2;
    step(&mut s, SimInput::default());
    step(
        &mut s,
        SimInput {
            interact_just_pressed: true,
            ..Default::default()
        },
    );
    step(
        &mut s,
        SimInput {
            fortify_or_stove: true,
            ..Default::default()
        },
    );
    assert_eq!(s.active_interior, Some(i));
    assert!(s.fire_notice().unwrap().contains("没水"));
    assert!(s.prompt.contains("开关门") && !s.prompt.contains("顶死门"));
    assert_eq!(s.inv.scrap, 2);
    assert_eq!(s.interiors[i].front_door.barricade_hp, 0.0);
    s.inv.water = 1;
    assert!(s.fire_notice().unwrap().contains("T 扑火"));
    step(
        &mut s,
        SimInput {
            home: vec![HomeCmd::Douse(i, 0)],
            ..Default::default()
        },
    );
    assert!(s.fire_here().is_clear());
    assert!(s.prompt.contains("顶死门"));
}

#[test]
fn a_water_is_spent_only_on_the_right_floor_before_the_deadline() {
    let (mut s, home, _, _) = home_and_next_door();
    s.ignite(home, 0);
    s.inv.water = 0;
    let press = HomeCmd::Douse(home, 0);
    s.home_cmd(&press);
    assert!(s.fire_here().small());
    s.inv.water = 2;
    s.home_cmd(&HomeCmd::Douse(home, 1));
    s.home_cmd(&HomeCmd::Douse(usize::MAX, 0));
    assert_eq!(s.inv.water, 2);
    s.step_room_fires((FULL - 1) as f32);
    step(
        &mut s,
        SimInput {
            home: vec![press.clone(), press.clone()],
            ..Default::default()
        },
    );
    assert_eq!(s.inv.water, 1);
    assert!(s.fire_here().is_clear());
    s.step_room_fires(300.0);
    assert!(!s.interiors[home].burning());
    assert!(s.interiors[home].windows.iter().all(|w| w.broken));
    s.ignite(home, 0);
    s.step_room_fires(FULL as f32);
    s.home_cmd(&press);
    assert!(s.fire_here().full());
    assert_eq!(s.inv.water, 1);
    let hp = s.body.hp;
    step(&mut s, SimInput::default());
    assert!(s.body.hp < hp);
    assert!(s.can_rest().is_err());
}

#[test]
fn fire_through_the_ceiling_survives_save_and_big_steps() {
    let (mut s, home, _, _) = home_and_next_door();
    s.interiors[home].floors[1].slabs[0][0].intact = false;
    s.ignite(home, 0);
    s.step_room_fires(17.25);
    let mut loaded = crate::save::from_bytes(&crate::save::to_bytes(&s).unwrap()).unwrap();
    loaded.know_walls(&heihe().ground);
    assert_eq!(loaded.fire_clock, s.fire_clock);
    let advance = UP as f32 - 17.25;
    loaded.step_room_fires(advance);
    for _ in 0..(advance * 4.0) as usize {
        s.step_room_fires(0.25);
    }
    for world in [&mut s, &mut loaded] {
        assert_eq!(world.interiors[home].floors[1].fire, Fire::Lit(0));
        world.step_room_fires((OUT - UP) as f32);
        let r = &world.interiors[home];
        assert_eq!(r.floors[0].fire, Fire::Burnt);
        assert!(r.front_door.destroyed && r.front_door.open);
        assert!(r.loots.is_empty());
        assert_eq!(r.gone.len(), r.colliders.len());
        assert!(!r.floors[1].loots.is_empty());
        assert!(r.floors[1].fire.full());
        assert!(!world.ignite(home, 0));
    }
    loaded.step_room_fires(7200.0);
    assert!(loaded.interiors[home].floors[1].loots.is_empty());
    assert!(!loaded.interiors.iter().any(Interior::burning));
    let again = crate::save::from_bytes(&crate::save::to_bytes(&loaded).unwrap()).unwrap();
    assert_eq!(again.interiors[home].floors[0].fire, Fire::Burnt);
}

#[test]
fn old_world_without_fire_fields_starts_clear() {
    let (s, home, _, _) = home_and_next_door();
    let mut v = serde_json::to_value(&s).unwrap();
    v.as_object_mut().unwrap().remove("fire_clock");
    assert!(v["interiors"][home]["floors"][0].get("fire").is_none());
    let loaded: WorldSim = serde_json::from_value(v).unwrap();
    assert_eq!(loaded.fire_clock, 0.0);
    assert!(loaded
        .interiors
        .iter()
        .flat_map(|i| &i.floors)
        .all(|f| f.fire.is_clear()));
}

#[test]
fn a_smoky_landing_wakes_the_player_and_stops_skipping_days() {
    let (mut s, home, _, _) = home_and_next_door();
    s.player_floor = 1;
    s.player_at = s.interiors[home].stairwell_world();
    s.sleeping = true;
    s.body.asleep = true;
    s.ignite(home, 0);
    step(&mut s, SimInput::default());
    assert!(!s.sleeping);
    assert_eq!(s.woke, Some(WakeReason::Fire));
    s.step_room_fires(SMOKE as f32);
    assert!(s.smoke_here());
    let hp = s.body.hp;
    step(&mut s, SimInput::default());
    assert!(s.body.hp < hp);

    let (mut fast, _, _, _) = home_and_next_door();
    fast.hour = hm(19, 30);
    let mut preview = fast.clone();
    preview.fire_next_door();
    let i = preview
        .interiors
        .iter()
        .position(Interior::burning)
        .unwrap();
    fast.active_interior = Some(i);
    fast.player_at = fast.interiors[i].front_door.inside;
    let h = heihe();
    let pass = fast.pass_time(&h.city, &h.ground, &h.forces, &Routine::default(), 1.0);
    assert_eq!(pass.stop, Stop::Fire);
    assert_eq!(pass.hours, 0.25);
    assert_eq!(fast.fire_here(), Fire::Lit(0));
}

#[test]
fn a_missing_landing_cuts_both_flights_but_leaves_other_slabs() {
    let (mut s, home, _, _) = home_and_next_door();
    let r = &mut s.interiors[home];
    let (row, col) = r.slab_cell_at(r.stairwell_world()).unwrap();
    r.floors[1].slabs[row][col].intact = false;
    assert_eq!(r.collapse_stairs(), 0);
    assert!(!r.stairs_to(1));
    assert!(!r.stairs_to(2));
    assert!(r.is_slab_intact(2, r.stairwell_world()));
    if r.num_floors > 3 {
        assert!(r.stairs_to(3));
    }
}

#[test]
fn a_weakened_floor_loses_the_stair_bay_not_the_whole_building() {
    let (mut s, home, _, _) = home_and_next_door();
    let r = &mut s.interiors[home];
    let landing = r.stairwell_world();
    let (row, col) = r.slab_cell_at(landing).unwrap();
    for slab in &mut r.floors[1].slabs[1 - row] {
        slab.hp = 25.0;
    }
    let safe = r.slab_center_world(row, (col + 1) % 3);
    s.player_at = landing;
    s.player_floor = 2;
    s.ignite(home, 0);
    s.step_room_fires(OUT as f32);
    let r = &s.interiors[home];
    for f in 1..r.num_floors {
        assert!(!r.stairs_to(f));
        assert!(r.is_slab_intact(f, safe));
    }
    let hp = s.body.hp;
    let out = step(&mut s, SimInput::default());
    assert!(out.slab_collapse && s.body.hp < hp);
    assert_eq!(s.player_floor, 0);
    for input in [
        SimInput {
            floor_delta: 1,
            ..Default::default()
        },
        SimInput {
            interact_just_pressed: true,
            ..Default::default()
        },
    ] {
        step(&mut s, input);
        assert_eq!(s.player_floor, 0);
    }
    let saved = crate::save::from_bytes(&crate::save::to_bytes(&s).unwrap()).unwrap();
    assert!(!saved.interiors[home].stairs_to(1));
}
