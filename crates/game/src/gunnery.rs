//! The shooting as the player sees it: a ring where the shot would go and a cross
//! where something stops it, a label on the vehicle pointed at, the rounds in the
//! air and what they hit. The rules are the sim's (`survival` rounds and strike,
//! `armour`, `ballistics`, `shot`); nothing here decides anything.
//!
//! The ring is as wide as the shots spread at that distance, so it closes as you
//! stand still and opens when you walk. From a room it turns grey and a cross
//! marks the wall, the sill or the floor the round would go into.

use bevy::camera::visibility::NoFrustumCulling;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use sim::armour::{self, Hit};
use sim::arsenal::AtWeapon;
use sim::ballistics::{aim_height, Load, Stance};
use sim::geom::P2;
use sim::interior::FLOOR_H;
use sim::shot::{Kind, Spot};
use sim::survival::{Aim, Bar, Faction, ImpactFx, ImpactKind, TankUnit, TracerFx, WorldSim};
use sim::walk::Ground;

use crate::menu_ui::MenuScreen;
use crate::play::puffs::{self, Puff};
use crate::play::snow::Surface;
use crate::play::{FigureAtlas, PlayState, TransientFx};
use crate::{Eye, Heihe, EYE_OFFSET};

/// The ring is never smaller than this: 2 standard deviations of a settled rifle
/// at ten metres would be a dot.
const RING_LEAST: f32 = 0.42;
const RING_MOST: f32 = 2.6;
/// The middle of the ring mesh's band, metres.
const RING_MESH: f32 = 0.815;
/// How far from a vehicle a finger may land and still mean it, metres.
const FINGER_REACH: f32 = 3.0;
/// Pieces of a round's way stay on the screen this long, seconds.
const PIECE_S: f32 = 0.05;
/// At most this many impacts are drawn in a frame.
const IMPACTS: usize = 20;

/// What is under a point on the screen.
#[derive(Clone, Copy, Debug)]
pub struct Pointed {
    pub at: P2,
    /// The height, when it is a vehicle.
    pub h: Option<f32>,
    pub vehicle: Option<u32>,
}

/// The vehicle or the ground under a point on the screen (logical pixels).
/// `finger`: near enough to a vehicle counts as on it. A vehicle neither you nor
/// the camera sees is not there to be pointed at: a pointer over a roof must not
/// find the tank parked behind the building.
pub fn pointed_at(sim: &WorldSim, around: &Ground, cam: &Camera, cam_tf: &GlobalTransform, screen: Vec2, finger: bool) -> Option<Pointed> {
    let ground = crate::play::ground_at(cam, cam_tf, screen)?;
    let ray = cam.viewport_to_world(cam_tf, screen).ok()?;
    let from = Spot::new(P2::new(ray.origin.x, -ray.origin.z), ray.origin.y);
    let to = Spot::new(ground, 0.0);
    let back = ray.direction.as_vec3() * -1.0;
    let in_sight = |t: &TankUnit| {
        let at = Spot::new(t.at, 1.3);
        // As far towards the camera as any roof is high.
        let up = 45.0 / back.y.max(0.2);
        let eye = Spot::new(P2::new(t.at.x + back.x * up, t.at.y - back.z * up), 1.3 + back.y * up);
        let floor = if sim.active_interior.is_some() { sim.player_floor } else { 0 };
        around.trace(&[], at, eye).clear(Kind::Look) || around.clear_between(&sim.interiors, sim.player_at, floor, t.at, 0, Kind::Shot)
    };
    let live = || sim.tanks.iter().filter(|t| t.hp > 0.0);
    let hit = live()
        .filter_map(|t| armour::ray(t.kind, t.at, t.hull_yaw, t.turret_yaw, from, to).map(|h| (h.t, t)))
        .filter(|(_, t)| in_sight(t))
        .map(|(h, t)| (h, t.id))
        .min_by(|a, b| a.0.total_cmp(&b.0));
    if let Some((t, id)) = hit {
        let s = from.lerp(to, t);
        return Some(Pointed { at: s.at, h: Some(s.h), vehicle: Some(id) });
    }
    if finger {
        let near = live()
            .map(|t| (t.at.dist(ground), t))
            .filter(|(d, t)| *d <= FINGER_REACH && in_sight(t))
            .min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, t)) = near {
            return Some(Pointed { at: t.at, h: Some(0.95), vehicle: Some(t.id) });
        }
    }
    Some(Pointed { at: ground, h: None, vehicle: None })
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum Mark {
    Ring,
    Cross,
}

