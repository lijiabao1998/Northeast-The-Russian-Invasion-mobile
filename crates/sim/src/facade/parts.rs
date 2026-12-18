//! A wall to draw on, and the things that are screwed to walls.

use super::*;
use crate::surface::Pen;

/// Whether a face looking this way (on the map) is ever seen: the camera stands to the
/// south-east and never turns (cutaway::EYE_OFFSET).
pub fn seen(d: P2) -> bool {
    d.x - d.y > 0.02
}

/// One wall that is seen. `s` runs along it from its first corner (left to right as you
/// face it), `h` up it, `p` out of it from the building's outline; all in metres.
pub(crate) struct Wall<'a> {
    pub a: P2,
    pub c: P2,
    pub dir: P2,
    pub out: P2,
    pub len: f32,
    pub soup: &'a mut Soup,
}

/// An opening in a wall.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Hole {
    pub s0: f32,
    pub s1: f32,
    pub h0: f32,
    pub h1: f32,
}

impl Hole {
    /// In order along the wall, inside it and clear of each other.
    pub fn tidy(holes: &mut Vec<Hole>, from: f32, to: f32) {
        holes.sort_by(|a, b| a.s0.total_cmp(&b.s0));
        let mut end = from;
        holes.retain_mut(|o| {
            o.s0 = o.s0.max(end);
            o.s1 = o.s1.min(to);
            let keep = o.s1 - o.s0 > 0.05 && o.h1 - o.h0 > 0.05;
            if keep {
                end = o.s1;
            }
            keep
        });
    }
}

type Span = (f32, f32);

