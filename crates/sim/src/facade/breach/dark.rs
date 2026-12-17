//! What shows in an opening and round it: the broken edges with the light going off into
//! the room, planks, soot.

use super::super::parts::Wall;
use super::super::*;
use super::Span;
use crate::soup::linear;
use crate::surface::Pen;

/// Soot on a wall: darker than anything in the table, and browner.
pub fn soot(pal: &Palette) -> Rgb {
    let c = pal.get("wire_dark");
    Rgb { r: c.r * 0.62, g: c.g * 0.56, b: c.b * 0.50 }
}

/// The edge of the box `half` to either side of `mid` (or `more` outside it) in the
/// direction of the `j`-th of `n` spokes.
pub fn spoke(mid: (f32, f32), half: (f32, f32), j: usize, n: usize, more: impl Fn(usize, f32) -> f32) -> (f32, f32) {
    let j = j % n;
    let a = j as f32 / n as f32 * std::f32::consts::TAU;
    let (x, y) = (a.cos(), a.sin());
    let edge = (half.0 / x.abs().max(1.0e-3)).min(half.1 / y.abs().max(1.0e-3)) + more(j, y);
    (mid.0 + x * edge, (mid.1 + y * edge).max(0.02))
}

/// A patch of soot: rings round it, each so far out and so thick.
pub fn film(w: &mut Wall, p: f32, pal: &Palette, n: usize, rings: &[(f32, f32)], rim: impl Fn(usize, f32) -> (f32, f32)) {
    let c = soot(pal);
    for r in rings.windows(2) {
        for j in 0..n {
            // Counter-clockwise as one faces the wall.
            let q = [(rim(j, r[0].0), r[0].1), (rim(j, r[1].0), r[1].1), (rim(j + 1, r[1].0), r[1].1), (rim(j + 1, r[0].0), r[0].1)];
            sheet(w, p, q, c);
        }
    }
}

/// A piece of soot: four places on the wall and how thick it lies at each.
pub fn sheet(w: &mut Wall, p: f32, q: [((f32, f32), f32); 4], c: Rgb) {
    let nor = world_dir(w.out);
    let mut col = linear(c);
    let base = w.soup.pos.len() as u32;
    for ((s, h), thick) in q {
        col[3] = thick;
        let at = w.at(s, h, p);
        w.soup.pos.push(at);
        w.soup.nor.push(nor);
        w.soup.col.push(col);
        w.soup.uv.push(Pen::default().uv());
    }
    for t in [[0, 1, 2], [0, 2, 3]] {
        let [a, b, d] = t.map(|k: usize| q[k].0);
        if (b.0 - a.0) * (d.1 - a.1) - (b.1 - a.1) * (d.0 - a.0) > 1.0e-7 {
            w.soup.idx.extend(t.map(|k| base + k as u32));
        }
    }
}

/// A level piece facing up, with so much of the light at its outer and at its inner edge.
pub fn level(w: &mut Wall, s: Span, h: f32, p: Span, colour: Rgb, light: (f32, f32)) {
    if s.1 - s.0 < 0.004 || p.1 - p.0 < 0.004 {
        return;
    }
    let corners = [w.at(s.0, h, p.1), w.at(s.1, h, p.1), w.at(s.1, h, p.0), w.at(s.0, h, p.0)];
    w.soup.quad(corners, [0.0, 1.0, 0.0], colour);
    shade(w.soup, [light.0, light.0, light.1, light.1]);
}

/// An upright piece across the wall, the same.
pub fn upright(w: &mut Wall, s: f32, h: Span, p: Span, forward: bool, colour: Rgb, light: (f32, f32)) {
    if h.1 - h.0 < 0.004 || p.1 - p.0 < 0.004 {
        return;
    }
    let (near, far) = if forward { (p.1, p.0) } else { (p.0, p.1) };
    let corners = [w.at(s, h.0, near), w.at(s, h.0, far), w.at(s, h.1, far), w.at(s, h.1, near)];
    let d = if forward { w.dir } else { w.dir.mul(-1.0) };
    w.soup.quad(corners, world_dir(d), colour);
    let (a, b) = if forward { light } else { (light.1, light.0) };
    shade(w.soup, [a, b, b, a]);
}

/// How much of the light gets to each corner of the piece drawn last.
fn shade(soup: &mut Soup, light: [f32; 4]) {
    let n = soup.col.len() - 4;
    for (c, l) in soup.col[n..].iter_mut().zip(light) {
        for v in &mut c[..3] {
            *v *= l;
        }
    }
}

/// What is left of a stretch on either side of an opening in it.
pub fn beside(s: Span, open: Option<Span>) -> Vec<Span> {
    match open {
        Some(o) => vec![(s.0, o.0.clamp(s.0, s.1)), (o.1.clamp(s.0, s.1), s.1)],
        None => vec![s],
    }
}

