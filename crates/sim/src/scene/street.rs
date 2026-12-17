//! The streets: what is driven on, its kerbs, the pavements beside it, and what has been
//! painted on them, let into them and dug up in them.
//!
//! Where streets meet, what is driven on is all one surface. `Network` says how far a
//! place is outside it, its corners rounded the way kerbs are, and `Network::kerbs`
//! follows its edge round every block. The kerb stones, the paving and the snow thrown up
//! along the road are all laid along those lines, so none of it can come to lie across
//! another road.
//!
//! How much snow is on what is said by the pens and is the same all year: how much of it
//! there is in all, the game's shader knows (town.wesl). All randomness is keyed to the
//! place.

use super::strolls::{court, COURT, STROLL};
use super::{building_near, frost, hash01, nearest_on_segment, world, world_dir, yards, Palette, Rgb, Soup, P2};
use crate::city::{Bank, City, Road};
use crate::facade::seen;
use crate::surface::{Pen, Surface};
use std::collections::HashMap;

/// The open ground. The walls of the houses begin at 0, a little above it.
pub(super) const FIELD: f32 = -0.06;
/// The carriageway. Each road lies half a millimetre higher than the one before.
pub(super) const ROAD: f32 = -0.055;
/// Over all of the roads: patches, then what wheels have done, then cracks, paint, iron.
const PATCH: f32 = -0.036;
const RUT: f32 = -0.032;
const CRACK: f32 = -0.0235;
const PAINT: f32 = -0.020;
const IRON: f32 = -0.015;
/// The pavement and the top of its kerb. The floors of the rooms one can go into lie at
/// 0.08, so it stays under that.
pub(super) const WALK: f32 = 0.05;
const KERB: f32 = 0.062;
/// How much snow is left on a road that is ploughed and driven on, and how far from its
/// kerbs there is more.
pub(super) const BED: f32 = 0.52;
const VERGE: f32 = 1.15;

/// How far from a road `Network::off` still tells one distance from another.
const FAR: f32 = 10.0;
const CELL: f32 = 16.0;

pub(super) fn cell(p: P2) -> (i32, i32) {
    ((p.x / CELL).floor() as i32, (p.y / CELL).floor() as i32)
}

/// Every square of the map that comes within `reach` of the line from `a` to `b`.
pub(super) fn squares(a: P2, b: P2, reach: f32) -> Vec<(i32, i32)> {
    let around = P2::new(reach, reach);
    let (lo, hi) = (cell(P2::new(a.x.min(b.x), a.y.min(b.y)).sub(around)), cell(P2::new(a.x.max(b.x), a.y.max(b.y)).add(around)));
    let mut out = Vec::new();
    for i in lo.0..=hi.0 {
        for j in lo.1..=hi.1 {
            let mid = P2::new((i as f32 + 0.5) * CELL, (j as f32 + 0.5) * CELL);
            if mid.dist(nearest_on_segment(mid, a, b)) <= reach + CELL * 0.708 {
                out.push((i, j));
            }
        }
    }
    out
}

/// How far two straight pieces are from each other.
fn apart(a: P2, b: P2, c: P2, d: P2) -> f32 {
    let side = |p: P2, q: P2, x: P2| q.sub(p).cross(x.sub(p));
    if side(a, b, c) * side(a, b, d) < 0.0 && side(c, d, a) * side(c, d, b) < 0.0 {
        return 0.0;
    }
    [(a, c, d), (b, c, d), (c, a, b), (d, a, b)].into_iter().map(|(p, q, r)| p.dist(nearest_on_segment(p, q, r))).fold(f32::MAX, f32::min)
}

/// The layer each of these strips lies in, given its middle line and how far it reaches to
/// either side: none shares one with another it crosses, and if they lie in `order` each is
/// over all those before it that it crosses. At the same height two of them would fight for
/// the pixels, and shimmer as the picture moves.
pub(super) fn layers<'a>(strips: impl Iterator<Item = (&'a [P2], f32)>, order: bool) -> Vec<u32> {
    let mut near: HashMap<(i32, i32), Vec<(P2, P2, f32, u32)>> = HashMap::new();
    strips
        .map(|(line, reach)| {
            let mut taken = 0u64;
            for w in line.windows(2) {
                for &(a, b, other, layer) in squares(w[0], w[1], reach).iter().filter_map(|c| near.get(c)).flatten() {
                    if taken >> layer & 1 == 0 && apart(w[0], w[1], a, b) < reach + other {
                        taken |= 1 << layer;
                    }
                }
            }
            let layer = if order { 64 - taken.leading_zeros() } else { taken.trailing_ones() };
            for w in line.windows(2) {
                for c in squares(w[0], w[1], reach) {
                    near.entry(c).or_default().push((w[0], w[1], reach, layer));
                }
            }
            layer
        })
        .collect()
}

/// A straight piece of a carriageway.
struct Stretch {
    a: P2,
    b: P2,
    half: f32,
    road: usize,
    /// Whether its road ends with it, at either end.
    tip: [bool; 2],
    /// And is cut off square there, because no other goes on from it.
    square: [bool; 2],
}

impl Stretch {
    /// How far outside it a place is, less than nothing on it, and how far past the end
    /// of its road.
    fn off(&self, p: P2) -> (f32, f32) {
        let run = self.b.sub(self.a);
        let long = run.len().max(1.0e-4);
        let dir = run.mul(1.0 / long);
        let v = p.sub(self.a);
        let (s, u) = (v.dot(dir), v.cross(dir).abs());
        let mut off = u - self.half;
        for (square, beyond) in self.square.into_iter().zip([-s, s - long]) {
            if square {
                off = off.max(beyond);
            }
        }
        let past = (-s).max(s - long);
        if past <= 0.0 {
            return (off, 0.0);
        }
        let end = usize::from(s > 0.0);
        if !self.square[end] {
            off = (u * u + past * past).sqrt() - self.half;
        }
        (off, if self.tip[end] { past } else { 0.0 })
    }
}

/// The nearest of one road.
#[derive(Clone, Copy, Default)]
struct Near {
    road: usize,
    off: f32,
    dir: P2,
    half: f32,
    /// How far past its end that is.
    past: f32,
}

/// Everything that is driven on.
pub(super) struct Network {
    stretches: Vec<Stretch>,
    cells: HashMap<(i32, i32), Vec<u32>>,
    /// The wide streets one only walks in: their pieces and half their width.
    pub strolls: Vec<(P2, P2, f32)>,
    /// Which way the surface of each road runs.
    ways: Vec<P2>,
    low: P2,
    high: P2,
}

