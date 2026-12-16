//! What the fighting leaves on the street: the hole a shell makes and its rim of
//! frozen clods, the earth it throws over the snow, and blood.

use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use sim::{
    geom::{hash01, P2},
    look::Rgb,
    soup::Soup,
};

fn rgb(r: f32, g: f32, b: f32) -> Rgb {
    Rgb { r, g, b }
}

/// The way a corner-by-corner triangle faces.
fn facing(a: Vec3, b: Vec3, c: Vec3) -> [f32; 3] {
    (b - a).cross(c - a).normalize_or(Vec3::Y).to_array()
}

/// A slow wander from place to place, 0 to 1.
fn noise(p: Vec2, id: i64) -> f32 {
    let (i, f) = (p.floor(), p - p.floor());
    let f = f * f * (3.0 - 2.0 * f);
    let at = |x: i64, y: i64| hash01(id + (i.x as i64 + x) * 7919 + (i.y as i64 + y) * 104_729, 71);
    let (a, b) = (at(0, 0) + (at(1, 0) - at(0, 0)) * f.x, at(0, 1) + (at(1, 1) - at(0, 1)) * f.x);
    a + (b - a) * f.y
}

/// How many holes there are to tell apart.
pub const HOLES: u32 = 4;
/// How deep a shell hole is for its radius.
const DEEP: f32 = 0.46;
/// Earth and soot lying thick on the snow.
const SPOIL: [f32; 3] = [0.262, 0.226, 0.196];

