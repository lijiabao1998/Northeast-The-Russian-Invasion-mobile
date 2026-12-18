//! Pictures in the blocks a graphics card reads directly, half a byte a pixel
//! instead of four: BC1 on a computer, ETC1 (which ETC2 includes) on a phone.
//!
//! The models' pictures are mixed while the game runs (`models`), so they are
//! packed here, on the same thread, a few hundredths of a second each. Both work
//! on squares of four by four pixels and leave out how see-through a pixel is.

use bevy::{image::CompressedImageFormats, render::render_resource::TextureFormat};

/// How this machine wants its pictures.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Packing {
    #[default]
    Plain,
    Bc1,
    Etc1,
}

impl Packing {
    pub fn of(can: CompressedImageFormats) -> Packing {
        let (bc, etc) = (can.contains(CompressedImageFormats::BC), can.contains(CompressedImageFormats::ETC2));
        // An emulated phone may have both: there it tries out what real ones have.
        if etc && (cfg!(target_os = "android") || !bc) {
            Packing::Etc1
        } else if bc {
            Packing::Bc1
        } else {
            Packing::Plain
        }
    }

    pub fn format(self) -> TextureFormat {
        match self {
            Packing::Plain => TextureFormat::Rgba8UnormSrgb,
            Packing::Bc1 => TextureFormat::Bc1RgbaUnormSrgb,
            Packing::Etc1 => TextureFormat::Etc2Rgb8UnormSrgb,
        }
    }

    /// A square picture of red, green, blue and one more byte, `size` pixels wide.
    pub fn pack(self, size: usize, rgba: &[u8]) -> Vec<u8> {
        let one: fn(&[Rgb; 16]) -> [u8; 8] = match self {
            Packing::Plain => return rgba.to_vec(),
            Packing::Bc1 => bc1,
            Packing::Etc1 => etc1,
        };
        let across = size.div_ceil(4);
        let mut out = Vec::with_capacity(across * across * 8);
        for by in 0..across {
            for bx in 0..across {
                out.extend(one(&std::array::from_fn(|i| {
                    // The smallest pictures do not fill a square: their edge goes on.
                    let (x, y) = ((bx * 4 + i % 4).min(size - 1), (by * 4 + i / 4).min(size - 1));
                    let k = (y * size + x) * 4;
                    [f32::from(rgba[k]), f32::from(rgba[k + 1]), f32::from(rgba[k + 2])]
                })));
            }
        }
        out
    }
}

type Rgb = [f32; 3];

fn less(a: Rgb, b: Rgb) -> Rgb {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: Rgb, b: Rgb) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Two colours and the two between them; which one each pixel is.
fn bc1(px: &[Rgb; 16]) -> [u8; 8] {
    let mean: Rgb = std::array::from_fn(|c| px.iter().map(|p| p[c]).sum::<f32>() / 16.0);
    // The way the colours spread most.
    let mut spread = [[0.0f32; 3]; 3];
    for p in px {
        let d = less(*p, mean);
        for i in 0..3 {
            for j in 0..3 {
                spread[i][j] += d[i] * d[j];
            }
        }
    }
    let mut way: Rgb = [0.30, 0.59, 0.11];
    for _ in 0..6 {
        let to = [dot(spread[0], way), dot(spread[1], way), dot(spread[2], way)];
        let most = to[0].abs().max(to[1].abs()).max(to[2].abs());
        if most < 1.0e-3 {
            break;
        }
        way = to.map(|v| v / most);
    }
    let (mut lo, mut hi) = ((f32::MAX, mean), (f32::MIN, mean));
    for p in px {
        let at = dot(*p, way);
        if at < lo.0 {
            lo = (at, *p);
        }
        if at > hi.0 {
            hi = (at, *p);
        }
    }
    let first = bc1_with(px, hi.1, lo.1);
    // With each pixel's place between the ends settled, the ends that fit them best.
    let (mut aa, mut ab, mut bb) = (0.0f32, 0.0f32, 0.0f32);
    let (mut ap, mut bp) = ([0.0f32; 3], [0.0f32; 3]);
    for (i, p) in px.iter().enumerate() {
        let b = [0.0, 1.0, 1.0 / 3.0, 2.0 / 3.0][(first.1 >> (2 * i) & 3) as usize];
        let a = 1.0 - b;
        aa += a * a;
        ab += a * b;
        bb += b * b;
        for c in 0..3 {
            ap[c] += a * p[c];
            bp[c] += b * p[c];
        }
    }
    let det = aa * bb - ab * ab;
    let mut best = first;
    if det.abs() > 1.0e-3 {
        let end = |m: f32, n: f32, p: Rgb, q: Rgb| -> Rgb { std::array::from_fn(|c| ((m * p[c] - n * q[c]) / det).clamp(0.0, 255.0)) };
        let again = bc1_with(px, end(bb, ab, ap, bp), end(aa, ab, bp, ap));
        if again.2 < first.2 {
            best = again;
        }
    }
    let [a, b] = best.0.map(u16::to_le_bytes);
    let s = best.1.to_le_bytes();
    [a[0], a[1], b[0], b[1], s[0], s[1], s[2], s[3]]
}

