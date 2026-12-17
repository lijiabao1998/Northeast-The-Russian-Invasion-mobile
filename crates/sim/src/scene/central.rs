//! Central Street and what stands on it, the arches over the goods street, and the
//! Mother on her square. Drawn after the photographs in docs/HEIHE_LOOK_SOURCES.md; the
//! figures, the arches and the clipped towers are models (tools/models/landmarks.py).

use super::fittings::{bench, flagpole, globes, plate, shape, Spot};
use super::*;
use crate::facade::{notice as words, seen};
use crate::soup::v3::{add, cross, times, V};
use std::f32::consts::{FRAC_PI_4, PI, SQRT_2};

/// The manhole of the 官渡 in the middle of the crossing, Pushkin before the bookshop,
/// the red bag with its shoppers, the blown-up arch.
const CROSSING: P2 = P2::new(-378.8, -258.1);
const PUSHKIN: P2 = P2::new(-228.0, -333.5);
const RED_BAG: P2 = P2::new(-272.0, -311.5);
const RAINBOW: P2 = P2::new(-316.0, -289.5);
const CHIMNEY: P2 = P2::new(-248.0, -286.0);
/// How high the paving of the street lies.
const PAVED: f32 = 0.05;

pub(super) fn street(city: &City, pal: &Palette, scene: &mut Scene) {
    let mut main = P2::new(-0.8944, 0.4472);
    for road in city.roads.iter().filter(|r| r.name == "中央街") {
        if road.line.len() >= 2 {
            main = road.line[1].sub(road.line[0]).norm();
        }
        for side in [-1.0f32, 1.0] {
            // Balls of stone along both edges, to keep the cars out.
            along(&offset(&road.line, side * (road.width * 0.5 - 0.6)), 9.0, |p, _| {
                if !city.in_traffic(p, 0.3) {
                    ball(&mut scene.props, pal, p);
                }
            });
            along(&offset(&road.line, side * (road.width * 0.5 - 1.25)), 18.0, |p, dir| {
                if !city.in_traffic(p, 0.3) {
                    bowl_lamp(scene, pal, Spot::new(p, dir));
                }
            });
        }
        // Down its middle the clipped towers with their onion domes, and benches with
        // their backs to them.
        along(&road.line, 38.0, |p, dir| {
            if [(CROSSING, 10.0), (PUSHKIN, 8.0), (RED_BAG, 8.0), (RAINBOW, 8.0)].iter().any(|&(q, r)| p.dist(q) < r) {
                return;
            }
            scene.landmarks.push(Landmark { model: "topiary", at: p, up: 0.0, dir });
            for end in [-1.0f32, 1.0] {
                bench(&mut scene.props, pal, Spot::new(p.add(dir.mul(end * 3.2)), dir.right().mul(-end)), 1.7);
            }
        });
    }
    let front = main.mul(-1.0);
    pushkin(&mut scene.props, pal, Spot::new(PUSHKIN, front));
    scene.landmarks.push(Landmark { model: "pushkin", at: PUSHKIN, up: 0.0, dir: front });
    scene.landmarks.push(Landmark { model: "bag", at: RED_BAG, up: PAVED, dir: front });
    rainbow(&mut scene.props, pal, Spot::new(RAINBOW, main.right()));
    chimney(&mut scene.props, pal);
}

fn ball(s: &mut Soup, pal: &Palette, at: P2) {
    let profile = [-66.0f32, -38.0, -10.0, 16.0, 40.0, 64.0, 90.0].map(|a| {
        let a = a.to_radians();
        (0.33 + 0.36 * a.sin(), 0.36 * a.cos().max(0.0))
    });
    s.pen(Surface::Plain, 0.8, 0.0);
    s.turned(at, &profile, 14, pal.get("bollard_stone").mix(pal.get("granite_dark"), 0.25 * hash01(at.x as i64 * 31 + at.y as i64, 8420)));
    s.plain();
}

