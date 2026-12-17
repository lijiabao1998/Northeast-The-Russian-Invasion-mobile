//! What stands along the river and on the squares more than once: lamps, benches, flags,
//! boards, posts of split stone, steelwork.

use super::*;
use crate::soup::v3::{add, cross, norm, times, V};
use std::f32::consts::TAU;

/// How far along, how far across (to the left) and how high.
pub(super) type At = (f32, f32, f32);

/// A place on the map with directions of its own.
#[derive(Clone, Copy, Debug)]
pub(super) struct Spot {
    pub at: P2,
    /// Along it.
    pub x: P2,
}

impl Spot {
    pub fn new(at: P2, x: P2) -> Spot {
        Spot { at, x: x.norm() }
    }

    pub fn y(&self) -> P2 {
        P2::new(-self.x.y, self.x.x)
    }

    pub fn yaw(&self) -> f32 {
        self.x.y.atan2(self.x.x)
    }

    pub fn p(&self, x: f32, y: f32) -> P2 {
        self.at.add(self.x.mul(x)).add(self.y().mul(y))
    }

    pub fn v(&self, (x, y, up): At) -> V {
        world(self.p(x, y), up)
    }

    /// Somewhere else, the same way round.
    pub fn by(&self, x: f32, y: f32) -> Spot {
        Spot { at: self.p(x, y), x: self.x }
    }

    /// A box standing at `at`.
    pub fn boxed(&self, s: &mut Soup, (x, y, up): At, size: [f32; 3], colour: Rgb) {
        s.boxed(self.p(x, y), up, size, self.yaw(), colour);
    }

    /// The same with its upper edges cut off.
    pub fn block(&self, s: &mut Soup, (x, y, up): At, size: [f32; 3], cut: f32, colour: Rgb) {
        s.block(self.p(x, y), up, size, self.yaw(), cut, colour);
    }

    pub fn rod(&self, s: &mut Soup, a: At, b: At, r: f32, sides: usize, colour: Rgb) {
        s.rod(self.v(a), self.v(b), r, sides, colour);
    }

    /// A bar of one thickness through several points.
    pub fn bent(&self, s: &mut Soup, line: &[At], r: f32, sides: usize, colour: Rgb) {
        let line: Vec<(V, f32)> = line.iter().map(|&at| (self.v(at), r)).collect();
        s.pipe(&line, sides, |_| colour);
    }

    pub fn wire(&self, s: &mut Soup, a: At, b: At, thick: f32, colour: Rgb) {
        s.thread(self.v(a), self.v(b), thick, colour);
    }
}

/// A round plate looking along `out`.
pub(super) fn plate(s: &mut Soup, centre: V, out: V, r: f32, sides: usize, colour: Rgb) {
    shape(s, centre, out, colour, (0..sides).map(|k| {
        let a = (k as f32 + 0.5) / sides as f32 * TAU;
        (r * a.cos(), r * a.sin())
    }));
}

/// A flat shape looking along `out`, all of it seen from `centre`: its corners to the
/// right of that and above it, counter-clockwise.
pub(super) fn shape(s: &mut Soup, centre: V, out: V, colour: Rgb, corners: impl Iterator<Item = (f32, f32)>) {
    let up = if out[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] };
    let u = norm(cross(up, out));
    let v = cross(out, u);
    let ring: Vec<V> = corners.map(|(a, b)| add(centre, add(times(u, a), times(v, b)))).collect();
    for (k, &p) in ring.iter().enumerate() {
        s.tri([centre, p, ring[(k + 1) % ring.len()]], out, colour);
    }
}

/// Steelwork: four chords through `stations`, tied at each of them and braced in between,
/// both ways or one way and back. `chord` and `tie` are how thick the bars are, halved.
pub(super) fn lattice(s: &mut Soup, stations: &[[V; 4]], (chord, tie): (f32, f32), crossed: bool, colour: Rgb) {
    for (k, w) in stations.windows(2).enumerate() {
        for i in 0..4 {
            let j = (i + 1) % 4;
            s.rod(w[0][i], w[1][i], chord, 5, colour);
            s.rod(w[1][i], w[1][j], tie, 3, colour);
            if crossed || k % 2 == 0 {
                s.rod(w[0][i], w[1][j], tie, 3, colour);
            }
            if crossed || k % 2 == 1 {
                s.rod(w[0][j], w[1][i], tie, 3, colour);
            }
        }
    }
}