impl Network {
    pub fn new(roads: &[Road]) -> Network {
        let driven = |r: &&Road| !r.pedestrian() && r.line.len() >= 2;
        let ends: Vec<(usize, P2)> = roads.iter().enumerate().filter(|(_, r)| driven(r)).flat_map(|(i, r)| [(i, r.line[0]), (i, r.line[r.line.len() - 1])]).collect();
        let goes_on = |i: usize, at: P2| ends.iter().any(|&(j, e)| j != i && e.dist(at) < 1.5);
        let strolls = roads.iter().filter(|r| r.pedestrian() && r.width > STROLL).flat_map(|r| r.line.windows(2).map(|w| (w[0], w[1], r.width * 0.5))).collect();
        let ways = roads.iter().map(|r| r.line.last().zip(r.line.first()).map_or(P2::new(1.0, 0.0), |(b, a)| b.sub(*a).norm())).collect();
        let mut net = Network { stretches: Vec::new(), cells: HashMap::new(), strolls, ways, low: P2::new(f32::MAX, f32::MAX), high: P2::new(f32::MIN, f32::MIN) };
        for (road, r) in roads.iter().enumerate().filter(|(_, r)| driven(r)) {
            let last = r.line.len() - 2;
            for (k, w) in r.line.windows(2).enumerate() {
                if w[0].dist(w[1]) < 1.0e-3 {
                    continue;
                }
                let tip = [k == 0, k == last];
                let square = [tip[0] && !goes_on(road, w[0]), tip[1] && !goes_on(road, w[1])];
                let half = r.width * 0.5;
                for c in squares(w[0], w[1], half + FAR) {
                    net.cells.entry(c).or_default().push(net.stretches.len() as u32);
                }
                net.stretches.push(Stretch { a: w[0], b: w[1], half, road, tip, square });
                for p in w {
                    net.low = P2::new(net.low.x.min(p.x - half), net.low.y.min(p.y - half));
                    net.high = P2::new(net.high.x.max(p.x + half), net.high.y.max(p.y + half));
                }
            }
        }
        net
    }

    /// The roads round about a place, each once.
    fn near(&self, p: P2) -> ([Near; 8], usize) {
        let (mut found, mut n) = ([Near::default(); 8], 0);
        for &i in self.cells.get(&cell(p)).into_iter().flatten() {
            let s = &self.stretches[i as usize];
            let (off, past) = s.off(p);
            let this = Near { road: s.road, off, dir: s.b.sub(s.a).norm(), half: s.half, past };
            match found[..n].iter().position(|f| f.road == s.road) {
                Some(k) if found[k].off <= off => {}
                Some(k) => found[k] = this,
                None if n < found.len() => {
                    found[n] = this;
                    n += 1;
                }
                None => {}
            }
        }
        (found, n)
    }

    /// How far a place is outside everything that is driven on: less than nothing on it,
    /// and never more than `FAR`.
    pub fn off(&self, p: P2) -> f32 {
        let (near, n) = self.near(p);
        let near = &near[..n];
        let mut off = near.iter().map(|r| r.off).fold(FAR, f32::min);
        for (i, a) in near.iter().enumerate() {
            for b in &near[..i] {
                // The corner between the two is rounded, the more the squarer they meet,
                // and not past the end of either.
                let turn = a.dir.cross(b.dir) * (1.0 - 0.5 * a.past).max(0.0) * (1.0 - 0.5 * b.past).max(0.0);
                let k = (1.1 * a.half.min(b.half)).clamp(1.6, 5.2) * turn * turn;
                let h = 1.0 - (a.off - b.off).abs() / k.max(1.0e-3);
                if h > 0.0 {
                    off = off.min(a.off.min(b.off) - h * h * k * 0.25);
                }
            }
        }
        off
    }

    /// The road nearest a place and how it runs there.
    pub fn nearest(&self, p: P2) -> Option<(usize, P2, f32)> {
        let (near, n) = self.near(p);
        near[..n].iter().min_by(|a, b| a.off.total_cmp(&b.off)).map(|r| (r.road, r.dir, r.half * 2.0))
    }

    /// The same, with the corners left square.
    fn plain(&self, p: P2) -> f32 {
        self.others(p, usize::MAX)
    }

    /// How far a place is outside every road but `own`, their corners left square.
    pub fn others(&self, p: P2, own: usize) -> f32 {
        let (near, n) = self.near(p);
        near[..n].iter().filter(|r| r.road != own).map(|r| r.off).fold(FAR, f32::min)
    }

    /// How far a place on road `own` is outside every other that crosses it and is not much
    /// narrower: there everybody turns, and no wheel keeps to a track.
    pub fn crossing(&self, p: P2, own: usize) -> f32 {
        let (near, n) = self.near(p);
        let Some(here) = near[..n].iter().find(|r| r.road == own) else { return FAR };
        near[..n].iter().filter(|r| r.road != own && r.half > 0.7 * here.half && r.dir.cross(here.dir).abs() > 0.35).map(|r| r.off).fold(FAR, f32::min)
    }

    /// How much snow lies on a road there: most along the kerb, where no wheel comes, for
    /// `wide` metres.
    fn verge(&self, p: P2, wide: f32) -> f32 {
        0.88 + (BED - 0.88) * (-self.off(p) / wide).clamp(0.0, 1.0)
    }

    /// Its edge, as closed lines with what is driven on to their left.
    pub fn kerbs(&self) -> Vec<Edge> {
        const STEP: f32 = 1.0;
        if self.stretches.is_empty() {
            return Vec::new();
        }
        let from = P2::new(self.low.x.floor() - 8.0, self.low.y.floor() - 8.0);
        let wide = ((self.high.x - from.x + 8.0) / STEP).ceil() as usize + 1;
        let deep = ((self.high.y - from.y + 8.0) / STEP).ceil() as usize + 1;
        let place = |k: usize| from.add(P2::new((k % wide) as f32, (k / wide) as f32).mul(STEP));
        let off: Vec<f32> = (0..wide * deep).map(|k| self.off(place(k))).collect();
        // Each square of the grid is two triangles; the edge runs through those whose
        // corners are not all on one side of it, from one of their sides to another. A
        // side is known by the first of its corners and the way it runs.
        let other = [1, wide, wide + 1];
        let side = |a: usize, b: usize| -> usize {
            let (lo, hi) = (a.min(b), a.max(b));
            lo * 3 + other.iter().position(|&o| o == hi - lo).unwrap_or(0)
        };
        let mut next: HashMap<usize, usize> = HashMap::new();
        for j in 0..deep - 1 {
            for i in 0..wide - 1 {
                let a = j * wide + i;
                let (b, c, d) = (a + 1, a + wide + 1, a + wide);
                for t in [[a, b, c], [a, c, d]] {
                    let on = t.map(|k| off[k] < 0.0);
                    let alone = match on {
                        [true, true, true] | [false, false, false] => continue,
                        [x, y, z] if y == z && x != y => 0,
                        [x, y, z] if x == z && y != x => 1,
                        _ => 2,
                    };
                    let (p, q, r) = (t[alone], t[(alone + 1) % 3], t[(alone + 2) % 3]);
                    let (out, back) = (side(p, q), side(r, p));
                    if on[alone] {
                        next.insert(out, back);
                    } else {
                        next.insert(back, out);
                    }
                }
            }
        }
        let crossing = |k: usize| {
            let (a, b) = (k / 3, k / 3 + other[k % 3]);
            place(a).lerp(place(b), off[a] / (off[a] - off[b]))
        };
        let mut starts: Vec<usize> = next.keys().copied().collect();
        starts.sort_unstable();
        let mut out = Vec::new();
        for start in starts {
            let (mut at, mut line) = (start, Vec::new());
            while let Some(to) = next.remove(&at) {
                line.push(crossing(at));
                at = to;
            }
            line.dedup_by(|a, b| a.dist(*b) < 0.02);
            let line = crate::geom::simplify(&line, 0.015);
            if line.len() >= 3 {
                out.push(Edge::new(line));
            }
        }
        out
    }
}

/// A closed line round a block: the road on its left, the pavement on its right.
pub(super) struct Edge {
    pts: Vec<P2>,
    /// How far along it each of them is, and after the last of them the first again.
    at: Vec<f32>,
}

impl Edge {
    fn new(pts: Vec<P2>) -> Edge {
        let mut at = vec![0.0];
        for (i, p) in pts.iter().enumerate() {
            at.push(at[i] + p.dist(pts[(i + 1) % pts.len()]));
        }
        Edge { pts, at }
    }

