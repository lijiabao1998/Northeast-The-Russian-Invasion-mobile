//! What the war has done to the walls that face the street (crate::walls, crate::fire),
//! cut into the drawn building: the hole a shell made or somebody knocked through, broken
//! along its bricks, with the thickness of the wall and the dark of the room behind it;
//! the window beside it, out of its frame; a flat that has burnt out. What hung there has
//! come down, and the render is off the bricks round it.
//!
//! The town is drawn once. When something happens to a wall the game draws that one
//! building again (facade::build) and cuts into it here.

mod carve;
mod dark;
mod hole;
mod window;

use super::parts::Wall;
use super::*;
use crate::surface::Pen;
use carve::{carve, strip, Frame, Volume};
use hole::{Gap, COURSE};
use window::Lost;

/// From where to where.
pub type Span = (f32, f32);

/// Where the bare bricks round a hole are drawn, in front of the face of the wall: over
/// the painted bands and the stains on it.
const BARE: f32 = 0.0195;
/// How far in front of a wall things hang.
const HANGS: f32 = 1.7;

/// What it is, and what made it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum By {
    /// A hole in the bricks that went with a bang.
    Blast,
    /// One knocked through with a hammer.
    Hand,
    /// A window of a flat that has burnt.
    Fire,
    /// A window without its glass.
    Glass,
    /// A window that is whole, with something over it.
    Cover,
    /// The door of a room one can enter, off its hinges, and whether it burnt.
    Door(bool),
    /// So many chips out of the wall, where what hit it did not go through.
    Chips(u8),
}

/// What somebody has put over it since.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Over {
    #[default]
    Nothing,
    Planks,
    /// Plastic sheeting, taped.
    Sheet,
}

/// An opening that nobody built, in a wall of the outline: from where to where along it
/// and up it, in metres from its first corner and from the ground.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Breach {
    pub wall: usize,
    pub s: Span,
    pub h: Span,
    pub by: By,
    pub over: Over,
    pub seed: i64,
}

/// A window in a wall that is seen, as drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pane {
    pub wall: usize,
    pub s: Span,
    pub h: Span,
    /// How far out of the outline its glass is.
    pub p: f32,
    pub frame: Rgb,
}

impl Pane {
    /// Whether it lies within `by` (along, up) of a stretch of the wall.
    fn near(&self, s: Span, h: Span, by: (f32, f32)) -> bool {
        self.s.0 < s.1 + by.0 && self.s.1 > s.0 - by.0 && self.h.0 < h.1 + by.1 && self.h.1 > h.0 - by.1
    }
}

/// Where on the outline `ring` of its building the stretch of a room's wall between two
/// places on the map lies, when the street is in the direction `out` of it: which wall,
/// and from where to where along it.
pub fn place(ring: &[P2], from: P2, to: P2, out: P2) -> Option<(usize, Span)> {
    let mid = from.lerp(to, 0.5);
    let mut best: Option<(f32, usize, Span)> = None;
    for i in 0..ring.len() {
        let (a, c) = (ring[i], ring[(i + 1) % ring.len()]);
        let len = a.dist(c);
        if len < 0.3 {
            continue;
        }
        let dir = c.sub(a).norm();
        if dir.right().dot(out) < 0.95 {
            continue;
        }
        let d = mid.sub(a);
        let (s, off) = (d.dot(dir), d.dot(dir.right()));
        if s < -0.2 || s > len + 0.2 || !(-1.3..=0.3).contains(&off) || best.is_some_and(|b| off.abs() >= b.0) {
            continue;
        }
        let (p, q) = (from.sub(a).dot(dir), to.sub(a).dot(dir));
        best = Some((off.abs(), i, (p.min(q).max(0.0), p.max(q).min(len))));
    }
    best.filter(|b| b.2 .1 - b.2 .0 > 0.3).map(|(_, wall, s)| (wall, s))
}

/// The windows in the walls of a building as it is drawn: those that lie along the wall.
pub fn panes(soup: &Soup, ring: &[P2]) -> Vec<Pane> {
    let n = ring.len();
    let walls: Vec<(usize, Frame, f32)> = (0..n)
        .filter_map(|i| {
            let (a, c) = (ring[i], ring[(i + 1) % n]);
            let f = Frame::new(a, c);
            (a.dist(c) >= 0.3 && seen(f.out)).then(|| (i, f, a.dist(c)))
        })
        .collect();
    let mut out = Vec::new();
    for t in soup.idx.windows(6) {
        let b = t[0] as usize;
        if t[1] as usize != b + 1 || t[2] as usize != b + 2 || t[3] as usize != b || t[4] as usize != b + 2 || t[5] as usize != b + 3 {
            continue;
        }
        let of = Pen::read(soup.uv[b]).0;
        if of != Surface::Glass as u8 && of != Surface::Lit as u8 {
            continue;
        }
        let nor = P2::new(soup.nor[b][0], -soup.nor[b][2]);
        for (i, f, len) in &walls {
            if f.out.dot(nor) < 0.999 {
                continue;
            }
            let (lo, hi) = (f.of(soup.pos[b]), f.of(soup.pos[b + 2]));
            if (-0.05..1.3).contains(&lo[2]) && lo[0] > -0.4 && hi[0] < len + 0.4 {
                let c = soup.col[b];
                out.push(Pane { wall: *i, s: (lo[0], hi[0]), h: (lo[1], hi[1]), p: lo[2], frame: Rgb { r: gamma(c[0]), g: gamma(c[1]), b: gamma(c[2]) } });
                break;
            }
        }
    }
    out
}

