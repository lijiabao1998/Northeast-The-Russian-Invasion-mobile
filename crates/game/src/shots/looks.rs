//! The models' pictures: both sides' vehicles drawn up on the ice, what is left
//! of them, the works and the parked cars, people from close by, and a shell.

use super::*;
use sim::{armour::Ending, survival::Pedestrian};

/// The map's way to the camera, and its way across the picture to the right.
fn ways() -> (P2, P2) {
    let eye = P2::new(sim::cutaway::EYE_OFFSET[0], -sim::cutaway::EYE_OFFSET[2]).norm();
    (eye, P2::new(-eye.y, eye.x))
}

/// Nobody about, a clear late morning.
fn quiet(sim: &mut WorldSim, hour: f32) {
    sim.squads.clear();
    sim.tanks.clear();
    sim.wrecks.clear();
    sim.pedestrians.clear();
    sim.hour = 24.0 + hour;
    sim.blackout = true;
    sim.weather_override = Some(Weather::Clear);
    sim.weather = Weather::Clear;
    sim.fog_density = 0.0;
    sim.sms = None;
    sim.alert_stage = 0;
    sim.radio_feed = None;
    sim.subtitle_ttl = 0.0;
    sim.player_anim = AnimState::Idle;
    sim.active_interior = None;
    sim.cutaway_interior = None;
    sim.player_floor = 0;
}

/// Open ice off the embankment, opposite the middle of the town.
fn ice(heihe: &crate::Heihe) -> P2 {
    let bank = &heihe.city.bank;
    let k = (0..bank.len()).min_by(|a, b| bank[*a].x.abs().total_cmp(&bank[*b].x.abs())).unwrap_or(0);
    bank[k].add(P2::new(0.0, 75.0))
}

/// A straight stretch of open road in the sun that runs across the picture,
/// nearest home: its middle and its way.
fn road(heihe: &crate::Heihe, sim: &WorldSim) -> (P2, P2) {
    let (eye, across) = ways();
    let (high, round) = crate::sky::sun(sim.hour);
    let (rise, round) = (high.to_radians().tan(), round.to_radians());
    let sun = P2::new(round.sin(), round.cos());
    let home = sim.interiors[sim.home_index().unwrap_or(0)].origin;
    sim.roads()
        .iter()
        .flat_map(|r| r.windows(2))
        .filter(|w| w[0].dist(w[1]) > 30.0 && w[1].sub(w[0]).norm().dot(across).abs() > 0.5)
        .map(|w| (w[0].lerp(w[1], 0.5), w[1].sub(w[0]).norm()))
        .filter(|(at, along)| {
            (-4..=4).all(|k| {
                let p = at.add(along.mul(k as f32 * 4.0));
                let clear = |to: P2, far: f32, up: f32| {
                    heihe.ground.trace(&[], sim::shot::Spot::new(p, 1.0), sim::shot::Spot::new(p.add(to.mul(far)), 1.0 + up)).clear(sim::shot::Kind::Look)
                };
                heihe.ground.free(p, 1.5) && clear(eye, 62.0, 45.0) && clear(sun, 130.0, 130.0 * rise)
            })
        })
        .min_by(|a, b| a.0.dist(home).total_cmp(&b.0.dist(home)))
        .unwrap_or((home, across))
}

fn soldier(id: u32, at: P2, facing: f32, speed: f32, low: bool) -> Soldier {
    Soldier {
        id, at, floor: 0, facing, hp: 65.0, optics: id % 2 == 0, shot_cd: 9.0, speed, phase: id as f32 * 0.9, in_cover: low, vault_t: 0.0, grenade_cd: 60.0,
    }
}

fn squad(id: u32, state: SquadState, men: Vec<Soldier>) -> Squad {
    let at = men[0].at;
    Squad {
        id, state, route_idx: 0, wp_idx: 0, wp_dir: 1, men, meter: 0.0, last_seen: at, lost_for: 0.0, timer: 60.0, ignore_for: 60.0, held_at: at, shouted: true,
        hostile: false, stuck_t: 0.0, last_lead_at: at, target: 0,
    }
}

