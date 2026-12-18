//! A window that is gone, or has something over it; and a door off its hinges.

use super::super::parts::Wall;
use super::super::*;
use super::carve::Volume;
use super::dark::{beside, film, level, planks, plastic, sheet, soot, spoke, upright, Room};
use super::hole::{THICK, THIN};
use super::{By, Over, Pane, Site, Span, BARE};

/// How thick the pieces of its frame are.
const BAR: f32 = 0.055;

/// The plaster round a window inside.
pub fn reveal(pal: &Palette, burnt: bool) -> Rgb {
    pal.get("parapet").mix(pal.get("wire_dark"), if burnt { 0.80 } else { 0.25 })
}

pub struct Lost {
    pub pane: Pane,
    /// From where to where of it: a blast takes only a part of the long ones.
    pub s: Span,
    pub by: By,
    pub over: Over,
    pub seed: i64,
    /// The bricks under it are gone too, from here to here. Between these heights on
    /// either hand its jambs are those of the hole.
    pub below: Option<Span>,
    pub jambs: [Option<Span>; 2],
    /// From where to where, and how high, the room goes behind it, the part of the window
    /// that still stands and the hole that runs into it; and whether that hole leaves it
    /// to this window to draw it.
    pub room: (Span, f32),
    pub alone: bool,
}

impl Lost {
    fn deep(&self, site: &Site) -> f32 {
        let (s, top) = self.room;
        ((top - self.pane.h.0) * 1.42 + 0.2).min(self.pane.p + site.behind(s)).max(0.8)
    }

    /// How far out the wall it is in ends on the inside: where the room behind it begins,
    /// as behind a hole.
    fn back(&self) -> f32 {
        if self.pane.p > 0.3 {
            self.pane.p - THIN
        } else {
            SKIN - THICK
        }
    }

    pub fn volumes(&self, site: &Site) -> [Volume; 3] {
        let (s, h, p) = (self.s, self.pane.h, self.pane.p);
        let more = |by: f32, p: Span| Volume::new((s.0 - by, s.1 + by), (h.0 - by, h.1 + by), p);
        // All of the glass; what is behind it but its jambs and its sill, which stand right
        // on its edge; and of the wall behind a balcony a little more than one sees.
        [more(0.0, (p - 0.0005, p + 0.0005)), more(-0.001, (self.back(), p + 0.01)), more(0.002, (p - self.deep(site), self.back()))]
    }

    fn burnt(&self) -> bool {
        matches!(self.by, By::Fire | By::Door(true))
    }

    /// Whether there is an opening where it was.
    pub fn gone(&self) -> bool {
        self.by != By::Cover
    }

    /// The opening, and the dark behind it.
    pub fn draw(&self, site: &Site, w: &mut Wall, pal: &Palette) {
        if !self.gone() {
            return;
        }
        let (s, Pane { h, p, .. }) = (self.s, self.pane);
        if matches!(self.by, By::Door(_)) {
            Room { open: None, side: Some(h), light: if self.burnt() { 0.20 } else { 0.40 } }.draw(w, (s, h), (p - self.deep(site), p), pal);
            return;
        }
        let back = self.back();
        let plaster = reveal(pal, self.burnt());
        let far = w.far_end();
        // The jamb on the side one sees, and the sill inside: behind a part of the window
        // that still stands they go on as they were.
        let (at, of, hole) = if far { (s.0, self.pane.s.0, self.jambs[0]) } else { (s.1, self.pane.s.1, self.jambs[1]) };
        let sill = if far { (of, s.1) } else { (s.0, of) };
        w.soup.pen(Surface::Plaster, 0.0, 0.5);
        for y in beside(h, hole.filter(|_| at == of)) {
            upright(w, of, y, (back, p + 0.001), far, plaster, (0.80, 0.45));
        }
        // (But where the wall under it has gone.)
        w.soup.pen(Surface::Concrete, 0.0, 0.6);
        for x in beside(sill, self.below) {
            level(w, x, h.0, (back, p + 0.001), plaster, (0.85, 0.5));
        }
        let (wide, top) = self.room;
        // The side of it, where that of the hole does not stand in the same place.
        let side = match hole {
            Some(y) if !self.alone => Some((y.1, top)).filter(|_| y.1 < top - 0.02),
            _ => Some((h.0, top)),
        };
        let room = Room { open: self.below, side, light: if self.burnt() { 0.30 } else { 0.55 } };
        room.draw(w, (wide, (h.0, top)), (p - self.deep(site), back), pal);
    }

