//! A hole in the bricks.

use super::super::parts::Wall;
use super::super::*;
use super::carve::{bounds, Volume};
use super::dark::{beside, film, level, planks, spoke, upright, Room};
use super::window::{reveal, Lost};
use super::{Breach, By, Pane, Site, Span, BARE, HANGS};

/// A course of the brickwork and a brick, with their mortar (tools/surfaces/make.py).
pub const COURSE: f32 = 0.0625;
const BRICK: f32 = 0.25;
/// How thick an outer wall is, and the apron of a balcony.
pub const THICK: f32 = 0.49;
pub const THIN: f32 = 0.12;

/// The joint of the brickwork nearest to the place `g` along a wall (on the map, in the
/// direction of the wall) in the course `k`, counted from the ground: assets/shaders/
/// town.wesl lays the picture from the middle of the map.
fn joint(g: f32, k: i32) -> f32 {
    let off = if k.rem_euclid(2) == 1 { 0.0 } else { BRICK * 0.5 };
    ((g - off) / BRICK).round() * BRICK + off
}

/// One course of it: from where to where it is open, and whether either end is broken
/// brick, or the jamb of a window that has gone with it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Course {
    pub s: Span,
    pub own: (bool, bool),
}

pub struct Gap {
    pub by: By,
    pub boarded: bool,
    pub seed: i64,
    /// How far out of the outline the face is that it is in, and how far it can go on it.
    pub face: f32,
    pub limits: Span,
    pub parts: Vec<Breach>,
    /// The windows that went with it, and the sill of one right over it.
    pub windows: Vec<(Span, Span)>,
    pub up_to: Option<f32>,
    /// Where the rest of such a window still stands: there is no jamb there.
    pub posts: Vec<f32>,
    /// Those of them that go further down than it does: there is no ledge in them, and the
    /// room behind it is theirs.
    pub lower: Vec<Span>,
    /// Its lowest course, and what is open in that one and in each above.
    pub from: i32,
    pub open: Vec<Course>,
    /// From where to where the room goes behind it: further than it does itself where a
    /// window that went with it still stands in part.
    pub room: Span,
}

impl Gap {
    /// Whether a window is in the same face.
    pub fn in_face(&self, p: &Pane) -> bool {
        (p.p - if self.face < 0.3 { PANE } else { self.face }).abs() < 0.1
    }

    /// From where to where the bricks themselves were broken.
    pub fn hole(&self) -> (Span, Span) {
        let (lo, hi) = bounds(self.parts.iter().flat_map(|p| [[p.s.0, p.h.0, 0.0], [p.s.1, p.h.1, 0.0]]));
        ((lo[0], hi[0]), (lo[1], hi[1]))
    }

    /// Breaks the bricks: every course ends at a joint of its own, more or less, and over
    /// the head of it they have come down in an arch.
    pub fn lay(&mut self, site: &Site, lost: &[Lost]) {
        let (_, h) = self.hole();
        let head = self.up_to.unwrap_or(h.1);
        let (from, to) = ((h.0 / COURSE).round() as i32, (head / COURSE).round() as i32);
        let start = site.f.a.dot(site.f.dir);
        let arch = match (self.up_to, self.by) {
            (Some(_), _) => 0.0,
            (_, By::Blast) => 0.75,
            _ => 0.30,
        };
        // What it must not run into: the doors and the windows that are still there.
        let stands: Vec<(Span, Span)> = if self.face > 0.3 {
            Vec::new()
        } else {
            let doors = site.doors.iter().map(|d| (d.0, (0.0, shops::DOOR_HEAD)));
            let whole = site.panes.iter().filter(|p| self.in_face(p) && !lost.iter().any(|l| l.pane == **p && l.gone()));
            doors.chain(whole.map(|p| (p.s, p.h))).collect()
        };
        self.from = from;
        self.open.clear();
        for k in from..to {
            let y = (k as f32 + 0.5) * COURSE;
            let mut span: Option<Span> = None;
            for p in self.parts.iter().filter(|p| y > p.h.0 - 0.04 && (y < p.h.1 + 0.04 || self.up_to.is_some_and(|j| y < j))) {
                let top = if self.up_to.is_some() { f32::MAX } else { p.h.1 };
                let t = ((y - (top - 0.36)) / 0.36).clamp(0.0, 1.0);
                let inward = (p.s.1 - p.s.0) * 0.5 * (1.0 - (1.0 - t * t).sqrt()) * arch;
                let s = (p.s.0 + inward, p.s.1 - inward);
                span = Some(span.map_or(s, |o| (o.0.min(s.0), o.1.max(s.1))));
            }
            let Some((l, r)) = span else { break };
            let end = |at: f32, way: f32, salt: u32| {
                let loose = match hash01(self.seed, salt + (k - from) as u32 * 4) {
                    t if t < 0.14 => BRICK * 0.5,
                    t if t > 0.84 => -0.07,
                    _ => 0.0,
                };
                joint(start + at, k) - start + way * loose
            };
            let mut o = (end(l, -1.0, 40), end(r, 1.0, 41));
            let mid = (l + r) * 0.5;
            o.0 = o.0.max(self.limits.0);
            o.1 = o.1.min(self.limits.1);
            for (s, h) in &stands {
                if y > h.0 - 0.10 && y < h.1 + 0.02 {
                    if s.1 < mid {
                        o.0 = o.0.max(s.1 + 0.06);
                    } else if s.0 > mid {
                        o.1 = o.1.min(s.0 - 0.06);
                    }
                }
            }
            let least = (r - l) * 0.15;
            let mut c = Course { s: (o.0.min(mid - least), o.1.max(mid + least)), own: (true, true) };
            for (s, h) in &self.windows {
                let inside = y - COURSE * 0.5 > h.0 - 0.012 && y + COURSE * 0.5 < h.1 + 0.012;
                if inside && s.0 < c.s.1 + 0.15 && s.1 > c.s.0 - 0.15 {
                    if s.0 <= c.s.0 {
                        c = Course { s: (s.0, c.s.1), own: (false, c.own.1) };
                    }
                    if s.1 >= c.s.1 {
                        c = Course { s: (c.s.0, s.1), own: (c.own.0, false) };
                    }
                }
            }
            self.open.push(c);
        }
    }

