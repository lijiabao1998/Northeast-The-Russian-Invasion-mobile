//! The town's trees. A few of each kind are grown, once for each look of the year,
//! and stood up all over town, each at its own size and turned its own way.

use super::{frost, hash01, Palette, Rgb, Soup, P2};
use crate::soup::linear;
use crate::soup::v3::{add, cross, dot, norm, times, V};
use std::f32::consts::TAU;

/// One tree of the town: which of `Scene::tree_shapes` it is, and how it stands.
#[derive(Clone, Copy, Debug)]
pub struct Tree {
    pub at: P2,
    pub scale: f32,
    pub yaw: f32,
    pub shape: usize,
}

/// The first eight line the avenues. Four of them stand by themselves; the young ones
/// have their stakes yet.
const OLD: usize = 4;
const AVENUE: usize = 8;
/// Then so many birches, and as many spruces, for the park by the river.
const PARK: usize = 3;
const SHAPES: usize = AVENUE + 2 * PARK;
/// Where the trunk was cut and the limbs begin, in metres at a scale of one.
const HEAD: f32 = 2.6;

pub(super) fn stand(city: &crate::city::City) -> Vec<Tree> {
    // The outlines of the houses and the trees come from two maps: a few meet.
    city.trees
        .iter()
        .enumerate()
        .filter(|(_, (at, _))| !super::building_near(city, *at, 0.25))
        .map(|(i, &(at, scale))| {
            let id = i as i64;
            let shape = (hash01(id, 3) * OLD as f32) as usize % OLD + if scale < 1.05 { OLD } else { 0 };
            Tree { at, scale, yaw: hash01(id, 1) * TAU, shape }
        })
        .collect()
}

/// One of the park's.
pub(super) fn in_park(at: P2, seed: i64) -> Tree {
    let kind = (hash01(seed, 4) * PARK as f32) as usize % PARK;
    let (scale, shape) = if hash01(seed, 1) < 0.55 {
        (0.78 + 0.40 * hash01(seed, 2), AVENUE + kind)
    } else {
        (0.85 + 0.45 * hash01(seed, 3), AVENUE + PARK + kind)
    };
    Tree { at, scale, yaw: hash01(seed, 5) * TAU, shape }
}

/// One somebody planted behind a block of flats, and nobody has cut back since.
pub(super) fn in_yard(at: P2, seed: i64) -> Tree {
    let kind = hash01(seed, 4);
    let shape = if kind < 0.22 { AVENUE + (kind / 0.22 * PARK as f32) as usize % PARK } else { (hash01(seed, 5) * AVENUE as f32) as usize % AVENUE };
    Tree { at, scale: 0.72 + 0.44 * hash01(seed, 6), yaw: hash01(seed, 7) * TAU, shape }
}

/// The snow swept up round their feet. It lies with the rest of the street's snow,
/// and looks like it.
pub(super) fn banks(trees: &[Tree], net: &super::street::Network, walls: &super::street::Walls, pal: &Palette, heaps: &mut Soup) {
    if pal.get("snow").is_none() {
        return;
    }
    for (i, t) in trees.iter().enumerate() {
        let id = 90_000 + i as i64;
        let size = t.scale * (0.80 + 0.45 * hash01(id, 5));
        let (base, pen, colour) = super::street::under(net, t.at, pal);
        heaps.pen = pen;
        let wide = (1.05 * size).min(walls.off(t.at) + 0.1);
        frost::mound(heaps, t.at, base - 0.01, 0.13 + 0.16 * size, wide, id, colour, 0.1 + 0.4 * hash01(id, 6));
    }
}

pub(super) fn shapes(pal: &Palette) -> Vec<Soup> {
    (0..SHAPES)
        .map(|k| {
            let id = 7000 + k as i64 * 400;
            match k {
                0..AVENUE => pollard(k >= OLD, id, pal),
                k if k < AVENUE + PARK => birch(id, pal),
                _ => spruce(id, pal),
            }
        })
        .collect()
}