    /// What is left of the frame and of the glass in it, and what is nailed over it.
    pub fn remains(&self, w: &mut Wall, pal: &Palette) {
        let (s, Pane { h, p, frame, .. }) = (self.s, self.pane);
        let t = |k: u32| hash01(self.seed, 6000 + k);
        if matches!(self.by, By::Door(_)) {
            return;
        }
        if self.gone() {
            let frame = if self.burnt() { frame.mix(pal.get("wire_dark"), 0.86) } else { frame };
            let whole = matches!(self.by, By::Glass | By::Fire);
            w.soup.plain();
            let bars = [((s.0, s.0 + BAR), h), ((s.1 - BAR, s.1), h), (s, (h.1 - BAR, h.1)), (s, (h.0, h.0 + BAR))];
            for (k, (x, y)) in bars.into_iter().enumerate() {
                // A blast leaves a piece of one here and there; and where the rest of a
                // long window still stands, the post it stands on.
                let post = (k == 0 && s.0 > self.pane.s.0) || (k == 1 && s.1 < self.pane.s.1);
                let keep = if whole || post { 1.0 } else { (1.6 * t(10 + k as u32) - 0.5).min(1.0) };
                if keep < 0.2 || (k == 3 && self.below.is_some()) {
                    continue;
                }
                let (x, y) = if k < 2 { (x, (y.1 - (y.1 - y.0) * keep, y.1)) } else { ((x.0, x.0 + (x.1 - x.0) * keep), y) };
                w.solid(x, y, (p - 0.04, p), frame);
            }
            if whole {
                let mid = s.0 + (s.1 - s.0) * if t(14) < 0.5 { 0.5 } else { 0.36 };
                w.solid((mid - BAR * 0.5, mid + BAR * 0.5), h, (p - 0.04, p), frame);
            }
            if !self.burnt() && self.over != Over::Sheet {
                self.shards(w, pal, whole);
                self.curtain(w, pal);
            }
        }
        match self.over {
            Over::Planks => planks(w, (s.0 - 0.04, s.1 + 0.04), (h.0 + 0.05, h.1 - 0.03), p.max(SKIN) + 0.005, self.seed, pal),
            // Behind glass one does not see it.
            Over::Sheet if self.gone() => plastic(w, s, h, p - 0.02, self.seed, pal),
            _ => {}
        }
    }

    /// Glass that stayed in the putty, pointing into the opening.
    fn shards(&self, w: &mut Wall, pal: &Palette, whole: bool) {
        let (s, Pane { h, p, .. }) = (self.s, self.pane);
        let glass = pal.get("glass_day").mix(pal.get("tile_white"), 0.30);
        for k in 0..9u32 {
            let t = |n: u32| hash01(self.seed, 6030 + k * 4 + n);
            let (wide, long) = (0.10 + 0.24 * t(0), 0.08 + 0.30 * t(1) * t(1) * if whole { 1.6 } else { 1.0 });
            let lean = (t(2) - 0.5) * 0.2;
            let side = k % 4;
            let (root, tip) = if side % 2 == 0 {
                let x = s.0 + BAR + (s.1 - s.0 - 2.0 * BAR - wide).max(0.0) * t(3);
                if side == 0 && self.below.is_some_and(|o| x < o.1 && x + wide > o.0) {
                    continue;
                }
                let (y, way) = if side == 0 { (h.0 + BAR, 1.0) } else { (h.1 - BAR, -1.0) };
                ([(x, y), (x + wide, y)], (x + wide * 0.5 + lean, y + way * long))
            } else {
                let y = h.0 + BAR + (h.1 - h.0 - 2.0 * BAR - wide).max(0.0) * t(3);
                let (x, way) = if side == 1 { (s.0 + BAR, 1.0) } else { (s.1 - BAR, -1.0) };
                ([(x, y), (x, y + wide)], (x + way * long, y + wide * 0.5 + lean))
            };
            let turn = (root[1].0 - root[0].0) * (tip.1 - root[0].1) - (root[1].1 - root[0].1) * (tip.0 - root[0].0);
            let ring = if turn > 0.0 { [root[0], root[1], tip] } else { [root[1], root[0], tip] };
            w.shape(&ring, p - 0.015, glass);
        }
    }