fn gamma(c: f32) -> f32 {
    if c <= 0.003_130_8 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

/// What is drawn beside the building itself.
#[derive(Default)]
pub struct Marks {
    /// Soot, to be laid over it: its alpha says how thick it lies.
    pub soot: Soup,
    /// The broken edges of the holes and nothing else, for while it is cut away.
    pub rims: Soup,
}

/// Cuts `breaches` into a building on the outline `ring`, and draws what there is to see
/// in them.
pub fn cut(built: &mut Built, ring: &[P2], breaches: &[Breach], known: &Known, pal: &Palette) -> Marks {
    let mut marks = Marks::default();
    if breaches.is_empty() {
        return marks;
    }
    let all = panes(&built.solid, ring);
    let mut walls: Vec<usize> = breaches.iter().map(|b| b.wall).filter(|w| *w < ring.len()).collect();
    walls.sort_unstable();
    walls.dedup();
    for i in walls {
        let Some(here) = Site::new(ring, i, &built.bulges, &all, known) else { continue };
        let f = here.f;
        let mine: Vec<Breach> = breaches.iter().filter(|b| b.wall == i).copied().collect();
        let mut gaps = here.gaps(&mine);
        let lost = here.lost(&mine, &mut gaps);

        // First everything that has gone, then what that leaves to be seen.
        for g in &gaps {
            let (s, h) = g.hole();
            let by = if g.by == By::Blast { (0.35, 0.5) } else { (0.05, 0.0) };
            strip(&mut built.solid, &f, g.face, ((s.0 - by.0, s.1 + by.0), (h.0, h.1 + by.1)));
        }
        for l in lost.iter().filter(|l| l.gone()) {
            strip(&mut built.solid, &f, l.pane.p.max(SKIN), (l.s, l.pane.h));
        }
        let holes: Vec<Volume> = gaps.iter().flat_map(|g| g.volumes(&here)).collect();
        let mut boxes = holes.clone();
        boxes.extend(lost.iter().filter(|l| l.gone()).flat_map(|l| l.volumes(&here)));
        carve(&mut built.solid, &f, &boxes);
        for b in mine.iter().filter(|b| matches!(b.by, By::Chips(_))) {
            here.chips(b, &boxes, &mut built.solid, pal);
        }

        let mut smoke = Soup::default();
        for g in &gaps {
            let mut bare = Soup::default();
            g.render_off(&mut here.wall(&mut bare), pal);
            let mut clear = g.volumes(&here);
            clear.extend(here.kept_clear(g));
            carve(&mut bare, &f, &clear);
            g.draw(&mut here.wall(&mut bare), pal);
            marks.rims.append(&bare);
            built.solid.append(&bare);
            g.behind(&here, &mut here.wall(&mut built.solid), pal);
            if g.by == By::Blast {
                g.soot(&mut here.wall(&mut smoke), pal);
            }
        }
        for l in &lost {
            l.draw(&here, &mut here.wall(&mut built.solid), pal);
            // What is left of it hangs in its frame, not in the hole.
            let mut bits = Soup::default();
            l.remains(&mut here.wall(&mut bits), pal);
            carve(&mut bits, &f, &holes);
            built.solid.append(&bits);
            l.soot(&mut here.wall(&mut smoke), pal);
        }
        // That lies on the wall, not across what is open in it.
        let mut open = holes;
        open.extend(lost.iter().filter(|l| l.gone()).map(|l| Volume::new(l.s, l.pane.h, (l.pane.p - 0.5, l.pane.p + 0.5))));
        carve(&mut smoke, &f, &open);
        marks.soot.append(&smoke);
    }
    marks
}

/// One wall with holes in it.
struct Site<'a> {
    f: Frame,
    len: f32,
    ring: &'a [P2],
    panes: Vec<Pane>,
    bulges: Vec<Bulge>,
    /// The doors of the rooms one can enter, and how far out the leaf of each hangs.
    doors: Vec<(Span, f32)>,
}

