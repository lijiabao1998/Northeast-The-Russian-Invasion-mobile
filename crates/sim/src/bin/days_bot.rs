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
//! With `market` it registers too, and goes out for what it needs: when the
//! food at home will last less than a week, or the coal and furniture run low,
//! or it is ill with no medicine, it walks in the morning to the morning market
//! on 文化街 (really walked, street by street, in real time, past whatever
//! patrols and checkpoints are out), by way of home the first time to take the
//! things worth selling; sells them, changes money from the bank with the
//! changer, buys food, coal and medicine, takes the aid parcel at the hub when it is
//! given, then stands in the line for water, and walks back. Going in and out of
//! a building's door, and from one table to the next, it is placed.
//!
//! cargo run --release -p sim --bin days_bot -- [seeds] [days] [hide|keep|register|market]
//!
//! DAYS_BOT_LOG=1 prints what happens to each run as it happens (to stderr), and
//! DAYS_BOT_LOG=2 every message on each walk as well;
//! DAYS_BOT_SHELTER=basement or home runs one shelter only; DAYS_BOT_SAVE=1 keeps
//! the last run as the game's autosave.
//!
//! DAYS_BOT_HELP=1: when it lives at home and a neighbour upstairs has come to
//! ask for food or coal, it goes up by day and gives them a ration or coal, so
//! long as it keeps three rations and six units of coal for itself (it is put
//! at their door, not walked up the stairs). Without it, it never answers.

