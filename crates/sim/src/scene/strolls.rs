//! The streets one only walks in: slabs from side to side, and before the shops along them
//! whatever the city laid there.

use super::street::{layers, pit, square, Along, Network, Walls, WALK};
use super::{nearest_on_segment, plaza, point_in_ring, world, yards, Palette, Rgb, Soup, P2, PLAZA};
use crate::city::{City, Road};
use crate::geom::{dist_to_polyline, simplify_line};
use crate::soup::bend;
use crate::surface::{Pen, Surface};

/// Those wider than this are paved from house to house, at most so far out from the slabs.
pub(super) const STROLL: f32 = 8.0;
pub(super) const COURT: f32 = 16.0;
/// Where one turns more than this (the tangent of half the angle), the slabs turn with it,
/// and a course of dark ones covers the joint.
const TURN: f32 = 0.18;

/// The paving before the shops there.
pub(super) fn court(pal: &Palette) -> Rgb {
    pal.get("pavement_brick").mix(pal.get("granite_paving"), 0.50)
}

/// The middle of such a street, in straight pieces. Each is paved up to the line halfway
/// between it and the next, so that nothing lies over anything in a bend.
struct Middle {
    line: Vec<P2>,
    /// How much it turns at each point, to the left: the tangent of half the angle.
    turn: Vec<f32>,
    /// Which way the slabs of each piece lie.
    way: Vec<P2>,
}

impl Middle {
    fn new(line: Vec<P2>) -> Middle {
        let turn: Vec<f32> = (0..line.len())
            .map(|i| {
                let (a, b) = bend(&line, i);
                (a.cross(b).atan2(a.dot(b)) * 0.5).tan().clamp(-2.0, 2.0)
            })
            .collect();
        let mut way = Vec::new();
        while way.len() + 1 < line.len() {
            let from = way.len();
            let to = (from + 1..line.len() - 1).find(|&k| turn[k].abs() > TURN).unwrap_or(line.len() - 1);
            way.resize(to, line[to].sub(line[from]).norm());
        }
        Middle { line, turn, way }
    }

    fn long(&self, k: usize) -> f32 {
        self.line[k].dist(self.line[k + 1])
    }

    /// The place `s` metres along piece `k` and `x` to the right of it.
    fn at(&self, k: usize, s: f32, x: f32) -> P2 {
        let dir = self.line[k + 1].sub(self.line[k]).norm();
        self.line[k].add(dir.mul(s)).add(dir.right().mul(x))
    }

    /// A band all along it. `across`, from left to right: how far to the right, how much
    /// snow lies there and how worn it is.
    fn band(&self, g: &mut Soup, of: Surface, across: &[(f32, f32, f32)], up: f32, colour: Rgb) {
        for (k, way) in self.way.iter().enumerate() {
            let span = |x: f32| {
                let (a, b) = (-x * self.turn[k], self.long(k) + x * self.turn[k + 1]);
                if a < b { (a, b) } else { ((a + b) * 0.5, (a + b) * 0.5) }
            };
            for w in across.windows(2) {
                let ((a0, a1), (b0, b1)) = (span(w[0].0), span(w[1].0));
                let on = |s: f32, x: f32| world(self.at(k, s, x), up);
                let uv = |c: (f32, f32, f32)| Pen::new(of, c.1, c.2).along(*way).uv();
                g.quad_uv([on(a0, w[0].0), on(b0, w[1].0), on(b1, w[1].0), on(a1, w[0].0)], [0.0, 1.0, 0.0], colour, [uv(w[0]), uv(w[1]), uv(w[1]), uv(w[0])]);
            }
        }
    }

