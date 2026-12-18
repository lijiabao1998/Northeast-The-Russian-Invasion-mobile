//! Roofs: felt behind a parapet with everything that stands on one, or painted sheet on
//! rafters over the small buildings and the blocks that got a new roof.
//!
//! Nothing here stands where it could hide somebody behind the building that the walls
//! themselves do not hide: the camera looks down at 36 degrees, so a slope less steep
//! than that never rises into its view of the street, and what stands on a flat roof
//! keeps back from the edges (`Deck::sites`).

use super::*;
use crate::geom::{nearest_on_segment, point_in_ring, signed_area};
use crate::surface::Pen;

/// Whether a building of this kind has a roof on rafters, if its outline lets it.
pub(super) fn pitched(b: &Building, kind: Kind) -> bool {
    match kind {
        Kind::LowBrick => b.height < 16.0 && hash01(b.id, 7100) < 0.72,
        // Flat roofs that leaked and were covered over.
        Kind::YellowCrimson | Kind::TanTile | Kind::SalmonYellow => b.height < 30.0 && hash01(b.id, 7100) < 0.30,
        Kind::FarBank => hash01(b.id, 7100) < 0.80,
        _ => false,
    }
}

/// The corners of an outline that is as good as a rectangle and not too wide for
/// rafters; else none.
pub(super) fn four(ring: &[P2]) -> Option<[P2; 4]> {
    let mut r = ring.to_vec();
    while r.len() > 4 {
        let n = r.len();
        let (off, i) = (0..n)
            .map(|i| {
                let (a, b, c) = (r[(i + n - 1) % n], r[i], r[(i + 1) % n]);
                let l = c.sub(a).len().max(1.0e-3);
                (c.sub(a).cross(b.sub(a)).abs() / l, i)
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))?;
        if off > 0.45 {
            return None;
        }
        r.remove(i);
    }
    if r.len() != 4 || (signed_area(&r) - signed_area(ring)).abs() > 0.04 * signed_area(ring).abs() {
        return None;
    }
    let side = |i: usize| r[(i + 1) % 4].sub(r[i % 4]);
    let square = (0..4).all(|i| side(i).norm().dot(side(i + 1).norm()).abs() < 0.17);
    let wide = side(0).len().min(side(1).len());
    (square && (4.0..19.0).contains(&wide)).then(|| [r[0], r[1], r[2], r[3]])
}

pub(super) fn over(out: &mut Built, st: &Style, ring: &[P2]) {
    let pal = st.pal;
    let top = st.top;
    let white = Rgb { r: 1.0, g: 1.0, b: 1.0 };
    out.ghost.pen(Surface::Plain, 0.0, 0.0);
    out.ghost.flat(ring, top + st.parapet * 0.5, white);
    if let Some(q) = st.pitched {
        rafters(&mut out.solid, st, q);
        return;
    }
    let s = &mut out.solid;
    if st.kind == Kind::FarBank {
        let c = pal.get(if st.h(7000) < 0.5 { "far_roof_red" } else { "far_roof_grey_metal" });
        s.pen(Surface::Steel, 0.95, 0.5);
        s.flat(ring, top, c);
        return;
    }
    // Felt, older or newer, or a coat of silver paint over it.
    let felt = match st.h(7000) {
        t if t < 0.55 => pal.get("asphalt").mix(pal.get("parapet"), 0.25 + 0.25 * st.h(7001)),
        t if t < 0.85 => pal.get("roof_port_light").mix(pal.get("asphalt"), 0.35 * st.h(7001)),
        _ => pal.get("roof_port_brown").mix(pal.get("parapet"), 0.62),
    };
    let long = (0..ring.len()).max_by(|&i, &j| ring[i].dist(ring[(i + 1) % ring.len()]).total_cmp(&ring[j].dist(ring[(j + 1) % ring.len()]))).unwrap_or(0);
    let dir = ring[(long + 1) % ring.len()].sub(ring[long]).norm();
    // The wind leaves some roofs barer than others.
    let lies = 0.70 + 0.28 * st.h(7002);
    let field = Pen::new(Surface::Felt, lies, 0.25 + 0.5 * st.h(7003)).along(dir);
    s.pen = field;
    s.flat(ring, top, felt);
    parapet(s, st, ring);
    Deck { st, ring, from: ring[long], dir, field, felt }.furnish(s);
}

