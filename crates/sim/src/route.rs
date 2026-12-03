//! Finding a way on foot through the town: a grid over the playable land, with
//! the buildings solid, searched with A*, then pulled straight wherever nothing
//! stands in between. For the bots that walk errands (to the market, the water
//! point, the office) in real time, with the patrols and checkpoints live.

use crate::city::City;
use crate::forces::Forces;
use crate::geom::P2;
use crate::survival::{SimInput, WorldSim};
use crate::walk::Ground;
use std::cmp::Ordering;
use std::collections::BinaryHeap;

/// A person's radius on the map, as the walk rules use it.
const RADIUS: f32 = 0.45;

/// For the bots: print each new message on a walk, with the time (stderr).
pub static TRACE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// A metre walked in sight of a checkpoint costs this many out of it: a way
/// round by the next street is taken if it is not much more than this longer.
const IN_SIGHT_COST: f32 = 25.0;

pub struct Routes {
    x0: f32,
    y0: f32,
    cell: f32,
    w: usize,
    h: usize,
    free: Vec<bool>,
}

#[derive(Copy, Clone, PartialEq)]
struct Open {
    f: f32,
    i: usize,
}

impl Eq for Open {}

impl Ord for Open {
    fn cmp(&self, o: &Self) -> Ordering {
        o.f.total_cmp(&self.f).then_with(|| o.i.cmp(&self.i))
    }
}

impl PartialOrd for Open {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

impl Routes {
    /// The grid at `cell` metres (2 is fine for the town: streets are wider).
    pub fn new(ground: &Ground, cell: f32) -> Routes {
        let (lo, hi) = ground.extent();
        let w = ((hi.x - lo.x) / cell).ceil() as usize + 1;
        let h = ((hi.y - lo.y) / cell).ceil() as usize + 1;
        let mut free = vec![false; w * h];
        for j in 0..h {
            for i in 0..w {
                let p = P2::new(lo.x + i as f32 * cell, lo.y + j as f32 * cell);
                free[j * w + i] = ground.in_playable_land(p) && ground.free(p, RADIUS + 0.3);
            }
        }
        Routes { x0: lo.x, y0: lo.y, cell, w, h, free }
    }

    fn at(&self, i: usize) -> P2 {
        P2::new(self.x0 + (i % self.w) as f32 * self.cell, self.y0 + (i / self.w) as f32 * self.cell)
    }

    /// The free cell nearest to `p`, within a few metres.
    fn nearest_free(&self, p: P2) -> Option<usize> {
        let ci = ((p.x - self.x0) / self.cell).round() as i64;
        let cj = ((p.y - self.y0) / self.cell).round() as i64;
        let mut best: Option<(f32, usize)> = None;
        let reach = (8.0 / self.cell).ceil() as i64;
        for dj in -reach..=reach {
            for di in -reach..=reach {
                let (i, j) = (ci + di, cj + dj);
                if i < 0 || j < 0 || i >= self.w as i64 || j >= self.h as i64 {
                    continue;
                }
                let k = j as usize * self.w + i as usize;
                if self.free[k] {
                    let d = self.at(k).dist(p);
                    if best.is_none_or(|(bd, _)| d < bd) {
                        best = Some((d, k));
                    }
                }
            }
        }
        best.map(|(_, k)| k)
    }

    /// A way from `from` to `to` on foot, as a list of points (the first is
    /// `from`, the last `to`), or None if there is none.
    pub fn path(&self, ground: &Ground, from: P2, to: P2) -> Option<Vec<P2>> {
        self.path_avoiding(ground, from, to, &[], 0.0)
    }