/// The lamps of this street: a wide bowl on a tapering post, and a round board on either
/// side of it, one hung a little higher than the other. `spot` runs along the street.
fn bowl_lamp(scene: &mut Scene, pal: &Palette, spot: Spot) {
    let (grey, white, red) = (pal.get("lamp_grey"), pal.get("tile_white"), pal.get("medallion_red"));
    let s = &mut scene.props;
    s.pen(Surface::Plain, 0.9, 0.0);
    s.turned(spot.at, &[(0.0, 0.19), (0.05, 0.19), (0.09, 0.125), (0.62, 0.115), (0.68, 0.078), (4.50, 0.052), (4.54, 0.085), (4.62, 0.085), (4.68, 0.05)], 8, grey);
    scene.lamp_glow.turned(spot.at, &[(4.64, 0.085), (5.02, 0.405)], 12, pal.get("lamp_sodium"));
    s.turned(spot.at, &[(5.00, 0.39), (5.01, 0.46), (5.09, 0.48), (5.12, 0.44), (5.15, 0.0)], 12, grey);
    for k in 0..4 {
        let (x, y) = (FRAC_PI_4 + k as f32 * PI / 2.0).sin_cos();
        spot.rod(s, (0.09 * x, 0.09 * y, 4.64), (0.42 * x, 0.42 * y, 5.02), 0.016, 3, grey);
    }
    scene.lamp_heads.push(world(spot.at, 4.75));
    scene.lamp_posts.push((world(spot.at, 4.75), 1));

    let id = (spot.at.x * 7.0) as i64 * 911 + (spot.at.y * 7.0) as i64;
    for (side, up) in [(-1.0f32, 3.42f32), (1.0, 2.98)] {
        let y = side * 0.57;
        // Its bracket: from the post round the far half of it and back.
        let round: Vec<_> = (0..=8)
            .map(|k| {
                let a = PI * (0.5 - k as f32 / 8.0);
                (0.0, y + side * 0.47 * a.cos(), up + 0.47 * a.sin())
            })
            .collect();
        spot.bent(s, &round, 0.016, 4, grey);
        for end in [-1.0f32, 1.0] {
            spot.rod(s, (0.0, side * 0.04, up + end * 0.47), (0.0, y, up + end * 0.47), 0.016, 4, grey);
        }
        s.pipe(&[(spot.v((-0.05, y, up)), 0.42), (spot.v((0.05, y, up)), 0.42)], 20, |_| white);
        for way in [-1.0f32, 1.0] {
            let out = world_dir(spot.x.mul(way));
            let centre = |off: f32| spot.v((way * off, y, up));
            plate(s, centre(0.05), out, 0.42, 20, white);
            if !seen(spot.x.mul(way)) {
                continue;
            }
            plate(s, centre(0.053), out, 0.385, 20, red);
            // Somebody beautiful, and under her what is sold.
            let right = cross([0.0, 1.0, 0.0], out);
            let on = |x: f32, h: f32, off: f32| add(add(centre(off), times(right, x)), [0.0, h, 0.0]);
            let skin = white.mix(pal.get("tile_tan"), 0.45);
            shape(s, on(0.13, 0.00, 0.057), out, white, [(0.13f32, -0.12f32), (0.12, 0.00), (0.05, 0.055), (-0.05, 0.055), (-0.12, 0.00), (-0.13, -0.12)].into_iter());
            plate(s, on(0.125, 0.15, 0.056), out, 0.095, 8, pal.get("car_black"));
            plate(s, on(0.12, 0.135, 0.060), out, 0.062, 8, skin);
            let sold = [5u8, 9, 13, 17, 29, 45][(hash01(id, 8421 + u32::from(side > 0.0)) * 5.99) as usize];
            s.sign([on(-0.315, -0.255, 0.062), on(0.315, -0.255, 0.062), on(0.315, -0.118, 0.062), on(-0.315, -0.118, 0.062)], out, white, sold, 2, false, 0);
        }
    }
    s.plain();
}

/// What Pushkin stands on: he begins at 1.90 m, and the plate on it is his.
fn pushkin(s: &mut Soup, pal: &Palette, spot: Spot) {
    let (grey, dark, red) = (pal.get("granite_paving"), pal.get("granite_dark"), pal.get("mother_plinth"));
    s.pen(Surface::Stone, 0.85, 0.4);
    spot.block(s, (0.0, 0.0, 0.0), [2.90, 0.17, 2.90], 0.02, grey);
    spot.block(s, (0.0, 0.0, 0.17), [2.36, 0.17, 2.36], 0.02, grey);
    spot.block(s, (0.0, 0.0, 0.34), [1.84, 0.20, 1.84], 0.04, dark);
    spot.boxed(s, (0.0, 0.0, 0.54), [1.62, 1.06, 1.62], red);
    spot.block(s, (0.0, 0.0, 1.60), [1.90, 0.12, 1.90], 0.03, dark);
    spot.block(s, (0.0, 0.0, 1.72), [1.34, 0.18, 1.34], 0.02, dark);
    s.plain();
}