impl<'a> Site<'a> {
    /// The `i`-th wall of the outline, if it is one that is seen.
    fn new(ring: &'a [P2], i: usize, bulges: &[Bulge], panes: &[Pane], known: &Known) -> Option<Site<'a>> {
        let (a, c) = (ring[i], ring[(i + 1) % ring.len()]);
        let f = Frame::new(a, c);
        seen(f.out).then(|| Site {
            f,
            len: a.dist(c),
            ring,
            panes: panes.iter().filter(|p| p.wall == i).copied().collect(),
            bulges: bulges.iter().filter(|b| b.wall as usize == i).copied().collect(),
            doors: known.fronts.iter().filter(|d| d.wall == i).map(|d| (d.door, shops::leaf(d))).collect(),
        })
    }

    fn wall<'s>(&self, soup: &'s mut Soup) -> Wall<'s> {
        Wall { a: self.f.a, c: self.f.a.add(self.f.dir.mul(self.len)), dir: self.f.dir, out: self.f.out, len: self.len, soup }
    }

    /// The face a hole at `s` is drawn in, the wall's or that of a balcony, and between
    /// which places of that face it can be. A balcony hides the wall beside it from the
    /// camera: what goes through there is drawn in the balcony.
    fn on(&self, s: Span, h: Span) -> (f32, Span) {
        let wide = s.1 - s.0;
        let out: Vec<&Bulge> = self.bulges.iter().filter(|b| b.up.0 < h.1 - 0.1 && b.up.1 > h.0 + 0.1 && b.along.1 - b.along.0 > 0.9).collect();
        let slant = self.f.slant();
        let mut open = wide;
        let mut best: Option<(f32, &Bulge)> = None;
        for &b in &out {
            let hides = ((b.out - SKIN) * slant.abs()).min(1.2);
            let a = if slant < 0.0 { (b.along.0 - hides, b.along.1) } else { (b.along.0, b.along.1 + hides) };
            let over = a.1.min(s.1) - a.0.max(s.0);
            if over > 0.0 {
                open -= over;
                if best.is_none_or(|x| over > x.0) {
                    best = Some((over, b));
                }
            }
        }
        if let Some((_, b)) = best.filter(|_| open < 0.55 * wide) {
            let limits = (b.along.0 + 0.05, b.along.1 - 0.05);
            if (limits.0 - s.0).max(s.1 - limits.1) < 1.2 {
                return (b.out, limits);
            }
        }
        // Between the balconies, where there is most room.
        let room = |x: f32| out.iter().map(|b| (b.along.0 - x).max(x - b.along.1)).fold(f32::MAX, f32::min);
        let at = (0..=8).map(|k| s.0 + wide * (0.1 + 0.1 * k as f32)).max_by(|a, b| room(*a).total_cmp(&room(*b))).unwrap_or(s.0);
        let mut limits: Span = (0.02, self.len - 0.02);
        for b in &out {
            if b.along.1 <= at {
                limits.0 = limits.0.max(b.along.1 + 0.03);
            } else if b.along.0 >= at {
                limits.1 = limits.1.min(b.along.0 - 0.03);
            }
        }
        (SKIN, limits)
    }

    /// How deep one can look in between two places on the wall before another wall of the
    /// building is in the way.
    fn behind(&self, s: Span) -> f32 {
        let inward = self.f.out.mul(-1.0);
        let mut deep = f32::MAX;
        for x in [s.0, s.1] {
            let from = self.f.a.add(self.f.dir.mul(x)).add(inward.mul(0.05));
            for i in 0..self.ring.len() {
                let (p, q) = (self.ring[i], self.ring[(i + 1) % self.ring.len()]);
                let e = q.sub(p);
                let den = inward.cross(e);
                if den.abs() < 1.0e-6 {
                    continue;
                }
                let d = p.sub(from);
                let (t, u) = (d.cross(e) / den, d.cross(inward) / den);
                if t > 0.1 && (0.0..=1.0).contains(&u) {
                    deep = deep.min(t - 0.1);
                }
            }
        }
        deep.max(0.6)
    }

    /// The holes in the bricks, those that run into each other as one.
    fn gaps(&self, breaches: &[Breach]) -> Vec<Gap> {
        let holes: Vec<(Breach, f32, Span)> = breaches
            .iter()
            .filter(|b| matches!(b.by, By::Blast | By::Hand))
            .filter_map(|b| {
                let (face, limits) = self.on(b.s, b.h);
                let wide = (b.s.1 - b.s.0).min(limits.1 - limits.0);
                let from = b.s.0.clamp(limits.0, (limits.1 - wide).max(limits.0));
                (wide > 0.35).then_some((Breach { s: (from, from + wide), ..*b }, face, limits))
            })
            .collect();
        let mut left: Vec<usize> = (0..holes.len()).collect();
        let mut out = Vec::new();
        while let Some(first) = left.pop() {
            let mut group = vec![first];
            let mut k = 0;
            while k < group.len() {
                let (a, face, _) = holes[group[k]];
                left.retain(|&j| {
                    let (b, other, _) = holes[j];
                    let joins = (face - other).abs() < 0.05 && b.s.0 < a.s.1 + 0.30 && b.s.1 > a.s.0 - 0.30 && b.h.0 < a.h.1 && b.h.1 > a.h.0;
                    if joins {
                        group.push(j);
                    }
                    !joins
                });
                k += 1;
            }
            group.sort_unstable();
            let parts: Vec<Breach> = group.iter().map(|&j| holes[j].0).collect();
            let (_, face, limits) = holes[group[0]];
            out.push(Gap {
                by: if parts.iter().any(|b| b.by == By::Blast) { By::Blast } else { By::Hand },
                boarded: parts.iter().all(|b| b.over == Over::Planks),
                seed: parts[0].seed,
                face,
                limits,
                parts,
                windows: Vec::new(),
                up_to: None,
                posts: Vec::new(),
                lower: Vec::new(),
                from: 0,
                open: Vec::new(),
                room: (0.0, 0.0),
            });
        }
        out
    }

    /// The windows that are gone, or boarded up, and what that does to the holes by them.
    fn lost(&self, breaches: &[Breach], gaps: &mut [Gap]) -> Vec<Lost> {
        let mut out: Vec<Lost> = Vec::new();
        fn take(out: &mut Vec<Lost>, pane: &Pane, s: Span, by: By, over: Over, seed: i64) {
            if let Some(l) = out.iter_mut().find(|l| l.pane == *pane) {
                // A fire takes what a blast left.
                if by == By::Fire || l.by == By::Cover {
                    l.by = by;
                }
                if over != Over::Nothing {
                    l.over = over;
                }
                l.s = (l.s.0.min(s.0), l.s.1.max(s.1));
            } else {
                out.push(Lost { pane: *pane, s, by, over, seed, below: None, jambs: [None; 2], room: (s, pane.h.1), alone: false });
            }
        }
        for b in breaches {
            match b.by {
                By::Fire | By::Glass | By::Cover => {
                    let mid = |x: Span| (x.0 + x.1) * 0.5;
                    for p in self.panes.iter().filter(|p| b.s.0 < mid(p.s) && b.s.1 > mid(p.s) && b.h.0 < mid(p.h) && b.h.1 > mid(p.h)) {
                        take(&mut out, p, p.s, b.by, b.over, b.seed.wrapping_add((p.s.0 * 100.0) as i64));
                    }
                }
                By::Door(_) => {
                    let Some((d, back)) = self.doors.iter().find(|(d, _)| d.0 < b.s.1 && d.1 > b.s.0) else { continue };
                    let leaf = Pane { wall: b.wall, s: *d, h: (0.006, shops::DOOR_HEAD), p: *back, frame: Rgb::NONE };
                    take(&mut out, &leaf, *d, b.by, Over::Nothing, b.seed);
                }
                By::Blast | By::Hand | By::Chips(_) => {}
            }
        }
        for g in gaps.iter() {
            for part in &g.parts {
                let (reach, more) = if part.by == By::Blast { ((0.40, 0.70), 0.45) } else { ((-0.03, -0.03), 0.10) };
                for p in self.panes.iter().filter(|p| g.in_face(p) && p.near(part.s, part.h, reach)) {
                    // Of a long one, only what is by the hole.
                    let mut s = p.s;
                    if p.s.1 - p.s.0 > 2.2 {
                        let (l, r) = (part.s.0 - more, part.s.1 + more);
                        s = (if l - p.s.0 > 0.7 { l.min(p.s.1 - 0.7) } else { p.s.0 }, if p.s.1 - r > 0.7 { r.max(p.s.0 + 0.7) } else { p.s.1 });
                    }
                    take(&mut out, p, s, part.by, Over::Nothing, part.seed.wrapping_add((p.s.0 * 100.0) as i64));
                }
            }
        }
        for g in gaps.iter_mut() {
            let (s, h) = g.hole();
            let over = |l: &Lost| l.s.1.min(s.1) - l.s.0.max(s.0);
            let by: Vec<&Lost> = out.iter().filter(|l| l.gone() && g.in_face(&l.pane) && over(l) > 0.05).collect();
            // Between a shell hole and the sill over it the bricks have gone too.
            let up_to = by.iter().filter(|l| l.pane.h.0 > h.1 - COURSE && l.pane.h.0 < h.1 + 0.50 && over(l) > 0.35).map(|l| l.pane.h.0).min_by(f32::total_cmp);
            let windows = by.iter().map(|l| (l.s, l.pane.h)).collect();
            let posts = by.iter().flat_map(|l| [(l.s.0, l.pane.s.0), (l.s.1, l.pane.s.1)]).filter(|(at, of)| at != of).map(|x| x.0).collect();
            g.windows = windows;
            g.posts = posts;
            g.up_to = up_to.filter(|_| g.by == By::Blast);
            g.lay(self, &out);
            g.room = g.bounds().0;
        }
        let far = seen(self.f.dir);
        for l in out.iter_mut() {
            // One looks in at a slant: where only a part of a window has gone the room goes
            // on behind the rest of it, as far as the jamb on the side one sees.
            l.room.0 = if far { (l.pane.s.0, l.s.1) } else { (l.s.0, l.pane.s.1) };
            for g in gaps.iter_mut().filter(|g| g.in_face(&l.pane)) {
                let mut meets = false;
                for (k, c) in g.open.iter().enumerate() {
                    let (y, top) = (g.height(k), g.height(k + 1));
                    if top > l.pane.h.0 - COURSE && y < l.pane.h.0 - 0.012 && c.s.0 < l.s.1 && c.s.1 > l.s.0 {
                        l.below = Some(c.s);
                    }
                    // (What is open further up the wall, over its head, is no part of its jambs.)
                    if y > l.pane.h.0 - 0.013 && y < l.pane.h.1 - 0.012 {
                        let more = |j: &mut Option<Span>| *j = Some(j.map_or((y, top), |j| (j.0.min(y), j.1.max(top))));
                        if c.s.0 < l.s.0 + 0.004 && c.s.1 > l.s.0 {
                            more(&mut l.jambs[0]);
                            meets |= far;
                        }
                        if c.s.1 > l.s.1 - 0.004 && c.s.0 < l.s.1 {
                            more(&mut l.jambs[1]);
                            meets |= !far;
                        }
                    }
                }
                // So does that behind a hole that has taken it.
                if meets && l.gone() {
                    g.room = (g.room.0.min(l.room.0 .0), g.room.1.max(l.room.0 .1));
                }
            }
        }
        // Behind a window and a hole that runs into it further up there is one room.
        for g in gaps.iter_mut().filter(|g| !g.open.is_empty()) {
            let (s, h) = g.bounds();
            let meets = |l: &Lost| g.open.iter().any(|c| c.s.0 < l.s.1 && c.s.1 > l.s.0);
            let low = |l: &Lost| l.gone() && g.in_face(&l.pane) && l.pane.h.0 < h.0 - 0.012 && l.pane.h.1 > h.0 + 0.012 && meets(l);
            let mut by: Vec<usize> = (0..out.len()).filter(|&k| low(&out[k])).collect();
            by.sort_by(|a, b| out[*a].s.0.total_cmp(&out[*b].s.0));
            let between: Vec<f32> = by.windows(2).map(|p| (out[p[0]].s.1 + out[p[1]].s.0) * 0.5).collect();
            for (k, &l) in by.iter().enumerate() {
                let from = if k == 0 { s.0 } else { between[k - 1] };
                let to = between.get(k).copied().unwrap_or(s.1);
                let Lost { room, alone, .. } = &mut out[l];
                *room = ((room.0 .0.min(from), room.0 .1.max(to)), room.1.max(h.1));
                *alone = true;
            }
            g.lower = by.iter().map(|&l| out[l].s).collect();
        }
        out
    }

    /// What rounds and splinters have knocked out of the wall without going through it:
    /// the render broken off round a pit in the brick. `open`: where the wall is gone.
    fn chips(&self, b: &Breach, open: &[Volume], soup: &mut Soup, pal: &Palette) {
        let By::Chips(n) = b.by else { return };
        let r = |k: u32| hash01(b.seed, 8000 + k);
        for j in 0..u32::from(n) {
            let r = |k: u32| r(j * 32 + k);
            let at = (b.s.0 + (b.s.1 - b.s.0) * (0.06 + 0.88 * r(0)), b.h.0 + (b.h.1 - b.h.0) * r(1));
            let size = 0.045 + 0.050 * r(2) * r(2) + if r(3) > 0.85 { 0.05 } else { 0.0 };
            let round = |x: f32| ((at.0 - x, at.0 + x), (at.1 - x, at.1 + x));
            let (s, h) = round(size * 1.8);
            let (face, limits) = self.on(s, h);
            let glass = self.panes.iter().any(|p| p.near(s, h, (0.0, 0.0)) && (p.p - face).abs() < 0.2);
            let door = face < 0.3 && self.doors.iter().any(|d| d.0 .0 < s.1 && d.0 .1 > s.0 && h.0 < shops::DOOR_HEAD);
            let gone = open.iter().any(|v| v.lo[0] < s.1 && v.hi[0] > s.0 && v.lo[1] < h.1 && v.hi[1] > h.0);
            if glass || door || gone || s.0 < limits.0 || s.1 > limits.1 {
                continue;
            }
            let ring = |reach: f32, salt: u32, n: u32| -> Vec<(f32, f32)> {
                let way = |k: u32| (k as f32 + 0.6 * r(salt + k)) / n as f32 * std::f32::consts::TAU;
                (0..n).map(|k| (way(k), size * reach * (0.7 + 0.6 * r(salt + 10 + k)))).map(|(a, d)| (at.0 + d * a.cos(), at.1 + d * a.sin())).collect()
            };
            let p = face + BARE + 0.002 * r(4);
            let w = &mut self.wall(soup);
            w.soup.pen(Surface::Concrete, 0.0, 0.0);
            w.blot(at, &ring(1.5, 5, 8), p, pal.get("parapet").mix(pal.get("tile_white"), 0.45));
            w.soup.plain();
            w.blot(at, &ring(0.85, 6, 7), p + 0.001, pal.get("brick_red").mix(pal.get("parapet"), 0.2 + 0.4 * r(7)));
            w.blot(at, &ring(0.35, 7, 5), p + 0.002, pal.get("brick_red").mix(pal.get("wire_dark"), 0.75));
        }
    }

    /// What no brick is drawn over round a hole: the doors and windows in the same face,
    /// the corners, and from the wall the balconies, from a balcony the air beside it.
    fn kept_clear(&self, g: &Gap) -> Vec<Volume> {
        let all = (-1.0, 3.0);
        let mut out: Vec<Volume> = self.panes.iter().filter(|p| g.in_face(p)).map(|p| Volume::new(p.s, p.h, all)).collect();
        let mut ends: Span = (0.0, self.len);
        if g.face < 0.3 {
            out.extend(self.doors.iter().map(|d| Volume::new(d.0, (-1.0, shops::DOOR_HEAD), all)));
            out.extend(self.bulges.iter().map(|b| Volume::new((b.along.0 - 0.02, b.along.1 + 0.02), b.up, all)));
        } else {
            ends = (g.limits.0 - 0.05, g.limits.1 + 0.05);
        }
        out.push(Volume::new((ends.0 - 50.0, ends.0), (-1.0, 99.0), all));
        out.push(Volume::new((ends.1, ends.1 + 50.0), (-1.0, 99.0), all));
        out
    }
}

