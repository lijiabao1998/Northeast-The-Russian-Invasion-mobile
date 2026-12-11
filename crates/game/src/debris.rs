//! The pieces that fly when a wall, a door or a piece of furniture breaks
//! (`sim::walls::BreakFx`). The rules in crates/sim have already decided what
//! broke and what is left; nothing here goes back into the world, so a host, a
//! guest and a lone player each draw their own pieces.
//!
//! On a desktop (the `physics` feature, on by default) the pieces are avian3d
//! bodies: bricks and splinters tumble, bounce off the street and the floor and
//! come to rest, then stay where they lie as part of the room for a while. On a
//! phone (built without the feature) fewer pieces fall on simple arcs and lie
//! where they land. `NORTHEAST_PHYSICS=0` gives a desktop the phone's pieces.

use bevy::prelude::*;
use sim::walls::{BreakFx, BreakKind};
use std::collections::VecDeque;

/// Breaks from this frame's steps, taken by `spawn_debris`.
#[derive(Resource, Default)]
pub struct Breaks(pub Vec<BreakFx>);

/// Set to sweep away every piece lying about before the next breaks are thrown
/// (a new scene in the shots).
#[derive(Resource, Default)]
pub struct ClearDebris(pub bool);

/// The shapes a piece can be: a brick, half a brick, a lump of brick and mortar,
/// a plank, a splinter, a shard of glass (metres). A Chinese standard brick is
/// 240 × 115 × 53 mm (GB/T 5101).
const SHAPES: [[f32; 3]; 6] = [
    [0.24, 0.053, 0.115],
    [0.12, 0.053, 0.115],
    [0.16, 0.10, 0.14],
    [0.80, 0.025, 0.12],
    [0.36, 0.03, 0.05],
    [0.12, 0.005, 0.09],
];
const BRICK: usize = 0;
const HALF: usize = 1;
const LUMP: usize = 2;
const PLANK: usize = 3;
const SPLINTER: usize = 4;
const SHARD: usize = 5;

#[derive(Resource)]
struct DebrisLook {
    shapes: Vec<Handle<Mesh>>,
    brick: Handle<StandardMaterial>,
    mortar: Handle<StandardMaterial>,
    wood: Handle<StandardMaterial>,
    paint: Handle<StandardMaterial>,
    glass: Handle<StandardMaterial>,
}

/// A piece, how long it has been out and when it stops moving.
#[derive(Component)]
struct Piece {
    age: f32,
    settle_at: f32,
    /// For the pieces without a physics body: speed, spin and the floor under it.
    vel: Vec3,
    spin: Vec3,
    floor_y: f32,
    half_h: f32,
}

/// A floor slab put under the pieces of a break on an upper floor, so they lie on
/// the floor of the room instead of falling through it; taken away again.
#[derive(Component)]
struct TempFloor {
    age: f32,
}

#[derive(Resource, Default)]
struct Pieces {
    live: VecDeque<Entity>,
    seed: u64,
}

/// How many pieces lie about at once; the oldest go first.
fn max_pieces() -> usize {
    if physics_on() {
        900
    } else {
        180
    }
}

/// The desktop's physics: built in and not turned off.
pub fn physics_on() -> bool {
    cfg!(feature = "physics") && std::env::var("NORTHEAST_PHYSICS").map_or(true, |v| v != "0")
}

pub fn install(app: &mut App) {
    app.init_resource::<Breaks>()
        .init_resource::<ClearDebris>()
        .init_resource::<Pieces>()
        .add_systems(Startup, setup)
        .add_systems(Update, (spawn_debris, age_debris).chain().after(crate::play::step_play));
    #[cfg(feature = "physics")]
    if physics_on() {
        use avian3d::prelude::*;
        app.add_plugins(PhysicsPlugins::default()).insert_resource(Gravity(Vec3::NEG_Y * 9.81));
        app.add_systems(Startup, spawn_street);
    }
}