    /// As `path`, but keeping more than `radius` from each of `spots` (the
    /// checkpoints) wherever another way is not much longer. Where there is
    /// none, or one end is in sight, the way goes through.
    pub fn path_avoiding(&self, ground: &Ground, from: P2, to: P2, spots: &[P2], radius: f32) -> Option<Vec<P2>> {
        let in_sight = |p: P2| spots.iter().any(|q| q.dist(p) < radius);
        let s = self.nearest_free(from)?;
        let g = self.nearest_free(to)?;
        let n = self.w * self.h;
        let mut cost = vec![f32::INFINITY; n];
        let mut came = vec![usize::MAX; n];
        let mut heap = BinaryHeap::new();
        let goal = self.at(g);
        cost[s] = 0.0;
        heap.push(Open { f: self.at(s).dist(goal), i: s });
        let diag = std::f32::consts::SQRT_2 * self.cell;
        while let Some(Open { i, .. }) = heap.pop() {
            if i == g {
                break;
            }
            let (ci, cj) = ((i % self.w) as i64, (i / self.w) as i64);
            for (di, dj) in [(-1, 0), (1, 0), (0, -1), (0, 1), (-1, -1), (1, -1), (-1, 1), (1, 1)] {
                let (ni, nj) = (ci + di, cj + dj);
                if ni < 0 || nj < 0 || ni >= self.w as i64 || nj >= self.h as i64 {
                    continue;
                }
                let k = nj as usize * self.w + ni as usize;
                if !self.free[k] {
                    continue;
                }
                // No cutting a corner between two solid cells.
                if di != 0 && dj != 0 {
                    let a = cj as usize * self.w + ni as usize;
                    let b = nj as usize * self.w + ci as usize;
                    if !self.free[a] || !self.free[b] {
                        continue;
                    }
                }
                let step = if di != 0 && dj != 0 { diag } else { self.cell };
                let step = if in_sight(self.at(k)) { step * IN_SIGHT_COST } else { step };
                let c = cost[i] + step;
                if c < cost[k] {
                    cost[k] = c;
                    came[k] = i;
                    heap.push(Open { f: c + self.at(k).dist(goal), i: k });
                }
            }
        }
        if !cost[g].is_finite() {
            return None;
        }
        let mut cells = vec![g];
        let mut k = g;
        while k != s {
            k = came[k];
            cells.push(k);
        }
        cells.reverse();
        let mut raw: Vec<P2> = vec![from];
        raw.extend(cells.iter().map(|&k| self.at(k)));
        raw.push(to);
        Some(pull_straight(ground, &raw, &in_sight))
    }
}

/// Drop every point you can walk past in a straight line, without cutting
/// into sight of a checkpoint the way kept out of.
fn pull_straight(ground: &Ground, pts: &[P2], in_sight: &dyn Fn(P2) -> bool) -> Vec<P2> {
    if pts.len() <= 2 {
        return pts.to_vec();
    }
    let mut out = vec![pts[0]];
    let mut a = 0;
    while a < pts.len() - 1 {
        let mut b = pts.len() - 1;
        while b > a + 1 && !clear_walk(ground, pts[a], pts[b], in_sight) {
            b -= 1;
        }
        out.push(pts[b]);
        a = b;
    }
    out
}

/// Nothing solid within a person's width of the straight line from `a` to `b`,
/// and no point of it in sight (unless an end already is).
fn clear_walk(ground: &Ground, a: P2, b: P2, in_sight: &dyn Fn(P2) -> bool) -> bool {
    let d = a.dist(b);
    let n = (d / 0.75).ceil().max(1.0) as usize;
    let ends_seen = in_sight(a) || in_sight(b);
    (0..=n).all(|k| {
        let p = a.lerp(b, k as f32 / n as f32);
        ground.free(p, RADIUS + 0.15) && ground.in_playable_land(p) && (ends_seen || !in_sight(p))
    })
}

/// Length of a path in metres.
pub fn length(path: &[P2]) -> f32 {
    path.windows(2).map(|w| w[0].dist(w[1])).sum()
}

/// How a walk ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Walked {
    Arrived,
    /// Taken away (detention), or held for filtration: you are somewhere else now.
    Taken,
    Dead,
    /// Hours ran out (`max_hours`) before you got there.
    OutOfTime,
}

/// Walk `path` in real time with the world live: the clock, the patrols, the
/// checkpoints on the way, the cold. When a patrol calls out, stand still and
/// let them search you (running gets you shot). If something holds you up for
/// a few seconds, edge on past it.
pub fn walk(sim: &mut WorldSim, city: &City, ground: &Ground, forces: &Forces, path: &[P2], max_hours: f32) -> Walked {
    walk_until(sim, city, ground, forces, path, max_hours, &|_| false).unwrap_or(Walked::Arrived)
}

