//! The river front: the promenade's wall with its lanterns and flags, the lamps, the wire
//! at the edge of the ice and the towers that watch it, the park with its pavilions, and
//! the boat house of the 镜泊湖. The wall is drawn after a photograph of 2010, the boat
//! after one of 2013 (docs/HEIHE_LOOK_SOURCES.md).

use super::central::border_stone;
use super::fittings::{bench, closed, flag, flagpole, globes, lattice, life_belt, notice, plate, rubble, spread, Spot};
use super::*;
use crate::facade::{notice as words, seen, Wall};
use crate::soup::v3::{add, cross, norm, times, V};
use crate::surface::Window;
use std::f32::consts::{FRAC_PI_4, PI, TAU};

/// The eastings where steps go down to the ice; the hovercraft run up the first of them.
const STEPS: [f32; 3] = [-95.0, 18.0, 195.0];
/// How far to either side of them the wall stands open.
const OPEN: f32 = 4.6;

pub(super) fn front(city: &City, pal: &Palette, scene: &mut Scene) {
    if city.bank.len() < 2 {
        return;
    }
    let boat = boat_house(city, pal, scene);
    let steps = STEPS.map(|x| P2::new(x, city.bank_y(x)));
    let open = |p: P2| steps.iter().any(|g| p.dist(*g) < OPEN) || p.dist(boat) < 2.6;
    wall(city, pal, scene, &open);
    wire(city, pal, &mut scene.props, &open);
    for at in steps {
        let dir = nearest_bank_dir(&city.bank, at);
        stairs(&mut scene.props, pal, Spot::new(at, dir));
    }
    along(&offset(&city.bank, 8.2), 26.0, |p, dir| {
        if !building_near(city, p, 1.5) {
            globes(scene, pal, Spot::new(p, dir), 4.55, &[-0.58, 0.58]);
        }
    });
    // Ice pushed up against the bank, gone once the river is open.
    let ice = pal.get_or("shore_ice", pal.get("river_ice"));
    let berth = berth(city);
    let mut id = 0i64;
    along(&offset(&city.bank, -5.5), 14.0, |p, _| {
        id += 1;
        let d = p.sub(berth.at);
        let moored = d.dot(berth.x).abs() < HALF_LONG + 2.6 && d.dot(berth.y()).abs() < HALF_WIDE + 2.6;
        if hash01(id * 31, 3) < 0.62 && !open(p.add(P2::new(0.0, -4.0))) && !moored {
            shoved(&mut scene.props, pal, p, ice, id);
        }
    });
    park(city, pal, scene);
    for (hc, yaw) in [(P2::new(-95.0, 86.0), 0.55f32), (P2::new(-115.0, 96.0), 0.73)] {
        // On the ice, its skirt let down.
        scene.landmarks.push(Landmark { model: "hovercraft", at: hc, up: -0.04, dir: P2::new(yaw.cos(), yaw.sin()) });
    }
}

/// The wall along the promenade: cream slabs, a coping, posts of split stone with a
/// lantern on each, and a white rail over it.
fn wall(city: &City, pal: &Palette, scene: &mut Scene, open: &impl Fn(P2) -> bool) {
    let cream = pal.get("embankment_parapet");
    let (dark, white, green) = (pal.get("granite_dark"), pal.get("wheel_white"), lantern_green(pal));
    for (r, run) in closed(&offset(&city.bank, 0.9), open).iter().enumerate() {
        let s = &mut scene.props;
        s.pen(Surface::Plaster, 0.9, 0.55);
        s.sweep(run, &[(0.17, 0.13), (0.17, 0.93)], cream);
        s.sweep(run, &[(-0.17, 0.93), (-0.17, 0.0)], cream);
        s.sweep(run, &[(0.17, 0.93), (0.215, 0.93), (0.215, 1.0), (-0.215, 1.0), (-0.215, 0.93)], cream.mix(white, 0.25));
        s.pen(Surface::Concrete, 0.9, 0.6);
        s.sweep(run, &[(0.205, 0.0), (0.205, 0.12), (0.17, 0.13)], dark);
        // The joints between its slabs.
        s.plain();
        let joint = cream.mix(dark, 0.45);
        s.sweep(run, &[(0.1735, 0.545), (0.1735, 0.562)], joint);
        for (at, dir) in spread(run, 2.45) {
            let spot = Spot::new(at, dir);
            let c = |x: f32, up: f32| spot.v((x, -0.1735, up));
            s.quad([c(-0.008, 0.13), c(0.008, 0.13), c(0.008, 0.93), c(-0.008, 0.93)], world_dir(dir.right()), joint);
        }
        let posts = spread(run, 10.0);
        // The rail on its brackets.
        s.pen(Surface::Plain, 0.85, 0.0);
        let rail: Vec<(V, f32)> = run.iter().map(|&p| (world(p, 1.27), 0.048)).collect();
        s.pipe(&rail, 6, |_| white);
        for (at, dir) in spread(run, 3.33) {
            if posts.iter().any(|(p, _)| p.dist(at) < 0.8) {
                continue;
            }
            let spot = Spot::new(at, dir);
            spot.bent(s, &[(0.0, -0.055, 1.0), (0.0, -0.085, 1.10), (0.0, 0.0, 1.21), (0.0, 0.085, 1.10), (0.0, 0.055, 1.0)], 0.020, 4, green);
        }
        for (k, (at, dir)) in posts.into_iter().enumerate() {
            post(scene, pal, Spot::new(at, dir), r as i64 * 1000 + k as i64);
        }
    }
}

fn lantern_green(pal: &Palette) -> Rgb {
    pal.get("dome_green").mix(pal.get("rail_iron"), 0.72)
}