fn fighter(id: u32, name: &'static str, at: P2, facing: f32, low: bool, aims: bool) -> MilitiaMember {
    MilitiaMember {
        id, name, at, floor: 0, facing, hp: 100.0, coat: Rgb { r: 0.3, g: 0.3, b: 0.35 }, order: MilitiaOrder::Hold(at), fire_cd: if aims { 60.0 } else { 0.0 },
        speed: 0.0, phase: id as f32, in_cover: low, vault_t: 0.0, downed: false, bleedout_s: 0.0, rescuing_id: None, rescue_progress: 0.0,
    }
}

/// `kinds` drawn up in rows of `per`, noses turned a little from the camera.
fn parade(sim: &mut WorldSim, forces: &sim::forces::Forces, at: P2, kinds: &[VehicleKind], per: usize, gap: (f32, f32)) {
    let (eye, across) = ways();
    let yaw = eye.y.atan2(eye.x) - 0.75;
    for (k, &kind) in kinds.iter().enumerate() {
        let (col, row) = ((k % per) as f32 - (per as f32 - 1.0) / 2.0, (k / per) as f32);
        sim.spawn_tank_wave_at(kind, at, forces);
        let t = sim.tanks.last_mut().unwrap();
        t.at = at.add(across.mul(col * gap.0)).sub(eye.mul((row - 0.5) * gap.1));
        t.waypoints.clear();
        t.hull_yaw = yaw;
        t.turret_yaw = yaw + [0.30, -0.22, 0.12, -0.36, 0.2][k % 5];
        t.locked_target = None;
        t.lock_timer = 0.0;
    }
}