/// What a limb is covered in: the bark, and the snow on whatever of it faces up.
#[derive(Clone, Copy)]
struct Skin {
    bark: Rgb,
    rime: Rgb,
    /// How much of the rime there is, 0 to 1.
    much: f32,
}

/// A trunk, a limb, a twig: rings of `sides` corners along a line, `r` metres from
/// its middle at each.
fn limb(s: &mut Soup, line: &[(V, f32)], sides: u32, skin: Skin, key: i64) {
    let base = s.pos.len() as u32;
    let last = line.len() - 1;
    let mut u = [1.0, 0.0, 0.0];
    for (k, &(p, r)) in line.iter().enumerate() {
        let d = norm(add(line[(k + 1).min(last)].0, times(line[k.saturating_sub(1)].0, -1.0)));
        // Carried along from ring to ring, so that it does not twist.
        u = norm(add(u, times(d, -dot(u, d))));
        let v = cross(d, u);
        for i in 0..sides {
            let a = i as f32 / sides as f32 * TAU;
            let n = add(times(u, a.cos()), times(v, a.sin()));
            let furrow = 0.80 + 0.36 * hash01(key + i64::from(i), 7) + 0.10 * hash01(key + k as i64 * 31 + i64::from(i), 8);
            let lies = ((n[1] - 0.15) / 0.55).clamp(0.0, 1.0) * skin.much;
            let bark = Rgb { r: skin.bark.r * furrow, g: skin.bark.g * furrow, b: skin.bark.b * furrow };
            s.pos.push(add(p, times(n, r)));
            s.nor.push(n);
            s.col.push(linear(if lies > 0.0 { bark.mix(skin.rime, lies) } else { bark }));
            s.uv.push([0.0, 0.0]);
        }
    }
    for k in 0..last as u32 {
        for i in 0..sides {
            let j = (i + 1) % sides;
            let (a, b) = (base + k * sides, base + (k + 1) * sides);
            s.idx.extend([a + i, a + j, b + j, a + i, b + j, b + i]);
        }
    }
}