use sim::forces::Forces;
use sim::geom::P2;
use sim::home::{Good, HomeCmd};
use sim::interior::InteriorKind;
use sim::route::{Routes, Walked};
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
    let market = plan == "market";
    let register = plan == "register" || market;
    // Warm enough to go out: in a flat with the heating off the body settles
    // about 35.3 °C, so the market plan goes out from there; `register` keeps
    // L3b's 36.
    let warm_enough = if market { 35.0 } else { 36.0 };
    let (city, _) = sim::load_heihe().expect("Heihe data");
    let forces = Forces::from_json(&std::fs::read_to_string(sim::data_dir().join("russia/forces.json")).unwrap()).unwrap();
    let ground = Ground::new_with_interiors(&city, &WorldSim::new(&city).interiors);
    let end_hour = DAWN_HOUR + 24.0 * (days - 1.0);
    // Stove time a pot of melted snow costs (play seconds), as the sim reckons it.
    let melt_s = sim::living::get().num("fuel", "melt_fuel_h") * 3600.0 / sim::forces::TIME_SCALE;
    let routes = if market { Some(Routes::new(&ground, 2.0)) } else { None };

    println!("| shelter | seed | result | when | mornings | taken / days held / suspicion | slept h | woke by | coal / wood / furniture / food / water left | room min / max °C | body min °C | illness max | searched / waves / checkpoints / filtrations / slip / phone | trips (back / taken / late) | cash / bank left | spent / fees / sold / lost | food bought / aid / water trips | neighbours at home / dead / taken | knocks / warnings / reports (suspicion) | given / received | ms per game hour |");
    println!("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|");
    // DAYS_BOT_HELP=1 gives neighbours in need what it can spare.
    let help = std::env::var("DAYS_BOT_HELP").is_ok_and(|v| v == "1");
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
                // At home the cupboard is the 「家」 panel: take what the old
                // cupboard gave (food, water, bandages, warmers, rounds, scrap, coal).
                let input = if kind == InteriorKind::PlayerHome {
                    SimInput { home: vec![HomeCmd::TakeSupplies, HomeCmd::Take(Good::Scrap, u32::MAX), HomeCmd::Take(Good::Coal, u32::MAX)], ..Default::default() }
                } else {
                    SimInput { interact_just_pressed: true, ..Default::default() }
                };
                sim.tick(&city, &ground, &forces, &input, 0.1);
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
            let log = std::env::var("DAYS_BOT_LOG").is_ok_and(|v| v == "1" || v == "2");
            // DAYS_BOT_LOG=2 also prints every message on the way, as it walks.
            sim::route::TRACE.store(std::env::var("DAYS_BOT_LOG").is_ok_and(|v| v == "2"), std::sync::atomic::Ordering::Relaxed);
            let counts = |s: &WorldSim| (s.suspicion.round() as i32, s.occ.inspections, s.occ.checkpoint_checks, s.occ.filtrations, s.detentions, s.occ.slip, s.occ.office_queue_h.is_some());
            let mut seen_counts = counts(&sim);
            let mut trips = Trips::default();
            let mut last_trip_day = u32::MAX;
            let mut last_log_day = u32::MAX;
            let mut last_help_hour = i64::MIN;
            let building = |s: &WorldSim| (s.people.knocks, s.people.warnings, s.people.reports, s.people.deaths, s.people.taken, s.people.news);
            let mut seen_building = building(&sim);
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
                if register && sim.occ.registration_ordered && !sim.occ.slip && !sim.sleeping && (8.5..12.0).contains(&t) && sim.carried_contraband().is_empty() && sim.body.temp > warm_enough {
                    go_register(&mut sim, &city, &ground, &forces);
                    sim.player_at = stove;
                    sim.tick(&city, &ground, &forces, &SimInput { clock_running: true, ..Default::default() }, 0.1);
                    continue;
                }
                // Up the stairs to a neighbour in need, once an hour by day.
                if help && kind == InteriorKind::PlayerHome && sim.assault_over && !sim.sleeping && (9.0..18.0).contains(&t) && sim.hour.floor() as i64 != last_help_hour {
                    last_help_hour = sim.hour.floor() as i64;
                    let pa = sim::people::get();
                    let coal_give = pa.num("asks", "coal_per_give") as u32;
                    for i in 0..sim.people.flats.len() {
                        let n = &sim.people.flats[i];
                        if !n.at_home() || n.asking.is_none() {
                            continue;
                        }
                        let spare = match n.asking {
                            Some(sim::people::Need::Food) => sim.inv.food > 3,
                            _ => sim.inv.coal >= coal_give + 6,
                        };
                        if spare && sim.help_neighbour(i) && log {
                            let n = &sim.people.flats[i];
                            eprintln!("{kind:?} {seed} {}: gave to {} (food {:.1} d, heat {:.1} d, trust {:.2}); food left {}, coal {}", sim::clock::label(sim.hour), n.name_en, n.food_days, n.heat_days, n.trust, sim.inv.food, sim.inv.coal);
                        }
                    }
                }
                // Out to the market for what it needs, once a morning at most.
                if let Some(routes) = &routes {
                    let day = sim::clock::day_index(sim.hour);
                    if log && t >= 7.0 && sim.assault_over && day != last_log_day {
                        last_log_day = day;
                        let door = sim.interiors[idx].front_door.outside;
                        let near: Vec<String> = sim
                            .squads
                            .iter()
                            .filter_map(|g| {
                                let d = g.men.iter().filter(|m| m.hp > 0.0).map(|m| m.at.dist(door)).fold(f32::MAX, f32::min);
                                (d < 80.0).then(|| format!("{:?} {d:.0} m{}", g.state, if g.hostile { " hostile" } else { "" }))
                            })
                            .collect();
                        eprintln!(
                            "{kind:?} {seed} {}: morning: food {:.1} days, coal {}, ill {:.0}, body {:.1} °C, hp {:.0}, market open {} trading {}, contraband {}, asleep {}, slip {}, patrols near the door [{}]",
                            sim::clock::label(sim.hour), sim.food_days(), sim.inv.coal, sim.body.illness, sim.body.temp, sim.body.hp,
                            sim.market.open, sim.market_trading(), !sim.carried_contraband().is_empty(), sim.sleeping, sim.occ.slip, near.join(", ")
                        );
                    }
                    let open_from = sim::money::get().num("market", "open_from");
                    let room = &sim.interiors[idx];
                    let short = sim.food_days() < 7.0
                        || (sim.inv.coal < 4 && room.furniture < 6)
                        || (sim.body.illness > 20.0 && sim.inv.medicine == 0);
                    // Only if there is a way to pay: cash, things to sell, or the
                    // phone for the changer. (Or the hub's parcel.)
                    let can_pay = sim.purse.cash >= 20.0
                        || !sim.purse.carried.is_empty()
                        || !sim.purse.at_home.is_empty()
                        || (sim.occ.phone.has && sim.occ.phone.carried && sim.purse.bank >= 1.0)
                        || sim.aid_refusal().is_none();
                    // Not out while soldiers near the door are on to something
                    // ("there is movement outside"): a patrol that is shooting,
                    // or searching, fires at whoever it finds moving.
                    let door = sim.interiors[idx].front_door.outside;
                    let fight_outside = sim.squads.iter().any(|g| {
                        (g.hostile || g.state != sim::survival::SquadState::Patrol) && g.men.iter().any(|m| m.hp > 0.0 && m.at.dist(door) < 80.0)
                    });
                    if short
                        && !fight_outside
                        && can_pay
                        && day != last_trip_day
                        && sim.market_trading()
                        && t < open_from + 1.5
                        && !sim.sleeping
                        && sim.carried_contraband().is_empty()
                        && sim.body.temp > warm_enough
                        && sim.body.hp > 50.0
                    {
                        last_trip_day = day;
                        let before = counts(&sim);
                        let how = go_to_market(&mut sim, &city, &ground, &forces, routes, idx, log);
                        trips.count(how);
                        if log {
                            // What happened on the way: searches, checkpoints and
                            // detentions on this trip, and the change in suspicion.
                            let after = counts(&sim);
                            eprintln!(
                                "{kind:?} {seed} {}: trip {how:?}, cash ¥{:.0}, bank ¥{:.0}, food {} ({:.1} days), coal {}, water {}; on the way searched +{}, checkpoints +{}, detained +{}, suspicion {:+}",
                                sim::clock::label(sim.hour), sim.purse.cash, sim.purse.bank, sim.inv.food, sim.food_days(), sim.inv.coal, sim.inv.water,
                                after.1 - before.1, after.2 - before.2, after.4 - before.4, after.0 - before.0
                            );
                            if how != Walked::Arrived {
                                eprintln!("  last said: {}", sim.subtitle_en);
                            }
                        }
                        if how != Walked::Taken && !sim.dead {
                            sim.player_at = stove;
                            sim.player_floor = 0;
                        }
                        continue;
                    }
                }
                // Once the occupation starts: the gun and the radio go behind the cupboard.
                if hide && sim.assault_over && !sim.sleeping && !sim.carried_contraband().is_empty() {
                    if let Some(locker) = sim.interiors[idx].locker_at {
                        sim.player_at = locker;
                        let input = if kind == InteriorKind::PlayerHome {
                            SimInput { home: vec![HomeCmd::Hide], clock_running: true, ..Default::default() }
                        } else {
                            SimInput { interact_just_pressed: true, clock_running: true, ..Default::default() }
                        };
                        sim.tick(&city, &ground, &forces, &input, 0.1);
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
                if log && building(&sim) != seen_building {
                    let (k, w, r, d, tk, _) = building(&sim);
                    eprintln!("{kind:?} {seed} {}: building: knocks {k}, warnings {w}, reports {r}, dead {d}, taken {tk}: {}", sim::clock::label(sim.hour), sim.subtitle_en);
                    seen_building = building(&sim);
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
            let p = &sim.purse;
            let money = format!(
                "{} ({} / {} / {}) | {:.0} / {:.0} | {:.0} / {:.0} / {:.0} / {:.0} | {} / {} / {}",
                trips.went, trips.back, trips.taken, trips.late, p.cash, p.bank, p.spent, p.fees, p.sold, p.lost, p.bought_food, p.aid_parcels, p.water_trips
            );
            let pp = &sim.people;
            let people = format!(
                "{} / {} / {} | {} / {} / {} ({:.0}) | {} / {}",
                pp.living(), pp.deaths, pp.taken, pp.knocks, pp.warnings, pp.reports, pp.reported_suspicion, pp.given, pp.received
            );
            println!(
                "| {kind:?} | {seed} | {result} | {} | {} | {} / {:.0} / {:.0} | {slept:.1} | {} | {} / {} / {} / {} / {} | {room_lo:.1} / {room_hi:.1} | {min_temp:.1} | {ill_max:.0} | {} / {} / {} / {} / {} / {} | {money} | {people} | {ms:.0} |",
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

#[derive(Default)]
struct Trips {
    went: u32,
    back: u32,
    taken: u32,
    late: u32,
}

impl Trips {
    fn count(&mut self, how: Walked) {
        self.went += 1;
        match how {
            Walked::Arrived => self.back += 1,
            Walked::Taken => self.taken += 1,
            Walked::OutOfTime => self.late += 1,
            Walked::Dead => {}
        }
    }
}

/// Walk from where you stand to `to` along the streets, through any checkpoint
/// that has you in sight. OutOfTime if there is no way.
fn walk_to(sim: &mut WorldSim, city: &sim::city::City, ground: &Ground, forces: &Forces, routes: &Routes, to: P2) -> Walked {
    sim::route::go(sim, city, ground, forces, routes, to, 3.0)
}

/// Placed through a building's front door, in or out.
fn through_door(sim: &mut WorldSim, city: &sim::city::City, ground: &Ground, forces: &Forces, i: usize, inward: bool) {
    let d = &sim.interiors[i].front_door;
    sim.player_at = if inward { d.inside } else { d.outside };
    sim.player_floor = 0;
    sim.tick(city, ground, forces, &SimInput { clock_running: true, ..Default::default() }, 0.05);
}

fn press(sim: &mut WorldSim, city: &sim::city::City, ground: &Ground, forces: &Forces) {
    sim.tick(city, ground, forces, &SimInput { interact_just_pressed: true, clock_running: true, ..Default::default() }, 0.1);
}

/// Where to stand to deal with seller `k`: in front of the table, on the road side.
fn before_seller(sim: &WorldSim, ground: &Ground, k: usize) -> P2 {
    let at = sim.market.stalls[k].1;
    let f = sim.market.facing.get(k).copied().unwrap_or(0.0);
    let want = at.add(P2::new(f.cos(), f.sin()).mul(1.8));
    ground.snap_walkable(want, 0.45, 1.5).unwrap_or(want)
}

/// To seller `k` (a short walk along the tables).
fn to_seller(sim: &mut WorldSim, city: &sim::city::City, ground: &Ground, forces: &Forces, routes: &Routes, k: usize) -> Walked {
    let to = before_seller(sim, ground, k);
    if sim.player_at.dist(to) < 1.0 {
        return Walked::Arrived;
    }
    walk_to(sim, city, ground, forces, routes, to)
}

/// One morning's errand: (home for the things worth selling,) the market, the
/// hub, and back to the shelter. How it ended.
fn go_to_market(sim: &mut WorldSim, city: &sim::city::City, ground: &Ground, forces: &Forces, routes: &Routes, shelter: usize, log: bool) -> Walked {
    let e = sim::money::get();
    through_door(sim, city, ground, forces, shelter, false);
    macro_rules! go {
        ($w:expr) => {{
            let w = $w;
            if w != Walked::Arrived {
                return w;
            }
        }};
    }
    // The first time: home for what can be sold.
    if !sim.purse.at_home.is_empty() {
        if let Some(home) = sim.home_index() {
            if home != shelter {
                let door = sim.interiors[home].front_door.outside;
                go!(walk_to(sim, city, ground, forces, routes, door));
            }
            through_door(sim, city, ground, forces, home, true);
            if let Some(locker) = sim.interiors[home].locker_at {
                sim.player_at = locker;
                sim.tick(city, ground, forces, &SimInput { home: vec![HomeCmd::Belongings], clock_running: true, ..Default::default() }, 0.1);
            }
            through_door(sim, city, ground, forces, home, false);
        }
    }
    // To the market. The first seller is nearest the crossing.
    if sim.market.stalls.is_empty() {
        sim.place_stalls(city, ground);
    }
    if sim.market.stalls.is_empty() {
        return Walked::OutOfTime;
    }
    go!(to_seller(sim, city, ground, forces, routes, 0));
    if !sim.market_trading() {
        return Walked::OutOfTime;
    }
    // Sell what was brought from home.
    if let Some(k) = sim.seller(sim::money::Stall::Buyer) {
        if !sim.purse.carried.is_empty() {
            go!(to_seller(sim, city, ground, forces, routes, k));
            while !sim.purse.carried.is_empty() && sim.market_trading() {
                let n = sim.purse.carried.len();
                press(sim, city, ground, forces);
                if sim.purse.carried.len() == n {
                    break;
                }
            }
        }
    }
    // Cash from the bank, as much as the changer has for you today, if the
    // cash on you is short of what a week's shopping might cost.
    if let Some(k) = sim.seller(sim::money::Stall::Changer) {
        if sim.purse.cash < 1500.0 && sim.purse.bank >= 1.0 && sim.occ.phone.has && sim.occ.phone.carried {
            go!(to_seller(sim, city, ground, forces, routes, k));
            for _ in 0..8 {
                let c = sim.purse.cash;
                press(sim, city, ground, forces);
                if sim.purse.cash <= c || sim.purse.cash >= 1500.0 {
                    break;
                }
            }
        }
    }
    // What it needs, cheapest food per ration first; keeps a little cash back.
    let keep = 50.0;
    let mut wants: Vec<(usize, u32)> = Vec::new();
    let food: Vec<usize> = {
        let mut f: Vec<usize> = e.goods.iter().enumerate().filter(|(_, g)| g.gives == sim::money::Gives::Food).map(|(k, _)| k).collect();
        f.sort_by(|a, b| (sim.price_today(*a) / e.goods[*a].amount as f32).total_cmp(&(sim.price_today(*b) / e.goods[*b].amount as f32)));
        f
    };
    let id = |name: &str| e.goods.iter().position(|g| g.id == name);
    for g in food {
        wants.push((g, 99));
    }
    if let Some(c) = id("coal") {
        wants.push((c, 6));
    }
    if let Some(m) = id("medicine") {
        wants.push((m, if sim.inv.medicine == 0 { 1 } else { 0 }));
    }
    // Hand warmers, to stand a line in a cold hall after the walk.
    if let Some(w) = id("warmer") {
        wants.push((w, 3u32.saturating_sub(sim.inv.warmer)));
    }
    for (g, most) in wants {
        let Some(k) = sim.seller_of(g) else { continue };
        let mut bought = 0;
        let enough = |sim: &WorldSim, bought: u32| {
            let gives = e.goods[g].gives;
            bought >= most
                || (gives == sim::money::Gives::Food && sim.food_days() >= 14.0)
                || (gives == sim::money::Gives::Coal && sim.inv.coal >= 10)
        };
        if enough(sim, 0) || sim.market.stock.get(g).copied().unwrap_or(0) == 0 || sim.purse.cash < sim.price_today(g) + keep {
            continue;
        }
        go!(to_seller(sim, city, ground, forces, routes, k));
        while !enough(sim, bought) && sim.market_trading() && sim.purse.cash >= sim.price_today(g) + keep {
            let c = sim.purse.cash;
            press(sim, city, ground, forces);
            if sim.purse.cash >= c {
                break;
            }
            bought += 1;
        }
    }
    // The hub: water when the cans are low and the week is up, the parcel when
    // the desk would give it. Only if it is open by now (no standing at its door
    // in the cold) and the body is warm enough to stand a line in its hall.
    if let Some(hub) = sim.hub_place() {
        let water = sim.inv.water < 6 && sim.next_water_day().is_none();
        let aid = sim.aid_refusal().is_none();
        let leave_line = sim::occupation::get().num("filtration", "leave_line_c");
        let warm = |s: &WorldSim| s.body.temp > leave_line + 0.5;
        if sim.market.hub_open && sim.hub_working() && (water || aid) && (warm(sim) || sim.inv.warmer > 0) {
            let door = sim.interiors[hub].front_door.outside;
            go!(walk_to(sim, city, ground, forces, routes, door));
            through_door(sim, city, ground, forces, hub, true);
            // The parcel first: its line is the shorter, and it is food. Before
            // each line, hand warmers against the chest until the body is warm.
            let warm_up = |sim: &mut WorldSim| {
                for _ in 0..3 {
                    if sim.body.temp >= 36.4 || sim.inv.warmer == 0 {
                        break;
                    }
                    sim.tick(city, ground, forces, &SimInput { use_warmer: true, clock_running: true, ..Default::default() }, 0.1);
                }
            };
            let desks = sim.market.desks.clone();
            let hall_c = sim.interiors[hub].room_temp_c;
            for (which, wanted) in [(1usize, aid), (0usize, water)] {
                if !wanted || !sim.hub_working() || sim.dead {
                    continue;
                }
                let Some(at) = desks.get(which) else { continue };
                warm_up(sim);
                if !warm(sim) {
                    continue;
                }
                sim.player_at = *at;
                let t0 = sim.body.temp;
                press(sim, city, ground, forces);
                if log {
                    let desk = if which == 0 { "water" } else { "aid" };
                    eprintln!("  {desk} desk, hall {hall_c:.0} °C, body {t0:.1} to {:.1} °C, warmers left {}: {}", sim.body.temp, sim.inv.warmer, sim.subtitle_en);
                }
            }
            if sim.dead {
                return Walked::Dead;
            }
            through_door(sim, city, ground, forces, hub, false);
        }
    }
    if log {
        eprintln!("  at {}: {}", sim::clock::label(sim.hour), sim.subtitle_en);
    }
    // Home.
    let door = sim.interiors[shelter].front_door.outside;
    go!(walk_to(sim, city, ground, forces, routes, door));
    through_door(sim, city, ground, forces, shelter, true);
    Walked::Arrived
}