    pub fn long(&self) -> f32 {
        self.at[self.pts.len()]
    }

    /// The place `s` metres along it, round and round.
    pub fn place(&self, s: f32) -> P2 {
        let s = s.rem_euclid(self.long());
        let k = self.at.partition_point(|&a| a <= s).clamp(1, self.pts.len()) - 1;
        let run = (self.at[k + 1] - self.at[k]).max(1.0e-4);
        self.pts[k].lerp(self.pts[(k + 1) % self.pts.len()], (s - self.at[k]) / run)
    }

    /// The same, and the way off the road there.
    pub fn stand(&self, s: f32) -> (P2, P2) {
        (self.place(s), self.place(s + 0.35).sub(self.place(s - 0.35)).norm().right())
    }

    /// Which way the paving about there is laid: along the nearest side of the block,
    /// not round its corner.
    fn course(&self, s: f32) -> P2 {
        let mut best = (f32::MAX, P2::new(1.0, 0.0));
        for k in 0..self.pts.len() {
            if self.at[k + 1] - self.at[k] >= 4.0 {
                let d = (self.at[k] - s).max(s - self.at[k + 1]).max(0.0);
                if d < best.0 {
                    best = (d, self.pts[(k + 1) % self.pts.len()].sub(self.pts[k]).norm());
                }
            }
        }
        best.1
    }
}

/// The walls of the houses on this bank, to be looked up by place.
#[derive(Default)]
pub(super) struct Walls {
    cells: HashMap<(i32, i32), Vec<(P2, P2, i64)>>,
}

impl Walls {
    pub fn new(city: &City) -> Walls {
        let mut cells: HashMap<(i32, i32), Vec<(P2, P2, i64)>> = HashMap::new();
        for b in city.buildings.iter().filter(|b| b.bank == Bank::China) {
            for (i, &a) in b.footprint.iter().enumerate() {
                let c = b.footprint[(i + 1) % b.footprint.len()];
                for at in squares(a, c, FAR) {
                    cells.entry(at).or_default().push((a, c, b.id));
                }
            }
        }
        Walls { cells }
    }

    fn near(&self, p: P2) -> impl Iterator<Item = &(P2, P2, i64)> {
        self.cells.get(&cell(p)).into_iter().flatten()
    }

    /// How far the nearest of them is, up to `FAR`.
    pub fn off(&self, p: P2) -> f32 {
        self.near(p).map(|&(a, c, _)| p.dist(nearest_on_segment(p, a, c))).fold(FAR, f32::min)
    }