    /// Courses of darker slabs across it: one wherever it turns, and one every dozen
    /// metres between.
    fn courses(&self, g: &mut Soup, half: f32, up: f32, colour: Rgb) {
        let walk = Along::new(&self.line);
        let mut bar = |p: P2, d: P2, half: f32| {
            g.pen = Pen::new(Surface::Slabs, 0.45, 1.0).along(d.right());
            let corner = |u: f32, v: f32| p.add(d.mul(u)).add(d.right().mul(v));
            g.flat(&square(corner, 0.15, half), up, colour);
        };
        let mut turns = Vec::new();
        for i in (0..self.line.len() - 1).filter(|&i| self.turn[i].abs() > TURN) {
            let (a, b) = bend(&self.line, i);
            bar(self.line[i], a.add(b).norm(), half * (1.0 + self.turn[i] * self.turn[i]).sqrt());
            turns.push((walk.at(i), half * self.turn[i].abs() + 1.5));
        }
        let mut s = 6.0;
        while s < walk.long() - 1.0 {
            if turns.iter().all(|&(at, room)| (s - at).abs() > room) {
                let (p, d) = walk.place(s);
                bar(p, d, half);
            }
            s += 12.0;
        }
    }

    /// How far it is from the slabs to the house on one side of them (`side`: 1 on the
    /// right), every two metres or so along it. Past a gap between two it goes on as before.
    fn reach(&self, net: &Network, walls: &Walls, half: f32, side: f32) -> Vec<f32> {
        let walk = Along::new(&self.line);
        let n = (walk.long() / 2.0).ceil().max(1.0) as usize;
        let from = |k: usize| {
            let (p, d) = walk.place(walk.long() * k as f32 / n as f32);
            (p.add(d.right().mul(side * half)), d.right().mul(side))
        };
        let found: Vec<Option<f32>> = (0..=n)
            .map(|k| {
                let (p, out) = from(k);
                // On the inside of a bend that is another piece of itself.
                if dist_to_polyline(p, &self.line) < half - 0.05 {
                    return None;
                }
                let far = || walls.ahead(p.add(out.mul(8.0)), out).map(|(d, id)| (d + 8.0, id));
                walls.ahead(p, out).or_else(far).map(|w| w.0 + 0.05).filter(|&d| d < COURT)
            })
            .collect();
        // Where it goes round, what is beside its end is beside its beginning too.
        let round = self.line.len() > 3 && self.line[0].dist(self.line[self.line.len() - 1]) < 0.05;
        let next = |k: usize, way: isize| {
            (0..=n).find_map(|i| {
                let j = k as isize + way * i as isize;
                let j = if round { j.rem_euclid(n as isize) } else { j };
                found.get(usize::try_from(j).ok()?).copied().flatten().map(|d| (i as f32, d))
            })
        };
        (0..=n)
            .map(|k| {
                let wide: f32 = match (next(k, -1), next(k, 1)) {
                    (Some((i, a)), Some((j, b))) if i + j > 0.0 => a + (b - a) * i / (i + j),
                    (Some((_, a)), _) | (_, Some((_, a))) => a,
                    _ => 3.0,
                };
                // Not into a street that crosses it.
                let (p, out) = from(k);
                let free = (0..=(wide * 2.0) as u32).take_while(|&x| net.off(p.add(out.mul(x as f32 * 0.5))) > 0.5).count();
                wide.min(free as f32 * 0.5)
            })
            .collect()
    }

