//! What is left of a house that is cut away because you stand in it or behind it: its
//! ground floor, the walls cut off a hand above it, the stairs behind each of its doors.
//! The game draws it when a house first goes (cut_away): most of them never do.
//!
//! The rooms one can enter are drawn over it by crate::interior. Where they are the walls
//! stay below their floor, and the walls between the flats go on in line with theirs.

use super::*;
use crate::geom::spans_inside;
use crate::interior::{Interior, InteriorKind};

/// How high things are: the bare floor, what is laid on it, a wall that a room is drawn
/// over, a wall cut off. The floor of a room is at 0.08, and nothing of the street comes
/// up higher than what is laid.
const FLOOR: f32 = 0.067;
const LAID: f32 = 0.070;
const UNDER: f32 = 0.076;
const STUMP: f32 = 0.22;
/// How thick the walls are: round it, between two flats, within one.
const OUTER: f32 = 0.49;
const PARTY: f32 = 0.26;
const INNER: f32 = 0.14;
/// How far apart people build them: between two flats, and from the front to the back.
const BAY: f32 = 6.4;
const ROW: f32 = 6.2;
/// How wide a staircase is and how far back it goes.
const STAIRS: (f32, f32) = (2.7, 5.2);

type Span = (f32, f32);

/// A part of it where the walls are cut down further: a room one can enter, or, without
/// any of them, a staircase.
struct Part {
    at: P2,
    /// Along its front, and back from there.
    u: P2,
    v: P2,
    half: f32,
    deep: f32,
    up: f32,
}

struct Plan<'a> {
    g: Soup,
    ring: &'a [P2],
    /// The inner faces of the walls round it.
    inner: Vec<P2>,
    parts: Vec<Part>,
    wall: (Surface, Rgb),
}

/// The ring `by` metres within another.
fn inset(ring: &[P2], by: f32) -> Vec<P2> {
    let n = ring.len();
    (0..n)
        .map(|i| {
            let (a, b, c) = (ring[(i + n - 1) % n], ring[i], ring[(i + 1) % n]);
            let (p, q) = (a.sub(b).norm().right(), b.sub(c).norm().right());
            b.add(p.add(q).mul(by / (1.0 + p.dot(q)).max(0.3)))
        })
        .collect()
}