/// One of the wall's posts, `spot` running along the wall.
fn post(scene: &mut Scene, pal: &Palette, spot: Spot, id: i64) {
    let stone = pal.get("promenade_stone");
    let ring = |r: f32, up: f32| [(-r, -r), (r, -r), (r, r), (-r, r)].map(|(x, y)| spot.v((x, y, up)));
    let (foot, head) = (ring(0.40, 0.0), ring(0.30, 1.40));
    let s = &mut scene.props;
    for (i, out) in [spot.y().mul(-1.0), spot.x, spot.y(), spot.x.mul(-1.0)].into_iter().enumerate() {
        let j = (i + 1) % 4;
        let q = [foot[i], foot[j], head[j], head[i]];
        if seen(out) {
            rubble(s, q, pal, id * 4 + i as i64);
        } else {
            s.pen(Surface::Concrete, 0.0, 0.4);
            s.panel(q, stone);
        }
    }
    s.pen(Surface::Concrete, 0.9, 0.5);
    spot.boxed(s, (0.0, 0.0, 1.40), [0.50, 0.10, 0.50], stone.mix(pal.get("granite_dark"), 0.7));
    spot.block(s, (0.0, 0.0, 1.50), [0.84, 0.14, 0.84], 0.025, stone);
    // The lantern on it, in its cage.
    let green = lantern_green(pal);
    s.pen(Surface::Plain, 0.9, 0.0);
    s.turned(spot.at, &[(1.64, 0.19), (1.68, 0.19), (1.70, 0.13)], 8, green);
    for up in [1.80f32, 1.94] {
        let hoop: Vec<(V, f32)> = (0..=10)
            .map(|k| {
                let a = k as f32 / 10.0 * TAU;
                (spot.v((0.172 * a.cos(), 0.172 * a.sin(), up)), 0.013)
            })
            .collect();
        s.pipe(&hoop, 3, |_| green);
    }
    for k in 0..5 {
        let (y, x) = (k as f32 / 5.0 * TAU).sin_cos();
        spot.rod(s, (0.172 * x, 0.172 * y, 1.68), (0.172 * x, 0.172 * y, 1.95), 0.013, 3, green);
    }
    scene.lamp_glow.turned(spot.at, &[(1.69, 0.12), (1.74, 0.148), (1.95, 0.148), (2.03, 0.105), (2.07, 0.0)], 10, pal.get("embankment_parapet"));
    // On some of them a flag, put there for a holiday and never taken in.
    let t = |salt: u32| hash01(id, salt);
    if t(8440) < 0.42 {
        let s = &mut scene.props;
        s.plain();
        let cloth = pal.get(["flag_blue", "flag_pink", "flag_green", "medallion_red"][(t(8441) * 3.99) as usize]);
        let lean = (0.10 + 0.10 * t(8442), 0.06);
        let (a, b) = ((0.18, 0.20, 1.64), (0.18 + lean.0, 0.20 + lean.1, 3.55));
        spot.rod(s, a, b, 0.014, 4, pal.get("bench_wood"));
        flag(s, spot.v((b.0, b.1, b.2 - 0.04)), P2::new(0.93, 0.37), (1.15, 0.78), cloth, id);
    }
    scene.props.plain();
}

/// The wire at the edge of the ice: posts with two arms, strands between them, a roll of
/// razor wire in the arms, and a board every so often.
fn wire(city: &City, pal: &Palette, s: &mut Soup, open: &impl Fn(P2) -> bool) {
    let (steel, iron) = (Rgb { r: 0.34, g: 0.38, b: 0.35 }, pal.get("rail_iron"));
    let strand = iron.mix(pal.get("wheel_white"), 0.28);
    let mut count = 0;
    for run in closed(&offset(&city.bank, -1.6), open) {
        let posts: Vec<Spot> = spread(&run, 4.0).into_iter().map(|(at, dir)| Spot::new(at, dir)).collect();
        for (k, &spot) in posts.iter().enumerate() {
            count += 1;
            s.pen(Surface::Plain, 0.9, 0.0);
            spot.boxed(s, (0.0, 0.0, 0.0), [0.075, 2.20, 0.075], steel);
            for side in [-1.0f32, 1.0] {
                spot.rod(s, (0.0, 0.0, 2.14), (0.0, side * 0.42, 2.58), 0.022, 4, steel);
            }
            if k == 0 || k + 1 == posts.len() {
                // The last one is stayed.
                let back = if k == 0 { 1.1 } else { -1.1 };
                spot.rod(s, (0.0, 0.0, 1.75), (back, 0.0, 0.05), 0.026, 4, steel);
            }
            s.plain();
            let Some(&next) = posts.get(k + 1) else { continue };
            for up in [0.30f32, 0.66, 1.02, 1.38, 1.74, 2.10] {
                s.thread(spot.v((0.0, 0.0, up)), next.v((0.0, 0.0, up)), 0.016, strand);
            }
            for side in [-1.0f32, 1.0] {
                s.thread(spot.v((0.0, side * 0.38, 2.54)), next.v((0.0, side * 0.38, 2.54)), 0.016, strand);
            }
            // The roll: a loop every half metre, lying in the arms.
            let long = spot.at.dist(next.at);
            let turns = (long / 0.52).round().max(1.0);
            const ROUND: usize = 7;
            let at = |i: usize| {
                let t = i as f32 / (turns * ROUND as f32);
                let a = i as f32 / ROUND as f32 * TAU + count as f32;
                let p = spot.at.lerp(next.at, t).add(spot.y().mul(0.25 * a.cos()));
                world(p, 2.66 + 0.25 * a.sin() - 0.10 * (PI * t).sin())
            };
            for i in 0..turns as usize * ROUND {
                s.thread(at(i), at(i + 1), 0.015, strand);
            }
            if count % 9 == 4 {
                let (yellow, white) = (pal.get("road_line_yellow"), pal.get("tile_white"));
                let mid = Spot::new(spot.at.lerp(next.at, 0.5), next.at.sub(spot.at));
                let (word, board, ink) = if count % 2 == 0 { ("禁止下江", yellow, 2) } else { ("严禁越界", white, 2) };
                s.pen(Surface::Plain, 0.9, 0.0);
                mid.boxed(s, (0.0, 0.0, 1.16), [1.46, 0.42, 0.02], steel);
                s.plain();
                let c = |x: f32, up: f32| mid.v((x, -0.016, up));
                s.sign([c(-0.71, 1.18), c(0.71, 1.18), c(0.71, 1.56), c(-0.71, 1.56)], world_dir(mid.y().mul(-1.0)), board, words(word), ink, false, 1);
            }
        }
    }
}

/// One of the ways down to the ice: low cheeks of stone on either side of broad treads,
/// a board that forbids it and a life belt. `spot` runs along the bank.
fn stairs(s: &mut Soup, pal: &Palette, spot: Spot) {
    let (grey, dark) = (pal.get("granite_paving"), pal.get("granite_dark"));
    s.pen(Surface::Stone, 0.75, 0.6);
    for (k, up) in [0.15f32, 0.10, 0.055].into_iter().enumerate() {
        spot.block(s, (0.0, -0.55 + k as f32 * 0.62, 0.0), [OPEN * 2.0 - 0.9, up, 0.62], 0.015, if k % 2 == 0 { grey } else { grey.mix(dark, 0.35) });
    }
    for side in [-1.0f32, 1.0] {
        spot.block(s, (side * (OPEN - 0.25), 0.55, 0.0), [0.42, 0.44, 2.9], 0.03, dark);
    }
    s.plain();
    notice(s, pal, spot.by(-OPEN - 1.6, -2.1), (1.7, 0.52), words("禁止下江"), pal.get("tile_white"), 2);
    life_belt(s, pal, spot.by(OPEN + 1.2, -1.75));
}

