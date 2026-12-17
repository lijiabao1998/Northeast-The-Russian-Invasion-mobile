//! Behind the streets: the open ground, the concrete at the foot of the walls, the lanes
//! that run past the stairs of the blocks of flats, and the paths people have trodden
//! from every door to the nearest street.
//!
//! The paths are found, not drawn: the shortest way from each door round whatever
//! stands between it and the street, most of them along the lanes. Nothing here stands
//! up, so nothing here is in anyone's way.

use super::{
    frost, hash01, nearest_on_segment, point_in_ring,
    street::{self, cell, squares, Along, Network, Walls, FIELD},
    trees::{self, Tree},
    world, Palette, Rgb, Soup, Stand, P2,
};
use crate::city::{Bank, City};
use crate::soup::linear;
use crate::surface::{Pen, Surface};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

/// The ground people have worn, the places cars stand, the lanes, and the concrete
/// round the houses: each a little over the last, all of them under the pavements and
/// their kerbs.
const WORN: f32 = FIELD + 0.0012;
const BAY: f32 = FIELD + 0.008;
const LANE: f32 = FIELD + 0.011;
const APRON: f32 = FIELD + 0.026;
/// How far from a wall the ground is worn.
const ROUND: f32 = 5.4;

/// The spacing of the grid the ways are looked for on.
const STEP: f32 = 2.0;
/// How wide a lane is, and how far from the wall its middle runs.
const LANE_W: f32 = 3.8;
const LANE_OFF: f32 = 4.5;
const NONE: u32 = u32::MAX;

/// Snow over grass, or grass.
fn meadow(snow: f32, wear: f32) -> Pen {
    Pen::new(Surface::Grass, snow, wear)
}

/// The open ground everything else lies on.
pub(super) fn field(g: &mut Soup, pal: &Palette) {
    g.pen = meadow(1.0, 0.0);
    g.flat(&[P2::new(-1500.0, -1100.0), P2::new(1300.0, -1100.0), P2::new(1300.0, 2400.0), P2::new(-1500.0, 2400.0)], FIELD, pal.get("snow_ground"));
}

/// A strip of concrete round every house, to keep what runs off the roof away from its
/// cellar: cracked across, and the snow thinner on it by the wall.
fn aprons(g: &mut Soup, city: &City, pal: &Palette) {
    let grey = pal.get("parapet").mix(pal.get("asphalt"), 0.16);
    for b in city.buildings.iter().filter(|b| b.bank == Bank::China && b.footprint.len() >= 3) {
        let ring = &b.footprint;
        let n = ring.len();
        let wide = 0.62 + 0.4 * hash01(b.id, 8200);
        let shade = 0.88 + 0.2 * hash01(b.id, 8201);
        let colour = Rgb { r: grey.r * shade, g: grey.g * shade, b: grey.b * shade };
        // Each corner carried out the same way for both of its walls.
        let out: Vec<P2> = (0..n)
            .map(|i| {
                let (before, after) = (ring[i].sub(ring[(i + n - 1) % n]).norm().right(), ring[(i + 1) % n].sub(ring[i]).norm().right());
                let mid = before.add(after);
                if mid.len() < 0.4 {
                    return ring[i].add(after.mul(wide));
                }
                let mid = mid.norm();
                ring[i].add(mid.mul(wide / mid.dot(after).max(0.5)))
            })
            .collect();
        for i in 0..n {
            let (a, c) = (ring[i], ring[(i + 1) % n]);
            if a.dist(c) < 0.3 {
                continue;
            }
            let (mut p, mut q) = (out[i], out[(i + 1) % n]);
            if q.sub(p).dot(c.sub(a)) < 0.0 {
                // A wall shorter than the strip is wide, in the inside of a corner.
                p = p.lerp(q, 0.5);
                q = p;
            }
            g.pen = Pen::new(Surface::Yard, 0.9, 0.5).along(c.sub(a).norm());
            let uv = [(0.62, 0.45), (0.95, 0.2), (0.95, 0.2), (0.62, 0.45)].map(|(snow, wear)| Pen { snow, wear, ..g.pen }.uv());
            g.quad_uv([world(a, APRON + 0.012), world(p, APRON), world(q, APRON), world(c, APRON + 0.012)], [0.0, 1.0, 0.0], colour, uv);
        }
    }
}

/// Shops that face a yard or an alley and not a street have laid their own pavement.
pub(super) fn shopfronts(g: &mut Soup, net: &Network, walls: &Walls, city: &City, shops: &[(P2, P2)], pal: &Palette) {
    let grey = pal.get("granite_paving").mix(pal.get("parapet"), 0.25);
    let key = |a: P2| (a.x * 8.0).round() as i64 * 4096 + (a.y * 8.0).round() as i64;
    let wide = |a: P2| 2.8 + 1.0 * hash01(key(a), 8261);
    // Two in the inside of a corner lie one on the other.
    let middle: Vec<[P2; 2]> = shops.iter().map(|&(a, c)| [a, c].map(|p| p.add(c.sub(a).norm().right().mul(wide(a) * 0.5)))).collect();
    let layers = street::layers(middle.iter().zip(shops).map(|(m, s)| (&m[..], wide(s.0) * 0.5)), false);
    for (&(a, c), layer) in shops.iter().zip(layers) {
        let (long, dir) = (a.dist(c), c.sub(a).norm());
        let out = dir.right();
        let n = (long / 4.0).ceil().max(1.0) as u32;
        let (key, wide) = (key(a), wide(a));
        let (of, colour) = match hash01(key, 8260) {
            t if t < 0.45 => (Surface::Yard, pal.get("parapet").mix(grey, 0.45)),
            t if t < 0.75 => (Surface::Pavers, grey),
            _ => (Surface::Pavers, pal.get("pavement_brick").mix(grey, 0.55)),
        };
        let pen = Pen::new(of, 0.0, 0.0).along(dir);
        // How far from the wall at each joint: not into what stands opposite.
        let at: Vec<(P2, f32)> = (0..=n)
            .map(|k| {
                let p = a.lerp(c, k as f32 / n as f32);
                let room = walls.ahead(p.add(out.mul(0.2)), out).map_or(wide, |(d, _)| (d * 0.5).min(wide));
                (p, if net.off(p.add(out.mul(0.6))) < 9.0 || strolled(city, p) < 14.0 { 0.0 } else { room })
            })
            .collect();
        for w in at.windows(2) {
            let ((p, u), (q, v)) = (w[0], w[1]);
            if u.min(v) < 0.8 {
                continue;
            }
            let uv = |lies: f32, worn: f32| Pen { snow: lies, wear: worn, ..pen }.uv();
            let on = |p: P2, x: f32| world(p.add(out.mul(x)), APRON + 0.015 + 0.0005 * layer as f32);
            for (x0, x1, s0, s1) in [(0.0, 0.45, (0.62, 0.9), (0.66, 0.95)), (0.45, 1.0, (0.66, 0.95), (0.95, 0.35))] {
                g.quad_uv([on(p, u * x0), on(p, u * x1), on(q, v * x1), on(q, v * x0)], [0.0, 1.0, 0.0], colour, [uv(s0.0, s0.1), uv(s1.0, s1.1), uv(s1.0, s1.1), uv(s0.0, s0.1)]);
            }
        }
    }
}

