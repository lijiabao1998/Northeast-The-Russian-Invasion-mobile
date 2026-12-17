//! What stands up over the river front: the big wheel, the television tower, the ropeway
//! to Blagoveshchensk, and the far bank. The wheel is the one in the photograph taken
//! from the ferry (docs/HEIHE_LOOK_SOURCES.md).

use super::fittings::{lattice, plate, At, Spot};
use super::*;
use crate::facade::{notice as words, seen, Wall};
use crate::soup::v3::{add, times, V};
use crate::surface::Window;
use std::f32::consts::{FRAC_PI_4, PI, TAU};

/// Square corners, counter-clockwise from above: `x` half as long along the spot, `y`
/// half as far across it.
fn corners(spot: Spot, (x, y): (f32, f32), up: f32) -> [V; 4] {
    [(-x, -y), (x, -y), (x, y), (-x, y)].map(|(a, b)| spot.v((a, b, up)))
}

/// A block of concrete under a leg.
fn footing(s: &mut Soup, pal: &Palette, spot: Spot, (wide, high): (f32, f32)) {
    s.pen(Surface::Concrete, 0.85, 0.5);
    spot.block(s, (0.0, 0.0, 0.0), [wide, high, wide], 0.05, pal.get("granite_paving"));
    s.plain();
}