/// Plates of ice leaning on each other at the bank.
fn shoved(s: &mut Soup, pal: &Palette, at: P2, ice: Rgb, id: i64) {
    if ice.is_none() {
        return;
    }
    let deep = ice.mix(pal.get("river_ice_dark"), 0.55);
    let plates = 2 + (hash01(id, 8450) * 3.2) as i64;
    for k in 0..plates {
        let h = |salt: u32| hash01(id * 13 + k, salt);
        let (lean, way) = (0.10 + 0.62 * h(8451) * h(8452), h(8453) * TAU);
        let (r, thick) = (0.55 + 0.85 * h(8454), 0.09 + 0.17 * h(8455));
        let n = [lean.sin() * way.cos(), lean.cos(), -lean.sin() * way.sin()];
        let u = norm(cross(n, [way.sin(), 0.0, way.cos()]));
        let v = cross(n, u);
        // Its lower edge is frozen in.
        let mid = world(at.add(P2::new((h(8456) - 0.5) * 2.2, (h(8457) - 0.5) * 1.6)), thick * 0.4 + r * lean.sin() * 0.62);
        let corners = 5 + (h(8458) * 2.9) as usize;
        let top: Vec<V> = (0..corners)
            .map(|i| {
                let a = (i as f32 + 0.55 * hash01(id * 13 + k, 8460 + i as u32)) / corners as f32 * TAU;
                let r = r * (0.72 + 0.42 * hash01(id * 13 + k, 8470 + i as u32));
                add(mid, add(times(u, -r * a.cos()), times(v, r * a.sin())))
            })
            .collect();
        s.pen(Surface::Plain, 0.62, 0.0);
        let flat = add(top[1], times(top[0], -1.0));
        let turned = crate::soup::v3::dot(cross(flat, add(top[2], times(top[0], -1.0))), n) < 0.0;
        for i in 0..corners {
            let j = (i + 1) % corners;
            let (a, b) = if turned { (top[j], top[i]) } else { (top[i], top[j]) };
            s.tri([mid, a, b], n, ice.mix(pal.get("snow"), 0.30));
            let under = |p: V| add(p, times(n, -thick));
            s.panel([under(a), under(b), b, a], deep);
        }
    }
    s.plain();
}

/// The park behind the promenade: its trees and benches, the pavilions, the monument of
/// the border guards and their towers.
fn park(city: &City, pal: &Palette, scene: &mut Scene) {
    let mother = city.landmarks.iter().find(|l| l.kind == "sculpture").map(|l| l.at).unwrap_or(P2::new(0.0, 0.0));
    let walk = park_walk(city);
    for (band, (far, every)) in [(15.0f32, 16.0f32), (30.0, 18.0), (44.0, 22.0)].into_iter().enumerate() {
        let mut t = 0i64;
        along(&offset(&city.bank, far), every, |p, dir| {
            t += 1;
            if p.dist(mother) < 28.5 || building_near(city, p, 3.2) {
                return;
            }
            let on_road = city.roads.iter().any(|r| dist_to_poly_local(p, &r.line) < r.width * 0.5 + 1.8);
            if on_road || dist_to_poly_local(p, &walk) < PARK_WALK_W * 0.5 + 1.3 {
                return;
            }
            scene.trees.push(trees::in_park(p, t * 73 + band as i64 * 131));
            if band == 0 && t % 3 == 0 {
                // It looks out over the river.
                bench(&mut scene.props, pal, Spot::new(p.add(dir.mul(2.5)), dir.mul(-1.0)), 1.7);
            }
        });
    }
    for near in [P2::new(-118.0, 26.0), P2::new(160.0, -92.0)] {
        pavilion(&mut scene.props, pal, clear_park_spot(city, near));
    }
    let stone = P2::new(-22.0, 18.0);
    border_stone(&mut scene.props, pal, Spot::new(stone, P2::new(1.0, 0.0)), 2.75);
    for (k, side) in [-2.5f32, 2.5].into_iter().enumerate() {
        flagpole(&mut scene.props, pal, stone.add(P2::new(side, -0.5)), 7.0, P2::new(0.93, 0.37), 61 + k as i64);
    }
    for near in [P2::new(-145.0, 58.0), P2::new(215.0, -82.0)] {
        let at = clear_park_spot(city, near);
        watchtower(&mut scene.props, pal, Spot::new(at, nearest_bank_dir(&city.bank, at)));
    }
}