/// How far a place is outside the streets that are only walked in, and the square by
/// the river.
pub(super) fn strolled(city: &City, p: P2) -> f32 {
    let streets = city.roads.iter().filter(|r| r.pedestrian() && r.line.len() >= 2);
    let off = |r: &crate::city::Road| r.line.windows(2).map(|w| p.dist(nearest_on_segment(p, w[0], w[1]))).fold(f32::MAX, f32::min) - r.width * 0.5;
    let squares = city.landmarks.iter().filter(|l| l.kind == "sculpture").map(|l| l.at.dist(p) - 26.5);
    streets.map(off).chain(squares).fold(f32::MAX, f32::min)
}

/// Where one can walk behind the streets, and which way the nearest street is.
struct Grid {
    from: P2,
    wide: usize,
    deep: usize,
    /// From each place to the next on its way to a street, itself where it is on one,
    /// NONE where there is no way or something stands there.
    next: Vec<u32>,
    /// How far that is, in millimetres.
    far: Vec<u32>,
}

impl Grid {
    fn place(&self, k: usize) -> P2 {
        self.from.add(P2::new((k % self.wide) as f32, (k / self.wide) as f32).mul(STEP))
    }

    fn at(&self, p: P2) -> Option<usize> {
        let q = p.sub(self.from).mul(1.0 / STEP);
        let (i, j) = (q.x.round(), q.y.round());
        (i >= 0.0 && j >= 0.0 && (i as usize) < self.wide && (j as usize) < self.deep).then(|| j as usize * self.wide + i as usize)
    }

    fn new(city: &City, net: &Network, walls: &Walls, lanes: &[Vec<P2>]) -> Grid {
        let (mut low, mut high) = (P2::new(f32::MAX, f32::MAX), P2::new(f32::MIN, f32::MIN));
        let houses = || city.buildings.iter().filter(|b| b.bank == Bank::China);
        for p in houses().flat_map(|b| &b.footprint) {
            low = P2::new(low.x.min(p.x), low.y.min(p.y));
            high = P2::new(high.x.max(p.x), high.y.max(p.y));
        }
        let from = P2::new((low.x / STEP).floor() * STEP - 14.0, (low.y / STEP).floor() * STEP - 14.0);
        let wide = ((high.x - from.x + 14.0) / STEP).ceil().max(1.0) as usize + 1;
        let deep = ((high.y - from.y + 14.0) / STEP).ceil().max(1.0) as usize + 1;
        let mut grid = Grid { from, wide, deep, next: vec![NONE; wide * deep], far: vec![u32::MAX; wide * deep] };
        // What a metre costs there: nothing can pass a house, few squeeze along a wall,
        // and a lane is easier than deep snow.
        let mut cost = vec![1.0f32; wide * deep];
        for k in 0..wide * deep {
            let p = grid.place(k);
            let off = walls.off(p);
            cost[k] = if off < 0.9 || p.y > city.bank_y(p.x) - 2.0 { 0.0 } else { 1.0 + 0.5 * (2.4 - off).clamp(0.0, 1.5) };
        }
        for b in houses() {
            let (mut lo, mut hi) = (b.footprint[0], b.footprint[0]);
            for p in &b.footprint {
                lo = P2::new(lo.x.min(p.x), lo.y.min(p.y));
                hi = P2::new(hi.x.max(p.x), hi.y.max(p.y));
            }
            let (Some(a), Some(c)) = (grid.at(lo), grid.at(hi)) else { continue };
            for j in a / wide..=c / wide {
                for i in a % wide..=c % wide {
                    let k = j * wide + i;
                    if cost[k] > 0.0 && point_in_ring(grid.place(k), &b.footprint) {
                        cost[k] = 0.0;
                    }
                }
            }
        }
        for lane in lanes {
            for w in lane.windows(2) {
                let n = (w[0].dist(w[1]) / 1.0).ceil().max(1.0) as u32;
                for i in 0..=n {
                    let p = w[0].lerp(w[1], i as f32 / n as f32);
                    for k in grid.at(p).into_iter().filter(|&k| cost[k] > 0.0).collect::<Vec<_>>() {
                        cost[k] = 0.5;
                    }
                }
            }
        }
        // From the streets outward, those without cars among them.
        let mut street = vec![false; wide * deep];
        for r in city.roads.iter().filter(|r| r.pedestrian() && r.width > 6.0) {
            for w in r.line.windows(2) {
                let (long, d) = (w[0].dist(w[1]), w[1].sub(w[0]).norm());
                let half = r.width * 0.5;
                for i in 0..=(long / 1.0) as u32 {
                    for j in 0..=(2.0 * half) as u32 {
                        let p = w[0].add(d.mul(i as f32)).add(d.right().mul(j as f32 - half));
                        if let Some(k) = grid.at(p) {
                            street[k] = true;
                        }
                    }
                }
            }
        }
        let mut queue = BinaryHeap::new();
        for k in 0..wide * deep {
            if cost[k] > 0.0 && (street[k] || net.off(grid.place(k)) < 2.2) {
                (grid.next[k], grid.far[k]) = (k as u32, 0);
                queue.push(Reverse((0u32, k as u32)));
            }
        }
        while let Some(Reverse((far, k))) = queue.pop() {
            let k = k as usize;
            if far > grid.far[k] {
                continue;
            }
            let (i, j) = ((k % wide) as i32, (k / wide) as i32);
            for (di, dj) in [(1, 0), (0, 1), (-1, 0), (0, -1), (1, 1), (-1, 1), (-1, -1), (1, -1)] {
                let (x, y) = (i + di, j + dj);
                if x < 0 || y < 0 || x >= wide as i32 || y >= deep as i32 {
                    continue;
                }
                let to = y as usize * wide + x as usize;
                // Not diagonally past the corner of a house.
                if cost[to] <= 0.0 || (di != 0 && dj != 0 && (cost[j as usize * wide + x as usize] <= 0.0 || cost[y as usize * wide + i as usize] <= 0.0)) {
                    continue;
                }
                let step = if di != 0 && dj != 0 { STEP * 1.414_213_6 } else { STEP };
                let way = far + (step * 0.5 * (cost[k] + cost[to]) * 1000.0) as u32;
                if way < grid.far[to] {
                    (grid.next[to], grid.far[to]) = (k as u32, way);
                    queue.push(Reverse((way, to as u32)));
                }
            }
        }
        grid
    }
}

