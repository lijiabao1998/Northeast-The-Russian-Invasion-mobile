//! D3's pictures: the ring and the cross of a shot from upstairs, the label on a
//! vehicle with its track off, and the ways a vehicle ends.

use super::*;
use crate::gunnery::Pointed;
use sim::armour::Ending;
use sim::arsenal::{AtWeapon, PrimaryWeapon};
use sim::interior::FLOOR_H;
use sim::shot::{upper_windows, Kind};
use sim::walls::Side;

/// The four scenes: at an upstairs window with a soldier below; in the same room
/// behind its side wall; a rocket pointed at a T-72 that has lost a track and
/// burns; four wrecks.
pub fn scene(n: usize, heihe: &crate::Heihe, forces: &sim::forces::Forces, sim: &mut WorldSim, clock: &mut Clock, aim: &mut Option<Pointed>) -> (P2, f32, Vec<TracerFx>) {
    let still = sim::survival::SimInput { clock_running: true, ..Default::default() };
    sim.hour = sim::survival::DAWN_HOUR + 0.001;
    sim.tick(&heihe.city, &heihe.ground, forces, &still, 0.05);
    sim.squads.clear();
    sim.tanks.clear();
    sim.wrecks.clear();
    sim.hour = 24.0 + hm(11, 30);
    sim.blackout = true;
    sim.weather_override = Some(Weather::Clear);
    sim.weather = Weather::Clear;
    sim.fog_density = 0.0;
    sim.sms = None;
    sim.radio_feed = None;
    sim.subtitle_ttl = 0.0;
    sim.player_anim = AnimState::Idle;
    sim.inv.unlock_primary(PrimaryWeapon::Qbz191);
    sim.inv.active_primary = PrimaryWeapon::Qbz191;
    sim.inv.ammo = 90;
    let eye = P2::new(sim::cutaway::EYE_OFFSET[0], -sim::cutaway::EYE_OFFSET[2]).norm();
    let mut tracers = Vec::new();
    let (pat, zoom) = if n < 2 {
        let home = sim.interiors[sim.home_index().unwrap_or(0)].origin;
        let mut rooms: Vec<usize> = (0..sim.interiors.len())
            .filter(|&i| {
                let r = &sim.interiors[i];
                r.num_floors >= 2 && r.half_w >= 3.1 && r.v.dot(eye) < -0.6
            })
            .collect();
        rooms.sort_by(|a, b| sim.interiors[*a].origin.dist(home).total_cmp(&sim.interiors[*b].origin.dist(home)));
        let (i, at, man) = rooms
            .iter()
            .find_map(|&i| {
                let r = &sim.interiors[i];
                let (a, b) = upper_windows(r, Side::Front)[0];
                let at = r.to_world((a + b) * 0.5, 0.8);
                let man = r.to_world((a + b) * 0.5 + 3.0, -5.5);
                (heihe.ground.free(man, 0.5) && heihe.ground.clear_between(&sim.interiors, at, 1, man, 0, Kind::Shot)).then_some((i, at, man))
            })
            .expect("an upstairs window on open ground");
        let r = sim.interiors[i].clone();
        let pat = if n == 0 { at } else { r.to_world(-r.half_w + 1.1, r.depth * 0.42) };
        let target = if n == 0 { man } else { r.to_world(-r.half_w - 5.0, r.depth * 0.42) };
        let back = at.sub(man);
        sim.squads.push(Squad {
            target: 0,
            id: 1,
            state: SquadState::Patrol,
            route_idx: 0,
            wp_idx: 0,
            wp_dir: 1,
            men: [P2::default(), r.u.mul(2.6), r.u.mul(5.0)]
                .iter()
                .enumerate()
                .map(|(k, off)| Soldier {
                    id: 101 + k as u32, at: man.add(*off), floor: 0, facing: back.y.atan2(back.x), hp: 65.0, optics: false, shot_cd: 9.0,
                    speed: 0.0, phase: 0.0, in_cover: false, vault_t: 0.0, grenade_cd: 60.0,
                })
                .collect(),
            meter: 0.0,
            last_seen: man,
            lost_for: 0.0,
            timer: 4.0,
            ignore_for: 60.0,
            held_at: man,
            shouted: false,
            hostile: false,
            stuck_t: 0.0,
            last_lead_at: man,
        });
        sim.player_floor = 1;
        sim.active_interior = Some(i);
        sim.cutaway_interior = Some(i);
        sim.active_interior_name = r.name.clone();
        sim.current_room_temp = Some(r.room_temp_c);
        let d = target.sub(pat);
        sim.player_facing = d.y.atan2(d.x);
        sim.player_anim = AnimState::Aim;
        *aim = Some(Pointed { at: target, h: None, vehicle: None });
        if n == 0 {
            let gun = [pat.x, FLOOR_H + sim::shot::MUZZLE_M, -pat.y];
            let (a, b) = (Vec3::from_array(gun), Vec3::new(man.x, 1.3, -man.y));
            tracers.push(TracerFx { from: gun, to: a.lerp(b, 0.72).to_array(), friendly: true, muzzle: true, rocket: false });
        }
        (pat, 2.6)
    } else {
        // A straight stretch of open road running across the picture.
        let home = sim.interiors[sim.home_index().unwrap_or(0)].origin;
        let across = P2::new(eye.y, -eye.x);
        let mut roads: Vec<(P2, P2)> = sim
            .roads()
            .iter()
            .flat_map(|r| r.windows(2))
            .filter(|w| w[0].dist(w[1]) > 30.0 && w[1].sub(w[0]).norm().dot(across).abs() > 0.5)
            .map(|w| (w[0].lerp(w[1], 0.5), w[1].sub(w[0]).norm()))
            .filter(|(at, along)| {
                (-4..=4).all(|k| {
                    let p = at.add(along.mul(k as f32 * 4.0));
                    let from = sim::shot::Spot::new(p, 1.0);
                    let eye_at = sim::shot::Spot::new(p.add(eye.mul(62.0)), 46.0);
                    heihe.ground.free(p, 1.5) && heihe.ground.trace(&[], from, eye_at).clear(Kind::Look)
                })
            })
            .collect();
        roads.sort_by(|a, b| a.0.dist(home).total_cmp(&b.0.dist(home)));
        let (mid, along) = roads.first().copied().unwrap_or((home, across));
        sim.active_interior = None;
        sim.cutaway_interior = None;
        sim.player_floor = 0;
        if n == 2 {
            let pat = mid.add(along.mul(-13.0));
            sim.spawn_tank_wave_at(VehicleKind::T72B3, mid, forces);
            let t = &mut sim.tanks[0];
            t.at = mid;
            t.waypoints.clear();
            t.hull_yaw = along.y.atan2(along.x) + 1.15;
            t.turret_yaw = t.hull_yaw + 0.5;
            t.locked_target = None;
            t.hp *= 0.55;
            t.hurt = sim::armour::Hurt { stopped: true, track: true, gun_out: true, fire_s: 9.0, steady: true, ..Default::default() };
            let id = t.id;
            sim.inv.active_at = AtWeapon::Pf98;
            sim.inv.pf98 = 2;
            // Where the line from the tube meets its side.
            let from = sim::shot::Spot::on_floor(pat, 0, sim::shot::MUZZLE_M);
            let to = sim::shot::Spot::new(mid, 0.9);
            let t = &sim.tanks[0];
            let hit = sim::armour::ray(t.kind, t.at, t.hull_yaw, t.turret_yaw, from, to).map_or(to, |h| from.lerp(to, h.t));
            *aim = Some(Pointed { at: hit.at, h: Some(hit.h), vehicle: Some(id) });
            let d = mid.sub(pat);
            sim.player_facing = d.y.atan2(d.x);
            sim.player_anim = AnimState::Aim;
            (pat, 1.9)
        } else {
            let yaw = along.y.atan2(along.x);
            for (k, (kind, ending)) in [
                (VehicleKind::T72B3, Ending::Ammo),
                (VehicleKind::T90M, Ending::Left),
                (VehicleKind::Btr82A, Ending::Burnt),
            ]
            .into_iter()
            .enumerate()
            {
                sim.wrecks.push(VehicleWreck {
                    id: 900 + k as u32,
                    kind,
                    at: mid.add(along.mul(k as f32 * 10.0 - 10.0)),
                    hull_yaw: yaw + 0.25 - k as f32 * 0.2,
                    turret_yaw: yaw + 0.6,
                    smoke_ttl: if ending == Ending::Left { 0.0 } else { 60.0 },
                    ending,
                });
            }
            sim.inv.ammo = 0;
            (mid.add(eye.mul(4.5)), 2.0)
        }
    };
    sim.player_at = pat;
    clock.hour = sim.hour;
    clock.speed = 1.0;
    clock.blackout = true;
    clock.fog = 0.0;
    clock.flashlight_on = sim.flashlight_on;
    (pat, zoom, tracers)
}