    /// The paving from there to the shops at either side.
    fn courts(&self, g: &mut Soup, net: &Network, walls: &Walls, half: f32, up: f32, colour: Rgb) {
        // Trodden most along the shops; under the trees the snow stays.
        const ACROSS: [(f32, f32, f32); 5] = [(0.0, 0.86, 0.35), (0.28, 0.95, 0.25), (0.60, 0.82, 0.70), (0.85, 0.62, 1.0), (1.0, 0.76, 0.6)];
        let trodden = |f: f32| {
            let k = ACROSS.iter().take(4).rposition(|a| a.0 <= f).unwrap_or(0);
            let (a, b) = (ACROSS[k], ACROSS[k + 1]);
            let t = ((f - a.0) / (b.0 - a.0)).clamp(0.0, 1.0);
            (a.1 + (b.1 - a.1) * t, a.2 + (b.2 - a.2) * t)
        };
        let walk = Along::new(&self.line);
        for side in [-1.0f32, 1.0] {
            let reach = self.reach(net, walls, half, side);
            let reach = |s: f32| {
                let x = (s / walk.long()).clamp(0.0, 1.0) * (reach.len() - 1) as f32;
                let k = (x as usize).min(reach.len() - 2);
                reach[k] + (reach[k + 1] - reach[k]) * (x - k as f32)
            };
            for (k, way) in self.way.iter().enumerate() {
                let (long, from) = (self.long(k), walk.at(k));
                // At either end: more than nothing where it turns to this side and the next
                // piece takes some of it, less where it goes on round the outside.
                let (a, b) = (-side * self.turn[k], -side * self.turn[k + 1]);
                let (ra, rb) = (reach(from), reach(from + long));
                let far = |s: f32| match s {
                    s if s < a.abs() * (half + ra) + 0.01 => ra,
                    s if long - s < b.abs() * (half + rb) + 0.01 => rb,
                    s => reach(from + s),
                };
                let n = (long / 2.0).ceil().max(1.0) as u32;
                let mut stops: Vec<f32> = (0..=n).map(|i| long * i as f32 / n as f32).collect();
                stops.extend([a * half, a * (half + ra), a.abs() * (half + ra) + 0.02, long - b * half, long - b * (half + rb), long - b.abs() * (half + rb) - 0.02]);
                stops.retain(|&s| s >= (a * (half + ra)).min(0.0) && s <= long - (b * (half + rb)).min(0.0));
                stops.sort_by(f32::total_cmp);
                stops.dedup_by(|x, y| *x - *y < 0.005);
                let cut: Vec<[(f32, f32, f32); 5]> = stops
                    .iter()
                    .map(|&s| {
                        let (mut lo, mut hi) = (half, half + far(s));
                        for (t, s) in [(a, s), (b, long - s)] {
                            if t > 0.0 {
                                hi = hi.min(s / t);
                            } else if s < 0.0 {
                                lo = lo.max(s / t.min(-1.0e-4));
                            }
                        }
                        let hi = hi.max(lo);
                        ACROSS.map(|c| {
                            let x = (half + c.0 * far(s)).clamp(lo, hi);
                            let (snow, wear) = trodden((x - half) / far(s).max(0.01));
                            (x, snow, wear)
                        })
                    })
                    .collect();
                for i in 1..cut.len() {
                    if far(stops[i - 1]).min(far(stops[i])) < 0.3 {
                        continue;
                    }
                    // Were a short piece to lie over another for all that, it is a hair higher.
                    let on = |i: usize, c: (f32, f32, f32)| world(self.at(k, stops[i], side * c.0), up + (k % 8) as f32 * 0.0004);
                    let uv = |c: (f32, f32, f32)| Pen::new(Surface::Pavers, c.1, c.2).along(*way).uv();
                    for (p, q) in cut[i - 1].windows(2).zip(cut[i].windows(2)) {
                        if p[1].0 - p[0].0 < 0.002 && q[1].0 - q[0].0 < 0.002 {
                            continue;
                        }
                        let mut ring = [on(i - 1, p[0]), on(i - 1, p[1]), on(i, q[1]), on(i, q[0])];
                        let mut of = [uv(p[0]), uv(p[1]), uv(q[1]), uv(q[0])];
                        if side < 0.0 {
                            ring.reverse();
                            of.reverse();
                        }
                        g.quad_uv(ring, [0.0, 1.0, 0.0], colour, of);
                    }
                }
            }
        }
    }
}