/// The lanes past the stairs: one along every wall with a stair in it, where there is
/// room for it.
fn past_the_stairs(city: &City, net: &Network, walls: &Walls, doors: &[(P2, P2)]) -> Vec<Vec<P2>> {
    let mut out: Vec<Vec<P2>> = Vec::new();
    let room = |p: P2| walls.off(p) > LANE_W * 0.5 + 0.35 && net.off(p) > LANE_W * 0.5 + 4.4 && strolled(city, p) > LANE_W * 0.5 + 6.0;
    for &(at, way) in doors {
        let (mid, along) = (at.add(way.mul(LANE_OFF)), way.right());
        // The next stair of the same house is on the same lane.
        if !room(mid) || out.iter().any(|l| l.windows(2).any(|w| mid.dist(nearest_on_segment(mid, w[0], w[1])) < LANE_W * 0.8)) {
            continue;
        }
        let reach = |dir: P2| {
            let mut s = 0.0;
            while s < 70.0 && room(mid.add(dir.mul(s + 1.0))) && walls.off(mid.add(dir.mul(s + 1.0))) < LANE_OFF + 0.8 {
                s += 1.0;
            }
            s
        };
        let (back, on) = (reach(along.mul(-1.0)), reach(along));
        if back + on > 9.0 {
            out.push(vec![mid.sub(along.mul(back)), mid.add(along.mul(on))]);
        }
    }
    out
}

/// A way without its detours: straight on as long as `clear` says one can go.
fn pulled(line: &[P2], clear: impl Fn(P2, P2) -> bool) -> Vec<P2> {
    let mut out = vec![line[0]];
    let mut i = 0;
    while i + 1 < line.len() {
        let mut to = i + 1;
        for j in (i + 2..line.len()).take(40) {
            if clear(line[i], line[j]) {
                to = j;
            }
        }
        out.push(line[to]);
        i = to;
    }
    out
}

/// Its corners cut, and cut again.
fn eased(line: Vec<P2>) -> Vec<P2> {
    let mut line = line;
    for _ in 0..2 {
        if line.len() < 3 {
            return line;
        }
        let mut out = vec![line[0]];
        for k in 0..line.len() - 1 {
            let (a, b) = (line[k], line[k + 1]);
            // At most a couple of metres off a corner, however long its sides.
            let cut = (2.4 / a.dist(b).max(0.1)).min(0.25);
            if k > 0 {
                out.push(a.lerp(b, cut));
            }
            if k + 2 < line.len() {
                out.push(b.lerp(a, cut));
            }
        }
        out.push(line[line.len() - 1]);
        line = out;
    }
    line
}

/// A way somebody takes, as far as the ground beside it shows: most in the middle.
struct Way {
    a: P2,
    b: P2,
    inner: f32,
    outer: f32,
    much: f32,
}

/// How worn the ground is.
struct Worn<'a> {
    ways: Vec<Way>,
    near: HashMap<(i32, i32), Vec<u32>>,
    walls: &'a Walls,
}

impl Worn<'_> {
    fn take(&mut self, line: &[P2], inner: f32, outer: f32, much: f32) {
        for w in line.windows(2) {
            let id = self.ways.len() as u32;
            self.ways.push(Way { a: w[0], b: w[1], inner, outer, much });
            for c in squares(w[0], w[1], outer) {
                self.near.entry(c).or_default().push(id);
            }
        }
    }

    fn at(&self, p: P2) -> f32 {
        // Round the houses, more in some places than in others.
        let off = self.walls.off(p);
        let mut v = if off < ROUND { (1.0 - off / ROUND) * (0.12 + 0.62 * blotch(p)) } else { 0.0 };
        for &i in self.near.get(&cell(p)).into_iter().flatten() {
            let w = &self.ways[i as usize];
            let off = p.dist(nearest_on_segment(p, w.a, w.b));
            if off < w.outer {
                let t = ((w.outer - off) / (w.outer - w.inner)).min(1.0);
                v = v.max(w.much * t * t * (3.0 - 2.0 * t));
            }
        }
        v
    }
}

/// Noise some four metres across, 0 to 1.
fn blotch(p: P2) -> f32 {
    let q = p.mul(0.25);
    let (i, j) = (q.x.floor(), q.y.floor());
    let (u, v) = (q.x - i, q.y - j);
    let (u, v) = (u * u * (3.0 - 2.0 * u), v * v * (3.0 - 2.0 * v));
    let h = |x: f32, y: f32| hash01((i + x) as i64 * 65_537 + (j + y) as i64, 8221);
    (h(0.0, 0.0) * (1.0 - u) + h(1.0, 0.0) * u) * (1.0 - v) + (h(0.0, 1.0) * (1.0 - u) + h(1.0, 1.0) * u) * v
}

/// The ways cars take behind the houses, and how far off the middle of one a place is.
struct Lanes {
    lines: Vec<(Vec<P2>, f32)>,
    near: HashMap<(i32, i32), Vec<(u32, P2, P2)>>,
}

impl Lanes {
    fn new(lines: Vec<(Vec<P2>, f32)>) -> Lanes {
        let mut near: HashMap<(i32, i32), Vec<(u32, P2, P2)>> = HashMap::new();
        for (k, (line, wide)) in lines.iter().enumerate() {
            for w in line.windows(2) {
                for c in squares(w[0], w[1], wide * 0.5 + 3.0) {
                    near.entry(c).or_default().push((k as u32, w[0], w[1]));
                }
            }
        }
        Lanes { lines, near }
    }

