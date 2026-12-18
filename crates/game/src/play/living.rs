//! Physical accents over authoritative state. Nothing here ticks the world.
use super::{
    driver::Spring,
    seasons::PINE,
    snow::{spot, Surface},
    PlayState,
};
use bevy::prelude::*;
use sim::{
    figure::{rig, AnimState, Frame, Pose},
    geom::{hash01, P2},
    look::{Rgb, SnowCover},
    soup::{linear, world, Soup},
    street::Front,
    surface::{Pen, Surface as Made},
    survival::{Weather, WorldSim},
};

pub(super) fn civilian(p: &mut Pose, kind: u8, state: AnimState, frame: u8) {
    let k = kind as f32 - 2.;
    let phase = std::f32::consts::TAU * frame as f32 / super::motion::frames(state) as f32;
    let glance = (phase + 1.7 * k).sin();
    p.body_z += k * 0.026;
    p.hd_y += glance * if state == AnimState::Idle { 0.47 } else { 0.12 };
    p.sp_x += 0.025 * (k + 2.);
    if matches!(state, AnimState::Walk | AnimState::Run) {
        p.ua_l += k * 0.08 * phase.sin();
        p.ua_r -= k * 0.073 * phase.sin();
        p.ch_y += k * 0.037 * glance;
        if kind == 2 || kind == 4 {
            p.la_l -= 0.78;
            p.ua_l -= 0.18;
        }
    }
    if state == AnimState::Crouch {
        p.hd_x += 0.28;
        p.sp_x += 0.24;
        p.hd_y += 0.46 * glance;
        p.ua_l = -0.94;
        p.la_l = -1.72;
        p.ua_lz = 0.28;
        if kind % 2 == 0 {
            p.ua_r = -0.87;
            p.la_r = -1.62;
            p.ua_rz = -0.3;
        }
    }
}

fn gust(time: f64) -> f32 {
    let t = super::motion::sway(time);
    (0.50 + 0.29 * (t * 0.83).sin() + 0.21 * (t * 2.03).sin()).clamp(0., 1.)
}