/// A tree of the avenues.
fn pollard(young: bool, id: i64, pal: &Palette) -> Soup {
    let mut s = Soup::default();
    let snow = pal.get("snow");
    let winter = !snow.is_none();
    let much = if winter { 0.50 + 0.30 * hash01(id, 2) } else { 0.0 };
    let bark = pal.get("tree_bark");
    let skin = Skin { bark, rime: if winter { bark.mix(snow, 0.80) } else { bark }, much };
    let smooth = |c: Rgb| Skin { bark: c, rime: c, much: 0.0 };

    // The trunk: limewashed up to a red ring, as along all of Heihe's avenues.
    let lean = P2::new(hash01(id, 4) - 0.5, hash01(id, 5) - 0.5).mul(0.34);
    let up = |y: f32| {
        let t = (y / HEAD).powi(2);
        [lean.x * t, y, -lean.y * t]
    };
    limb(&mut s, &[(up(-0.05), 0.290), (up(0.10), 0.222), (up(0.34), 0.188), (up(0.75), 0.176), (up(1.15), 0.170)], 9, smooth(pal.get("tree_lime")), id);
    limb(&mut s, &[(up(1.15), 0.176), (up(1.22), 0.175)], 9, smooth(pal.get("brick_red")), id + 20);
    limb(&mut s, &[(up(1.22), 0.168), (up(1.70), 0.160), (up(2.15), 0.158), (up(2.45), 0.182), (up(HEAD), 0.150), (up(HEAD + 0.06), 0.02)], 9, skin, id + 40);

    // Cut back to its head every few years: the limbs all start from there, and
    // each of them forks and forks again.
    let mut tips: Vec<(V, f32)> = Vec::new();
    let limbs = 5 + (hash01(id, 6) * 2.0) as i64;
    for i in 0..limbs {
        let key = id + 60 + i * 20;
        let h = |k: u32| hash01(key, k);
        let a = (i as f32 + 0.55 * (h(10) - 0.5)) / limbs as f32 * TAU;
        let way = [a.cos(), 0.0, -a.sin()];
        let side = [way[2], 0.0, -way[0]];
        let (out, high, sway) = (0.62 + 0.62 * h(11), 1.15 + 1.05 * h(12), 0.36 * (h(13) - 0.5));
        let root = up(HEAD - 0.30 + 0.24 * h(14));
        let at = |t: f32| {
            let o = out * (1.0 - (1.0 - t).powf(1.7));
            add(add(root, times(way, 0.10 + o)), add(times(side, sway * (t * 5.0).sin() * t), [0.0, high * t.powf(1.22), 0.0]))
        };
        let line: Vec<_> = [0.0, 0.22, 0.48, 0.74, 1.0].into_iter().map(|t| (at(t), 0.088 - 0.058 * t)).collect();
        limb(&mut s, &line, 5, skin, key);
        for (j, t) in [0.42, 0.66, 0.86, 1.0].into_iter().enumerate() {
            let key = key * 8 + j as i64;
            let h = |k: u32| hash01(key, k);
            let turn = if j == 3 { 0.5 * (h(20) - 0.5) } else { (if j % 2 == 0 { 1.0 } else { -1.0 }) * (0.55 + 0.75 * h(20)) };
            let way = add(times(way, turn.cos()), times(side, turn.sin()));
            let side = [way[2], 0.0, -way[0]];
            let (out, high) = (0.26 + 0.44 * h(21), 0.62 + 0.80 * h(22));
            let root = at(t);
            let at = |t: f32| add(add(root, times(way, out * t)), add(times(side, 0.10 * (h(23) - 0.5) * (t * 4.0).sin()), [0.0, high * (0.35 * t + 0.65 * t * t), 0.0]));
            limb(&mut s, &[(at(0.0), 0.036), (at(0.5), 0.026), (at(1.0), 0.014)], 4, skin, key);
            tips.push((at(0.6), 0.50));
            tips.push((at(1.0), 0.42));
            for (k, t) in [0.38, 0.62, 0.84, 1.0].into_iter().enumerate() {
                let h = |n: u32| hash01(key * 8 + k as i64, n);
                let turn = (h(30) - 0.5) * 2.6;
                let way = add(times(way, turn.cos()), times(side, turn.sin()));
                let root = at(t);
                let (out, high) = (0.10 + 0.30 * h(31), 0.34 + 0.46 * h(32));
                let bend = add(root, add(times(way, out * 0.6), [0.0, high * 0.42, 0.0]));
                limb(&mut s, &[(root, 0.015), (bend, 0.011), (add(root, add(times(way, out), [0.0, high, 0.0])), 0.005)], 3, skin, key * 8 + k as i64);
            }
        }
    }

    let leaves = pal.get_or("foliage", Rgb::NONE);
    if !leaves.is_none() {
        leaf(&mut s, &tips, leaves, id);
    }

    // Two stakes and a rail hold a young one up until its roots have taken.
    if young {
        let stake = pal.get("tree_stake");
        let a = hash01(id, 11) * TAU;
        for k in 0..3 {
            let a = a + k as f32 * TAU / 3.0;
            let d = [a.cos(), 0.0, -a.sin()];
            limb(&mut s, &[(times(d, 0.62), 0.034), (add(times(d, 0.15), [0.0, 1.28, 0.0]), 0.030), (add(times(d, 0.12), [0.0, 1.36, 0.0]), 0.004)], 5, smooth(stake), id + 300 + k);
        }
    }
    straw(&mut s, id, pal);
    s
}