#[derive(Component)]
struct VehicleLabel;

#[derive(Component)]
struct BarLabel;

#[derive(Resource)]
struct MarkLook {
    ring: Handle<Mesh>,
    cross: Handle<Mesh>,
    /// On a spot, on a target, and where the shot does not get there.
    spot: Handle<StandardMaterial>,
    target: Handle<StandardMaterial>,
    stopped: Handle<StandardMaterial>,
    cross_mat: Handle<StandardMaterial>,
    font: Handle<Font>,
}

pub fn install(app: &mut App) {
    app.add_systems(Startup, setup)
        .add_systems(Update, draw_marks.after(crate::play::step_play).after(crate::follow));
}

fn setup(mut commands: Commands, assets: Res<AssetServer>, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    let mut mat = |r: f32, g: f32, b: f32, a: f32| {
        // The bias draws it after the smoke that hangs in front of it.
        materials.add(StandardMaterial { base_color: Color::srgba(r, g, b, a), unlit: true, alpha_mode: AlphaMode::Blend, depth_bias: 80.0, ..default() })
    };
    let look = MarkLook {
        ring: meshes.add(Torus::new(0.68, 0.95)),
        cross: meshes.add(cross()),
        spot: mat(0.30, 0.92, 1.0, 0.95),
        target: mat(1.0, 0.22, 0.16, 0.95),
        stopped: mat(0.62, 0.64, 0.68, 0.70),
        cross_mat: mat(1.0, 0.62, 0.10, 0.98),
        font: assets.load("fonts/NotoSansSC-VF.ttf"),
    };
    for (kind, mesh, mat) in [(Mark::Ring, &look.ring, &look.spot), (Mark::Cross, &look.cross, &look.cross_mat)] {
        commands.spawn((
            kind,
            Mesh3d(mesh.clone()),
            MeshMaterial3d(mat.clone()),
            Transform::default(),
            Visibility::Hidden,
            NotShadowCaster,
            NoFrustumCulling,
        ));
    }
    let text = |size: f32| {
        (
            Text::new(""),
            TextFont { font: look.font.clone().into(), font_size: bevy::text::FontSize::Px(size), ..default() },
            TextColor(Color::srgb(0.95, 0.97, 1.0)),
            TextShadow::default(),
            BackgroundColor(Color::srgba(0.035, 0.05, 0.08, 0.86)),
            BorderColor::all(Color::srgba(1.0, 0.52, 0.30, 0.75)),
            Node {
                position_type: PositionType::Absolute,
                padding: UiRect::axes(Val::Px(10.0), Val::Px(5.0)),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(5.0)),
                max_width: Val::Px(330.0),
                ..default()
            },
            Pickable::IGNORE,
            Visibility::Hidden,
        )
    };
    commands.spawn((VehicleLabel, GlobalZIndex(3), text(14.0)));
    commands.spawn((BarLabel, GlobalZIndex(3), text(14.0)));
    commands.insert_resource(look);
}

/// Two crossed bars, flat, a metre across.
fn cross() -> Mesh {
    let arm = |turn: f32| Mesh::from(Cuboid::new(1.0, 0.05, 0.17)).rotated_by(Quat::from_rotation_y(turn));
    let mut m = arm(std::f32::consts::FRAC_PI_4);
    let _ = m.merge(&arm(-std::f32::consts::FRAC_PI_4));
    m
}

/// The player's rocket, if there is one to fire.
fn rocket(sim: &WorldSim) -> Option<AtWeapon> {
    let at = sim.inv.active_at;
    if sim.inv.at_ammo(at) > 0 {
        return Some(at);
    }
    AtWeapon::ALL.into_iter().find(|a| sim.inv.at_ammo(*a) > 0)
}

fn on_a_man(sim: &WorldSim, to: Spot) -> bool {
    let high = [Stance::Up, Stance::Covered].map(aim_height);
    sim.squads.iter().flat_map(|g| g.men.iter()).any(|s| {
        s.hp > 0.0 && s.at.dist(to.at) < 1.6 && high.iter().any(|h| (Spot::on_floor(s.at, s.floor, *h).h - to.h).abs() < 0.05)
    })
}