/// An eight-sided pavilion with two roofs, one over the other.
fn pavilion(s: &mut Soup, pal: &Palette, at: P2) {
    let (grey, dark) = (pal.get("granite_paving"), pal.get("granite_dark"));
    let (red, gold) = (pal.get("medallion_red").mix(pal.get("mother_plinth"), 0.35), pal.get("road_line_yellow"));
    let (tile, blue) = (pal.get("dome_green").mix(pal.get("rail_iron"), 0.25), pal.get("awning_teal").mix(pal.get("plate_blue"), 0.35));
    let corner = |k: usize, r: f32| {
        let a = k as f32 * FRAC_PI_4;
        at.add(P2::new(a.cos(), a.sin()).mul(r))
    };
    // Its terrace, and steps up to it on two sides.
    s.pen(Surface::Stone, 0.85, 0.4);
    s.faceted(at, &[(0.0, 4.52), (0.10, 4.52), (0.10, 4.40), (0.38, 4.40), (0.42, 4.36)], 8, 0.0, dark);
    s.pen(Surface::Slabs, 0.45, 0.5);
    let floor = s.pos.len();
    s.flat(&(0..8).map(|k| corner(k, 4.36)).collect::<Vec<_>>(), 0.42, grey);
    s.roofed(floor);
    const DOORS: [usize; 2] = [2, 6];
    for k in DOORS {
        let side = Spot::new(corner(k, 4.40).lerp(corner(k + 1, 4.40), 0.5), corner(k + 1, 1.0).sub(corner(k, 1.0)));
        s.pen(Surface::Stone, 0.7, 0.6);
        for (i, up) in [0.28f32, 0.14].into_iter().enumerate() {
            side.block(s, (0.0, -0.17 - 0.34 * i as f32, 0.0), [1.9, up, 0.34], 0.015, grey);
        }
    }
    for k in 0..8 {
        let col = corner(k, 3.4);
        s.pen(Surface::Stone, 0.8, 0.3);
        s.turned(col, &[(0.42, 0.21), (0.54, 0.22), (0.62, 0.17)], 8, grey);
        s.pen(Surface::Plain, 0.0, 0.0);
        s.turned(col, &[(0.60, 0.135), (3.50, 0.12)], 8, red);
        let next = corner(k + 1, 3.4);
        let side = Spot::new(col.lerp(next, 0.5), next.sub(col));
        let half = col.dist(next) * 0.5;
        // Painted beams from column to column, and the open work that hangs from them.
        side.boxed(s, (0.0, 0.0, 3.16), [half * 2.0, 0.30, 0.16], blue);
        for up in [3.18f32, 3.42] {
            side.boxed(s, (0.0, 0.0, up), [half * 2.0, 0.022, 0.175], gold);
        }
        for x in [-0.5f32, 0.0, 0.5] {
            side.boxed(s, (x * half, 0.0, 3.24), [0.34, 0.14, 0.172], if x == 0.0 { red } else { tile });
        }
        side.boxed(s, (0.0, 0.0, 2.90), [half * 2.0, 0.035, 0.05], red);
        let mut x = -half + 0.22;
        while x < half - 0.15 {
            side.boxed(s, (x, 0.0, 2.93), [0.03, 0.23, 0.04], red);
            x += 0.21;
        }
        // Under the eaves the brackets that carry them.
        for x in [-0.72f32, -0.24, 0.24, 0.72] {
            side.boxed(s, (x * half, -0.10, 3.46), [0.13, 0.11, 0.40], tile);
            side.boxed(s, (x * half, -0.18, 3.56), [0.22, 0.08, 0.62], blue);
        }
        if DOORS.contains(&k) {
            continue;
        }
        // A seat all the way round, its back leaning out over the edge.
        s.pen(Surface::Plain, 0.35, 0.0);
        side.boxed(s, (0.0, 0.0, 0.84), [half * 2.0, 0.05, 0.38], red);
        side.boxed(s, (0.0, 0.0, 0.42), [half * 2.0, 0.42, 0.05], red.mix(dark, 0.25));
        side.rod(s, (-half, -0.40, 1.36), (half, -0.40, 1.36), 0.03, 5, red);
        let mut x = -half + 0.15;
        while x < half - 0.1 {
            side.bent(s, &[(x, -0.17, 0.88), (x, -0.22, 1.10), (x, -0.40, 1.36)], 0.014, 3, red);
            x += 0.19;
        }
    }
    let roof = |s: &mut Soup, (r0, h0): (f32, f32), (r1, h1): (f32, f32), lift: f32| {
        s.pen(Surface::Steel, 1.0, 0.1);
        hollow_roof(s, at, (r0, h0), (r1, h1), lift, tile);
        s.pen(Surface::Plain, 0.8, 0.0);
        for k in 0..8 {
            let (dy, dx) = (k as f32 * FRAC_PI_4).sin_cos();
            let mut hip: Vec<(V, f32)> = (0..=6)
                .map(|i| {
                    let v = 1.0 - i as f32 / 6.0;
                    let (r, h) = hip_at((r0, h0), (r1, h1), lift, v);
                    (world(at.add(P2::new(dx, dy).mul(r)), h + 0.05), 0.075)
                })
                .collect();
            let (r, h) = hip_at((r0, h0), (r1, h1), lift, 0.0);
            hip.push((world(at.add(P2::new(dx, dy).mul(r + 0.20)), h + 0.20), 0.035));
            s.pipe(&hip, 5, |_| gold.mix(tile, 0.25));
        }
    };
    roof(s, (4.85, 3.62), (2.35, 4.75), 0.42);
    // The drum between the two roofs, with its lattice windows.
    s.pen(Surface::Plain, 0.0, 0.0);
    s.faceted(at, &[(4.55, 2.30), (5.40, 2.30)], 8, 0.0, red);
    for k in 0..8 {
        let side = Spot::new(corner(k, 2.30).lerp(corner(k + 1, 2.30), 0.5), corner(k + 1, 1.0).sub(corner(k, 1.0)));
        if !seen(side.y().mul(-1.0)) {
            continue;
        }
        side.boxed(s, (0.0, 0.0, 4.80), [1.44, 0.36, 0.05], pal.get("central_cream"));
        for x in -4..=4 {
            side.boxed(s, (x as f32 * 0.16, 0.0, 4.80), [0.022, 0.36, 0.07], red);
        }
        side.boxed(s, (0.0, 0.0, 4.97), [1.44, 0.022, 0.07], red);
        side.boxed(s, (0.0, 0.0, 5.20), [1.76, 0.16, 0.08], blue);
    }
    roof(s, (3.20, 5.34), (0.20, 7.45), 0.34);
    s.pen(Surface::Plain, 0.5, 0.0);
    s.turned(at, &[(7.36, 0.26), (7.50, 0.30), (7.62, 0.15), (7.78, 0.24), (7.96, 0.24), (8.08, 0.09), (8.20, 0.14), (8.32, 0.12), (8.52, 0.0)], 10, gold);
    s.plain();
    // Its name, over the way in that is seen.
    let side = Spot::new(corner(6, 3.4).lerp(corner(7, 3.4), 0.5), corner(7, 1.0).sub(corner(6, 1.0)));
    let out = world_dir(side.y().mul(-1.0));
    let c = |x: f32, up: f32| side.v((x, -0.14, up));
    side.boxed(s, (0.0, -0.10, 2.86), [1.46, 0.50, 0.05], gold);
    s.sign([c(-0.69, 2.90), c(0.69, 2.90), c(0.69, 3.32), c(-0.69, 3.32)], out, pal.get("plate_blue").mix(pal.get("rail_iron"), 0.45), words("望江亭"), 1, false, 2);
}

/// How far out and how high a hip of `hollow_roof` is: `v` from the eaves up.
fn hip_at((r0, h0): (f32, f32), (r1, h1): (f32, f32), lift: f32, v: f32) -> (f32, f32) {
    let raised = (1.0 - v) * (1.0 - v);
    ((r0 + (r1 - r0) * v) * (1.0 + 0.06 * raised), h0 + (h1 - h0) * v.powf(1.55) + lift * raised)
}

/// Eight slopes hollowed like a sail, the corners of their eaves lifted: from `eaves` up
/// to `top`, each how far from the middle its corners are and how high.
fn hollow_roof(s: &mut Soup, at: P2, eaves: (f32, f32), top: (f32, f32), lift: f32, colour: Rgb) {
    const U: usize = 10;
    const V_: usize = 6;
    let ((r0, h0), (r1, h1)) = (eaves, top);
    let uv = s.pen.uv();
    for k in 0..8 {
        let dir = |k: f32| P2::new((k * FRAC_PI_4).cos(), (k * FRAC_PI_4).sin());
        let (a, b, mid) = (dir(k as f32), dir(k as f32 + 1.0), dir(k as f32 + 0.5));
        let base = s.pos.len() as u32;
        for j in 0..=V_ {
            let v = j as f32 / V_ as f32;
            let steep = (h1 - h0) * 1.55 * v.max(0.02).powf(0.55) / ((r0 - r1) * 0.924);
            let l = steep.hypot(1.0);
            for i in 0..=U {
                let u = i as f32 / U as f32;
                let raised = (2.0 * u - 1.0).abs().powi(3) * (1.0 - v) * (1.0 - v);
                let p = a.lerp(b, u).mul((r0 + (r1 - r0) * v) * (1.0 + 0.06 * raised));
                s.pos.push(world(at.add(p), h0 + (h1 - h0) * v.powf(1.55) + lift * raised));
                s.nor.push([mid.x * steep / l, 1.0 / l, -mid.y * steep / l]);
                s.col.push(crate::soup::linear(colour));
                s.uv.push(uv);
            }
        }
        let row = U as u32 + 1;
        for j in 0..V_ as u32 {
            for i in 0..U as u32 {
                let p = base + j * row + i;
                s.idx.extend([p, p + 1, p + row + 1, p, p + row + 1, p + row]);
            }
        }
        // The edge of the eaves.
        for i in 0..U {
            let (p, q) = (s.pos[base as usize + i], s.pos[base as usize + i + 1]);
            let down = |v: V| [v[0], v[1] - 0.11, v[2]];
            s.panel([down(p), down(q), q, p], colour.mix(Rgb { r: 0.1, g: 0.1, b: 0.1 }, 0.35));
        }
    }
}

