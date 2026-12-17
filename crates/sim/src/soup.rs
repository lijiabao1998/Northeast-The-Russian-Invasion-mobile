//! Triangle soup: the shape of something, ready for any renderer.
//!
//! World space is right-handed with y up. The map's east is +x and the map's
//! north is MINUS z. That minus is the difference between Heihe and its
//! mirror image, so it lives in exactly one function: `world`.

use crate::geom::P2;
use crate::look::Rgb;
use crate::surface::{Pen, Surface, Window};

#[derive(Clone, Debug, Default)]
pub struct Soup {
    pub pos: Vec<[f32; 3]>,
    pub nor: Vec<[f32; 3]>,
    /// Linear RGBA.
    pub col: Vec<[f32; 4]>,
    /// What each corner is made of and how worn and snowy it is there (Pen::uv).
    pub uv: Vec<[f32; 2]>,
    pub idx: Vec<u32>,
    /// What is drawn next is made of this.
    pub pen: Pen,
}

/// Which way a line comes to its corner `i`, and which way it goes on. One that comes back
/// to where it began has no ends.
pub fn bend(line: &[P2], i: usize) -> (P2, P2) {
    let last = line.len() - 1;
    let way = |k: usize| line[k + 1].sub(line[k]).norm();
    let round = last > 2 && line[0].dist(line[last]) < 0.05;
    let before = if i > 0 { way(i - 1) } else if round { way(last - 1) } else { way(0) };
    (before, if i < last { way(i) } else if round { way(0) } else { before })
}

/// Map metres (x east, y north) and a height, as a point in the world.
pub fn world(p: P2, up: f32) -> [f32; 3] {
    [p.x, up, -p.y]
}

/// A flat map direction as a world direction.
pub fn world_dir(d: P2) -> [f32; 3] {
    [d.x, 0.0, -d.y]
}

fn to_linear(c: f32) -> f32 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

pub fn linear(c: Rgb) -> [f32; 4] {
    [to_linear(c.r), to_linear(c.g), to_linear(c.b), 1.0]
}

/// Sums with places and directions in the world.
pub(crate) mod v3 {
    pub type V = [f32; 3];