/// Words for how often a rocket goes in there.
pub fn odds_words(p: f32) -> &'static str {
    if p >= 0.75 {
        "多半打得穿"
    } else if p >= 0.35 {
        "不一定打得穿"
    } else if p > 0.04 {
        "很难打穿"
    } else {
        "打不穿"
    }
}

/// What the label on a vehicle says: what it is, what is wrong with it, and what
/// the rocket in hand would do where it is pointed.
pub fn vehicle_words(sim: &WorldSim, t: &TankUnit, aim: Option<(&Aim, AtWeapon)>) -> String {
    let ours = if t.faction == Faction::Pla { "  我方" } else { "" };
    let signs = t.hurt.signs(armour::shape(t.kind).wheels);
    let state = if !signs.is_empty() {
        signs.join(" · ")
    } else if t.hp < t.kind.max_hp() * 0.5 {
        "伤得不轻，还在打".into()
    } else if t.hp < t.kind.max_hp() * 0.95 {
        "挨过打，没坏".into()
    } else {
        "完好".into()
    };
    let mut out = format!("{}  {:.0} 米{ours}\n{state}", t.kind.label(), t.at.dist(sim.player_at));
    if t.faction == Faction::Pla {
        return out;
    }
    let Some((a, w)) = aim else { return out };
    let load = Load::of_at(w);
    // The line a little past where it is pointed: the point is on the plate.
    let past = a.from.lerp(a.to, 1.0 + 3.0 / a.from.at.dist(a.to.at).max(1.0));
    let hit = if w == AtWeapon::Hj12 { Some(Hit::roof()) } else { armour::ray(t.kind, t.at, t.hull_yaw, t.turret_yaw, a.from, past) };
    let line = match (hit, a.bar) {
        (_, Some((bar, _))) => bar.zh().to_string(),
        (Some(h), None) => match armour::rocket_charge(load.key()) {
            Some(c) => odds_words(armour::odds(t.kind, &h, c, t.hurt.blocks[h.blocks()])).to_string(),
            None if t.kind.is_heavy_armor() => "打不穿，能让车组看不见".into(),
            None => "烧得毁".into(),
        }
        .to_string(),
        (None, None) => return out,
    };
    let place = hit.map_or("", |h| h.zh());
    out.push_str(&match a.bar {
        Some(_) => format!("\n{}：{line}", w.short_label()),
        None => format!("\n{} 打{place}：{line}", w.short_label()),
    });
    if a.back_hp > 0.5 && a.bar.is_none() {
        out.push_str(&format!("\n屋里尾焰没处散，自己要伤 {:.0}", a.back_hp));
    }
    out
}

/// Puts a text box at a point of the window, kept inside it and off what is
/// along its right edge (a phone's buttons).
fn place(node: &mut Mut<Node>, size: Vec2, at: Vec2, window: &Window, right: f32) {
    let left = (at.x - size.x * 0.5).clamp(8.0, (window.width() - size.x - right).max(8.0));
    let top = (at.y - size.y).clamp(8.0, (window.height() - size.y - 8.0).max(8.0));
    let (left, top) = (Val::Px(left.round()), Val::Px(top.round()));
    if node.left != left {
        node.left = left;
    }
    if node.top != top {
        node.top = top;
    }
}

type Labels<'w, 's, K, N> = Query<'w, 's, (&'static mut Text, &'static mut Node, &'static ComputedNode, &'static mut Visibility), (With<K>, Without<N>, Without<Mark>)>;