/// Last year's grass, gone to seed round the foot.
fn straw(s: &mut Soup, id: i64, pal: &Palette) {
    let straw = pal.get("tree_stake").mix(pal.get("tactile_yellow"), 0.34);
    for k in 0..11 {
        let h = |n: u32| hash01(id + 330 + k, n);
        let a = h(40) * TAU * 0.4 + hash01(id, 41) * TAU;
        let d = [a.cos(), 0.0, -a.sin()];
        let root = add(times(d, 0.34 + 0.45 * h(42)), [0.0, 0.05, 0.0]);
        let tip = add(root, add(times(d, 0.10 + 0.12 * h(43)), [0.06 * (h(44) - 0.5), 0.30 + 0.34 * h(45), 0.0]));
        limb(s, &[(root, 0.009), (tip, 0.004)], 3, Skin { bark: straw, rime: straw, much: 0.0 }, id + 330 + k);
    }
}

const PAPER: Rgb = Rgb { r: 0.86, g: 0.86, b: 0.85 };
const SCAR: Rgb = Rgb { r: 0.17, g: 0.16, b: 0.16 };

/// A birch: one white stem with its black scars, and fine dark twigs that bend over
/// at the ends.
fn birch(id: i64, pal: &Palette) -> Soup {
    const TALL: f32 = 6.3;
    const SIDES: u32 = 7;
    const RINGS: u32 = 40;
    const LIMBS: i64 = 19;
    let mut s = Soup::default();
    let snow = pal.get("snow");
    let twig = pal.get("tree_bark").mix(SCAR, 0.45);
    let skin = Skin { bark: twig, rime: twig.mix(snow, 0.70), much: if snow.is_none() { 0.0 } else { 0.35 + 0.25 * hash01(id, 2) } };
    let up = |y: f32| {
        let t = y / TALL;
        let sway = |k: u32, turns: f32| 0.62 * (hash01(id, k) - 0.5) * t * (t * turns + hash01(id, k + 1) * TAU).sin();
        [sway(3, 5.0), y, sway(5, 4.2)]
    };

    let height = |k: u32| -0.05 + (TALL + 0.05) * k as f32 / RINGS as f32;
    let stem: Vec<_> = (0..=RINGS)
        .map(|k| {
            let y = height(k);
            (up(y), 0.112 * (1.0 - y / TALL).max(0.0).powf(0.85) + 0.007 + 0.05 * (1.0 - y / 0.28).clamp(0.0, 1.0))
        })
        .collect();
    limb(&mut s, &stem, SIDES, Skin { bark: PAPER, rime: PAPER, much: 0.0 }, id);
    for (i, c) in s.col.iter_mut().enumerate() {
        let (ring, corner) = (i as u32 / SIDES, i as u32 % SIDES);
        let y = height(ring);
        // Rough and dark at the foot, then scars, the widest where a limb came away.
        let ringed = hash01(id + i64::from(ring), 9) < 0.20 && (corner + (hash01(id + i64::from(ring), 10) * 7.0) as u32) % SIDES < 3;
        let dark = if ringed || hash01(id + i as i64, 11) < 0.10 { 0.90 } else { 0.10 * hash01(id + i as i64, 12) };
        let dark = dark.max((0.85 - 1.5 * y).clamp(0.0, 0.8) * (0.6 + 0.4 * hash01(id + i as i64, 13)));
        *c = linear(PAPER.mix(SCAR, dark).mix(twig, (4.0 * (y / TALL - 0.72)).clamp(0.0, 0.9)));
    }

    let mut tips: Vec<(V, f32)> = Vec::new();
    for i in 0..LIMBS {
        let key = id + 60 + i * 12;
        let h = |k: u32| hash01(key, k);
        let t = 0.27 + 0.70 * (i as f32 + 0.6 * h(20)) / LIMBS as f32;
        let a = i as f32 * 2.4 + h(21);
        let way = [a.cos(), 0.0, -a.sin()];
        let side = [way[2], 0.0, -way[0]];
        let len = (1.60 - 1.10 * ((t - 0.42).abs() / 0.58).powf(1.3)) * (0.78 + 0.44 * h(22));
        let root = up(t * TALL);
        // Up and out, and over at the end.
        let at = |u: f32| add(add(root, times(way, 0.64 * len * u)), [0.0, len * (1.15 * u - 0.52 * u * u * u), 0.0]);
        let line: Vec<_> = [0.0, 0.3, 0.6, 0.85, 1.0].into_iter().map(|u| (at(u), 0.030 - 0.023 * u)).collect();
        limb(&mut s, &line, 4, skin, key);
        for (j, u) in [0.34, 0.52, 0.70, 0.86, 1.0].into_iter().enumerate() {
            let key = key * 8 + j as i64;
            let h = |k: u32| hash01(key, k);
            let turn = (h(30) - 0.5) * 2.4;
            let way = add(times(way, turn.cos()), times(side, turn.sin()));
            let out = 0.14 + 0.24 * h(31);
            let bend = add(at(u), add(times(way, 0.65 * out), [0.0, 0.10, 0.0]));
            let end = add(at(u), add(times(way, out), [0.0, -0.06 - 0.34 * h(32), 0.0]));
            limb(&mut s, &[(at(u), 0.011), (bend, 0.008), (end, 0.004)], 3, skin, key);
            if j % 2 == 0 {
                tips.push((bend, 0.36));
            }
        }
    }
    let leaves = pal.get_or("foliage", Rgb::NONE);
    if !leaves.is_none() {
        // A little lighter than the town's other trees.
        leaf(&mut s, &tips, leaves.mix(Rgb { r: 1.0, g: 1.0, b: 0.75 }, 0.12), id);
    }
    straw(&mut s, id, pal);
    s
}