/// The wheel: a rim of lattice work carrying forty-eight small white cabins, on five
/// spokes that swell out near the hub, between two pairs of legs.
pub(super) fn wheel(city: &City, pal: &Palette, scene: &mut Scene) {
    let at = P2::new(105.0, -35.0);
    let spot = Spot::new(at, nearest_bank_dir(&city.bank, at));
    const HUB: f32 = 29.0;
    const CABINS: usize = 48;
    let (white, iron, glass) = (pal.get("wheel_white"), pal.get("rail_iron"), pal.get("glass_day"));
    let lit = pal.get("tile_white").mix(pal.get("lamp_sodium"), 0.3);
    // In its plane: `a` round from the bank's direction, `r` out from the axle.
    let on = |a: f32, r: f32, y: f32| -> At { (r * a.cos(), y, HUB + r * a.sin()) };
    let round = |k: usize| k as f32 / CABINS as f32 * TAU;

    for x in [-1.0f32, 1.0] {
        for y in [-1.0f32, 1.0] {
            footing(&mut scene.props, pal, spot.by(x * 11.0, y * 4.5), (1.7, 0.55));
        }
    }
    let s = &mut scene.props;
    s.pen(Surface::Plain, 0.55, 0.0);
    // The legs, and what ties them: lower down than the cabins come, and between the two
    // on either side of it.
    let leg = |x: f32, y: f32, up: f32| -> At {
        let t = (up - 0.5) / (HUB - 0.5);
        (x * (11.0 - 10.5 * t), y * (4.5 - 2.3 * t), up)
    };
    for y in [-1.0f32, 1.0] {
        for x in [-1.0f32, 1.0] {
            s.pipe(&[(spot.v(leg(x, y, 0.5)), 0.40), (spot.v(leg(x, y, HUB)), 0.30)], 10, |_| white);
            plate(s, spot.v(leg(x, y, 0.56)), [0.0, 1.0, 0.0], 0.62, 12, iron);
        }
        for (low, high) in [(0.5f32, 8.2f32), (8.2, 15.4), (15.4, 21.8)] {
            spot.rod(s, leg(-1.0, y, high), leg(1.0, y, high), 0.13, 6, white);
            spot.rod(s, leg(-1.0, y, low), leg(1.0, y, high), 0.075, 5, white);
            spot.rod(s, leg(1.0, y, low), leg(-1.0, y, high), 0.075, 5, white);
        }
    }
    for x in [-1.0f32, 1.0] {
        spot.rod(s, leg(x, -1.0, 4.6), leg(x, 1.0, 4.6), 0.11, 6, white);
        spot.rod(s, leg(x, -1.0, 0.6), leg(x, 1.0, 4.6), 0.06, 4, white);
        spot.rod(s, leg(x, 1.0, 0.6), leg(x, -1.0, 4.6), 0.06, 4, white);
        // A ladder up one leg on each side.
        let grey = white.mix(iron, 0.35);
        let step = |side: f32, up: f32| {
            let (a, b, c) = leg(x, x, up);
            (a + side, b + x * 0.56, c)
        };
        for side in [-0.2f32, 0.2] {
            spot.rod(s, step(side, 0.6), step(side, HUB - 1.0), 0.028, 3, grey);
        }
        for k in 0..68 {
            let up = 0.9 + 0.4 * k as f32;
            spot.rod(s, step(-0.2, up), step(0.2, up), 0.020, 3, grey);
        }
    }
    // The axle and its two drums.
    spot.rod(s, (0.0, -2.75, HUB), (0.0, 2.75, HUB), 0.48, 12, white);
    for y in [-1.0f32, 1.0] {
        s.pipe(&[(spot.v((0.0, y * 0.82, HUB)), 1.45), (spot.v((0.0, y * 1.02, HUB)), 1.45)], 20, |_| white);
        for face in [-1.0f32, 1.0] {
            let out = world_dir(spot.y().mul(face));
            plate(s, spot.v((0.0, y * 0.92 + face * 0.10, HUB)), out, 1.45, 20, white);
            plate(s, spot.v((0.0, y * 0.92 + face * 0.105, HUB)), out, 0.80, 14, white.mix(iron, 0.25));
            plate(s, spot.v((0.0, y * 2.75 + face * 0.002, HUB)), out, 0.48, 12, white.mix(iron, 0.4));
        }
    }

    // The rim.
    let (outer, inner, half) = (19.7, 18.3, 0.75);
    for (r, y, thick) in [(outer, -half, 0.085f32), (outer, half, 0.085), (inner, -half, 0.065), (inner, half, 0.065)] {
        let ring: Vec<(V, f32)> = (0..=CABINS).map(|k| (spot.v(on(round(k), r, y)), thick)).collect();
        s.pipe(&ring, 5, |_| white);
    }
    for k in 0..CABINS {
        let (a, b) = (round(k), round(k + 1));
        for y in [-half, half] {
            spot.rod(s, on(a, inner, y), on(a, outer, y), 0.04, 3, white);
            let (from, to) = if k % 2 == 0 { (inner, outer) } else { (outer, inner) };
            spot.rod(s, on(a, from, y), on(b, to, y), 0.035, 3, white);
        }
        spot.rod(s, on(a, outer, -half), on(a, outer, half), 0.04, 3, white);
        spot.rod(s, on(a, inner, -half), on(a, inner, half), 0.035, 3, white);
        let way = if k % 2 == 0 { half } else { -half };
        spot.rod(s, on(a, outer, way), on(b, outer, -way), 0.03, 3, white);
    }
    // Its spokes, and the cables between them.
    for k in 0..5 {
        let a = PI * 0.5 + k as f32 * TAU / 5.0;
        let stations: Vec<[V; 4]> = [(1.2f32, 0.42f32, 0.80f32), (3.4, 0.92, 0.80), (5.8, 1.10, 0.78), (8.4, 1.00, 0.74), (11.0, 0.78, 0.66), (13.6, 0.52, 0.56), (16.0, 0.30, 0.46), (18.3, 0.13, 0.36)]
            .iter()
            .map(|&(r, wide, deep)| {
                [(-wide, -deep), (wide, -deep), (wide, deep), (-wide, deep)].map(|(t, y)| spot.v((r * a.cos() - t * a.sin(), y, HUB + r * a.sin() + t * a.cos())))
            })
            .collect();
        lattice(s, &stations, (0.085, 0.036), false, white);
    }
    for k in 0..CABINS {
        for y in [-1.0f32, 1.0] {
            let a = round(k) + if y > 0.0 { 0.03 } else { -0.03 };
            spot.wire(s, on(a, 1.38, y * 0.92), on(round(k), inner, y * half), 0.026, white.mix(iron, 0.25));
        }
    }
    // The cabins hang upright outside the rim.
    for k in 0..CABINS {
        let a = round(k);
        let pin = on(a, 20.75, 0.0);
        for y in [-1.0f32, 1.0] {
            spot.rod(s, on(a - 0.02, outer, y * half), (pin.0, y * 0.56, pin.2), 0.04, 3, white);
            spot.rod(s, on(a + 0.02, outer, y * half), (pin.0, y * 0.56, pin.2), 0.04, 3, white);
        }
        let foot = pin.2 - 0.80;
        spot.block(s, (pin.0, 0.0, foot), [0.86, 0.12, 0.80], 0.03, white.mix(iron, 0.45));
        spot.boxed(s, (pin.0, 0.0, foot + 0.12), [1.02, 0.50, 0.96], white);
        spot.boxed(s, (pin.0, 0.0, foot + 0.62), [0.96, 0.56, 0.90], glass);
        for (x, y) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            spot.rod(s, (pin.0 + x * 0.48, y * 0.45, foot + 0.60), (pin.0 + x * 0.48, y * 0.45, foot + 1.20), 0.04, 4, white);
        }
        spot.block(s, (pin.0, 0.0, foot + 1.18), [1.10, 0.20, 1.04], 0.09, white);
    }
    s.plain();
    for k in 0..CABINS {
        for y in [-1.0f32, 1.0] {
            let (x, _, up) = on(round(k) + TAU / CABINS as f32 * 0.5, outer + 0.05, 0.0);
            spot.boxed(&mut scene.lamp_glow, (x, y * half, up - 0.08), [0.17, 0.17, 0.17], lit);
        }
    }
}

