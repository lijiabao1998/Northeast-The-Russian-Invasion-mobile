//! Winter on the streets: what wheels leave of the snow, the drifts the plough throws up
//! along the kerb, heaps. Built once for each look of the year, in metres. All randomness
//! is keyed to the place; no draws from the survival or network simulation.
//!
//! None of it is drawn as snow. It is drawn as more of what it lies on, with more snow on
//! it or less, so it runs out into the street the way the rest of the street's snow does.
use super::{
    hash01, nearest_on_segment,
    street::{Along, Edge, BED, WALK},
    world, Rgb, Soup, P2,
};
use crate::{
    city::Road,
    soup::linear,
    surface::{Pen, Surface},
};
use std::f32::consts::TAU;

/// A corner of a cross-section: how far to the right it is and how high, how much snow
/// lies there and how trodden that is.
type Part = (f32, f32, f32, f32);

/// The next cross-section of a strip, its corners from left to right, joined to the one
/// before without doubling any. Of `profile`, the corners `which` are drawn; the others
/// only say how the snow leans where they meet. The pen says what it lies on.
fn band(g: &mut Soup, p: P2, right: P2, first: bool, colour: Rgb, profile: &[Part], which: std::ops::Range<usize>) {
    let (base, n) = (g.pos.len() as u32, which.len() as u32);
    for j in which {
        let (x, y, snow, wear) = profile[j];
        let (a, b) = (profile[j.saturating_sub(1)], profile[(j + 1).min(profile.len() - 1)]);
        let slope = ((b.1 - a.1) / (b.0 - a.0).max(0.02)).clamp(-1.2, 1.2);
        let l = (1.0 + slope * slope).sqrt();
        g.pos.push(world(p.add(right.mul(x)), y));
        g.nor.push([-right.x * slope / l, 1.0 / l, right.y * slope / l]);
        g.col.push(linear(colour));
        g.uv.push(Pen { snow, wear, ..g.pen }.uv());
    }
    if !first {
        for j in 0..n - 1 {
            let b = base + j;
            let a = b - n;
            g.idx.extend_from_slice(&[a, a + 1, b, a + 1, b + 1, b]);
        }
    }
}

/// A stretch of another road, and whether that road starts with it or ends.
struct Over {
    a: P2,
    b: P2,
    half: f32,
    road: usize,
    starts: bool,
    ends: bool,
}

/// The stretches of other roads round about one stretch of road `own`: those that
/// run over it, then those that run along it.
fn near(roads: &[Road], own: usize, a: P2, b: P2) -> [Vec<Over>; 2] {
    let (dir, mid, walk) = (b.sub(a).norm(), a.lerp(b, 0.5), roads[own].pedestrian());
    let others = roads.iter().enumerate().filter(|&(i, r)| i != own && (walk || !r.pedestrian()));
    let (over, beside) = others
        .flat_map(|(road, r)| {
            let last = r.line.len().saturating_sub(2);
            r.line.windows(2).enumerate().map(move |(k, w)| Over { a: w[0], b: w[1], half: r.width * 0.5, road, starts: k == 0, ends: k == last })
        })
        .filter(|o| o.a.lerp(o.b, 0.5).dist(mid) < (o.a.dist(o.b) + a.dist(b)) * 0.5 + o.half + 20.0)
        .partition(|o| o.b.sub(o.a).norm().dot(dir).abs() < 0.85);
    [over, beside]
}

/// How far outside all of them a place is, metres: below nothing, it is on one.
fn outside<'a>(over: impl IntoIterator<Item = &'a Over>, p: P2) -> f32 {
    over.into_iter().map(|o| p.dist(nearest_on_segment(p, o.a, o.b)) - o.half).fold(f32::MAX, f32::min)
}