/// The wall round a flat roof: its coping, its inner face and the snow drifted on it.
fn parapet(s: &mut Soup, st: &Style, ring: &[P2]) {
    let pal = st.pal;
    let (top, n) = (st.top, ring.len());
    let (eave, thick) = (if st.central() { 0.42 } else { 0.17 }, 0.22);
    let lid = top + st.parapet + 0.06;
    // The corners of the coping, outer and inner, mitred.
    let corner = |i: usize, by: f32| {
        let (a, b, c) = (ring[(i + n - 1) % n], ring[i], ring[(i + 1) % n]);
        let (p, q) = (b.sub(a).norm().right(), c.sub(b).norm().right());
        let m = p.add(q).norm();
        let reach = if m.len() < 0.5 { 1.0 } else { (1.0 / m.dot(p).max(0.45)).min(2.2) };
        b.add((if m.len() < 0.5 { p } else { m }).mul(by * reach))
    };
    let outer: Vec<P2> = (0..n).map(|i| corner(i, eave)).collect();
    let inner: Vec<P2> = (0..n).map(|i| corner(i, -thick)).collect();
    let stone = pal.get("parapet").mix(st.trim, 0.35);
    let back = pal.get("parapet").mix(st.wall, 0.3);
    let drift = pal.get("snow");
    for i in 0..n {
        let j = (i + 1) % n;
        let len = ring[i].dist(ring[j]);
        if len < 0.05 {
            continue;
        }
        let outw = ring[j].sub(ring[i]).norm().right();
        s.pen(Surface::Concrete, 1.0, 0.8);
        s.quad([world(outer[i], lid), world(outer[j], lid), world(inner[j], lid), world(inner[i], lid)], [0.0, 1.0, 0.0], stone);
        if seen(outw) {
            s.quad([world(outer[i], lid - 0.13), world(outer[j], lid - 0.13), world(outer[j], lid), world(outer[i], lid)], world_dir(outw), stone);
            continue;
        }
        if !seen(outw.mul(-1.0)) {
            continue;
        }
        s.pen(Surface::Plaster, 0.0, 0.9);
        s.quad([world(inner[j], top), world(inner[i], top), world(inner[i], lid), world(inner[j], lid)], world_dir(outw.mul(-1.0)), back);
        // Blown into the corner between the two.
        if len > 3.0 {
            let dir = ring[j].sub(ring[i]).norm();
            let (a, b) = (inner[i].add(dir.mul(0.25)), inner[j].sub(dir.mul(0.25)));
            let parts = (len / 4.5).ceil().max(1.0) as u32;
            let at = |k: u32| a.lerp(b, k as f32 / parts as f32);
            let size = |k: u32| 0.30 + 0.70 * hash01(st.b.id, 7200 + i as u32 * 31 + k);
            s.pen(Surface::Snow, 1.0, 0.0);
            for k in 0..parts {
                let (p, q) = (at(k), at(k + 1));
                let (u, v) = (size(k), size(k + 1));
                let foot = |p: P2, u: f32| world(p.sub(outw.mul(1.5 * u)), top + 0.01);
                let up = |p: P2, u: f32| world(p, top + 0.42 * u);
                let d = world_dir(outw.mul(-1.0));
                s.quad([foot(q, v), foot(p, u), up(p, u), up(q, v)], [d[0] * 0.27, 0.963, d[2] * 0.27], drift);
            }
        }
    }
}

/// A flat roof to put things on.
struct Deck<'a> {
    st: &'a Style<'a>,
    ring: &'a [P2],
    from: P2,
    dir: P2,
    field: Pen,
    felt: Rgb,
}