/// One face, turned so that it is seen from where its corners look.
fn face(s: &mut Soup, corners: [(V, V, Rgb); 3]) {
    let base = s.pos.len() as u32;
    for (p, n, c) in corners {
        s.pos.push(p);
        s.nor.push(norm(n));
        s.col.push(linear(c));
        s.uv.push([0.0, 0.0]);
    }
    let [a, b, c] = corners.map(|(p, _, _)| p);
    let lies = cross(add(b, times(a, -1.0)), add(c, times(a, -1.0)));
    let (b, c) = if dot(lies, corners[0].1) > 0.0 { (1, 2) } else { (2, 1) };
    s.idx.extend([base, base + b, base + c]);
}

/// A spruce: tier over tier of boughs with their twigs out to either side, and the
/// snow lying along the middle of each.
fn spruce(id: i64, pal: &Palette) -> Soup {
    const TALL: f32 = 5.7;
    const TIERS: i64 = 13;
    const UP: V = [0.0, 1.0, 0.0];
    let mut s = Soup::default();
    let snow = pal.get("snow");
    let winter = !snow.is_none();
    let (green, black) = (pal.get("foliage_spruce"), Rgb { r: 0.0, g: 0.0, b: 0.0 });
    let bark = pal.get("bark_pine_upper");
    limb(
        &mut s,
        &[([0.0, -0.05, 0.0], 0.17), ([0.0, 0.35, 0.0], 0.115), ([0.0, 0.5 * TALL, 0.0], 0.065), ([0.0, TALL, 0.0], 0.010)],
        7,
        Skin { bark, rime: bark, much: 0.0 },
        id,
    );
    for tier in 0..TIERS {
        let t = tier as f32 / (TIERS - 1) as f32;
        let root = [0.0, 0.60 + (TALL - 0.80) * t.powf(0.90), 0.0];
        let reach = 0.16 + 1.46 * (1.0 - t).powf(0.80) * (0.92 + 0.16 * hash01(id + tier, 14));
        let boughs = 9 - (4.0 * t) as i64;
        for b in 0..boughs {
            let key = id * 31 + tier * 16 + b;
            let h = |k: u32| hash01(key, k);
            let a = hash01(id + tier, 15) * TAU + (b as f32 + 0.5 * h(1)) / boughs as f32 * TAU;
            let way = [a.cos(), 0.0, -a.sin()];
            let side = [way[2], 0.0, -way[0]];
            let len = reach * (0.80 + 0.36 * h(2));
            // The low ones hang, more so under snow; the top ones still reach up.
            let fall = 0.46 - 0.85 * t + 0.16 * (h(3) - 0.5) + if winter { 0.10 } else { 0.0 };
            let at = |u: f32| add(root, add(times(way, len * u), [0.0, -fall * len * u * (1.45 - 0.45 * u), 0.0]));
            let lies = if winter { 0.40 + 0.35 * h(4) } else { 0.0 };
            let spine = |u: f32| {
                let dark = green.mix(black, 0.55 * (1.0 - u) + 0.10 * h(5));
                (at(u), add(UP, times(way, 0.35)), if winter { dark.mix(snow, lies * (0.35 + 0.65 * u)) } else { dark })
            };
            let end = green.mix(black, 0.18 * h(6));
            let end = if winter { end.mix(snow, 0.10 + 0.16 * h(7)) } else { end };
            for k in 0..5u32 {
                let u = k as f32 / 5.0;
                for hand in [-1.0, 1.0] {
                    let h = |n: u32| hash01(key * 11 + i64::from(k) * 2 + i64::from(hand > 0.0), n);
                    let wide = (0.42 * len * (1.0 - u).powf(0.7) + 0.05) * (0.75 + 0.5 * h(16));
                    let tip = add(at(u + 0.24 + 0.12 * h(17)), add(times(side, hand * wide), [0.0, -0.26 * wide, 0.0]));
                    let out = add(add(times(UP, 0.7), times(way, 0.5)), times(side, 0.5 * hand));
                    face(&mut s, [spine(u), spine(u + 0.27), (tip, out, end)]);
                }
            }
            let (l, r) = (add(at(0.80), times(side, -0.035)), add(at(0.80), times(side, 0.035)));
            let (_, n, c) = spine(0.80);
            face(&mut s, [(l, n, c), (r, n, c), (at(1.10), add(UP, way), end)]);
            if winter && h(8) < 0.78 {
                pad(&mut s, |v| at(0.20 + 0.10 * h(9) + (0.50 + 0.18 * h(10)) * v), side, 0.13 * len + 0.05, 0.05 + 0.05 * h(11), snow);
            }
        }
    }
    s
}

