//! Winter surfaces, built once per season. Dimensions are metres. All randomness
//! is keyed to the site; no draws from the survival or network simulation.
use super::{hash01, nearest_on_segment, offset, world, Palette, Rgb, Soup, P2};
use crate::{city::Road, geom::point_in_ring, soup::linear};
use std::f32::consts::TAU;

fn vertex(g: &mut Soup, p: P2, h: f32, color: Rgb) {
    g.pos.push(world(p, h));
    g.col.push(linear(color));
    g.uv.push([p.x * 0.1, p.y * 0.1]);
    g.nor.push([0., 1., 0.]);
}

// Cross-sections from left to right, joined without duplicating edge vertices.
fn band<const N: usize>(
    g: &mut Soup,
    p: P2,
    right: P2,
    first: bool,
    profile: [(f32, f32, Rgb); N],
) {
    let base = g.pos.len() as u32;
    for (x, y, c) in profile {
        vertex(g, p.add(right.mul(x)), y, c);
    }
    if !first {
        for j in 0..N as u32 - 1 {
            let b = base + j;
            let a = b - N as u32;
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

pub(super) fn street(g: &mut Soup, roads: &[Road], own: usize, lift: f32, pal: &Palette) {
    let (road, id) = (&roads[own], own as i64);
    let snow = pal.get("snow");
    let dirty = pal.get("snow_dirty");
    let tar = pal.get("asphalt");
    let roadbed = tar.mix(pal.get("asphalt_snow_film"), 0.65);
    let walk = road.pedestrian();
    let half = if walk { road.width.max(3.) } else { road.width } * 0.5;
    let base = if walk {
        pal.get("granite_paving").mix(snow, 0.35)
    } else {
        roadbed
    };
    let y = lift + if walk { 0.033 } else { 0.044 };
    g.ribbon(&road.line, half * 2., y - 0.003, base);
    // The road walked from end to end: where its middle is, which way is right, how
    // far along that is, and on which of its stretches.
    let edge = offset(&road.line, 1.);
    let right = |corner: usize| edge[corner].sub(road.line[corner]);
    let (mut places, mut around, mut whole) = (Vec::new(), Vec::new(), 0.);
    for (seg, pair) in road.line.windows(2).enumerate() {
        let len = pair[0].dist(pair[1]);
        let steps = (len / 1.75).ceil().max(1.) as u32;
        for k in u32::from(seg > 0)..=steps {
            let t = k as f32 / steps as f32;
            places.push((pair[0].lerp(pair[1], t), right(seg).lerp(right(seg + 1), t).norm(), whole + len * t, seg));
        }
        around.push(near(roads, own, pair[0], pair[1]));
        whole += len;
    }
    // The paired ruts weave together, retaining the track width as they stray
    // across the lane. They run out at the ends of the road, and where one laid
    // over this one has ruts of its own.
    for (sign, wheel) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
        if walk || (half < 3.1 && sign < 0.) {
            continue;
        }
        let phase = hash01(id, 73) * TAU + sign;
        let lane = if half < 3.1 { 0. } else { half * 0.49 * sign };
        for (k, &(middle, right, s, seg)) in places.iter().enumerate() {
            let grit = hash01(id * 4096, 177 + k as u32);
            let stray = 0.23 * (s * 0.18 + phase).sin() + 0.09 * (s * 0.53 + phase).sin();
            let p = middle.add(right.mul(lane + wheel * 0.79 + stray));
            let [over, beside] = &around[seg];
            let (over, beside) = (over.iter().filter(|o| o.road > own), beside.iter().filter(|o| o.road > own));
            let room = outside(over, p).min(abreast(beside, p)).min(s).min(whole - s);
            let there = (room / 3.).clamp(0., 1.);
            let wear = there * (0.59 + 0.29 * (s * 0.26 + phase).cos() + 0.21 * grit).clamp(0., 1.);
            let w = 0.17 + 0.07 * grit;
            let profile = [
                (-w * 2.1, y, base),
                (-w, y, base.mix(dirty, 0.34 * grit * there)),
                (-w * 0.54, y, base.mix(tar, wear * 0.85)),
                (w * 0.45, y, base.mix(tar, wear)),
                (w * 1.8, y, base),
            ];
            band(g, p, right, k == 0, profile);
        }
    }
    // What the plough leaves along either side: a single drift from end to end,
    // broken off where another road runs through or the next one is as good as joined
    // to this.
    for sign in [-1., 1.] {
        let id = id * 2 + i64::from(sign > 0.);
        let edge = |middle: P2, right: P2| middle.add(right.mul((half - 0.04) * sign));
        let room = |&(middle, right, s, seg): &(P2, P2, f32, usize)| {
            let (at, [over, beside]) = (edge(middle, right), &around[seg]);
            (outside(over, at) - 0.3).min(abreast(beside, at) + 0.6).min(s).min(whole - s)
        };
        // Looked at closer together where it stops, so that it stops in a round end
        // and not in a long point.
        const END: f32 = 1.5;
        let mut drift: Vec<((P2, P2, f32, usize), f32)> = Vec::new();
        for &place in &places {
            let here = room(&place);
            if let Some(&(last, was)) = drift.last() {
                let mut stops = [0., 0.08, 0.27, 0.6].map(|part| (part * END - was) / (here - was));
                stops.sort_by(f32::total_cmp);
                for t in stops.into_iter().filter(|t| (0.001..0.999).contains(t)) {
                    let p = (last.0.lerp(place.0, t), last.1.lerp(place.1, t).norm(), last.2 + (place.2 - last.2) * t, place.3);
                    drift.push((p, room(&p)));
                }
            }
            drift.push((place, here));
        }
        let there: Vec<f32> = drift.iter().map(|(_, room)| (room / END).clamp(0., 1.)).map(|x| (x * (2. - x)).sqrt()).collect();
        let phase = hash01(id, 74) * TAU;
        let lump = |j: f32| hash01(id, 901 + j as u32);
        let mut begun = false;
        for (k, &((middle, right, s, seg), _)) in drift.iter().enumerate() {
            if there[k.saturating_sub(1)..(k + 2).min(there.len())].iter().all(|&v| v <= 0.) {
                begun = false;
                continue;
            }
            let (j, part) = ((s / 1.75).floor(), (s / 1.75).fract());
            let q = lump(j) + (lump(j + 1.) - lump(j)) * part;
            let wave = (s * 0.45 + phase).sin();
            let depth = there[k] * (0.42 + 0.39 * q + 0.18 * wave);
            let high = y + depth * 0.23;
            // Where the next roadway begins at once it runs out onto that one.
            let foot = edge(middle, right).add(right.mul((0.82 + q) * depth * sign));
            let next = (abreast(&around[seg][1], foot) / 0.6).clamp(0., 1.);
            let mut profile = [
                (-(0.42 + 0.73 * q + 0.29 * wave) * there[k], y, base),
                (-0.39 * depth, y + 0.005, dirty.mix(base, 0.38)),
                (0.04 * depth, high, dirty.mix(snow, 0.75)),
                (0.52 * depth, high - 0.04 * depth, snow),
                ((0.82 + q) * depth, y - 0.022, dirty.mix(base, 0.35).mix(roadbed, 1. - next)),
            ];
            if sign < 0. {
                profile.reverse();
                for v in &mut profile {
                    v.0 *= sign;
                }
            }
            // Give the two sides of the drift different normals in the sun.
            let n = g.pos.len();
            band(g, edge(middle, right), right, !begun, profile);
            begun = true;
            for (i, tilt) in [0., -0.32, -0.07, 0.23, 0.].into_iter().enumerate() {
                let slope = tilt * depth;
                g.nor[n + i] = [right.x * slope, (1. - slope * slope).sqrt(), -right.y * slope];
            }
        }
    }
}

/// Snow in a heap: a ragged outline that runs out into what it lies on (`edge` is
/// the colour there), steeper at the sides than on top.
pub(super) fn mound(s: &mut Soup, at: P2, base: f32, h: f32, r: f32, id: i64, snow: Rgb, edge: Rgb) {
    const SPOKES: u32 = 14;
    const RINGS: [(f32, f32, f32); 4] = [(0.30, 0.93, 0.0), (0.58, 0.66, 0.10), (0.82, 0.26, 0.42), (1.0, 0.0, 1.0)];
    if snow.is_none() {
        return;
    }
    let n = s.pos.len() as u32;
    vertex(s, at, base + h, snow);
    for (k, (along, high, dull)) in RINGS.into_iter().enumerate() {
        for i in 0..SPOKES {
            let a = i as f32 * TAU / SPOKES as f32;
            let ragged = 0.74 + 0.34 * hash01(id, i + 141) + 0.20 * hash01(id, i / 3 + 171);
            let v = P2::new(a.cos(), a.sin() * 0.78).mul(r * along * (1.0 + (ragged - 1.0) * along));
            let lump = if k < 2 { 0.80 + 0.40 * hash01(id, i * 4 + k as u32 + 412) } else { 1.0 };
            vertex(s, at.add(v), base + h * high * lump, snow.mix(edge, (dull + 0.10 * (hash01(id, i + 60) - 0.5)).clamp(0.0, 1.0)));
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

pub(super) fn roof(s: &mut Soup, ring: &[P2], top: f32, id: i64, pal: &Palette) {
    let snow = pal.get("snow");
    if snow.is_none() || ring.len() < 3 {
        return;
    }
    let metal = pal.get("asphalt");
    let dirty = pal.get("snow_dirty");
    let margin = |p: P2| {
        (0..ring.len())
            .all(|j| p.dist(nearest_on_segment(p, ring[j], ring[(j + 1) % ring.len()])) > 2.65)
    };
    let mut vents: Vec<P2> = Vec::new();
    for (i, &a) in ring.iter().enumerate() {
        let b = ring[(i + 1) % ring.len()];
        let edge = b.sub(a);
        if edge.len() < 10. {
            continue;
        }
        let dir = edge.norm();
        let out = dir.right();
        let key = id.wrapping_add(i as i64);
        // Thinner snow under the parapet. Vary the band with the lee side.
        let width = 0.46 + 0.56 * hash01(key, 172);
        let inner = out.mul(-width);
        let aa = a.add(dir.mul(width));
        let bb = b.sub(dir.mul(width));
        if [aa, bb].iter().all(|p| point_in_ring(p.add(inner), ring)) {
            for (j, p) in [aa, bb].into_iter().enumerate() {
                band(
                    s,
                    p,
                    out,
                    j == 0,
                    [
                        (-width, top + 0.014, snow),
                        (-0.12, top + 0.014, dirty.mix(metal, 0.28)),
                        (0., top + 0.014, metal),
                    ],
                );
            }
        }
        // Low capped exhausts sit below the parapet. Reject concave cutouts.
        for k in 0..(edge.len() / 14.).ceil().min(5.) as u32 {
            let site = a
                .lerp(b, (k as f32 + 0.5) / (edge.len() / 14.).ceil())
                .sub(out.mul(3.6 + 1.8 * hash01(key, k + 52)));
            if !point_in_ring(site, ring) || !margin(site) {
                continue;
            }
            let yaw = dir.y.atan2(dir.x);
            let t = hash01(key, 231 + k);
            if t <= 0.29 || vents.iter().any(|p| p.dist(site) < 5.4) {
                continue;
            }
            vents.push(site);
            mound(
                s,
                site,
                top + 0.012,
                0.018,
                1.45 + t * 0.48,
                key.wrapping_add(k as i64),
                dirty.mix(metal, 0.38),
                snow,
            );
            {
                s.boxed(
                    site,
                    top,
                    [1.18, 0.42, 0.76],
                    yaw,
                    pal.get("parapet").mix(metal, 0.36),
                );
                s.boxed(site, top + 0.42, [1.31, 0.12, 0.85], yaw, metal);
                s.boxed(site, top + 0.54, [1.25, 0.09, 0.8], yaw, snow);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neither_snow_nor_paint_runs_on_through_a_crossing() {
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
        let (_, pal) = crate::load_heihe().unwrap();
        let mut g = Soup::default();
        street(&mut g, &roads, 0, 0., &pal);
        let high: Vec<P2> = g.pos.iter().filter(|p| p[1] > 0.075).map(|p| P2::new(p[0], -p[2])).collect();
        assert!(high.iter().all(|p| p.x.abs() > 4.2), "there is a bank of snow on the other road");
        assert!([-1., 1.].iter().all(|side| high.iter().any(|p| (4.2..4.9).contains(&(p.x * side)))), "the bank ends in a point");
        for x in [-55., -30., -8.5, 8.5, 30., 55.] {
            for side in [-1., 1.] {
                let snow = high.iter().any(|p| (p.x - x).abs() < 2. && (p.y * side - 5.).abs() < 5.);
                assert_eq!(snow, x > -20. || side < 0., "snow at {x}, {side}");
            }
        }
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