/// The room behind an opening, as much of it as there is light for: its floor, the side
/// one sees and the end of it.
pub struct Room {
    /// Where the floor is not there, over a hole below.
    pub open: Option<Span>,
    /// From what height to what height that side is to be drawn.
    pub side: Option<Span>,
    /// How much light there is where it begins.
    pub light: f32,
}

impl Room {
    pub fn draw(&self, w: &mut Wall, (s, h): (Span, Span), p: Span, pal: &Palette) {
        let floor = pal.get("soil_dust").mix(pal.get("asphalt"), 0.4);
        let wall = pal.get("parapet").mix(pal.get("asphalt"), 0.3);
        let far = w.far_end();
        let deep = (p.1 - p.0).max(0.01);
        // It gets dark quickly at first.
        let step = p.1 - deep * 0.35;
        let (light, mid) = (self.light, self.light * 0.30);
        w.soup.plain();
        for x in beside(s, self.open) {
            level(w, x, h.0, (step, p.1), floor, (light * 0.75, mid));
            level(w, x, h.0, (p.0, step), floor, (mid, 0.03));
        }
        if let Some(h) = self.side {
            let at = if far { s.0 } else { s.1 };
            upright(w, at, h, (step, p.1), far, wall, (light * 0.60, mid * 0.8));
            upright(w, at, h, (p.0, step), far, wall, (mid * 0.8, 0.02));
        }
        let corners = [w.at(s.0, h.0, p.0), w.at(s.1, h.0, p.0), w.at(s.1, h.1, p.0), w.at(s.0, h.1, p.0)];
        w.soup.quad(corners, world_dir(w.out), wall);
        shade(w.soup, [0.03; 4]);
    }
}

/// Plastic sheeting taped into a window, slack and creased.
pub fn plastic(w: &mut Wall, s: Span, h: Span, p: f32, seed: i64, pal: &Palette) {
    let t = |k: u32| hash01(seed, 7500 + k);
    let c = pal.get("tile_white").mix(pal.get("glass_day"), 0.22);
    w.soup.plain();
    w.face(s, h, p, c);
    for k in 0..7 {
        // Folds from one edge to another, catching the light or not.
        let (a, b) = (s.0 + (s.1 - s.0) * t(k * 5), s.0 + (s.1 - s.0) * t(k * 5 + 1));
        let wide = 0.02 + 0.06 * t(k * 5 + 2);
        let fold = if k % 2 == 0 { c.mix(pal.get("glass_day"), 0.35) } else { c.mix(pal.get("snow"), 0.5) };
        let ring = [(a, h.0), ((a + wide).min(s.1), h.0), ((b + wide * 0.4).min(s.1), h.1), (b, h.1)];
        w.shape(&ring, p + 0.002 + 0.001 * k as f32, if fold.is_none() { c } else { fold });
    }
    let tape = pal.get("tile_tan").mix(pal.get("parapet"), 0.3);
    for (x, y) in [((s.0, s.0 + 0.05), h), ((s.1 - 0.05, s.1), h), (s, (h.0, h.0 + 0.05)), (s, (h.1 - 0.05, h.1))] {
        w.face(x, y, p + 0.012, tape);
    }
}

/// Planks nailed over an opening, none of them quite level.
pub fn planks(w: &mut Wall, s: Span, h: Span, p: f32, seed: i64, pal: &Palette) {
    let n = world_dir(w.out);
    let mut y = h.0;
    let mut k = 0;
    while y < h.1 - 0.06 {
        let t = |m: u32| hash01(seed, 7000 + k * 8 + m);
        let wide = 0.13 + 0.06 * t(0);
        let (l, r) = (s.0 - 0.03 - 0.12 * t(1), s.1 + 0.03 + 0.12 * t(2));
        let tilt = (t(3) - 0.5) * 0.09;
        let front = p + 0.022 + 0.012 * (k % 2) as f32;
        let c = pal.get("bench_wood").mix(pal.get("tree_stake"), t(4)).mix(pal.get("parapet"), 0.30 * t(5));
        // Its grain runs along it.
        w.soup.pen = Pen { turn: 64, ..Pen::new(Surface::Wood, 0.0, 0.25) };
        let corners = [w.at(l, y - tilt, front), w.at(r, y + tilt, front), w.at(r, y + wide + tilt, front), w.at(l, y + wide - tilt, front)];
        w.soup.quad(corners, n, c);
        let top = [w.at(l, y + wide - tilt, front), w.at(r, y + wide + tilt, front), w.at(r, y + wide + tilt, p), w.at(l, y + wide - tilt, p)];
        w.soup.quad(top, [0.0, 1.0, 0.0], c);
        // Two nails at either end.
        w.soup.plain();
        for x in [l + 0.05, r - 0.06] {
            for m in [0.3, 0.7] {
                let lean = tilt * ((x - l) / (r - l) * 2.0 - 1.0);
                let at = y + wide * m + lean;
                w.face((x, x + 0.013), (at, at + 0.013), front + 0.002, pal.get("rail_iron"));
            }
        }
        y += wide + 0.035 + 0.05 * t(6);
        k += 1;
    }
}