#[derive(Default)]
pub(super) struct Gesture {
    last: Option<(u8, f64, P2)>,
    palms: [f32; 2],
    targets: [[f32; 3]; 2],
}
impl Gesture {
    pub fn shape(
        &mut self,
        sim: &WorldSim,
        ground: &sim::walk::Ground,
        surface: &Surface,
        pose: &mut Pose,
        id: u8,
        at: P2,
        yaw: f32,
        state: AnimState,
        speed: f32,
        free: bool,
        outside: bool,
    ) {
        let t = sim.sim_time;
        let dt = match self.last.replace((id, t, at)) {
            Some((who, prev, pos))
                if who == id && (0.0..=0.45).contains(&(t - prev)) && pos.dist(at) < 3. =>
            {
                (t - prev) as f32
            }
            _ => {
                self.palms = [0.; 2];
                0.
            }
        };
        if !outside
            || !pose.grounded
            || !matches!(
                state,
                AnimState::Walk
                    | AnimState::Idle
                    | AnimState::Run
                    | AnimState::Crouch
                    | AnimState::Loot
            )
        {
            self.palms = [0.; 2];
            return;
        }
        let dir = P2::new(yaw.cos(), yaw.sin());
        let left = dir.right().mul(-1.);
        if let Some(feet) = &mut pose.contacts {
            // Resolve each boot independently where packed snow meets the kerb.
            let base = surface.at(at);
            for f in feet {
                let q = at.add(left.mul(f[0])).add(dir.mul(f[2]));
                f[1] += (surface.at(q) - base).clamp(-0.095, 0.13);
            }
        }
        let wind = gust(t)
            * if sim.weather == Weather::Flurries {
                1.
            } else {
                0.45
            };
        pose.scarf[1] += wind * left.x * 0.26;
        pose.hem += wind * 0.077;
        let tense = if sim.alert_stage >= 2 {
            1.
        } else if sim.blackout {
            0.63
        } else {
            0.
        };
        let t = super::motion::sway(t);
        let beat = (t * 1.9 + id as f32 * 2.32).sin();
        if matches!(state, AnimState::Walk | AnimState::Idle | AnimState::Run) {
            // A short look over one shoulder, followed by the chest, plus
            // shallow breathing. Hands in use keep their authored pose.
            let look = tense * beat.powi(7) * (1. - speed / 8.).max(0.);
            pose.hd_y += 0.56 * look;
            pose.ch_y += 0.13 * look;
            pose.hd_x += 0.065 * tense;
            pose.sp_x += 0.038 * tense * (1. + (t * 6.2).sin());
            if free && speed < 1.4 {
                let fold = (0.18 + 0.41 * tense + wind * 0.44) * (1. - speed / 1.4);
                pose.la_l -= fold * 1.11;
                pose.ua_l -= fold * 0.34;
            }
        }
        if !free {
            self.palms = [0.; 2];
            return;
        }
        let mut aim = [0.; 2];
        if speed < 3.2 {
            if let Some((q, door)) = ground.handhold(at, &sim.interiors) {
                let delta = q.sub(at);
                let side = delta.dot(left);
                let ahead = delta.dot(dir);
                let j = if side >= 0. { 0 } else { 1 };
                let w = ((0.78 - delta.len()) / 0.28).clamp(0., 1.)
                    * ((ahead + 0.16) / 0.22).clamp(0., 1.)
                    * ((3.2 - speed) / 1.25).clamp(0., 1.);
                let offset = if door { 0.05 } else { 0.14 };
                let contact = delta.mul((1. - offset / delta.len().max(0.15)).max(0.));
                if w > 0. {
                    self.targets[j] = [
                        contact.dot(left),
                        if door { 1.08 } else { 1.23 },
                        contact.dot(dir),
                    ];
                    aim[j] = w;
                    pose.hd_y += w * 0.31 * side.signum();
                    pose.hd_x += w * if door { 0.25 } else { 0.09 };
                }
            }
        }
        for (i, a) in aim.iter().enumerate() {
            self.palms[i] += (a - self.palms[i]) * (1. - (-dt * 13.).exp());
        }
    }
    pub fn touch(&self, frames: &mut [Frame; rig::BONES]) {
        for i in 0..2 {
            if self.palms[i] > 0.01 {
                rig::brace(frames, i == 0, self.targets[i], self.palms[i]);
            }
        }
    }
}

#[derive(Default)]
pub(super) struct Ride {
    last: Option<(P2, f32, f64)>,
    velocity: f32,
    pitch: Spring,
    roll: Spring,
    distance: f32,
    tilt: Quat,
    height: f32,
}

impl Ride {
    pub fn update(&mut self, p: P2, yaw: f32, t: f64, surface: &Surface) -> Transform {
        let base = Quat::from_rotation_y(yaw + std::f32::consts::FRAC_PI_2);
        let (old, angle, then) = self.last.unwrap_or((p, yaw, t));
        let dt = (t - then) as f32;
        let step = p.dist(old);
        if self.last.is_none() || !(0.0..=0.5).contains(&dt) || step > dt * 26. + 0.18 {
            *self = Self {
                height: surface.at(p),
                ..default()
            };
        } else if dt > 0. {
            let speed = step / dt;
            let braking = (self.velocity - speed) / dt;
            self.velocity += (speed - self.velocity) * (1. - (-dt * 10.).exp());
            let turn = (yaw - angle).sin() / dt;
            self.distance += step;
            let bumps = (self.distance * 3.7).sin() * (speed * 0.0025).min(0.018);
            let pitch = self
                .pitch
                .follow((braking * 0.0017).clamp(-0.042, 0.044) + bumps, dt, 7.);
            let roll =
                self.roll
                    .follow((turn * speed * 0.008).clamp(-0.058, 0.058) - bumps, dt, 5.8);
            self.tilt = Quat::from_rotation_x(pitch) * Quat::from_rotation_z(roll);
            if step > 0. {
                self.height = surface.at(p);
            }
        }
        self.last = Some((p, yaw, t));
        Transform::from_xyz(p.x, self.height, -p.y).with_rotation(base * self.tilt)
    }
}

