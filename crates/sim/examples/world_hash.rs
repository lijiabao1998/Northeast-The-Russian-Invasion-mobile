//! Plays a few fixed one-player scripts and prints a fingerprint of the world after
//! each, so a change that should leave the one-player game alone (the co-op seats,
//! say) can be shown to: run it before and after, and the lines must match.
//!
//! `cargo run --release -p sim --example world_hash`
//!
//! The fingerprint is of the saved world (the JSON a save holds), with the fields
//! named in `IGNORED` taken out first: fields added later with a default, which a
//! one-player run never changes but which would change the JSON.
use sim::forces::Forces;
use sim::geom::P2;
use sim::survival::{hm, PrimaryWeapon, SimInput, VehicleKind, WorldSim};
use sim::walk::Ground;
use std::hash::{Hash, Hasher};

/// Top-level fields, and fields of each squad, that are not part of the fingerprint.
const IGNORED: &[&str] = &["mates", "seat_id"];
const IGNORED_IN_SQUADS: &[&str] = &["target"];

fn fingerprint(sim: &WorldSim) -> u64 {
    let mut v = serde_json::to_value(sim).unwrap();
    let obj = v.as_object_mut().unwrap();
    for k in IGNORED {
        obj.remove(*k);
    }
    if let Some(squads) = obj.get_mut("squads").and_then(|s| s.as_array_mut()) {
        for g in squads {
            if let Some(g) = g.as_object_mut() {
                for k in IGNORED_IN_SQUADS {
                    g.remove(*k);
                }
            }
        }
    }
    let bytes = serde_json::to_vec(&v).unwrap();
    let mut h = std::hash::DefaultHasher::new();
    bytes.hash(&mut h);
    h.finish()
}

/// Walks in a slow circle of eight headings, runs every other leg, fires at the
/// nearest Russian in reach now and then, and holds E for a while every so often.
fn scripted(sim: &WorldSim, i: usize, dt: f32) -> SimInput {
    let t = i as f32 * dt;
    let leg = (t / 6.0) as usize;
    let a = leg as f32 * std::f32::consts::FRAC_PI_4;
    let walking = leg % 5 != 4;
    let near = sim
        .squads
        .iter()
        .flat_map(|g| g.men.iter())
        .filter(|s| s.hp > 0.0)
        .map(|s| s.at)
        .min_by(|a, b| a.dist(sim.player_at).total_cmp(&b.dist(sim.player_at)))
        .filter(|p| p.dist(sim.player_at) < 90.0);
    let firing = (t % 2.0) < 0.5;
    SimInput {
        wish_move: if walking { P2::new(a.cos(), a.sin()) } else { P2::new(0.0, 0.0) },
        sprinting: leg % 2 == 1,
        interact_held: (t % 15.0) < 2.0,
        interact_just_pressed: (t % 15.0) < dt,
        fire_at: if firing { near } else { None },
        use_bandage: sim.body.hp < 50.0 && (t % 10.0) < dt,
        clock_running: true,
        ..Default::default()
    }
}

fn run(name: &str, sim: &mut WorldSim, city: &sim::city::City, ground: &Ground, forces: &Forces, seconds: f32, dt: f32) {
    let steps = (seconds / dt) as usize;
    let mut shots = 0usize;
    for i in 0..steps {
        let input = scripted(sim, i, dt);
        let out = sim.tick(city, ground, forces, &input, dt);
        shots += out.tracers.len();
        if sim.dead {
            break;
        }
    }
    println!(
        "{name}: hour {:.3} dead {} hp {:.2} at {:.2},{:.2} squads {} tracers {shots} fingerprint {:016x}",
        sim.hour,
        sim.dead,
        sim.body.hp,
        sim.player_at.x,
        sim.player_at.y,
        sim.squads.len(),
        fingerprint(sim)
    );
}

fn main() {
    let (city, _) = sim::load_heihe().expect("Heihe data");
    let forces = Forces::from_json(&std::fs::read_to_string(sim::data_dir().join("russia/forces.json")).unwrap()).unwrap();
    let ground = Ground::new_with_interiors(&city, &WorldSim::new(&city).interiors);

    // The start menu's first time slot: 16:00, nothing yet.
    let mut a = WorldSim::new(&city);
    run("16:00 walk", &mut a, &city, &ground, &forces, 240.0, 1.0 / 30.0);

    // The second slot: 18:10, militia out, a T-72 coming (menu_ui::apply_scenario).
    let mut b = WorldSim::new(&city);
    b.hour = hm(18, 10);
    b.alert_stage = 2;
    b.body.coat_bonus = 0.35;
    b.inv.unlock_primary(PrimaryWeapon::Qbz191);
    b.inv.ammo = 28;
    b.inv.grenades = 2;
    b.inv.bandage = 2;
    b.rally_militia();
    b.spawn_tank_wave_at(VehicleKind::T72B3, P2::new(-248.0, -260.0), &forces);
    run("18:10 fight", &mut b, &city, &ground, &forces, 420.0, 1.0 / 30.0);

    // Another seed, at the occupation's first morning.
    let mut c = WorldSim::with_seed(&city, 11);
    c.hour = 31.5;
    run("seed 11 morning", &mut c, &city, &ground, &forces, 180.0, 1.0 / 20.0);
}