#[allow(clippy::too_many_arguments)]
fn draw_marks(
    play: Option<Res<PlayState>>,
    (heihe, surface): (Res<Heihe>, Res<Surface>),
    look: Option<Res<MarkLook>>,
    menu: Option<Res<MenuScreen>>,
    map: Option<Res<crate::map_ui::TacticalMap>>,
    tape: Option<Res<crate::play::take::Tape>>,
    touch: Option<Res<crate::touch::TouchAim>>,
    eye: Single<(&Camera, &GlobalTransform), With<Eye>>,
    window: Option<Single<&Window, With<PrimaryWindow>>>,
    mut marks: Query<(&Mark, &mut Transform, &mut Visibility, &mut MeshMaterial3d<StandardMaterial>), (Without<VehicleLabel>, Without<BarLabel>)>,
    mut vehicle: Labels<VehicleLabel, BarLabel>,
    mut bar_text: Labels<BarLabel, VehicleLabel>,
) {
    let mut ring: Option<(Transform, Handle<StandardMaterial>)> = None;
    let mut cross: Option<Transform> = None;
    let mut on_vehicle: Option<(String, Vec2)> = None;
    let mut barred: Option<(String, Vec2)> = None;
    let (cam, cam_tf) = *eye;
    let back = cam_tf.back().as_vec3();
    // Flat marks turned to the camera, and brought a little towards it, for
    // things that stand up.
    let upright = cam_tf.rotation() * Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
    let facing = |at: Spot, size: f32| {
        Transform::from_translation(Vec3::from_array(at.world()) + back * 2.5)
            .with_rotation(upright)
            .with_scale(Vec3::splat(size))
    };
    let on_screen = |p: Vec3| cam.world_to_viewport(cam_tf, p).ok();
    // A ring on the street lies over the highest of the snow it goes round, and as
    // much nearer the eye, which leaves it under the pointer.
    let on_street = |p: P2, wide: f32| {
        let r = wide * 0.5;
        let rim = [(0.0, 0.0), (r, 0.0), (-r, 0.0), (0.0, r), (0.0, -r)];
        let up = rim.iter().map(|&(x, y)| surface.at(P2::new(p.x + x, p.y + y))).fold(0.0f32, f32::max) + 0.04;
        Transform::from_translation(Vec3::new(p.x, 0.0, -p.y) + EYE_OFFSET * (up / EYE_OFFSET.y)).with_scale(Vec3::splat(wide / RING_MESH))
    };

    let showing = menu.as_deref().is_none_or(|m| *m == MenuScreen::Playing)
        && !map.as_ref().is_some_and(|m| m.open)
        && !tape.as_ref().is_some_and(|t| t.active());
    if let (Some(play), Some(look), true) = (play.as_deref(), look.as_deref(), showing) {
        let s = &play.sim;
        let awake = play.started && !s.dead && !s.sleeping && !s.passing;
        if let (Some(target), true) = (play.cursor_world, awake) {
            let pointed = play.aim_vehicle.and_then(|id| s.tanks.iter().find(|t| t.id == id && t.hp > 0.0));
            let gun = s.inv.has_rifle && s.inv.ammo > 0;
            let tube = rocket(s);
            // At a vehicle the rocket is what matters.
            let with_tube = tube.is_some() && (pointed.is_some_and(|t| t.faction == Faction::Russia) || !gun);
            let light = s.player_light(&heihe.city);
            let aim = (gun || with_tube).then(|| s.aim(&heihe.ground, &play.forces, light, target, play.aim_h, with_tube));
            if let Some(a) = &aim {
                let man = !with_tube && on_a_man(s, a.to);
                let wide = (a.spread * 2.0 * a.from.at.dist(a.to.at)).clamp(RING_LEAST, RING_MOST);
                // Another building in the way is worth a cross only when there is
                // something to hit; your own walls always are.
                let own = matches!(a.bar, Some((b, _)) if b != Bar::Other);
                let mat = match a.bar {
                    Some(_) => &look.stopped,
                    None if man || pointed.is_some() => &look.target,
                    None => &look.spot,
                };
                let tf = if pointed.is_some() {
                    facing(a.to, wide / RING_MESH)
                } else {
                    let floor = (a.to.h / FLOOR_H).floor().max(0.0) * FLOOR_H;
                    // A drone's ring hangs in the air with it.
                    let flying = a.to.h > 4.0 && !man && a.to.at.dist(target) > 0.5;
                    if flying || floor > 0.0 {
                        let up = if flying { a.to.h } else { floor + 0.06 };
                        Transform::from_xyz(a.to.at.x, up, -a.to.at.y).with_scale(Vec3::splat(wide / RING_MESH))
                    } else {
                        on_street(a.to.at, wide)
                    }
                };
                ring = Some((tf, mat.clone()));
                if let Some((why, at)) = a.bar {
                    if own || man || pointed.is_some() {
                        cross = Some(facing(at, 0.62));
                    }
                    if own && pointed.is_none() {
                        barred = on_screen(Vec3::from_array(at.world())).map(|p| (why.zh().to_string(), p - Vec2::Y * 26.0));
                    }
                }
            } else if touch.is_some() {
                // No gun: on a phone the ring is still where the militia go and
                // things are thrown.
                let man = touch.as_ref().is_some_and(|t| t.lock.is_some());
                ring = Some((on_street(target, RING_MESH), if man { look.target.clone() } else { look.spot.clone() }));
            }
            if let Some(t) = pointed {
                let words = vehicle_words(s, t, aim.as_ref().filter(|_| with_tube).zip(tube));
                on_vehicle = on_screen(Vec3::new(t.at.x, 3.6, -t.at.y)).map(|p| (words, p));
            }
        }
    }

    for (kind, mut tf, mut vis, mut mat) in &mut marks {
        let want = match kind {
            Mark::Ring => ring.clone(),
            Mark::Cross => cross.map(|t| (t, mat.0.clone())),
        };
        match want {
            Some((t, m)) => {
                tf.set_if_neq(t);
                vis.set_if_neq(Visibility::Inherited);
                if mat.0 != m {
                    mat.0 = m;
                }
            }
            None => {
                vis.set_if_neq(Visibility::Hidden);
            }
        }
    }
    let Some(window) = window else { return };
    let right = if touch.is_some() { crate::touch::CARD_RIGHT } else { 8.0 };
    let say = |q: &mut Mut<Text>, node: &mut Mut<Node>, size: &ComputedNode, vis: &mut Mut<Visibility>, want: Option<(String, Vec2)>| match want {
        Some((words, at)) => {
            if q.0 != words {
                q.0 = words;
            }
            place(node, size.size() * size.inverse_scale_factor(), at, &window, right);
            vis.set_if_neq(Visibility::Inherited);
        }
        None => {
            vis.set_if_neq(Visibility::Hidden);
        }
    };
    if let Ok((mut q, mut node, size, mut vis)) = vehicle.single_mut() {
        say(&mut q, &mut node, size, &mut vis, on_vehicle);
    }
    if let Ok((mut q, mut node, size, mut vis)) = bar_text.single_mut() {
        say(&mut q, &mut node, size, &mut vis, barred);
    }
}