/// A shell hole, its broken edge at 1. You only ever look at it from the one side,
/// so the pit is a flat disc painted with what is seen down there: for each point
/// of it, the place where the line from the eye meets the side of the pit. The
/// earth heaved up round it, and what was thrown out, is really there.
pub fn hole(which: u32) -> Soup {
    const SPOKES: usize = 44;
    const PIT: [f32; 9] = [0.0, 0.16, 0.30, 0.43, 0.55, 0.67, 0.79, 0.90, 1.0];
    // Out from the edge: how far, how high, how uneven, its colour.
    // The last of it lies in the thick of the spray, and has its colour.
    const RIM: [(f32, f32, f32, [f32; 3]); 6] = [
        (1.00, -0.015, 0.0, [0.43, 0.385, 0.34]),
        (1.035, 0.060, 0.5, [0.47, 0.415, 0.36]),
        (1.12, 0.105, 0.8, [0.40, 0.335, 0.27]),
        (1.25, 0.074, 1.0, [0.345, 0.290, 0.240]),
        (1.40, 0.024, 1.0, [0.285, 0.245, 0.208]),
        (1.56, -0.130, 0.0, SPOIL),
    ];
    let mut s = Soup::default();
    let id = 5000 + i64::from(which) * 700;
    let wave = |a: f32, k: u32| (a + hash01(id, k) * 6.3).sin();
    // The edge is ragged.
    let edge = |a: f32| 1.0 + 0.055 * wave(a * 3.0, 41) + 0.040 * wave(a * 5.0, 42) + 0.028 * wave(a * 11.0, 43);
    let floor = |p: Vec2| {
        let r = p.length();
        let a = p.y.atan2(p.x);
        let t = (r / edge(a)).min(1.0);
        let lumps = 0.16 * (noise(p * 2.7, id) - 0.5) + 0.07 * (noise(p * 7.0, id + 1) - 0.5);
        -DEEP * (1.0 - t.powf(2.3)).powf(0.85) + lumps * (1.0 - t * t)
    };
    let down = -Vec3::from_array(sim::cutaway::EYE_OFFSET).normalize();
    let dirt = |deep: f32, at: Vec2| {
        let k = 0.74 + 0.34 * noise(at * 4.0, id + 2) + 0.18 * noise(at * 11.0, id + 3);
        let mix = |a: [f32; 3], b: [f32; 3], t: f32| -> [f32; 3] { std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t.clamp(0.0, 1.0)) };
        let earth = mix([0.43, 0.345, 0.27], [0.150, 0.125, 0.110], deep.max(0.0).powf(0.75));
        // The frozen crust breaks off paler than the earth under it.
        mix([0.52, 0.49, 0.46], earth, deep / 0.16).map(|v| v * k)
    };
    let corner = |s: &mut Soup, p: Vec3, n: Vec3, c: [f32; 3]| {
        s.pos.push(p.to_array());
        s.nor.push(n.normalize_or(Vec3::Y).to_array());
        s.col.push(sim::soup::linear(rgb(c[0], c[1], c[2])));
        s.uv.push([0.0, 0.0]);
    };
    let about = |i: usize| i as f32 / SPOKES as f32 * std::f32::consts::TAU;
    for &along in &PIT {
        for i in 0..SPOKES {
            let (y, x) = about(i).sin_cos();
            let on = Vec2::new(x, y) * along * edge(about(i));
            let mut at = Vec3::new(on.x, 0.0, on.y);
            for _ in 0..220 {
                if at.y <= floor(Vec2::new(at.x, at.z)) {
                    break;
                }
                at += down * 0.008;
            }
            let q = Vec2::new(at.x, at.z);
            let slope = Vec2::new(floor(q + Vec2::X * 0.02) - floor(q - Vec2::X * 0.02), floor(q + Vec2::Y * 0.02) - floor(q - Vec2::Y * 0.02)) / 0.04;
            corner(&mut s, Vec3::new(on.x, 0.0, on.y), Vec3::new(-slope.x, 1.0, -slope.y), dirt(-at.y / DEEP, q));
        }
    }
    let join = |s: &mut Soup, first: usize, rings: usize| {
        for k in 0..rings - 1 {
            for i in 0..SPOKES {
                let j = (i + 1) % SPOKES;
                let [a, b, c, d] = [(k, i), (k, j), (k + 1, j), (k + 1, i)].map(|(k, i)| (first + k * SPOKES + i) as u32);
                s.idx.extend([a, b, c, a, c, d]);
            }
        }
    };
    join(&mut s, 0, PIT.len());
    let first = s.pos.len();
    let rim: Vec<Vec<Vec3>> = RIM
        .iter()
        .enumerate()
        .map(|(k, &(along, high, rough, _))| {
            (0..SPOKES)
                .map(|i| {
                    let key = id + (k * 100 + i) as i64;
                    let (y, x) = about(i).sin_cos();
                    let r = edge(about(i)) * along * (1.0 + 0.10 * rough * (hash01(key, 47) - 0.5));
                    let h = high * (1.0 + rough * (1.5 * hash01(key, 48) - 0.75 + 0.5 * wave(about(i) * 2.0, 49)));
                    Vec3::new(x * r, h, y * r)
                })
                .collect()
        })
        .collect();
    for (k, ring) in rim.iter().enumerate() {
        for (i, &p) in ring.iter().enumerate() {
            let (a, b) = (ring[(i + SPOKES - 1) % SPOKES], ring[(i + 1) % SPOKES]);
            let (c, d) = (rim[k.saturating_sub(1)][i], rim[(k + 1).min(RIM.len() - 1)][i]);
            let n = (b - a).cross(d - c);
            let shade = if k + 1 == RIM.len() { 1.0 } else { 0.78 + 0.44 * noise(Vec2::new(p.x, p.z) * 5.0, id + 4) };
            corner(&mut s, p, if n.y < 0.0 { -n } else { n }, RIM[k].3.map(|v| v * shade));
        }
    }
    join(&mut s, first, RIM.len());

    // What was thrown out and lies about: lumps of frozen earth, plates of the crust.
    let mut tri = |a: Vec3, b: Vec3, c: Vec3, col: [f32; 3]| s.tri([a.to_array(), b.to_array(), c.to_array()], facing(a, b, c), rgb(col[0], col[1], col[2]));
    for i in 0..96i64 {
        let key = id + 400 + i;
        let h = |n: u32| hash01(key, n);
        let plate = i < 16;
        let a = h(51) * std::f32::consts::TAU;
        let r = if plate { 1.02 + 0.36 * h(52) } else { 0.98 + 1.45 * h(52).powf(1.8) };
        let size = if plate { 0.070 + 0.060 * h(53) } else { (0.012 + 0.062 * h(53).powi(3)) * (1.5 - 0.35 * r).max(0.5) };
        let tall = if plate { size * 0.22 } else { size * (0.7 + 0.5 * h(54)) };
        // How high the heaved earth is under it.
        let ground = if r < 1.13 { 0.060 } else { (0.080 * (1.42 - r) / 0.3).clamp(0.0, 0.080) };
        let turn = Quat::from_rotation_y(h(55) * 6.3) * Quat::from_rotation_x((h(56) - 0.5) * if plate { 1.1 } else { 0.5 });
        let mid = Vec3::new(a.cos() * r, ground + tall * 0.25, a.sin() * r);
        let grey = 0.82 + 0.36 * h(57);
        let col = match i % 5 {
            _ if plate => [0.50, 0.485, 0.47],
            0 => [0.70, 0.71, 0.73],
            1 | 2 => [0.29, 0.245, 0.205],
            _ => [0.40, 0.33, 0.265],
        }
        .map(|v| v * grey);
        let top = 0.62 + 0.25 * h(58);
        let v: [Vec3; 8] = std::array::from_fn(|k| {
            let (x, z) = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)][k % 4];
            let jut = |n: u32| 0.72 + 0.56 * hash01(key * 8 + k as i64, n);
            let (w, y) = if k < 4 { (1.0, -1.0) } else { (if plate { 1.0 } else { top }, 1.0) };
            mid + turn * Vec3::new(x * size * w * jut(59), y * tall * jut(60), z * size * w * jut(61))
        });
        // Nobody sees its underside.
        for f in [[4, 7, 6, 5], [0, 4, 5, 1], [1, 5, 6, 2], [2, 6, 7, 3], [3, 7, 4, 0]] {
            tri(v[f[0]], v[f[1]], v[f[2]], col);
            tri(v[f[0]], v[f[2]], v[f[3]], col);
        }
    }
    s
}

