//! The people of `tools/models/people.py`, bent by the rig.
//!
//! A model stands straight with its arms held a little out (`bind`). Each of its
//! corners hangs on one joint or between two, and follows them from there to
//! where the joints are now. What is in the hand is a model of its own, put
//! where the fist is (`held`).

use super::{
    mat_x, mul_m, mul_v, norm3, rig::BONES, AnimState, FigureOpts, Frame, HeldItem, Pose, HIP_HEIGHT,
};
use crate::model::Group;

/// How far the arms are held out, degrees (ARM in tools/models/people.py).
pub const BIND_ARM: f32 = 38.0;

/// The middle of the right fist in the hand's own frame. The left is its mirror.
pub const FIST: [f32; 3] = [0.027, 0.0, 0.085];
/// A pistol grip leans back this much.
pub const RAKE: f32 = 0.2;
/// The middle of the handguard, where the other fist closes, from the grip.
pub const FORE_END: [f32; 3] = [0.0, 0.064, 0.225];

/// The joints as the models were made.
pub fn bind(female: bool) -> [Frame; BONES] {
    let a = BIND_ARM.to_radians();
    super::rig::joints(
        &FigureOpts { item: HeldItem::None, female },
        &Pose { hip_y: HIP_HEIGHT, ua_lz: a, ua_rz: -a, ..Default::default() },
    )
}

impl Frame {
    /// A place and turn given in the surrounding space, seen from this frame.
    pub fn within(self, other: Frame) -> Frame {
        let back: [[f32; 3]; 3] = std::array::from_fn(|i| std::array::from_fn(|j| self.rot[j][i]));
        let d = std::array::from_fn(|i| other.pos[i] - self.pos[i]);
        Frame { pos: mul_v(back, d), rot: mul_m(back, other.rot) }
    }
}

/// A leg in its trousers (TROUSERS in tools/models/people.py), with room for their
/// folds and for a coat that is flat between its corners: the height on somebody
/// standing, half the width there, how far it comes forward of the bone and how far
/// back.
const LEG: [[f32; 4]; 9] = [
    [1.00, 0.096, 0.114, 0.127],
    [0.93, 0.106, 0.126, 0.138],
    [0.84, 0.110, 0.126, 0.134],
    [0.74, 0.105, 0.117, 0.122],
    [0.63, 0.096, 0.106, 0.108],
    [0.505, 0.090, 0.102, 0.096],
    [0.455, 0.089, 0.098, 0.098],
    [0.37, 0.090, 0.094, 0.107],
    [0.19, 0.084, 0.088, 0.094],
];

/// A coat goes round the legs and not through them. A corner of its skirt that a
/// knee has come past is pushed out of the trouser leg, the way it hung off that
/// leg when standing.
fn drape(rest: [f32; 3], p: &mut [f32; 3], bind: &[Frame; BONES], now: &[Frame; BONES]) {
    let seen = |from: Frame, at: [f32; 3]| from.within(Frame { pos: at, ..Frame::root() }).pos;
    // Thigh and shin each go on a little past the knee: the outside of a bent one is
    // beyond the end of both.
    for (joint, top, end) in [(6, HIP_HEIGHT, 0.46), (9, HIP_HEIGHT, 0.46), (7, 0.505, 0.19), (10, 0.505, 0.19)] {
        let at = seen(now[joint], *p);
        let high = top + at[1];
        if high < end || high > top + 0.045 {
            continue;
        }
        let k = LEG.windows(2).position(|w| high >= w[1][0]).unwrap_or(LEG.len() - 2);
        let (a, b) = (LEG[k], LEG[k + 1]);
        let t = ((a[0] - high) / (a[0] - b[0])).clamp(0.0, 1.0);
        let [_, wide, fore, back]: [f32; 4] = std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t);
        let hung = seen(bind[joint], rest);
        let far = hung[0].hypot(hung[2]).max(1.0e-4);
        let out = [hung[0] / far, hung[2] / far];
        let deep = if out[1] >= 0.0 { fore } else { back };
        // In the leg's own section, made round. A corner that hung closer than the
        // cloth's full width goes back to where it hung.
        let (x, z, u, v) = (at[0] / wide, at[2] / deep, out[0] / wide, out[1] / deep);
        let clear = ((u * u + v * v) * far * far).min(1.0);
        let inside = clear - x * x - z * z;
        if inside <= 1.0e-5 {
            continue;
        }
        let (q, h) = (u * u + v * v, x * u + z * v);
        let push = ((h * h + q * inside).sqrt() - h) / q;
        // At the very top the trousers go with the hips and not with the thigh.
        let much = if top > 0.6 { ((1.03 - high) / 0.15).clamp(0.0, 1.0) } else { 1.0 };
        *p = now[joint].point([at[0] + out[0] * push * much, at[1], at[2] + out[1] * push * much]);
    }
}