impl<'a> Wall<'a> {
    /// The wall that stands from `a` to `c`, left to right as you face it.
    pub fn between(a: P2, c: P2, soup: &'a mut Soup) -> Wall<'a> {
        let dir = c.sub(a).norm();
        Wall { a, c, dir, out: dir.right(), len: a.dist(c), soup }
    }

    pub fn at(&self, s: f32, h: f32, p: f32) -> [f32; 3] {
        // The corners themselves exactly, so that two walls share them.
        let on = if s == 0.0 {
            self.a
        } else if s == self.len {
            self.c
        } else {
            self.a.add(self.dir.mul(s))
        };
        world(on.add(self.out.mul(p)), h)
    }

    /// A flat piece facing out of the wall.
    pub fn face(&mut self, s: Span, h: Span, p: f32, colour: Rgb) {
        if s.1 - s.0 < 0.012 || h.1 - h.0 < 0.012 {
            return;
        }
        let corners = [self.at(s.0, h.0, p), self.at(s.1, h.0, p), self.at(s.1, h.1, p), self.at(s.0, h.1, p)];
        self.soup.quad(corners, world_dir(self.out), colour);
    }

    /// The same, worn differently at its corners: lower left, lower right, upper right,
    /// upper left.
    pub fn face_worn(&mut self, s: Span, h: Span, p: f32, colour: Rgb, wear: [f32; 4]) {
        let corners = [self.at(s.0, h.0, p), self.at(s.1, h.0, p), self.at(s.1, h.1, p), self.at(s.0, h.1, p)];
        self.soup.quad_worn(corners, world_dir(self.out), colour, wear);
    }

    /// A level piece facing up, from `p.0` to `p.1` out of the wall.
    pub fn top(&mut self, s: Span, h: f32, p: Span, colour: Rgb) {
        if s.1 - s.0 < 0.012 || p.1 - p.0 < 0.012 {
            return;
        }
        let corners = [self.at(s.0, h, p.1), self.at(s.1, h, p.1), self.at(s.1, h, p.0), self.at(s.0, h, p.0)];
        self.soup.quad(corners, [0.0, 1.0, 0.0], colour);
    }

    /// An upright piece across the wall at `s`, facing along it (`forward`) or back.
    pub fn side(&mut self, s: f32, h: Span, p: Span, forward: bool, colour: Rgb) {
        if p.1 - p.0 < 0.012 || h.1 - h.0 < 0.012 {
            return;
        }
        let (near, far) = if forward { (p.1, p.0) } else { (p.0, p.1) };
        let corners = [self.at(s, h.0, near), self.at(s, h.0, far), self.at(s, h.1, far), self.at(s, h.1, near)];
        let d = if forward { self.dir } else { self.dir.mul(-1.0) };
        self.soup.quad(corners, world_dir(d), colour);
    }

    /// Whether it is the far end of a box on this wall that is seen, or the near one.
    pub fn far_end(&self) -> bool {
        seen(self.dir)
    }

    /// The end of a box from `s.0` to `s.1` that is seen.
    pub fn end(&mut self, s: Span, h: Span, p: Span, colour: Rgb) {
        let far = self.far_end();
        self.side(if far { s.1 } else { s.0 }, h, p, far, colour);
    }

    /// The jamb of an opening from `s.0` to `s.1` that is seen.
    pub fn jamb(&mut self, s: Span, h: Span, p: Span, colour: Rgb) {
        let far = self.far_end();
        self.side(if far { s.0 } else { s.1 }, h, p, far, colour);
    }

    /// A box on the wall, as much of it as is seen: its front, its top and one end.
    pub fn solid(&mut self, s: Span, h: Span, p: Span, colour: Rgb) {
        if s.1 - s.0 < 0.012 || h.1 - h.0 < 0.012 || p.1 - p.0 < 0.004 {
            return;
        }
        self.face(s, h, p.1, colour);
        self.top(s, h.1, p, colour);
        self.end(s, h, p, colour);
    }

    /// A slab sloping down away from the wall: `high` and `low` are (height, distance out).
    pub fn slope(&mut self, s: Span, high: (f32, f32), low: (f32, f32), colour: Rgb) {
        let corners = [self.at(s.0, low.0, low.1), self.at(s.1, low.0, low.1), self.at(s.1, high.0, high.1), self.at(s.0, high.0, high.1)];
        let (rise, run) = (high.0 - low.0, (low.1 - high.1).max(0.01));
        let l = (rise * rise + run * run).sqrt();
        let d = world_dir(self.out);
        self.soup.quad(corners, [d[0] * rise / l, run / l, d[2] * rise / l], colour);
    }

    /// A convex shape on the wall, its corners counter-clockwise as you face it.
    pub fn shape(&mut self, corners: &[(f32, f32)], p: f32, colour: Rgb) {
        let n = world_dir(self.out);
        for k in 1..corners.len().saturating_sub(1) {
            let t = [corners[0], corners[k], corners[k + 1]].map(|(s, h)| self.at(s, h, p));
            self.soup.tri(t, n, colour);
        }
    }

    /// Any shape that can all be seen from its middle.
    pub fn blot(&mut self, middle: (f32, f32), corners: &[(f32, f32)], p: f32, colour: Rgb) {
        let n = world_dir(self.out);
        for (k, &a) in corners.iter().enumerate() {
            let t = [middle, a, corners[(k + 1) % corners.len()]].map(|(s, h)| self.at(s, h, p));
            self.soup.tri(t, n, colour);
        }
    }

    pub fn disc(&mut self, s: f32, h: f32, r: f32, sides: usize, p: f32, colour: Rgb) {
        let ring: Vec<(f32, f32)> = (0..sides)
            .map(|k| {
                let a = (k as f32 + 0.5) / sides as f32 * std::f32::consts::TAU;
                (s + r * a.cos(), h + r * a.sin())
            })
            .collect();
        self.shape(&ring, p, colour);
    }

    /// The wall's face from `s.0` to `s.1` and `h.0` to `h.1`, without the holes (in
    /// order along it, clear of each other).
    pub fn pierced(&mut self, s: Span, h: Span, holes: &[Hole], p: f32, colour: Rgb) {
        let holes: Vec<Hole> = holes.iter().filter(|o| o.h0 < h.1 - 0.01 && o.h1 > h.0 + 0.01).copied().collect();
        if holes.is_empty() {
            self.face(s, h, p, colour);
            return;
        }
        let low = holes.iter().map(|o| o.h0).fold(f32::MAX, f32::min).max(h.0);
        let high = holes.iter().map(|o| o.h1).fold(f32::MIN, f32::max).min(h.1);
        self.face(s, (h.0, low), p, colour);
        self.face(s, (high, h.1), p, colour);
        let mut from = s.0;
        for o in &holes {
            self.face((from, o.s0), (low, high), p, colour);
            self.face((o.s0, o.s1), (low, o.h0), p, colour);
            self.face((o.s0, o.s1), (o.h1, high), p, colour);
            from = o.s1;
        }
        self.face((from, s.1), (low, high), p, colour);
    }

    /// A window lying in the wall's plane.
    pub fn window(&mut self, s: Span, h: Span, p: f32, frame: Rgb, kind: Window, lit: bool, seed: f32) {
        if s.1 - s.0 < 0.05 || h.1 - h.0 < 0.05 {
            return;
        }
        let corners = [self.at(s.0, h.0, p), self.at(s.1, h.0, p), self.at(s.1, h.1, p), self.at(s.0, h.1, p)];
        self.soup.window(corners, world_dir(self.out), frame, kind, lit, seed, [0.0, 1.0, 0.0, 1.0]);
    }

    /// A window across the wall: the glazed end of a balcony.
    pub fn end_window(&mut self, s: Span, h: Span, p: Span, frame: Rgb, kind: Window, lit: bool, seed: f32) {
        let far = self.far_end();
        let at = if far { s.1 } else { s.0 };
        let (near, back) = if far { (p.1, p.0) } else { (p.0, p.1) };
        let corners = [self.at(at, h.0, near), self.at(at, h.0, back), self.at(at, h.1, back), self.at(at, h.1, near)];
        let d = if far { self.dir } else { self.dir.mul(-1.0) };
        self.soup.window(corners, world_dir(d), frame, kind, lit, seed, [0.0, 1.0, 0.0, 1.0]);
    }

    /// A board in the wall's plane (Soup::sign).
    #[allow(clippy::too_many_arguments)]
    pub fn sign(&mut self, s: Span, h: Span, p: f32, colour: Rgb, words: u8, ink: u8, lit: bool, style: u8) {
        if s.1 - s.0 < 0.02 || h.1 - h.0 < 0.02 {
            return;
        }
        let corners = [self.at(s.0, h.0, p), self.at(s.1, h.0, p), self.at(s.1, h.1, p), self.at(s.0, h.1, p)];
        self.soup.sign(corners, world_dir(self.out), colour, words, ink, lit, style);
    }

    /// The side that is seen of a board across the wall.
    #[allow(clippy::too_many_arguments)]
    pub fn end_sign(&mut self, s: Span, h: Span, p: Span, colour: Rgb, words: u8, ink: u8, lit: bool, style: u8) {
        let far = self.far_end();
        let at = if far { s.1 } else { s.0 };
        let (near, back) = if far { (p.1, p.0) } else { (p.0, p.1) };
        let corners = [self.at(at, h.0, near), self.at(at, h.0, back), self.at(at, h.1, back), self.at(at, h.1, near)];
        let d = if far { self.dir } else { self.dir.mul(-1.0) };
        self.soup.sign(corners, world_dir(d), colour, words, ink, lit, style);
    }

    /// Where water runs down the wall: the same wall again, a hair in front of it and
    /// dirtier down its middle.
    pub fn stain(&mut self, st: &Style, s: Span, h: Span, p: f32, colour: Rgb, hard: f32) {
        if h.1 - h.0 < 0.15 {
            return;
        }
        let mid = s.0 + (s.1 - s.0) * 0.5;
        let g = st.grime;
        let (top, foot) = (g.max(hard), g.max(hard * 0.45));
        self.face_worn((s.0, mid), h, p, colour, [g, foot, top, g]);
        self.face_worn((mid, s.1), h, p, colour, [foot, g, g, top]);
    }

    /// An air conditioner's outdoor half on its two brackets.
    pub fn cooler(&mut self, st: &Style, s: f32, h: f32, p: f32, seed: i64) {
        let pal = st.pal;
        let white = pal.get("ac_white").mix(pal.get("tile_tan"), 0.35 * hash01(seed, 31)).mix(pal.get("asphalt"), 0.10 * hash01(seed, 32));
        let iron = pal.get("rail_iron");
        let (w, tall, deep) = (0.40, 0.54, 0.29);
        self.soup.plain();
        self.face((s - w + 0.04, s + w - 0.04), (h - 0.045, h), p + deep + 0.01, iron);
        self.soup.pen(Surface::Plain, 0.9, 0.0);
        self.solid((s - w, s + w), (h, h + tall), (p, p + deep), white);
        self.soup.plain();
        let fan = s - w * 0.28;
        self.disc(fan, h + tall * 0.5, 0.215, 8, p + deep + 0.005, iron.mix(white, 0.14));
        self.disc(fan, h + tall * 0.5, 0.055, 4, p + deep + 0.010, white);
        self.face((s + w * 0.60, s + w * 0.90), (h + 0.07, h + tall - 0.07), p + deep + 0.005, white.mix(iron, 0.22));
        // Its hoses, taped together, into the wall.
        self.face((s + w + 0.01, s + w + 0.08), (h + 0.02, h + tall + 0.22), p + 0.05, pal.get("tile_cream"));
    }

    /// A rainwater pipe from the roof down to what it empties on.
    pub fn downpipe(&mut self, st: &Style, s: f32, up: Span, p: f32, seed: i64) {
        let pal = st.pal;
        let zinc = pal.get("shutter").mix(pal.get("parapet"), 0.5).mix(pal.get("roof_port_brown"), 0.45 * hash01(seed, 41));
        let dark = zinc.mix(pal.get("rail_iron"), 0.55);
        self.soup.pen(Surface::Steel, 0.0, 0.55);
        self.soup.pen.turn = 0;
        let (lo, hi) = (up.0 + 0.34, up.1 - 0.25);
        self.face((s - 0.05, s + 0.05), (lo, hi), p + 0.12, zinc);
        self.end((s - 0.05, s + 0.05), (lo, hi), (p, p + 0.12), dark);
        self.solid((s - 0.12, s + 0.12), (hi, hi + 0.20), (p, p + 0.20), zinc);
        // Its shoe throws the water clear of the wall.
        self.slope((s - 0.05, s + 0.05), (lo + 0.02, p + 0.12), (up.0 + 0.10, p + 0.24), zinc);
        self.soup.plain();
        let mut h = up.0 + 1.6;
        while h < hi - 0.4 {
            self.face((s - 0.085, s + 0.085), (h, h + 0.05), p + 0.13, dark);
            h += 2.9;
        }
        // In winter what comes down it freezes at its foot.
        if up.0 < 0.1 {
            self.soup.pen(Surface::Snow, 1.0, 0.0);
            self.slope((s - 0.16, s + 0.16), (0.20, p + 0.02), (0.02, p + 0.46), pal.get("snow"));
        }
    }

    /// A cable along the wall, sagging between its clips.
    pub fn cable(&mut self, st: &Style, s: Span, h: f32, p: f32, seed: i64) {
        let wire = st.pal.get("wire_dark");
        self.soup.plain();
        let clips = ((s.1 - s.0) / 3.4).round().max(1.0);
        let step = (s.1 - s.0) / clips;
        let n = world_dir(self.out.mul(0.8));
        let n = [n[0], 0.6, n[2]];
        for k in 0..clips as u32 {
            let x = s.0 + step * k as f32;
            let sag = 0.05 + 0.20 * hash01(seed, 60 + k);
            let y = |t: f32| h - 4.0 * sag * t * (1.0 - t);
            for (t0, t1) in [(0.0, 0.28), (0.28, 0.72), (0.72, 1.0)] {
                let (a, b) = (x + step * t0, x + step * t1);
                let corners = [self.at(a, y(t0) - 0.02, p + 0.02), self.at(b, y(t1) - 0.02, p + 0.02), self.at(b, y(t1) + 0.02, p), self.at(a, y(t0) + 0.02, p)];
                self.soup.quad(corners, n, wire);
            }
        }
    }

    /// Render that has come off in a patch, with the brick showing under it.
    pub fn bare_brick(&mut self, st: &Style, s: f32, h: f32, r: f32, p: f32, seed: i64) {
        let ring = |k: f32| -> Vec<(f32, f32)> {
            (0..9)
                .map(|j| {
                    let a = j as f32 / 9.0 * std::f32::consts::TAU;
                    let reach = r * k * (0.62 + 0.50 * hash01(seed, 70 + j));
                    (s + reach * a.cos() * 1.3, (h + reach * a.sin()).max(0.06))
                })
                .collect()
        };
        // Its broken edge, then the brick.
        self.soup.pen(Surface::Concrete, 0.0, 0.3);
        self.blot((s, h), &ring(1.12), p, st.wall.mix(st.pal.get("parapet"), 0.5));
        self.soup.pen(Surface::Brick, 0.0, 0.6);
        self.blot((s, h), &ring(1.0), p + 0.004, st.pal.get("brick_red").mix(st.pal.get("parapet"), 0.25));
    }

    /// Paint over somebody's telephone number, not quite the colour of the wall.
    pub fn touched_up(&mut self, st: &Style, s: Span, h: Span, p: f32, seed: i64) {
        let c = st.wall.mix(st.pal.get(["parapet", "tile_white", "resi_cream"][(hash01(seed, 80) * 2.99) as usize]), 0.35 + 0.4 * hash01(seed, 81));
        self.soup.pen = Pen { wear: 0.15, ..Pen::new(if st.of == Surface::Tile { Surface::Plaster } else { st.of }, 0.0, 0.0) };
        self.face(s, h, p, c);
    }
}