impl Deck<'_> {
    /// How far inside the outline a place is; below nothing, outside.
    fn inside(&self, p: P2) -> f32 {
        if !point_in_ring(p, self.ring) {
            return -1.0;
        }
        let n = self.ring.len();
        (0..n).map(|i| p.dist(nearest_on_segment(p, self.ring[i], self.ring[(i + 1) % n]))).fold(f32::MAX, f32::min)
    }

    /// Everything on it stands on one grid along its longest wall, so nothing stands in
    /// anything else.
    fn furnish(&self, s: &mut Soup) {
        let st = self.st;
        let yaw = self.dir.y.atan2(self.dir.x);
        let inw = self.dir.right().mul(-1.0);
        const ALONG: f32 = 3.6;
        const IN: f32 = 3.3;
        let reach = |d: P2| self.ring.iter().map(|p| p.sub(self.from).dot(d)).fold((f32::MAX, f32::MIN), |a, v| (a.0.min(v), a.1.max(v)));
        let ((u0, u1), (v0, v1)) = (reach(self.dir), reach(inw));
        let (nu, nv) = (((u1 - u0) / ALONG).ceil() as i32, ((v1 - v0) / IN).ceil() as i32);
        let crown = crown_corner(self.ring).filter(|_| crown_drum(st.kind).is_some()).map(|c| c.0);
        let mut huts: Vec<P2> = Vec::new();
        for j in 0..nv {
            for i in 0..nu {
                let at = self.from.add(self.dir.mul(u0 + ALONG * (i as f32 + 0.5))).add(inw.mul(v0 + IN * (j as f32 + 0.5)));
                let room = self.inside(at);
                if room < 1.5 || crown.is_some_and(|c| c.dist(at) < 8.0) {
                    continue;
                }
                let seed = st.b.id.wrapping_mul(31).wrapping_add((j * 211 + i) as i64);
                let t = hash01(seed, 7300);
                let hut = st.flats() && i % 4 == 3 && j == nv / 2 && room > 3.4;
                if hut || (!st.flats() && huts.is_empty() && room > 3.8 && t < 0.25) {
                    self.hut(s, at, yaw, seed);
                    huts.push(at);
                    continue;
                }
                if huts.iter().any(|h| h.dist(at) < 3.4) {
                    continue;
                }
                if st.flats() {
                    match t {
                        t if t < 0.20 => self.flues(s, at, yaw, seed),
                        t if t < 0.30 && room > 2.3 => self.heater(s, at, seed),
                        t if t < 0.335 => self.dish(s, at, seed),
                        t if t < 0.375 => self.aerial(s, at, seed),
                        t if t < 0.43 => self.vent(s, at, seed),
                        _ => {}
                    }
                } else {
                    match t {
                        t if t < 0.10 && room > 2.0 => self.plant(s, at, yaw, seed),
                        t if t < 0.17 => self.vent(s, at, seed),
                        t if t < 0.21 => self.flues(s, at, yaw, seed),
                        t if t < 0.23 && room > 3.0 => self.tank(s, at, seed),
                        t if t < 0.26 => self.dish(s, at, seed),
                        t if t < 0.30 => self.skylight(s, at, yaw),
                        _ => {}
                    }
                }
            }
        }
    }

    /// Where something warm comes through the roof the snow has gone from round it.
    fn melted(&self, s: &mut Soup, at: P2, r: f32, seed: i64) {
        const SIDES: u32 = 10;
        let up = self.st.top + 0.012;
        let n = s.pos.len() as u32;
        let colour = crate::soup::linear(self.felt);
        let mut put = |p: P2, snow: f32| {
            s.pos.push(world(p, up));
            s.nor.push([0.0, 1.0, 0.0]);
            s.col.push(colour);
            s.uv.push(Pen { snow, ..self.field }.uv());
        };
        put(at, 0.1);
        for k in 0..SIDES {
            let a = k as f32 / SIDES as f32 * std::f32::consts::TAU;
            let d = P2::new(a.cos(), a.sin());
            let ragged = 0.7 + 0.5 * hash01(seed, 7400 + k);
            put(at.add(d.mul(r * 0.5 * ragged)), 0.34);
        }
        for k in 0..SIDES {
            let a = k as f32 / SIDES as f32 * std::f32::consts::TAU;
            put(at.add(P2::new(a.cos(), a.sin()).mul(r)), self.field.snow);
        }
        for k in 0..SIDES {
            let l = (k + 1) % SIDES;
            let (a, b) = (n + 1 + k, n + 1 + l);
            s.idx.extend([n, a, b, a, a + SIDES, b + SIDES, a, b + SIDES, b]);
        }
    }

    /// The flues of a stack of kitchens, side by side in a block of brick.
    fn flues(&self, s: &mut Soup, at: P2, yaw: f32, seed: i64) {
        let st = self.st;
        let pal = st.pal;
        let wide = 0.95 + 0.65 * hash01(seed, 7310);
        self.melted(s, at, 0.66 + wide * 0.42, seed);
        let c = if hash01(st.b.id, 7311) < 0.5 { pal.get("chimney_brick").mix(pal.get("parapet"), 0.2) } else { pal.get("parapet").mix(st.wall, 0.3) };
        s.pen(if hash01(st.b.id, 7311) < 0.5 { Surface::Brick } else { Surface::Plaster }, 0.0, 0.6);
        s.boxed(at, st.top, [wide, 0.62, 0.52], yaw, c);
        s.pen(Surface::Concrete, 0.9, 0.6);
        s.boxed(at, st.top + 0.74, [wide + 0.22, 0.09, 0.74], yaw, pal.get("parapet"));
        // Open at the sides under its lid.
        s.plain();
        s.boxed(at, st.top + 0.62, [wide - 0.06, 0.12, 0.46], yaw, pal.get("shopfront"));
    }

    /// A pipe with a cowl.
    fn vent(&self, s: &mut Soup, at: P2, seed: i64) {
        let pal = self.st.pal;
        self.melted(s, at, 0.5, seed);
        s.pen(Surface::Steel, 0.0, 0.7);
        let zinc = pal.get("shutter").mix(pal.get("lamp_post"), 0.3);
        let up = self.st.top;
        let tall = 0.55 + 0.45 * hash01(seed, 7320);
        s.boxed(at, up, [0.17, tall, 0.17], 0.6, zinc);
        s.pen(Surface::Steel, 0.9, 0.5);
        s.cone(at, up + tall, 0.24, 0.16, 6, zinc);
    }

    /// Where the stairs come out, or the lift's winding gear stands.
    fn hut(&self, s: &mut Soup, at: P2, yaw: f32, seed: i64) {
        let st = self.st;
        let pal = st.pal;
        let up = st.top;
        let size = [2.7, 2.15, 2.3];
        s.pen(st.of, 0.0, 0.8);
        s.boxed(at, up, size, yaw, st.wall.mix(pal.get("parapet"), 0.35));
        s.pen(Surface::Concrete, 1.0, 0.7);
        s.boxed(at, up + size[1], [size[0] + 0.36, 0.13, size[2] + 0.36], yaw, pal.get("parapet"));
        // Its door, in whichever side is seen.
        let (ax, ay) = (P2::new(yaw.cos(), yaw.sin()), P2::new(-yaw.sin(), yaw.cos()));
        let (d, half) = [(ax, size[0] * 0.5), (ay, size[2] * 0.5), (ax.mul(-1.0), size[0] * 0.5), (ay.mul(-1.0), size[2] * 0.5)]
            .into_iter()
            .max_by(|a, b| (a.0.x - a.0.y).total_cmp(&(b.0.x - b.0.y)))
            .unwrap();
        let along = P2::new(-d.y, d.x);
        let at = at.add(d.mul(half + 0.02));
        let p = |s: f32, h: f32| world(at.add(along.mul(s)), up + h);
        s.pen(Surface::Steel, 0.0, 0.8);
        s.pen.turn = 0;
        let door = pal.get(["roof_port_brown", "curtain_green", "lamp_post"][(hash01(seed, 7330) * 2.99) as usize]);
        s.quad([p(-0.42, 0.06), p(0.42, 0.06), p(0.42, 1.92), p(-0.42, 1.92)], world_dir(d), door);
    }

    /// A solar water heater: a row of glass tubes leaning south under their tank.
    fn heater(&self, s: &mut Soup, at: P2, seed: i64) {
        let st = self.st;
        let pal = st.pal;
        let up = st.top;
        let iron = pal.get("shutter").mix(pal.get("lamp_post"), 0.35);
        let east = P2::new(1.0, 0.0);
        let north = P2::new(0.0, 1.0);
        let (wide, deep, tall): (f32, f32, f32) = (1.15 + 0.5 * hash01(seed, 7340), 1.05, 1.15);
        let p = |e: f32, n: f32, h: f32| world(at.add(east.mul(e)).add(north.mul(n)), up + h);
        let l = (deep * deep + (tall - 0.25) * (tall - 0.25)).sqrt();
        let n = [0.0, deep / l, (tall - 0.25) / l];
        // Dark glass, with the light between the tubes.
        s.pen(Surface::Plain, 0.35, 0.0);
        s.quad([p(-wide * 0.5, -deep * 0.5, 0.25), p(wide * 0.5, -deep * 0.5, 0.25), p(wide * 0.5, deep * 0.5, tall), p(-wide * 0.5, deep * 0.5, tall)], n, pal.get("shopfront").mix(pal.get("plate_blue"), 0.22));
        let tubes = (wide / 0.17) as u32;
        s.plain();
        for k in 1..tubes {
            let e = -wide * 0.5 + wide * k as f32 / tubes as f32;
            s.quad([p(e - 0.018, -deep * 0.5, 0.262), p(e + 0.018, -deep * 0.5, 0.262), p(e + 0.018, deep * 0.5, tall + 0.012), p(e - 0.018, deep * 0.5, tall + 0.012)], n, iron);
        }
        for e in [-wide * 0.5, wide * 0.5] {
            s.beam(p(e, deep * 0.5, 0.0), p(e, deep * 0.5, tall), 0.05, iron);
            s.beam(p(e, -deep * 0.5, 0.0), p(e, -deep * 0.5, 0.25), 0.05, iron);
        }
        s.pen(Surface::Plain, 1.0, 0.0);
        s.boxed(at.add(north.mul(deep * 0.5 + 0.10)), up + tall - 0.12, [wide + 0.25, 0.38, 0.38], 0.0, pal.get("ac_white"));
    }

    fn dish(&self, s: &mut Soup, at: P2, seed: i64) {
        let st = self.st;
        let pal = st.pal;
        let up = st.top;
        let c = pal.get("ac_white").mix(pal.get("lamp_post"), 0.16 + 0.22 * hash01(seed, 7350));
        s.plain();
        s.beam(world(at, up), world(at, up + 0.50), 0.05, pal.get("rail_iron"));
        // It looks at the satellite, over the south.
        let look = P2::new(0.25 * (hash01(seed, 7351) - 0.5), -1.0).norm();
        let side = P2::new(-look.y, look.x);
        let (r, tilt) = (0.34 + 0.10 * hash01(seed, 7352), 0.52f32);
        let centre = world(at.add(look.mul(0.10)), up + 0.64);
        let n = world_dir(look.mul(tilt.cos()));
        let n = [n[0], tilt.sin(), n[2]];
        let (e, f) = (world_dir(side), world_dir(look.mul(-tilt.sin())));
        let f = [f[0], tilt.cos(), f[2]];
        const SIDES: u32 = 12;
        let rim = |k: u32, r: f32, out: f32| {
            let a = k as f32 / SIDES as f32 * std::f32::consts::TAU;
            [0, 1, 2].map(|i| centre[i] + r * (a.cos() * e[i] + a.sin() * f[i]) + out * n[i])
        };
        for k in 0..SIDES {
            // Hollow: every part of it turned a little toward its middle.
            let a = (k as f32 + 0.5) / SIDES as f32 * std::f32::consts::TAU;
            let lean = [0, 1, 2].map(|i| n[i] - 0.45 * (a.cos() * e[i] + a.sin() * f[i]));
            let l = (lean[0] * lean[0] + lean[1] * lean[1] + lean[2] * lean[2]).sqrt();
            s.tri([centre, rim(k, r, 0.09), rim(k + 1, r, 0.09)], lean.map(|v| v / l), c);
        }
        // What it gathers goes into the head, held up before it from the lower edge.
        let head = [0, 1, 2].map(|i| centre[i] + 0.30 * n[i] - 0.10 * f[i]);
        let low = rim(SIDES * 3 / 4, r * 0.96, 0.09);
        s.beam(low, head, 0.018, pal.get("rail_iron"));
        s.beam(head, [0, 1, 2].map(|i| head[i] + 0.07 * n[i]), 0.055, pal.get("shopfront"));
    }

    /// A television aerial, its arms along the wires' way to the mast.
    fn aerial(&self, s: &mut Soup, at: P2, seed: i64) {
        let up = self.st.top;
        let iron = self.st.pal.get("lamp_post");
        let tall = 2.0 + 1.3 * hash01(seed, 7360);
        let a = hash01(seed, 7361) * std::f32::consts::TAU;
        let (d, e) = (P2::new(a.cos(), a.sin()), P2::new(-a.sin(), a.cos()));
        s.plain();
        s.beam(world(at, up), world(at, up + tall), 0.045, iron);
        s.beam(world(at.sub(d.mul(0.5)), up + tall - 0.1), world(at.add(d.mul(0.6)), up + tall - 0.1), 0.03, iron);
        for k in 0..4 {
            let c = at.add(d.mul(-0.4 + 0.3 * k as f32));
            let half = 0.36 - 0.05 * k as f32;
            s.beam(world(c.sub(e.mul(half)), up + tall - 0.1), world(c.add(e.mul(half)), up + tall - 0.1), 0.022, iron);
        }
    }

    /// The outdoor half of a building's air conditioning: one or two big boxes, fans up.
    fn plant(&self, s: &mut Soup, at: P2, yaw: f32, seed: i64) {
        let st = self.st;
        let pal = st.pal;
        let up = st.top;
        let c = pal.get("ac_white").mix(pal.get("parapet"), 0.35 * hash01(seed, 7370));
        let ax = P2::new(yaw.cos(), yaw.sin());
        for k in 0..1 + (hash01(seed, 7371) * 1.99) as i32 {
            let at = at.add(ax.mul(-0.6 + 1.25 * k as f32));
            s.pen(Surface::Plain, 0.55, 0.0);
            s.boxed(at, up + 0.14, [1.1, 1.05, 0.85], yaw, c);
            s.plain();
            s.boxed(at, up, [1.0, 0.14, 0.75], yaw, pal.get("rail_iron"));
            let ring: Vec<P2> = (0..8).map(|k| k as f32 / 8.0 * std::f32::consts::TAU).map(|a| at.add(P2::new(a.cos(), a.sin()).mul(0.33))).collect();
            s.flat(&ring, up + 1.20, pal.get("shopfront"));
        }
    }

    fn tank(&self, s: &mut Soup, at: P2, seed: i64) {
        let st = self.st;
        let pal = st.pal;
        let up = st.top;
        let c = pal.get("shutter").mix(pal.get("roof_metal_blue"), 0.4 * hash01(seed, 7380));
        s.pen(Surface::Steel, 0.0, 0.5);
        let ring = |r: f32| -> Vec<P2> { (0..10).map(|k| (k as f32 / 10.0) * std::f32::consts::TAU).map(|a| at.add(P2::new(a.cos(), a.sin()).mul(r))).collect() };
        let r = ring(0.85);
        for k in 0..10 {
            let (a, b) = (r[k], r[(k + 1) % 10]);
            let n = a.add(b).mul(0.5).sub(at).norm();
            s.quad([world(a, up + 0.35), world(b, up + 0.35), world(b, up + 1.65), world(a, up + 1.65)], world_dir(n), c);
        }
        s.pen(Surface::Steel, 1.0, 0.5);
        s.cone(at, up + 1.65, 0.92, 0.28, 10, c);
        s.pen(Surface::Concrete, 0.8, 0.8);
        s.boxed(at, up, [1.5, 0.35, 1.5], 0.3, pal.get("parapet"));
    }

    fn skylight(&self, s: &mut Soup, at: P2, yaw: f32) {
        let pal = self.st.pal;
        let up = self.st.top;
        s.pen(Surface::Concrete, 0.8, 0.7);
        s.boxed(at, up, [1.9, 0.30, 1.1], yaw, pal.get("parapet"));
        s.pen(Surface::Plain, 0.45, 0.0);
        s.boxed(at, up + 0.30, [1.6, 0.06, 0.85], yaw, pal.get("glass_day").mix(pal.get("shopfront"), 0.3));
    }
}