/// The television tower behind it: four legs drawn in, braced all the way up, a round
/// room at forty metres and a red and white mast.
pub(super) fn tower(pal: &Palette, scene: &mut Scene) {
    let spot = Spot::new(P2::new(75.0, -20.0), P2::new(1.0, 0.0));
    let (white, red, iron) = (pal.get("wheel_white"), pal.get("baroque_red"), pal.get("rail_iron"));
    const TIERS: [(f32, f32); 5] = [(0.5, 3.8), (10.0, 2.9), (20.0, 2.1), (30.0, 1.45), (38.0, 1.1)];
    let wide = |up: f32| {
        let i = TIERS.windows(2).position(|w| up <= w[1].0).unwrap_or(TIERS.len() - 2);
        let ((h0, r0), (h1, r1)) = (TIERS[i], TIERS[i + 1]);
        r0 + (r1 - r0) * (up - h0) / (h1 - h0)
    };
    for (x, y) in [(-3.8f32, -3.8f32), (3.8, -3.8), (3.8, 3.8), (-3.8, 3.8)] {
        footing(&mut scene.props, pal, spot.by(x, y), (1.5, 0.55));
    }
    let s = &mut scene.props;
    s.pen(Surface::Plain, 0.55, 0.0);
    let heights = [0.5f32, 5.4, 10.0, 14.2, 18.0, 21.4, 24.5, 27.4, 30.0, 32.4, 34.6, 36.4, 38.0];
    let stations: Vec<[V; 4]> = heights.iter().map(|&up| corners(spot, (wide(up), wide(up)), up)).collect();
    lattice(s, &stations, (0.12, 0.05), true, white);
    // Floors of steel grating with a ladder in its cage up the middle, and the cables.
    for up in [10.0f32, 20.0, 30.0] {
        let r = wide(up);
        spot.boxed(s, (0.0, 0.0, up - 0.06), [r * 2.0, 0.07, r * 2.0], iron.mix(white, 0.35));
    }
    s.pipe(&[(spot.v((0.0, 0.0, 0.0)), 0.34), (spot.v((0.0, 0.0, 38.4)), 0.34)], 8, |_| white.mix(iron, 0.18));
    for x in [-0.22f32, 0.22] {
        spot.rod(s, (x, -0.55, 0.4), (x, -0.55, 38.4), 0.03, 3, iron);
    }
    // The room: a shallow bowl, glass all round, a deck with a rail on its roof.
    s.turned(spot.at, &[(37.7, 1.10), (38.1, 1.55), (39.05, 2.70), (39.10, 2.86), (39.30, 2.86), (39.30, 2.72)], 16, white);
    s.pen(Surface::Plain, 0.0, 0.0);
    s.faceted(spot.at, &[(39.30, 2.60), (40.62, 2.60)], 16, 0.0, pal.get("glass_day").mix(iron, 0.35));
    for k in 0..16 {
        let at = |k: usize| {
            let (y, x) = (k as f32 / 16.0 * TAU).sin_cos();
            spot.p(2.62 * x, 2.62 * y)
        };
        let mut w = Wall::between(at(k), at(k + 1), s);
        if seen(w.out) {
            let long = w.len;
            w.window((0.04, long - 0.04), (39.36, 40.58), 0.01, white, Window::Office, k % 5 == 1, 0.13 * (k % 7) as f32);
        }
    }
    s.pen(Surface::Plain, 0.8, 0.0);
    s.turned(spot.at, &[(40.56, 2.66), (40.62, 2.92), (40.82, 2.92), (40.90, 2.80), (41.02, 0.9), (41.5, 0.66), (41.5, 0.0)], 16, white);
    for up in [41.36f32, 41.82] {
        let ring: Vec<(V, f32)> = (0..=16)
            .map(|k| {
                let (y, x) = (k as f32 / 16.0 * TAU).sin_cos();
                (spot.v((2.72 * x, 2.72 * y, up)), 0.028)
            })
            .collect();
        s.pipe(&ring, 4, |_| white);
    }
    for k in 0..16 {
        let (y, x) = (k as f32 / 16.0 * TAU).sin_cos();
        spot.rod(s, (2.72 * x, 2.72 * y, 40.86), (2.72 * x, 2.72 * y, 41.82), 0.026, 4, white);
    }
    // The mast, in bands; the panels that send, and a light to warn aircraft.
    s.pen(Surface::Plain, 0.4, 0.0);
    for (k, (low, high)) in [(41.2f32, 44.2f32), (44.2, 47.0), (47.0, 49.6), (49.6, 52.0)].into_iter().enumerate() {
        let c = if k % 2 == 0 { red } else { white };
        let r = |up: f32| 0.62 - (up - 41.2) / 10.8 * 0.36;
        let mid = (low + high) * 0.5;
        lattice(s, &[low, mid, high].map(|up| corners(spot, (r(up), r(up)), up)), (0.065, 0.032), true, c);
        for (x, y) in [(1.0f32, 0.0f32), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)] {
            let out = r(mid) + 0.16;
            spot.block(s, (x * out, y * out, mid - 0.75), [if x == 0.0 { 0.34 } else { 0.10 }, 1.5, if x == 0.0 { 0.10 } else { 0.34 }], 0.02, white);
        }
    }
    s.pipe(
        &[(spot.v((0.0, 0.0, 51.6)), 0.16), (spot.v((0.0, 0.0, 53.6)), 0.14), (spot.v((0.0, 0.0, 55.6)), 0.10), (spot.v((0.0, 0.0, 58.0)), 0.05)],
        8,
        |k| if k % 2 == 0 { red } else { white },
    );
    // Two dishes looking down the river.
    for (x, y, up, r) in [(1.35f32, -1.35f32, 33.4f32, 0.62f32), (1.75, -1.75, 26.2, 0.50)] {
        let out = [0.80, 0.0, 0.60];
        let c = spot.v((x, y, up));
        s.pipe(&[(add(c, times(out, -0.22)), r * 0.55), (c, r)], 14, |_| white);
        plate(s, c, out, r, 14, white.mix(iron, 0.08));
        plate(s, add(c, times(out, 0.004)), out, r * 0.30, 10, white.mix(iron, 0.30));
    }
    s.plain();
    scene.lamp_glow.turned(spot.at, &[(57.9, 0.10), (58.1, 0.20), (58.3, 0.14), (58.36, 0.0)], 8, red);
    for (x, y) in [(2.95f32, 0.0f32), (0.0, -2.95)] {
        spot.boxed(&mut scene.lamp_glow, (x, y, 40.64), [0.20, 0.20, 0.20], red);
    }
}