/// Corners and their normals, of every group in turn, with the joints at `now`.
pub fn bend(groups: &[&Group], bind: &[Frame; BONES], now: &[Frame; BONES]) -> (Vec<[f32; 3]>, Vec<[f32; 3]>) {
    // From where the model stood to where its joint is.
    let turns: [Frame; BONES] = std::array::from_fn(|b| {
        let from = bind[b].within(Frame { pos: [0.0; 3], rot: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]] });
        Frame { pos: now[b].point(from.pos), rot: mul_m(now[b].rot, from.rot) }
    });
    let count = groups.iter().map(|g| g.pos.len()).sum();
    let (mut pos, mut nor) = (Vec::with_capacity(count), Vec::with_capacity(count));
    for g in groups {
        for i in 0..g.pos.len() {
            let ([a, b], share) = (g.bones[i], g.share[i]);
            let (mut p, mut n) = (turns[a as usize].point(g.pos[i]), turns[a as usize].dir(g.nor[i]));
            if share > 0.0 {
                let (q, m) = (turns[b as usize].point(g.pos[i]), turns[b as usize].dir(g.nor[i]));
                for k in 0..3 {
                    p[k] += (q[k] - p[k]) * share;
                    n[k] += (m[k] - n[k]) * share;
                }
                n = norm3(n);
            }
            if a == 1 && g.pos[i][1] < 0.97 {
                drape(g.pos[i], &mut p, bind, now);
            }
            pos.push(p);
            nor.push(n);
        }
    }
    (pos, nor)
}

/// Where the thing in the hand is, in the figure's own space: its origin is the
/// middle of the fist, +Z along a gun's barrel, +Y up.
pub fn held(joints: &[Frame; BONES], p: &Pose, item: HeldItem) -> Option<Frame> {
    let hand = joints[17];
    match item {
        HeldItem::None => None,
        HeldItem::Rifle if !p.released => Some(hand.child(FIST, -RAKE, 0.0, 0.0)),
        // Fallen: the gun lies on its side by the body.
        HeldItem::Rifle if p.body_x < -0.6 => Some(Frame::root().child([-0.66, 0.035, 0.20], 0.0, 0.45, std::f32::consts::FRAC_PI_2)),
        // Hands up: it hangs across the back.
        HeldItem::Rifle => Some(joints[3].child([0.02, -0.17, -0.205], -1.05, -std::f32::consts::FRAC_PI_2, 0.0)),
        _ => Some(hand.child(FIST, 0.0, 0.0, 0.0)),
    }
}

/// The gun itself, in the chest's frame: slung low across the body, up at the
/// shoulder, or ahead of somebody lying down.
pub(super) fn gun(chest: Frame, p: &Pose) -> Frame {
    if p.body_x > 1.0 {
        return Frame::root().child([-0.05, 0.27, 0.19], -p.body_x - p.sp_x, 0.12, 0.0);
    }
    let low = Frame::root().child(
        [-0.047 + 0.011 * p.stride, -0.182 + 0.012 * p.stride.abs(), 0.274],
        0.55,
        0.72,
        0.05 * p.stride,
    );
    if p.raise <= 0.0 {
        return low;
    }
    // Up, it points where the figure faces, whatever the chest does, and the
    // butt sits in the right shoulder. A shot pushes it back and lifts it.
    let up = chest.within(Frame {
        pos: [
            chest.pos[0] - 0.075,
            chest.pos[1] + 0.035 + 0.012 * p.pulse,
            chest.pos[2] + 0.32 - 0.034 * p.pulse,
        ],
        rot: mat_x(-0.07 * p.pulse),
    });
    between(low, up, p.raise.min(1.0))
}

