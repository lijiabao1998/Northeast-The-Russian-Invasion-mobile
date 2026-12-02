//! Plays the run past the first night, many times, with the one plan the tests
//! already trust for the night: take what is in the shelter, bar the door, close
//! the curtains, sit by the stove; drink, eat, keep the stove going (coal, then
//! the furniture), take medicine when ill, sleep when tired. It never goes out,
//! so it shows how long what one shelter holds lasts, and what ends it. Once the
//! occupation starts it hides the gun and the radio behind the cupboard, or with
//! `keep` it keeps them on it, to see what the sweep makes of each. Hiding
//! also wipes the phone. With `register` it hides and wipes, and once the order
//! to register is up it goes, in the morning, through the checkpoint by
//! the district government and into the line at the commandant's office (it is
//! put there, not walked: the streets between are not played), until it has
//! the slip.
//!
//! cargo run --release -p sim --bin days_bot -- [seeds] [days] [hide|keep|register]
//!
//! DAYS_BOT_LOG=1 prints what happens to each run as it happens (to stderr);
//! DAYS_BOT_SHELTER=basement or home runs one shelter only; DAYS_BOT_SAVE=1 keeps
//! the last run as the game's autosave.

use sim::forces::Forces;
use sim::interior::InteriorKind;
use sim::survival::{SimInput, WorldSim, DAWN_HOUR};
use sim::walk::Ground;
use std::collections::BTreeMap;
use std::time::Instant;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let seeds: u64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(5);
    let days: f32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(8.0);
    let plan = args.get(3).map(|s| s.as_str()).unwrap_or("hide");
    let hide = plan != "keep";
    let register = plan == "register";
    let (city, _) = sim::load_heihe().expect("Heihe data");
    let forces = Forces::from_json(&std::fs::read_to_string(sim::data_dir().join("russia/forces.json")).unwrap()).unwrap();
    let ground = Ground::new_with_interiors(&city, &WorldSim::new(&city).interiors);
    let end_hour = DAWN_HOUR + 24.0 * (days - 1.0);
    // Stove time a pot of melted snow costs (play seconds), as the sim reckons it.
    let melt_s = sim::living::get().num("fuel", "melt_fuel_h") * 3600.0 / sim::forces::TIME_SCALE;

    println!("| shelter | seed | result | when | mornings | taken / days held / suspicion | slept h | woke by | coal / wood / furniture / food / water left | room min / max °C | body min °C | illness max | searched / waves / checkpoints / filtrations / slip / phone | ms per game hour |");
    println!("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|");
    // DAYS_BOT_SHELTER=basement or home runs only that shelter.
    let only = std::env::var("DAYS_BOT_SHELTER").unwrap_or_default();
    for kind in [InteriorKind::BasementShelter, InteriorKind::PlayerHome] {
        let name = if kind == InteriorKind::BasementShelter { "basement" } else { "home" };
        if !only.is_empty() && only != name {
            continue;
        }
        for seed in 0..seeds {
            let mut sim = WorldSim::with_seed(&city, seed);
            let idx = sim.interiors.iter().position(|i| i.kind == kind).unwrap();
            let stove = sim.interiors[idx].stove_at.unwrap();
            if let Some(locker) = sim.interiors[idx].locker_at {
                sim.player_at = locker;
                sim.tick(&city, &ground, &forces, &SimInput { interact_just_pressed: true, ..Default::default() }, 0.1);
            }
            let loots: Vec<_> = sim.interiors[idx].loots.iter().map(|l| l.at).collect();
            for at in loots {
                sim.player_at = at;
                sim.tick(&city, &ground, &forces, &SimInput { interact_just_pressed: true, ..Default::default() }, 0.1);
            }
            sim.player_at = sim.interiors[idx].front_door.inside;
            sim.tick(&city, &ground, &forces, &SimInput { fortify_or_stove: true, ..Default::default() }, 0.1);
            sim.interiors[idx].curtains_closed = true;
            sim.player_at = stove;

            let mut woke: BTreeMap<String, u32> = BTreeMap::new();
            let mut slept = 0.0f32;
            let mut min_temp = f32::MAX;
            let mut seen_detentions = 0;
            let mut seen_filtrations = 0;
            let mut room_lo = f32::MAX;
            let mut room_hi = f32::MIN;
            let mut ill_max = 0.0f32;
            let mut was_asleep = false;
            let t0 = Instant::now();
            let h0 = sim.hour;
            // DAYS_BOT_LOG=1 prints each change in suspicion and each search,
            // checkpoint, filtration and detention, with what was said then.
            let log = std::env::var("DAYS_BOT_LOG").is_ok_and(|v| v == "1");
            let counts = |s: &WorldSim| (s.suspicion.round() as i32, s.occ.inspections, s.occ.checkpoint_checks, s.occ.filtrations, s.detentions, s.occ.slip, s.occ.office_queue_h.is_some());
            let mut seen_counts = counts(&sim);
            while !sim.dead && sim.hour < end_hour {
                let mut inp = SimInput { clock_running: true, ..Default::default() };
                // Back from detention they leave you at your own door, and from
                // filtration at the office's: go back to the shelter (the walk
                // home is not played).
                if sim.detentions != seen_detentions || sim.occ.filtrations != seen_filtrations {
                    seen_detentions = sim.detentions;
                    seen_filtrations = sim.occ.filtrations;
                    sim.player_at = stove;
                    sim.player_floor = 0;
                }
                // And the night's messages come off the phone.
                if hide && sim.assault_over && !sim.sleeping && sim.occ.phone.has && sim.occ.phone.militia > 0.0 {
                    sim.tick(&city, &ground, &forces, &SimInput { wipe_phone: true, clock_running: true, ..Default::default() }, 0.1);
                }
                // To register: through the checkpoint and into the office's line.
                let t = sim::clock::time_of_day(sim.hour);
                if register && sim.occ.registration_ordered && !sim.occ.slip && !sim.sleeping && (8.5..12.0).contains(&t) && sim.carried_contraband().is_empty() && sim.body.temp > 36.0 {
                    go_register(&mut sim, &city, &ground, &forces);
                    sim.player_at = stove;
                    sim.tick(&city, &ground, &forces, &SimInput { clock_running: true, ..Default::default() }, 0.1);
                    continue;
                }
                // Once the occupation starts: the gun and the radio go behind the cupboard.
                if hide && sim.assault_over && !sim.sleeping && !sim.carried_contraband().is_empty() {
                    if let Some(locker) = sim.interiors[idx].locker_at {
                        sim.player_at = locker;
                        sim.tick(&city, &ground, &forces, &SimInput { interact_just_pressed: true, clock_running: true, ..Default::default() }, 0.1);
                        sim.player_at = stove;
                        continue;
                    }
                }
                let room = &sim.interiors[idx];
                if !sim.sleeping {
                    if sim.body.hunger < 70.0 && sim.inv.food > 0 {
                        inp.use_food = true;
                    }
                    let mut want_fire = false;
                    if sim.body.thirst < 70.0 {
                        if sim.inv.water > 0 {
                            inp.use_water = true;
                        } else if room.stove_fuel_s >= melt_s {
                            inp.interact_just_pressed = true;
                        } else {
                            // No water: light the stove to melt snow.
                            want_fire = true;
                        }
                    }
                    let has_fuel = sim.inv.coal > 0 || sim.inv.wood > 0 || room.furniture > 0;
                    if (want_fire || room.room_temp_c < 8.0) && room.stove_fuel_s < melt_s && has_fuel {
                        inp.fortify_or_stove = true;
                    }
                    if !sim.body.bleeding && sim.body.illness > 30.0 && sim.inv.medicine > 0 {
                        inp.use_bandage = true;
                    }
                    if sim.body.temp < 35.0 && sim.inv.warmer > 0 {
                        inp.use_warmer = true;
                    }
                    if sim.body.bleeding && sim.inv.bandage > 0 {
                        inp.use_bandage = true;
                    }
                    let busy = inp.use_food || inp.use_water || inp.interact_just_pressed || inp.fortify_or_stove;
                    if !busy && sim.body.fatigue > 70.0 && sim.body.temp > 35.6 {
                        inp.toggle_sleep = true;
                    }
                }
                let out = sim.tick(&city, &ground, &forces, &inp, 0.25);
                if sim.sleeping {
                    slept += 0.25 * 15.0 / 3600.0;
                }
                if was_asleep && !sim.sleeping {
                    let mut why = sim.woke.map(|w| format!("{w:?}")).unwrap_or_else(|| "-".into());
                    if why == "Noise" {
                        // Which noise, so the thresholds can be judged.
                        let near = |p: sim::geom::P2, r: f32| p.dist(sim.player_at) < r;
                        let what = [
                            (out.door_breach_thud, "door"),
                            (out.glass_break, "glass"),
                            (out.shout_stoy, "shout"),
                            (out.tank_cannon, "cannon"),
                            (out.slab_collapse, "slab"),
                            (out.mortar_whistle, "mortar"),
                            (out.explosions.iter().any(|e| near(e.at, 150.0)), "blast"),
                            (out.tracers.iter().any(|t| near(sim::geom::P2::new(t.from[0], -t.from[2]), 80.0)), "shots"),
                        ];
                        let names: Vec<&str> = what.iter().filter(|w| w.0).map(|w| w.1).collect();
                        why = format!("Noise({})", names.join("+"));
                    }
                    let night = if sim.mornings == 0 { "n0" } else { "day" };
                    *woke.entry(format!("{why}@{night}")).or_default() += 1;
                }
                was_asleep = sim.sleeping;
                if log && counts(&sim) != seen_counts {
                    let (s, i, c, f, d, slip, queue) = counts(&sim);
                    eprintln!(
                        "{kind:?} {seed} {}: suspicion {s}, searched {i}, checkpoints {c}, filtrations {f}, taken {d}, slip {slip}, place in line {queue}, body {:.1} °C: {}",
                        sim::clock::label(sim.hour),
                        sim.body.temp,
                        sim.subtitle_en
                    );
                    seen_counts = counts(&sim);
                }
                min_temp = min_temp.min(sim.body.temp);
                if sim.mornings > 0 {
                    room_lo = room_lo.min(sim.interiors[idx].room_temp_c);
                    room_hi = room_hi.max(sim.interiors[idx].room_temp_c);
                }
                ill_max = ill_max.max(sim.body.illness);
            }
            let ms = t0.elapsed().as_secs_f32() * 1000.0 / (sim.hour - h0).max(0.01);
            // DAYS_BOT_SAVE=1 keeps the last run as the game's autosave, to try loading it.
            if std::env::var("DAYS_BOT_SAVE").is_ok_and(|v| v == "1") && !sim.dead {
                match sim::save::write(&sim, "auto") {
                    Ok(p) => eprintln!("saved {}", p.display()),
                    Err(e) => eprintln!("{e}"),
                }
            }
            let result = if sim.dead { format!("died: {}", sim.death_en) } else { "alive".into() };
            let woke_s: Vec<String> = woke.iter().map(|(k, v)| format!("{k} {v}")).collect();
            println!(
                "| {kind:?} | {seed} | {result} | {} | {} | {} / {:.0} / {:.0} | {slept:.1} | {} | {} / {} / {} / {} / {} | {room_lo:.1} / {room_hi:.1} | {min_temp:.1} | {ill_max:.0} | {} / {} / {} / {} / {} / {} | {ms:.0} |",
                sim::clock::label(sim.hour),
                sim.mornings,
                sim.detentions,
                sim.days_detained,
                sim.suspicion,
                woke_s.join(", "),
                sim.inv.coal,
                sim.inv.wood,
                sim.interiors[idx].furniture,
                sim.inv.food,
                sim.inv.water,
                sim.occ.inspections,
                sim.occ.waves,
                sim.occ.checkpoint_checks,
                sim.occ.filtrations,
                if sim.occ.slip { "yes" } else { "no" },
                if !sim.occ.phone.has { "taken" } else if sim.occ.phone.wiped_at.is_some() { "wiped" } else { "as is" },
            );
        }
    }
}

/// Out of the shelter to register: into the line at the checkpoint by the
/// district government, then the line at the office's door, then home.
fn go_register(sim: &mut WorldSim, city: &sim::city::City, ground: &Ground, forces: &Forces) {
    let quiet = SimInput { clock_running: true, ..Default::default() };
    let held_before = sim.detentions;
    if let Some(p) = sim.occ.posts.get(1).cloned() {
        let along = sim::geom::P2::new(p.yaw.cos(), p.yaw.sin());
        if let Some(at) = ground.snap_walkable(p.at.add(along.mul(6.0)), 0.35, 2.5) {
            sim.player_at = at;
            sim.tick(city, ground, forces, &quiet, 0.05);
            sim.tick(city, ground, forces, &quiet, 0.05);
        }
    }
    if sim.dead || sim.detentions != held_before || sim.occ.slip {
        return;
    }
    let Some((_, door)) = sim.office_door() else { return };
    sim.player_at = door;
    sim.tick(city, ground, forces, &quiet, 0.05);
    sim.tick(city, ground, forces, &SimInput { interact_just_pressed: true, clock_running: true, ..Default::default() }, 0.05);
}