#[derive(Component)]
pub(super) struct Goods;
#[derive(Resource, Default)]
pub(super) struct Streets {
    last: Vec<(P2, Front)>,
    winter: bool,
    sites: Vec<(usize, P2, P2, f32)>,
    vents: Vec<(P2, f32)>,
    chunks: Vec<Entity>,
}
pub(super) fn setup(mut commands: Commands) {
    commands.insert_resource(Streets::default());
}
pub(super) const OAK: Rgb = Rgb {
    r: 0.61,
    g: 0.39,
    b: 0.22,
};
pub(super) const WOOD: Rgb = Rgb {
    r: 0.34,
    g: 0.23,
    b: 0.18,
};
pub(super) const CYAN: Rgb = Rgb {
    r: 0.14,
    g: 0.36,
    b: 0.40,
};
pub(super) const PAPER: Rgb = Rgb {
    r: 0.89,
    g: 0.81,
    b: 0.61,
};
pub(super) const COAL: Rgb = Rgb {
    r: 0.16,
    g: 0.15,
    b: 0.17,
};
pub(super) const RED: Rgb = Rgb {
    r: 0.73,
    g: 0.16,
    b: 0.08,
};
pub(super) const FROST: Rgb = Rgb {
    r: 0.78,
    g: 0.82,
    b: 0.86,
};

/// Something small and round in a box of its kind: an apple, a frozen pear, a lump of coal.
fn round(g: &mut Soup, at: P2, foot: f32, r: f32, colour: Rgb) {
    const SIDES: u32 = 6;
    let (first, c, uv) = (g.pos.len() as u32, linear(colour), g.pen.uv());
    for (up, out) in [(0.0f32, 1.0f32), (0.69, 0.72)] {
        for k in 0..SIDES {
            let a = k as f32 / SIDES as f32 * std::f32::consts::TAU;
            let d = P2::new(a.cos(), a.sin());
            g.pos.push(world(at.add(d.mul(r * out)), foot + r * up));
            g.nor.push([d.x * out, up, -d.y * out]);
        }
    }
    g.pos.push(world(at, foot + r));
    g.nor.push([0.0, 1.0, 0.0]);
    g.col.resize(g.pos.len(), c);
    g.uv.resize(g.pos.len(), uv);
    for k in 0..SIDES {
        let (i, j) = (first + k, first + (k + 1) % SIDES);
        g.idx.extend([i, j, j + SIDES, i, j + SIDES, i + SIDES, i + SIDES, j + SIDES, first + 2 * SIDES]);
    }
}

/// Something flat that lies on the ground.
pub(super) fn sheet(g: &mut Soup, at: P2, up: f32, size: [f32; 2], yaw: f32, colour: Rgb) {
    let (u, v) = (P2::new(yaw.cos(), yaw.sin()), P2::new(-yaw.sin(), yaw.cos()));
    let ring = [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)].map(|(a, b): (f32, f32)| at.add(u.mul(a * size[0])).add(v.mul(b * size[1])));
    g.flat(&ring, up, colour);
}