impl Plan<'_> {
    /// How high the stump of a wall along a line is from where to where: none of it at
    /// `gaps`, as low as they want it in the parts it goes through or along.
    fn runs(&self, a: P2, b: P2, thick: f32, gaps: &[Span], round: bool) -> Vec<(Span, f32)> {
        let len = a.dist(b);
        let by = (thick * 0.5 + 0.03).max(0.2);
        let mut low: Vec<(Span, f32)> = gaps.iter().map(|g| (*g, 0.0)).collect();
        for r in self.parts.iter().filter(|r| !round || r.up > 0.0) {
            let local = |p: P2| (p.sub(r.at).dot(r.u), p.sub(r.at).dot(r.v));
            let (p, q) = (local(a), local(b));
            let (mut from, mut to) = (0.0f32, 1.0f32);
            for (p, q, lo, hi) in [(p.0, q.0, -r.half - by, r.half + by), (p.1, q.1, -0.5, r.deep + by)] {
                if (q - p).abs() < 1.0e-4 {
                    if p < lo || p > hi {
                        to = -1.0;
                    }
                    continue;
                }
                let (s, t) = ((lo - p) / (q - p), (hi - p) / (q - p));
                from = from.max(s.min(t));
                to = to.min(s.max(t));
            }
            if to > from {
                // No stub between a room and the corner of the house.
                let (from, to) = (from * len, to * len);
                low.push(((if from < 0.6 { 0.0 } else { from }, if to > len - 0.6 { len } else { to }), r.up));
            }
        }
        let mut at = vec![0.0, len];
        at.extend(low.iter().flat_map(|(s, _)| [s.0, s.1]).filter(|s| *s > 0.0 && *s < len));
        at.sort_by(f32::total_cmp);
        let mut out: Vec<(Span, f32)> = Vec::new();
        for w in at.windows(2) {
            let mid = (w[0] + w[1]) * 0.5;
            let up = low.iter().filter(|(s, _)| mid > s.0 && mid < s.1).map(|l| l.1).fold(STUMP, f32::min);
            // What is alike goes in one piece.
            match out.last_mut() {
                Some((s, h)) if *h == up => s.1 = w[1],
                _ => out.push(((w[0], w[1]), up)),
            }
        }
        out.retain(|(s, up)| *up > FLOOR && s.1 - s.0 >= 0.04);
        out
    }

    /// Where the way from `a` to `b` is between the walls round the house.
    fn inside(&self, a: P2, b: P2) -> Vec<Span> {
        let len = a.dist(b);
        let whole = spans_inside(a, b, self.ring);
        let mut out = Vec::new();
        for s in spans_inside(a, b, &self.inner) {
            for t in &whole {
                let both = (s.0.max(t.0) * len, s.1.min(t.1) * len);
                if both.1 > both.0 {
                    out.push(both);
                }
            }
        }
        out
    }

    /// Those pieces of a wall along its middle of which both faces are in the house.
    fn pieces(&mut self, a: P2, b: P2, thick: f32, runs: &[(Span, f32)]) {
        let dir = b.sub(a).norm();
        let [left, right] = [0.5, -0.5].map(|k: f32| {
            let off = dir.right().mul(k * thick);
            self.inside(a.add(off), b.add(off))
        });
        for (s, up) in runs {
            for x in &left {
                for y in &right {
                    let (from, to) = (s.0.max(x.0).max(y.0), s.1.min(x.1).min(y.1));
                    if to - from >= 0.04 {
                        self.stump(&oblong(a.add(dir.mul((from + to) * 0.5)), dir, to - from, thick), *up, self.wall);
                    }
                }
            }
        }
    }

    /// A wall between two rooms.
    fn wall(&mut self, a: P2, b: P2, thick: f32, gaps: &[Span]) {
        if a.dist(b) > 0.2 {
            let runs = self.runs(a, b, thick, gaps, false);
            self.pieces(a, b, thick, &runs);
        }
    }

    /// A wall round it, along its face. `meet`: how much later its inner face begins and
    /// how much sooner it ends, to meet those of the walls next to it.
    fn side(&mut self, a: P2, b: P2, meet: (f32, f32), gaps: &[Span]) {
        let (dir, len) = (b.sub(a).norm(), a.dist(b));
        let inward = dir.right().mul(-1.0);
        let on = |s: f32, d: f32| a.add(dir.mul(s)).add(inward.mul(d));
        for (s, up) in self.runs(on(0.0, OUTER * 0.5), on(len, OUTER * 0.5), OUTER, gaps, true) {
            // Thinner where there is less than that of the house behind it.
            for part in [1.0, 0.5, 0.25, 0.1] {
                let meet = (meet.0 * part, meet.1 * part);
                let from = if s.0 <= 0.0 { meet.0 } else { s.0.max(meet.0) };
                let to = if s.1 >= len { len - meet.1 } else { s.1.min(len - meet.1) };
                let (to, deep) = (to.max(from), OUTER * part);
                if [from, (from + to) * 0.5, to].iter().all(|s| point_in_ring(on(*s, deep - 0.02), self.ring)) {
                    self.stump(&[on(s.0, 0.0), on(s.1, 0.0), on(to, deep), on(from, deep)], up, self.wall);
                    break;
                }
            }
        }
    }

    /// Something standing on the floor, as much of it as one sees. Its first side is along it.
    fn stump(&mut self, ring: &[P2; 4], up: f32, (surface, colour): (Surface, Rgb)) {
        self.g.pen = Pen::new(surface, 0.0, 0.4);
        for k in 0..4 {
            let (p, q) = (ring[k], ring[(k + 1) % 4]);
            let out = q.sub(p).norm().right();
            if facade::seen(out) {
                self.g.quad([world(p, FLOOR), world(q, FLOOR), world(q, up), world(p, up)], world_dir(out), colour);
            }
        }
        self.g.pen = self.g.pen.along(ring[1].sub(ring[0]));
        self.g.flat(ring, up, colour);
    }
}

/// `long` metres of it along `dir`, `deep` across.
fn oblong(at: P2, dir: P2, long: f32, deep: f32) -> [P2; 4] {
    let side = dir.right();
    [(-0.5, 0.5), (0.5, 0.5), (0.5, -0.5), (-0.5, -0.5)].map(|(u, v): (f32, f32)| at.add(dir.mul(u * long)).add(side.mul(v * deep)))
}