/// The ropeway over the river: a tower on either side of the near channel, two cars.
pub(super) fn ropeway(city: &City, pal: &Palette, scene: &mut Scene) {
    let out = smooth_river_out(&city.bank);
    let south = P2::new(165.0, -48.0);
    let north = south.add(out.mul(295.0));
    let (white, red, iron, dark) = (pal.get("wheel_white"), pal.get("baroque_red"), pal.get("rail_iron"), pal.get("lamp_post"));
    const TRACK: f32 = 3.6;
    // Its cables hang eleven metres between the towers.
    let rope = |t: f32| 37.5 * (1.0 - t) + 41.5 * t - 44.0 * t * (1.0 - t);
    for (k, (at, up)) in [(south, 37.5f32), (north, 41.5)].into_iter().enumerate() {
        let spot = Spot::new(at, out);
        for x in [-2.6f32, 2.6] {
            for y in [-3.4f32, 3.4] {
                footing(&mut scene.props, pal, spot.by(x, y), (1.7, 0.8));
            }
        }
        let s = &mut scene.props;
        s.pen(Surface::Plain, 0.55, 0.0);
        let arm = up - 1.35;
        let level = |h: f32| {
            let t = (h - 0.7) / (arm - 0.7);
            corners(spot, (2.6 - 1.75 * t, 3.4 - 1.95 * t), h)
        };
        let n = 8;
        let stations: Vec<[V; 4]> = (0..=n).map(|i| level(0.7 + (arm - 0.7) * (1.0 - (1.0 - i as f32 / n as f32).powf(1.18)))).collect();
        lattice(s, &stations, (0.19, 0.065), true, white);
        // The cross arm, and on either end of it the wheels that carry the cables.
        for x in [-0.72f32, 0.72] {
            spot.boxed(s, (x, 0.0, arm), [0.30, 0.62, 2.0 * TRACK + 1.6], dark);
        }
        for i in 0..9 {
            let y = -TRACK - 0.5 + (2.0 * TRACK + 1.0) * i as f32 / 8.0;
            spot.rod(s, (-0.72, y, arm + 0.31), (0.72, y, arm + 0.31), 0.06, 4, dark);
        }
        for y in [-TRACK, TRACK] {
            spot.block(s, (0.0, y - 0.28, arm + 0.62), [4.4, 0.34, 0.10], 0.02, dark);
            spot.block(s, (0.0, y + 0.28, arm + 0.62), [4.4, 0.34, 0.10], 0.02, dark);
            for i in 0..6 {
                let x = -1.85 + 0.74 * i as f32;
                let (a, b) = (spot.v((x, y - 0.14, up - 0.30)), spot.v((x, y + 0.14, up - 0.30)));
                s.pipe(&[(a, 0.29), (b, 0.29)], 10, |_| iron);
                let face = spot.y().mul(if seen(spot.y()) { 1.0 } else { -1.0 });
                plate(s, add(if seen(spot.y()) { b } else { a }, times(world_dir(face), 0.001)), world_dir(face), 0.29, 10, iron.mix(white, 0.35));
            }
            // A walkway with a rail outside the wheels.
            let side = y + y.signum() * 0.85;
            spot.boxed(s, (0.0, side, arm + 0.30), [4.4, 0.06, 0.62], iron.mix(white, 0.3));
            for h in [0.85f32, 1.35] {
                spot.rod(s, (-2.2, side + y.signum() * 0.28, arm + h), (2.2, side + y.signum() * 0.28, arm + h), 0.026, 4, white);
            }
            for i in 0..5 {
                let x = -2.2 + 1.1 * i as f32;
                spot.rod(s, (x, side + y.signum() * 0.28, arm + 0.33), (x, side + y.signum() * 0.28, arm + 1.35), 0.026, 4, white);
            }
        }
        spot.rod(s, (0.0, 0.0, arm + 0.5), (0.0, 0.0, up + 2.2), 0.06, 5, red);
        s.plain();
        scene.lamp_glow.turned(spot.at, &[(up + 2.15, 0.10), (up + 2.3, 0.20), (up + 2.5, 0.14), (up + 2.56, 0.0)], 8, red);
        // The near one is stayed on the land side, and carries its name there.
        if k == 0 {
            let s = &mut scene.props;
            for y in [-TRACK, TRACK] {
                let hold = spot.by(-21.0, y);
                footing(s, pal, hold, (1.5, 0.7));
                s.pen(Surface::Plain, 0.3, 0.0);
                s.rod(spot.v((-2.1, y, up)), hold.v((0.0, 0.0, 0.62)), 0.045, 4, iron);
                s.plain();
            }
            let board = Spot::new(spot.p(-2.62, 0.0), spot.y().mul(-1.0));
            s.pen(Surface::Plain, 0.8, 0.0);
            board.boxed(s, (0.0, 0.0, 5.0), [6.4, 1.5, 0.16], white);
            s.plain();
            let c = |x: f32, h: f32| board.v((x, -0.085, h));
            s.sign([c(-3.1, 5.08), c(3.1, 5.08), c(3.1, 6.42), c(-3.1, 6.42)], world_dir(board.y().mul(-1.0)), pal.get("plate_blue"), words("跨江索道"), 0, true, 1);
        }
    }
    let spot = Spot::new(south, out);
    let far = south.dist(north);
    let s = &mut scene.props;
    for y in [-TRACK, TRACK] {
        const N: usize = 28;
        let hang = |up: f32, r: f32| -> Vec<(V, f32)> { (0..=N).map(|k| k as f32 / N as f32).map(|t| (spot.v((far * t, y, rope(t) + up)), r)).collect() };
        s.pipe(&hang(0.0, 0.045), 4, |_| iron);
        s.pipe(&hang(-0.62, 0.028), 3, |_| iron);
    }
    for (t, y) in [(0.34f32, -TRACK), (0.72, TRACK)] {
        car(s, pal, spot.by(far * t, y), rope(t));
    }
}