/// A lamp with a white globe on each of its arms, `arms` metres out to the left; with one
/// arm of no length the globe sits on the post itself. As on the goods street, and in
/// pairs on the squares.
pub(super) fn globes(scene: &mut Scene, pal: &Palette, spot: Spot, top: f32, arms: &[f32]) {
    let iron = pal.get("rail_iron");
    let glass = pal.get("tile_white").mix(pal.get("lamp_sodium"), 0.3);
    let alone = arms == [0.0];
    let s = &mut scene.props;
    s.pen(Surface::Plain, 0.9, 0.0);
    let neck = if alone { top - 0.10 } else { top - 0.16 };
    s.turned(
        spot.at,
        &[(0.0, 0.20), (0.07, 0.20), (0.11, 0.15), (0.40, 0.14), (0.47, 0.105), (0.53, 0.125), (0.60, 0.08), (1.02, 0.066), (1.07, 0.082), (1.12, 0.058), (neck - 0.62, 0.044), (neck - 0.57, 0.064), (neck - 0.50, 0.044), (neck, 0.040)],
        8,
        iron,
    );
    if !alone {
        s.turned(spot.at, &[(neck, 0.040), (neck + 0.04, 0.062), (neck + 0.10, 0.050), (neck + 0.30, 0.0)], 8, iron);
    }
    for &arm in arms {
        if !alone {
            // Out along a curve, with a scroll under it.
            spot.bent(s, &[(0.0, 0.0, neck - 0.52), (0.0, 0.22 * arm, neck - 0.30), (0.0, 0.62 * arm, neck - 0.20), (0.0, 0.92 * arm, neck - 0.10), (0.0, arm, top - 0.08)], 0.026, 5, iron);
            spot.bent(s, &[(0.0, 0.04 * arm, neck - 0.80), (0.0, 0.30 * arm, neck - 0.62), (0.0, 0.46 * arm, neck - 0.42), (0.0, 0.36 * arm, neck - 0.30)], 0.016, 4, iron);
        }
        let at = spot.p(0.0, arm);
        s.turned(at, &[(top - 0.10, 0.036), (top - 0.05, 0.10), (top + 0.015, 0.118), (top + 0.03, 0.095)], 8, iron);
        scene.lamp_glow.turned(at, &[(top + 0.01, 0.10), (top + 0.08, 0.175), (top + 0.19, 0.205), (top + 0.29, 0.175), (top + 0.36, 0.10), (top + 0.385, 0.0)], 10, glass);
        // What has settled on it.
        s.pen(Surface::Snow, 1.0, 0.0);
        s.turned(at, &[(top + 0.335, 0.150), (top + 0.385, 0.110), (top + 0.415, 0.0)], 8, pal.get("snow"));
        s.pen(Surface::Plain, 0.9, 0.0);
        scene.lamp_heads.push(world(at, top));
    }
    let mid = spot.p(0.0, arms.iter().sum::<f32>() / arms.len() as f32);
    scene.lamp_posts.push((world(mid, top), arms.len()));
    s.plain();
}

/// A slatted bench on iron legs, looking to the right of its spot.
pub(super) fn bench(s: &mut Soup, pal: &Palette, spot: Spot, long: f32) {
    let (wood, iron) = (pal.get("bench_wood"), pal.get("rail_iron"));
    s.pen = Pen::new(Surface::Wood, 0.85, 0.45).along(spot.y());
    for y in [-0.21f32, -0.10, 0.01, 0.12] {
        spot.boxed(s, (0.0, y, 0.425), [long, 0.035, 0.09], wood);
    }
    for (y, up) in [(0.215f32, 0.56f32), (0.245, 0.69), (0.275, 0.82)] {
        spot.boxed(s, (0.0, y, up), [long, 0.095, 0.03], wood);
    }
    s.pen(Surface::Plain, 0.8, 0.0);
    for end in [-1.0f32, 1.0] {
        let x = end * (long * 0.5 - 0.16);
        // One bent bar is the front leg, the seat and the back; the other is the back leg.
        spot.bent(s, &[(x, -0.27, 0.0), (x, -0.22, 0.40), (x, 0.16, 0.405), (x, 0.30, 0.94)], 0.022, 4, iron);
        spot.rod(s, (x, 0.30, 0.0), (x, 0.14, 0.40), 0.022, 4, iron);
        spot.bent(s, &[(x, -0.24, 0.40), (x, -0.25, 0.60), (x, -0.12, 0.64), (x, 0.22, 0.62)], 0.017, 4, iron);
    }
    s.plain();
}