fn setup(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    let mut mat = |r: f32, g: f32, b: f32, rough: f32| {
        materials.add(StandardMaterial { base_color: Color::srgb(r, g, b), perceptual_roughness: rough, ..default() })
    };
    let brick = mat(0.56, 0.33, 0.25, 0.95);
    let mortar = mat(0.66, 0.63, 0.58, 0.98);
    let wood = mat(0.50, 0.37, 0.23, 0.85);
    let paint = mat(0.38, 0.30, 0.24, 0.7);
    let glass = materials.add(StandardMaterial {
        base_color: Color::srgba(0.62, 0.74, 0.82, 0.55),
        perceptual_roughness: 0.08,
        reflectance: 0.6,
        alpha_mode: AlphaMode::Blend,
        ..default()
    });
    let shapes = SHAPES.iter().map(|s| meshes.add(Cuboid::new(s[0], s[1], s[2]))).collect();
    commands.insert_resource(DebrisLook { shapes, brick, mortar, wood, paint, glass });
}

#[cfg(feature = "physics")]
fn spawn_street(mut commands: Commands) {
    use avian3d::prelude::*;
    commands.spawn((RigidBody::Static, Collider::half_space(Vec3::Y), Transform::default(), Friction::new(0.8)));
}

/// A small random number generator (the look only; the world has its own).
fn rnd(seed: &mut u64) -> f32 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    (*seed >> 40) as f32 / (1u64 << 24) as f32
}

/// The world position of a point on the map at height `y`.
fn world(p: sim::geom::P2, y: f32) -> Vec3 {
    Vec3::new(p.x, y, -p.y)
}

#[allow(clippy::too_many_arguments)]
fn spawn_debris(
    mut commands: Commands,
    mut breaks: ResMut<Breaks>,
    look: Option<Res<DebrisLook>>,
    mut pieces: ResMut<Pieces>,
    mut clear: ResMut<ClearDebris>,
) {
    if std::mem::take(&mut clear.0) {
        for e in pieces.live.drain(..) {
            commands.entity(e).try_despawn();
        }
    }
    let Some(look) = look else {
        breaks.0.clear();
        return;
    };
    let physics = physics_on();
    for b in std::mem::take(&mut breaks.0) {
        if pieces.seed == 0 {
            pieces.seed = 0x9E37_79B9_7F4A_7C15;
        }
        pieces.seed ^= (b.at.x.to_bits() as u64) << 21 ^ b.at.y.to_bits() as u64;
        let mut s0 = pieces.seed;
        let seed = &mut s0;
        let out = Vec3::new(b.out.x, 0.0, -b.out.y).normalize_or_zero();
        let along = Vec3::new(-out.z, 0.0, out.x);
        let storey = sim::interior::FLOOR_H;
        let floor_y = ((b.y - 0.05) / storey).floor().max(0.0) * storey;
        // (shape, material, how many, speed) for what broke.
        let mut parts: Vec<(usize, Handle<StandardMaterial>, usize, f32)> = match b.kind {
            BreakKind::Brick if b.by_hand => vec![
                (BRICK, look.brick.clone(), 5, 0.8),
                (HALF, look.brick.clone(), 6, 0.6),
                (LUMP, look.mortar.clone(), 3, 0.4),
            ],
            BreakKind::Brick => vec![
                (BRICK, look.brick.clone(), 10, 7.0),
                (HALF, look.brick.clone(), 14, 8.5),
                (LUMP, look.mortar.clone(), 8, 6.0),
            ],
            BreakKind::Door => vec![(PLANK, look.paint.clone(), 4, if b.by_hand { 0.3 } else { 5.0 }), (SPLINTER, look.wood.clone(), 6, 3.0)],
            BreakKind::Wood => vec![(SPLINTER, look.wood.clone(), 9, if b.by_hand { 1.2 } else { 5.0 }), (PLANK, look.wood.clone(), 2, 0.8)],
            BreakKind::Glass => vec![(SHARD, look.glass.clone(), 12, 3.5)],
        };
        // Bigger holes, more pieces; a phone draws a third of them.
        let scale = (b.size / 1.0).clamp(0.5, 1.6) * if physics { 1.0 } else { 0.35 };
        for p in &mut parts {
            p.2 = ((p.2 as f32 * scale).round() as usize).max(1);
        }
        #[cfg_attr(not(feature = "physics"), allow(unused_mut))]
        let mut made_floor = false;
        for (shape, mat, n, speed) in parts {
            for _ in 0..n {
                let s = SHAPES[shape];
                let across = (rnd(seed) - 0.5) * b.size;
                let up = (rnd(seed) - 0.5) * 0.9;
                let at = world(b.at, b.y + up) + along * across;
                // By hand the pieces drop either side of the wall; a blast throws
                // them the way it went, spread out.
                let dir = if b.by_hand {
                    (out * (rnd(seed) - 0.5) * 2.0 + along * (rnd(seed) - 0.5)).normalize_or_zero()
                } else {
                    (out + along * (rnd(seed) - 0.5) * 1.2 + Vec3::Y * (rnd(seed) * 0.7)).normalize_or_zero()
                };
                let vel = dir * speed * (0.5 + rnd(seed)) + Vec3::Y * if b.by_hand { 0.0 } else { rnd(seed) * 2.5 };
                let spin = Vec3::new(rnd(seed) - 0.5, rnd(seed) - 0.5, rnd(seed) - 0.5) * if b.by_hand { 4.0 } else { 18.0 };
                let rot = Quat::from_euler(EulerRot::XYZ, rnd(seed) * 6.3, rnd(seed) * 6.3, rnd(seed) * 6.3);
                let piece = Piece { age: 0.0, settle_at: if physics { 7.0 } else { 3.0 }, vel, spin, floor_y, half_h: s[1] * 0.5 };
                let mut e = commands.spawn((
                    Mesh3d(look.shapes[shape].clone()),
                    MeshMaterial3d(mat.clone()),
                    Transform::from_translation(at).with_rotation(rot),
                    piece,
                ));
                if shape == SHARD || !physics {
                    e.insert(bevy::light::NotShadowCaster);
                }
                #[cfg(feature = "physics")]
                if physics {
                    use avian3d::prelude::*;
                    e.insert((
                        RigidBody::Dynamic,
                        Collider::cuboid(s[0], s[1], s[2]),
                        LinearVelocity(vel),
                        AngularVelocity(spin),
                        Friction::new(0.7),
                        Restitution::new(if shape == SHARD { 0.05 } else { 0.18 }),
                    ));
                }
                let id = e.id();
                pieces.live.push_back(id);
            }
            // Upper floors: a slab under the room's side of the wall.
            #[cfg(feature = "physics")]
            if physics && floor_y > 0.5 && !made_floor {
                use avian3d::prelude::*;
                made_floor = true;
                let into = -out * 3.6 + world(b.at, floor_y - 0.1);
                commands.spawn((RigidBody::Static, Collider::cuboid(7.0, 0.2, 7.0), Transform::from_translation(into), TempFloor { age: 0.0 }));
            }
        }
        let _ = made_floor;
        pieces.seed = s0;
        let cap = max_pieces();
        while pieces.live.len() > cap {
            if let Some(old) = pieces.live.pop_front() {
                commands.entity(old).try_despawn();
            }
        }
    }
}