/// One of the ropeway's cars, hanging from the cable at `up`.
fn car(s: &mut Soup, pal: &Palette, spot: Spot, up: f32) {
    let (white, red, iron) = (pal.get("wheel_white"), pal.get("baroque_red"), pal.get("rail_iron"));
    s.pen(Surface::Plain, 0.8, 0.0);
    spot.block(s, (0.0, 0.0, up - 0.06), [2.3, 0.26, 0.26], 0.05, iron);
    for x in [-0.95f32, -0.45, 0.45, 0.95] {
        s.pipe(&[(spot.v((x, -0.09, up + 0.14)), 0.17), (spot.v((x, 0.09, up + 0.14)), 0.17)], 8, |_| iron);
    }
    spot.bent(s, &[(0.0, 0.0, up - 0.05), (0.0, 0.0, up - 1.6), (-0.55, 0.0, up - 2.45)], 0.075, 6, white);
    spot.rod(s, (0.0, 0.0, up - 1.6), (0.55, 0.0, up - 2.45), 0.075, 6, white);
    let (foot, sill, head, roof) = (up - 5.2, up - 4.35, up - 3.0, up - 2.62);
    const L: f32 = 1.95;
    const B: f32 = 1.30;
    spot.block(s, (0.0, 0.0, foot - 0.18), [2.0 * L - 0.5, 0.18, 2.0 * B - 0.4], 0.03, iron);
    s.pen(Surface::Plain, 0.0, 0.0);
    let ring = [spot.p(-L, -B), spot.p(L, -B), spot.p(L, B), spot.p(-L, B)];
    for i in 0..4 {
        let mut w = Wall::between(ring[i], ring[(i + 1) % 4], s);
        let long = w.len;
        w.face((0.0, long), (foot, sill), 0.0, red);
        w.face((0.0, long), (head, roof), 0.0, red);
        w.face((0.0, long), (sill, head), -0.04, white);
        if !seen(w.out) {
            continue;
        }
        let panes = if long > 3.0 { 3 } else { 2 };
        let step = long / panes as f32;
        for k in 0..panes {
            w.window((step * k as f32 + 0.05, step * (k + 1) as f32 - 0.05), (sill, head), 0.005, white, Window::Office, k == 1, 0.2 * k as f32 + 0.1);
        }
        w.soup.plain();
        w.solid((0.0, long), (sill - 0.05, sill), (0.0, 0.05), white);
        w.face((0.0, long), (foot + 0.30, foot + 0.44), 0.006, white);
    }
    s.pen(Surface::Plain, 0.9, 0.0);
    spot.block(s, (0.0, 0.0, roof), [2.0 * L + 0.16, 0.20, 2.0 * B + 0.16], 0.10, white);
    s.plain();
}