/// The pieces of the rounds' ways since the last frame, each with the flash at its
/// muzzle, and a rocket's smoke.
/// `linger`: how much longer than in play they stay (for the pictures).
pub fn spawn_rounds(commands: &mut Commands, atlas: &FigureAtlas, tracers: &[TracerFx], linger: f32) {
    for t in tracers {
        let (a, b) = (Vec3::from_array(t.from), Vec3::from_array(t.to));
        let len = a.distance(b);
        if len > 0.05 {
            let thick = if t.rocket { 2.6 } else { 1.0 };
            commands.spawn((
                Mesh3d(atlas.tracer_mesh.clone()),
                MeshMaterial3d(atlas.fire_mat.clone()),
                Transform::from_translation((a + b) * 0.5).looking_at(b, if (b - a).normalize().y.abs() > 0.98 { Vec3::X } else { Vec3::Y }).with_scale(Vec3::new(thick, thick, len)),
                NotShadowCaster,
                TransientFx { ttl: if t.rocket { 0.10 } else { PIECE_S } + linger, vel: Vec3::ZERO, grow: 0.0 },
            ));
        }
        if t.muzzle {
            commands.spawn((
                Mesh3d(atlas.flash_mesh.clone()),
                MeshMaterial3d(atlas.flash_mat.clone()),
                Transform::from_translation(a + (b - a).normalize_or_zero() * 0.40)
                    .looking_at(b, if (b - a).normalize_or_zero().y.abs() > 0.98 { Vec3::X } else { Vec3::Y })
                    .with_scale(Vec3::splat(if t.rocket { 2.4 } else { 0.85 + 0.35 * (a.x * 7.3 + b.z * 3.1).fract().abs() })),
                NotShadowCaster,
                TransientFx { ttl: 0.045 + linger, vel: Vec3::ZERO, grow: 0.0 },
            ));
        }
        if t.rocket {
            // The smoke hangs where it went; behind the tube, the back blast.
            let seed = (a.x * 37.0 + a.z * 91.0) as i32 as u32;
            let puff = |at: Vec3, size: f32, vel: Vec3, life: f32| Puff { vel, seed, ..Puff::smoke(at, (size, size * 2.6), life, puffs::WHITE) };
            commands.spawn(puff(b, 0.30, Vec3::Y * 0.25, 1.9));
            if t.muzzle {
                let behind = (a - b).normalize_or_zero();
                commands.spawn(puff(a + behind * 1.2, 0.55, behind * 4.0, 1.6));
                commands.spawn(puff(a + behind * 2.4, 0.75, behind * 3.0, 2.0));
            }
        }
    }
}