/// The two ends as they are stored, the pixels' choices, and how far off it is.
fn bc1_with(px: &[Rgb; 16], hi: Rgb, lo: Rgb) -> ([u16; 2], u32, f32) {
    let small = |c: Rgb| {
        let q = |v: f32, n: f32| (v * n / 255.0 + 0.5) as u16;
        q(c[0], 31.0) << 11 | q(c[1], 63.0) << 5 | q(c[2], 31.0)
    };
    let (mut a, mut b) = (small(hi), small(lo));
    // The larger one first: that is what says there are two between them.
    if a < b {
        std::mem::swap(&mut a, &mut b);
    }
    let of = bc1_colours(a, b);
    let (mut choice, mut off) = (0u32, 0.0f32);
    for (i, p) in px.iter().enumerate() {
        let far = of.map(|c| {
            let d = less(*p, c);
            dot(d, d)
        });
        let k = (0..if a == b { 1 } else { 4 }).min_by(|&m, &n| far[m].total_cmp(&far[n])).unwrap_or(0);
        choice |= (k as u32) << (2 * i);
        off += far[k];
    }
    ([a, b], choice, off)
}

fn bc1_colours(a: u16, b: u16) -> [Rgb; 4] {
    let wide = |c: u16| -> Rgb {
        let (r, g, b) = (c >> 11, c >> 5 & 63, c & 31);
        [f32::from(r << 3 | r >> 2), f32::from(g << 2 | g >> 4), f32::from(b << 3 | b >> 2)]
    };
    let (p, q) = (wide(a), wide(b));
    let mix = |t: f32| -> Rgb { std::array::from_fn(|c| p[c] + (q[c] - p[c]) * t) };
    [p, q, mix(1.0 / 3.0), mix(2.0 / 3.0)]
}

/// How much lighter or darker than its half's colour a pixel may be.
const STEPS: [[f32; 2]; 8] = [[2.0, 8.0], [5.0, 17.0], [9.0, 29.0], [13.0, 42.0], [18.0, 60.0], [24.0, 80.0], [33.0, 106.0], [47.0, 183.0]];

/// Which half of a square a pixel is in: left and right, or above and below.
fn second(flip: bool, i: usize) -> bool {
    (if flip { i / 4 } else { i % 4 }) > 1
}