/// The same, of roads that run along. One that only goes on where this one ends is not
/// in its way: what is nearest of it is its end.
fn abreast<'a>(beside: impl IntoIterator<Item = &'a Over>, p: P2) -> f32 {
    let mut nearest: Vec<(usize, f32, bool)> = Vec::new();
    for o in beside {
        let at = nearest_on_segment(p, o.a, o.b);
        let here = (o.road, p.dist(at) - o.half, (o.starts && at.dist(o.a) < 0.01) || (o.ends && at.dist(o.b) < 0.01));
        match nearest.iter_mut().find(|n| n.0 == o.road) {
            Some(n) if n.1 <= here.1 => {}
            Some(n) => *n = here,
            None => nearest.push(here),
        }
    }
    nearest.iter().filter(|n| !n.2).map(|n| n.1).fold(f32::MAX, f32::min)
}

/// The parts of a line along road `own` that are on no other road: nothing is painted
/// in there. Of two that run along together the upper one keeps its `middle` line.
pub(super) fn between(roads: &[Road], own: usize, line: &[P2], middle: bool) -> Vec<Vec<P2>> {
    let mut parts: Vec<Vec<P2>> = Vec::new();
    let (mut open, mut last) = (false, P2::new(0.0, 0.0));
    for w in line.windows(2) {
        let [over, mut beside] = near(roads, own, w[0], w[1]);
        beside.retain(|o| !middle || o.road > own);
        let n = (w[0].dist(w[1]) / 0.5).ceil().max(1.0) as u32;
        for k in 0..=n {
            let p = w[0].lerp(w[1], k as f32 / n as f32);
            let clear = outside(&over, p).min(abreast(&beside, p)) >= 0.0;
            match parts.last_mut() {
                Some(part) if open && (!clear || k == n) => part.push(if clear { p } else { last }),
                _ if clear && !open => parts.push(vec![p]),
                _ => {}
            }
            (open, last) = (clear, p);
        }
    }
    parts.retain(|part| part.windows(2).map(|w| w[0].dist(w[1])).sum::<f32>() > 1.0);
    parts
}

/// What the wheels have worn through to the asphalt: two tracks in each lane, straying a
/// little from side to side, gone at the ends of the road where everybody turns off.
/// `tracks`, 0 to 1, says how much of that there is at a place.
pub(super) fn ruts(g: &mut Soup, walk: &Along, half: f32, (up, tar): (f32, Rgb), bed: Pen, tracks: &dyn Fn(P2) -> f32, id: i64) {
    g.pen = bed;
    let long = walk.long();
    let n = (long / 2.6).ceil().max(1.0) as u32;
    for (sign, wheel) in [(-1.0f32, -1.0f32), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
        if half < 3.1 && sign < 0.0 {
            continue;
        }
        let phase = hash01(id, 73) * TAU + sign;
        let lane = if half < 3.1 { 0.0 } else { half * 0.49 * sign };
        let there: Vec<f32> = (0..=n)
            .map(|k| long * k as f32 / n as f32)
            .map(|s| (s.min(long - s) / 3.0).clamp(0.0, 1.0) * tracks(walk.place(s).0))
            .collect();
        let mut begun = false;
        for k in 0..=n {
            // None where they are gone: its streaks would run across those of the other road.
            let there = match k as usize {
                k if there[k.saturating_sub(1)..(k + 2).min(there.len())].iter().any(|&t| t > 0.0) => there[k],
                _ => {
                    begun = false;
                    continue;
                }
            };
            let s = long * k as f32 / n as f32;
            let (p, dir) = walk.eased(s);
            let grit = hash01(id * 4096, 177 + k);
            let stray = 0.23 * (s * 0.18 + phase).sin() + 0.09 * (s * 0.53 + phase).sin();
            let bare = there * (0.66 + 0.26 * (s * 0.26 + phase).cos() + 0.2 * grit).clamp(0.3, 1.0);
            let (left, w) = (BED * (1.0 - 0.88 * bare), 0.15 + 0.06 * grit);
            let right = dir.right();
            let profile = [(-w * 2.7, up, BED, 1.0), (-w, up, left, 1.0), (w, up, left, 1.0), (w * 2.7, up, BED, 1.0)];
            band(g, p.add(right.mul(lane + wheel * 0.79 + stray)), right, !begun, tar, &profile, 0..4);
            begun = true;
        }
    }
}