/// The blown-up arch over the street, a fat tube in bands of yellow, green and red with a
/// banner across it. `spot` runs across the street.
fn rainbow(s: &mut Soup, pal: &Palette, spot: Spot) {
    const N: usize = 36;
    const R: f32 = 0.47;
    let on = |t: f32| {
        let a = PI * t.clamp(0.0, 1.0);
        (-4.8 * a.cos(), 0.0, 0.10 + 5.75 * a.sin().max(0.0).powf(0.78))
    };
    let (yellow, green, red) = (pal.get("trike_yellow"), pal.get("flag_green"), pal.get("trike_red").mix(pal.get("trike_yellow"), 0.18));
    // Drawn in a little at every seam.
    let line: Vec<(V, f32)> = (0..=N).map(|k| (spot.v(on(k as f32 / N as f32)), if k % 2 == 0 { R - 0.018 } else { R })).collect();
    s.pen(Surface::Plain, 0.55, 0.0);
    s.pipe(&line, 14, |k| match k.min(N - 1 - k) / 2 {
        0 | 1 => yellow,
        2 | 3 => green,
        _ => red,
    });
    s.plain();
    // The banner, on the side it is seen from.
    let way = if seen(spot.y()) { 1.0 } else { -1.0 };
    let out = world_dir(spot.y().mul(way));
    let navy = pal.get("barge_waterline").mix(pal.get("rail_iron"), 0.35);
    for (k, sold) in [1u8, 9, 13, 45, 15].into_iter().enumerate() {
        // Counted from the left as it is read.
        let mid = 0.5 + way * (2.0 - k as f32) * 0.088;
        let (a, b) = (on(mid + way * 0.041), on(mid - way * 0.041));
        let along = (b.0 - a.0, b.2 - a.2);
        let l = along.0.hypot(along.1);
        // Across the tube, upwards.
        let up = (-along.1 / l * along.0.signum(), along.0.abs() / l);
        let at = |p: (f32, f32, f32), h: f32| spot.v((p.0 + up.0 * h, way * (R + 0.012), p.2 + up.1 * h));
        s.sign([at(a, -0.23), at(b, -0.23), at(b, 0.23), at(a, 0.23)], out, navy, sold, 0, false, 0);
    }
    // Sandbags on its feet, its ropes, and the fan that keeps it up.
    for end in [-1.0f32, 1.0] {
        s.pen(Surface::Plain, 0.9, 0.0);
        for (x, y, turn) in [(0.0f32, -0.62f32, 0.1f32), (0.05, 0.62, -0.2), (0.60, -0.10, 1.4), (0.58, 0.42, 1.1)] {
            let bag = Spot { at: spot.p(end * (4.8 + x), y), x: P2::new((spot.yaw() + turn).cos(), (spot.yaw() + turn).sin()) };
            bag.block(s, (0.0, 0.0, 0.0), [0.62, 0.17, 0.34], 0.06, pal.get("camo_cover"));
        }
        s.plain();
        for y in [-1.0f32, 1.0] {
            spot.wire(s, (end * 3.4, y * 0.3, 4.3), (end * 5.9, y * 2.4, 0.02), 0.014, pal.get("tile_white"));
        }
    }
    let fan = spot.by(-5.75, 1.0);
    s.pen(Surface::Plain, 0.9, 0.0);
    fan.block(s, (0.0, 0.0, 0.0), [0.52, 0.50, 0.44], 0.05, pal.get("plate_blue"));
    fan.rod(s, (0.2, -0.1, 0.26), (0.85, -0.75, 0.34), 0.11, 8, yellow);
    s.plain();
}