    /// How far the nearest of them is past its edge (less than nought on it), other than `own`.
    fn off(&self, p: P2, own: usize) -> f32 {
        let near = self.near.get(&cell(p)).into_iter().flatten().filter(|l| l.0 as usize != own);
        near.map(|&(k, a, b)| p.dist(nearest_on_segment(p, a, b)) - self.lines[k as usize].1 * 0.5).fold(3.0, f32::min)
    }

    /// The snow on them there and how far it is trodden: two ruts, and what is left
    /// between and beside them. Where two meet, the traffic of both.
    fn drawn(&self, p: P2) -> (f32, f32) {
        let mut out = (0.97f32, 0.35f32);
        for &(k, a, b) in self.near.get(&cell(p)).into_iter().flatten() {
            let half = self.lines[k as usize].1 * 0.5;
            let x = p.dist(nearest_on_segment(p, a, b)) / half;
            if x < 1.0 {
                let rut = 1.0 - ((x - 0.58).abs() / if x < 0.58 { 0.58 } else { 0.42 }).min(1.0);
                let (snow, wear) = if x < 0.58 { (0.84 - 0.24 * rut, 0.70 + 0.30 * rut) } else { (0.97 - 0.37 * rut, 0.35 + 0.65 * rut) };
                out = (out.0.min(snow), out.1.max(wear));
            }
        }
        out
    }
}

/// The places `at_most` metres apart along a line, its corners among them.
pub(super) fn stations(line: &[P2], at_most: impl Fn(P2) -> f32) -> Vec<P2> {
    let mut out = vec![line[0]];
    for w in line.windows(2) {
        let long = w[0].dist(w[1]);
        let mut s = 0.0;
        while s < long {
            let step = at_most(w[0].lerp(w[1], s / long));
            s += step;
            if s + step * 0.4 < long {
                out.push(w[0].lerp(w[1], s / long));
            } else {
                s = long;
            }
        }
        out.push(w[1]);
    }
    out.dedup_by(|a, b| a.dist(*b) < 0.05);
    out
}

/// A strip along a line, every corner of it drawn the way the ground is there.
pub(super) fn strip(g: &mut Soup, line: &[P2], across: &[f32], up: f32, corner: impl Fn(P2, f32) -> (Pen, Rgb)) {
    if line.len() < 2 {
        return;
    }
    let base = g.pos.len() as u32;
    let n = across.len() as u32;
    for i in 0..line.len() {
        let before = if i > 0 { line[i].sub(line[i - 1]).norm() } else { line[1].sub(line[0]).norm() };
        let after = if i + 1 < line.len() { line[i + 1].sub(line[i]).norm() } else { before };
        let way = before.add(after).norm();
        let way = if way.len() < 0.5 { before } else { way };
        let scale = (1.0 / way.dot(before).max(0.5)).min(2.0);
        for &x in across {
            let p = line[i].add(way.right().mul(x * scale));
            let (pen, colour) = corner(p, x);
            g.pos.push(world(p, up));
            g.nor.push([0.0, 1.0, 0.0]);
            g.col.push(linear(colour));
            g.uv.push(pen.uv());
        }
    }
    for i in 0..line.len() as u32 - 1 {
        for j in 0..n - 1 {
            let a = base + i * n + j;
            g.idx.extend_from_slice(&[a, a + 1, a + n, a + 1, a + n + 1, a + n]);
        }
    }
}

/// What a yard is put into: the ground, the snow lying on it in heaps, and what stands there.
pub(super) struct Lot<'a> {
    pub g: &'a mut Soup,
    pub heaps: &'a mut Soup,
    pub props: &'a mut Soup,
    pub stands: &'a mut Vec<Stand>,
    pub trees: &'a mut Vec<Tree>,
}