    /// A curtain with the weather in it.
    fn curtain(&self, w: &mut Wall, pal: &Palette) {
        let (s, Pane { h, p, .. }) = (self.s, self.pane);
        let t = |k: u32| hash01(self.seed, 6000 + k);
        if t(20) > 0.6 || h.1 - h.0 < 0.8 || s.1 - s.0 < 0.8 {
            return;
        }
        let cloth = pal.get(["curtain_maroon", "tile_cream", "curtain_green", "tile_tan", "plate_blue"][(t(21) * 4.99) as usize]).mix(pal.get("parapet"), 0.25);
        let from = if t(22) < 0.5 { s.0 + BAR } else { s.1 - BAR - 0.5 };
        for k in 0..4u32 {
            let x = from + k as f32 * 0.125;
            let drop = (h.1 - h.0) * (0.30 + 0.65 * t(23 + k));
            let c = cloth.mix(pal.get("wire_dark"), if k % 2 == 0 { 0.0 } else { 0.22 });
            let ring = [(x, h.1 - BAR), (x + 0.02 + 0.05 * t(27 + k), h.1 - drop), (x + 0.125, h.1 - drop * 0.9), (x + 0.125, h.1 - BAR)];
            w.shape(&ring, p - 0.05 - 0.004 * (k % 2) as f32, c);
        }
    }

    /// The smoke that came out of it, up the wall.
    pub fn soot(&self, w: &mut Wall, pal: &Palette) {
        let (s, Pane { h, p, .. }) = (self.s, self.pane);
        if !self.burnt() {
            return;
        }
        let at = p.max(SKIN) + BARE + 0.006;
        const N: usize = 14;
        let wide = s.1 - s.0;
        let up = 1.45 + 0.75 * hash01(self.seed, 300);
        // Across at four heights over its head: how wide the smoke is there, how thick.
        let rows = [(-0.10, 1.00, 0.80), (0.28, 1.12, 0.72), (0.66, 1.00, 0.36), (1.0, 0.72, 0.0)];
        let on = |r: usize, j: usize| {
            let (y, share, thick) = rows[r];
            let x = j as f32 / N as f32 * 2.0 - 1.0;
            let tongue = 0.62 + 0.55 * hash01(self.seed, 310 + j as u32) + 0.25 * hash01(self.seed, 330 + j as u32 / 3);
            let side = (1.0 - x.abs().powi(4)).max(0.0);
            let spot = (s.0 + wide * 0.5 + x * (wide * 0.5 + 0.16) * share, h.1 + up * y * if r > 1 { tongue } else { 1.0 });
            (spot, thick * side)
        };
        let c = soot(pal);
        for r in 0..rows.len() - 1 {
            for j in 0..N {
                sheet(w, at, [on(r, j), on(r, j + 1), on(r + 1, j + 1), on(r + 1, j)], c);
            }
        }
        // And a black edge all round.
        let mid = ((s.0 + s.1) * 0.5, (h.0 + h.1) * 0.5);
        let half = (wide * 0.5, (h.1 - h.0) * 0.5);
        const R: usize = 28;
        let rim = |j: usize, more: f32| spoke(mid, half, j, R, |j, _| more * (0.6 + 0.6 * hash01(self.seed, 350 + j as u32)));
        film(w, at + 0.002, pal, R, &[(0.0, 0.66), (0.14, 0.42), (0.40, 0.0)], rim);
    }
}