    /// The first of them in the way from `p` along `dir`, and whose it is.
    pub fn ahead(&self, p: P2, dir: P2) -> Option<(f32, i64)> {
        self.near(p)
            .filter_map(|&(a, c, id)| {
                let run = c.sub(a);
                let den = dir.cross(run);
                let (s, t) = (a.sub(p).cross(run) / den, a.sub(p).cross(dir) / den);
                (den.abs() > 1.0e-5 && (0.0..FAR).contains(&s) && (-0.001..=1.001).contains(&t)).then_some((s, id))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
    }
}

/// How wide the pavement beside a road is, and whether a strip of it is laid for those
/// who cannot see.
fn pavement(road: f32) -> (f32, bool) {
    match road {
        w if w >= 8.0 => (4.2, true),
        w if w >= 5.5 => (2.4, false),
        _ => (1.0, false),
    }
}

/// A crossing painted across one arm of a junction: its middle, the way along the road,
/// how wide the road is and which it is.
pub(super) struct Zebra {
    pub at: P2,
    pub along: P2,
    pub wide: f32,
    road: usize,
}

/// Where two wider roads meet, there is a crossing over each of the arms.
pub(super) fn zebras(roads: &[Road], net: &Network) -> Vec<Zebra> {
    let wider = |r: &&Road| !r.pedestrian() && r.width >= 8.0;
    let mut meet: Vec<(P2, f32)> = Vec::new();
    for (i, a) in roads.iter().enumerate().filter(|(_, r)| wider(r)) {
        for (_, b) in roads.iter().enumerate().filter(|(j, r)| *j != i && wider(r)) {
            for p in &a.line {
                for q in b.line.windows(2) {
                    let at = nearest_on_segment(*p, q[0], q[1]);
                    if at.dist(*p) < 2.0 && meet.iter().all(|m| m.0.dist(at) > 14.0) {
                        meet.push((at, a.width.max(b.width) * 0.5));
                    }
                }
            }
        }
    }
    let mut out: Vec<Zebra> = Vec::new();
    for (mid, half) in meet {
        for (road, r) in roads.iter().enumerate().filter(|(_, r)| wider(r)) {
            for w in r.line.windows(2) {
                let foot = nearest_on_segment(mid, w[0], w[1]);
                if foot.dist(mid) > 2.0 {
                    continue;
                }
                for (end, dir) in [(w[0], w[0].sub(w[1]).norm()), (w[1], w[1].sub(w[0]).norm())] {
                    // Behind the rounding of the corner.
                    let at = foot.add(dir.mul(half + 4.7));
                    let side = dir.right().mul(r.width * 0.5 - 0.6);
                    // All of it on this road, none of it on another, and the road goes on.
                    let room = foot.dist(end) > half + 10.5 && [at, at.add(side), at.sub(side)].iter().all(|&p| net.others(p.add(dir.mul(1.7)), road) > 0.2 && net.others(p.sub(dir.mul(1.7)), road) > 0.2);
                    if room && out.iter().all(|z| z.at.dist(at) > 6.0) {
                        out.push(Zebra { at, along: dir, wide: r.width, road });
                    }
                }
            }
        }
    }
    out
}

/// What the pavement beside a road is laid with. New in one street, forty years old in
/// the next.
fn paver(road: usize, pal: &Palette) -> Rgb {
    let (brick, grey) = (pal.get("pavement_brick"), pal.get("granite_paving").mix(pal.get("parapet"), 0.25));
    match hash01(road as i64, 610) {
        t if t < 0.66 => brick.mix(grey, 0.10 + 0.35 * hash01(road as i64, 611)),
        t if t < 0.85 => grey,
        _ => pal.get("promenade_paving_red").mix(grey, 0.2),
    }
}

/// Where a heap of snow stands: how high the ground is there, what it is, its colour.
pub(super) fn under(net: &Network, p: P2, pal: &Palette) -> (f32, Pen, Rgb) {
    let near = net.nearest(p).filter(|r| net.off(p) < pavement(r.2).0);
    if let Some((road, dir, _)) = near {
        return (WALK, Pen::new(Surface::Pavers, 0.62, 0.6).along(dir), paver(road, pal));
    }
    let stroll = net.strolls.iter().map(|&(a, b, half)| (p.dist(nearest_on_segment(p, a, b)) - half, b.sub(a).norm())).min_by(|a, b| a.0.total_cmp(&b.0));
    match stroll {
        Some((off, dir)) if (0.0..COURT).contains(&off) => (WALK + 0.0055, Pen::new(Surface::Pavers, 0.95, 0.25).along(dir), court(pal)),
        _ => (FIELD, Pen::new(Surface::Grass, 1.0, 0.0), pal.get("snow_ground")),
    }
}

/// Everything from the kerb to the houses, and the kerb. The trees along it stand in
/// pits of their own in the paving.
pub(super) fn pavements(g: &mut Soup, net: &Network, edges: &[Edge], walls: &Walls, city: &City, pal: &Palette) {
    let light = pal.get("granite_paving").mix(pal.get("tile_white"), 0.22);
    let yellow = pal.get("tactile_yellow");
    let grey = pal.get("granite_paving").mix(pal.get("parapet"), 0.25);
    let brick = pal.get("pavement_brick");
    for (e, edge) in edges.iter().enumerate() {
        let id = 1 + e as i64;
        kerb(g, edge, id, pal);
        corner(g, net, edge, pal);
        // Where the paving has to change: at the corners of the block, at the corners of
        // the houses behind it, and every few metres.
        let mut stops: Vec<f32> = edge.at.clone();
        for k in 0..edge.pts.len() {
            let (a, b, from) = (edge.pts[k], edge.pts[(k + 1) % edge.pts.len()], edge.at[k]);
            let run = a.dist(b);
            let n = (run / 5.0).ceil() as u32;
            stops.extend((1..n).map(|i| from + run * i as f32 / n as f32));
            let dir = b.sub(a).norm();
            let mut seen_at: Vec<P2> = Vec::new();
            for c in squares(a, b, FAR) {
                for &(p, _, _) in walls.cells.get(&c).into_iter().flatten() {
                    let (s, off) = (p.sub(a).dot(dir), p.sub(a).dot(dir.right()));
                    if s > 0.1 && s < run - 0.1 && (0.0..FAR).contains(&off) && !seen_at.contains(&p) {
                        seen_at.push(p);
                        stops.extend([from + s - 0.011, from + s + 0.011]);
                    }
                }
            }
        }
        stops.sort_by(f32::total_cmp);
        stops.dedup_by(|a, b| *a - *b < 0.008);
        let mut cut: Vec<Cut> = stops.iter().map(|&s| Cut::at(net, walls, edge, s)).collect();
        // Round the inside of a corner they draw together: none goes on past its neighbour.
        for k in 1..cut.len() {
            let (a, b) = (&cut[k - 1], &cut[k]);
            let t = b.p.sub(a.p).norm();
            let (apart, closing) = (b.p.sub(a.p).dot(t), a.n.sub(b.n).dot(t));
            if closing > 1.0e-4 && apart / closing < a.reach.max(b.reach) {
                let most = 0.98 * apart / closing;
                for c in &mut cut[k - 1..=k] {
                    if c.reach > most {
                        (c.reach, c.wide, c.house) = (most, c.wide.min(most), Some(-1));
                    }
                }
            }
        }
        for w in cut.windows(2) {
            let mid = (w[0].s + w[1].s) * 0.5;
            let Some((road, _, width)) = net.nearest(edge.place(mid)) else { continue };
            let tactile = pavement(width).1;
            let course = edge.course(mid);
            let paving = paver(road, pal);
            let bands = [
                (Surface::Slabs, light),
                (Surface::Pavers, paving),
                if tactile { (Surface::Slabs, yellow) } else { (Surface::Pavers, paving) },
                (Surface::Pavers, paving),
            ];
            // A little more here and a little less there.
            let more = |s: f32| 0.26 * (hash01(id, 620 + (s / 7.0) as u32) - 0.5);
            let depth = [w[0].wide, w[1].wide];
            let corner_of = |i: usize, x: f32, up: f32| world(w[i].p.add(w[i].n.mul(x)), up);
            let strip = |g: &mut Soup, of: Surface, colour: Rgb, x0: [f32; 2], x1: [f32; 2], v0: (f32, f32), v1: (f32, f32), up: f32| {
                if x1[0] - x0[0] < 0.01 && x1[1] - x0[1] < 0.01 {
                    return;
                }
                let uv = |v: (f32, f32), s: f32| Pen::new(of, (v.0 + more(s)).clamp(0.0, 0.9), v.1).along(course).uv();
                g.quad_uv(
                    [corner_of(0, x0[0], up), corner_of(0, x1[0], up), corner_of(1, x1[1], up), corner_of(1, x0[1], up)],
                    [0.0, 1.0, 0.0],
                    colour,
                    [uv(v0, w[0].s), uv(v1, w[0].s), uv(v1, w[1].s), uv(v0, w[1].s)],
                );
            };
            const ACROSS: [(f32, f32, f32); 5] = [(0.10, 0.84, 0.55), (0.52, 0.64, 0.80), (1.12, 0.34, 1.0), (1.42, 0.34, 1.0), (f32::MAX, 0.66, 0.55)];
            for (k, (of, colour)) in bands.into_iter().enumerate() {
                let (from, to) = (ACROSS[k], ACROSS[k + 1]);
                strip(g, of, colour, depth.map(|d| from.0.min(d)), depth.map(|d| to.0.min(d)), (from.1, from.2), (to.1, to.2), WALK);
            }
            // On from there to the house, if one is near: whatever its owner laid.
            let reach = [w[0].reach, w[1].reach];
            if w[1].s - w[0].s > 0.2 && (reach[0] > depth[0] + 0.05 || reach[1] > depth[1] + 0.05) {
                let house = w[0].house.or(w[1].house).unwrap_or(id);
                let (of, colour) = match hash01(house, 630) {
                    t if t < 0.35 => (Surface::Slabs, light.mix(grey, 0.5)),
                    t if t < 0.60 => (Surface::Pavers, grey),
                    t if t < 0.75 => (Surface::Pavers, brick.mix(grey, 0.5)),
                    _ => (Surface::Yard, pal.get("parapet").mix(grey, 0.35)),
                };
                strip(g, of, colour, depth, reach, (0.60, 0.7), (0.46, 0.8), WALK - 0.002);
            }
            // A row of stones holds it in on its far side, where it does not end at a wall.
            if w[0].house.is_none() || w[1].house.is_none() {
                g.pen(Surface::Concrete, 0.8, 0.5);
                let (p, q) = ([reach[0], reach[0] + 0.08], [reach[1], reach[1] + 0.08]);
                g.quad([corner_of(0, p[0], WALK + 0.008), corner_of(0, p[1], WALK + 0.008), corner_of(1, q[1], WALK + 0.008), corner_of(1, q[0], WALK + 0.008)], [0.0, 1.0, 0.0], grey);
                let out = w[0].n.add(w[1].n).norm();
                if seen(out) {
                    g.quad([corner_of(0, p[1], FIELD - 0.01), corner_of(1, q[1], FIELD - 0.01), corner_of(1, q[1], WALK + 0.008), corner_of(0, p[1], WALK + 0.008)], world_dir(out), grey);
                }
            }
        }
    }
    for (at, _) in &city.trees {
        let Some((_, dir, width)) = net.nearest(*at) else { continue };
        let off = net.off(*at);
        if off > 0.7 && off < pavement(width).0 - 0.5 {
            pit(g, *at, dir, WALK, pal);
        }
    }
}

/// The square of earth a tree stands in, with its stone edge.
pub(super) fn pit(g: &mut Soup, at: P2, dir: P2, up: f32, pal: &Palette) {
    let stone = pal.get("granite_paving").mix(pal.get("tile_white"), 0.13).mix(pal.get("parapet"), 0.10);
    let (side, half) = (dir.right(), 0.58);
    let corner = |u: f32, v: f32| at.add(dir.mul(u)).add(side.mul(v));
    g.pen = Pen::new(Surface::Grass, 0.88, 0.4).along(dir);
    g.flat(&square(corner, half - 0.08, half - 0.08), up + 0.004, pal.get("soil_tree_pit"));
    g.pen(Surface::Concrete, 0.7, 0.5);
    for (a, b) in [((-half, -half), (half, -half + 0.09)), ((-half, half - 0.09), (half, half)), ((-half, -half + 0.09), (-half + 0.09, half - 0.09)), ((half - 0.09, -half + 0.09), (half, half - 0.09))] {
        let ring = [corner(a.0, b.1), corner(b.0, b.1), corner(b.0, a.1), corner(a.0, a.1)];
        g.flat(&ring, up + 0.014, stone);
    }
}

/// A rectangle about the place `corner` measures from, counter-clockwise on the map when
/// its second way is the right hand of its first.
pub(super) fn square(corner: impl Fn(f32, f32) -> P2, u: f32, v: f32) -> [P2; 4] {
    [corner(-u, v), corner(u, v), corner(u, -v), corner(-u, -v)]
}

/// The pavement seen from one place on the kerb.
struct Cut {
    s: f32,
    p: P2,
    n: P2,
    /// How far the street's own paving goes, and how far any.
    wide: f32,
    reach: f32,
    /// The house it comes up against.
    house: Option<i64>,
}

impl Cut {
    fn at(net: &Network, walls: &Walls, edge: &Edge, s: f32) -> Cut {
        let (p, n) = edge.stand(s);
        let width = net.nearest(p).map_or(0.0, |r| r.2);
        let own = pavement(width).0;
        // Up to the house if it is near: the front of a shop is paved to its door.
        let wall = walls.ahead(p.add(n.mul(0.1)), n).map(|(d, id)| (d + 0.1, id)).filter(|w| w.0 < if width >= 5.5 { 9.6 } else { 3.5 });
        let mut reach = wall.map_or(own, |w| w.0 + 0.05);
        // Not into the pavement of the street behind, or round the inside of a corner
        // and out on the other side.
        let clear = |x: f32| net.plain(p.add(n.mul(x))) >= (x - 0.25).min(FAR - 0.5);
        let mut house = wall.map(|w| w.1);
        if !clear(reach) {
            let (mut lo, mut hi) = (0.0, reach);
            for _ in 0..7 {
                let mid = (lo + hi) * 0.5;
                if clear(mid) {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            (reach, house) = (lo, Some(-1));
        }
        Cut { s, p, n, wide: own.min(reach), reach, house }
    }
}

/// The kerb: stones a metre long. Some have sunk, some have lost an end, a few have gone.
fn kerb(g: &mut Soup, edge: &Edge, id: i64, pal: &Palette) {
    let stone = pal.get("bollard_stone").mix(pal.get("granite_paving"), 0.25);
    let n = edge.long().round().max(1.0) as u32;
    let step = edge.long() / n as f32;
    for k in 0..n {
        let t = |salt: u32| hash01(id * 65_536 + i64::from(k), salt);
        if t(640) < 0.018 {
            continue;
        }
        let (mut s0, mut s1) = (k as f32 * step + 0.007, (k + 1) as f32 * step - 0.007);
        let (mut h0, mut h1) = (KERB + 0.010 * (t(641) - 0.5), KERB + 0.010 * (t(642) - 0.5));
        match t(643) {
            v if v < 0.035 => h0 -= 0.018 + 0.03 * t(644),
            v if v < 0.070 => h1 -= 0.018 + 0.03 * t(644),
            v if v < 0.095 => s0 += step * (0.15 + 0.3 * t(644)),
            v if v < 0.120 => s1 -= step * (0.15 + 0.3 * t(644)),
            _ => {}
        }
        let ((p, n0), (q, n1)) = (edge.stand(s0), edge.stand(s1));
        let grey = 0.90 + 0.20 * t(645);
        let colour = Rgb { r: (stone.r * grey).min(1.0), g: (stone.g * grey).min(1.0), b: (stone.b * grey).min(1.0) };
        let at = |p: P2, n: P2, x: f32, up: f32| world(p.add(n.mul(x)), up);
        g.pen(Surface::Concrete, 0.50 + 0.35 * t(646), 0.35 + 0.6 * t(647));
        g.quad([at(p, n0, 0.014, h0), at(p, n0, 0.135, h0), at(q, n1, 0.135, h1), at(q, n1, 0.014, h1)], [0.0, 1.0, 0.0], colour);
        let out = n0.add(n1).norm().mul(-1.0);
        if seen(out) {
            g.quad([at(q, n1, 0.0, ROAD - 0.01), at(p, n0, 0.0, ROAD - 0.01), at(p, n0, 0.014, h0), at(q, n1, 0.014, h1)], world_dir(out), colour);
        }
    }
}

/// The road in the rounded corner of a junction, outside the two that meet there.
fn corner(g: &mut Soup, net: &Network, edge: &Edge, pal: &Palette) {
    let n = (edge.long() / 1.2).ceil().max(3.0) as u32;
    let step = edge.long() / n as f32;
    let bare = |s: f32| {
        let (p, n) = edge.stand(s);
        net.plain(p.sub(n.mul(0.12))) > -0.08
    };
    let tar = pal.get("asphalt");
    for k in 0..n {
        let (s0, s1) = (k as f32 * step, (k + 1) as f32 * step);
        if bare(s0) || bare(s1) {
            let ((p, a), (q, b)) = (edge.stand(s0), edge.stand(s1));
            let Some((road, ..)) = net.nearest(p.lerp(q, 0.5)) else { continue };
            let row = |x: f32| {
                let (u, v) = (p.sub(a.mul(x)), q.sub(b.mul(x)));
                // Round the end of a road it turns shorter than that.
                if v.sub(u).dot(q.sub(p)) < 0.0 { [u.lerp(v, 0.5); 2] } else { [u, v] }
            };
            // It is laid as that of the road beside it, and the snow lies on it as there.
            for x in [[-0.03, VERGE], [VERGE, 2.2]] {
                let [[u0, v0], [u1, v1]] = x.map(row);
                let snow = x.map(|x| if x < VERGE { 0.88 } else { BED });
                let uv = [snow[0], snow[0], snow[1], snow[1]].map(|snow| Pen::new(Surface::Asphalt, snow, 1.0).along(net.ways[road]).uv());
                g.quad_uv([u0, v0, v1, u1].map(|p| world(p, ROAD - 0.002)), [0.0, 1.0, 0.0], tar, uv);
            }
        }
    }
}

/// What is driven on, everything in it and on it but the snow thrown up along its edges.
pub(super) fn carriageways(g: &mut Soup, net: &Network, zebras: &[Zebra], roads: &[Road], pal: &Palette) {
    let winter = !pal.get("snow").is_none();
    let tar = pal.get("asphalt");
    let dark = Rgb { r: tar.r * 0.62, g: tar.g * 0.62, b: tar.b * 0.64 };
    let layers = layers(roads.iter().map(|r| (&r.line[..], if r.pedestrian() { 0.0 } else { r.width * 0.5 })), true);
    debug_assert!(layers.iter().all(|&l| RUT + l as f32 * 0.0006 < CRACK), "{:?} roads over one another", layers.iter().max());
    for (i, road) in roads.iter().enumerate().filter(|(_, r)| !r.pedestrian() && r.line.len() >= 2) {
        let id = 700 + i as i64;
        let rut = RUT + layers[i] as f32 * 0.0006;
        let half = road.width * 0.5;
        let up = ROAD + i as f32 * 0.0005;
        let bed = Pen::new(Surface::Asphalt, BED, 1.0).along(net.ways[i]);
        // Where others meet it there is no kerb, and no snow along it.
        let verge = VERGE.min(half * 0.5);
        let step = |p: P2| (net.others(p, i) - 2.0).clamp(1.5, FAR);
        yards::strip(g, &yards::stations(&road.line, step), &[-half, -half + verge, half - verge, half], up, |p, _| (Pen { snow: net.verge(p, verge), ..bed }, tar));
        // How much is left there of what wheels have done one behind the other.
        let tracks = |p: P2| (net.crossing(p, i) / 3.0).clamp(0.0, 1.0);
        for end in [0, road.line.len() - 1] {
            // Another goes on from it at an angle: the wedge between the two.
            let meets = |r: &Road| !r.pedestrian() && [r.line.first(), r.line.last()].into_iter().flatten().any(|e| e.dist(road.line[end]) < 1.5);
            if roads.iter().enumerate().any(|(j, r)| j != i && meets(r)) {
                let before = roads[..i].iter().filter(|r| meets(r)).count() as f32;
                g.pen = bed;
                let ring: Vec<P2> = (0..14).map(|k| k as f32 / 14.0 * std::f32::consts::TAU).map(|a| road.line[end].add(P2::new(a.cos(), a.sin()).mul(half))).collect();
                g.flat(&ring, ROAD - 0.0016 + 0.0004 * before.min(3.0), tar);
            }
        }
        let walk = Along::new(&road.line);
        patches(g, net, i, &walk, half, bed, [tar, dark], id);
        if winter {
            frost::ruts(g, &walk, half, (rut, tar), bed, &tracks, id);
        } else {
            // Rubber and oil, where the wheels and the middle of the cars go.
            let sides: &[f32] = if half < 3.1 { &[0.0] } else { &[-1.0, 1.0] };
            for side in sides {
                let line = yards::stations(&offset_by(&road.line, side * half * 0.49), step);
                let gone = |p: &P2| tracks(*p) <= 0.0;
                for part in line.chunk_by(|a, b| !(gone(a) && gone(b))).filter(|part| part.len() > 1) {
                    yards::strip(g, part, &[-1.3, 1.3], rut, |p, _| (bed, tar.mix(dark, 0.22 * tracks(p))));
                }
            }
        }
        cracks(g, net, i, &walk, half, bed, dark, id);
        iron(g, net, i, &walk, half, bed, pal, id);
        lines(g, net, zebras, roads, i, pal, id);
    }
    let white = pal.get("zebra_white");
    for z in zebras {
        let side = z.along.right();
        let n = ((z.wide - 0.7) / 0.98).floor() as i32;
        for k in 0..n {
            let across = (k as f32 - (n - 1) as f32 * 0.5) * 0.98;
            let worn = 0.45 + 0.45 * hash01(z.road as i64 * 64 + i64::from(k), 660 + z.at.x.abs() as u32);
            g.pen = Pen::new(Surface::Paint, BED, worn).along(z.along);
            let corner = |u: f32, v: f32| z.at.add(z.along.mul(u)).add(side.mul(across + v));
            g.flat(&square(corner, 1.7, 0.225), PAINT + 0.002, white);
        }
        // Where those who drive toward it have to stop: on their right.
        g.pen = Pen::new(Surface::Paint, BED, 0.6).along(z.along);
        let corner = |u: f32, v: f32| z.at.add(z.along.mul(2.9 + u)).add(side.mul(v - z.wide * 0.25));
        g.flat(&square(corner, 0.15, z.wide * 0.25 - 0.35), PAINT + 0.002, white);
    }
}

/// A road walked from end to end.
pub(super) struct Along<'a> {
    line: &'a [P2],
    at: Vec<f32>,
}

impl<'a> Along<'a> {
    pub fn new(line: &'a [P2]) -> Along<'a> {
        let mut at = vec![0.0];
        for w in line.windows(2) {
            at.push(at[at.len() - 1] + w[0].dist(w[1]));
        }
        Along { line, at }
    }

    pub fn long(&self) -> f32 {
        self.at[self.at.len() - 1]
    }

    /// How far along it its point `i` is.
    pub fn at(&self, i: usize) -> f32 {
        self.at[i]
    }

    /// The place `s` metres along it, and the way it runs there.
    pub fn place(&self, s: f32) -> (P2, P2) {
        let s = s.clamp(0.0, self.long());
        let k = self.at.partition_point(|&a| a <= s).clamp(1, self.line.len() - 1) - 1;
        let (a, b) = (self.line[k], self.line[k + 1]);
        let t = (s - self.at[k]) / (self.at[k + 1] - self.at[k]).max(1.0e-4);
        (a.lerp(b, t), b.sub(a).norm())
    }

    /// The same, the way it runs turning slowly where the road bends.
    pub fn eased(&self, s: f32) -> (P2, P2) {
        (self.place(s).0, self.place(s + 1.5).0.sub(self.place(s - 1.5).0).norm())
    }
}

/// The line `by` metres to the right of one, round its corners too.
fn offset_by(line: &[P2], by: f32) -> Vec<P2> {
    (0..line.len())
        .map(|i| {
            let (before, after) = crate::soup::bend(line, i);
            let dir = before.add(after).norm();
            line[i].add(dir.right().mul(by / dir.dot(before).max(0.5)))
        })
        .collect()
}

/// Where it was dug up for a pipe or the holes were filled: squares of newer or older
/// asphalt with a seam of tar round them.
#[allow(clippy::too_many_arguments)]
fn patches(g: &mut Soup, net: &Network, own: usize, walk: &Along, half: f32, bed: Pen, [tar, dark]: [Rgb; 2], id: i64) {
    let mut s = 6.0 + 18.0 * hash01(id, 650);
    let mut k = 0;
    while s < walk.long() - 6.0 {
        k += 1;
        let t = |salt: u32| hash01(id * 1024 + k, salt);
        let across = t(651) < 0.22;
        let (long, wide) = if across { (0.45 + 0.35 * t(652), half - 0.15) } else { (1.0 + 3.6 * t(652) * t(652), 0.45 + 0.75 * t(653)) };
        let (p, dir) = walk.place(s);
        let side = dir.right();
        let mid = p.add(side.mul(if across { 0.0 } else { (half - wide - 0.4) * (2.0 * t(654) - 1.0) }));
        s += 14.0 + 34.0 * t(655);
        let (end, _) = walk.place(s - 10.0);
        // Only where the road runs straight, and is the only one.
        let corner = |u: f32, v: f32| mid.add(dir.mul(u)).add(side.mul(v));
        if square(corner, long, wide).iter().any(|&c| net.others(c, own) < 0.3) || end.sub(p).norm().dot(dir) < 0.999 {
            continue;
        }
        let fresh = t(656) < 0.45;
        let colour = if fresh { tar.mix(dark, 0.55 + 0.3 * t(657)) } else { tar.mix(Rgb { r: 1.0, g: 1.0, b: 0.97 }, 0.05 + 0.09 * t(657)) };
        let up = PATCH + (k % 4) as f32 * 0.0004;
        g.pen = bed;
        g.flat(&square(corner, long, wide), up, colour);
        for (u, v, a, b) in [(0.0, wide, long, 0.028), (0.0, -wide, long, 0.028), (long, 0.0, 0.028, wide), (-long, 0.0, 0.028, wide)] {
            g.flat(&square(|x, y| corner(u + x, v + y), a, b), up + 0.0016, dark);
        }
    }
}

/// The frost gets into it every winter: long cracks, some run full of tar.
#[allow(clippy::too_many_arguments)]
fn cracks(g: &mut Soup, net: &Network, own: usize, walk: &Along, half: f32, bed: Pen, dark: Rgb, id: i64) {
    let mut s = 3.0 + 9.0 * hash01(id, 670);
    let mut k = 0;
    while s < walk.long() - 4.0 {
        k += 1;
        let t = |salt: u32| hash01(id * 2048 + k, salt);
        let mut line = Vec::new();
        if t(671) < 0.34 {
            // Right across.
            let (p, dir) = walk.place(s);
            let n = (half * 2.0 / 0.8) as u32;
            for j in 0..=n {
                let x = -half + half * 2.0 * j as f32 / n as f32;
                line.push(p.add(dir.right().mul(x)).add(dir.mul(0.55 * (hash01(id * 2048 + k, 680 + j) - 0.5))));
            }
        } else {
            // Along it, wandering.
            let long = 5.0 + 17.0 * t(672);
            let n = (long / 1.3).ceil() as u32;
            let mut x = (half - 0.8) * (2.0 * t(673) - 1.0);
            for j in 0..=n {
                let (p, dir) = walk.eased((s + long * j as f32 / n as f32).min(walk.long()));
                x = (x + 0.42 * (hash01(id * 2048 + k, 680 + j) - 0.5)).clamp(0.4 - half, half - 0.4);
                line.push(p.add(dir.right().mul(x)));
            }
        }
        line.dedup_by(|a, b| a.dist(*b) < 0.2);
        if line.len() > 1 && line.iter().all(|&p| net.others(p, own) > 0.1) {
            let wide = if t(674) < 0.4 { 0.075 } else { 0.034 };
            g.pen = bed;
            g.ribbon(&line, wide, CRACK, dark);
        }
        s += 7.0 + 16.0 * t(675);
    }
}

/// Cast iron, and the dark beside and under it.
fn metals(pal: &Palette) -> (Rgb, Rgb) {
    (pal.get("lamp_post").mix(pal.get("roof_port_brown"), 0.16), pal.get("car_black"))
}

/// The cover over a sewer or over the pipes of the town's heating, warm enough from
/// below to keep the snow off. `bed`: the pen of what it lies in, and its colour.
pub(super) fn cover(g: &mut Soup, at: P2, up: f32, bed: (Pen, Rgb), pal: &Palette, turn: f32) {
    use std::f32::consts::TAU;
    const SIDES: usize = 14;
    let (metal, gap) = metals(pal);
    let ring = |r: f32| -> Vec<P2> { (0..SIDES).map(|j| at.add(P2::new((j as f32 / SIDES as f32 * TAU).cos(), (j as f32 / SIDES as f32 * TAU).sin()).mul(r))).collect() };
    // Bare ground round it, then the snow again.
    let (inner, outer) = (ring(0.5), ring(1.15));
    let uv = [0.0, bed.0.snow * 0.94].map(|snow| Pen { snow, ..bed.0 }.uv());
    g.pen = bed.0;
    for j in 0..SIDES {
        let l = (j + 1) % SIDES;
        g.quad_uv([world(inner[j], up), world(outer[j], up), world(outer[l], up), world(inner[l], up)], [0.0, 1.0, 0.0], bed.1, [uv[0], uv[1], uv[1], uv[0]]);
    }
    g.pen(Surface::Yard, 0.0, 1.0);
    g.flat(&ring(0.52), up + 0.001, pal.get("parapet").mix(pal.get("asphalt"), 0.45));
    g.plain();
    g.flat(&ring(0.365), up + 0.002, gap);
    g.pen = Pen::new(Surface::Pavers, 0.0, 1.0).along(P2::new((turn * TAU).cos(), (turn * TAU).sin()));
    g.flat(&ring(0.335), up + 0.003, metal);
}

/// Manhole covers, and the gratings at the kerb.
#[allow(clippy::too_many_arguments)]
fn iron(g: &mut Soup, net: &Network, own: usize, walk: &Along, half: f32, bed: Pen, pal: &Palette, id: i64) {
    let (metal, gap) = metals(pal);
    let mut k = 0;
    let mut s = 8.0 + 20.0 * hash01(id, 690);
    while s < walk.long() - 4.0 {
        k += 1;
        let t = |salt: u32| hash01(id * 4096 + k, salt);
        let (p, dir) = walk.place(s);
        let at = p.add(dir.right().mul(half * [-0.5, 0.06, 0.5, 0.25][(t(691) * 3.99) as usize]));
        s += 24.0 + 22.0 * t(692);
        if net.others(at, own) < 0.8 {
            continue;
        }
        cover(g, at, IRON, (bed, pal.get("asphalt")), pal, t(693));
    }
    for side in [-1.0f32, 1.0] {
        let mut s = 5.0 + 16.0 * hash01(id, 700 + u32::from(side > 0.0));
        let mut k = 0;
        while s < walk.long() - 4.0 {
            k += 1;
            let (p, dir) = walk.place(s);
            let out = dir.right().mul(side);
            let at = p.add(out.mul(half - 0.27));
            s += 22.0 + 12.0 * hash01(id * 4096 + k, 703);
            if net.others(at, own) < 1.0 || net.off(p.add(out.mul(half - 0.02))) < -0.15 {
                continue;
            }
            let corner = |u: f32, v: f32| at.add(dir.mul(u)).add(dir.right().mul(v));
            g.plain();
            g.flat(&square(corner, 0.40, 0.24), IRON, gap);
            for j in 0..7 {
                let x = -0.345 + 0.115 * j as f32;
                g.flat(&square(|u, v| corner(x + u, v), 0.028, 0.21), IRON + 0.003, metal);
            }
            for v in [-0.215f32, 0.215] {
                g.flat(&square(|u, w| corner(u, v + w), 0.40, 0.024), IRON + 0.003, metal);
            }
        }
    }
}

/// The lines down a road: its middle, and no stopping along its kerbs.
fn lines(g: &mut Soup, net: &Network, zebras: &[Zebra], roads: &[Road], i: usize, pal: &Palette, id: i64) {
    let road = &roads[i];
    if road.width < 8.5 {
        return;
    }
    let yellow = pal.get("road_line_yellow");
    let draw = |g: &mut Soup, line: &[P2], wide: f32, up: f32, worn: f32, side: bool| {
        // It stops short of the crossings, and beside the kerb where that turns away.
        let mut part: Vec<P2> = Vec::new();
        let mut flush = |part: &mut Vec<P2>| {
            if part.len() > 1 {
                let dir = part[part.len() - 1].sub(part[0]).norm();
                g.pen = Pen::new(Surface::Paint, BED, worn).along(dir);
                g.ribbon(part, wide, up, yellow);
            }
            part.clear();
        };
        let walk = Along::new(line);
        let n = (walk.long() / 1.5).ceil().max(1.0) as u32;
        let mut held: Option<P2> = None;
        for k in 0..=n {
            let p = walk.place(walk.long() * k as f32 / n as f32).0;
            if (side && net.off(p) < -0.34) || zebras.iter().any(|z| z.road == i && p.sub(z.at).dot(z.along).abs() < 2.9 && p.dist(z.at) < z.wide) {
                part.extend(held.take());
                flush(&mut part);
                continue;
            }
            // On a straight only its two ends are wanted.
            match (part.last(), held) {
                (Some(a), Some(h)) if a.sub(h).norm().dot(h.sub(p).norm()) < 0.99995 => part.push(h),
                (None, _) => {
                    part.push(p);
                    held = None;
                    continue;
                }
                _ => {}
            }
            held = Some(p);
        }
        part.extend(held);
        flush(&mut part);
    };
    let worn = 0.45 + 0.35 * hash01(id, 710);
    for part in frost::between(roads, i, &road.line, true) {
        draw(g, &part, 0.15, PAINT + i as f32 * 0.00004, worn, false);
    }
    for side in [-1.0f32, 1.0] {
        for part in frost::between(roads, i, &offset_by(&road.line, side * (road.width * 0.5 - 0.16)), false) {
            draw(g, &part, 0.13, PAINT + 0.0015, 0.40 + 0.4 * hash01(id, 711 + u32::from(side > 0.0)), true);
        }
    }
}

/// The snow along the kerbs: thrown up in drifts, shovelled into piles.
pub(super) fn cleared(g: &mut Soup, heaps: &mut Soup, net: &Network, edges: &[Edge], zebras: &[Zebra], city: &City, pal: &Palette) {
    if pal.get("snow").is_none() {
        return;
    }
    // People keep the crossings open. And some roads run on into a house.
    let open = |p: P2| zebras.iter().any(|z| p.sub(z.at).dot(z.along).abs() < 2.4 && p.dist(z.at) < z.wide) || building_near(city, p, 0.8);
    for (e, edge) in edges.iter().enumerate() {
        let id = 20_000 + e as i64;
        frost::drift(g, edge, &open, pal.get("asphalt"), pal.get("granite_paving"), id);
        let n = (edge.long() / 13.0) as u32;
        for k in 0..n {
            let key = id * 1024 + i64::from(k);
            let (p, out) = edge.stand((k as f32 + hash01(key, 1)) * 13.0);
            let wide = net.nearest(p).map_or(0.0, |r| r.2);
            if hash01(key, 7) > 0.5 || wide < 6.0 || open(p) {
                continue;
            }
            let size = 0.7 + hash01(key, 2);
            let at = p.add(out.mul(0.75));
            if building_near(city, at, size * 0.7) {
                continue;
            }
            let (base, pen, colour) = under(net, at, pal);
            heaps.pen = pen;
            frost::mound(heaps, at, base - 0.03, 0.20 + 0.24 * size, size, key, colour, 0.25 + 0.55 * hash01(key, 5));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn road(width: f32, line: &[(f32, f32)]) -> Road {
        Road { name: String::new(), name_ru: String::new(), kind: "residential".into(), width, line: line.iter().map(|&(x, y)| P2::new(x, y)).collect() }
    }

    /// Two roads crossing, one ending at another, and one that another goes on from.
    fn town() -> Vec<Road> {
        vec![
            road(10.0, &[(-60.0, 0.0), (30.0, 0.0), (60.0, 4.0)]),
            road(8.0, &[(0.0, -50.0), (0.0, 50.0)]),
            road(10.0, &[(60.0, 4.0), (90.0, 8.0)]),
            road(6.0, &[(-30.0, 0.0), (-30.0, 40.0)]),
        ]
    }

    /// The corners of the roads that are cut off square: the kerb goes round them in
    /// steps of a metre, and so takes a little off.
    fn cut(net: &Network) -> Vec<P2> {
        let ends = net.stretches.iter().flat_map(|s| [(s.a, s.square[0], s), (s.b, s.square[1], s)]);
        ends.filter(|e| e.1).flat_map(|(at, _, s)| [-1.0, 1.0].map(|k| at.add(s.b.sub(s.a).norm().right().mul(k * s.half)))).collect()
    }

    #[test]
    fn the_kerb_runs_round_every_block_with_the_road_on_its_left() {
        let roads = town();
        let net = Network::new(&roads);
        let edges = net.kerbs();
        assert_eq!(edges.len(), 1, "they all hang together, and leave nothing in the middle");
        let edge = &edges[0];
        let mut s = 0.0;
        while s < edge.long() {
            let (p, out) = edge.stand(s);
            s += 0.7;
            if cut(&net).iter().any(|c| c.dist(p) < 1.2) {
                assert!(net.off(p).abs() < 0.75, "{p:?} is {} off the edge", net.off(p));
                continue;
            }
            assert!(net.off(p).abs() < 0.08, "{p:?} is {} off the edge", net.off(p));
            assert!(net.off(p.add(out.mul(0.4))) > 0.1 && net.off(p.sub(out.mul(0.4))) < -0.1, "the road is on the wrong side at {p:?}");
        }
        // Along a straight it is exactly where the road ends; a corner is rounded off.
        let nearest = |p: P2| (0..(edge.long() * 10.0) as u32).map(|k| edge.place(k as f32 * 0.1).dist(p)).fold(f32::MAX, f32::min);
        assert!(nearest(P2::new(-50.0, 5.0)) < 0.06 && nearest(P2::new(4.0, 40.0)) < 0.06);
        assert!((0.8..2.4).contains(&nearest(P2::new(4.0, 5.0))), "{}", nearest(P2::new(4.0, 5.0)));
        // Across from a road that ends there is nothing of it.
        assert!(nearest(P2::new(-30.0, -5.0)) < 0.06);
        // Where one road goes on as another there is no step.
        assert!((net.off(P2::new(60.0, 10.0)) - 1.0).abs() < 0.15, "{}", net.off(P2::new(60.0, 10.0)));
    }

    #[test]
    fn nothing_that_belongs_beside_a_road_lies_on_it() {
        let (city, pal) = crate::load_heihe().unwrap();
        let net = Network::new(&city.roads);
        let edges = net.kerbs();
        assert!(edges.len() >= 8, "{} blocks", edges.len());
        let walls = Walls::new(&city);
        let crossings = zebras(&city.roads, &net);
        assert!(crossings.len() >= 16, "{} crossings", crossings.len());
        let mut g = Soup::default();
        pavements(&mut g, &net, &edges, &walls, &city, &pal);
        let cut = cut(&net);
        for p in g.pos.iter().filter(|p| p[1] > 0.0) {
            let at = P2::new(p[0], -p[2]);
            let slack = if cut.iter().any(|c| c.dist(at) < 1.2) { 0.80 } else { 0.12 };
            assert!(net.off(at) > -slack, "the pavement runs {} m into the road at {p:?}", net.off(at));
        }
        for t in g.idx.chunks(3) {
            let [a, b, c] = [g.pos[t[0] as usize], g.pos[t[1] as usize], g.pos[t[2] as usize]];
            let up = (b[2] - a[2]) * (c[0] - a[0]) - (b[0] - a[0]) * (c[2] - a[2]);
            let n = g.nor[t[0] as usize];
            assert!(n[1] < 0.5 || up > -0.35, "paving upside down at {a:?} {b:?} {c:?}");
        }
        // The snow lies along the kerb and not across a lane.
        let (mut snow, mut heaps) = (Soup::default(), Soup::default());
        cleared(&mut snow, &mut heaps, &net, &edges, &crossings, &city, &pal);
        assert!(snow.triangles() > 5_000 && heaps.triangles() > 5_000);
        for p in &snow.pos {
            let off = net.off(P2::new(p[0], -p[2]));
            assert!(off > -1.7, "a drift lies {off} m out in the road at {p:?}");
            assert!(p[1] < 0.5 && p[1] > -0.08);
        }
        // What is in the road is in the road.
        let mut g = Soup::default();
        carriageways(&mut g, &net, &crossings, &city.roads, &pal);
        for p in &g.pos {
            assert!(p[1] < 0.0 && p[1] > FIELD, "{p:?} stands out of the road");
            assert!(net.off(P2::new(p[0], -p[2])) < 2.2, "a road runs on at {p:?}");
        }
    }

    #[test]
    fn a_crossing_is_on_one_road_only() {
        let (city, _) = crate::load_heihe().unwrap();
        let net = Network::new(&city.roads);
        for z in zebras(&city.roads, &net) {
            assert!(net.others(z.at, z.road) > 0.2, "a crossing lies in a junction at {:?}", z.at);
            assert!(net.off(z.at) < -2.0);
        }
    }
}