fn between(a: Frame, b: Frame, t: f32) -> Frame {
    let column = |j: usize| std::array::from_fn(|i| a.rot[i][j] + (b.rot[i][j] - a.rot[i][j]) * t);
    let z = norm3(column(2));
    let x = norm3(super::cross(column(1), z));
    let y = super::cross(z, x);
    Frame {
        pos: std::array::from_fn(|i| a.pos[i] + (b.pos[i] - a.pos[i]) * t),
        rot: std::array::from_fn(|i| [x[i], y[i], z[i]]),
    }
}

/// The wrists of two hands on a gun: the right on its grip, the left under the
/// handguard with its palm up.
pub(super) fn wrists(gun: Frame) -> (Frame, Frame) {
    let grip = gun.child([0.0; 3], RAKE, 0.0, 0.0);
    let right = Frame { pos: grip.point([-FIST[0], -FIST[1], -FIST[2]]), rot: grip.rot };
    let (s, c) = 0.35f32.sin_cos();
    let palm = Frame { pos: gun.point(FORE_END), rot: mul_m(gun.rot, [[-s, 0.0, -c], [-c, 0.0, s], [0.0, 1.0, 0.0]]) };
    let left = Frame { pos: palm.point([FIST[0], -FIST[1], -FIST[2]]), rot: palm.rot };
    (left, right)
}