/// What the plough throws up along the kerb, spilling over it onto the pavement: a drift
/// here, a bare kerb there, and nothing where people keep a way through (`open`).
pub(super) fn drift(g: &mut Soup, edge: &Edge, open: &dyn Fn(P2) -> bool, tar: Rgb, paving: Rgb, id: i64) {
    let long = edge.long();
    let n = (long / 1.5).ceil().max(4.0) as usize;
    // Lumps of one size or another, the last of them meeting the first.
    let lumps = |s: f32, size: f32, salt: u32| {
        let m = (long / size).round().max(1.0);
        let x = (s / long * m).min(m - 1.0e-3);
        let (j, f) = (x.floor(), x.fract());
        let v = |j: f32| hash01(id, salt + j.rem_euclid(m) as u32);
        v(j) + (v(j + 1.0) - v(j)) * f * f * (3.0 - 2.0 * f)
    };
    let places: Vec<(P2, P2, f32, f32)> = (0..=n)
        .map(|k| {
            let s = long * (k % n) as f32 / n as f32;
            let (p, out) = edge.stand(s);
            let (slow, fast) = (lumps(s, 13.0, 100_000), lumps(s, 2.6, 300_000));
            let a = ((0.62 * slow + 0.38 * fast - 0.39) / 0.24).clamp(0.0, 1.0);
            (p, out, if open(p) { 0.0 } else { a * a * (3.0 - 2.0 * a) }, fast)
        })
        .collect();
    const FOOT: f32 = -0.026;
    for (on, of, colour, which) in [("road", Surface::Asphalt, tar, 0..4), ("walk", Surface::Slabs, paving, 3..6)] {
        g.pen = Pen::new(of, 1.0, 0.4);
        let mut begun = false;
        for (k, &(p, out, a, fast)) in places.iter().enumerate() {
            let beside = places[k.saturating_sub(1)].2.max(places[(k + 1).min(n)].2);
            if a.max(beside) <= 0.02 {
                begun = false;
                continue;
            }
            let (h, deep, wide) = (a * (0.09 + 0.17 * fast), a * (0.40 + 0.75 * fast), a * (0.45 + 0.85 * (1.0 - fast)));
            let crest = 0.064 + h;
            let profile = [
                (-deep - 0.07, FOOT, BED, 1.0),
                (-0.62 * deep - 0.04, FOOT + 0.50 * (crest - FOOT), 0.97, 0.62),
                (-0.16 * deep, FOOT + 0.92 * (crest - FOOT), 1.0, 0.42),
                (0.07, crest, 1.0, 0.36),
                (0.09 + 0.42 * wide, WALK + 0.016 + 0.74 * h, 1.0, 0.32),
                (0.14 + wide, WALK + 0.005, 0.64, 0.72),
            ];
            debug_assert!(on == "road" || which.start == 3);
            band(g, p, out, !begun, colour, &profile, which.clone());
            begun = true;
        }
    }
}

