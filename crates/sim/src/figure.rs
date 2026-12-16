//! Articulated winter humanoid figures and stride-locked procedural motion.
//!
//! Modelled after the hierarchical "白面人" rig in `defendtaipei/packages/character-rig`:
//! local +Y is up, local +Z is forward (face, buttons, weapon barrel), local +X is left.

use std::f32::consts::FRAC_PI_2;

pub mod body;
pub mod rig;

pub const THIGH_LEN: f32 = 0.45;
pub const SHIN_LEN: f32 = 0.43;
pub const HIP_HEIGHT: f32 = THIGH_LEN + SHIN_LEN + 0.075;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Role {
    Civilian,
    Militia,
    RussianSoldier,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum AnimState {
    Idle,
    Walk,
    Run,
    Aim,
    Shoot,
    Loot,
    HandsUp,
    Crouch,
    Prone,
    Vault,
    Dead,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum HeldItem {
    #[default]
    None,
    Rifle,
    Molotov,
    Radio,
}

/// What the joints depend on besides the pose.
#[derive(Clone, Copy, Debug, Default)]
pub struct FigureOpts {
    pub item: HeldItem,
    pub female: bool,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Pose {
    pub hip_y: f32,
    pub raise: f32,
    pub pulse: f32,
    pub stride: f32,
    pub released: bool,
    pub free_left: bool,
    pub grounded: bool,
    pub contacts: Option<[[f32;3];2]>,
    pub drift: [f32;2],
    pub hem: f32,
    /// Trailing movement of the scarf, about the shoulder. Radians.
    pub scarf: [f32;2],
    pub toe_pitch: [f32;2],
    pub hip_yaw: f32,
    pub body_x: f32,
    pub body_z: f32,
    pub sp_x: f32,
    pub sp_y: f32,
    pub ch_x: f32,
    pub ch_y: f32,
    pub hd_x: f32,
    pub hd_y: f32,
    /// The head laid over to the right, on a rifle's stock.
    pub hd_z: f32,
    pub th_l: f32,
    pub th_r: f32,
    pub th_lz: f32,
    pub th_rz: f32,
    pub sh_l: f32,
    pub sh_r: f32,
    pub ft_l: f32,
    pub ft_r: f32,
    pub ua_l: f32,
    pub ua_r: f32,
    pub ua_lz: f32,
    pub ua_rz: f32,
    pub ua_ly: f32,
    pub ua_ry: f32,
    pub la_l: f32,
    pub la_r: f32,
}

fn sm(x: f32) -> f32 {
    let t = x.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Stride-locked procedural pose ported from `character-rig/src/motion.ts`.
pub fn pose(state: AnimState, speed: f32, phase: f32, time: f32) -> Pose {
    let mut p = Pose { hip_y: HIP_HEIGHT, grounded: !matches!(state, AnimState::Vault | AnimState::Prone | AnimState::Dead), ..Default::default() };
    if state == AnimState::Dead {
        p.released = true;
        p.body_x = -FRAC_PI_2;
        p.hip_y = 0.17;
        p.ua_lz = 0.28;
        p.ua_rz = -0.22;
        p.th_l = -0.08;
        p.sh_l = 0.18;
        return p;
    }
    if state == AnimState::Prone {
        p.body_x = FRAC_PI_2 * 0.92;
        p.hip_y = 0.20;
        p.sp_x = -0.18;
        p.hd_x = -0.30;
        p.ua_l = -0.55;
        p.ua_r = -0.55;
        p.ua_lz = 0.22;
        p.ua_rz = -0.22;
        p.la_l = -0.60;
        p.la_r = -0.60;
        p.th_l = 0.12;
        p.th_r = -0.08;
        p.sh_l = 0.22;
        p.sh_r = 0.18;
        return p;
    }
    if state == AnimState::Crouch {
        p.raise = 0.68;
        p.hip_y = HIP_HEIGHT * 0.69;
        p.sp_x = 0.24;
        p.ch_x = 0.06;
        p.hd_x = -0.16;
        p.th_l = -1.08;
        p.sh_l = 1.73;
        p.ft_l = -0.65;
        p.th_r = -0.95;
        p.sh_r = 1.71;
        p.ft_r = -0.76;
        p.th_lz = 0.10;
        p.th_rz = -0.10;
        p.sp_y = -0.16;
        p.ua_r = -1.00;
        p.ua_ry = 0.20;
        p.ua_rz = -0.05;
        p.la_r = -0.55;
        p.ua_l = -0.90;
        p.ua_ly = -0.40;
        p.ua_lz = 0.08;
        p.la_l = -0.72;
        return p;
    }
    if state == AnimState::Vault {
        // Root elevation is already applied by the game's vault arc.
        p.hip_y = HIP_HEIGHT - 0.07;
        p.sp_x = 0.32;
        p.ch_x = 0.08;
        p.hd_x = -0.12;
        p.th_l = -1.05;
        p.sh_l = 1.35;
        p.ft_l = -0.25;
        p.th_r = 0.45;
        p.sh_r = 0.65;
        p.ft_r = -0.35;
        p.ua_l = -0.75;
        p.ua_lz = 0.24;
        p.la_l = -0.55;
        p.ua_r = -0.95;
        p.ua_rz = -0.14;
        p.la_r = -0.62;
        return p;
    }

    let s = speed.max(0.0);
    let walk_w = sm(s / 1.2);
    let run_w = sm((s - 3.6) / 2.2);
    let aim_w = if matches!(state, AnimState::Aim | AnimState::Shoot) { 1.0 } else { 0.0 };
    let stride = 0.95 + 0.42 * s;
    let duty = 0.55 - 0.20 * run_w;
    let raw = (stride * duty) / (2.0 * (THIGH_LEN + SHIN_LEN));
    // Bound the passing-to-contact drop. A long gameplay stride should not
    // turn into a split step or pull the hips below a crouching character.
    let amp = walk_w * raw.clamp(0.20, 0.52 + 0.09 * run_w).asin();

    let sl = phase.sin();
    let cl = phase.cos();
    let leg = |sinv: f32, cosv: f32| -> (f32, f32) {
        let flex = cosv.max(0.0) * amp * (1.24 + run_w * 1.23);
        let th = -sinv * amp - flex * 0.35;
        let sh = flex + 0.05 + sinv.max(0.0) * amp * 0.25 * run_w;
        (th, sh)
    };
    (p.th_l, p.sh_l) = leg(sl, cl);
    (p.th_r, p.sh_r) = leg(-sl, -cl);
    p.ft_l = -(p.th_l + p.sh_l) + cl.max(0.0) * amp * 0.45;
    p.ft_r = -(p.th_r + p.sh_r) + (-cl).max(0.0) * amp * 0.45;
    p.stride = sl * walk_w;
    p.raise = aim_w;

    let breath = (time * 1.7).sin();
    let idle_w = 1.0 - walk_w;
    // Vertical reach from the rendered leg, so one sole stays planted.
    let reach = |th: f32, sh: f32| THIGH_LEN * th.cos() + SHIN_LEN * (th + sh).cos();
    p.hip_y = 0.078 + reach(p.th_l, p.sh_l).max(reach(p.th_r, p.sh_r));
    p.hip_yaw = -sl * amp * 0.25 + idle_w * (time * 0.37).sin() * 0.05;
    p.sp_y = sl * amp * 0.32;
    p.ch_y = -sl * amp * 0.10;
    p.th_lz = idle_w * 0.04 + 0.05 * walk_w + 0.04 * run_w;
    p.th_rz = -idle_w * 0.03 - 0.05 * walk_w - 0.04 * run_w;
    p.ch_x = breath * 0.018 * idle_w - run_w * 0.05;
    p.hd_x = -breath * 0.012;
    p.hd_y = idle_w * (time * 0.29).sin() * 0.30 * (1.0 - aim_w);
    p.sp_x = 0.04 + run_w * 0.22 + walk_w * 0.04;

    p.ua_l = p.th_r * 0.85;
    p.ua_r = p.th_l * 0.85;
    p.ua_lz = 0.12 + run_w * 0.08 + breath * 0.01;
    p.ua_rz = -0.12 - run_w * 0.08 - breath * 0.01;
    p.la_l = -0.18 - amp * 0.35 - run_w * 0.95 + (-p.th_r).max(0.0) * 0.25;
    p.la_r = -0.18 - amp * 0.35 - run_w * 0.95 + (-p.th_l).max(0.0) * 0.25;

    match state {
        AnimState::Aim | AnimState::Shoot => {
            let kick = if state == AnimState::Shoot { -0.14 } else { 0.0 };
            p.pulse = if state == AnimState::Shoot { 1.0 } else { 0.0 };
            // Side on to the target, the left shoulder ahead, the cheek on the
            // stock and the eyes still where the gun points.
            p.sp_y -= 0.25;
            p.ch_y -= 0.30;
            p.hd_y += 0.55;
            p.hd_x += 0.10;
            p.hd_z = 0.20;
            p.sp_x += 0.03;
            p.ch_x += 0.05;
            if walk_w <= 0.0 {
                // One boot ahead of the other.
                (p.th_l, p.sh_l, p.ft_l) = (-0.25, 0.16, 0.09);
                (p.th_r, p.sh_r, p.ft_r) = (0.17, 0.14, -0.31);
                (p.th_lz, p.th_rz) = (0.08, -0.09);
                p.hip_y = 0.078 + reach(p.th_l, p.sh_l).max(reach(p.th_r, p.sh_r));
            }
            p.ua_r = -1.05 + kick;
            p.ua_ry = 0.22;
            p.ua_rz = -0.05;
            p.la_r = -0.58 + kick * 0.5;
            p.ua_l = -0.95;
            p.ua_ly = -0.42;
            p.ua_lz = 0.08;
            p.la_l = -0.75;
        }
        AnimState::Loot => {
            p.free_left = true;
            p.sp_x = 0.48;
            p.ua_l = -0.85;
            p.ua_r = -0.85;
            p.la_l = -0.35;
            p.la_r = -0.35;
        }
        AnimState::HandsUp => {
            p.released = true;
            p.ua_l = -1.45;
            p.ua_r = -1.45;
            p.ua_lz = 0.35;
            p.ua_rz = -0.35;
            p.la_l = -0.85;
            p.la_r = -0.85;
        }
        _ => {}
    }
    p
}

#[derive(Clone, Copy, PartialEq)]
pub struct Frame {
    pub pos: [f32; 3],
    pub rot: [[f32; 3]; 3],
}

impl Frame {
    fn root() -> Self {
        Self { pos: [0.0; 3], rot: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]] }
    }

    fn child(self, offset: [f32; 3], rx: f32, ry: f32, rz: f32) -> Self {
        let p = self.point(offset);
        // Apply Rz then Rx then Ry in local child axes, matching standard character joints.
        let m = mul_m(mul_m(mat_y(ry), mat_x(rx)), mat_z(rz));
        Self { pos: p, rot: mul_m(self.rot, m) }
    }

    fn point(self, v: [f32; 3]) -> [f32; 3] {
        let r = mul_v(self.rot, v);
        [self.pos[0] + r[0], self.pos[1] + r[1], self.pos[2] + r[2]]
    }

    fn dir(self, n: [f32; 3]) -> [f32; 3] {
        mul_v(self.rot, n)
    }
}

fn mat_x(a: f32) -> [[f32; 3]; 3] {
    let (s, c) = a.sin_cos();
    [[1.0, 0.0, 0.0], [0.0, c, -s], [0.0, s, c]]
}

fn mat_y(a: f32) -> [[f32; 3]; 3] {
    let (s, c) = a.sin_cos();
    [[c, 0.0, s], [0.0, 1.0, 0.0], [-s, 0.0, c]]
}

fn mat_z(a: f32) -> [[f32; 3]; 3] {
    let (s, c) = a.sin_cos();
    [[c, -s, 0.0], [s, c, 0.0], [0.0, 0.0, 1.0]]
}

fn mul_v(m: [[f32; 3]; 3], v: [f32; 3]) -> [f32; 3] {
    [
        m[0][0] * v[0] + m[0][1] * v[1] + m[0][2] * v[2],
        m[1][0] * v[0] + m[1][1] * v[1] + m[1][2] * v[2],
        m[2][0] * v[0] + m[2][1] * v[1] + m[2][2] * v[2],
    ]
}

fn mul_m(a: [[f32; 3]; 3], b: [[f32; 3]; 3]) -> [[f32; 3]; 3] {
    let mut out = [[0.0; 3]; 3];
    for r in 0..3 {
        for c in 0..3 {
            out[r][c] = a[r][0] * b[0][c] + a[r][1] * b[1][c] + a[r][2] * b[2][c];
        }
    }
    out
}

fn norm3(v: [f32; 3]) -> [f32; 3] {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1.0e-6);
    [v[0] / l, v[1] / l, v[2] / l]
}

// Shared by precomputed crowd poses and the small live player palette.
// Both elbows are solved in chest space, preserving the authored bone lengths.
fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn arm_frames(chest: Frame, shoulder: [f32; 3], wrist: Frame) -> (Frame, Frame, Frame) {
    let delta = std::array::from_fn(|i| wrist.pos[i] - shoulder[i]);
    let axis = norm3(delta);
    let reach = dot(delta, delta).sqrt().clamp(0.011, 0.5299);
    let along = (0.27 * 0.27 - 0.26 * 0.26 + reach * reach) / (2.0 * reach);
    let height = (0.27 * 0.27 - along * along).max(0.0).sqrt();
    // The elbow hangs down, back and a little out.
    let pole = [0.35 * shoulder[0].signum(), -0.8, -0.6];
    let bend = norm3(cross(axis, cross(pole, axis)));
    // It is a hinge: both halves of the arm turn about the same line.
    let hinge = cross(axis, bend);
    let elbow = std::array::from_fn(|i| shoulder[i] + axis[i] * along + bend[i] * height);
    let end = std::array::from_fn(|i| shoulder[i] + axis[i] * reach);
    let bone = |a: [f32; 3], b: [f32; 3]| {
        let y = norm3(std::array::from_fn(|i| a[i] - b[i]));
        let z = cross(hinge, y);
        Frame { pos: chest.point(a), rot: mul_m(chest.rot, std::array::from_fn(|i| [hinge[i], y[i], z[i]])) }
    };
    (bone(shoulder, elbow), bone(elbow, end), Frame { pos: chest.point(end), rot: mul_m(chest.rot, wrist.rot) })
}

fn arms(chest: Frame, p: &Pose, k: f32, item: HeldItem) -> [(Frame, Frame, Frame); 2] {
    let left = [0.21 * k, 0.01, 0.0];
    let right = [-0.21 * k, 0.01, 0.0];
    let free = |joint, x, y, z, flex| {
        let upper = chest.child(joint, x, y, z);
        let lower = upper.child([0.0, -0.27, 0.0], flex, 0.0, 0.0);
        (upper, lower, lower.child([0.0, -0.26, 0.0], FRAC_PI_2 + 0.12 * flex, 0.0, 0.0))
    };
    let free_l = || free(left, p.ua_l, p.ua_ly, p.ua_lz, p.la_l);
    let free_r = || free(right, p.ua_r, p.ua_ry, p.ua_rz, p.la_r);
    if p.released || item == HeldItem::None {
        return [free_l(), free_r()];
    }
    if item != HeldItem::Rifle {
        let a = p.raise;
        let (lift, forward, tilt) = if item == HeldItem::Radio { (0.34, -0.085, 0.0) } else { (0.28, 0.14, 0.8) };
        let socket = Frame::root().child(
            [-0.23 + 0.063 * a, -0.35 + lift * a, 0.244 + forward * a + p.ua_r * 0.033],
            tilt * a - p.sp_x - p.ch_x,
            0.0,
            0.06 * p.ua_r,
        );
        return [free_l(), arm_frames(chest, right, socket)];
    }
    let (support, grip) = body::wrists(body::gun(chest, p));
    [if p.free_left { free_l() } else { arm_frames(chest, left, support) }, arm_frames(chest, right, grip)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn walking_and_running_swing_the_limbs_and_aiming_raises_the_arms() {
        let idle = pose(AnimState::Idle, 0.0, 0.0, 0.0);
        let walk = pose(AnimState::Walk, 3.4, 1.4, 0.5);
        let run = pose(AnimState::Run, 6.0, 1.4, 0.5);
        let aim = pose(AnimState::Aim, 0.0, 0.0, 0.5);
        let up = pose(AnimState::HandsUp, 0.0, 0.0, 0.5);
        assert!(idle.th_l.abs() < 1.0e-5);
        assert!(walk.th_l.abs() > 0.15);
        assert!(run.sp_x > walk.sp_x);
        assert!(aim.ua_r < -0.9 && aim.ua_l < -0.8);
        assert!(up.ua_l < -1.3 && up.ua_r < -1.3);
    }
}