/// Blagoveshchensk across the ice, as it is seen from here: a rotunda, the cathedral, the
/// triumphal arch, the television tower.
pub(super) fn far_bank(city: &City, pal: &Palette, scene: &mut Scene) {
    let river_out = smooth_river_out(&city.bank);
    let (dark, white, red, bred) = (pal.get("granite_dark"), pal.get("wheel_white"), pal.get("medallion_red"), pal.get("baroque_red"));
    let gold = Rgb { r: 0.88, g: 0.72, b: 0.22 };
    let blue = Rgb { r: 0.16, g: 0.30, b: 0.62 };
    let (cream, brick) = (pal.get("far_bank_white"), pal.get("far_bank_brick"));
    let s = &mut scene.props;

    let rotunda = P2::new(25.0, 0.0).add(river_out.mul(725.0));
    oct_prism(s, rotunda, 0.0, 1.2, 7.2, 7.2, dark);
    for k in 0..8 {
        let a = k as f32 * FRAC_PI_4;
        s.boxed(rotunda.add(P2::new(a.cos(), a.sin()).mul(5.4)), 1.2, [0.45, 5.2, 0.45], 0.0, cream);
    }
    s.cone(rotunda, 6.4, 6.5, 3.2, 8, pal.get("dome_green"));
    let pole = rotunda.add(P2::new(14.0, 0.0));
    s.boxed(pole, 0.0, [0.16, 14.0, 0.16], 0.0, white);
    for (up, c) in [(12.8, white), (12.25, blue), (11.7, red)] {
        s.boxed(pole.add(P2::new(1.5, 0.0)), up, [3.0, 0.55, 0.06], 0.0, c);
    }

    let cathedral = river_out.mul(775.0);
    s.boxed(cathedral, 0.0, [26.0, 18.0, 16.0], 0.0, cream);
    s.boxed(cathedral, 0.0, [16.0, 20.0, 24.0], 0.0, cream);
    let mut dome = |at: P2, base: f32, r: f32, drum: f32, c: Rgb| {
        oct_prism(s, at, base, base + drum, r * 0.9, r * 0.9, cream);
        oct_prism(s, at, base + drum, base + drum + r * 0.75, r * 0.95, r * 1.18, c);
        s.cone(at, base + drum + r * 0.75, r * 1.18, r * 1.55, 8, c);
        s.boxed(at, base + drum + r * 2.3, [0.22, 2.4, 0.22], 0.0, gold);
        s.boxed(at, base + drum + r * 2.3 + 1.5, [1.1, 0.20, 0.20], 0.0, gold);
    };
    dome(cathedral, 20.0, 3.6, 8.5, gold);
    for (x, y) in [(-8.0f32, -6.5f32), (8.0, -6.5), (-8.0, 6.5), (8.0, 6.5)] {
        dome(cathedral.add(P2::new(x, y)), 18.0, 2.3, 5.5, blue);
    }

    let arch = P2::new(-85.0, 45.0).add(river_out.mul(745.0));
    for x in [-5.8f32, 5.8] {
        s.boxed(arch.add(P2::new(x, 0.0)), 0.0, [4.6, 13.5, 4.6], 0.0, brick);
        s.boxed(arch.add(P2::new(x, 0.0)), 13.5, [5.0, 0.5, 5.0], 0.0, cream);
    }
    s.boxed(arch, 9.5, [16.5, 4.5, 4.8], 0.0, brick);
    s.cone(arch, 14.0, 6.2, 6.8, 4, pal.get("dome_green"));
    s.boxed(arch, 20.8, [0.3, 2.5, 0.3], 0.0, gold);

    // 160 metres of it.
    let tower = P2::new(120.0, -40.0).add(river_out.mul(860.0));
    s.boxed(tower, 0.0, [14.0, 1.0, 14.0], 0.0, dark);
    for k in 0..8 {
        let (low, high) = (k as f32 * 20.0, (k + 1) as f32 * 20.0);
        let (r0, r1) = ((7.2 - k as f32 * 0.78).max(1.2), (7.2 - (k + 1) as f32 * 0.78).max(0.6));
        let c = if k % 2 == 0 { bred } else { white };
        for (a, b) in [((-1.0f32, -1.0f32), (1.0f32, -1.0f32)), ((1.0, -1.0), (1.0, 1.0)), ((1.0, 1.0), (-1.0, 1.0)), ((-1.0, 1.0), (-1.0, -1.0))] {
            let (a, b) = (P2::new(a.0, a.1), P2::new(b.0, b.1));
            s.beam(world(tower.add(a.mul(r0)), low), world(tower.add(b.mul(r1)), high), 0.35, c);
            s.beam(world(tower.add(a.mul(r1)), high), world(tower.add(b.mul(r1)), high), 0.25, c);
        }
    }
    scene.lamp_glow.boxed(tower, 160.0, [0.9, 0.9, 0.9], 0.0, red);
}