#[cfg(test)]
mod tests {
    use super::carve::bounds;
    use super::*;
    use crate::city::Bank;
    use crate::cutaway::EYE_OFFSET;
    use crate::walls::{self, Beyond, Side};

    /// The triangles of `soup` one can come upon looking in at a stretch of the wall.
    fn near(soup: &Soup, f: &Frame, s: Span, h: Span) -> Vec<u32> {
        let by = |t: &&[u32]| {
            let (lo, hi) = bounds(t.iter().map(|&i| f.of(soup.pos[i as usize])));
            lo[0] < s.1 + 13.0 && hi[0] > s.0 - 13.0 && lo[1] < h.1 + 1.0 && hi[1] > h.0 - 9.0 && lo[2] < 2.5 && hi[2] > -11.0
        };
        soup.idx.chunks_exact(3).filter(by).flatten().copied().collect()
    }

    /// The first of some triangles a line the way the camera looks meets before it has gone
    /// `far` metres: how far that is, and what it is made of.
    fn first(soup: &Soup, some: &[u32], from: [f32; 3], way: [f32; 3], far: f32) -> Option<(f32, u8)> {
        let sub = |a: [f32; 3], b: [f32; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
        let cross = |a: [f32; 3], b: [f32; 3]| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
        let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let mut best: Option<(f32, u8)> = None;
        for t in some.chunks_exact(3) {
            let [a, b, c] = [0, 1, 2].map(|k| soup.pos[t[k] as usize]);
            let (u, v) = (sub(b, a), sub(c, a));
            let n = cross(u, v);
            let den = dot(n, way);
            // Only what faces the eye is drawn.
            if den >= -1.0e-9 {
                continue;
            }
            let d = dot(n, sub(a, from)) / den;
            if !(0.0..far).contains(&d) || best.is_some_and(|x| x.0 <= d) {
                continue;
            }
            let p = [from[0] + way[0] * d, from[1] + way[1] * d, from[2] + way[2] * d];
            let (w0, w1, w2) = (dot(n, cross(sub(b, a), sub(p, a))), dot(n, cross(sub(c, b), sub(p, b))), dot(n, cross(sub(a, c), sub(p, c))));
            if w0 >= 0.0 && w1 >= 0.0 && w2 >= 0.0 {
                best = Some((d, Pen::read(soup.uv[t[0] as usize]).0));
            }
        }
        best
    }

    fn facing_out(soup: &Soup, what: &str) {
        for t in soup.idx.chunks_exact(3) {
            let [a, b, c] = [0, 1, 2].map(|k| soup.pos[t[k] as usize]);
            let (u, v) = ([b[0] - a[0], b[1] - a[1], b[2] - a[2]], [c[0] - a[0], c[1] - a[1], c[2] - a[2]]);
            let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
            let s = soup.nor[t[0] as usize];
            assert!(n[0] * s[0] + n[1] * s[1] + n[2] * s[2] >= -1.0e-6, "{what}: inside out at {a:?} {b:?} {c:?}, it says {s:?}");
        }
    }

    /// Every stretch of a wall that can be holed and that the camera sees: through the hole
    /// one looks into the building, past everything that hung before it.
    #[test]
    fn one_sees_into_every_hole() {
        let (city, pal) = crate::load_heihe().unwrap();
        let known = crate::scene::known(&city, &[]);
        let rooms = crate::interior::build_interiors(&city);
        let ground = crate::walk::Ground::new(&city);
        let beyond = walls::beyond_all(&rooms, &ground);
        let l = (EYE_OFFSET[0].powi(2) + EYE_OFFSET[1].powi(2) + EYE_OFFSET[2].powi(2)).sqrt();
        let way = EYE_OFFSET.map(|v| -v / l);
        let (mut asked, mut nowhere, mut drawn, mut balconies, mut far) = (0, 0, 0, 0, 0.0f32);
        let mut bad = Vec::new();
        let (mut looked, mut through) = (0, Vec::new());
        for b in city.buildings.iter().filter(|b| b.bank == Bank::China && known.contains_key(&b.id)) {
            let ring = &b.footprint;
            let mut breaches = Vec::new();
            for (i, room) in rooms.iter().enumerate().filter(|(_, r)| r.building_id == b.id) {
                for side in Side::ALL.into_iter().filter(|s| *s != Side::Split) {
                    for c in walls::cells(room, side) {
                        if side != Side::Front && beyond[i].at(side, c.i) != Beyond::Street {
                            continue;
                        }
                        let out = walls::outward(room, side);
                        if !seen(out) || c.i % 3 != 0 {
                            continue;
                        }
                        asked += 1;
                        let (e0, e1) = walls::cell_ends(room, &c);
                        let Some((wall, s)) = place(ring, e0, e1, out) else {
                            nowhere += 1;
                            continue;
                        };
                        let floor = c.i % room.num_floors.max(1);
                        let foot = walls::storey_base(floor) + 0.1;
                        let by = if c.i % 2 == 0 { By::Blast } else { By::Hand };
                        breaches.push(Breach { wall, s, h: (foot, foot + 1.9), by, over: Over::Nothing, seed: room.id as i64 * 31 + i64::from(c.i) });
                    }
                }
            }
            if breaches.is_empty() {
                continue;
            }
            // And the glass out of every window near the ground.
            let holes = breaches.len();
            for wall in 0..ring.len() {
                let s = (0.0, ring[wall].dist(ring[(wall + 1) % ring.len()]));
                breaches.push(Breach { wall, s, h: (0.2, 3.4), by: By::Glass, over: Over::Nothing, seed: b.id * 7 + wall as i64 });
            }
            let dress = crate::look::dress(b, &city);
            let mut built = build(b, dress, &pal, &known[&b.id]);
            let all = panes(&built.solid, ring);
            let before = built.solid.triangles();
            let Marks { soot, rims } = cut(&mut built, ring, &breaches, &known[&b.id], &pal);
            facing_out(&built.solid, "the wall");
            facing_out(&soot, "its soot");
            facing_out(&rims, "the edges of its holes");
            assert!(rims.triangles() > holes * 8, "{} triangles round {holes} holes", rims.triangles());
            assert!(soot.col.iter().all(|c| (0.0..=1.0).contains(&c[3])));
            assert!(built.solid.triangles() > before / 2, "{} of {before} triangles left of {}", built.solid.triangles(), b.id);
            for i in 0..ring.len() {
                let Some(site) = Site::new(ring, i, &built.bulges, &all, &known[&b.id]) else { continue };
                // Along some walls one hardly looks in at all.
                let grazing = site.f.slant().abs() > 4.0;
                let mine: Vec<Breach> = breaches.iter().filter(|b| b.wall == i).copied().collect();
                let mut gaps = site.gaps(&mine);
                let lost = site.lost(&mine, &mut gaps);
                let parts: usize = gaps.iter().map(|g| g.parts.len()).sum();
                assert_eq!(parts, breaches[..holes].iter().filter(|b| b.wall == i).count(), "a hole of {} is not drawn", b.id);
                // Wherever one looks in at a window that is gone there is a room, not what
                // is on the other side of the house.
                for l in lost.iter().filter(|l| l.gone()) {
                    let (s, h) = (l.s, l.pane.h);
                    let some = near(&built.solid, &site.f, s, h);
                    for (k, n) in (0..25).map(|n| (n % 5, n / 5)) {
                        let at = (s.0 + 0.03 + (s.1 - s.0 - 0.06) * k as f32 / 4.0, h.0 + 0.03 + (h.1 - h.0 - 0.06) * n as f32 / 4.0);
                        let on = world(site.f.a.add(site.f.dir.mul(at.0)).add(site.f.out.mul(l.pane.p)), at.1);
                        let start = [0, 1, 2].map(|k| on[k] - way[k] * 0.3);
                        looked += 1;
                        if first(&built.solid, &some, start, way, 12.0).is_none() {
                            through.push(format!("{at:?} of {:?} in {} ({:?}), jambs {:?}, room {:?}, slant {}", l.pane, b.id, dress.kind, l.jambs, l.room, site.f.slant()));
                        }
                    }
                }
                for g in &gaps {
                    let some = near(&built.solid, &site.f, g.bounds().0, g.bounds().1);
                    for (k, c) in g.open.iter().enumerate().filter(|(k, _)| k % 3 == 1) {
                        for share in [0.0, 0.33, 0.67, 1.0] {
                            let at = (c.s.0 + 0.02 + (c.s.1 - c.s.0 - 0.04) * share, g.height(k) + COURSE * 0.5);
                            let on = world(site.f.a.add(site.f.dir.mul(at.0)).add(site.f.out.mul(g.face)), at.1);
                            let start = [0, 1, 2].map(|k| on[k] - way[k] * 0.3);
                            looked += 1;
                            if first(&built.solid, &some, start, way, 12.0).is_none() {
                                through.push(format!("{at:?} of a hole {:?} in {} ({:?}), room {:?}, lower {:?}, slant {}", g.bounds(), b.id, dress.kind, g.room, g.lower, site.f.slant()));
                            }
                        }
                    }
                    drawn += 1;
                    balconies += usize::from(g.face > 0.3);
                    for p in &g.parts {
                        let was = mine.iter().find(|m| m.seed == p.seed).unwrap();
                        far = far.max((was.s.0 - p.s.0).abs());
                    }
                    // Through the middle of it, and to either side.
                    let (s, h) = g.hole();
                    for share in [0.35, 0.5, 0.65] {
                        let up = h.0 + (h.1 - h.0) * 0.45;
                        let at = world(site.f.a.add(site.f.dir.mul(s.0 + (s.1 - s.0) * share)).add(site.f.out.mul(g.face)), up);
                        // From a little way off: other parts of the building may stand further out.
                        let start = [0, 1, 2].map(|k| at[k] - way[k] * 0.6);
                        let hit = first(&built.solid, &some, start, way, 9.0);
                        // A balcony that stands further out than that may have been in the way.
                        let beside = g.face < 0.3 && built.bulges.iter().any(|b| b.wall as usize == i && b.up.1 > up && b.up.0 < up + 0.6 && b.along.0 < s.1 + 1.0 && b.along.1 > s.0 - 1.0);
                        let least = if grazing { 0.0 } else { 0.6 + if share == 0.5 { 0.10 } else { -0.015 } };
                        if hit.is_none_or(|(d, _)| d < least) && !beside {
                            let q = hit.map(|(d, _)| site.f.of([0, 1, 2].map(|k| start[k] + way[k] * d)));
                            bad.push(format!("{:?} in {} ({:?}) at {share}: {hit:?} at {q:?}, face {}, windows {:?}, within {:?}", g.hole(), b.id, dress.kind, g.face, g.windows, g.limits));
                        }
                    }
                }
            }
        }
        println!("{asked} places, {nowhere} in no wall; {drawn} holes drawn, {balconies} of them in balconies, at most {far:.2} m off; {} looks blocked", bad.len());
        println!("{looked} looks in at windows and holes, {} of them right through the house", through.len());
        assert!(through.is_empty(), "{} looks right through a house:\n{}", through.len(), through.iter().take(20).cloned().collect::<Vec<_>>().join("\n"));
        assert!(looked > 5000, "only {looked} looks in");
        assert!(bad.is_empty(), "{} looks blocked:\n{}", bad.len(), bad.iter().take(20).cloned().collect::<Vec<_>>().join("\n"));
        assert!(drawn > 60 && balconies > 5, "{drawn} holes, {balconies} in balconies");
        assert!(nowhere * 20 < asked, "{nowhere} of {asked} are in no wall of their building");
        assert!(far < 1.21, "a hole is drawn {far} m from where it is");
    }

    /// Two holes side by side are one, the window over a shell hole goes with it, and a
    /// burnt window is open too; far from them the building is as it was.
    #[test]
    fn the_rest_of_the_building_stays() {
        let (city, pal) = crate::load_heihe().unwrap();
        let nothing = Known::default();
        let mut windows = 0;
        for b in city.buildings.iter().filter(|b| b.bank == Bank::China && b.height > 12.0).take(60) {
            let ring = &b.footprint;
            let dress = crate::look::dress(b, &city);
            let whole = build(b, dress, &pal, &nothing);
            let all = panes(&whole.solid, ring);
            // A window in the wall itself, away from balconies.
            let free = |p: &&Pane| {
                let off = |g: &Bulge| g.wall as usize != p.wall || g.along.0 > p.s.1 + 2.0 || g.along.1 < p.s.0 - 2.0;
                p.p < 0.1 && p.h.0 > 6.0 && (1.0..2.0).contains(&(p.s.1 - p.s.0)) && p.s.0 > 1.5 && whole.bulges.iter().all(off)
            };
            let Some(p) = all.iter().find(free) else { continue };
            windows += 1;
            let hole = |s: Span, by: By, h: Span| Breach { wall: p.wall, s, h, by, over: Over::Nothing, seed: b.id };
            let under = (p.h.0 - 0.85, p.h.0 - 0.10);
            let mut built = build(b, dress, &pal, &nothing);
            let Marks { soot, rims } = cut(&mut built, ring, &[hole((p.s.0, p.s.0 + 0.6), By::Blast, under), hole((p.s.0 + 0.6, p.s.0 + 1.2), By::Blast, under)], &nothing, &pal);
            assert!(soot.triangles() > 20 && rims.triangles() > 20);
            let left = panes(&built.solid, ring);
            assert!(!left.contains(p), "the window over it is still there: {p:?} of {}", b.id);
            assert!(left.len() + 8 > all.len(), "{} of {} windows left", left.len(), all.len());
            facing_out(&built.solid, "under a window");
            // Nothing further off than the window's own neighbours was touched.
            let f = Frame::new(ring[p.wall], ring[(p.wall + 1) % ring.len()]);
            let far = |s: &Soup| {
                let off = |t: &&[u32]| {
                    let (lo, hi) = bounds(t.iter().map(|&i| f.of(s.pos[i as usize])));
                    lo[0] > p.s.1 + 4.5 || hi[0] < p.s.0 - 4.5 || lo[1] > p.h.1 + 2.0 || hi[1] < p.h.0 - 3.0
                };
                s.idx.chunks_exact(3).filter(off).count()
            };
            let (was, is) = (far(&whole.solid), far(&built.solid));
            // (What ran on from here may have been cut in two.)
            assert!((was..was + 30).contains(&is), "{was} pieces elsewhere on the wall, then {is}");

            // One that breaks into the side of it halfway up leaves no ledge in it.
            let foot = p.h.0 + 0.6;
            let mut built = build(b, dress, &pal, &nothing);
            cut(&mut built, ring, &[hole((p.s.0 - 0.9, p.s.0 + 0.3), By::Blast, (foot, foot + 0.9))], &nothing, &pal);
            facing_out(&built.solid, "halfway up a window");
            let level = |t: &&[u32]| {
                let (lo, hi) = bounds(t.iter().map(|&i| f.of(built.solid.pos[i as usize])));
                hi[1] - lo[1] < 0.01 && (lo[1] - foot).abs() < 0.09 && hi[0] > p.s.0 + 0.05 && lo[0] < p.s.1 - 0.05 && hi[2] < 0.3 && hi[2] - lo[2] > 0.02
            };
            let ledge: Vec<_> = built.solid.idx.chunks_exact(3).filter(level).map(|t| bounds(t.iter().map(|&i| f.of(built.solid.pos[i as usize])))).collect();
            assert!(ledge.is_empty(), "a ledge in the middle of a window {p:?} of {}: {ledge:?}", b.id);

            let mut built = build(b, dress, &pal, &nothing);
            let Marks { soot, rims } = cut(&mut built, ring, &[hole(p.s, By::Fire, p.h)], &nothing, &pal);
            assert!(soot.triangles() > 40 && rims.triangles() == 0 && !panes(&built.solid, ring).contains(p));
            facing_out(&built.solid, "a burnt window");
            facing_out(&soot, "the smoke over it");

            let mut built = build(b, dress, &pal, &nothing);
            let boards = Breach { over: Over::Planks, ..hole(p.s, By::Cover, p.h) };
            cut(&mut built, ring, &[boards], &nothing, &pal);
            assert!(panes(&built.solid, ring).contains(p), "boards hide a window, they do not take it");
            facing_out(&built.solid, "a boarded window");

            let mut built = build(b, dress, &pal, &nothing);
            let sheet = Breach { over: Over::Sheet, ..hole(p.s, By::Glass, p.h) };
            let chips = Breach { over: Over::Nothing, ..hole((p.s.0 - 1.4, p.s.1), By::Chips(9), (p.h.0 - 1.0, p.h.1)) };
            cut(&mut built, ring, &[sheet, chips], &nothing, &pal);
            assert!(!panes(&built.solid, ring).contains(p));
            facing_out(&built.solid, "a sheet over a broken window, and chips");
        }
        assert!(windows >= 12, "{windows} tried");
    }
}