/// Snow lying along a bough: `line` from its one end at 0 to the other at 1.
fn pad(s: &mut Soup, line: impl Fn(f32) -> V, side: V, wide: f32, high: f32, snow: Rgb) {
    let shade = snow.mix(Rgb { r: 0.45, g: 0.52, b: 0.64 }, 0.22);
    let station = |k: usize| {
        let full = [0.10, 0.92, 1.0, 0.12][k];
        let at = line(k as f32 / 3.0);
        let edge = |hand: f32| (add(at, times(side, hand * wide * full)), add([0.0, 0.6, 0.0], times(side, hand)), shade);
        (edge(-1.0), (add(at, [0.0, high * full + 0.012, 0.0]), [0.0, 1.0, 0.0], snow), edge(1.0))
    };
    for k in 0..3 {
        let ((a, b, c), (d, e, f)) = (station(k), station(k + 1));
        for corners in [[b, a, d], [b, d, e], [b, e, f], [b, f, c]] {
            face(s, corners);
        }
    }
}

/// The crown in leaf: sprays of leaves about every tip, dark underneath.
fn leaf(s: &mut Soup, tips: &[(V, f32)], leaves: Rgb, id: i64) {
    let black = Rgb { r: 0.0, g: 0.0, b: 0.0 };
    let low = tips.iter().map(|(p, _)| p[1]).fold(f32::MAX, f32::min) - 0.3;
    let high = tips.iter().map(|(p, _)| p[1]).fold(f32::MIN, f32::max) + 0.4;
    let mid = [0.0, low + 0.35 * (high - low), 0.0];
    for (t, &(tip, r)) in tips.iter().enumerate() {
        for k in 0..15 {
            let key = id * 97 + (t * 32 + k) as i64;
            let h = |n: u32| hash01(key, n);
            let d = norm([h(50) - 0.5, (h(51) - 0.42) * 0.9, h(52) - 0.5]);
            let at = add(tip, times(d, r * h(53).powf(0.45)));
            // Lit as the round head of a tree is, not leaf by leaf.
            let out = norm(add(times(norm(add(at, times(mid, -1.0))), 1.0), add(times(d, 0.6), [0.0, 0.35, 0.0])));
            let flat = norm(add(out, times([h(54) - 0.5, h(55) - 0.5, h(56) - 0.5], 1.5)));
            let u = norm(cross(flat, [0.31, 0.52, 0.79]));
            let v = cross(flat, u);
            let size = 0.13 + 0.10 * h(57);
            let shade = 0.42 * (1.0 - ((at[1] - low) / (high - low)).clamp(0.0, 1.0)) + 0.22 * h(58);
            let c = linear(if k == 0 { leaves } else { leaves.mix(black, shade) });
            let base = s.pos.len() as u32;
            for (i, a) in [0.0f32, 0.24, 0.5, 0.74].into_iter().enumerate() {
                let a = a * TAU;
                let long = size * [1.25, 0.62, 1.05, 0.70][i] * (0.8 + 0.4 * h(60 + i as u32));
                s.pos.push(add(at, add(times(u, a.cos() * long), times(v, a.sin() * long))));
                s.nor.push(out);
                s.col.push(c);
                s.uv.push([0.0, 0.0]);
            }
            s.idx.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::look::{Foliage, Season, SnowCover};

    #[test]
    fn the_trees_are_whole_in_every_season() {
        let (city, pal) = crate::load_heihe().unwrap();
        let summer = Season { snow: SnowCover::None, river_open: true, thin_ice: false, foliage: Foliage::Summer };
        for season in [Season::WINTER, summer] {
            let grown = shapes(&pal.seasonal(&season));
            assert_eq!(grown.len(), SHAPES);
            for (k, s) in grown.iter().enumerate() {
                assert!((900..4400).contains(&s.triangles()), "shape {k} has {} triangles", s.triangles());
                let high = s.pos.iter().map(|p| p[1]).fold(f32::MIN, f32::max);
                assert!((4.0..7.5).contains(&high), "shape {k} is {high} m high");
                assert!(s.col.iter().flatten().all(|v| v.is_finite()) && s.nor.iter().all(|n| (dot(*n, *n) - 1.0).abs() < 0.01));
                // The bark faces outward.
                let outward = s.idx.chunks_exact(3).take(400).filter(|t| {
                    let [a, b, c] = [t[0], t[1], t[2]].map(|i| s.pos[i as usize]);
                    let face = cross(add(b, times(a, -1.0)), add(c, times(a, -1.0)));
                    dot(face, s.nor[t[0] as usize]) > 0.0
                });
                assert!(outward.count() > 380, "shape {k} is inside out");
            }
        }
        let stood = stand(&city);
        let gone = city.trees.len() - stood.len();
        assert!((1..12).contains(&gone) && stood.iter().all(|t| !crate::scene::building_near(&city, t.at, 0.2)), "{gone} stood in a house");
        assert!((0..AVENUE).all(|k| stood.iter().filter(|t| t.shape == k).count() > 5), "every shape is used");
        let park: Vec<_> = crate::scene::build(&city, &pal).trees.split_off(stood.len());
        assert!((AVENUE..SHAPES).all(|k| park.iter().filter(|t| t.shape == k).count() > 5), "and in the park");
        assert!(park.iter().all(|t| !city.in_traffic(t.at, 0.0)));
    }
}