/// The checkpoint whose men are watching you go by, if one is.
fn watched_by(sim: &WorldSim) -> Option<usize> {
    sim.occ.posts.iter().position(|p| p.near && !p.passed)
}

/// Walk to `to` along the streets, in real time. The way keeps out of the
/// checkpoints' sight where another street will do, as people did. When the men
/// at one have you in sight all the same, go through it (into its line) rather
/// than round it: walking round in sight of them is noted, and it adds up.
pub fn go(sim: &mut WorldSim, city: &City, ground: &Ground, forces: &Forces, routes: &Routes, to: P2, max_hours: f32) -> Walked {
    let h0 = sim.hour;
    // Out of the checkpoints' sight where another street will do.
    let sight = crate::occupation::get().num("checkpoints", "watch_m") + 4.0;
    for _ in 0..8 {
        let left = max_hours - (sim.hour - h0);
        let spots: Vec<P2> = sim.occ.posts.iter().filter(|p| !p.passed).map(|p| p.at).collect();
        let Some(path) = routes.path_avoiding(ground, sim.player_at, to, &spots, sight) else { return Walked::OutOfTime };
        match walk_until(sim, city, ground, forces, &path, left, &|s| watched_by(s).is_some()) {
            Some(w) => return w,
            None => {
                // Into the checkpoint's line, then on.
                let Some(k) = watched_by(sim) else { continue };
                let post = sim.occ.posts[k].at;
                let Some(path) = routes.path(ground, sim.player_at, post) else { return Walked::OutOfTime };
                let left = max_hours - (sim.hour - h0);
                if let Some(w) = walk_until(sim, city, ground, forces, &path, left, &|s| s.occ.posts[k].passed || !s.occ.posts[k].near) {
                    if w != Walked::Arrived {
                        return w;
                    }
                }
            }
        }
    }
    Walked::OutOfTime
}

