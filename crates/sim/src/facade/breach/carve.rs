//! Taking pieces out of a drawn building.

use super::super::*;
use super::{Span, HANGS};
use crate::surface::Pen;

/// A wall as a frame of its own: along it, up it, out of it.
#[derive(Clone, Copy)]
pub struct Frame {
    pub a: P2,
    pub dir: P2,
    pub out: P2,
}

impl Frame {
    pub fn new(a: P2, c: P2) -> Frame {
        let dir = c.sub(a).norm();
        Frame { a, dir, out: dir.right() }
    }

    /// How far along the wall a line from the camera goes while it goes a metre in.
    pub fn slant(&self) -> f32 {
        (self.dir.y - self.dir.x) / (self.out.x - self.out.y).max(0.2)
    }

    pub fn of(&self, v: [f32; 3]) -> [f32; 3] {
        let d = P2::new(v[0], -v[2]).sub(self.a);
        [d.dot(self.dir), v[1], d.dot(self.out)]
    }
}

/// A box in that frame.
#[derive(Clone, Copy, Debug)]
pub struct Volume {
    pub lo: [f32; 3],
    pub hi: [f32; 3],
}

impl Volume {
    pub fn new(s: Span, h: Span, p: Span) -> Volume {
        Volume { lo: [s.0, h.0, p.0], hi: [s.1, h.1, p.1] }
    }

    fn apart(&self, lo: [f32; 3], hi: [f32; 3]) -> bool {
        (0..3).any(|k| lo[k] >= self.hi[k] || hi[k] <= self.lo[k])
    }
}

pub fn bounds(points: impl IntoIterator<Item = [f32; 3]>) -> ([f32; 3], [f32; 3]) {
    let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
    for p in points {
        for k in 0..3 {
            lo[k] = lo[k].min(p[k]);
            hi[k] = hi[k].max(p[k]);
        }
    }
    (lo, hi)
}

/// One corner of a piece that is being cut up.
#[derive(Clone, Copy)]
struct Corner {
    q: [f32; 3],
    pos: [f32; 3],
    col: [f32; 4],
    uv: [f32; 2],
}

impl Corner {
    fn between(&self, o: &Corner, t: f32) -> Corner {
        fn mix<const N: usize>(a: [f32; N], b: [f32; N], t: f32) -> [f32; N] {
            std::array::from_fn(|k| a[k] + (b[k] - a[k]) * t)
        }
        Corner { q: mix(self.q, o.q, t), pos: mix(self.pos, o.pos, t), col: mix(self.col, o.col, t), uv: mix(self.uv, o.uv, t) }
    }
}

/// The parts of a convex piece on either side of a plane across `axis`: in front of it
/// (`sign` 1: above `at`) and behind.
fn split(piece: &[Corner], axis: usize, at: f32, sign: f32) -> (Vec<Corner>, Vec<Corner>) {
    const EPS: f32 = 1.0e-4;
    let d = |c: &Corner| (c.q[axis] - at) * sign;
    if piece.iter().all(|c| d(c) <= EPS) {
        return (Vec::new(), piece.to_vec());
    }
    if piece.iter().all(|c| d(c) >= -EPS) {
        return (piece.to_vec(), Vec::new());
    }
    let (mut front, mut back) = (Vec::with_capacity(5), Vec::with_capacity(5));
    for (k, c) in piece.iter().enumerate() {
        let next = &piece[(k + 1) % piece.len()];
        let (x, y) = (d(c), d(next));
        if x >= -EPS {
            front.push(*c);
        }
        if x <= EPS {
            back.push(*c);
        }
        if (x > EPS && y < -EPS) || (x < -EPS && y > EPS) {
            let m = c.between(next, x / (x - y));
            front.push(m);
            back.push(m);
        }
    }
    (front, back)
}