/// A tower of the border guards, `spot` running along the bank.
fn watchtower(s: &mut Soup, pal: &Palette, spot: Spot) {
    let (steel, olive) = (Rgb { r: 0.34, g: 0.38, b: 0.35 }, Rgb { r: 0.24, g: 0.30, b: 0.22 });
    let (grey, white, iron) = (pal.get("granite_paving"), pal.get("wheel_white"), pal.get("rail_iron"));
    s.pen(Surface::Concrete, 0.85, 0.5);
    for (x, y) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        spot.block(s, (x * 1.42, y * 1.42, 0.0), [0.66, 0.34, 0.66], 0.03, grey);
    }
    s.pen(Surface::Plain, 0.7, 0.0);
    let level = |up: f32| {
        let r = 1.42 - (up - 0.3) / 5.1 * 0.30;
        [(-r, -r), (r, -r), (r, r), (-r, r)].map(|(x, y)| spot.v((x, y, up)))
    };
    lattice(s, &[0.3, 2.0, 3.7, 5.36].map(level), (0.060, 0.026), true, steel);
    // The ladder, on the side away from the river, in its hoops.
    for x in [-0.22f32, 0.22] {
        spot.rod(s, (x, -1.66, 0.1), (x, -1.66, 6.35), 0.022, 4, steel);
    }
    for k in 0..17 {
        let up = 0.35 + k as f32 * 0.31;
        spot.rod(s, (-0.22, -1.66, up), (0.22, -1.66, up), 0.014, 3, steel);
    }
    for k in 0..4 {
        let up = 2.5 + k as f32 * 0.85;
        spot.bent(s, &[(-0.22, -1.66, up), (-0.34, -1.95, up), (-0.18, -2.24, up), (0.18, -2.24, up), (0.34, -1.95, up), (0.22, -1.66, up)], 0.014, 3, steel);
    }
    for x in [-0.30f32, 0.0, 0.30] {
        spot.rod(s, (x, if x == 0.0 { -2.26 } else { -2.0 }, 2.5), (x, if x == 0.0 { -2.26 } else { -2.0 }, 5.05), 0.011, 3, steel);
    }
    // The platform and its rail.
    s.pen(Surface::Plain, 0.9, 0.0);
    spot.boxed(s, (0.0, 0.0, 5.36), [3.36, 0.13, 3.36], steel.mix(iron, 0.4));
    let around = [(-1.64f32, -1.64f32), (1.64, -1.64), (1.64, 1.64), (-1.64, 1.64)];
    for i in 0..4 {
        let ((ax, ay), (bx, by)) = (around[i], around[(i + 1) % 4]);
        for up in [5.98f32, 6.46] {
            spot.rod(s, (ax, ay, up), (bx, by, up), 0.020, 4, steel);
        }
        for t in [0.0f32, 0.34, 0.66] {
            let (x, y) = (ax + (bx - ax) * t, ay + (by - ay) * t);
            spot.rod(s, (x, y, 5.49), (x, y, 6.46), 0.022, 4, steel);
        }
    }
    // The cabin.
    let (foot, sill, head, eave) = (5.49, 6.42, 7.32, 7.72);
    let r = 1.15;
    let corners = [spot.p(-r, -r), spot.p(r, -r), spot.p(r, r), spot.p(-r, r)];
    for i in 0..4 {
        let mut w = Wall::between(corners[i], corners[(i + 1) % 4], s);
        w.soup.pen(Surface::Steel, 0.0, 0.35);
        w.face((0.0, w.len), (foot, eave), 0.0, olive);
        if !seen(w.out) {
            continue;
        }
        for (a, b) in [(0.14, 1.10), (1.20, 2.16)] {
            w.window((a, b), (sill, head), 0.02, white.mix(olive, 0.45), Window::Office, i == 0 && a < 1.0, 0.21 + 0.3 * a);
        }
        w.soup.plain();
        for h in [sill - 0.05, head] {
            w.solid((0.08, w.len - 0.08), (h, h + 0.05), (0.0, 0.06), steel);
        }
        w.sign((0.22, w.len - 0.22), (foot + 0.30, foot + 0.76), 0.03, pal.get("medallion_red"), words("中国边防"), 1, false, 1);
    }
    s.pen(Surface::Steel, 1.0, 0.3);
    let corner = |half: f32| half * std::f32::consts::SQRT_2;
    let turn = spot.yaw() + FRAC_PI_4;
    s.faceted(spot.at, &[(eave, corner(1.18)), (eave, corner(1.50)), (eave + 0.10, corner(1.50)), (eave + 0.55, 0.0)], 4, turn, white.mix(steel, 0.35));
    // A searchlight on the rail toward the river, and the radio's mast with its stays.
    s.pen(Surface::Plain, 0.7, 0.0);
    spot.rod(s, (1.36, 1.36, 5.49), (1.36, 1.36, 6.62), 0.035, 5, iron);
    spot.rod(s, (1.20, 1.20, 6.86), (1.52, 1.52, 6.74), 0.21, 10, iron);
    let out = norm(add(spot.v((1.52, 1.52, 6.74)), times(spot.v((1.20, 1.20, 6.86)), -1.0)));
    plate(s, add(spot.v((1.52, 1.52, 6.74)), times(out, 0.005)), out, 0.20, 10, pal.get("glass_day"));
    spot.rod(s, (0.72, 0.5, eave + 0.2), (0.72, 0.5, 11.4), 0.022, 4, iron);
    for (x, y) in [(-1.4f32, 1.4f32), (1.4, 1.4), (1.4, -1.4)] {
        spot.wire(s, (0.72, 0.5, 10.6), (x, y, eave + 0.12), 0.012, iron);
    }
    s.plain();
}