/// As `walk`, but None as soon as `stop` holds.
fn walk_until(sim: &mut WorldSim, city: &City, ground: &Ground, forces: &Forces, path: &[P2], max_hours: f32, stop: &dyn Fn(&WorldSim) -> bool) -> Option<Walked> {
    let dt = 0.1;
    let taken0 = sim.detentions;
    let held0 = sim.occ.filtrations;
    let h0 = sim.hour;
    let mut k = 1;
    let mut best = f32::MAX;
    let mut since = 0.0;
    let trace = TRACE.load(std::sync::atomic::Ordering::Relaxed);
    let mut said = sim.subtitle_en.clone();
    while k < path.len() {
        if trace && (sim.subtitle_en != said || k == 1 && best == f32::MAX && since == 0.0) {
            said = sim.subtitle_en.clone();
            let near: Vec<String> = sim
                .squads
                .iter()
                .filter_map(|g| {
                    let d = g.men.iter().filter(|m| m.hp > 0.0).map(|m| m.at.dist(sim.player_at)).fold(f32::MAX, f32::min);
                    (d < 80.0).then(|| format!("{:?} {d:.0} m{}", g.state, if g.hostile { " hostile" } else { "" }))
                })
                .collect();
            eprintln!("    {} at ({:.0}, {:.0}), challenged {}, patrols near [{}]: {said}", crate::clock::label(sim.hour), sim.player_at.x, sim.player_at.y, sim.challenged, near.join(", "));
        }
        if sim.dead {
            return Some(Walked::Dead);
        }
        if sim.detentions != taken0 || sim.occ.filtrations != held0 {
            return Some(Walked::Taken);
        }
        if sim.hour - h0 > max_hours {
            return Some(Walked::OutOfTime);
        }
        if stop(sim) {
            return None;
        }
        let target = path[k];
        let d = sim.player_at.dist(target);
        if d < 0.9 {
            k += 1;
            best = f32::MAX;
            since = 0.0;
            continue;
        }
        let wish = if sim.challenged { P2::default() } else { target.sub(sim.player_at).norm() };
        sim.tick(city, ground, forces, &SimInput { wish_move: wish, clock_running: true, ..Default::default() }, dt);
        if d < best - 0.2 {
            best = d;
            since = 0.0;
        } else if !sim.challenged {
            since += dt;
        }
        if since > 4.0 {
            let step = target.sub(sim.player_at).norm().mul(1.5f32.min(d));
            sim.player_at = sim.player_at.add(step);
            since = 0.0;
        }
    }
    Some(if sim.dead {
        Walked::Dead
    } else if sim.detentions != taken0 || sim.occ.filtrations != held0 {
        Walked::Taken
    } else {
        Walked::Arrived
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interior::InteriorKind;
    use crate::survival::WorldSim;

    #[test]
    fn there_is_a_way_from_home_to_the_office_and_the_shelter() {
        let (city, _) = crate::load_heihe().unwrap();
        let sim = WorldSim::new(&city);
        let ground = Ground::new(&city);
        let t0 = std::time::Instant::now();
        let routes = Routes::new(&ground, 2.0);
        let home = sim.interiors.iter().find(|i| i.kind == InteriorKind::PlayerHome).unwrap();
        let start = home.front_door.outside;
        for target in [
            sim.office_door().unwrap().1,
            sim.interiors.iter().find(|i| i.kind == InteriorKind::BasementShelter).unwrap().front_door.outside,
        ] {
            let p = routes.path(&ground, start, target).expect("a way");
            let len = length(&p);
            eprintln!("{:.0} m straight, {len:.0} m on foot, {} turns", start.dist(target), p.len());
            assert!(len >= start.dist(target) - 1e-3 && len < start.dist(target) * 2.0 + 60.0, "{len}");
            for w in p.windows(2) {
                assert!(clear_walk(&ground, w[0], w[1], &|_| false) || w[0].dist(w[1]) < 4.0, "{:?} to {:?}", w[0], w[1]);
            }
        }
        assert!(t0.elapsed().as_secs_f32() < 20.0, "{:?}", t0.elapsed());
    }

    /// Metres of `path` within `r` of any of `spots`.
    fn in_sight_m(path: &[P2], spots: &[P2], r: f32) -> f32 {
        let mut m = 0.0;
        for w in path.windows(2) {
            let n = (w[0].dist(w[1]) / 0.5).ceil().max(1.0) as usize;
            for k in 0..n {
                let p = w[0].lerp(w[1], (k as f32 + 0.5) / n as f32);
                if spots.iter().any(|q| q.dist(p) < r) {
                    m += w[0].dist(w[1]) / n as f32;
                }
            }
        }
        m
    }

    #[test]
    fn the_way_to_the_market_keeps_out_of_the_checkpoints_sight() {
        let (city, _) = crate::load_heihe().unwrap();
        let sim = WorldSim::new(&city);
        let ground = Ground::new(&city);
        let routes = Routes::new(&ground, 2.0);
        let o = crate::occupation::get();
        let spots: Vec<P2> = o.pairs("checkpoints", "posts").into_iter().map(|(x, y)| P2::new(x, y)).collect();
        let r = o.num("checkpoints", "watch_m") + 4.0;
        let stall = crate::money::stall_spots(&city, &ground, 1)[0].0;
        for kind in [InteriorKind::PlayerHome, InteriorKind::BasementShelter] {
            let start = sim.interiors.iter().find(|i| i.kind == kind).unwrap().front_door.outside;
            let plain = routes.path(&ground, start, stall).expect("a way");
            let kept = routes.path_avoiding(&ground, start, stall, &spots, r).expect("a way");
            let (a, b) = (in_sight_m(&plain, &spots, r), in_sight_m(&kept, &spots, r));
            eprintln!("{kind:?}: the short way {:.0} m with {a:.0} m in sight; out of sight {:.0} m with {b:.0} m in sight", length(&plain), length(&kept));
            assert!(b <= a + 1.0, "{b} > {a}");
            // From either door there is a way to the market out of their sight.
            let ends = spots.iter().any(|q| q.dist(start) < r || q.dist(stall) < r);
            assert!(ends || b < 1.0, "{b} m in sight");
            assert!(length(&kept) < length(&plain) * 2.5 + 100.0);
            for w in kept.windows(2) {
                assert!(clear_walk(&ground, w[0], w[1], &|_| false) || w[0].dist(w[1]) < 4.0, "{:?} to {:?}", w[0], w[1]);
            }
        }
    }
}