/// `doors`: where one comes out of the house, and which way (facade::Built::doors).
pub fn plan(ring: &[P2], doors: &[(P2, P2)], rooms: &[&Interior], seed: i64, pal: &Palette) -> Soup {
    let n = ring.len();
    if n < 3 {
        return Soup::default();
    }
    let rooms: Vec<&Interior> = rooms.iter().copied().filter(|r| r.kind != InteriorKind::BasementShelter).collect();
    let t = |k: u32| hash01(seed, 9100 + k);
    // Darker than in the rooms one can enter: nobody has a light on here.
    let grey = pal.get("asphalt");
    let [boards, red, cream, render, dust] = ["bench_wood", "brick_red", "tile_cream", "parapet", "soil_dust"].map(|name| pal.get(name));
    let screed = dust.mix(render, 0.35).mix(grey, 0.40);
    let mut p = Plan {
        g: Soup::default(),
        ring,
        inner: inset(ring, OUTER),
        parts: rooms.iter().map(|r| Part { at: r.origin, u: r.u, v: r.v, half: r.half_w, deep: r.depth, up: UNDER }).collect(),
        wall: if t(0) < 0.7 { (Surface::Brick, red.mix(render, 0.42).mix(grey, 0.14)) } else { (Surface::Concrete, render.mix(grey, 0.35)) },
    };
    p.g.pen = Pen::new(Surface::Concrete, 0.0, 0.7);
    p.g.flat(ring, FLOOR, screed);

    // The stairs behind the doors from which one goes up.
    let enters = |at: P2| rooms.iter().any(|r| r.front_door.outside.dist(at) < 1.6 || r.contains(at));
    let fits = |q: P2| point_in_ring(q, ring) && !rooms.iter().any(|r| r.contains(q));
    let half = STAIRS.0 * 0.5;
    for (at, out) in doors.iter().filter(|d| !enters(d.0)) {
        let (inward, side) = (out.mul(-1.0), out.right());
        let on = |s: f32, d: f32| at.add(side.mul(s)).add(inward.mul(d));
        if [-half, 0.0, half].iter().all(|s| fits(on(*s, 0.8)) && fits(on(*s, STAIRS.1))) && p.parts.iter().all(|q| q.up > 0.0 || q.at.dist(*at) > STAIRS.0) {
            p.parts.push(Part { at: *at, u: side, v: inward, half, deep: STAIRS.1, up: 0.0 });
        }
    }

    // Along it and across it.
    let edge = |i: usize| (ring[i % n], ring[(i + 1) % n]);
    let longest = (0..n).map(edge).max_by(|a, b| a.0.dist(a.1).total_cmp(&b.0.dist(b.1))).unwrap();
    let u = longest.1.sub(longest.0).norm();
    let w = u.right();
    let mid = ring.iter().fold(P2::default(), |s, q| s.add(*q)).mul(1.0 / n as f32);
    let of = |q: P2| (q.sub(mid).dot(u), q.sub(mid).dot(w));
    let to = |x: f32, y: f32| mid.add(u.mul(x)).add(w.mul(y));
    let reach = ring.iter().map(|q| of(*q)).fold([f32::MAX, f32::MIN, f32::MAX, f32::MIN], |b, q| [b[0].min(q.0), b[1].max(q.0), b[2].min(q.1), b[3].max(q.1)]);

    // The walls between the flats: in line with those of the rooms one can enter and of
    // the stairs, and between them as far apart as people build them.
    let mut lines = vec![reach[0], reach[1]];
    for r in p.parts.iter().filter(|r| r.u.dot(u).abs() > 0.98) {
        let x = of(r.at).0;
        for side in [x - r.half, x + r.half] {
            if lines.iter().all(|l| (l - side).abs() > 1.2) {
                lines.push(side);
            }
        }
    }
    lines.sort_by(f32::total_cmp);
    let mut bays = Vec::new();
    for s in lines.windows(2) {
        let many = ((s[1] - s[0]) / BAY).round().max(1.0);
        for k in 0..many as u32 {
            let at = |k: u32| s[0] + (s[1] - s[0]) * k as f32 / many;
            bays.push((at(k), at(k + 1)));
        }
    }

    // What is on the floors: tiles, cement, planks, planks painted red. All of it is worn
    // and dusty, so that none stands out much from the next, and mostly it is the same all
    // through a flat and in the one beside it.
    let worn = render.mix(dust, 0.45);
    let floors = [
        (Surface::Slabs, cream.mix(worn, 0.55), 0.36),
        (Surface::Concrete, worn, 0.26),
        (Surface::Wood, boards.mix(worn, 0.55), 0.22),
        (Surface::Wood, boards.mix(red, 0.35).mix(worn, 0.50), 0.22),
    ]
    .map(|(surface, colour, dark)| (surface, colour.mix(grey, dark)));
    let any = |x: f32| floors[[0, 0, 1, 1, 1, 2, 2, 2, 3][(x * 8.99) as usize]];
    let usual = any(hash01(seed, 8999));
    let frame = Frame { mid, u, w, deep: (reach[2] - 1.0, reach[3] + 1.0) };
    for (k, bay) in (0u32..).zip(&bays) {
        let (wide, last) = (bay.1 - bay.0, bays.len() as u32 - 1);
        let t = |m: u32| t(1 + k * 97 + m);
        let from_to = (bay.0 + if k > 0 { PARTY * 0.5 } else { 0.0 }, bay.1 - if k < last { PARTY * 0.5 } else { 0.0 });
        let spans = frame.across(&p, (bay.0 + bay.1) * 0.5);
        let own = if hash01(seed, 8600 + k) < 0.45 { usual } else { any(hash01(seed, 8700 + k)) };
        for (j, s) in spans.iter().enumerate() {
            // The rooms one behind the other, the first and the last as far as there is
            // any house.
            let rows = ((s.1 - s.0) / ROW).round().max(1.0) as u32;
            let ends = (
                if j > 0 { (spans[j - 1].1 + s.0) * 0.5 } else { frame.deep.0 },
                spans.get(j + 1).map_or(frame.deep.1, |next| (s.1 + next.0) * 0.5),
            );
            let line = |m: u32| match m {
                0 => ends.0,
                m if m == rows => ends.1,
                m => s.0 + (s.1 - s.0) * m as f32 / rows as f32 + 0.9 * (hash01(seed, 9000 + m) - 0.5),
            };
            for m in 0..rows {
                let t = |i: u32| t(j as u32 * 41 + m * 7 + i);
                let y = (line(m), line(m + 1));
                let (surface, colour) = if t(1) < 0.75 { own } else { any(t(6)) };
                p.g.pen = Pen::new(surface, 0.0, 0.55).along(if t(2) < 0.5 { u } else { w });
                frame.floor(&mut p, *bay, y, colour);
                if m > 0 {
                    let gap = (0.15 + 0.6 * t(3)) * (wide - 0.9);
                    p.wall(to(from_to.0, y.0), to(from_to.1, y.0), PARTY, &[(gap, gap + 0.9)]);
                }
                // Two rooms side by side, a door from one to the other.
                if wide > 5.0 {
                    let x = bay.0 + wide * (0.40 + 0.20 * t(4));
                    let seen = (y.0.max(s.0) + PARTY * 0.5, y.1.min(s.1) - PARTY * 0.5);
                    let gap = (0.25 + 0.4 * t(5)) * (seen.1 - seen.0 - 0.9);
                    if seen.1 - seen.0 > 2.2 {
                        p.wall(to(x, seen.0), to(x, seen.1), INNER, &[(gap, gap + 0.9)]);
                    }
                }
            }
        }
        if k > 0 {
            p.wall(to(bay.0, frame.deep.0), to(bay.0, frame.deep.1), PARTY, &[]);
        }
    }

    for k in 0..p.parts.len() {
        let Part { at, u: side, v: inward, up, .. } = p.parts[k];
        if up > 0.0 {
            continue;
        }
        let on = |s: f32, d: f32| at.add(side.mul(s)).add(inward.mul(d));
        p.g.pen = Pen::new(Surface::Concrete, 0.0, 0.7);
        p.g.flat(&[on(-half, OUTER), on(-half, STAIRS.1), on(half, STAIRS.1), on(half, OUTER)], LAID + 0.003, screed);
        for s in [-half, half] {
            p.pieces(on(s, 0.0), on(s, STAIRS.1), PARTY, &[((0.0, STAIRS.1), STUMP)]);
        }
        let back = half - PARTY * 0.5;
        p.pieces(on(-back, STAIRS.1 - PARTY * 0.5), on(back, STAIRS.1 - PARTY * 0.5), PARTY, &[((0.0, back * 2.0), STUMP)]);
        for k in 0..7 {
            p.stump(&oblong(on(half * 0.5 - 0.03, 1.55 + 0.29 * k as f32), side, half - 0.16, 0.29), FLOOR + 0.055 * (k + 1) as f32, (Surface::Concrete, render.mix(grey, 0.30)));
        }
    }

    // The walls round it, open at the doors.
    for i in 0..n {
        let (a, b) = edge(i);
        let (dir, len) = (b.sub(a).norm(), a.dist(b));
        let way = |i: usize| edge(i).1.sub(edge(i).0).norm();
        // Half the turn from one to the next, inwards or outwards.
        let turn = |u: P2, v: P2| OUTER * (u.cross(v) / (1.0 + u.dot(v)).max(0.05)).clamp(-2.0, 2.0);
        let meet = (turn(way(i + n - 1), dir), turn(dir, way(i + 1)));
        let gaps: Vec<Span> = doors
            .iter()
            .filter(|d| d.1.dot(dir.right()) > 0.95 && d.0.sub(a).dot(dir.right()).abs() < 1.2)
            .map(|d| d.0.sub(a).dot(dir))
            .filter(|x| *x > -0.5 && *x < len + 0.5)
            .map(|x| (x - 0.65, x + 0.65))
            .collect();
        p.side(a, b, meet, &gaps);
    }
    p.g.roofed(0);
    p.g
}