/// Takes out of `soup` whatever lies in `boxes`.
pub fn carve(soup: &mut Soup, f: &Frame, boxes: &[Volume]) {
    if boxes.is_empty() {
        return;
    }
    let (lo, hi) = bounds(boxes.iter().flat_map(|b| [b.lo, b.hi]));
    let reach = Volume { lo, hi };
    let idx = std::mem::take(&mut soup.idx);
    for t in idx.chunks_exact(3) {
        let q = [t[0], t[1], t[2]].map(|i| f.of(soup.pos[i as usize]));
        let (lo, hi) = bounds(q);
        if reach.apart(lo, hi) {
            soup.idx.extend_from_slice(t);
            continue;
        }
        let corner = |k: usize| {
            let i = t[k] as usize;
            Corner { q: q[k], pos: soup.pos[i], col: soup.col[i], uv: soup.uv[i] }
        };
        let mut cut = false;
        let mut pieces: Vec<Vec<Corner>> = vec![(0..3).map(corner).collect()];
        for b in boxes {
            let mut left = Vec::with_capacity(pieces.len());
            for piece in pieces {
                let (lo, hi) = bounds(piece.iter().map(|c| c.q));
                if b.apart(lo, hi) {
                    left.push(piece);
                    continue;
                }
                let (mut inside, mut round) = (piece.clone(), Vec::new());
                'box_: for axis in 0..3 {
                    for (at, sign) in [(b.lo[axis], 1.0), (b.hi[axis], -1.0)] {
                        let (within, beyond) = split(&inside, axis, at, sign);
                        if beyond.len() > 2 {
                            round.push(beyond);
                        }
                        inside = within;
                        if inside.len() < 3 {
                            break 'box_;
                        }
                    }
                }
                if inside.len() < 3 {
                    left.push(piece);
                } else {
                    cut = true;
                    left.extend(round);
                }
            }
            pieces = left;
        }
        if !cut {
            soup.idx.extend_from_slice(t);
            continue;
        }
        let nor = soup.nor[t[0] as usize];
        for piece in pieces {
            let base = soup.pos.len() as u32;
            for c in &piece {
                soup.pos.push(c.pos);
                soup.nor.push(nor);
                soup.col.push(c.col);
                soup.uv.push(c.uv);
            }
            for k in 1..piece.len() as u32 - 1 {
                soup.idx.extend_from_slice(&[base, base + k, base + k + 1]);
            }
        }
    }
}