    pub fn add(a: V, b: V) -> V {
        [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
    }

    pub fn times(a: V, k: f32) -> V {
        a.map(|v| v * k)
    }

    pub fn dot(a: V, b: V) -> f32 {
        a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
    }

    pub fn cross(a: V, b: V) -> V {
        [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
    }

    pub fn norm(a: V) -> V {
        times(a, 1.0 / dot(a, a).sqrt().max(1e-6))
    }
}
use v3::{add, cross, dot, norm, times, V};

impl Soup {
    pub fn triangles(&self) -> usize {
        self.idx.len() / 3
    }

    /// What follows is made of `of`, with this much snow lying on it and this worn.
    pub fn pen(&mut self, of: Surface, snow: f32, wear: f32) -> &mut Soup {
        self.pen = Pen::new(of, snow, wear);
        self
    }

    /// What follows is in one flat colour: ironwork, cloth, frames, signs.
    pub fn plain(&mut self) -> &mut Soup {
        self.pen = Pen::default();
        self
    }

    /// Four corners, counter-clockwise seen from the side the normal points to.
    pub fn quad(&mut self, corners: [[f32; 3]; 4], normal: [f32; 3], colour: Rgb) {
        self.quad_uv(corners, normal, colour, [self.pen.uv(); 4]);
    }

    pub fn quad_uv(&mut self, corners: [[f32; 3]; 4], normal: [f32; 3], colour: Rgb, uv: [[f32; 2]; 4]) {
        if colour.is_none() {
            return;
        }
        let base = self.pos.len() as u32;
        let c = linear(colour);
        for i in 0..4 {
            self.pos.push(corners[i]);
            self.nor.push(normal);
            self.col.push(c);
            self.uv.push(uv[i]);
        }
        self.idx.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    /// Part of a window: `part` is (left, right, bottom, top) of the whole, 0 to 1.
    /// `frame` is the colour of its frame. `seed`, 0 to 1, settles what hangs in it and
    /// who lives behind it, the same for every part of one window.
    pub fn window(&mut self, corners: [[f32; 3]; 4], normal: [f32; 3], frame: Rgb, kind: Window, lit: bool, seed: f32, part: [f32; 4]) {
        let [l, r, b, t] = part;
        let pen = |s: f32, h: f32| Pen { of: if lit { Surface::Lit } else { Surface::Glass }, snow: h, wear: s, turn: kind as u8 }.uv();
        self.quad_uv(corners, normal, frame, [pen(l, b), pen(r, b), pen(r, t), pen(l, t)]);
        let n = self.col.len();
        if !frame.is_none() {
            for c in &mut self.col[n - 4..] {
                c[3] = seed.clamp(0.0, 1.0);
            }
        }
    }

    /// A shop's board, or a side of one. `words`: which of the sheet of them the game
    /// makes is on it (facade::TRADES, DOWN, HOUSE), or facade::BLANK. `ink`: white,
    /// gold or red. `lit`: it is a box of light after dark. `style`, 0 to 3: a printed
    /// sheet, one in a frame, raised letters, a string of lights round it.
    pub fn sign(&mut self, corners: [[f32; 3]; 4], normal: [f32; 3], colour: Rgb, words: u8, ink: u8, lit: bool, style: u8) {
        let pen = |s: f32, h: f32| Pen { of: Surface::Sign, snow: h, wear: s, turn: words }.uv();
        self.quad_uv(corners, normal, colour, [pen(0.0, 0.0), pen(1.0, 0.0), pen(1.0, 1.0), pen(0.0, 1.0)]);
        let n = self.col.len();
        if !colour.is_none() {
            let code = f32::from(ink.min(3)) + 4.0 * f32::from(u8::from(lit)) + 8.0 * f32::from(style.min(3));
            for c in &mut self.col[n - 4..] {
                c[3] = (code + 0.5) / 32.0;
            }
        }
    }

    /// Four corners as `quad`, each worn as much as `wear` says: dirt running down from
    /// a sill, a kerb rubbed along its edge.
    pub fn quad_worn(&mut self, corners: [[f32; 3]; 4], normal: [f32; 3], colour: Rgb, wear: [f32; 4]) {
        let uv = wear.map(|w| Pen { wear: w, ..self.pen }.uv());
        self.quad_uv(corners, normal, colour, uv);
    }

    pub fn tri(&mut self, corners: [[f32; 3]; 3], normal: [f32; 3], colour: Rgb) {
        if colour.is_none() {
            return;
        }
        let base = self.pos.len() as u32;
        let c = linear(colour);
        for corner in corners {
            self.pos.push(corner);
            self.nor.push(normal);
            self.col.push(c);
            self.uv.push(self.pen.uv());
        }
        self.idx.extend_from_slice(&[base, base + 1, base + 2]);
    }

    /// A flat polygon at one height, facing up. `ring` is counter-clockwise on the map.
    pub fn flat(&mut self, ring: &[P2], up: f32, colour: Rgb) {
        if colour.is_none() {
            return;
        }
        let base = self.pos.len() as u32;
        let c = linear(colour);
        for p in ring {
            self.pos.push(world(*p, up));
            self.nor.push([0.0, 1.0, 0.0]);
            self.col.push(c);
            self.uv.push(self.pen.uv());
        }
        for t in crate::geom::triangulate(ring) {
            self.idx.extend_from_slice(&[base + t[0], base + t[1], base + t[2]]);
        }
    }

    /// A strip of ground along a line: a road, a pavement, a painted stripe.
    pub fn ribbon(&mut self, line: &[P2], width: f32, up: f32, colour: Rgb) {
        let Pen { snow, wear, .. } = self.pen;
        self.laid(line, &[(-width * 0.5, snow, wear), (width * 0.5, snow, wear)], up, colour);
    }

    /// The same, with more edges than its two. `across`, from left to right: how far to
    /// the right of the line each is, how much snow lies there and how worn it is.
    pub fn laid(&mut self, line: &[P2], across: &[(f32, f32, f32)], up: f32, colour: Rgb) {
        if colour.is_none() || line.len() < 2 || across.len() < 2 {
            return;
        }
        let c = linear(colour);
        let base = self.pos.len() as u32;
        let n = across.len() as u32;
        for i in 0..line.len() {
            let (before, after) = bend(line, i);
            let along = before.add(after).norm();
            let along = if along.len() < 0.5 { before } else { along };
            let side = along.right();
            // Mitre, capped so a sharp bend does not shoot a spike across the map.
            let scale = (1.0 / along.dot(before).max(0.5)).min(2.0);
            for &(x, snow, wear) in across {
                self.pos.push(world(line[i].add(side.mul(x * scale)), up));
                self.nor.push([0.0, 1.0, 0.0]);
                self.col.push(c);
                self.uv.push(Pen { snow, wear, ..self.pen }.uv());
            }
        }
        for i in 0..(line.len() as u32 - 1) {
            for j in 0..n - 1 {
                let a = base + i * n + j;
                // left, right, next-left, next-right, wound to face up
                self.idx.extend_from_slice(&[a, a + 1, a + n, a + 1, a + n + 1, a + n]);
            }
        }
    }

    /// An upright box standing on the map at `at`, turned by `yaw` radians
    /// (counter-clockwise on the map, 0 = long side along east).
    pub fn boxed(&mut self, at: P2, base_up: f32, size: [f32; 3], yaw: f32, colour: Rgb) {
        if colour.is_none() {
            return;
        }
        let (sx, sy, sz) = (size[0] * 0.5, size[1], size[2] * 0.5);
        let ax = P2::new(yaw.cos(), yaw.sin());
        let ay = P2::new(-yaw.sin(), yaw.cos());
        let corner = |u: f32, v: f32| at.add(ax.mul(u * sx)).add(ay.mul(v * sz));
        let ring = [corner(-1.0, -1.0), corner(1.0, -1.0), corner(1.0, 1.0), corner(-1.0, 1.0)];
        for i in 0..4 {
            let a = ring[i];
            let b = ring[(i + 1) % 4];
            let n = b.sub(a).norm().right();
            self.quad(
                [world(a, base_up), world(b, base_up), world(b, base_up + sy), world(a, base_up + sy)],
                world_dir(n),
                colour,
            );
        }
        self.flat(&ring, base_up + sy, colour);
    }

    /// `boxed` with its upper edges cut off, `cut` metres of them: dressed stone, which
    /// catches the light along them.
    pub fn block(&mut self, at: P2, base_up: f32, size: [f32; 3], yaw: f32, cut: f32, colour: Rgb) {
        if colour.is_none() {
            return;
        }
        let ax = P2::new(yaw.cos(), yaw.sin());
        let ay = P2::new(-yaw.sin(), yaw.cos());
        let ring = |k: f32| {
            [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(u, v): (f32, f32)| at.add(ax.mul(u * (size[0] * 0.5 - k))).add(ay.mul(v * (size[2] * 0.5 - k))))
        };
        let (wide, top) = (ring(0.0), ring(cut));
        let (shoulder, up) = (base_up + size[1] - cut, base_up + size[1]);
        for i in 0..4 {
            let j = (i + 1) % 4;
            let n = world_dir(wide[j].sub(wide[i]).norm().right());
            self.quad([world(wide[i], base_up), world(wide[j], base_up), world(wide[j], shoulder), world(wide[i], shoulder)], n, colour);
            let slant = norm([n[0], 1.0, n[2]]);
            self.quad([world(wide[i], shoulder), world(wide[j], shoulder), world(top[j], up), world(top[i], up)], slant, colour);
        }
        self.flat(&top, up, colour);
    }

    /// Something turned on a lathe, standing at `at`: `profile` is how high and how far
    /// from its middle, from its foot up. Round to the light, but for the edges where the
    /// profile itself turns sharply. Draw it plain: a pattern needs flat faces.
    pub fn turned(&mut self, at: P2, profile: &[(f32, f32)], sides: usize, colour: Rgb) {
        self.revolved(at, profile, sides, 0.0, true, colour);
    }

    /// The same with flat sides, its first corner at `start` radians (counter-clockwise
    /// from east).
    pub fn faceted(&mut self, at: P2, profile: &[(f32, f32)], sides: usize, start: f32, colour: Rgb) {
        self.revolved(at, profile, sides, start, false, colour);
    }

    fn revolved(&mut self, at: P2, profile: &[(f32, f32)], sides: usize, start: f32, round: bool, colour: Rgb) {
        if colour.is_none() || profile.len() < 2 {
            return;
        }
        let (c, uv) = (linear(colour), self.pen.uv());
        // Which way each stretch of it faces: outward, and up.
        let faces: Vec<(f32, f32)> = profile
            .windows(2)
            .map(|w| {
                let (dh, dr) = (w[1].0 - w[0].0, w[1].1 - w[0].1);
                let l = dh.hypot(dr).max(1e-6);
                (dh / l, -dr / l)
            })
            .collect();
        for (k, &(o, u)) in faces.iter().enumerate() {
            let soft = |next: Option<&(f32, f32)>| match next {
                Some(&(o2, u2)) if round && o * o2 + u * u2 > 0.6 => {
                    let l = (o + o2).hypot(u + u2);
                    ((o + o2) / l, (u + u2) / l)
                }
                _ => (o, u),
            };
            let ends = [soft(k.checked_sub(1).and_then(|j| faces.get(j))), soft(faces.get(k + 1))];
            for i in 0..sides {
                let turn = |i: f32| start + i / sides as f32 * std::f32::consts::TAU;
                let (a, b) = (turn(i as f32), turn(i as f32 + 1.0));
                let base = self.pos.len() as u32;
                for (end, angle) in [(0, a), (0, b), (1, b), (1, a)] {
                    let (h, r) = profile[k + end];
                    let (out, up) = ends[end];
                    let n = if round { angle } else { (a + b) * 0.5 };
                    self.pos.push(world(at.add(P2::new(angle.cos(), angle.sin()).mul(r)), h));
                    self.nor.push([n.cos() * out, up, -n.sin() * out]);
                    self.col.push(c);
                    self.uv.push(uv);
                }
                if profile[k].1 > 1e-4 {
                    self.idx.extend([base, base + 1, base + 2]);
                }
                if profile[k + 1].1 > 1e-4 {
                    self.idx.extend([base, base + 2, base + 3]);
                }
            }
        }
    }

    /// A round bar bent along `line`, with its radius at each point: a rail, a bracket, a
    /// blown-up arch. `colour` is that of each stretch of it from point to point.
    pub fn pipe(&mut self, line: &[(V, f32)], sides: usize, colour: impl Fn(usize) -> Rgb) {
        if line.len() < 2 || colour(0).is_none() {
            return;
        }
        let uv = self.pen.uv();
        let last = line.len() - 1;
        let way = |k: usize| norm(add(line[(k + 1).min(last)].0, times(line[k.saturating_sub(1)].0, -1.0)));
        let mut u = if way(0)[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] };
        let rings: Vec<Vec<(V, V)>> = line
            .iter()
            .enumerate()
            .map(|(k, &(p, r))| {
                let d = way(k);
                // Carried along from ring to ring, so that it does not twist.
                u = norm(add(u, times(d, -dot(u, d))));
                let v = cross(d, u);
                (0..=sides)
                    .map(|i| {
                        let a = (i as f32 - 0.5) / sides as f32 * std::f32::consts::TAU;
                        let n = add(times(u, a.cos()), times(v, a.sin()));
                        (add(p, times(n, r)), n)
                    })
                    .collect()
            })
            .collect();
        for i in 0..sides {
            let end = |soup: &mut Soup, k: usize, c: Rgb| {
                for (p, n) in [rings[k][i], rings[k][i + 1]] {
                    soup.pos.push(p);
                    soup.nor.push(n);
                    soup.col.push(linear(c));
                    soup.uv.push(uv);
                }
                soup.pos.len() as u32 - 2
            };
            let mut before: Option<(Rgb, u32)> = None;
            for k in 0..last {
                let c = colour(k);
                let a = match before {
                    Some((same, a)) if same == c => a,
                    _ => end(self, k, c),
                };
                let b = end(self, k + 1, c);
                self.idx.extend([a, a + 1, b + 1, a, b + 1, b]);
                before = Some((c, b));
            }
        }
    }

    /// A straight round bar.
    pub fn rod(&mut self, a: V, b: V, r: f32, sides: usize, colour: Rgb) {
        self.pipe(&[(a, r), (b, r)], sides, |_| colour);
    }

    /// A moulding along a line on the map: a wall, a kerb, a coping. `profile` is how far
    /// to the right of the line and how high, from the foot of its right side up and over.
    pub fn sweep(&mut self, line: &[P2], profile: &[(f32, f32)], colour: Rgb) {
        if line.len() < 2 {
            return;
        }
        let edge: Vec<P2> = (0..line.len())
            .map(|i| {
                let before = if i > 0 { line[i].sub(line[i - 1]).norm() } else { line[1].sub(line[0]).norm() };
                let after = if i + 1 < line.len() { line[i + 1].sub(line[i]).norm() } else { before };
                let along = before.add(after).norm();
                along.right().mul((1.0 / along.dot(before).max(0.5)).min(2.0))
            })
            .collect();
        for (i, w) in line.windows(2).enumerate() {
            for p in profile.windows(2) {
                let at = |end: usize, (x, up): (f32, f32)| world(w[end].add(edge[i + end].mul(x)), up);
                let q = [at(0, p[0]), at(1, p[0]), at(1, p[1]), at(0, p[1])];
                self.panel(q, colour);
            }
        }
    }

    /// Four corners in one plane, counter-clockwise seen from outside: which way it faces
    /// is worked out from them.
    pub fn panel(&mut self, q: [V; 4], colour: Rgb) {
        let n = cross(add(q[2], times(q[0], -1.0)), add(q[3], times(q[1], -1.0)));
        if dot(n, n) > 1e-12 {
            self.quad(q, norm(n), colour);
        }
    }

    /// A wire from `a` to `b`: too thin to have sides, it is one strip turned to where the
    /// camera stands.
    pub fn thread(&mut self, a: V, b: V, thick: f32, colour: Rgb) {
        let eye = norm(crate::cutaway::EYE_OFFSET);
        let d = add(b, times(a, -1.0));
        let side = cross(eye, d);
        if dot(side, side) < 1e-8 {
            return;
        }
        let n = norm(add(eye, times(d, -dot(eye, d) / dot(d, d))));
        let (side, back) = (times(norm(side), thick * 0.5), times(norm(side), -thick * 0.5));
        self.quad([add(a, back), add(b, back), add(b, side), add(a, side)], n, colour);
    }

    /// A cone or a pyramid on a ring: a spire, a dome made of facets.
    pub fn cone(&mut self, centre: P2, base_up: f32, radius: f32, height: f32, sides: usize, colour: Rgb) {
        self.cone_turned(centre, base_up, radius, height, sides, 0.0, colour);
    }

    /// `cone`, with its first corner at `start` radians (counter-clockwise from east).
    pub fn cone_turned(&mut self, centre: P2, base_up: f32, radius: f32, height: f32, sides: usize, start: f32, colour: Rgb) {
        if colour.is_none() {
            return;
        }
        let tip = world(centre, base_up + height);
        for i in 0..sides {
            let a0 = start + i as f32 / sides as f32 * std::f32::consts::TAU;
            let a1 = start + (i + 1) as f32 / sides as f32 * std::f32::consts::TAU;
            let p0 = centre.add(P2::new(a0.cos(), a0.sin()).mul(radius));
            let p1 = centre.add(P2::new(a1.cos(), a1.sin()).mul(radius));
            let mid = P2::new(((a0 + a1) * 0.5).cos(), ((a0 + a1) * 0.5).sin());
            let slope = radius / height.max(0.01);
            let n = [mid.x, slope, -mid.y];
            let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
            self.tri([world(p0, base_up), world(p1, base_up), tip], [n[0] / l, n[1] / l, n[2] / l], colour);
        }
    }

    /// Every triangle, as its three corners in the world.
    pub fn triangle_list(&self) -> Vec<[[f32; 3]; 3]> {
        self.idx.chunks(3).map(|t| [self.pos[t[0] as usize], self.pos[t[1] as usize], self.pos[t[2] as usize]]).collect()
    }

    /// A square-section bar from 3D world point `a` to `b`, `thick` metres across.
    pub fn beam(&mut self, a: [f32; 3], b: [f32; 3], thick: f32, colour: Rgb) {
        if colour.is_none() {
            return;
        }
        let delta = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let len = (delta[0] * delta[0] + delta[1] * delta[1] + delta[2] * delta[2]).sqrt();
        if len < 1.0e-4 || thick <= 0.0 {
            return;
        }
        let d = [delta[0] / len, delta[1] / len, delta[2] / len];
        let up = if d[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] };
        let cross = |p: [f32; 3], q: [f32; 3]| [p[1] * q[2] - p[2] * q[1], p[2] * q[0] - p[0] * q[2], p[0] * q[1] - p[1] * q[0]];
        let raw_u = cross(up, d);
        let ul = (raw_u[0] * raw_u[0] + raw_u[1] * raw_u[1] + raw_u[2] * raw_u[2]).sqrt();
        if ul < 1.0e-6 {
            return;
        }
        let u = [raw_u[0] / ul, raw_u[1] / ul, raw_u[2] / ul];
        let v = cross(d, u);
        let r = thick * 0.5;
        let ring = |p: [f32; 3]| -> [[f32; 3]; 4] {
            let pt = |su: f32, sv: f32| [p[0] + u[0] * su * r + v[0] * sv * r, p[1] + u[1] * su * r + v[1] * sv * r, p[2] + u[2] * su * r + v[2] * sv * r];
            [pt(-1.0, -1.0), pt(1.0, -1.0), pt(1.0, 1.0), pt(-1.0, 1.0)]
        };
        let ca = ring(a);
        let cb = ring(b);
        self.quad([ca[0], ca[1], cb[1], cb[0]], [-v[0], -v[1], -v[2]], colour);
        self.quad([ca[1], ca[2], cb[2], cb[1]], u, colour);
        self.quad([ca[2], ca[3], cb[3], cb[2]], v, colour);
        self.quad([ca[3], ca[0], cb[0], cb[3]], [-u[0], -u[1], -u[2]], colour);
        self.quad([ca[3], ca[2], ca[1], ca[0]], [-d[0], -d[1], -d[2]], colour);
        self.quad([cb[0], cb[1], cb[2], cb[3]], d, colour);
    }

    /// Split into `cell` x `cell` metre buckets by triangle centroid so Bevy can frustum-cull off-screen geometry.
    pub fn chunks(&self, cell: f32) -> Vec<Soup> {
        let mut map: std::collections::BTreeMap<(i32, i32), Soup> = std::collections::BTreeMap::new();
        let inv = if cell > 0.0 { 1.0 / (3.0 * cell) } else { 1.0 / 360.0 };
        // Keep the last destination per source index. Never weld coincident
        // vertices with different normals, paint or UVs. Returning to an old
        // cell may copy one vertex again but can never reference another cell.
        let mut remap = vec![(0, 0, u32::MAX); self.pos.len()];
        for t in self.idx.chunks_exact(3) {
            let (i0, i1, i2) = (t[0] as usize, t[1] as usize, t[2] as usize);
            let (p0, p1, p2) = (self.pos[i0], self.pos[i1], self.pos[i2]);
            let cx = ((p0[0] + p1[0] + p2[0]) * inv).floor() as i32;
            let cz = ((p0[2] + p1[2] + p2[2]) * inv).floor() as i32;
            let bucket = map.entry((cx, cz)).or_default();
            for i in [i0, i1, i2] {
                let slot = &mut remap[i];
                if slot.2 == u32::MAX || (slot.0, slot.1) != (cx, cz) {
                    *slot = (cx, cz, bucket.pos.len() as u32);
                    bucket.pos.push(self.pos[i]);
                    bucket.nor.push(self.nor[i]);
                    bucket.col.push(self.col[i]);
                    bucket.uv.push(self.uv[i]);
                }
                bucket.idx.push(slot.2);
            }
        }
        map.into_values().filter(|s| s.triangles() > 0).collect()
    }

    /// How many of its triangles are windows: (dark, lit).
    pub fn windows(&self) -> (usize, usize) {
        let of = |s: Surface| self.idx.chunks_exact(3).filter(|t| self.uv[t[0] as usize][0] as u8 == s as u8).count();
        (of(Surface::Glass), of(Surface::Lit))
    }

    /// Under a roof: no rain on anything drawn since it had `from` corners, and no puddles
    /// there. The shader reads it in what an opaque colour has no other use for.
    pub fn roofed(&mut self, from: usize) {
        for c in &mut self.col[from..] {
            c[3] = 0.0;
        }
    }

    pub fn append(&mut self, other: &Soup) {
        let base = self.pos.len() as u32;
        self.pos.extend_from_slice(&other.pos);
        self.nor.extend_from_slice(&other.nor);
        self.col.extend_from_slice(&other.col);
        self.uv.extend_from_slice(&other.uv);
        self.idx.extend(other.idx.iter().map(|i| i + base));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn north_is_minus_z_and_the_world_is_not_mirrored() {
        // East, north, up on the map must stay a right-handed set in the world.
        let e = world(P2::new(1.0, 0.0), 0.0);
        let n = world(P2::new(0.0, 1.0), 0.0);
        let up = [0.0, 1.0, 0.0];
        let cross = [e[1] * n[2] - e[2] * n[1], e[2] * n[0] - e[0] * n[2], e[0] * n[1] - e[1] * n[0]];
        assert_eq!(n, [0.0, 0.0, -1.0]);
        assert!((cross[0] - up[0]).abs() < 1.0e-6 && (cross[1] - up[1]).abs() < 1.0e-6 && (cross[2] - up[2]).abs() < 1.0e-6);
    }

    #[test]
    fn a_box_faces_outward() {
        let mut s = Soup::default();
        s.boxed(P2::new(0.0, 0.0), 0.0, [2.0, 3.0, 2.0], 0.0, Rgb { r: 1.0, g: 1.0, b: 1.0 });
        // Every triangle's winding must agree with its stored normal.
        for t in s.idx.chunks(3) {
            let (a, b, c) = (s.pos[t[0] as usize], s.pos[t[1] as usize], s.pos[t[2] as usize]);
            let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
            let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
            let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
            let stored = s.nor[t[0] as usize];
            assert!(n[0] * stored[0] + n[1] * stored[1] + n[2] * stored[2] > 0.0);
        }
        assert_eq!(s.triangles(), 10);
    }

    /// Everything that is turned, bent or cut from stone shows its outside.
    #[test]
    fn round_things_face_outward() {
        let grey = Rgb { r: 0.5, g: 0.5, b: 0.5 };
        let mut s = Soup::default();
        // A ball, a step, a ring with a hollow under it.
        s.turned(P2::new(3.0, -2.0), &[(0.0, 0.0), (0.1, 0.3), (0.4, 0.5), (0.7, 0.3), (0.8, 0.0)], 9, grey);
        s.faceted(P2::new(-3.0, 4.0), &[(0.0, 1.0), (0.3, 1.0), (0.3, 0.6), (0.9, 0.5), (0.9, 0.0)], 8, 0.4, grey);
        s.block(P2::new(0.0, 0.0), 0.5, [2.0, 1.0, 0.6], 0.7, 0.05, grey);
        s.pipe(&[([0.0, 1.0, 0.0], 0.1), ([1.0, 1.2, 0.3], 0.2), ([1.5, 2.2, 0.1], 0.1)], 7, |_| grey);
        s.sweep(&[P2::new(0.0, 0.0), P2::new(4.0, 0.5), P2::new(7.0, 4.0)], &[(0.2, 0.0), (0.2, 1.0), (-0.2, 1.0), (-0.2, 0.0)], grey);
        s.thread([0.0, 5.0, 0.0], [4.0, 5.5, 1.0], 0.02, grey);
        assert!(s.triangles() > 100);
        // The wall just swept stands to the right of its line first: that side looks south.
        let mut wall = Soup::default();
        wall.sweep(&[P2::new(0.0, 0.0), P2::new(4.0, 0.0)], &[(0.2, 0.0), (0.2, 1.0), (-0.2, 1.0), (-0.2, 0.0)], grey);
        assert_eq!([wall.nor[0], wall.nor[4], wall.nor[8]], [[0.0, 0.0, 1.0], [0.0, 1.0, 0.0], [0.0, 0.0, -1.0]]);
        for t in s.idx.chunks(3) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| s.pos[i as usize]);
            let n = cross(add(b, times(a, -1.0)), add(c, times(a, -1.0)));
            for i in t {
                let stored = s.nor[*i as usize];
                assert!((dot(stored, stored) - 1.0).abs() < 1e-3, "{stored:?}");
                assert!(dot(n, stored) > 0.0, "{a:?} {b:?} {c:?} {stored:?}");
            }
        }
    }