/// Everything between the streets and the houses. `doors`: where one comes out of them
/// and which way.
pub(super) fn behind(lot: &mut Lot, net: &Network, walls: &Walls, city: &City, doors: &[(P2, P2)], pal: &Palette) {
    let g = &mut *lot.g;
    aprons(g, city, pal);
    if doors.is_empty() {
        return;
    }
    let lanes = past_the_stairs(city, net, walls, doors);
    let grid = Grid::new(city, net, walls, &lanes);
    // What is only ever seen from far off goes without the small things.
    let close = |p: P2| p.x > city.walk_x.0 - 60.0 && p.x < city.walk_x.1 + 60.0 && p.y > city.walk_south - 60.0;
    // Some houses stand so close that a few metres from the wall of one is in the next.
    let indoors = |p: P2| city.buildings.iter().any(|b| b.bank == Bank::China && b.centroid.dist(p) < 150.0 && point_in_ring(p, &b.footprint));

    // From each lane to the street, and from each door: which places are on somebody's
    // way. Those that cars take are told from those on foot.
    let mut used = vec![0u8; grid.next.len()];
    let mut starts: Vec<(usize, u8)> = Vec::new();
    for lane in &lanes {
        let near = lane.iter().filter_map(|&p| grid.at(p)).filter(|&k| grid.next[k] != NONE).min_by_key(|&k| grid.far[k]);
        starts.extend(near.map(|k| (k, 2u8)));
    }
    for &(at, way) in doors {
        let near = (1..5).map(|m| at.add(way.mul(m as f32 * 1.1))).filter_map(|p| grid.at(p)).find(|&k| grid.next[k] != NONE);
        starts.extend(near.map(|k| (k, 1u8)));
    }
    for &(start, kind) in &starts {
        let mut k = start;
        while used[k] < kind {
            used[k] = kind;
            k = grid.next[k] as usize;
        }
    }
    // Taken apart into ways without a fork.
    let mut arrive: HashMap<usize, u32> = HashMap::new();
    for k in (0..used.len()).filter(|&k| used[k] > 0 && grid.next[k] as usize != k) {
        *arrive.entry(grid.next[k] as usize).or_default() += 1;
    }
    let begins = |k: usize| arrive.get(&k).copied().unwrap_or(0) != 1 || starts.iter().any(|s| s.0 == k);
    let clear = |by: f32| {
        move |a: P2, b: P2| {
            let n = (a.dist(b) / 0.8).ceil().max(1.0) as u32;
            (0..=n).all(|i| walls.off(a.lerp(b, i as f32 / n as f32)) > by)
        }
    };
    let mut driven: Vec<(Vec<P2>, f32)> = lanes.iter().map(|l| (l.clone(), LANE_W)).collect();
    let mut walked: Vec<(Vec<P2>, f32)> = Vec::new();
    for k in (0..used.len()).filter(|&k| used[k] > 0) {
        if !begins(k) || grid.next[k] as usize == k {
            continue;
        }
        let (mut at, mut line) = (k, vec![grid.place(k)]);
        let kind = used[k];
        loop {
            let to = grid.next[at] as usize;
            if to == at {
                break;
            }
            line.push(grid.place(to));
            at = to;
            if begins(at) || used[at] != kind {
                break;
            }
        }
        let narrow = line.iter().map(|&p| walls.off(p)).fold(f32::MAX, f32::min);
        if kind == 2 && narrow > 1.5 {
            let wide = (2.0 * (narrow - 0.25)).min(3.4);
            driven.push((eased(pulled(&line, clear(wide * 0.5 + 0.2))), wide));
        } else if line.iter().any(|&p| close(p)) {
            walked.push((eased(pulled(&line, clear(0.9))), 1.0));
        }
    }
    for &(at, way) in doors.iter().filter(|d| close(d.0)) {
        walked.push((vec![at.add(way.mul(0.5)), at.add(way.mul(LANE_OFF - 1.0))], 1.15));
    }
    let driven = Lanes::new(driven);

    let mut worn = Worn { ways: Vec::new(), near: HashMap::new(), walls };
    for (line, wide) in &walked {
        worn.take(line, 0.35 * wide, 1.5 * wide, 1.0);
    }
    for (line, wide) in &driven.lines {
        worn.take(line, wide * 0.5 - 0.2, wide * 0.5 + 1.5, 0.55);
    }
    let (green, earth) = (pal.get("snow_ground"), pal.get("soil_tree_pit").mix(pal.get("parapet"), 0.22));
    let ground = |p: P2| {
        let v = worn.at(p);
        (meadow(1.0 - 0.36 * v * v, v), green.mix(earth, (1.15 * v).min(0.92)))
    };
    // First along the walls, then over it, drawn finer, the paths and both edges of the lanes.
    let walls_foot = round(city, net, close);
    let paths: Vec<(Vec<P2>, Vec<Vec<f32>>)> = walked
        .iter()
        .map(|(line, wide)| (stations(line, |_| 2.4), vec![[-1.55, -0.8, -0.2, 0.2, 0.8, 1.55].map(|x| x * wide).to_vec()]))
        .chain(driven.lines.iter().filter(|(l, _)| l.iter().any(|&p| close(p))).map(|(line, wide)| {
            let edge = [0.5 * wide - 0.3, 0.5 * wide + 0.7, 0.5 * wide + 1.6];
            (stations(line, |_| 5.0), vec![vec![-edge[2], -edge[1], -edge[0]], edge.to_vec()])
        }))
        .collect();
    let mut over = 0;
    for strips in [walls_foot, paths] {
        let layers = street::layers(strips.iter().map(|(line, across)| (&line[..], across.iter().flatten().fold(0.0f32, |m, x| m.max(x.abs())))), false);
        for ((line, across), layer) in strips.iter().zip(&layers) {
            for across in across {
                strip(g, line, across, WORN + 0.0003 * (over + layer) as f32, |p, _| ground(p));
            }
        }
        over += layers.iter().max().map_or(0, |m| m + 1);
    }
    debug_assert!(WORN + 0.0003 * over as f32 <= BAY, "{over} layers of worn ground over one another");

    let concrete = pal.get("parapet").mix(pal.get("asphalt"), 0.30);
    let layers = street::layers(driven.lines.iter().map(|(line, wide)| (&line[..], wide * 0.5)), false);
    debug_assert!(layers.iter().all(|&l| l < 12), "{:?} lanes over one another", layers.iter().max());
    for (k, (line, wide)) in driven.lines.iter().enumerate() {
        let id = 30_000 + k as i64;
        let shade = 0.86 + 0.22 * hash01(k as i64, 8210);
        let colour = Rgb { r: concrete.r * shade, g: concrete.g * shade, b: concrete.b * shade };
        let dir = line[line.len() - 1].sub(line[0]).norm();
        let half = wide * 0.5;
        let bed = Pen::new(Surface::Yard, 0.8, 1.0).along(dir);
        let up = LANE + layers[k] as f32 * 0.0005;
        // Where another joins it the ruts of both have to be drawn.
        let line = stations(line, |p| if driven.off(p, k) < half + 1.0 { 1.2 } else { 9.0 });
        strip(g, &line, &[-half, -half * 0.79, -half * 0.58, -half * 0.29, 0.0, half * 0.29, half * 0.58, half * 0.79, half], up, |p, _| {
            let (snow, wear) = driven.drawn(p);
            (Pen { snow, wear, ..bed }, colour)
        });
        if !line.iter().any(|&p| close(p)) {
            continue;
        }
        let walk = Along::new(&line);
        // The covers of the heating mains.
        let mut s = 6.0 + 24.0 * hash01(id, 2);
        while s < walk.long() - 3.0 {
            let t = |salt: u32| hash01(id * 512 + s as i64, salt);
            let (p, d) = walk.place(s);
            let at = p.add(d.right().mul((half - 0.9) * (2.0 * t(10) - 1.0)));
            if t(11) < 0.6 && driven.off(at, k) > 1.4 && net.off(at) > 1.0 {
                let (snow, wear) = driven.drawn(at);
                street::cover(g, at, LANE + 0.0105, (Pen { snow, wear, ..bed }, colour), pal, t(12));
            }
            s += 26.0 + 22.0 * t(13);
        }
        let taken = bays(g, lot.stands, city, &walk, half, k, &driven, net, walls, pal, id);
        // Beside the lane, on the side away from the house.
        let side = |p: P2, d: P2| {
            let off = |s: f32| walls.off(p.add(d.right().mul(s * (half + 3.0))));
            if off(1.0) > off(-1.0) { 1.0f32 } else { -1.0 }
        };
        let free = |p: P2, wall: f32| close(p) && walls.off(p) > wall && net.off(p) > 5.0 && driven.off(p, usize::MAX) > 0.8 && taken.iter().all(|t| t.dist(p) > 3.4) && strolled(city, p) > 7.0 && !indoors(p);
        let mut s = 3.0 + 6.0 * hash01(id, 3);
        while s < walk.long() - 2.0 {
            let key = id * 512 + s as i64;
            let t = |salt: u32| hash01(key, salt);
            let (p, d) = walk.place(s);
            let at = p.add(d.right().mul(side(p, d) * (half + 1.7 + 0.8 * t(42) + if t(43) < 0.4 { 4.6 } else { 0.0 })));
            if t(44) < 0.62 && free(at, 2.6) && lot.trees.iter().all(|x| x.at.dist(at) > 3.4) {
                lot.trees.push(trees::in_yard(at, key));
            }
            s += 6.0 + 7.0 * t(45);
        }
        let mut s = 9.0 + 22.0 * hash01(id, 4);
        while s < walk.long() - 5.0 {
            let key = id * 512 + s as i64;
            let t = |salt: u32| hash01(key, salt);
            let (p, d) = walk.place(s);
            let out = d.right().mul(side(p, d));
            let at = p.add(out.mul(half + 4.2 + 2.0 * t(50)));
            let ends = [at.sub(d.mul(1.9)), at.add(d.mul(1.9))];
            if ends.iter().all(|&e| free(e, 2.0) && lot.trees.iter().all(|x| x.at.dist(e) > 1.6)) {
                airing(lot.props, ends, pal, key);
            }
            s += 34.0 + 40.0 * t(51);
        }
        // Knee-high railings keep the cars off the grass, here and there.
        if hash01(id, 7) < 0.55 && walk.long() > 16.0 {
            let paint = match hash01(id, 8) {
                t if t < 0.45 => pal.get("topiary_green").mix(pal.get("awning_teal"), 0.35),
                t if t < 0.80 => pal.get("zebra_white"),
                _ => pal.get("rail_iron"),
            };
            let spans = ((walk.long() - 3.0) / SPAN) as i64;
            let post = |j: i64| {
                let (p, d) = walk.place(1.5 + j as f32 * SPAN);
                p.add(d.right().mul(side(p, d) * (half + 1.15)))
            };
            for j in 0..spans {
                let (a, b) = (post(j), post(j + 1));
                let clear = [a, a.lerp(b, 0.5), b].iter().all(|&p| free(p, 2.2) && worn.at(p) < 0.62);
                // A length of it is gone where somebody backed into it.
                if clear && (a.dist(b) - SPAN).abs() < 0.3 && hash01(id * 4096 + j, 9) > 0.07 {
                    railing(lot.props, a, b, paint, id * 4096 + j);
                }
            }
        }
        // The bins, where the cart can get at them.
        let (p, d) = walk.place(if hash01(id, 5) < 0.5 { 1.6 } else { walk.long() - 1.6 });
        let at = p.add(d.right().mul(side(p, d) * (half + 0.9)));
        if walk.long() > 24.0 && free(at, 1.4) && lot.trees.iter().all(|x| x.at.dist(at) > 1.8) && lot.stands.iter().all(|x| x.at.dist(at) > 3.0) {
            lot.stands.push(Stand { model: "bins", at, dir: d.right().mul(-side(p, d)), paint: pal.get("car_silver"), snowed: hash01(id, 6) < 0.6 });
        }
        // Shovelled to one side of it.
        let mut s = 3.0 + 9.0 * hash01(id, 1);
        let mut j = 0;
        while !pal.get("snow").is_none() && s < walk.long() - 2.0 {
            j += 1;
            let t = |salt: u32| hash01(id * 256 + j, salt);
            let (p, d) = walk.place(s);
            let at = p.add(d.right().mul(if t(2) < 0.75 { half + 0.35 } else { -half - 0.35 }));
            if t(3) < 0.66 && close(at) && walls.off(at) > 1.1 && net.off(at) > 4.8 && driven.off(at, k) > 0.4 && !indoors(at) {
                let size = 0.6 + 0.8 * t(4);
                lot.heaps.pen = meadow(1.0, 0.25);
                frost::mound(lot.heaps, at, WORN - 0.02, 0.16 + 0.24 * size, size * 1.1, id * 256 + j, pal.get("snow_ground"), 0.15 + 0.5 * t(5));
            }
            s += 6.0 + 12.0 * t(6);
        }
    }

    // Along the backs of the houses, where no lane runs: a row of trees, with gaps.
    for b in city.buildings.iter().filter(|b| b.bank == Bank::China && close(b.centroid)) {
        let n = b.footprint.len();
        for i in 0..n {
            let (a, c) = (b.footprint[i], b.footprint[(i + 1) % n]);
            let (long, d) = (a.dist(c), c.sub(a).norm());
            let mut s = 3.0 + 6.0 * hash01(b.id * 64 + i as i64, 8240);
            while s < long - 3.0 {
                let key = b.id * 1024 + i as i64 * 32 + s as i64;
                let t = |salt: u32| hash01(key, salt);
                let at = a.add(d.mul(s)).add(d.right().mul(4.4 + 1.6 * t(8241)));
                let free = walls.off(at) > 3.8 && net.off(at) > 6.5 && driven.off(at, usize::MAX) > 2.6 && worn.at(at) < 0.5 && strolled(city, at) > 7.0;
                if t(8242) < 0.5 && free && !indoors(at) && lot.trees.iter().all(|x| x.at.dist(at) > 4.0) && lot.stands.iter().all(|x| x.at.dist(at) > 3.4) {
                    lot.trees.push(trees::in_yard(at, key));
                }
                s += 7.5 + 7.0 * t(8243);
            }
        }
    }
}