/// Half the length and half the breadth of the boat house.
const HALF_LONG: f32 = 18.6;
const HALF_WIDE: f32 = 4.3;

/// Where it is moored, its east end where the bank turns away.
fn berth(city: &City) -> Spot {
    let near = P2::new(-48.0, 58.0);
    let dir = nearest_bank_dir(&city.bank, near);
    Spot::new(near.sub(dir.mul(5.6)), dir)
}

/// The boat house lying at the quay, after the one in the photograph of 2013: a long blue
/// pontoon, low white cabins with a red line under the deck over them, a taller middle
/// with arches under a turret with a red spire, and a pair of steep red gables at either
/// end. Gives the place on the bank where its gangway begins.
fn boat_house(city: &City, pal: &Palette, scene: &mut Scene) -> P2 {
    let spot = berth(city);
    let s = &mut scene.props;
    let (white, red, trim) = (pal.get("tile_white"), pal.get("barge_roof"), pal.get("curtain_maroon"));
    let (hull, blue, wood) = (pal.get("barge_hull"), pal.get("barge_waterline"), pal.get("bench_wood"));
    let (rail, iron, snow) = (pal.get("wheel_white"), pal.get("rail_iron"), 0.9);
    const L: f32 = HALF_LONG;
    const B: f32 = HALF_WIDE;
    // Its deck, the deck over its cabins.
    const DECK: f32 = 0.9;
    const OVER: f32 = 3.70;
    s.pen(Surface::Steel, 0.0, 0.7);
    s.pen.turn = 64;
    spot.boxed(s, (0.0, 0.0, 0.0), [2.0 * L, DECK - 0.02, 2.0 * B], hull);
    s.pen(Surface::Plain, 0.9, 0.0);
    for (up, high, c) in [(0.0f32, 0.30f32, blue), (DECK - 0.14, 0.14, iron)] {
        spot.boxed(s, (0.0, 0.0, up), [2.0 * L + 0.05, high, 2.0 * B + 0.05], c);
    }
    s.pen = Pen::new(Surface::Wood, 0.85, 0.5).along(spot.y());
    spot.boxed(s, (0.0, 0.0, DECK - 0.01), [2.0 * L - 0.1, 0.012, 2.0 * B - 0.1], wood.mix(pal.get("granite_paving"), 0.45));
    // Tyres along its side.
    s.pen(Surface::Plain, 0.5, 0.0);
    for k in 0..9 {
        let x = -16.4 + 4.1 * k as f32;
        let tyre: Vec<(V, f32)> = (0..=10)
            .map(|i| {
                let a = i as f32 / 10.0 * TAU;
                (spot.v((x + 0.27 * a.cos(), -B - 0.11, 0.48 + 0.27 * a.sin())), 0.095)
            })
            .collect();
        s.pipe(&tyre, 5, |_| iron.mix(pal.get("car_black"), 0.5));
    }

    // Walls round a part of it, those that are seen given to `each`.
    let walls = |s: &mut Soup, (x0, x1): (f32, f32), half: f32, (low, high): (f32, f32), each: &mut dyn FnMut(usize, &mut Wall)| {
        let ring = [spot.p(x0, -half), spot.p(x1, -half), spot.p(x1, half), spot.p(x0, half)];
        for i in 0..4 {
            let mut w = Wall::between(ring[i], ring[(i + 1) % 4], s);
            if seen(w.out) {
                each(i, &mut w);
            } else {
                w.soup.pen(Surface::Plaster, 0.0, 0.5);
                w.face((0.0, w.len), (low, high), 0.0, white);
            }
        }
    };
    let cabin = 3.95;
    for (x0, x1) in [(-12.4f32, -2.7f32), (5.7, 14.0)] {
        walls(s, (x0, x1), cabin, (DECK, OVER), &mut |i, w| {
            w.soup.pen(Surface::Plaster, 0.0, 0.55);
            w.face((0.0, w.len), (DECK, OVER), 0.0, white);
            let mut x = 0.7;
            let mut k = 0;
            while x + 1.4 < w.len {
                // One of them is a door.
                let door = i == 0 && k == 2 && x0 < 0.0;
                let id = x0 * 3.0 + k as f32;
                if door {
                    w.soup.plain();
                    w.solid((x + 0.1, x + 1.1), (DECK, 3.02), (0.0, 0.04), trim.mix(white, 0.82));
                    w.face((x + 0.17, x + 1.03), (DECK + 0.06, 2.95), 0.045, white.mix(iron, 0.10));
                    w.face((x + 0.90, x + 0.96), (1.9, 2.05), 0.055, iron);
                } else {
                    w.window((x, x + 1.35), (2.08, 3.04), 0.02, white, Window::Flat, hash01(id as i64, 8481) < 0.3, hash01(id as i64, 8480));
                }
                x += if k % 4 == 1 || door { 2.1 } else { 1.62 };
                k += 1;
            }
            w.soup.plain();
            w.face((0.0, w.len), (DECK + 0.02, DECK + 0.16), 0.02, trim.mix(white, 0.35));
        });
    }
    // The deck over them, its red edge, its white rail.
    s.pen(Surface::Plain, snow, 0.0);
    spot.boxed(s, (0.0, 0.0, OVER), [2.0 * L - 0.5, 0.12, 2.0 * B - 0.1], trim);
    s.pen(Surface::Felt, snow, 0.5);
    spot.boxed(s, (0.0, 0.0, OVER + 0.12), [2.0 * L - 0.6, 0.02, 2.0 * B - 0.2], pal.get("granite_paving"));
    s.pen(Surface::Plain, 0.7, 0.0);
    let fence = |s: &mut Soup, a: (f32, f32), b: (f32, f32), foot: f32, high: f32| {
        let n = ((b.0 - a.0).hypot(b.1 - a.1) / 1.45).round().max(1.0) as usize;
        for k in 0..=n {
            let t = k as f32 / n as f32;
            let (x, y) = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
            spot.rod(s, (x, y, foot), (x, y, foot + high), 0.022, 4, rail);
        }
        for t in [0.36f32, 0.68, 1.0] {
            spot.rod(s, (a.0, a.1, foot + high * t), (b.0, b.1, foot + high * t), if t == 1.0 { 0.026 } else { 0.016 }, 4, rail);
        }
    };
    let (e, b) = (L - 0.35, B - 0.12);
    for (x0, x1) in [(-e, -2.9f32), (5.9, e)] {
        for y in [-b, b] {
            fence(s, (x0, y), (x1, y), OVER + 0.12, 0.98);
        }
    }
    for x in [-e, e] {
        fence(s, (x, -b), (x, b), OVER + 0.12, 0.98);
        fence(s, (x, -b), (x, b), DECK, 1.0);
        // The stage at this end, its posts carrying the deck.
        let inner = if x < 0.0 { -12.6 } else { 14.2 };
        for y in [-b, b] {
            fence(s, (x, y), (inner, y), DECK, 1.0);
        }
        for k in 0..4 {
            let y = -b + 2.0 * b * k as f32 / 3.0;
            spot.rod(s, (x, y, DECK), (x, y, OVER), 0.045, 6, rail);
        }
    }

    // The middle: three arches, and over them the boat's name in gold.
    let mid = (-2.7f32, 5.7f32);
    let name = OVER + 1.18;
    walls(s, mid, B - 0.02, (DECK, name), &mut |i, w| {
        let plaster = |w: &mut Wall| {
            w.soup.pen(Surface::Plaster, 0.0, 0.45);
        };
        if i != 0 {
            plaster(w);
            w.face((0.0, w.len), (DECK, name), 0.0, white);
            w.soup.plain();
            w.solid((0.0, w.len), (OVER, OVER + 0.12), (0.0, 0.05), trim);
            return;
        }
        // Each arch: from where to where, the height of its sill, of its springing, its crown.
        let arches = [(0.55f32, 1.55f32, 1.75f32, 2.65f32, 3.15f32), (2.45, 6.05, DECK, 2.35, 3.32), (6.85, 7.85, 1.75, 2.65, 3.15)];
        let mut from = 0.0;
        for (s0, s1, sill, spring, crown) in arches {
            plaster(w);
            w.face((from, s0), (DECK, OVER), 0.0, white);
            w.face((s0, s1), (DECK, sill), 0.0, white);
            arch(w, (s0, s1), (spring, crown), OVER, white);
            if sill > DECK {
                w.window((s0, s1), (sill, crown), -0.14, white, Window::Flat, false, 0.37 + s0 * 0.05);
                w.soup.plain();
                w.solid((s0 - 0.06, s1 + 0.06), (sill - 0.07, sill), (0.0, 0.07), white);
            } else {
                // The way in: a lobby behind the arch.
                let back = -1.9;
                w.soup.pen(Surface::Plaster, 0.0, 0.2);
                let warm = pal.get("resi_yellow").mix(white, 0.35);
                w.face((s0, s1), (DECK, crown), back, warm);
                w.jamb((s0, s1), (DECK, spring), (back, 0.0), warm.mix(iron, 0.12));
                w.soup.pen(Surface::Slabs, 0.15, 0.8);
                w.top((s0, s1), DECK + 0.004, (back, 0.0), pal.get("granite_paving"));
                w.window((s0 + 1.15, s1 - 1.15), (DECK, 3.0), back + 0.03, white, Window::Door, true, 0.5);
            }
            from = s1;
        }
        plaster(w);
        w.face((from, w.len), (DECK, OVER), 0.0, white);
        w.face((0.0, w.len), (OVER, name), 0.06, white);
        w.top((0.0, w.len), name, (-0.16, 0.06), white);
        w.soup.plain();
        w.solid((0.0, w.len), (OVER - 0.02, OVER + 0.10), (0.0, 0.10), trim);
        w.sign((1.2, w.len - 1.2), (OVER + 0.18, name - 0.10), 0.075, white, words("镜泊湖"), 1, false, 2);
    });
    s.pen(Surface::Felt, snow, 0.5);
    spot.boxed(s, ((mid.0 + mid.1) * 0.5, 0.0, OVER + 0.62), [mid.1 - mid.0 - 0.1, 0.02, 2.0 * B - 0.4], pal.get("granite_paving"));
    // The room over it.
    let up = (OVER + 0.62, 7.05);
    walls(s, (-3.3, 3.3), 2.9, up, &mut |i, w| {
        let n = if i == 0 { 3 } else { 2 };
        let step = w.len / n as f32;
        for k in 0..n {
            let (from, to) = (step * k as f32, step * (k + 1) as f32);
            let (s0, s1) = (from + step * 0.5 - 0.46, from + step * 0.5 + 0.46);
            w.soup.pen(Surface::Plaster, 0.0, 0.45);
            w.face((from, s0), up, 0.0, white);
            w.face((s1, to), up, 0.0, white);
            w.face((s0, s1), (up.0, 5.40), 0.0, white);
            arch(w, (s0, s1), (6.25, 6.68), up.1, white);
            w.window((s0, s1), (5.40, 6.68), -0.12, white, Window::Flat, i == 0 && k == 1, 0.18 + 0.27 * k as f32);
            w.soup.plain();
            w.solid((s0 - 0.06, s1 + 0.06), (5.33, 5.40), (0.0, 0.07), white);
        }
        w.soup.plain();
        w.solid((-0.12, w.len + 0.12), (up.1 - 0.02, up.1 + 0.16), (0.0, 0.14), white);
    });
    s.pen(Surface::Felt, snow, 0.5);
    spot.boxed(s, (0.0, 0.0, up.1), [6.6, 0.14, 5.8], pal.get("granite_paving"));
    s.pen(Surface::Plain, 0.7, 0.0);
    let (rx, ry, rf) = (3.2, 2.8, up.1 + 0.14);
    for (a, b) in [((-rx, -ry), (rx, -ry)), ((rx, -ry), (rx, ry)), ((rx, ry), (-rx, ry)), ((-rx, ry), (-rx, -ry))] {
        fence(s, a, b, rf, 0.80);
    }
    // The turret and its spire.
    let turn = spot.yaw() + FRAC_PI_4 * 0.5;
    s.pen(Surface::Plaster, 0.6, 0.3);
    s.faceted(spot.at, &[(rf, 1.46), (rf + 0.66, 1.46), (rf + 0.66, 1.30)], 8, turn, white);
    s.faceted(spot.at, &[(rf + 1.58, 1.46), (9.34, 1.46)], 8, turn, white);
    s.pen(Surface::Plain, 0.0, 0.0);
    s.faceted(spot.at, &[(rf + 0.6, 1.16), (rf + 1.7, 1.16)], 8, turn, pal.get("glass_day").mix(iron, 0.55));
    for k in 0..8 {
        let (y, x) = (FRAC_PI_4 * (k as f32 + 0.5)).sin_cos();
        spot.rod(s, (1.39 * x, 1.39 * y, rf + 0.6), (1.39 * x, 1.39 * y, rf + 1.7), 0.085, 6, white);
    }
    s.pen(Surface::Steel, 0.8, 0.2);
    s.faceted(spot.at, &[(9.22, 1.86), (9.30, 1.86), (9.62, 1.50), (12.75, 0.0)], 8, turn, red);
    s.pen(Surface::Plain, 0.4, 0.0);
    s.turned(spot.at, &[(12.55, 0.10), (12.75, 0.12), (12.86, 0.03), (14.1, 0.012)], 6, white);
    // A dish for the television, looking south.
    let dish = spot.v((-2.5, -1.9, rf + 0.95));
    let look = norm([0.35, 0.62, 0.78]);
    spot.rod(s, (-2.5, -1.9, rf), (-2.5, -1.9, rf + 0.95), 0.04, 5, iron);
    plate(s, dish, look, 0.72, 16, white.mix(iron, 0.18));
    plate(s, add(dish, times(look, 0.004)), look, 0.66, 16, white.mix(iron, 0.06));
    s.rod(add(dish, times(look, 0.01)), add(dish, times(look, 0.48)), 0.02, 4, iron);
    s.plain();

    // The gables.
    for (x, way) in [(-13.9f32, -1.0f32), (15.1, -1.0), (-13.9, 1.0), (15.1, 1.0)] {
        gable(s, pal, Spot { at: spot.p(x, way * B), x: spot.x.mul(-way) }, DECK);
    }
    // And the gangway up from the quay, into the middle arch.
    let gate_x = 1.55;
    let bank = city.bank.windows(2).map(|w| nearest_on_segment(spot.p(gate_x, 0.0), w[0], w[1])).min_by(|a, b| a.dist(spot.p(gate_x, 0.0)).total_cmp(&b.dist(spot.p(gate_x, 0.0)))).unwrap_or(spot.p(gate_x, -9.0));
    let quay = bank.sub(spot.at).dot(spot.y()) - 1.9;
    let (low, high) = (0.06, DECK + 0.02);
    let slope = |x: f32, t: f32, up: f32| spot.v((gate_x + x, quay + (-B - quay) * t, low + (high - low) * t + up));
    s.pen = Pen::new(Surface::Wood, 0.75, 0.6).along(spot.x);
    s.panel([slope(-0.8, 0.0, 0.0), slope(0.8, 0.0, 0.0), slope(0.8, 1.0, 0.0), slope(-0.8, 1.0, 0.0)], wood.mix(pal.get("granite_paving"), 0.35));
    s.pen(Surface::Plain, 0.8, 0.0);
    for x in [-0.8f32, 0.8] {
        s.beam(slope(x, 0.0, -0.05), slope(x, 1.0, -0.05), 0.12, hull);
        for up in [0.5f32, 0.95] {
            s.rod(slope(x, 0.0, up), slope(x, 1.0, up), 0.02, 4, rail);
        }
        for k in 0..=4 {
            let t = k as f32 / 4.0;
            s.rod(slope(x, t, 0.0), slope(x, t, 0.95), 0.02, 4, rail);
        }
    }
    s.plain();
    bank
}