/// Dust, snow, splinters or sparks where a round went in.
pub fn spawn_impacts(commands: &mut Commands, atlas: &FigureAtlas, impacts: &[ImpactFx]) {
    for (i, hit) in impacts.iter().rev().take(IMPACTS).enumerate() {
        let at = Vec3::from_array(hit.at);
        let out = Vec3::new(hit.back.x, 0.35, -hit.back.y).normalize_or_zero();
        let mut dust = |size: (f32, f32), life: f32, vel: Vec3, tint: [f32; 3]| {
            commands.spawn(Puff { vel, seed: i as u32 * 5 + at.x as i32 as u32, ..Puff::smoke(at + out * size.0 * 0.6, size, life, tint) });
        };
        match hit.kind {
            ImpactKind::Brick => dust((0.11, 0.48), 0.9, out * 1.7, puffs::BRICK),
            ImpactKind::Wood => dust((0.08, 0.30), 0.6, out * 1.4, puffs::EARTH),
            ImpactKind::Snow => dust((0.12, 0.42), 0.7, Vec3::Y * 1.9, puffs::WHITE),
            ImpactKind::Flesh => dust((0.06, 0.22), 0.4, out * 0.8, puffs::BLOOD),
            ImpactKind::Steel => {
                for k in 0..4 {
                    let side = Vec3::new((k as f32 * 2.1).cos(), 0.6, (k as f32 * 2.1).sin());
                    let way = (out * 2.0 + side) * 2.6;
                    commands.spawn((
                        Mesh3d(atlas.tracer_mesh.clone()),
                        MeshMaterial3d(atlas.flash_mat.clone()),
                        Transform::from_translation(at + out * 0.06).looking_to(way, Vec3::Y).with_scale(Vec3::new(0.35, 0.35, 0.16)),
                        NotShadowCaster,
                        TransientFx { ttl: 0.12, vel: way, grow: -3.0 },
                    ));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::arsenal::VehicleKind;

    #[test]
    fn the_label_says_what_is_wrong_and_what_the_rocket_would_do_there() {
        let (city, _) = sim::load_heihe().unwrap();
        let mut s = WorldSim::new(&city);
        let ground = sim::walk::Ground::new_with_interiors(&city, &s.interiors);
        let forces = sim::forces::Forces::from_json(include_str!("../../../data/russia/forces.json")).unwrap();
        let (a, b) = s
            .roads()
            .iter()
            .flat_map(|r| r.windows(2))
            .filter(|w| w[0].dist(w[1]) > 45.0)
            .map(|w| (w[0], w[0].lerp(w[1], 40.0 / w[0].dist(w[1]))))
            .find(|(a, b)| ground.clear_between(&s.interiors, *a, 0, *b, 0, sim::shot::Kind::Shot))
            .unwrap();
        s.player_at = a;
        s.spawn_tank_wave_at(VehicleKind::T72B3, b, &forces);
        let d = a.sub(b);
        s.tanks[0].at = b;
        s.tanks[0].hull_yaw = d.y.atan2(d.x);
        s.tanks[0].turret_yaw = s.tanks[0].hull_yaw;
        s.inv.active_at = AtWeapon::Rpg7;
        s.inv.rpg = 2;
        let words = |s: &WorldSim, at: P2, h: f32| {
            let aim = s.aim(&ground, &forces, sim::forces::Light::NightLit, at, Some(h), true);
            vehicle_words(s, &s.tanks[0], Some((&aim, AtWeapon::Rpg7)))
        };
        let front = b.add(d.norm().mul(3.0));
        let head_on = words(&s, front, 0.95);
        assert!(head_on.contains("完好") && head_on.contains("40 米"), "{head_on}");
        assert!(head_on.contains("很难打穿") || head_on.contains("打不穿"), "{head_on}");
        // Turned side on, and its track shot off.
        s.tanks[0].hull_yaw += std::f32::consts::FRAC_PI_2;
        s.tanks[0].turret_yaw = s.tanks[0].hull_yaw;
        s.tanks[0].hurt.stopped = true;
        s.tanks[0].hurt.track = true;
        let side = words(&s, b.add(d.norm().mul(1.4)), 0.4);
        assert!(side.contains("履带断了"), "{side}");
        assert!(!side.contains("打不穿") || side.contains("多半"), "{side}");
        assert_eq!(head_on.lines().count(), 3);
    }

    /// The game's camera over a place, on a window of 1600 x 900.
    fn camera(over: P2) -> (Camera, GlobalTransform) {
        use bevy::camera::{CameraProjection, ComputedCameraValues, OrthographicProjection, RenderTargetInfo, ScalingMode};
        let mut lens = OrthographicProjection {
            scaling_mode: ScalingMode::FixedVertical { viewport_height: crate::VIEW_METRES },
            ..OrthographicProjection::default_3d()
        };
        lens.update(1600.0, 900.0);
        let cam = Camera {
            computed: ComputedCameraValues {
                clip_from_view: lens.get_clip_from_view(),
                target_info: Some(RenderTargetInfo { physical_size: UVec2::new(3200, 1800), scale_factor: 2.0 }),
                ..default()
            },
            ..default()
        };
        let at = Vec3::new(over.x, 1.0, -over.y);
        (cam, Transform::from_translation(at + crate::EYE_OFFSET).looking_at(at, Vec3::Y).into())
    }

    /// The pointer on a tank finds the tank and how high on it, on the street the
    /// street, and over a roof not the tank behind the building.
    #[test]
    fn the_pointer_finds_the_part_of_a_tank_you_see_and_not_one_behind_a_building() {
        let (city, _) = sim::load_heihe().unwrap();
        let mut s = WorldSim::new(&city);
        let ground = sim::walk::Ground::new_with_interiors(&city, &s.interiors);
        let forces = sim::forces::Forces::from_json(include_str!("../../../data/russia/forces.json")).unwrap();
        let eye = P2::new(crate::EYE_OFFSET.x, -crate::EYE_OFFSET.z).norm();
        let seen = |p: P2| ground.trace(&[], Spot::new(p, 1.3), Spot::new(p.add(eye.mul(62.0)), 46.0)).clear(Kind::Look);
        let spots: Vec<P2> = s.roads().iter().flat_map(|r| r.windows(2)).map(|w| w[0].lerp(w[1], 0.5)).filter(|p| ground.free(*p, 2.0)).collect();
        let open = *spots.iter().find(|p| seen(**p)).unwrap();
        s.player_at = open.add(eye.mul(-12.0));
        s.player_floor = 0;
        s.active_interior = None;
        let hidden = *spots
            .iter()
            .find(|p| !seen(**p) && !ground.clear_between(&s.interiors, s.player_at, 0, **p, 0, Kind::Shot))
            .unwrap();
        s.spawn_tank_wave_at(VehicleKind::T72B3, open, &forces);
        let find = |s: &WorldSim, over: P2, p: Spot, finger: bool| {
            let (cam, tf) = camera(over);
            let screen = cam.world_to_viewport(&tf, Vec3::from_array(p.world())).unwrap();
            pointed_at(s, &ground, &cam, &tf, screen, finger).unwrap()
        };
        // Side on to the camera, its track is under the pointer, then its turret.
        s.tanks[0].at = open;
        s.tanks[0].hull_yaw = eye.y.atan2(eye.x) + std::f32::consts::FRAC_PI_2;
        s.tanks[0].turret_yaw = s.tanks[0].hull_yaw;
        let gear = armour::shape(VehicleKind::T72B3).gear;
        let low = find(&s, open, Spot::new(open.add(eye.mul(gear.x + 0.1)), 0.35), false);
        assert_eq!(low.vehicle, Some(s.tanks[0].id));
        assert!(low.h.unwrap() < 0.8, "{low:?}");
        let high = find(&s, open, Spot::new(open, 2.0), false);
        assert!(high.h.unwrap() > 1.6, "{high:?}");
        // Past its end the street; a finger there still means the tank.
        let along = P2::new(-eye.y, eye.x);
        let past = find(&s, open, Spot::new(open.add(eye.mul(2.6)), 0.0), false);
        assert!(past.vehicle.is_none() && past.h.is_none(), "{past:?}");
        assert!(past.at.dist(open.add(eye.mul(2.6))) < 0.05, "{past:?}");
        assert!(find(&s, open, Spot::new(open.add(eye.mul(2.6)), 0.0), true).vehicle.is_some());
        assert!(find(&s, open, Spot::new(open.add(along.mul(9.0)), 0.0), true).vehicle.is_none());
        // Behind a building.
        s.tanks[0].at = hidden;
        for finger in [false, true] {
            assert_eq!(find(&s, hidden, Spot::new(hidden, 1.5), finger).vehicle, None);
        }
    }
}