/// The heating plant's chimney behind the shops: square, of yellow brick, drawn in towards
/// its head, hooped with iron.
fn chimney(s: &mut Soup, pal: &Palette) {
    let brick = pal.get("chimney_yellow");
    let soot = pal.get("car_black");
    let iron = pal.get("rail_iron").mix(pal.get("roof_port_brown"), 0.4);
    let corner = |w: f32| w * 0.5 * SQRT_2;
    let mut stretch = |pts: &[(f32, f32)], c: Rgb, wear: f32| {
        s.pen(Surface::Brick, 0.8, wear);
        let pts: Vec<(f32, f32)> = pts.iter().map(|&(h, w)| (h, corner(w))).collect();
        s.faceted(CHIMNEY, &pts, 4, FRAC_PI_4, c);
    };
    let wide = |h: f32| 3.05 - (h - 4.0) / 24.4 * 1.0;
    stretch(&[(0.0, 3.4), (3.7, 3.4), (4.0, wide(4.0))], brick.mix(soot, 0.10), 0.5);
    for (a, b, dark) in [(4.0, 14.0, 0.0), (14.0, 22.0, 0.05), (22.0, 28.4, 0.16)] {
        stretch(&[(a, wide(a)), (b, wide(b))], brick.mix(soot, dark), 0.4 + dark * 2.0);
    }
    stretch(&[(28.4, wide(28.4)), (28.7, 2.36), (29.3, 2.36), (29.4, 2.10), (31.0, 2.02), (31.2, 2.22), (32.0, 2.22), (32.0, 1.50)], brick.mix(soot, 0.34), 0.8);
    stretch(&[(32.0, 1.50), (31.2, 1.42), (31.2, 0.0)], soot, 0.0);
    s.pen(Surface::Plain, 0.3, 0.0);
    for h in [7.0f32, 11.5, 16.0, 20.5, 25.0] {
        let w = corner(wide(h)) + 0.03;
        s.faceted(CHIMNEY, &[(h, w - 0.03), (h, w), (h + 0.14, w), (h + 0.14, w - 0.03)], 4, FRAC_PI_4, iron);
    }
    // Iron rungs up the side that faces the street, and its lightning rods.
    let spot = Spot::new(CHIMNEY, P2::new(1.0, 0.0));
    let face = |h: f32| if h < 4.0 { 1.70 } else { wide(h) * 0.5 };
    for side in [-0.22f32, 0.22] {
        for (a, b) in [(1.8f32, 4.0f32), (4.0, 28.4)] {
            spot.rod(s, (side, -face(a) - 0.16, a), (side, -face(b) - 0.16, b), 0.022, 3, iron);
        }
    }
    let mut h = 2.0;
    while h < 28.2 {
        spot.rod(s, (-0.22, -face(h) - 0.16, h), (0.22, -face(h) - 0.16, h), 0.014, 3, iron);
        h += 0.38;
    }
    for (x, y) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        spot.rod(s, (x * 1.05, y * 1.05, 31.2), (x * 1.05, y * 1.05, 34.0), 0.025, 4, iron);
    }
    s.plain();
}

/// The two green arches of the Russian goods street, over 文化街 and 海兰街, and the globe
/// lamps on either side of them.
pub(super) fn goods_arches(city: &City, pal: &Palette, scene: &mut Scene) {
    for (at, span) in [(P2::new(-159.3, -246.5), 11.0f32), (P2::new(-116.4, -156.4), 12.0)] {
        let (dir, _) = nearest_road_dir(city, at);
        let front = if seen(dir) { dir } else { dir.mul(-1.0) };
        scene.landmarks.push(Landmark { model: "goods_arch", at, up: 0.0, dir: front });
        for far in [-22.0f32, -10.0, 10.0, 22.0] {
            for side in [-1.0f32, 1.0] {
                let lamp = at.add(dir.mul(far)).add(dir.right().mul(side * (span * 0.5 - 0.4)));
                if !building_near(city, lamp, 0.8) {
                    globes(scene, pal, Spot::new(lamp, dir), 4.1, &[0.0]);
                }
            }
        }
    }
}