    pub fn height(&self, k: usize) -> f32 {
        (self.from + k as i32) as f32 * COURSE
    }

    /// All that is open.
    pub fn bounds(&self) -> (Span, Span) {
        let s = self.open.iter().fold((f32::MAX, f32::MIN), |b, o| (b.0.min(o.s.0), b.1.max(o.s.1)));
        (s, (self.height(0), self.height(self.open.len())))
    }

    fn thick(&self) -> f32 {
        if self.face > 0.3 {
            THIN
        } else {
            THICK
        }
    }

    /// How far back one can see through it, down to its floor.
    fn deep(&self, site: &Site) -> f32 {
        let (s, h) = (self.room, self.bounds().1);
        let top = self.windows.iter().map(|w| w.1 .1).fold(h.1, f32::max);
        ((top - h.0) * 1.42 + 0.2).clamp(self.thick() + 0.4, (self.face + site.behind(s)).max(self.thick() + 0.45))
    }

    /// A few courses at a time: what is cut out of the wall, a little more than is open.
    fn bands(&self) -> Vec<(Span, usize, usize)> {
        let mut out: Vec<(Span, usize, usize)> = Vec::new();
        for (k, c) in self.open.iter().enumerate() {
            match out.last_mut() {
                Some((s, from, to)) if k - *from < 4 && self.open[*from].own == c.own => {
                    *s = (s.0.min(c.s.0), s.1.max(c.s.1));
                    *to = k + 1;
                }
                _ => out.push((c.s, k, k + 1)),
            }
        }
        out
    }

    pub fn volumes(&self, site: &Site) -> Vec<Volume> {
        let deep = self.deep(site);
        // One runs a hair into the next: a sill may lie right where they meet.
        let top = |to: usize| self.height(to) + if to < self.open.len() { 0.0005 } else { 0.0 };
        self.bands().into_iter().map(|(s, k, to)| Volume::new(s, (self.height(k), top(to)), (self.face - deep, self.face + HANGS))).collect()
    }

    fn brick(&self, pal: &Palette, k: u32) -> Rgb {
        pal.get("brick_red").mix(pal.get("parapet"), 0.12 + 0.20 * hash01(self.seed, 4000 + k))
    }

    /// The render that has come off round it, and the broken edge of what is left.
    pub fn render_off(&self, w: &mut Wall, pal: &Palette) {
        let (s, h) = self.hole();
        let mid = ((s.0 + s.1) * 0.5, (h.0 + h.1) * 0.5);
        let half = ((s.1 - s.0) * 0.5, (h.1 - h.0) * 0.5);
        let far = if self.by == By::Blast { 0.26 } else { 0.13 };
        const N: usize = 26;
        let ring = |more: f32| -> Vec<(f32, f32)> {
            let off = |j: usize, _: f32| 0.05 + far * (0.35 * hash01(self.seed, 60 + j as u32) + 0.65 * hash01(self.seed, 100 + j as u32 / 3)) + more;
            (0..N).map(|j| spoke(mid, half, j, N, off)).collect()
        };
        w.soup.pen(Surface::Concrete, 0.0, 0.2);
        w.blot(mid, &ring(0.035), self.face + BARE - 0.001, pal.get("parapet").mix(pal.get("tile_white"), 0.25));
        w.soup.pen(Surface::Brick, 0.0, 0.35);
        w.blot(mid, &ring(0.0), self.face + BARE, self.brick(pal, 0));
    }