pub fn scene(n: usize, heihe: &crate::Heihe, forces: &sim::forces::Forces, sim: &mut WorldSim, clock: &mut Clock, bursts: &mut Vec<ExplosionFx>) -> (P2, f32, Vec<TracerFx>) {
    let still = sim::survival::SimInput { clock_running: true, ..Default::default() };
    sim.hour = sim::survival::DAWN_HOUR + 0.001;
    sim.tick(&heihe.city, &heihe.ground, forces, &still, 0.05);
    quiet(sim, hm(11, 30));
    let (eye, across) = ways();
    use VehicleKind::*;
    let (pat, zoom) = match n {
        0 => {
            let at = ice(heihe);
            parade(sim, forces, at, &[T72B3, T80Bvm, T90M, T62M, Tos1A, Bmpt, Bmp3, Btr82A, Bmd4M, TigrM], 5, (9.0, 12.0));
            (at.add(eye.mul(14.0)), 1.12)
        }
        1 => {
            let at = ice(heihe);
            parade(sim, forces, at, &[Ztz99A, Ztz96B, Ztq15, Pgz09, Zbd04A, Zbl08, Csk181], 4, (9.4, 12.0));
            (at.add(eye.mul(14.0)), 1.25)
        }
        2 => {
            let at = ice(heihe);
            parade(sim, forces, at, &[T90M, Bmp3], 2, (8.2, 12.0));
            (at.add(eye.mul(9.0)), 2.7)
        }
        3 => {
            // The works a player can put up, in two rows.
            let at = ice(heihe);
            for (k, kind) in [
                BarricadeKind::Sandbag,
                BarricadeKind::IronGate,
                BarricadeKind::FireBarrel,
                BarricadeKind::DeadCar,
                BarricadeKind::Concrete,
                BarricadeKind::Trench,
                BarricadeKind::TarpDugout,
                BarricadeKind::BarbedWire,
            ]
            .into_iter()
            .enumerate()
            {
                let p = at.add(across.mul((k % 4) as f32 * 5.0 - 7.5)).sub(eye.mul((k / 4) as f32 * 6.0 - 3.0));
                sim.barricades.push(Barricade { at: p, kind, yaw: eye.y.atan2(eye.x) + 0.35, shoved: false, hp: 100.0 });
                if kind == BarricadeKind::FireBarrel {
                    sim.fire_barrels.push(p);
                }
            }
            (at.add(eye.mul(7.0)), 2.2)
        }
        4 => {
            let (mid, along) = road(heihe, sim);
            let yaw = along.y.atan2(along.x);
            for (k, (kind, ending)) in [(T72B3, Ending::Ammo), (T80Bvm, Ending::Burnt), (Btr82A, Ending::Burnt)].into_iter().enumerate() {
                sim.wrecks.push(VehicleWreck {
                    id: 900 + k as u32,
                    kind,
                    at: mid.add(along.mul(k as f32 * 10.0 - 10.0)),
                    hull_yaw: yaw + 0.25 - k as f32 * 0.2,
                    turret_yaw: yaw + 0.6,
                    smoke_ttl: if k == 1 { 60.0 } else { 0.0 },
                    ending,
                });
            }
            sim.craters.push(Crater { id: 701, at: mid.add(along.mul(6.4)).add(eye.mul(4.6)), radius: 2.6 });
            sim.craters.push(Crater { id: 702, at: mid.add(along.mul(-5.0)).sub(eye.mul(3.0)), radius: 1.8 });
            for k in 0..4 {
                let at = mid.add(along.mul(1.5 + k as f32 * 0.8)).add(eye.mul(2.2 + (k % 2) as f32 * 0.7));
                sim.blood_marks.push(BloodMark { id: 710 + k, at, yaw: yaw + k as f32, age: 5.0 });
            }
            (mid.add(eye.mul(4.5)), 1.9)
        }
        5 => {
            // A patrol going by, one kneeling, one aiming; militia across from them.
            let (mid, along) = road(heihe, sim);
            let look = eye.y.atan2(eye.x);
            let spot = |a: f32, b: f32| mid.add(along.mul(a)).add(eye.mul(b));
            sim.squads.push(squad(
                1,
                SquadState::Patrol,
                vec![
                    soldier(101, spot(-3.4, 0.0), look - 0.5, 0.0, false),
                    soldier(102, spot(-2.0, 0.5), look + 0.6, 0.0, true),
                    soldier(103, spot(-0.8, -0.4), look + 1.1, 0.0, false),
                ],
            ));
            sim.militia = vec![
                fighter(1, "老王", spot(0.9, 0.2), look - 0.3, false, true),
                fighter(2, "小周", spot(2.2, 0.6), look + 0.4, true, false),
                fighter(3, "李姐", spot(3.5, 0.0), look - 0.9, false, false),
            ];
            sim.player_facing = look;
            (mid.add(eye.mul(1.9)), 5.2)
        }
        6 => {
            let (mid, along) = road(heihe, sim);
            let look = eye.y.atan2(eye.x);
            for k in 0..5 {
                sim.pedestrians.push(Pedestrian {
                    id: 40 + k,
                    at: mid.add(along.mul(k as f32 * 1.3 - 2.6)).sub(eye.mul((k % 2) as f32 * 0.7)),
                    facing: look + [0.4, -0.7, 0.1, 0.9, -0.3][k as usize],
                    coat: Rgb { r: 0.4, g: 0.3, b: 0.3 },
                    female: k % 2 == 1,
                    path_idx: 0,
                    wp_idx: 0,
                    wp_dir: 1,
                    fled_for: 0.0,
                    hidden: false,
                    phase: k as f32 * 1.9,
                    speed: [0.0, 1.2, 1.3, 0.0, 1.1][k as usize],
                });
            }
            sim.player_facing = look + 0.3;
            (mid.add(eye.mul(1.8)), 5.2)
        }
        8 => {
            // Where most cars stand together in the open.
            let cars = &heihe.city.cars;
            let near = |p: P2| cars.iter().filter(|c| c.dist(p) < 15.0).count();
            let seen = |p: P2| {
                let far = p.add(eye.mul(62.0));
                heihe.ground.trace(&[], sim::shot::Spot::new(p, 1.0), sim::shot::Spot::new(far, 46.0)).clear(sim::shot::Kind::Look)
            };
            let at = cars.iter().copied().filter(|&p| seen(p)).max_by_key(|&p| near(p)).unwrap_or(sim.player_at);
            (at.add(eye.mul(5.5)), 2.4)
        }
        _ => {
            let (mid, along) = road(heihe, sim);
            // Three shells, the last of them only just down.
            for k in 0..3 {
                let at = mid.add(along.mul(k as f32 * 13.0 - 13.0));
                bursts.push(ExplosionFx { at, radius: 7.8, h: 0.0 });
                sim.craters.push(Crater { id: 701 + k, at, radius: 3.28 });
            }
            (mid.add(eye.mul(9.0)), 1.25)
        }
    };
    sim.inv.ammo = 0;
    sim.player_at = pat;
    clock.hour = sim.hour;
    clock.speed = 1.0;
    clock.blackout = sim.blackout;
    clock.fog = 0.0;
    clock.flashlight_on = sim.flashlight_on;
    (pat, zoom, Vec::new())
}