/// Derive the same small diorama even if intermediate days were slept through.
fn goods(g: &mut Soup, at: P2, dir: P2, base: f32, f: Front, i: usize, winter: bool) {
    let key = i as i64;
    let h = |n: u32| hash01(key, n);
    let yaw = dir.y.atan2(dir.x);
    let pt = |x: f32, z: f32| at.add(dir.mul(x)).add(dir.right().mul(z));
    let lies = if winter { 1.0 } else { 0.0 };
    // Boards lie along, snow on whatever faces up.
    let boards = Pen { turn: 64, ..Pen::new(Made::Wood, 0.45 * lies, 0.45) };
    // What is for sale is wiped off now and then.
    let wares = Pen::new(Made::Plain, 0.16 * lies, 0.0);
    let drift = Pen::new(Made::Snow, 1.0, 0.2);
    let stack = f.layers(i) as u32;
    // Two boxes of slats, open at the top. A searched shop has empty ones and loose
    // wrapping. No loot or pathing state is created by the art.
    for j in 0..2u32 {
        let mid = pt(j as f32 * 0.79, if j == 1 { 0.12 } else { 0. });
        let tilt = yaw + 0.09 * (h(20 + j) - 0.5);
        let way = P2::new(tilt.cos(), tilt.sin());
        let on = |u: f32, v: f32| mid.add(way.mul(u)).add(way.right().mul(v));
        g.pen = boards;
        g.boxed(mid, base + 0.02, [0.70, 0.03, 0.54], tilt, WOOD);
        for (u, v) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
            g.boxed(on(u * 0.335, v * 0.255), base, [0.05, 0.29, 0.05], tilt, WOOD);
        }
        for n in 0..4u32 {
            let (hand, up) = ((n % 2) as f32 * 2. - 1., base + 0.05 + (n / 2) as f32 * 0.125);
            let tone = |k: u32| OAK.mix(WOOD, 0.55 * h(100 + j * 16 + n * 2 + k));
            g.boxed(on(0., hand * 0.287), up, [0.74, 0.095, 0.022], tilt, tone(0));
            g.boxed(on(hand * 0.363, 0.), up, [0.022, 0.095, 0.55], tilt, tone(1));
        }
        if winter && stack > 0 {
            g.pen = drift;
            g.block(on(0., -0.287), base + 0.27, [0.75, 0.022 + 0.008 * stack as f32, 0.05], tilt, 0.012, FROST);
        }
        if f.searched {
            continue;
        }
        // What is sold out here in the cold, heaped a little: red haws, cabbages,
        // tangerines, frozen pears. When the power is out it is coal.
        let (ware, r) = match (i + j as usize) % 4 {
            _ if f.outage => (COAL, 0.074),
            0 => (RED, 0.062),
            1 => (PAPER.mix(PINE, 0.35), 0.108),
            2 => (RED.mix(OAK, 0.55), 0.060),
            _ => (COAL.mix(WOOD, 0.45), 0.066),
        };
        g.pen = wares;
        g.boxed(mid, base + 0.05, [0.68, 0.155, 0.52], tilt, ware.mix(COAL, 0.55));
        let (m, n) = ((0.66 / (2. * r)) as u32, (0.50 / (2. * r)) as u32);
        for k in 0..m * n {
            let s = |q: u32| h(1000 + j * 512 + k * 8 + q);
            let place = |k: u32, m: u32| (k as f32 + 0.5) / m as f32 * 2. - 1.;
            let (u, v) = (place(k % m, m), place(k / m, n));
            let p = on(u * 0.33 + (s(0) - 0.5) * r * 0.6, v * 0.25 + (s(1) - 0.5) * r * 0.6);
            let foot = base + 0.18 + 0.075 * (1. - 0.5 * (u * u + v * v)) + 0.02 * s(2);
            let bruise = if s(4) < 0.5 { WOOD } else { PAPER };
            round(g, p, foot, r * (0.88 + 0.22 * s(3)), ware.mix(bruise, 0.24 * s(5)));
        }
    }
    if f.displaced {
        // Canvas over it on four sticks, from the wall down towards the street.
        let (back, front) = (base + 1.36, base + 1.12);
        g.pen = Pen::new(Made::Wood, 0., 0.5);
        for (x, z, up) in [(-0.36, -0.46, back), (1.16, -0.46, back), (-0.36, 0.44, front), (1.16, 0.44, front)] {
            g.boxed(pt(x, z), base, [0.055, up - base, 0.055], yaw, WOOD);
        }
        g.pen = Pen::new(Made::Plain, 0.80 * lies, 0.0);
        for w in [(-0.56, back + 0.02), (-0.05, (back + front) * 0.5 - 0.035), (0.53, front + 0.01), (0.55, front - 0.14)].windows(2) {
            let edge = |x: f32, (z, up): (f32, f32)| world(pt(x, z), up);
            g.panel([edge(-0.48, w[1]), edge(1.28, w[1]), edge(1.28, w[0]), edge(-0.48, w[0])], CYAN);
        }
    }
    if i % 3 == 0 && !f.outage {
        // Warm drink urn. Keep the spout clear of the canopy.
        let (p, b) = (pt(-0.69, 0.13), base + 0.38);
        g.pen = boards;
        g.boxed(p, base, [0.43, 0.38, 0.50], yaw, WOOD);
        g.pen = Pen::default();
        g.turned(p, &[(b, 0.145), (b + 0.02, 0.157), (b + 0.34, 0.157), (b + 0.36, 0.145)], 14, CYAN);
        g.turned(p, &[(b + 0.355, 0.166), (b + 0.38, 0.166), (b + 0.42, 0.05), (b + 0.42, 0.)], 14, PAPER);
        g.turned(p, &[(b + 0.42, 0.026), (b + 0.455, 0.034), (b + 0.47, 0.)], 8, COAL);
    }
    if f.outage {
        // An iron stove with its ring red.
        let p = pt(-0.68, 0.04);
        g.pen = Pen::default();
        g.turned(p, &[(base, 0.21), (base + 0.05, 0.235), (base + 0.44, 0.235), (base + 0.50, 0.20), (base + 0.50, 0.)], 12, COAL);
        g.turned(p, &[(base + 0.355, 0.243), (base + 0.41, 0.243)], 12, RED);
    }
    // Split timber against the cold, more of it as the weeks go by.
    g.pen = boards;
    for n in 0..stack * 3 {
        let s = |q: u32| h(681 + n * 4 + q);
        let row = (n % 3) as f32 - 1.;
        g.boxed(
            pt(1.69 + 0.10 * (s(0) - 0.5), 0.08 + row * 0.158),
            base + (n / 3) as f32 * 0.121,
            [0.91 + 0.22 * s(1), 0.112, 0.146],
            yaw + 0.07 * (s(2) - 0.5),
            OAK.mix(WOOD, s(3)),
        );
    }
    if stack > 1 && winter {
        g.pen = drift;
        g.block(pt(1.67, 0.07), base + stack as f32 * 0.121, [1.04, 0.07, 0.48], yaw, 0.03, FROST);
    }
    if f.searched || f.displaced {
        g.pen = Pen::default();
        for j in 0..5u32 {
            let p = pt(h(41 + j) * 1.47, 0.52 + h(61 + j) * 0.64);
            sheet(g, p, base + 0.012 + j as f32 * 0.001, [0.20, 0.28], yaw + h(771 + j) * 4., PAPER);
        }
    }
}