fn age_debris(
    mut commands: Commands,
    time: Res<Time>,
    mut list: Query<(Entity, &mut Piece, &mut Transform)>,
    mut floors: Query<(Entity, &mut TempFloor)>,
    mut pieces: ResMut<Pieces>,
) {
    let dt = time.delta_secs().min(0.1);
    let physics = physics_on();
    let mut gone = Vec::new();
    for (e, mut p, mut tf) in &mut list {
        p.age += dt;
        if !physics && p.age < p.settle_at {
            // An arc to the floor, a little bounce, then still.
            p.vel.y -= 9.81 * dt;
            tf.translation += p.vel * dt;
            let spin = p.spin * dt;
            tf.rotate(Quat::from_euler(EulerRot::XYZ, spin.x, spin.y, spin.z));
            let ground = p.floor_y + p.half_h;
            if tf.translation.y <= ground {
                tf.translation.y = ground;
                p.vel = Vec3::new(p.vel.x * 0.4, -p.vel.y * 0.15, p.vel.z * 0.4);
                p.spin *= 0.3;
                if p.vel.length() < 0.3 {
                    p.age = p.age.max(p.settle_at);
                }
            }
        }
        if p.age >= p.settle_at && p.age - dt < p.settle_at {
            // At rest: no more physics, it is part of the room now.
            #[cfg(feature = "physics")]
            if physics {
                use avian3d::prelude::*;
                commands.entity(e).remove::<(RigidBody, Collider, LinearVelocity, AngularVelocity)>();
            }
        }
        if p.age > 240.0 {
            commands.entity(e).try_despawn();
            gone.push(e);
        }
    }
    if !gone.is_empty() {
        pieces.live.retain(|e| !gone.contains(e));
    }
    for (e, mut f) in &mut floors {
        f.age += dt;
        if f.age > 8.0 {
            commands.entity(e).try_despawn();
        }
    }
}