/// A flag flying along `way` from the pole whose head is at `top`.
pub(super) fn flag(s: &mut Soup, top: V, way: P2, (wide, high): (f32, f32), colour: Rgb, seed: i64) {
    const FOLDS: usize = 9;
    let (x, side) = (world_dir(way.norm()), world_dir(way.norm().right()));
    let phase = hash01(seed, 8400) * TAU;
    let at = |k: usize, low: bool| {
        let t = k as f32 / FOLDS as f32;
        let wave = 0.085 * wide * t.sqrt() * (phase + 7.4 * t + if low { 0.8 } else { 0.0 }).sin();
        let drop = 0.30 * high * t * t + if low { high * (1.0 - 0.04 * t) } else { 0.0 };
        add(add(top, times(x, 0.94 * wide * t)), add(times(side, wave), [0.0, -drop, 0.0]))
    };
    for k in 0..FOLDS {
        let q = [at(k, true), at(k + 1, true), at(k + 1, false), at(k, false)];
        s.panel(q, colour);
        s.panel([q[1], q[0], q[3], q[2]], colour);
    }
}

/// The national flag on a steel pole.
pub(super) fn flagpole(s: &mut Soup, pal: &Palette, at: P2, tall: f32, way: P2, seed: i64) {
    let (steel, red, gold) = (pal.get("wheel_white"), pal.get("medallion_red"), pal.get("road_line_yellow"));
    s.pen(Surface::Stone, 0.9, 0.3);
    s.block(at, 0.0, [0.50, 0.18, 0.50], 0.0, 0.03, pal.get("granite_paving"));
    s.pen(Surface::Plain, 0.6, 0.0);
    s.turned(at, &[(0.18, 0.11), (0.22, 0.11), (0.26, 0.055), (tall, 0.028)], 8, steel);
    s.turned(at, &[(tall - 0.01, 0.02), (tall + 0.03, 0.06), (tall + 0.09, 0.05), (tall + 0.12, 0.0)], 8, gold);
    s.plain();
    s.thread(world(at.add(way.mul(0.06)), 1.1), world(at.add(way.mul(0.04)), tall - 0.05), 0.012, steel);
    let (wide, high) = (1.50, 1.0);
    let top = world(at.add(way.mul(0.04)), tall - 0.10);
    flag(s, top, way, (wide, high), red, seed);
    // Its stars, where the cloth is still held straight by the pole.
    for out in [way.right(), way.right().mul(-1.0)] {
        let n = world_dir(out);
        for (x, down, r) in [(0.24f32, 0.25f32, 0.145f32), (0.47, 0.10, 0.05), (0.57, 0.20, 0.05), (0.57, 0.34, 0.05), (0.47, 0.44, 0.05)] {
            // Beside the cloth, however it swings there.
            let off = 0.02 + 0.085 * wide * (x / wide).sqrt();
            let centre = world(at.add(way.mul(0.04 + 0.94 * x)).add(out.mul(off)), tall - 0.10 - down - 0.30 * high * (x / wide) * (x / wide));
            shape(s, centre, n, gold, (0..10).map(|k| {
                let a = (k as f32 * 0.1 + 0.25) * TAU;
                let r = if k % 2 == 0 { r } else { r * 0.42 };
                (r * a.cos(), r * a.sin())
            }));
        }
    }
}