/// Whether somebody in this state has both hands for a gun.
pub fn grips(state: AnimState) -> bool {
    !matches!(state, AnimState::Dead | AnimState::HandsUp)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{figure::pose, model::Model};
    use std::f32::consts::TAU;

    const PEOPLE: [(&str, bool); 7] = [
        ("soldier", false),
        ("militia", false),
        ("survivor", false),
        ("survivor2", false),
        ("man", false),
        ("woman", true),
        ("elder", false),
    ];
    const STATES: [AnimState; 11] = [
        AnimState::Idle,
        AnimState::Walk,
        AnimState::Run,
        AnimState::Aim,
        AnimState::Shoot,
        AnimState::Loot,
        AnimState::HandsUp,
        AnimState::Crouch,
        AnimState::Prone,
        AnimState::Vault,
        AnimState::Dead,
    ];

    fn far(a: [f32; 3], b: [f32; 3]) -> f32 {
        (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f32>().sqrt()
    }

    #[test]
    fn the_models_stand_on_this_skeleton() {
        for (name, female) in PEOPLE {
            let m = Model::load(name).unwrap();
            let parts: Vec<&Group> = m.groups.iter().collect();
            let bind = bind(female);
            let (pos, _) = bend(&parts, &bind, &bind);
            let all: Vec<_> = parts.iter().flat_map(|g| g.pos.iter().copied()).collect();
            for (a, b) in pos.iter().zip(&all) {
                assert!(far(*a, *b) < 1.0e-4, "{name}: standing still moves a corner");
            }
            let span = |k: usize| all.iter().fold((f32::MAX, f32::MIN), |(lo, hi), p| (lo.min(p[k]), hi.max(p[k])));
            let (lo, hi) = span(1);
            assert!(lo.abs() < 0.01, "{name} stands {lo} off the ground");
            assert!((1.72..1.90).contains(&hi), "{name} is {hi} m tall");
            // Boots, hands and head sit on the joints that move them.
            let mid = |bone: u8| {
                let of: Vec<_> = parts
                    .iter()
                    .flat_map(|g| (0..g.pos.len()).filter(move |&i| g.bones[i][usize::from(g.share[i] > 0.5)] == bone).map(move |i| g.pos[i]))
                    .collect();
                assert!(of.len() > 10, "{name}: nothing hangs on joint {bone}");
                std::array::from_fn::<f32, 3, _>(|k| of.iter().map(|p| p[k]).sum::<f32>() / of.len() as f32)
            };
            for (bone, reach) in [(5u8, 0.16), (8, 0.09), (11, 0.09), (14, 0.11), (17, 0.11)] {
                assert!(far(mid(bone), bind[bone as usize].pos) < reach, "{name}: joint {bone} at {:?}, its part at {:?}", bind[bone as usize].pos, mid(bone));
            }
        }
    }

    #[test]
    fn nobody_tears_in_any_pose() {
        for (name, female) in PEOPLE {
            let m = Model::load(name).unwrap();
            let parts: Vec<&Group> = m.groups.iter().collect();
            let bind = bind(female);
            for item in [HeldItem::None, HeldItem::Rifle] {
                let opts = FigureOpts { item, female };
                for state in STATES {
                    let p = pose(state, if state == AnimState::Run { 6.0 } else { 2.0 }, 1.1, 0.4);
                    let (pos, nor) = bend(&parts, &bind, &super::super::rig::joints(&opts, &p));
                    assert!(nor.iter().all(|n| (far(*n, [0.0; 3]) - 1.0).abs() < 0.01), "{name} {state:?}");
                    let mut base = 0;
                    for g in &parts {
                        for t in g.idx.chunks_exact(3) {
                            for (i, j) in [(0, 1), (1, 2), (2, 0)] {
                                let (i, j) = (t[i] as usize, t[j] as usize);
                                let (was, now) = (far(g.pos[i], g.pos[j]), far(pos[base + i], pos[base + j]));
                                // The front of a long coat spans the knees: in a stride, and
                                // all the more with one of them up at the belt.
                                let slack = match state {
                                    _ if g.bones[i][0] != 1 || g.bones[j][0] != 1 => 0.14,
                                    AnimState::Crouch | AnimState::Vault => 0.40,
                                    _ => 0.30,
                                };
                                assert!(now < was + slack, "{name} {state:?} {item:?} {}: an edge of {was:.3} is now {now:.3}", g.name);
                            }
                        }
                        base += g.pos.len();
                    }
                }
            }
        }
    }

    #[test]
    fn no_knee_comes_through_a_coat() {
        let less = |a: [f32; 3], b: [f32; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
        let cross = |a: [f32; 3], b: [f32; 3]| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
        let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        // Does a look from `o` along `d` meet this triangle?
        let meets = |o: [f32; 3], d: [f32; 3], t: &[[f32; 3]; 3]| {
            let (e, f, s) = (less(t[1], t[0]), less(t[2], t[0]), less(o, t[0]));
            let (p, q) = (cross(d, f), cross(s, e));
            let det = dot(e, p);
            let (u, v, far) = (dot(s, p) / det, dot(d, q) / det, dot(f, q) / det);
            u >= 0.0 && v >= 0.0 && u + v <= 1.0 && far > 1.0e-4
        };
        for (name, female) in PEOPLE {
            let m = Model::load(name).unwrap();
            let parts: Vec<&Group> = m.groups.iter().collect();
            let bind = bind(female);
            let hem = parts.iter().flat_map(|g| g.bones.iter().zip(&g.pos)).filter(|(b, _)| b[0] == 1).map(|(_, p)| p[1]).fold(f32::MAX, f32::min);
            for (state, speed, item) in [(AnimState::Walk, 3.4, HeldItem::None), (AnimState::Run, 6.0, HeldItem::None), (AnimState::Aim, 0.0, HeldItem::Rifle), (AnimState::Crouch, 0.0, HeldItem::Rifle)] {
                for i in 0..if speed > 0.0 { 6 } else { 1 } {
                    let p = pose(state, speed, TAU * i as f32 / 6.0 + 0.2, 0.4);
                    let (pos, _) = bend(&parts, &bind, &super::super::rig::joints(&FigureOpts { item, female }, &p));
                    // The coat, and the trousers it covers on somebody standing.
                    let (mut coat, mut legs, mut base) = (Vec::new(), Vec::new(), 0);
                    for g in &parts {
                        for t in g.idx.chunks_exact(3) {
                            let t = [t[0], t[1], t[2]].map(usize::from);
                            let now = t.map(|k| pos[base + k]);
                            if t.iter().all(|&k| g.bones[k][0] == 1 || g.name == "body") {
                                coat.push(now);
                            } else if g.name == "legs" && t.iter().all(|&k| g.pos[k][1] > hem + 0.03) {
                                legs.push(now);
                            }
                        }
                        base += g.pos.len();
                    }
                    assert!(coat.len() > 200 && legs.len() > 20, "{name}: {} and {} triangles", coat.len(), legs.len());
                    // How much of them shows from where the camera can be, all round.
                    let mut shows = 0.0;
                    for t in &legs {
                        let out = cross(less(t[1], t[0]), less(t[2], t[0]));
                        for w in [[0.34, 0.33, 0.33], [0.7, 0.15, 0.15], [0.15, 0.7, 0.15], [0.15, 0.15, 0.7]] {
                            let at: [f32; 3] = std::array::from_fn(|k| t[0][k] * w[0] + t[1][k] * w[1] + t[2][k] * w[2]);
                            for look in 0..6 {
                                let round = look as f32 * TAU / 6.0;
                                let d = [round.cos() * 0.81, 0.59, round.sin() * 0.81];
                                if dot(out, d) > 0.0 && !coat.iter().any(|c| meets(at, d, c)) {
                                    shows += dot(out, d) * 0.5 / 24.0;
                                }
                            }
                        }
                    }
                    // Down on one knee, a short jacket rides up in front.
                    let most = if state == AnimState::Crouch { 0.0040 } else { 0.0010 };
                    assert!(shows < most, "{name} {state:?} {i}: {:.0} cm2 of the trousers show through the coat", shows * 1.0e4);
                }
            }
        }
    }

    #[test]
    fn boots_stay_on_the_ground_and_the_fallen_lie_on_it() {
        for (name, female) in PEOPLE {
            let m = Model::load(name).unwrap();
            let parts: Vec<&Group> = m.groups.iter().collect();
            let bind = bind(female);
            for item in [HeldItem::None, HeldItem::Rifle] {
                let opts = FigureOpts { item, female };
                for state in [AnimState::Idle, AnimState::Walk, AnimState::Run, AnimState::Aim, AnimState::Shoot, AnimState::Crouch, AnimState::Dead] {
                    let speed = match state {
                        AnimState::Walk => 3.4,
                        AnimState::Run => 6.0,
                        _ => 0.0,
                    };
                    for i in 0..if speed > 0.0 { 12 } else { 1 } {
                        let p = pose(state, speed, TAU * i as f32 / 12.0, 0.4);
                        if state == AnimState::Walk {
                            assert!(p.hip_y > 0.80, "stride {i} drops the hips too far");
                        }
                        let (pos, _) = bend(&parts, &bind, &super::super::rig::joints(&opts, &p));
                        // A fallen man lies on his back, his pack in the snow under him.
                        let under = |b: &[u8; 2]| state == AnimState::Dead && b[0] == 18;
                        let on = parts.iter().flat_map(|g| &g.bones).zip(&pos).filter(|(b, _)| !under(b)).map(|(_, p)| p);
                        let (lo, hi) = on.fold((f32::MAX, f32::MIN), |(lo, hi), p| (lo.min(p[1]), hi.max(p[1])));
                        let into = if state == AnimState::Dead { 0.10 } else { 0.035 };
                        assert!(lo > -into && lo < 0.05, "{name} {state:?} {i}: the lowest corner is at {lo}");
                        if state == AnimState::Dead {
                            assert!(hi < 0.65, "{name} lies {hi} high");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn both_fists_close_on_the_gun() {
        for female in [false, true] {
            let opts = FigureOpts { item: HeldItem::Rifle, female };
            for state in STATES.into_iter().filter(|&s| grips(s) && s != AnimState::Loot) {
                for i in 0..32 {
                    let p = pose(state, if state == AnimState::Run { 6.0 } else { 2.4 }, TAU * i as f32 / 32.0, 0.4);
                    let j = super::super::rig::joints(&opts, &p);
                    let gun = held(&j, &p, HeldItem::Rifle).unwrap();
                    let right = j[17].point(FIST);
                    assert!(far(right, gun.pos) < 1.0e-3, "{state:?}");
                    let left = far(j[14].point([-FIST[0], FIST[1], FIST[2]]), gun.point(FORE_END));
                    // Lying down, the arm is at its longest.
                    let slack = if state == AnimState::Prone { 0.09 } else { 0.02 };
                    assert!(left < slack, "{state:?} {i}: the left hand is {left:.3} m off the handguard");
                    if matches!(state, AnimState::Aim | AnimState::Shoot) {
                        assert!(gun.rot[2][2] > 0.99, "{state:?}: the barrel points {:?}", gun.dir([0.0, 0.0, 1.0]));
                    }
                }
            }
        }
    }
}