/// Painted sheet on rafters: four slopes, or two and a gable at either end.
fn rafters(s: &mut Soup, st: &Style, q: [P2; 4]) {
    let pal = st.pal;
    let q = if q[0].dist(q[1]) >= q[1].dist(q[2]) { q } else { [q[1], q[2], q[3], q[0]] };
    let far = st.kind == Kind::FarBank;
    let (along, across) = (q[1].sub(q[0]).norm(), q[2].sub(q[1]).norm());
    let out = if far { 0.45 } else { 0.40 };
    let e = [
        q[0].sub(along.mul(out)).sub(across.mul(out)),
        q[1].add(along.mul(out)).sub(across.mul(out)),
        q[2].add(along.mul(out)).add(across.mul(out)),
        q[3].sub(along.mul(out)).add(across.mul(out)),
    ];
    let half = (e[0].dist(e[3]) + e[1].dist(e[2])) * 0.25;
    let long = (e[0].dist(e[1]) + e[2].dist(e[3])) * 0.5;
    // Never as steep as the camera looks down.
    let slope = (0.36 + 0.14 * st.h(7110)).min(3.2 / half);
    let eave = st.top + 0.03;
    let ridge = eave + half * slope;
    let gable = !st.flats() && st.h(7111) < 0.5 && long > half * 2.2;
    let inset = if gable { 0.0 } else { half.min(long * 0.5 - 0.05) };
    let mid = |a: P2, b: P2| a.lerp(b, 0.5);
    let (r0, r1) = (mid(e[0], e[3]).add(along.mul(inset)), mid(e[1], e[2]).sub(along.mul(inset)));
    let colour = pal.get(match (far, st.h(7000)) {
        (true, t) if t < 0.5 => "far_roof_red",
        (true, _) => "far_roof_grey_metal",
        (_, t) if t < 0.52 => "roof_metal_red",
        (_, t) if t < 0.86 => "roof_metal_blue",
        _ => "roof_port_brown",
    });
    let colour = colour.mix(pal.get("parapet"), 0.18 * st.h(7112));
    let rust = 0.15 + 0.55 * st.h(7113);
    let mut face = |ring: &[P2], up: &[f32]| {
        let p: Vec<[f32; 3]> = ring.iter().zip(up).map(|(p, h)| world(*p, *h)).collect();
        let (u, v) = ([0, 1, 2].map(|i| p[1][i] - p[0][i]), [0, 1, 2].map(|i| p[2][i] - p[0][i]));
        let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
        let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1.0e-6);
        let n = n.map(|c| c / l);
        // The sun gets at the south side first. World z is south.
        let lies = 0.95 - 0.30 * (n[2] * 2.2).clamp(0.0, 1.0) * (0.4 + 0.6 * st.h(7114));
        s.pen(Surface::Steel, lies, rust);
        if p.len() == 4 {
            s.quad([p[0], p[1], p[2], p[3]], n, colour);
        } else {
            s.tri([p[0], p[1], p[2]], n, colour);
        }
    };
    face(&[e[0], e[1], r1, r0], &[eave, eave, ridge, ridge]);
    face(&[e[2], e[3], r0, r1], &[eave, eave, ridge, ridge]);
    if !gable {
        face(&[e[1], e[2], r1], &[eave, eave, ridge]);
        face(&[e[3], e[0], r0], &[eave, eave, ridge]);
    } else {
        // The wall goes on up under the roof.
        for (a, b) in [(q[1], q[2]), (q[3], q[0])] {
            let d = b.sub(a).norm().right();
            let p = if seen(d) { SKIN } else { 0.0 };
            let (a, b) = (a.add(d.mul(p)), b.add(d.mul(p)));
            let m = mid(a, b);
            let foot = st.top;
            let rise = ridge - slope * 0.05;
            st.skin(s);
            s.tri([world(a, foot), world(b, foot), world(m, rise - 0.02)], world_dir(d), st.wall);
            if seen(d) && a.dist(b) > 6.0 && !far {
                let side = b.sub(a).norm();
                let at = |x: f32, h: f32| world(m.add(d.mul(0.01)).add(side.mul(x)), foot + h);
                let h = (rise - foot) * 0.22;
                s.window([at(-0.4, h), at(0.4, h), at(0.4, h + 0.62), at(-0.4, h + 0.62)], world_dir(d), pal.get("window_frame"), Window::Stair, false, 0.3, [0.0, 1.0, 0.0, 1.0]);
            }
        }
    }
    // The edge of the sheet, its gutter, the cap along the ridge and down the hips.
    let edge = colour.mix(pal.get("asphalt"), 0.3);
    for i in 0..4 {
        let (a, b) = (e[i], e[(i + 1) % 4]);
        let d = b.sub(a).norm().right();
        if !seen(d) {
            continue;
        }
        if gable && i % 2 == 1 {
            // Up one side of the gable and down the other.
            let m = if i == 1 { r1 } else { r0 };
            for (p, q) in [(a, m), (m, b)] {
                let (hp, hq) = (if p == m { ridge } else { eave }, if q == m { ridge } else { eave });
                s.pen(Surface::Plain, 0.0, 0.0);
                s.quad([world(p, hp - 0.17), world(q, hq - 0.17), world(q, hq), world(p, hp)], world_dir(d), edge);
            }
            continue;
        }
        s.pen(Surface::Plain, 0.0, 0.0);
        s.quad([world(a, eave - 0.15), world(b, eave - 0.15), world(b, eave), world(a, eave)], world_dir(d), edge);
        if !far {
            icicles(s, st, a, b, d, eave - 0.14, i as u32);
        }
    }
    let cap = colour.mix(pal.get("parapet"), 0.12);
    s.pen(Surface::Plain, 0.75, 0.0);
    s.beam(world(r0, ridge + 0.02), world(r1, ridge + 0.02), 0.16, cap);
    if !gable && !far {
        for (a, b) in [(e[0], r0), (e[3], r0), (e[1], r1), (e[2], r1)] {
            s.beam(world(a, eave + 0.02), world(b, ridge + 0.02), 0.12, cap);
        }
    }
    if far || r0.dist(r1) < 1.5 {
        return;
    }
    // Chimneys by the ridge, each with the snow gone from under it.
    let n = 1 + (r0.dist(r1) / 14.0) as u32;
    for k in 0..n {
        let t = (k as f32 + 0.3 + 0.4 * hash01(st.b.id, 7120 + k)) / n as f32;
        let side = if hash01(st.b.id, 7130 + k) < 0.5 { 1.0 } else { -1.0 };
        let off = 0.55;
        let at = r0.lerp(r1, t).add(across.mul(side * off));
        let up = ridge - off * slope - 0.25;
        s.pen(Surface::Brick, 0.0, 0.8);
        s.boxed(at, up, [0.62, 1.15, 0.50], along.y.atan2(along.x), pal.get("chimney_brick"));
        s.pen(Surface::Concrete, 0.8, 0.8);
        s.boxed(at, up + 1.15, [0.76, 0.09, 0.64], along.y.atan2(along.x), pal.get("parapet"));
    }
}

/// What hangs along an eave after a day of sun.
fn icicles(s: &mut Soup, st: &Style, a: P2, b: P2, out: P2, h: f32, key: u32) {
    let ice = st.pal.get("snow");
    if ice.is_none() {
        return;
    }
    let ice = ice.mix(st.pal.get("river_ice"), 0.55);
    let len = a.dist(b);
    let dir = b.sub(a).norm();
    let n = (len / 0.42) as u32;
    s.plain();
    for k in 0..n {
        let t = hash01(st.b.id, 7500 + key * 400 + k);
        if t > 0.42 {
            continue;
        }
        let x = len * (k as f32 + 0.2 + t) / n as f32;
        let (wide, long) = (0.030 + 0.035 * t, 0.12 + 1.15 * (0.42 - t));
        let p = a.add(dir.mul(x.min(len - 0.1))).add(out.mul(0.01));
        s.tri([world(p.sub(dir.mul(wide)), h), world(p, h - long), world(p.add(dir.mul(wide)), h)], world_dir(out), ice);
    }
}
