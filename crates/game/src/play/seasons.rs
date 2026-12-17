//! Changes are derived from calendar and saved household history. Snow and
//! puddles lie on the sampled street surface, never over the sill or in a room.
use super::{
    living::{sheet, COAL, CYAN, FROST, OAK, PAPER, RED, WOOD},
    snow::Surface,
};
use sim::{
    geom::{hash01, P2},
    look::Rgb,
    soup::{world, Soup},
    street::Front,
    surface::{Pen, Surface as Made},
};
pub(super) const PINE: Rgb = Rgb {
    r: 0.24,
    g: 0.39,
    b: 0.21,
};
const SLUSH: Rgb = Rgb {
    r: 0.405,
    g: 0.432,
    b: 0.441,
};
const ICE: Rgb = Rgb {
    r: 0.514,
    g: 0.629,
    b: 0.705,
};
const RUST: Rgb = Rgb {
    r: 0.691,
    g: 0.323,
    b: 0.133,
};

/// What lies about a stall through the year. `door`: how far along the wall its door is,
/// so that nothing is heaped up before that.
#[allow(clippy::too_many_arguments)]
pub fn verge(g: &mut Soup, surface: &Surface, at: P2, dir: P2, door: f32, f: Front, i: usize, snow: bool) {
    let pt = |x: f32, z: f32| at.add(dir.mul(x)).add(dir.right().mul(z));
    let yaw = dir.y.atan2(dir.x);
    let noise = |offset: u32| hash01(i as i64, offset);
    let height = surface.at(at);
    // On a level with the stall, not down in the road.
    let floor = |p: P2| Some(surface.at(p)).filter(|b| (b - height).abs() < 0.19);
    let far = if door < 0. { 2.45 } else { -1.25 };
    // A drain grate in the paving.
    let p = pt(0.86, 1.02);
    if let Some(b) = floor(p) {
        g.pen = Pen::new(Made::Steel, if snow { 0.4 } else { 0. }, 0.7);
        g.boxed(p, b - 0.02, [0.49, 0.029, 0.292], yaw, SLUSH);
        g.pen = Pen::default();
        for j in -3..=3 {
            sheet(g, p.add(dir.mul(j as f32 * 0.062)), b + 0.011, [0.028, 0.235], yaw, COAL);
        }
    }
    if snow {
        // Shovelled to the far end, so that people can get to the door, with the ice that
        // had to be broken. Where somebody looks after the place there is less of it.
        let weeks = f.layers(i) as f32;
        for k in 0..2u32 {
            let toward = if door < 0. { -1. } else { 1. };
            let p = pt(far + toward * k as f32 * 0.55 + 0.2 * (noise(920 + k) - 0.5), 0.22 + 0.50 * k as f32 + 0.2 * noise(930 + k));
            let Some(b) = floor(p) else { continue };
            let r = (0.50 - 0.12 * k as f32 + 0.05 * weeks) * (0.85 + 0.3 * noise(940 + k)) * if f.cared { 0.62 } else { 1. };
            g.pen = Pen::new(Made::Snow, 1., 0.5);
            sim::scene::mound(g, p, b - 0.03, 0.03 + r * (0.28 + 0.16 * noise(950 + k)), r, i as i64 * 8 + k as i64 + 5000, FROST, 0.35 + 0.35 * noise(960 + k));
            for n in 0..9u32 {
                let s = |q: u32| noise(1360 + k * 64 + n * 8 + q);
                let a = s(0) * std::f32::consts::TAU;
                let q = p.add(P2::new(a.cos(), a.sin() * 0.78).mul(r * (0.62 + 1.25 * s(1) * s(1))));
                let Some(b) = floor(q) else { continue };
                let size = 0.04 + 0.10 * s(2) * s(2);
                let colour = ICE.mix(if s(4) < 0.5 { SLUSH } else { FROST }, 0.45 + 0.45 * s(5));
                let (up, flat) = (b + size * (0.25 + 0.40 * s(3)), size * (0.45 + 0.30 * s(6)));
                g.pen = Pen::new(Made::Plain, 0.35, 0.);
                g.faceted(q, &[(b - 0.015, size * 0.80), (up, flat), (up + size * 0.08, 0.)], 4 + (s(7) * 2.99) as usize, s(5) * 6.3, colour);
            }
        }
    } else {
        g.pen = Pen::default();
        let count = match f.quarter {
            1 => 46,
            3 => 30,
            _ => 8,
        };
        for k in 0..count {
            let s = |q: u32| noise(1360 + k * 8 + q);
            // More of it where the wall keeps it.
            let p = pt(-0.95 + 3.2 * s(0), -0.55 + 1.75 * s(1) * s(1).sqrt());
            let Some(b) = floor(p) else { continue };
            let turn = s(2) * std::f32::consts::TAU;
            match f.quarter {
                // Grit that was strewn on the ice.
                1 => sheet(g, p, b + 0.008, [0.022 + 0.030 * s(3), 0.018 + 0.016 * s(4)], turn, SLUSH.mix(WOOD, 0.8 * s(5))),
                3 => {
                    // Leaves.
                    let (u, v) = (P2::new(turn.cos(), turn.sin()), P2::new(-turn.sin(), turn.cos()));
                    let (l, w) = (0.045 + 0.03 * s(3), 0.022 + 0.016 * s(4));
                    let leaf = [p.sub(u.mul(l)), p.add(v.mul(-w)), p.add(u.mul(l)), p.add(v.mul(w))];
                    g.flat(&leaf, b + 0.010 + 0.004 * s(5), if s(6) < 0.45 { RUST } else { OAK }.mix(WOOD, 0.5 * s(7)));
                }
                _ => {
                    // Weeds in the joints.
                    for n in 0..6u32 {
                        let t = |q: u32| noise(1800 + k * 64 + n * 8 + q);
                        let a = t(0) * std::f32::consts::TAU;
                        let high = 0.05 + 0.12 * t(1) * s(3);
                        let tip = p.add(P2::new(a.cos(), a.sin()).mul(high * (0.35 + 0.5 * t(2))));
                        g.thread(world(p, b), world(tip, b + high), 0.012, PINE.mix(OAK, 0.35 * t(3)));
                    }
                }
            }
        }
    }
    if f.cared {
        // A kept doorstep: a tub with something growing in it, in winter a sack over it.
        let p = pt(far, 0.05);
        let b = surface.at(p);
        g.pen = Pen::new(Made::Concrete, 0., 0.4);
        g.boxed(p, b, [0.47, 0.34, 0.34], yaw, CYAN);
        g.pen = Pen { turn: 64, ..Pen::new(Made::Wood, if snow { 0.5 } else { 0. }, 0.3) };
        g.boxed(p, b + 0.324, [0.514, 0.055, 0.371], yaw, OAK);
        g.pen = Pen::new(Made::Plain, if snow { 0.7 } else { 0. }, 0.);
        if snow {
            g.turned(p, &[(b + 0.37, 0.17), (b + 0.47, 0.19), (b + 0.56, 0.13), (b + 0.60, 0.05), (b + 0.66, 0.07)], 9, PAPER.mix(WOOD, 0.2));
        } else {
            for n in 0..22u32 {
                let t = |q: u32| noise(770 + n * 8 + q);
                let a = t(0) * std::f32::consts::TAU;
                let foot = p.add(dir.mul(0.38 * (t(1) - 0.5))).add(dir.right().mul(0.24 * (t(2) - 0.5)));
                let high = 0.16 + 0.22 * t(3);
                let tip = foot.add(P2::new(a.cos(), a.sin()).mul(high * 0.45));
                g.thread(world(foot, b + 0.36), world(tip, b + 0.36 + high), 0.028, PINE.mix(OAK, 0.25 * t(4)));
                if f.quarter == 2 && n % 3 == 0 {
                    g.turned(tip, &[(b + 0.35 + high, 0.034), (b + 0.38 + high, 0.022), (b + 0.39 + high, 0.)], 5, RED);
                }
            }
        }
    } else if f.year > 0 {
        let boards = Pen { turn: 64, ..Pen::new(Made::Wood, if snow { 0.4 } else { 0. }, 0.9) };
        if f.year >= 2 {
            g.pen = Pen::new(Made::Wood, 0., 0.9);
            g.boxed(pt(-0.54, -0.36), height, [0.057, 1.58, 0.058], yaw, WOOD);
            g.pen = Pen::new(Made::Steel, if snow { 0.6 } else { 0. }, 1.);
            g.boxed(pt(-0.10, -0.36), height + 1.33, [1.02, 0.309, 0.03], yaw, RUST);
            g.pen = Pen::default();
            for k in 0..4 {
                g.boxed(pt(-0.48 + 0.18 * k as f32, -0.36), height + 1.394, [0.108, 0.17, 0.036], yaw, PAPER);
            }
            if f.year >= 3 {
                g.pen = Pen::new(Made::Wood, 0., 0.9);
                for k in 0..3 {
                    g.boxed(pt(0.63 + 0.18 * k as f32, 0.46), height + 0.04, [0.152, 0.646, 0.03], yaw - 0.05 * k as f32, WOOD);
                }
            }
        }
        // An unwatched site gradually fades, slats split, paper blows loose.
        for k in 0..f.year {
            let x = 0.13 + 0.245 * k as f32;
            g.pen = boards;
            g.boxed(pt(x, 0.46), height + 0.01, [0.42, 0.018, 0.09], yaw + 0.9 * noise(24 + k), WOOD);
            g.pen = Pen::default();
            let t = pt(x, 0.64 + noise(35 + k) * 0.32);
            sheet(g, t, surface.at(t) + 0.014, [0.215, 0.15], yaw + 0.6 * k as f32, if f.searched { SLUSH } else { PAPER });
        }
    }
}