/// How far apart the posts of a railing stand.
const SPAN: f32 = 1.8;

/// One length of a low railing: a post, two rails, and the uprights between.
fn railing(s: &mut Soup, a: P2, b: P2, paint: Rgb, id: i64) {
    let d = b.sub(a).norm();
    let yaw = d.y.atan2(d.x);
    let long = a.dist(b);
    let mid = a.lerp(b, 0.5);
    s.pen(Surface::Steel, 1.0, 0.25 + 0.5 * hash01(id, 1));
    s.boxed(a, FIELD, [0.07, 0.52, 0.07], yaw, paint);
    for up in [0.12f32, 0.40] {
        s.boxed(mid, FIELD + up, [long, 0.035, 0.035], yaw, paint);
    }
    let n = 5;
    for k in 1..=n {
        s.boxed(a.lerp(b, k as f32 / (n + 1) as f32), FIELD + 0.12, [0.025, 0.36, 0.025], yaw, paint);
    }
    s.plain();
}

/// Two posts and the wires between them, where the neighbours hang out their quilts.
fn airing(s: &mut Soup, ends: [P2; 2], pal: &Palette, id: i64) {
    let iron = pal.get("rail_iron").mix(pal.get("pole_concrete"), 0.4 * hash01(id, 60));
    let d = ends[1].sub(ends[0]).norm();
    let yaw = d.y.atan2(d.x);
    s.pen(Surface::Steel, 0.0, 0.9);
    for e in ends {
        s.boxed(e, FIELD, [0.07, 2.05, 0.07], yaw, iron);
        s.boxed(e, FIELD + 1.95, [0.06, 0.06, 1.25], yaw, iron);
    }
    s.plain();
    for (k, x) in [-0.52f32, 0.0, 0.52].into_iter().enumerate() {
        let side = d.right().mul(x);
        let at = |t: f32, sag: f32| world(ends[0].lerp(ends[1], t).add(side), FIELD + 2.0 - sag);
        for (a, b) in [(at(0.0, 0.0), at(0.5, 0.06)), (at(0.5, 0.06), at(1.0, 0.0))] {
            s.beam(a, b, 0.016, pal.get("wire_dark"));
        }
        if hash01(id, 61 + k as u32) < 0.34 {
            let c = pal.get(["curtain_green", "medallion_red", "awning_teal", "central_salmon", "car_silver", "memorial_rose"][(hash01(id, 64 + k as u32) * 5.99) as usize]);
            let (wide, long) = (1.3 + 0.6 * hash01(id, 67 + k as u32), 0.85 + 0.3 * hash01(id, 70 + k as u32));
            let mid = ends[0].lerp(ends[1], 0.36 + 0.28 * hash01(id, 73 + k as u32)).add(side);
            s.boxed(mid, FIELD + 1.96 - long, [wide, long, 0.05], yaw, c);
        }
    }
}