/// The wall over an arched opening: from its springing up to `top`.
fn arch(w: &mut Wall, (s0, s1): (f32, f32), (spring, crown): (f32, f32), top: f32, colour: Rgb) {
    const N: usize = 10;
    let (mid, r) = ((s0 + s1) * 0.5, (s1 - s0) * 0.5);
    let on = |k: usize| {
        let a = PI * (1.0 - k as f32 / N as f32);
        (mid + r * a.cos(), spring + (crown - spring) * a.sin())
    };
    for k in 0..N {
        let (a, b) = (on(k), on(k + 1));
        w.shape(&[a, b, (b.0, top), (a.0, top)], 0.0, colour);
    }
}

/// One of the boat's steep gables, its front to the right of `spot`.
fn gable(s: &mut Soup, pal: &Palette, spot: Spot, deck: f32) {
    let (white, red, iron) = (pal.get("tile_white"), pal.get("barge_roof"), pal.get("rail_iron"));
    const HALF: f32 = 1.22;
    const DEEP: f32 = 2.1;
    const EAVE: f32 = 2.62;
    const TIP: f32 = 8.4;
    let front = spot.y().mul(-1.0);
    // Its walls up to the eaves, and the tall white face between the slopes.
    s.pen(Surface::Plaster, 0.0, 0.4);
    let ring = [spot.p(-HALF, 0.0), spot.p(HALF, 0.0), spot.p(HALF, DEEP), spot.p(-HALF, DEEP)];
    for i in 0..4 {
        let mut w = Wall::between(ring[i], ring[(i + 1) % 4], s);
        w.face((0.0, w.len), (deck, EAVE), 0.0, white);
    }
    let v = |x: f32, y: f32, up: f32| spot.v((x, y, up));
    s.tri([v(-HALF, 0.0, EAVE), v(HALF, 0.0, EAVE), v(0.0, 0.0, TIP - 0.25)], world_dir(front), white);
    s.tri([v(HALF, DEEP, EAVE), v(-HALF, DEEP, EAVE), v(0.0, DEEP, TIP - 0.25)], world_dir(spot.y()), white);
    if seen(front) {
        // A door below with a round head, and a small window high up.
        let mut w = Wall::between(ring[0], ring[1], s);
        w.window((0.76, 1.68), (deck + 0.05, 2.75), 0.02, white, Window::Flat, false, 0.61);
        w.window((0.99, 1.45), (3.75, 4.65), 0.02, white, Window::Flat, false, 0.12);
        w.soup.plain();
        for (a, b, h) in [(0.76f32, 1.68f32, 2.75f32), (0.99, 1.45, 4.65)] {
            let r = (b - a) * 0.5;
            let head: Vec<(f32, f32)> = (0..=8).map(|k| (a + r + (r + 0.05) * (PI * k as f32 / 8.0).cos(), h + (r + 0.05) * (PI * k as f32 / 8.0).sin())).collect();
            w.shape(&head, 0.018, white.mix(iron, 0.08));
            let head: Vec<(f32, f32)> = (0..=8).map(|k| (a + r + (r - 0.03) * (PI * k as f32 / 8.0).cos(), h + (r - 0.03) * (PI * k as f32 / 8.0).sin())).collect();
            w.shape(&head, 0.024, pal.get("glass_day").mix(iron, 0.5));
        }
    }
    // Two slopes, standing out over the faces.
    s.pen(Surface::Steel, 0.8, 0.2);
    let (y0, y1, out) = (-0.16, DEEP + 0.16, HALF + 0.26);
    let low = EAVE - (TIP - EAVE) * 0.26 / HALF * 0.55;
    for side in [-1.0f32, 1.0] {
        let (a, b) = if side > 0.0 { (y0, y1) } else { (y1, y0) };
        s.panel([v(side * out, a, low), v(side * out, b, low), v(0.0, b, TIP), v(0.0, a, TIP)], red);
        // Its thickness, where it is seen from the front.
        let inner = |up: f32| v(side * (out - 0.16) * (TIP - up) / (TIP - low), y0, up - 0.0);
        let (p, q) = (v(side * out, y0, low), v(0.0, y0, TIP));
        let (p2, q2) = (inner(low), v(0.0, y0, TIP - 0.75));
        let face = if side > 0.0 { [p2, p, q, q2] } else { [p, p2, q2, q] };
        s.panel(face, red.mix(white, 0.12));
    }
    s.plain();
}