/// A flat stain on the ground: rings of points, each as dark as it is there.
#[derive(Default)]
pub struct Stain {
    pos: Vec<[f32; 3]>,
    col: Vec<[f32; 4]>,
    idx: Vec<u16>,
}

impl Stain {
    /// Spokes out to `reach(i)`; `rings` are how far along and how thick, and
    /// `patchy` how much the thickness comes and goes between.
    fn star(&mut self, mid: Vec2, n: usize, colour: [f32; 3], rings: &[(f32, f32)], patchy: f32, reach: impl Fn(usize) -> f32) {
        let first = self.pos.len() as u16;
        let ink = |a: f32| [colour[0], colour[1], colour[2], a];
        self.pos.push([mid.x, 0.0, mid.y]);
        self.col.push(ink(rings[0].1));
        for &(along, thick) in rings {
            for i in 0..n {
                let a = i as f32 / n as f32 * std::f32::consts::TAU;
                let r = reach(i) * along;
                let at = mid + Vec2::new(a.cos(), a.sin()) * r;
                self.pos.push([at.x, 0.0, at.y]);
                let gap = patchy * (1.0 - noise(at * 2.6, 9) - 0.35 * noise(at * 8.0, 10)).max(0.0);
                self.col.push(ink(thick * (1.0 - gap * (1.0 - thick).sqrt()).max(0.0)));
            }
        }
        let n = n as u16;
        for i in 0..n {
            let j = (i + 1) % n;
            self.idx.extend([first, first + 1 + j, first + 1 + i]);
            for k in 0..rings.len() as u16 - 1 {
                let (a, b) = (first + 1 + k * n, first + 1 + (k + 1) * n);
                self.idx.extend([a + i, a + j, b + j, a + i, b + j, b + i]);
            }
        }
    }

    fn mesh(&self) -> Mesh {
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; self.pos.len()])
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.pos.clone())
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.col.clone())
            .with_inserted_indices(Indices::U16(self.idx.clone()))
    }

    /// Turned and sized, and laid over the ground as it goes up and down there:
    /// the ploughed bank by a road has it on its back too. About its own middle.
    pub fn laid(&self, at: P2, turn: f32, size: f32, high: impl Fn(P2) -> f32) -> Mesh {
        let turn = Quat::from_rotation_y(turn);
        let pos = self.pos.iter().map(|&p| {
            let p = turn * Vec3::from_array(p) * size;
            [p.x, high(P2::new(at.x + p.x, at.y - p.z)), p.z]
        });
        Stain { pos: pos.collect(), col: self.col.clone(), idx: self.idx.clone() }.mesh()
    }
}

/// How far the furthest of it lies, the hole's rim being at 1.
pub const SPOIL_REACH: f32 = 5.1;