    #[test]
    fn a_beam_faces_outward() {
        let mut s = Soup::default();
        s.beam([1.0, 2.0, 3.0], [5.0, 7.0, -2.0], 0.4, Rgb { r: 0.2, g: 0.5, b: 0.6 });
        s.beam([0.0, 0.0, 0.0], [0.0, 4.0, 0.0], 0.3, Rgb { r: 0.8, g: 0.2, b: 0.2 });
        for t in s.idx.chunks(3) {
            let (a, b, c) = (s.pos[t[0] as usize], s.pos[t[1] as usize], s.pos[t[2] as usize]);
            let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
            let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
            let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
            let stored = s.nor[t[0] as usize];
            assert!(n[0] * stored[0] + n[1] * stored[1] + n[2] * stored[2] > 0.0);
        }
        assert_eq!(s.triangles(), 24);
    }

    #[test]
    fn chunks_preserve_every_corner_across_seams_and_cell_changes() {
        let mut s = Soup::default();
        for value in [0.25, 0.75] {
            s.quad_uv(
                [[-3., 0., 0.], [3., 0., 0.], [3., 0., 1.], [-3., 0., 1.]],
                [0., 1., 0.],
                Rgb { r: value, g: 0., b: 0. },
                [[value, 1.]; 4],
            );
        }
        let corners = |s: &Soup| {
            s.idx.iter().map(|&i| {
                let j = i as usize;
                (s.pos[j], s.nor[j], s.col[j], s.uv[j])
            }).collect::<Vec<_>>()
        };
        let mut expected = corners(&s);
        let parts = s.chunks(1.);
        assert_eq!(parts.len(), 2);
        for part in &parts {
            for corner in corners(part) {
                let i = expected.iter().position(|c| c == &corner).unwrap();
                expected.swap_remove(i);
            }
        }
        assert!(expected.is_empty());
        for p in &mut s.pos { p[0] += 10.; }
        let same = s.chunks(120.);
        assert_eq!(same[0].pos.len(), 8);
        assert_eq!(corners(&same[0]), corners(&s));
    }

    #[test]
    fn chunks_keep_every_triangle() {
        let mut s = Soup::default();
        s.boxed(P2::new(-180.0, 30.0), 0.0, [2.0, 2.0, 2.0], 0.0, Rgb { r: 1.0, g: 1.0, b: 1.0 });
        s.boxed(P2::new(250.0, -200.0), 0.0, [2.0, 2.0, 2.0], 0.0, Rgb { r: 0.5, g: 0.5, b: 0.5 });
        let parts = s.chunks(120.0);
        assert_eq!(parts.len(), 2);
        let total: usize = parts.iter().map(|p| p.triangles()).sum();
        assert_eq!(total, s.triangles());
    }
}