pub(super) fn rebuild(
    play: Res<PlayState>,
    season: Res<crate::SeasonShown>,
    heihe: Res<crate::Heihe>,
    mut commands: Commands,
    surface: Res<Surface>,
    mut cache: ResMut<Streets>,
    mut meshes: ResMut<Assets<Mesh>>,
    mats: Res<crate::Mats>,
    mut show: Query<&mut Visibility, With<Goods>>,
) {
    let sim = &play.sim;
    let hide = !play.started || sim.active_interior.is_some() || sim.doors.is_empty();
    for mut v in &mut show {
        v.set_if_neq(if hide {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
    if hide {
        return;
    }
    let snow = season.0.snow != SnowCover::None;
    let remap = surface.is_changed()
        || cache.last.len() != sim.doors.len()
        || cache
            .last
            .iter()
            .zip(&sim.doors)
            .any(|((p, _), d)| *p != d.at);
    if !remap
        && cache.winter == snow
        && cache
            .last
            .iter()
            .enumerate()
            .all(|(i, (_, f))| *f == Front::read(sim, i))
    {
        return;
    }
    if remap {
        // Only layout or surface changes invalidate projection onto the street.
        // A door opening, power cut or new day must not move an entire stall.
        cache.sites.clear();
        let mut sites = Vec::<P2>::new();
        for (i, door) in sim.doors.iter().enumerate() {
            // Keep the centre of every actual doorway clear. Face the street.
            let normal = heihe
                .ground
                .handhold(door.at, &[])
                .map(|(q, _)| door.at.sub(q).norm())
                .filter(|v| v.len() > 0.5)
                .unwrap_or_else(|| {
                    let mut best = (f32::MAX, P2::new(0., -1.));
                    for road in &heihe.city.roads {
                        for seg in road.line.windows(2) {
                            let p = sim::geom::nearest_on_segment(door.at, seg[0], seg[1]);
                            let d = p.dist(door.at);
                            if d < best.0 && d > 0.01 {
                                best = (d, p.sub(door.at).norm());
                            }
                        }
                    }
                    best.1
                });
            let dir = normal.right().mul(-1.);
            let mut pos = door.at.add(dir.mul(1.73)).add(normal.mul(0.71));
            if !heihe.ground.free(pos, 0.38) || sites.iter().any(|p| p.dist(pos) < 2.65) {
                pos = door.at.sub(dir.mul(2.83)).add(normal.mul(0.85));
            }
            if !heihe.ground.free(pos, 0.38) || sites.iter().any(|p| p.dist(pos) < 2.65) {
                continue;
            }
            let y = surface.at(pos);
            sites.push(pos);
            cache.sites.push((i, pos, dir, y));
        }
    }
    cache.winter = snow;
    cache.last.clear();
    cache.last.extend(
        sim.doors
            .iter()
            .enumerate()
            .map(|(i, d)| (d.at, Front::read(sim, i))),
    );
    cache.vents.clear();
    let mut g = Soup::default();
    for n in 0..cache.sites.len() {
        let (i, pos, dir, y) = cache.sites[n];
        let f = cache.last[i].1;
        if i % 3 == 0 && !f.outage {
            cache
                .vents
                .push((pos.sub(dir.mul(0.69)).add(dir.right().mul(0.13)), y));
        }
        goods(&mut g, pos, dir, y, f, i, snow);
        let door = sim.doors[i].at.sub(pos).dot(dir);
        super::seasons::verge(&mut g, &surface, pos, dir, door, f, i, snow);
    }
    for id in cache.chunks.drain(..) {
        commands.entity(id).despawn();
    }
    // Tight bounds per tile let the camera and shadow passes cull distant
    // groups. No mesh or command traffic on the ordinary walking frame.
    for tile in g.chunks(54.) {
        let entity = commands
            .spawn((
                Goods,
                Mesh3d(meshes.add(crate::patina::town(&tile))),
                MeshMaterial3d(mats.town.clone()),
                Visibility::Inherited,
            ))
            .id();
        cache.chunks.push(entity);
    }
}

impl Streets {
    pub fn air(&self, g: &mut Soup, sim: &WorldSim, surface: &Surface) {
        if !self.winter || sim.active_interior.is_some() {
            return;
        }
        let t = sim.sim_time;
        let wind = gust(t);
        let origin = sim.player_at;
        let opacity = if sim.hour.rem_euclid(24.) < 7. || sim.hour.rem_euclid(24.) > 17. {
            0.38
        } else {
            1.
        };
        let snow = [0.84, 0.89, 0.96, 0.28 * opacity];
        // Light leaking onto packed snow stops when the shop loses power.
        for &(i, p, dir, y) in &self.sites {
            if p.dist(origin) > 34. {
                continue;
            }
            let q = p.add(dir.mul(0.38));
            let centre = Vec3::from_array(world(q, y + 0.018));
            spot(
                g,
                centre,
                Vec3::X * 1.55,
                Vec3::Z * 0.79,
                [0.037, 0.048, 0.07, 0.42],
            );
            if opacity < 0.5 && !self.last[i].1.outage {
                let c = centre + Vec3::from_array(world(dir.right().mul(0.63), 0.));
                spot(g, c, Vec3::X * 2.3, Vec3::Z * 1.7, [1., 0.46, 0.14, 0.21]);
            }
        }
        for &(p, y) in &self.vents {
            if p.dist(origin) > 45. {
                continue;
            }
            for j in 0..5 {
                let age = ((t * 0.42).fract() as f32 + j as f32 * 0.2 + p.x).rem_euclid(1.);
                let c = Vec3::from_array(world(p, y + 0.84 + age * 1.5))
                    + Vec3::new(age * age * (0.56 + wind), 0., age * 0.29);
                let size = 0.16 + age * 0.47;
                spot(
                    g,
                    c,
                    Vec3::X * size,
                    Vec3::new(0., size * 1.5, size * 0.19),
                    [snow[0], snow[1], snow[2], snow[3] * (1. - age) * 1.4],
                );
            }
        }
        // A small set of wind streaks anchored to street cells, never to the camera.
        let cx = (origin.x / 8.).floor() as i32;
        let cy = (origin.y / 8.).floor() as i32;
        for x in cx - 2..=cx + 2 {
            for y in cy - 2..=cy + 2 {
                let key = x as i64 * 113 + y as i64;
                let age = ((t * 0.32).fract() as f32 + hash01(key, 7)).fract();
                let p = P2::new(
                    x as f32 * 8. + hash01(key, 1) * 5. + age * 5.3,
                    y as f32 * 8. + hash01(key, 4) * 8. - age,
                );
                let a =
                    (age * std::f32::consts::PI).sin() * wind * (1. - origin.dist(p) / 19.).max(0.);
                if a < 0.08 {
                    continue;
                }
                let c = Vec3::from_array(world(p, surface.at(p) + 0.07 + 0.11 * age));
                let m = if sim.weather == Weather::Flurries {
                    0.52
                } else {
                    0.24
                };
                spot(
                    g,
                    c,
                    Vec3::new(1.1 + wind, 0.08, 0.32),
                    Vec3::Z * 0.34,
                    [0.92, 0.95, 1., m * a * opacity],
                );
            }
        }
        for tr in sim
            .tracks
            .iter()
            .rev()
            .filter(|tr| tr.is_vehicle && tr.age < 2.5 && origin.dist(tr.at) < 58.)
            .take(14)
        {
            let age = tr.age / 2.5;
            let h = surface.at(tr.at) + 0.12 + age * 0.52;
            for side in [-1., 1.] {
                let p = tr
                    .at
                    .add(tr.dir.right().mul((0.91 + age * 0.63) * side))
                    .add(P2::new(age * wind, 0.));
                let c = Vec3::from_array(world(p, h));
                spot(
                    g,
                    c,
                    Vec3::X * (0.68 + age),
                    Vec3::new(0., 0.39 + age * 0.5, 0.49),
                    [0.86, 0.91, 1., 0.5 * opacity * (1. - age)],
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_stop_settles_and_a_teleport_has_no_bounce() {
        for start in [0.0, super::super::motion::FOUR_YEARS] {
            let at = |i: u32| start + i as f64 * 0.05;
            let mut r = Ride::default();
            let floor = Surface::default();
            let p = P2::new(0., 0.);
            let base = r.update(p, 0., at(0), &floor).rotation;
            let mut rise = 0.0f32;
            for i in 1..11 {
                let tf = r.update(P2::new(i as f32 * 0.21, 0.), 0., at(i), &floor);
                rise = rise.max((tf.rotation * Vec3::Z).y);
            }
            assert!(rise > 0.01, "acceleration should raise the nose");
            let stop = P2::new(2.1, 0.);
            let first = r.update(stop, 0., at(11), &floor);
            assert_eq!(first, r.update(stop, 0., at(11), &floor));
            // A spring can cross level on the very first braking frame.
            // Check the signed excursion over the stop, then its final rest.
            let mut dip = 0.0f32;
            for i in 12..70 {
                let tf = r.update(stop, 0., at(i), &floor);
                dip = dip.min((tf.rotation * Vec3::Z).y);
            }
            assert!(dip < -0.02, "braking should dip the nose before it settles");
            assert!(r.update(stop, 0., at(70), &floor).rotation.dot(base) > 0.99998);
            assert_eq!(r.update(p, 0., at(0), &floor).rotation, base);
        }
    }
    #[test]
    fn a_shops_history_changes_its_real_mesh_without_random_draws() {
        let draw = |d: u32, empty: bool, power: bool| {
            let mut s = Soup::default();
            goods(
                &mut s,
                P2::default(),
                P2::new(1., 0.),
                0.,
                Front {
                    day: d,
                    quarter:0, year:0,cared:false,
                    searched: empty,
                    outage: !power,
                    displaced: d > 1,
                },
                3,
                true,
            );
            (s.pos, s.col)
        };
        assert_ne!(draw(0, false, true), draw(0, true, true));
        assert_ne!(draw(7, false, true), draw(7, false, false));
        assert_ne!(draw(7, false, false), draw(30, false, false));
        assert_eq!(draw(30, true, false), draw(30, true, false));
    }
}