/// A face of split stone laid in mortar, `q` being its corners, counter-clockwise from
/// its lower left: every stone its own shade.
pub(super) fn rubble(s: &mut Soup, q: [V; 4], pal: &Palette, seed: i64) {
    let stone = pal.get("promenade_stone");
    let sides = |i: usize, j: usize, t: f32| add(times(q[i], 1.0 - t), times(q[j], t));
    let long = |a: V, b: V| {
        let d = add(b, times(a, -1.0));
        crate::soup::v3::dot(d, d).sqrt()
    };
    let n = norm(cross(add(q[1], times(q[0], -1.0)), add(q[3], times(q[0], -1.0))));
    let (wide, high) = (long(q[0], q[1]), long(q[0], q[3]));
    s.pen(Surface::Concrete, 0.0, 0.4);
    s.panel(q, stone.mix(pal.get("parapet"), 0.5).mix(pal.get("granite_dark"), 0.12));
    let courses = (high / 0.135).round().max(1.0) as usize;
    for c in 0..courses {
        let (low, top) = ((c as f32 + 0.06) / courses as f32, (c as f32 + 0.94) / courses as f32);
        let (a0, b0) = (sides(0, 3, low), sides(1, 2, low));
        let (a1, b1) = (sides(0, 3, top), sides(1, 2, top));
        let mut x = -0.12 * hash01(seed * 31 + c as i64, 8410);
        let mut k = 0;
        while x < wide {
            let h = |salt: u32| hash01(seed * 997 + c as i64 * 41 + k, salt);
            let end = x + 0.15 + 0.15 * h(8411);
            let (l, r) = ((x + 0.008).max(0.0) / wide, (end - 0.008).min(wide) / wide);
            if r - l > 0.03 / wide {
                let shade = match h(8412) {
                    v if v < 0.16 => stone.mix(pal.get("tile_tan"), 0.55),
                    v if v < 0.40 => stone.mix(pal.get("granite_dark"), 0.55),
                    _ => stone,
                };
                let out = times(n, 0.010 + 0.016 * h(8414));
                let on = |a: V, b: V, t: f32| add(add(times(a, 1.0 - t), times(b, t)), out);
                let c = shade.mix(pal.get("parapet"), 0.28 * h(8413));
                s.panel([on(a0, b0, l), on(a0, b0, r), on(a1, b1, r), on(a1, b1, l)], c);
            }
            (x, k) = (end, k + 1);
        }
    }
    s.plain();
}

/// A board on two posts, looking to the right of its spot. `words`: facade::PUBLIC.
pub(super) fn notice(s: &mut Soup, pal: &Palette, spot: Spot, (wide, high): (f32, f32), words: u8, board: Rgb, ink: u8) {
    let steel = pal.get("wheel_white").mix(pal.get("lamp_post"), 0.35);
    s.pen(Surface::Plain, 0.9, 0.0);
    for end in [-1.0f32, 1.0] {
        spot.rod(s, (end * (wide * 0.5 - 0.10), 0.04, 0.0), (end * (wide * 0.5 - 0.10), 0.04, 1.25 + high), 0.03, 6, steel);
    }
    spot.boxed(s, (0.0, 0.0, 1.2), [wide, high, 0.03], steel);
    s.plain();
    let c = |x: f32, up: f32| spot.v((x * (wide * 0.5 - 0.015), -0.022, 1.2 + up));
    s.sign([c(-1.0, 0.015), c(1.0, 0.015), c(1.0, high - 0.015), c(-1.0, high - 0.015)], world_dir(spot.y().mul(-1.0)), board, words, ink, false, 1);
}

/// A life belt hung on a post, red and white.
pub(super) fn life_belt(s: &mut Soup, pal: &Palette, spot: Spot) {
    s.pen(Surface::Plain, 0.9, 0.0);
    spot.rod(s, (0.0, 0.06, 0.0), (0.0, 0.06, 1.72), 0.035, 6, pal.get("medallion_red"));
    let (red, white) = (pal.get("medallion_red"), pal.get("tile_white"));
    let ring: Vec<(V, f32)> = (0..=16)
        .map(|k| {
            let a = k as f32 / 16.0 * TAU;
            (spot.v((0.27 * a.cos(), -0.04, 1.30 + 0.27 * a.sin())), 0.065)
        })
        .collect();
    s.pipe(&ring, 6, |k| if k % 4 == 0 { red } else { white });
    s.plain();
}

/// The parts of `line` where nothing is let through (`open`), each cut off where that
/// begins and ends.
pub(super) fn closed(line: &[P2], open: impl Fn(P2) -> bool) -> Vec<Vec<P2>> {
    let mut runs: Vec<Vec<P2>> = Vec::new();
    let mut run: Vec<P2> = Vec::new();
    for w in line.windows(2) {
        let long = w[0].dist(w[1]);
        let n = (long / 0.25).ceil().max(1.0) as usize;
        if run.is_empty() && !open(w[0]) {
            run.push(w[0]);
        }
        for k in 1..=n {
            let p = w[0].lerp(w[1], k as f32 / n as f32);
            match (open(p), run.is_empty()) {
                (false, true) => run.push(p),
                (true, false) => {
                    run.push(w[0].lerp(w[1], (k - 1) as f32 / n as f32));
                    runs.push(std::mem::take(&mut run));
                }
                (false, false) if k == n => run.push(p),
                _ => {}
            }
        }
    }
    runs.push(run);
    for r in &mut runs {
        r.dedup_by(|a, b| a.dist(*b) < 0.02);
    }
    runs.retain(|r| r.len() > 1);
    runs
}