    /// The broken bricks and the thickness of the wall.
    pub fn draw(&self, w: &mut Wall, pal: &Palette) {
        if self.open.is_empty() {
            return;
        }
        let front = self.face + BARE;
        let back = self.face - self.thick();
        let far = w.far_end();
        w.soup.pen(Surface::Brick, 0.0, 0.35);
        for (s, k, to) in self.bands() {
            for j in k..to {
                let (o, h) = (self.open[j].s, (self.height(j), self.height(j + 1)));
                for x in [(s.0, o.0), (o.1, s.1)] {
                    if x.1 - x.0 > 0.004 {
                        w.face(x, h, front, self.brick(pal, 0));
                    }
                }
            }
        }
        // The ends of the courses, as far back as the wall is thick, and the ledges where
        // one stands out further than the one over it.
        for (j, o) in self.open.iter().enumerate() {
            let (y, h) = (self.height(j), (self.height(j), self.height(j + 1)));
            let c = self.brick(pal, j as u32 + 1);
            let (at, own) = if far { (o.s.0, o.own.0) } else { (o.s.1, o.own.1) };
            if own {
                upright(w, at, h, (back, front), far, c, (0.80, 0.42));
            } else if !self.posts.iter().any(|x| (x - at).abs() < 0.004) {
                // The jamb of the window that was here.
                w.soup.pen(Surface::Plaster, 0.0, 0.5);
                upright(w, at, h, (back, if self.face < 0.3 { PANE } else { self.face }), far, reveal(pal, false), (0.80, 0.42));
                w.soup.pen(Surface::Brick, 0.0, 0.35);
            }
            if j > 0 {
                let under = self.open[j - 1].s;
                let dusty = c.mix(pal.get("parapet"), 0.3);
                for (x, own) in [((o.s.0, under.0), o.own.0), ((under.1, o.s.1), o.own.1)] {
                    level(w, x, y, (back, front), dusty, (0.95, 0.5));
                    // A window's sill need not lie at a joint: what is left of the course
                    // it is in stands up behind it.
                    let sill = self.windows.iter().map(|s| s.1 .0).find(|s| !own && *s < y && *s > y - COURSE);
                    if let Some(sill) = sill.filter(|_| x.1 - x.0 > 0.004) {
                        w.face(x, (sill, y), front, c);
                    }
                }
            }
        }
        // What it left lying in it.
        let h = self.bounds().1;
        let mut ledge = vec![self.open[0].s];
        for x in &self.lower {
            ledge = ledge.into_iter().flat_map(|l| beside(l, Some(*x))).collect();
        }
        w.soup.pen(Surface::Concrete, 0.0, 0.9);
        let edge = if self.face < 0.3 && h.0 < PLINTH.0 { PLINTH.1 } else { front };
        for x in &ledge {
            level(w, *x, h.0, (back, edge), pal.get("parapet").mix(pal.get("soil_dust"), 0.5), (0.85, 0.40));
        }
        w.soup.plain();
        let foot = ledge.into_iter().max_by(|a, b| (a.1 - a.0).total_cmp(&(b.1 - b.0))).unwrap_or_default();
        let wide = foot.1 - foot.0;
        for k in 0..if wide > 0.35 { (3.0 + wide * 4.0) as u32 } else { 0 } {
            let t = |n: u32| hash01(self.seed, 5000 + k * 8 + n);
            let at = foot.0 + 0.1 + (wide - 0.2) * t(0);
            let p = back + 0.06 + (front - back - 0.12).max(0.0) * t(1);
            let on = w.a.add(w.dir.mul(at)).add(w.out.mul(p));
            let c = self.brick(pal, 900 + k).mix(pal.get("parapet"), 0.35 * t(2));
            let size = if t(3) < 0.35 { [0.24, 0.053, 0.115] } else { [0.12 + 0.05 * t(4), 0.05, 0.10] };
            w.soup.boxed(on, h.0 + 0.004 + 0.045 * f32::from(u8::from(t(5) > 0.7)), size, t(6) * 3.1, c);
        }
        if self.boarded {
            let (s, h) = self.hole();
            planks(w, s, h, front, self.seed, pal);
        }
    }

    /// The dark of the room behind it.
    pub fn behind(&self, site: &Site, w: &mut Wall, pal: &Palette) {
        if !self.open.is_empty() && self.lower.is_empty() {
            let h = self.bounds().1;
            Room { open: None, side: Some(h), light: 0.55 }.draw(w, (self.room, h), (self.face - self.deep(site), self.face - self.thick()), pal);
        }
    }

    /// Soot and dust thrown round it, further up than down, and in tongues.
    pub fn soot(&self, w: &mut Wall, pal: &Palette) {
        let (s, h) = self.hole();
        let mid = ((s.0 + s.1) * 0.5, (h.0 + h.1) * 0.5);
        let half = ((s.1 - s.0) * 0.5, (h.1 - h.0) * 0.5);
        const N: usize = 28;
        let rim = |j: usize, more: f32| {
            let tongue = |j: usize, y: f32| more * (0.55 + 0.45 * hash01(self.seed, 200 + j as u32) + 0.50 * hash01(self.seed, 240 + j as u32 / 4)) * (1.0 + 0.45 * y.max(0.0));
            spoke(mid, half, j, N, tongue)
        };
        film(w, self.face + BARE + 0.006, pal, N, &[(-0.06, 0.55), (0.10, 0.72), (0.42, 0.34), (0.95, 0.0)], rim);
    }
}