/// Two halves, each one colour with every pixel lighter or darker than it.
fn etc1(px: &[Rgb; 16]) -> [u8; 8] {
    let mut best = ([0u8; 8], f32::MAX);
    for flip in [false, true] {
        let mean = |half: bool| -> Rgb {
            std::array::from_fn(|c| px.iter().enumerate().filter(|(i, _)| second(flip, *i) == half).map(|(_, p)| p[c]).sum::<f32>() / 8.0)
        };
        let (one, two) = (mean(false), mean(true));
        let q = |v: f32, n: f32| (v * n / 255.0 + 0.5) as i32;
        let (p, r) = (one.map(|v| q(v, 31.0)), two.map(|v| q(v, 31.0)));
        // Fine steps if the second colour is near enough to be told from the first.
        let near = (0..3).all(|c| (-4..=3).contains(&(r[c] - p[c])));
        let (head, base): ([u8; 3], [Rgb; 2]) = if near {
            let wide = |v: i32| (v << 3 | v >> 2) as f32;
            (std::array::from_fn(|c| (p[c] << 3 | (r[c] - p[c]) & 7) as u8), [p.map(wide), r.map(wide)])
        } else {
            let (p, r) = (one.map(|v| q(v, 15.0)), two.map(|v| q(v, 15.0)));
            let wide = |v: i32| (v * 17) as f32;
            (std::array::from_fn(|c| (p[c] << 4 | r[c]) as u8), [p.map(wide), r.map(wide)])
        };
        let (mut low, mut off, mut table) = (0u32, 0.0f32, [0usize; 2]);
        for half in [false, true] {
            let from = base[usize::from(half)];
            let mut top = (f32::MAX, 0u32, 0usize);
            for (t, step) in STEPS.iter().enumerate() {
                let (mut bits, mut far) = (0u32, 0.0f32);
                for (i, p) in px.iter().enumerate().filter(|(i, _)| second(flip, *i) == half) {
                    let d = less(*p, from);
                    let lift = (d[0] + d[1] + d[2]) / 3.0;
                    let big = lift.abs() > (step[0] + step[1]) / 2.0;
                    let by = step[usize::from(big)] * if lift < 0.0 { -1.0 } else { 1.0 };
                    far += (lift - by) * (lift - by);
                    // Down the columns, not along the rows.
                    let at = i % 4 * 4 + i / 4;
                    bits |= u32::from(big) << at | u32::from(lift < 0.0) << (at + 16);
                }
                if far < top.0 {
                    top = (far, bits, t);
                }
            }
            low |= top.1;
            table[usize::from(half)] = top.2;
            off += top.0 * 3.0;
            // What lightening and darkening cannot mend.
            for (_, p) in px.iter().enumerate().filter(|(i, _)| second(flip, *i) == half) {
                let d = less(*p, from);
                let lift = (d[0] + d[1] + d[2]) / 3.0;
                let rest = d.map(|v| v - lift);
                off += dot(rest, rest);
            }
        }
        if off < best.1 {
            let l = low.to_be_bytes();
            let last = (table[0] << 5 | table[1] << 2 | usize::from(near) << 1 | usize::from(flip)) as u8;
            best = ([head[0], head[1], head[2], last, l[0], l[1], l[2], l[3]], off);
        }
    }
    best.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn un_bc1(b: &[u8]) -> [Rgb; 16] {
        let (p, q) = (u16::from_le_bytes([b[0], b[1]]), u16::from_le_bytes([b[2], b[3]]));
        let s = u32::from_le_bytes([b[4], b[5], b[6], b[7]]);
        let of = bc1_colours(p, q);
        assert!(p > q || s == 0, "this square would have a hole in it");
        std::array::from_fn(|i| of[(s >> (2 * i) & 3) as usize])
    }

    fn un_etc1(b: &[u8]) -> [Rgb; 16] {
        let (near, flip) = (b[3] & 2 != 0, b[3] & 1 != 0);
        let low = u32::from_be_bytes([b[4], b[5], b[6], b[7]]);
        let base: [Rgb; 2] = std::array::from_fn(|half| {
            std::array::from_fn(|c| {
                let v = i32::from(b[c]);
                if near {
                    let d = (v & 7) - if v & 4 != 0 { 8 } else { 0 };
                    let k = (v >> 3) + if half == 1 { d } else { 0 };
                    assert!((0..32).contains(&k), "that is another kind of square");
                    (k << 3 | k >> 2) as f32
                } else {
                    ((if half == 0 { v >> 4 } else { v & 15 }) * 17) as f32
                }
            })
        });
        std::array::from_fn(|i| {
            let half = usize::from(second(flip, i));
            let at = i % 4 * 4 + i / 4;
            let step = STEPS[usize::from(if half == 0 { b[3] >> 5 } else { b[3] >> 2 & 7 })];
            let by = step[(low >> at & 1) as usize] * if low >> (at + 16) & 1 == 1 { -1.0 } else { 1.0 };
            base[half].map(|v| (v + by).clamp(0.0, 255.0))
        })
    }

    /// How far off the packed picture is, on the average (the root of the mean square).
    fn off(how: Packing, size: usize, rgba: &[u8]) -> f32 {
        let packed = how.pack(size, rgba);
        let across = size.div_ceil(4);
        assert_eq!(packed.len(), across * across * 8);
        let un = if how == Packing::Bc1 { un_bc1 } else { un_etc1 };
        let mut sum = 0.0f32;
        for (b, bytes) in packed.chunks_exact(8).enumerate() {
            for (i, got) in un(bytes).iter().enumerate() {
                let (x, y) = (b % across * 4 + i % 4, b / across * 4 + i / 4);
                if x < size && y < size {
                    let k = (y * size + x) * 4;
                    let d = less(*got, [f32::from(rgba[k]), f32::from(rgba[k + 1]), f32::from(rgba[k + 2])]);
                    sum += dot(d, d);
                }
            }
        }
        (sum / (size * size * 3) as f32).sqrt()
    }

    #[test]
    fn packed_pictures_look_like_what_went_in() {
        let (size, t72) = super::super::models::jpeg("t72b3.jpg").unwrap();
        let grey: Vec<u8> = [0x5a, 0x5c, 0x58, 255].repeat(64 * 64);
        let slope: Vec<u8> = (0..64 * 64).flat_map(|i| [(i % 64 * 4) as u8, (i / 64 * 3) as u8, 90, 255]).collect();
        for how in [Packing::Bc1, Packing::Etc1] {
            for (name, size, picture, most) in [("t72b3", size, &t72, 9.0), ("grey", 64, &grey, 3.5), ("slope", 64, &slope, 5.0), ("one pixel", 1, &grey, 3.5), ("two", 2, &grey, 3.5)] {
                let far = off(how, size, picture);
                assert!(far < most, "{how:?} {name}: off by {far:.1}");
            }
        }
    }
}