/// Places spread evenly along a line, its two ends among them, about `every` metres
/// apart, and which way the line runs there.
pub(super) fn spread(line: &[P2], every: f32) -> Vec<(P2, P2)> {
    let whole: f32 = line.windows(2).map(|w| w[0].dist(w[1])).sum();
    let n = (whole / every).round().max(1.0) as usize;
    let mut out = Vec::with_capacity(n + 1);
    let (mut i, mut gone) = (0, 0.0);
    for k in 0..=n {
        let want = whole * k as f32 / n as f32;
        while i + 2 < line.len() && gone + line[i].dist(line[i + 1]) < want {
            gone += line[i].dist(line[i + 1]);
            i += 1;
        }
        let dir = line[i + 1].sub(line[i]).norm();
        out.push((line[i].add(dir.mul(want - gone)), dir));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_is_cut_where_it_is_open() {
        let line = [P2::new(0.0, 0.0), P2::new(20.0, 0.0), P2::new(40.0, 10.0)];
        let runs = closed(&line, |p| p.dist(P2::new(10.0, 0.0)) < 3.0);
        assert_eq!(runs.len(), 2, "{runs:?}");
        assert!((runs[0][1].x - 7.0).abs() < 0.3 && (runs[1][0].x - 13.0).abs() < 0.3, "{runs:?}");
        assert_eq!(runs[1][1..], line[1..]);
        assert_eq!(closed(&line, |_| false), vec![line.to_vec()]);
        assert!(closed(&line, |_| true).is_empty());
    }

    #[test]
    fn posts_are_spread_from_end_to_end() {
        let line = [P2::new(0.0, 0.0), P2::new(20.0, 0.0), P2::new(20.0, 11.0)];
        let at = spread(&line, 10.0);
        assert_eq!(at.len(), 4);
        assert!(at[0].0.dist(line[0]) < 1e-3 && at[3].0.dist(line[2]) < 1e-3);
        for w in at.windows(2) {
            assert!(w[0].0.dist(w[1].0) < 10.4);
        }
    }

    /// Nothing made here shows its inside.
    #[test]
    fn everything_faces_outward() {
        let (_, heihe) = crate::load_heihe().unwrap();
        let pal = &heihe;
        let mut scene = Scene::default();
        let spot = Spot::new(P2::new(3.0, -4.0), P2::new(0.8, 0.6));
        globes(&mut scene, pal, spot, 4.55, &[-0.58, 0.58]);
        globes(&mut scene, pal, spot.by(4.0, 0.0), 4.1, &[0.0]);
        let s = &mut scene.props;
        bench(s, pal, spot, 1.7);
        flagpole(s, pal, spot.at, 6.0, spot.x, 3);
        notice(s, pal, spot, (1.6, 0.5), 120, pal.get("tile_white"), 2);
        life_belt(s, pal, spot);
        rubble(s, [spot.v((-0.5, 0.0, 0.0)), spot.v((0.5, 0.0, 0.0)), spot.v((0.4, 0.1, 1.4)), spot.v((-0.4, 0.1, 1.4))], pal, 7);
        let square = |up: f32, r: f32| [(-r, -r), (r, -r), (r, r), (-r, r)].map(|(x, y)| spot.v((x, y, up)));
        lattice(s, &[square(0.0, 2.0), square(4.0, 1.5), square(8.0, 1.0)], (0.1, 0.05), true, pal.get("wheel_white"));
        assert_eq!((scene.lamp_heads.len(), scene.lamp_posts.len()), (3, 2));
        for soup in [&scene.props, &scene.lamp_glow] {
            for t in soup.idx.chunks(3) {
                let [a, b, c] = [t[0], t[1], t[2]].map(|i| soup.pos[i as usize]);
                let n = cross(add(b, times(a, -1.0)), add(c, times(a, -1.0)));
                for i in t {
                    assert!(crate::soup::v3::dot(n, soup.nor[*i as usize]) > 0.0, "{a:?} {b:?} {c:?}");
                }
            }
        }
    }
}