/// Takes down what hangs before a stretch of wall: a whole air conditioner, rack or
/// awning if any of it is in the way. What runs on along the wall, cables and the boards
/// of the shops, stays (and is cut by `carve`).
pub fn strip(soup: &mut Soup, f: &Frame, face: f32, (s, h): (Span, Span)) {
    let reach = Volume::new(s, h, (face + 0.03, face + HANGS));
    let light = [Surface::Plain, Surface::Steel, Surface::Wood, Surface::Sign].map(|x| x as u8);
    // Which triangle, and its bounds.
    let mut bits: Vec<(usize, [f32; 3], [f32; 3])> = Vec::new();
    for (k, t) in soup.idx.chunks_exact(3).enumerate() {
        let (lo, hi) = bounds(t.iter().map(|&i| f.of(soup.pos[i as usize])));
        let off = hi[2] < face + 0.05 || lo[2] < face - 0.01 || hi[2] > face + HANGS;
        let away = lo[0] > s.1 + 3.5 || hi[0] < s.0 - 3.5 || lo[1] > h.1 + 2.5 || hi[1] < h.0 - 2.5;
        if !off && !away && light.contains(&Pen::read(soup.uv[t[0] as usize]).0) {
            bits.push((k, lo, hi));
        }
    }
    // What touches belongs together.
    fn top(heap: &mut [usize], mut i: usize) -> usize {
        while heap[i] != i {
            heap[i] = heap[heap[i]];
            i = heap[i];
        }
        i
    }
    let mut heap: Vec<usize> = (0..bits.len()).collect();
    for i in 0..bits.len() {
        for j in i + 1..bits.len() {
            let touch = (0..3).all(|k| bits[i].1[k] < bits[j].2[k] + 0.025 && bits[j].1[k] < bits[i].2[k] + 0.025);
            if touch {
                let (a, b) = (top(&mut heap, i), top(&mut heap, j));
                heap[a] = b;
            }
        }
    }
    let mut gone = vec![false; soup.idx.len() / 3];
    for i in 0..bits.len() {
        if top(&mut heap, i) != i {
            continue;
        }
        let of: Vec<usize> = (0..bits.len()).filter(|&j| top(&mut heap, j) == i).collect();
        let (lo, hi) = bounds(of.iter().flat_map(|&j| [bits[j].1, bits[j].2]));
        let hit = of.iter().any(|&j| !reach.apart(bits[j].1, bits[j].2));
        if hit && hi[0] - lo[0] < 3.4 && hi[1] - lo[1] < 2.4 {
            for j in of {
                gone[bits[j].0] = true;
            }
        }
    }
    soup.idx = soup.idx.chunks_exact(3).zip(&gone).filter(|(_, gone)| !**gone).flat_map(|(t, _)| t.iter().copied()).collect();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::look::Rgb;

    fn area(s: &Soup) -> f32 {
        s.idx
            .chunks_exact(3)
            .map(|t| {
                let [a, b, c] = [0, 1, 2].map(|k| s.pos[t[k] as usize]);
                let (u, v) = ([b[0] - a[0], b[1] - a[1], b[2] - a[2]], [c[0] - a[0], c[1] - a[1], c[2] - a[2]]);
                let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
                0.5 * (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt()
            })
            .sum()
    }

    /// What is cut out of a wall is the size of the hole, and the picture on what is left
    /// has not moved.
    #[test]
    fn a_hole_is_as_big_as_it_says() {
        let f = Frame::new(P2::new(3.0, -2.0), P2::new(9.0, 6.0));
        let on = |s: f32, h: f32, p: f32| world(f.a.add(f.dir.mul(s)).add(f.out.mul(p)), h);
        let mut soup = Soup::default();
        let corners = [on(0.0, 0.0, 0.1), on(10.0, 0.0, 0.1), on(10.0, 6.0, 0.1), on(0.0, 6.0, 0.1)];
        soup.quad_uv(corners, world_dir(f.out), Rgb { r: 1.0, g: 1.0, b: 1.0 }, [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]);
        let whole = area(&soup);
        assert!((whole - 60.0).abs() < 1.0e-3);
        carve(&mut soup, &f, &[Volume::new((2.0, 3.5), (1.0, 3.0), (-1.0, 1.0)), Volume::new((3.0, 5.0), (2.0, 4.0), (-1.0, 1.0)), Volume::new((7.0, 8.0), (1.0, 2.0), (0.5, 1.0))]);
        // The first two overlap by half a square metre; the third is in front of the wall.
        assert!((area(&soup) - (60.0 - 3.0 - 4.0 + 0.5)).abs() < 1.0e-2, "{}", area(&soup));
        for (p, uv) in soup.pos.iter().zip(&soup.uv) {
            let q = f.of(*p);
            assert!((uv[0] - q[0] / 10.0).abs() < 1.0e-4 && (uv[1] - q[1] / 6.0).abs() < 1.0e-4, "{q:?} {uv:?}");
        }
        for t in soup.idx.chunks_exact(3) {
            let m = bounds(t.iter().map(|&i| f.of(soup.pos[i as usize])));
            let mid = [(m.0[0] + m.1[0]) * 0.5, (m.0[1] + m.1[1]) * 0.5];
            assert!(!(mid[0] > 2.05 && mid[0] < 3.45 && mid[1] > 1.05 && mid[1] < 2.95), "a piece in the hole: {m:?}");
        }
    }
}