/// Snow in a heap on what the pen is set to: a ragged outline that runs out into what
/// lies round it (the pen's snow and wear are those at the rim), steeper at the sides
/// than on top. `dirty`: how much of it has been trodden or come off the road.
pub fn mound(s: &mut Soup, at: P2, base: f32, h: f32, r: f32, id: i64, under: Rgb, dirty: f32) {
    const SPOKES: u32 = 14;
    const RINGS: [(f32, f32, f32); 4] = [(0.30, 0.93, 0.0), (0.58, 0.66, 0.0), (0.82, 0.26, 0.15), (1.0, 0.0, 1.0)];
    let n = s.pos.len() as u32;
    let rim = s.pen;
    let vertex = |s: &mut Soup, p: P2, up: f32, out: f32, dirty: f32| {
        let pen = Pen { snow: 1.0 + (rim.snow - 1.0) * out, wear: dirty + (rim.wear - dirty) * out, ..rim };
        s.pos.push(world(p, up));
        s.nor.push([0.0, 1.0, 0.0]);
        s.col.push(linear(under));
        s.uv.push(pen.uv());
    };
    vertex(s, at, base + h, 0.0, dirty);
    for (k, (along, high, out)) in RINGS.into_iter().enumerate() {
        for i in 0..SPOKES {
            let a = i as f32 * TAU / SPOKES as f32;
            let ragged = 0.74 + 0.34 * hash01(id, i + 141) + 0.20 * hash01(id, i / 3 + 171);
            let v = P2::new(a.cos(), a.sin() * 0.78).mul(r * along * (1.0 + (ragged - 1.0) * along));
            let lump = if k < 2 { 0.80 + 0.40 * hash01(id, i * 4 + k as u32 + 412) } else { 1.0 };
            vertex(s, at.add(v), base + h * high * lump, out, (dirty + 0.3 * (hash01(id, i + 60) - 0.5)).clamp(0.0, 1.0));
        }
    }
    let first = s.idx.len();
    for i in 0..SPOKES {
        let j = (i + 1) % SPOKES;
        s.idx.extend([n, n + 1 + i, n + 1 + j]);
        for k in 0..RINGS.len() as u32 - 1 {
            let (a, b) = (n + 1 + k * SPOKES, n + 1 + (k + 1) * SPOKES);
            s.idx.extend([a + i, b + i, b + j, a + i, b + j, a + j]);
        }
    }
    // Every corner faces the way the snow about it does.
    let mut sum = vec![[0.0f32; 3]; s.pos.len() - n as usize];
    for t in s.idx[first..].chunks_exact(3) {
        let [p, q, w] = [t[0], t[1], t[2]].map(|i| s.pos[i as usize]);
        let (u, v) = ([q[0] - p[0], q[1] - p[1], q[2] - p[2]], [w[0] - p[0], w[1] - p[1], w[2] - p[2]]);
        let face = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
        for i in t {
            for (to, c) in sum[(i - n) as usize].iter_mut().zip(face) {
                *to += c;
            }
        }
    }
    for (nor, v) in s.nor[n as usize..].iter_mut().zip(sum) {
        let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        if l > 1e-9 {
            *nor = v.map(|c| c / l);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::offset;
    use super::*;

    #[test]
    fn no_paint_runs_on_through_a_crossing() {
        let road = |width: f32, line: &[(f32, f32)]| Road {
            name: String::new(),
            name_ru: String::new(),
            kind: "residential".into(),
            width,
            line: line.iter().map(|&(x, y)| P2::new(x, y)).collect(),
        };
        // The first bends a little, and ends where the third goes on. The fourth runs
        // along it for a while, half on it.
        let roads = [
            road(10., &[(-60., 0.), (30., 0.), (60., 4.)]),
            road(8., &[(0., -50.), (0., 50.)]),
            road(10., &[(60., 4.), (90., 8.)]),
            road(10., &[(-60., 7.), (-20., 7.)]),
        ];
        // A bend in the road alongside leaves no gap on its outer side.
        let bent = [road(10., &[(-60., 0.), (-20., 0.)]), road(10., &[(-60., 11.), (-40., 7.), (-20., 11.)])];
        let [_, beside] = near(&bent, 0, P2::new(-60., 0.), P2::new(-20., 0.));
        assert!(abreast(&beside, P2::new(-40., 3.)) < 0.);
        let edge = between(&roads, 0, &offset(&roads[0].line, -4.88), false);
        assert!(edge.iter().flatten().all(|p| p.x > -20.5), "there is a line down the middle of the fourth's lane");
        let parts = between(&roads, 0, &roads[0].line, true);
        let ends: Vec<f32> = parts.iter().flat_map(|p| [p[0].x, p[p.len() - 1].x]).collect();
        assert_eq!(ends.len(), 4, "{ends:?}");
        assert!(ends.iter().zip([-60., -4., 4., 60.]).all(|(a, b)| (a - b).abs() < 0.6), "{ends:?}");
        assert!(parts.iter().flatten().any(|p| p.x == 30.), "the corner is in it");
    }
}