/// The Mother on her plinth, the stone seats and lamps of her square; and the boundary
/// stone further down the bank.
pub(super) fn mother(city: &City, pal: &Palette, scene: &mut Scene) {
    let (light, dark, red) = (pal.get("granite_paving"), pal.get("granite_dark"), pal.get("mother_plinth"));
    let south = P2::new(0.0, -1.0);
    for l in city.landmarks.iter().filter(|l| l.kind == "sculpture") {
        let spot = Spot::new(l.at, P2::new(1.0, 0.0));
        let s = &mut scene.props;
        s.pen(Surface::Stone, 0.85, 0.4);
        spot.block(s, (0.0, 0.0, 0.0), [4.80, 0.35, 4.80], 0.03, dark);
        spot.block(s, (0.0, 0.0, 0.35), [3.90, 0.35, 3.90], 0.03, light);
        spot.block(s, (0.0, 0.0, 0.70), [3.22, 0.50, 3.22], 0.06, red);
        // She is seen from far down the bank: the names on her plinth are hers.
        spot.boxed(s, (0.0, 0.0, 1.20), [3.00, 7.40, 3.00], red);
        spot.block(s, (0.0, 0.0, 8.60), [3.14, 0.40, 3.14], 0.05, red);
        spot.block(s, (0.0, 0.0, 9.00), [3.34, 0.25, 3.34], 0.04, dark);
        s.plain();
        scene.landmarks.push(Landmark { model: "mother", at: l.at, up: 0.0, dir: south });
        for x in [-11.5f32, 11.5] {
            for y in [-11.5f32, 8.5] {
                let seat = spot.by(x, y);
                if !building_near(city, seat.at, 1.0) {
                    let s = &mut scene.props;
                    s.pen(Surface::Stone, 0.9, 0.5);
                    for end in [-1.15f32, 1.15] {
                        seat.boxed(s, (end, 0.0, 0.0), [0.46, 0.30, 0.66], dark);
                    }
                    seat.block(s, (0.0, 0.0, 0.30), [3.40, 0.18, 0.90], 0.03, light);
                    s.plain();
                }
            }
        }
        for x in [-18.0f32, 18.0] {
            for y in [-18.0f32, 9.0] {
                let at = spot.p(x, y);
                if !building_near(city, at, 1.5) {
                    globes(scene, pal, Spot::new(at, south), 4.55, &[-0.58, 0.58]);
                }
            }
        }
    }
    for l in city.landmarks.iter().filter(|l| l.kind == "boundary_stone") {
        border_stone(&mut scene.props, pal, Spot::new(l.at, P2::new(1.0, 0.0)), 2.35);
        for (k, side) in [-2.1f32, 2.1].into_iter().enumerate() {
            flagpole(&mut scene.props, pal, l.at.add(P2::new(side, -0.4)), 6.2, P2::new(0.93, 0.37), 51 + k as i64);
        }
    }
}

/// A stone of the border on two steps, its front to the right of `spot`: the arms, and
/// 中国 down its face.
pub(super) fn border_stone(s: &mut Soup, pal: &Palette, spot: Spot, tall: f32) {
    let (grey, dark, white) = (pal.get("granite_paving"), pal.get("granite_dark"), pal.get("embankment"));
    let (red, gold) = (pal.get("medallion_red"), pal.get("road_line_yellow"));
    s.pen(Surface::Stone, 0.85, 0.4);
    spot.block(s, (0.0, 0.0, 0.0), [2.90, 0.26, 2.10], 0.03, dark);
    spot.block(s, (0.0, 0.0, 0.26), [1.90, 0.26, 1.36], 0.03, grey);
    s.pen(Surface::Plain, 0.9, 0.2);
    spot.block(s, (0.0, 0.0, 0.52), [1.10, 0.20, 0.62], 0.05, dark);
    // Its head drawn in to a point all round.
    let (foot, shoulder, tip) = (0.72, 0.52 + tall, 0.52 + tall + 0.22);
    spot.boxed(s, (0.0, 0.0, foot), [0.80, shoulder - foot, 0.36], white);
    let ring = |x: f32, y: f32, up: f32| [(-x, -y), (x, -y), (x, y), (-x, y)].map(|(a, b)| spot.v((a, b, up)));
    let (low, high) = (ring(0.40, 0.18, shoulder), ring(0.16, 0.03, tip));
    for i in 0..4 {
        let j = (i + 1) % 4;
        s.panel([low[i], low[j], high[j], high[i]], white);
    }
    s.panel(high, white);
    s.plain();
    for way in [-1.0f32, 1.0] {
        let out = spot.y().mul(way);
        if !seen(out) {
            continue;
        }
        let n = world_dir(out);
        let at = |off: f32, up: f32| spot.v((0.0, way * (0.18 + off), up));
        let arms = shoulder - 0.30;
        plate(s, at(0.006, arms), n, 0.215, 16, gold);
        plate(s, at(0.012, arms), n, 0.185, 16, red);
        shape(s, at(0.018, arms + 0.045), n, gold, (0..10).map(|k| {
            let a = (k as f32 * 0.1 + 0.25) * 2.0 * PI;
            let r = if k % 2 == 0 { 0.085 } else { 0.036 };
            (r * a.cos(), r * a.sin())
        }));
        // The gate under the star.
        shape(s, at(0.018, arms - 0.085), n, gold, [(0.11f32, -0.03f32), (0.085, 0.03), (-0.085, 0.03), (-0.11, -0.03)].into_iter());
        let (lo, hi) = (foot + 0.12, arms - 0.28);
        let side = cross([0.0, 1.0, 0.0], n);
        let on = |x: f32, up: f32| add(at(0.008, up), times(side, x));
        s.sign([on(-0.36, lo), on(0.36, lo), on(0.36, hi), on(-0.36, hi)], n, white, words("中国"), 2, false, 0);
    }
}