/// How a house lies: the middle of it, along its longest side and across it.
struct Frame {
    mid: P2,
    u: P2,
    w: P2,
    /// From before its front to behind its back.
    deep: Span,
}

impl Frame {
    fn to(&self, x: f32, y: f32) -> P2 {
        self.mid.add(self.u.mul(x)).add(self.w.mul(y))
    }

    /// Where a line across it at `x` is between its walls.
    fn across(&self, p: &Plan, x: f32) -> Vec<Span> {
        p.inside(self.to(x, self.deep.0), self.to(x, self.deep.1)).into_iter().map(|s| (self.deep.0 + s.0, self.deep.0 + s.1)).collect()
    }

    /// What is laid in a room, as far as the house goes: in one piece where its walls are
    /// straight, else in strips.
    fn floor(&self, p: &mut Plan, x: Span, y: Span, colour: Rgb) {
        let cut = |p: &Plan, x: f32| -> Vec<Span> { self.across(p, x).into_iter().map(|s| (s.0.max(y.0), s.1.min(y.1))).filter(|s| s.1 - s.0 > 0.01).collect() };
        let [a, m, b] = [x.0 + 0.004, (x.0 + x.1) * 0.5, x.1 - 0.004].map(|x| cut(p, x));
        let straight = |a: f32, m: f32, b: f32| ((a + b) * 0.5 - m).abs() < 0.05;
        if a.len() == m.len() && b.len() == m.len() && (0..m.len()).all(|k| straight(a[k].0, m[k].0, b[k].0) && straight(a[k].1, m[k].1, b[k].1)) {
            for (a, b) in a.iter().zip(&b) {
                p.g.flat(&[self.to(x.0, a.1), self.to(x.1, b.1), self.to(x.1, b.0), self.to(x.0, a.0)], LAID, colour);
            }
        } else if x.1 - x.0 > 0.6 {
            let mid = (x.0 + x.1) * 0.5;
            self.floor(p, (x.0, mid), y, colour);
            self.floor(p, (mid, x.1), y, colour);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every house that can be cut away has one, within its own walls, and nothing of it
    /// stands up through the floor of a room one can enter.
    #[test]
    fn a_plan_stays_in_its_house_and_under_its_rooms() {
        let (city, pal) = crate::load_heihe().unwrap();
        let rooms = crate::interior::build_interiors(&city);
        let nothing = Known::default();
        let (mut most, mut all) = (0, 0);
        let mut out: Vec<(f32, i64, P2, f32)> = Vec::new();
        let mut stands = Vec::new();
        for b in city.buildings.iter().filter(|b| b.bank == Bank::China) {
            let here: Vec<&Interior> = rooms.iter().filter(|r| r.building_id == b.id).collect();
            let doors = facade::build(b, dress(b, &city), &pal, &nothing).doors;
            let soup = plan(&b.footprint, &doors, &here, b.id, &pal);
            assert!(soup.triangles() > 8, "{} has no plan", b.id);
            most = most.max(soup.triangles());
            all += soup.triangles();
            let n = b.footprint.len();
            for q in &soup.pos {
                assert!((FLOOR - 0.001..0.6).contains(&q[1]), "{} at {q:?}", b.id);
                let at = P2::new(q[0], -q[2]);
                let off = (0..n).map(|i| at.dist(nearest_on_segment(at, b.footprint[i], b.footprint[(i + 1) % n]))).fold(f32::MAX, f32::min);
                // The face of the wall is at facade::SKIN.
                if off > 0.08 && !point_in_ring(at, &b.footprint) {
                    out.push((off, b.id, at, q[1]));
                }
                if q[1] > 0.079 {
                    for r in here.iter().filter(|r| r.kind != InteriorKind::BasementShelter) {
                        // Between its own walls, which are 0.26 m thick.
                        let (u, v) = r.to_local(at);
                        if u.abs() < r.half_w - 0.13 && v > 0.13 && v < r.depth - 0.13 {
                            stands.push((b.id, r.name.clone(), (u, v), q[1]));
                        }
                    }
                }
            }
            for t in soup.idx.chunks_exact(3) {
                let [a, b, c] = [0, 1, 2].map(|k| soup.pos[t[k] as usize]);
                let (u, v) = ([b[0] - a[0], b[1] - a[1], b[2] - a[2]], [c[0] - a[0], c[1] - a[1], c[2] - a[2]]);
                let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
                let s = soup.nor[t[0] as usize];
                assert!(n[0] * s[0] + n[1] * s[1] + n[2] * s[2] > -1.0e-6, "inside out at {a:?}");
            }
        }
        out.sort_by(|a, b| b.0.total_cmp(&a.0));
        assert!(out.is_empty(), "{} corners stick out, the furthest {:?}", out.len(), &out[..out.len().min(12)]);
        assert!(stands.is_empty(), "{} corners stand up in the rooms: {:?}", stands.len(), &stands[..stands.len().min(12)]);
        println!("{all} triangles in all the plans, {most} in the largest");
        assert!(most < 12_000, "{most} triangles in one");
    }

    /// Nothing of the street comes up through a plan, and nothing stands in one: what lies
    /// under a house was never seen before it could be cut away.
    #[test]
    fn the_street_stays_out_of_the_plans() {
        let (city, pal) = crate::load_heihe().unwrap();
        let walls = street::Walls::new(&city);
        let inside = |p: P2| walls.off(p) > 0.5 && city.buildings.iter().any(|b| b.bank == Bank::China && b.centroid.dist(p) < 140.0 && point_in_ring(p, &b.footprint));
        for hour in [13.0, 24.0 * 180.0] {
            let scene = build(&city, &pal.seasonal(&crate::look::Season::at(hour)));
            for (what, soup) in [("ground", &scene.ground), ("heaps", &scene.heaps), ("props", &scene.props)] {
                let mut found: Vec<(f32, P2)> = Vec::new();
                for t in soup.idx.chunks_exact(3) {
                    let q = [0, 1, 2].map(|k| soup.pos[t[k] as usize]);
                    let mid = P2::new((q[0][0] + q[1][0] + q[2][0]) / 3.0, -(q[0][2] + q[1][2] + q[2][2]) / 3.0);
                    let top = q.iter().map(|p| p[1]).fold(f32::MIN, f32::max);
                    // Wires and lamps are above it all.
                    if top > LAID && top < 2.5 && inside(mid) {
                        found.push((top, mid));
                    }
                }
                assert!(found.is_empty(), "{what}: {} triangles in houses, {:?}", found.len(), &found[..found.len().min(14)]);
            }
            for (what, all) in [
                ("trees", scene.trees.iter().map(|t| t.at).collect::<Vec<_>>()),
                ("stands", scene.stands.iter().map(|t| t.at).collect()),
                ("landmarks", scene.landmarks.iter().map(|t| t.at).collect()),
            ] {
                let found: Vec<P2> = all.into_iter().filter(|p| inside(*p)).collect();
                assert!(found.is_empty(), "{what} in houses: {found:?}");
            }
        }
    }
}