/// Earth and soot thrown out over the snow, in rays; the hole's rim is at 1.
pub fn spoil() -> Stain {
    let mut s = Stain::default();
    let dark = SPOIL.map(|v| ((v + 0.055) / 1.055f32).powf(2.4));
    // Further one way than another, with a streak here and there well beyond.
    let ray = |i: usize| {
        let way = Vec2::from_angle(i as f32 / 144.0 * std::f32::consts::TAU);
        let streak = ((noise(way * 15.0, 23) - 0.68) / 0.32).max(0.0);
        (2.15 + 1.35 * noise(way * 1.3, 21) + 0.90 * noise(way * 6.0, 22) + 1.6 * streak * streak).min(5.0)
    };
    let rings = [
        (0.20, 0.97), (0.36, 0.97), (0.47, 0.97), (0.55, 0.94), (0.61, 0.86), (0.67, 0.72), (0.73, 0.55), (0.79, 0.38), (0.85, 0.24), (0.91, 0.12), (1.0, 0.0),
    ];
    s.star(Vec2::ZERO, 144, dark, &rings, 1.5, ray);
    // Clods that went further, each with a tail of crumbs pointing back.
    for i in 0..46i64 {
        let a = hash01(i, 23) * std::f32::consts::TAU;
        let r = 1.9 + 2.5 * hash01(i, 24);
        let size = 0.022 + 0.075 * hash01(i, 25).powi(2);
        let way = Vec2::from_angle(a);
        for k in 0..3 {
            let on = way * (r - k as f32 * size * 1.9) + way.perp() * size * (hash01(i * 3 + k, 27) - 0.5);
            let size = size * [1.0, 0.6, 0.36][k as usize];
            s.star(on, 7, dark, &[(0.55, 0.85), (1.0, 0.0)], 0.0, |c| size * (0.62 + 0.76 * hash01(i * 27 + k * 9 + c as i64, 26)));
        }
    }
    s
}

pub fn spray() -> Mesh {
    spoil().mesh()
}

/// Blood on snow: where it ran, and drops round about. A metre long, along Z.
pub fn blood() -> Mesh {
    let mut s = Stain::default();
    let red = [0.145, 0.008, 0.008];
    for (j, (x, z, size)) in [(0.02f32, 0.05f32, 0.24f32), (-0.10, 0.24, 0.15), (0.09, -0.22, 0.17)].into_iter().enumerate() {
        let j = j as i64 * 40;
        s.star(Vec2::new(x, z), 18, red, &[(0.55, 0.93), (0.82, 0.72), (1.0, 0.0)], 0.0, |k| size * (0.72 + 0.62 * hash01(j + k as i64, 31).powi(2)));
    }
    for i in 0..15i64 {
        let at = Vec2::new((hash01(i, 32) - 0.5) * 0.62, (hash01(i, 33) - 0.5) * 1.25);
        let size = 0.016 + 0.045 * hash01(i, 34).powi(2);
        s.star(at, 7, red, &[(0.6, 0.9), (1.0, 0.0)], 0.0, |_| size);
    }
    s.mesh()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn holes_and_stains_are_whole() {
        for which in 0..HOLES {
            let s = hole(which);
            assert!((1000..2600).contains(&s.triangles()), "{}", s.triangles());
            for (p, n) in s.pos.iter().zip(&s.nor) {
                assert!(Vec3::from_array(*p).length() < 2.8, "{p:?}");
                assert!((Vec3::from_array(*n).length() - 1.0).abs() < 1e-3);
            }
            // It is seen from above: every triangle that counts is wound that way.
            let up = |t: &[u32]| {
                let [a, b, c] = [t[0], t[1], t[2]].map(|i| Vec3::from_array(s.pos[i as usize]));
                (b - a).cross(c - a).y
            };
            let pit = 44 * 8 * 2 * 3;
            assert!(s.idx[..pit].chunks_exact(3).all(|t| up(t) > -1e-6), "the pit is seen from above");
            // The far side of the pit is lit, the near side is not seen.
            let dark = s.col[..44].iter().map(|c| c[0]).sum::<f32>() / 44.0;
            let edge = s.col[44 * 8..44 * 9].iter().map(|c| c[0]).sum::<f32>() / 44.0;
            assert!(dark < edge * 0.5, "it gets darker going down: {dark} at the bottom, {edge} at the edge");
        }
        let far = spoil().pos.iter().map(|p| p[0].hypot(p[2])).fold(0.0, f32::max);
        assert!((4.0..SPOIL_REACH).contains(&far), "it reaches {far}");
        for m in [spray(), blood()] {
            let (pos, col) = (m.attribute(Mesh::ATTRIBUTE_POSITION).unwrap(), m.attribute(Mesh::ATTRIBUTE_COLOR).unwrap());
            assert_eq!(pos.len(), col.len());
            let idx = m.indices().unwrap();
            assert!(idx.iter().all(|i| i < pos.len()));
        }
    }
}