/// All of them: a darker course down the middle, strips for those who cannot see, trodden
/// where everybody walks. And the pits of the trees before the shops.
pub(super) fn promenades(g: &mut Soup, net: &Network, walls: &Walls, city: &City, pal: &Palette) {
    let (slab, dark, yellow) = (pal.get("granite_paving"), pal.get("granite_dark"), pal.get("tactile_yellow"));
    // A square has paving of its own.
    let squares: Vec<Vec<P2>> = city.landmarks.iter().filter(|l| l.kind == "sculpture").map(|l| plaza(l.at, PLAZA)).collect();
    let streets: Vec<(usize, &Road)> = city.roads.iter().enumerate().filter(|(_, r)| r.pedestrian() && r.line.len() >= 2).collect();
    let layers = layers(streets.iter().map(|(_, r)| (&r.line[..], r.width.max(3.0) * 0.5)), false);
    for (&(i, road), layer) in streets.iter().zip(layers) {
        let half = road.width.max(3.0) * 0.5;
        let others = |p: P2| city.roads.iter().enumerate().filter(|(j, o)| *j != i && o.line.len() >= 2).map(|(_, o)| dist_to_polyline(p, &o.line)).fold(f32::MAX, f32::min);
        let ends: Vec<P2> = [road.line[0], road.line[road.line.len() - 1]].into_iter().filter(|&p| net.off(p) > 3.0 && walls.off(p) > 4.0 && others(p) > 4.0).collect();
        // Over the pavements it crosses and their edging, and all of it over or under all of
        // another such street; none of it above plan::LAID.
        let up = WALK + 0.0095 + layer as f32 * 0.0037;
        debug_assert!(layer < 3, "{layer} streets for walking over one another");
        // Only where nothing is driven: the kerbs run on across its mouth.
        let mut parts: Vec<Vec<P2>> = vec![Vec::new()];
        for p in yards::stations(&road.line, |_| 1.0) {
            if net.off(p) < 0.5 || squares.iter().any(|ring| point_in_ring(p, ring)) {
                parts.push(Vec::new());
            } else if let Some(part) = parts.last_mut() {
                part.push(p);
            }
        }
        // One that goes round begins somewhere on the way: what is cut from it goes on there.
        if parts.len() > 1 && road.line[0].dist(road.line[road.line.len() - 1]) < 0.5 && !parts[0].is_empty() {
            let first = std::mem::take(&mut parts[0]);
            if let Some(last) = parts.last_mut() {
                let seam = usize::from(!last.is_empty());
                last.extend_from_slice(&first[seam..]);
            }
        }
        for part in parts.iter().filter(|p| p.len() > 2) {
            const ACROSS: [(f32, f32, f32); 5] = [(-1.0, 0.86, 0.35), (-0.62, 0.50, 0.9), (0.0, 0.34, 1.0), (0.62, 0.50, 0.9), (1.0, 0.86, 0.35)];
            if half <= 4.0 {
                // One that leads nowhere is lost under the snow towards its end.
                let line = simplify_line(part, 0.02);
                let pen = Pen::new(Surface::Pavers, 0.4, 1.0).along(line[line.len() - 1].sub(line[0]).norm());
                let brick = pal.get("promenade_paving_red").mix(slab, 0.2);
                yards::strip(g, &yards::stations(&line, |_| 4.0), &ACROSS.map(|c| c.0 * half), up, |p, x| {
                    let (_, snow, wear) = ACROSS[((x / half + 1.0) * 2.0).round() as usize];
                    let open = ends.iter().map(|e| ((e.dist(p) - 0.5) / 9.0).clamp(0.0, 1.0)).fold(1.0f32, f32::min);
                    (Pen { snow: 1.0 - (1.0 - snow) * open, wear: wear * open, ..pen }, brick)
                });
                continue;
            }
            // Its smallest crooks would not leave room on the inside of a bend beside them.
            let middle = Middle::new(simplify_line(part, 0.25));
            middle.band(g, Surface::Slabs, &ACROSS.map(|(x, snow, wear)| (x * half, snow, wear)), up, slab);
            if road.width > STROLL {
                // Under the slabs of every one of these streets, and the pits of the trees.
                middle.courts(g, net, walls, half, WALK + 0.0056, court(pal));
            }
            middle.band(g, Surface::Slabs, &[(-0.8, 0.38, 1.0), (0.8, 0.38, 1.0)], up + 0.002, dark);
            middle.courses(g, half - 0.3, up + 0.0025, dark);
            for side in [-1.0f32, 1.0] {
                for (at, wide, colour) in [(half - 1.8, 0.15, yellow), (half - 0.14, 0.14, dark.mix(slab, 0.3))] {
                    middle.band(g, Surface::Slabs, &[(side * at - wide, 0.45, 1.0), (side * at + wide, 0.45, 1.0)], up + 0.003, colour);
                }
            }
        }
    }
    // The trees before the shops.
    for (at, _) in &city.trees {
        let here = net.strolls.iter().map(|&(a, b, half)| (at.dist(nearest_on_segment(*at, a, b)) - half, b.sub(a).norm())).min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, dir)) = here.filter(|h| (0.6..COURT).contains(&h.0) && net.off(*at) > 4.0) {
            pit(g, *at, dir, WALK + 0.0055, pal);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GREY: Rgb = Rgb { r: 0.5, g: 0.5, b: 0.5 };

    /// How much of what is drawn lies over some other part of it, and how much there is.
    fn doubled(g: &Soup, step: f32) -> (usize, usize) {
        let mut found = std::collections::HashMap::new();
        for t in g.idx.chunks_exact(3) {
            let q = [0, 1, 2].map(|k| g.pos[t[k] as usize]);
            let ring = q.map(|p| P2::new(p[0], -p[2]));
            assert!(ring[1].sub(ring[0]).cross(ring[2].sub(ring[0])) > -1.0e-3, "upside down at {ring:?}");
            let lo = ring.iter().fold(P2::new(f32::MAX, f32::MAX), |a, p| P2::new(a.x.min(p.x), a.y.min(p.y)));
            let hi = ring.iter().fold(P2::new(f32::MIN, f32::MIN), |a, p| P2::new(a.x.max(p.x), a.y.max(p.y)));
            for i in (lo.x / step).ceil() as i32..=(hi.x / step).floor() as i32 {
                for j in (lo.y / step).ceil() as i32..=(hi.y / step).floor() as i32 {
                    let p = P2::new(i as f32 * step + 0.013, j as f32 * step + 0.007);
                    if point_in_ring(p, &ring) {
                        *found.entry((i, j)).or_insert(0) += 1;
                    }
                }
            }
        }
        (found.values().filter(|&&n| n > 1).count(), found.len())
    }

    #[test]
    fn nothing_lies_over_anything_in_a_bend() {
        // Round a block, with two sharp turns close together on either hand.
        let line = [(0.0, 0.0), (60.0, 0.0), (60.0, 14.0), (80.0, 14.0), (80.0, -30.0), (20.0, -44.0), (-6.0, -20.0)].map(|(x, y)| P2::new(x, y)).to_vec();
        let middle = Middle::new(line.clone());
        assert_eq!(middle.way.len(), 6);
        let (net, walls) = (Network::new(&[]), Walls::default());
        for part in 0..3 {
            let mut g = Soup::default();
            match part {
                0 => middle.band(&mut g, Surface::Slabs, &[(-5.0, 0.5, 0.5), (0.0, 0.3, 1.0), (5.0, 0.5, 0.5)], 0.0, GREY),
                1 => middle.band(&mut g, Surface::Slabs, &[(3.05, 0.5, 0.5), (3.35, 0.5, 0.5)], 0.0, GREY),
                _ => middle.courts(&mut g, &net, &walls, 5.0, 0.0, GREY),
            }
            let (twice, all) = doubled(&g, 0.11);
            assert!(all > 1000 && twice * 500 < all, "part {part}: {twice} of {all} places are covered twice");
            // Slabs wherever one is near the middle, and the courts all along them.
            if part != 1 {
                let wide = if part == 0 { 5.0 } else { 3.0 };
                let long = Along::new(&line).long();
                let much = all as f32 * 0.11 * 0.11 / (long * wide * 2.0);
                assert!((0.9..1.15).contains(&much), "part {part}: {much} of what there should be");
            }
        }
        let mut g = Soup::default();
        middle.courses(&mut g, 4.7, 0.0, GREY);
        assert!(g.triangles() >= 2 * 5 + 2 * 8);
    }
}