/// Places for cars beside a lane, a few together, where there is room for them: paved
/// with whatever there was, and some of them empty since before the last snow. Gives
/// back where they are.
#[allow(clippy::too_many_arguments)]
fn bays(g: &mut Soup, stands: &mut Vec<Stand>, city: &City, walk: &Along, half: f32, own: usize, lanes: &Lanes, net: &Network, walls: &Walls, pal: &Palette, id: i64) -> Vec<P2> {
    let white = pal.get("zebra_white");
    let mut taken = Vec::new();
    let mut s = 4.0 + 14.0 * hash01(id, 20);
    while s < walk.long() - 4.0 {
        let key = id * 512 + s as i64;
        let t = |salt: u32| hash01(key, salt);
        let n = 2 + (t(21) * 4.99) as usize;
        let (first, dir) = walk.place(s);
        let side = if t(22) < 0.5 { -1.0 } else { 1.0 };
        let out = dir.right().mul(side);
        let long = n as f32 * 2.5;
        let (last, _) = walk.place((s + long).min(walk.long()));
        s += long + 9.0 + 26.0 * t(23);
        // Only along a straight piece, with nothing standing or running there.
        if last.sub(first).norm().dot(dir) < 0.9995 || last.dist(first) < long - 0.2 {
            continue;
        }
        let corner = |u: f32, v: f32| first.add(dir.mul(u)).add(out.mul(half + v));
        let free = |p: P2| walls.off(p) > 1.4 && net.off(p) > 4.6 && lanes.off(p, own) > 0.3 && strolled(city, p) > 4.5;
        if !(0..=n * 2).all(|i| [0.3, 2.6, 5.0].iter().all(|&v| free(corner(i as f32 * 1.25, v)))) {
            continue;
        }
        let paved = t(24) < 0.5;
        let colour = if paved { pal.get("granite_paving").mix(pal.get("pavement_brick"), 0.22) } else { pal.get("parapet").mix(pal.get("asphalt"), 0.45) };
        let made = if paved { Surface::Pavers } else { Surface::Yard };
        let up = BAY + (own % 8) as f32 * 0.0003;
        let mut square = |u0: f32, u1: f32, v0: f32, v1: f32, up: f32, pen: [Pen; 4], colour: Rgb| {
            let mut c = [corner(u0, v0), corner(u1, v0), corner(u1, v1), corner(u0, v1)];
            let mut uv = pen.map(|p| p.uv());
            if side > 0.0 {
                // The other way round, so that it still faces up.
                c.reverse();
                uv.reverse();
            }
            g.quad_uv(c.map(|p| world(p, up)), [0.0, 1.0, 0.0], colour, uv);
        };
        for i in 0..n {
            let (u0, u1) = (i as f32 * 2.5, (i + 1) as f32 * 2.5);
            let k = |salt: u32| hash01(key + i as i64 * 31, salt);
            let pen = |snow: f32, wear: f32| Pen::new(made, snow, wear).along(dir);
            square(u0, u1, 0.0, 5.0, up, [pen(0.97, 0.6), pen(0.97, 0.6), pen(1.0, 0.1), pen(1.0, 0.1)], colour);
            taken.push(corner((u0 + u1) * 0.5, 2.5));
            if k(30) < 0.36 {
                // One stands there, most likely since the snow came.
                let kind = k(34);
                let paint = pal.get(["car_white", "car_silver", "car_white", "car_black", "car_silver", "trike_red"][(k(35) * 5.99) as usize]);
                let (model, paint) = if kind < 0.18 { ("covered", pal.get("camo_cover")) } else { (if kind < 0.52 { "sedan" } else if kind < 0.78 { "suv" } else { "van" }, paint) };
                let turn = 0.05 * (k(36) - 0.5);
                let nose = if k(37) < 0.7 { out } else { out.mul(-1.0) };
                let nose = P2::new(nose.x - nose.y * turn, nose.y + nose.x * turn).norm();
                stands.push(Stand { model, at: corner((u0 + u1) * 0.5 + 0.2 * (k(38) - 0.5), 2.45 + 0.3 * (k(39) - 0.5)), dir: nose, paint, snowed: kind < 0.18 || k(40) < 0.72 });
            } else if k(30) < 0.66 {
                // One has driven off since it snowed: its shape is left, and its oil.
                let (low, high) = (0.10 + 0.35 * k(31), 0.5 + 0.2 * k(32));
                let off = 0.35 + 0.25 * k(33);
                square(u0 + off, u0 + off + 1.75, 0.25, 4.6, up + 0.0026, [pen(high, 1.0), pen(high, 1.0), pen(low, 0.7), pen(low, 0.7)], colour);
            }
        }
        for i in 0..=n {
            let u = i as f32 * 2.5;
            let pen = Pen::new(Surface::Paint, 0.96, 0.35 + 0.5 * t(25)).along(dir);
            square(u - 0.05, u + 0.05, 0.2, 4.9, up + 0.0048, [pen; 4], white);
        }
    }
    taken
}

/// The worn ground along the foot of every house: strips, each by its middle line and the
/// places across it.
fn round(city: &City, net: &Network, close: impl Fn(P2) -> bool) -> Vec<(Vec<P2>, Vec<Vec<f32>>)> {
    const HALF: f32 = (ROUND - 0.5) * 0.5;
    let mut strips = Vec::new();
    for b in city.buildings.iter().filter(|b| b.bank == Bank::China && b.footprint.len() >= 3 && close(b.centroid)) {
        let ring = &b.footprint;
        let n = ring.len();
        for i in 0..n {
            let (a, c) = (ring[i], ring[(i + 1) % n]);
            let long = a.dist(c);
            if long < 0.6 {
                continue;
            }
            let out = c.sub(a).norm().right();
            // Round an outer corner as far as the next wall's begins.
            let ends = [(i + n - 1) % n, i].map(|k| {
                let (p, q, r) = (ring[k], ring[(k + 1) % n], ring[(k + 2) % n]);
                q.sub(p).norm().cross(r.sub(q).norm()) > 0.2
            });
            let steps = (long / 5.0).ceil() as usize;
            let mut line: Vec<P2> = (0..=steps).map(|k| a.lerp(c, k as f32 / steps as f32)).collect();
            if ends[0] {
                line.insert(0, a.sub(c.sub(a).norm().mul(ROUND * 0.7)));
            }
            if ends[1] {
                line.push(c.add(c.sub(a).norm().mul(ROUND * 0.7)));
            }
            let line: Vec<P2> = line.iter().map(|p| p.add(out.mul(0.5))).collect();
            // Nothing of it under a pavement.
            if line.iter().all(|&p| net.off(p) < 3.0) {
                continue;
            }
            let line = line.iter().map(|p| p.add(out.mul(HALF))).collect();
            strips.push((line, vec![vec![-HALF, 1.9 - HALF, HALF]]));
        }
    }
    strips
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_path_goes_round_the_houses_to_a_street() {
        let (city, pal) = crate::load_heihe().unwrap();
        let net = Network::new(&city.roads);
        let walls = Walls::new(&city);
        // A door in the longest wall that faces the camera of every eighth house.
        let doors: Vec<(P2, P2)> = city
            .buildings
            .iter()
            .filter(|b| b.bank == Bank::China)
            .step_by(8)
            .filter_map(|b| {
                let n = b.footprint.len();
                let walls = (0..n).map(|i| (b.footprint[i], b.footprint[(i + 1) % n])).filter(|(a, c)| crate::facade::seen(c.sub(*a).norm().right()));
                walls.max_by(|a, b| a.0.dist(a.1).total_cmp(&b.0.dist(b.1))).map(|(a, c)| (a.lerp(c, 0.5), c.sub(a).norm().right()))
            })
            .collect();
        assert!(doors.len() > 80);
        let lanes = past_the_stairs(&city, &net, &walls, &doors);
        assert!(lanes.len() > 8, "{} lanes", lanes.len());
        let grid = Grid::new(&city, &net, &walls, &lanes);
        let mut there = 0;
        for &(at, way) in &doors {
            let Some(mut k) = (1..5).map(|m| at.add(way.mul(m as f32 * 1.1))).filter_map(|p| grid.at(p)).find(|&k| grid.next[k] != NONE) else { continue };
            let mut steps = 0;
            while grid.next[k] as usize != k {
                let to = grid.next[k] as usize;
                assert!(grid.far[to] < grid.far[k], "a path goes in a circle");
                let mid = grid.place(k).lerp(grid.place(to), 0.5);
                assert!(!city.buildings.iter().any(|b| b.bank == Bank::China && b.centroid.dist(mid) < 120.0 && point_in_ring(mid, &b.footprint)), "a path leads through a house at {mid:?}");
                k = to;
                steps += 1;
            }
            assert!((net.off(grid.place(k)) < 2.3 || strolled(&city, grid.place(k)) < 1.5) && steps < 400);
            there += 1;
        }
        assert!(there * 10 > doors.len() * 9, "{there} of {} doors have a way to the street", doors.len());

        let (mut g, mut heaps, mut props) = (Soup::default(), Soup::default(), Soup::default());
        let (mut stands, mut trees) = (Vec::new(), Vec::new());
        behind(&mut Lot { g: &mut g, heaps: &mut heaps, props: &mut props, stands: &mut stands, trees: &mut trees }, &net, &walls, &city, &doors, &pal);
        assert!(g.triangles() > 20_000 && heaps.triangles() > 500, "{} and {}", g.triangles(), heaps.triangles());
        // Nothing stands in a house, in a street or in a lane.
        assert!(trees.len() > 20 && stands.len() > 10, "{} trees and {} cars and bins", trees.len(), stands.len());
        for (at, room) in trees.iter().map(|t| (t.at, 2.5)).chain(stands.iter().map(|s| (s.at, 1.2))) {
            assert!(walls.off(at) > room && net.off(at) > 4.5 && strolled(&city, at) > 4.0, "in the way at {at:?}");
            assert!(!city.buildings.iter().any(|b| b.bank == Bank::China && b.centroid.dist(at) < 120.0 && point_in_ring(at, &b.footprint)), "in a house at {at:?}");
        }
        // It all lies flat, under the pavements.
        assert!(g.pos.iter().all(|p| p[1] > FIELD && p[1] < 0.0));
        assert!(g.nor.iter().all(|n| n[1] > 0.99));
        for t in g.idx.chunks(3) {
            let [a, b, c] = [g.pos[t[0] as usize], g.pos[t[1] as usize], g.pos[t[2] as usize]];
            let up = (b[2] - a[2]) * (c[0] - a[0]) - (b[0] - a[0]) * (c[2] - a[2]);
            assert!(up > -0.3, "upside down at {a:?} {b:?} {c:?}");
        }
    }
}
