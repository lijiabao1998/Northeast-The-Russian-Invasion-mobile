//! Interactive 17 January survival & civilian resistance loop in Bevy.
//!
//! Renders `sim::survival::WorldSim` and `sim::figure` meshes with zero
//! per-frame mesh allocation (`FigureAtlas`), keeping `--shots` and `--bench` fast.

use crate::{
    audio::{AudioQueue, AudioState},
    menu_ui::MenuScreen,
    to_mesh, Clock, Eye, Heihe, Mats, Player,
};
use bevy::{
    asset::RenderAssetUsages,
    mesh::Indices,
    picking::prelude::{Pickable, PointerButton, PointerClick, PointerOut, PointerOver},
    prelude::*,
    render::render_resource::PrimitiveTopology,
    window::PrimaryWindow,
};
use sim::{
    figure::{AnimState, Role},
    geom::P2,
    interior::{build_curtain_soup, build_door_leaf_soup, DoorStyle, FLOOR_H},
    look::Rgb,
    soup::Soup,
    survival::{BarricadeKind, ExplosionFx, Faction, TracerFx, Weather, WorldSim},
};
use std::collections::{HashMap, HashSet};

pub(crate) mod motion;
mod driver;
mod living;
pub(crate) mod blocks;
pub(crate) mod models;
pub(crate) mod people;
pub mod puffs;
mod scars;
pub(crate) mod desk;
mod errands;
mod seasons;
pub(crate) mod take;
pub(crate) mod skin;
pub(crate) mod snow;

const SPEED_LEVELS: [f32; 5] = [1.0, 2.0, 4.0, 8.0, 16.0];
/// Game hours a real second while days pass at a glance: a day every two seconds.
const PASS_HOURS_PER_SECOND: f32 = 12.0;

#[derive(Clone, Copy, Debug)]
pub enum SpeedAction {
    Set(f32),
    TogglePause,
    ToggleFlashlight,
    Life,
}

#[derive(Resource, Default)]
pub struct SpeedActionQueue {
    pub actions: Vec<SpeedAction>,
    pub hovered: u32,
}

#[derive(Component)]
pub struct SpeedBarRoot;

#[derive(Component)]
pub struct SpeedBtn(pub f32);

#[derive(Resource)]
pub struct Interactive {
    pub play: bool,
    pub hud: bool,
}

#[derive(Resource)]
pub struct PlayState {
    pub sim: WorldSim,
    pub started: bool,
    pub paused: bool,
    pub forces: sim::forces::Forces,
    pub cursor_world: Option<P2>,
    /// The height pointed at and the vehicle it is on (gunnery.rs).
    pub aim_h: Option<f32>,
    pub aim_vehicle: Option<u32>,
    pub preview_barricade: bool,
    pub click_cooldown: f32,
    pub flashlight_yaw: f32,
    /// What the last frame left over of the days passing (`sim::routine::whole_steps`).
    days_due: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct AtlasKey {
    pub role: Role,
    pub variant: u8,
    pub anim: AnimState,
    pub frame: u8,
}

#[derive(Resource)]
pub struct FigureAtlas {
    pub meshes: HashMap<AtlasKey, people::Posed>,
    pub door_meshes: [Handle<Mesh>; 4],
    pub curtain_closed_mesh: Handle<Mesh>,
    pub curtain_open_mesh: Handle<Mesh>,
    pub laser_mesh: Handle<Mesh>,
    pub tracer_mesh: Handle<Mesh>,
    pub flash_mesh: Handle<Mesh>,
    pub flash_mat: Handle<StandardMaterial>,
    pub spray_mesh: Handle<Mesh>,
    /// The same, to be laid over the ground round a shell hole.
    spoil: scars::Stain,
    pub crater_meshes: [Handle<Mesh>; scars::HOLES as usize],
    pub track_mesh: Handle<Mesh>,
    pub veh_track_mesh: Handle<Mesh>,
    pub snow_mesh: Handle<Mesh>,
    pub ring_mesh: Handle<Mesh>,
    pub circle_ring_mesh: Handle<Mesh>,
    pub fibre_mesh: Handle<Mesh>,
    pub blood_mesh: Handle<Mesh>,
    pub flashlight_beam_mesh: Handle<Mesh>,
    pub flashlight_bulb_mesh: Handle<Mesh>,
    pub fire_mat: Handle<StandardMaterial>,
    pub xray_mat: Handle<StandardMaterial>,
    pub snow_mat: Handle<StandardMaterial>,
    /// Laid flat on the ground, as thick as its corners say.
    pub stain_mat: Handle<StandardMaterial>,
    pub ghost_mat: Handle<StandardMaterial>,
    /// A propeller turning too fast to see.
    pub rotor_mat: Handle<StandardMaterial>,
    pub ring_mat: Handle<StandardMaterial>,
    pub entry_ring_mat: Handle<StandardMaterial>,
    pub white_ring_mat: Handle<StandardMaterial>,
    pub danger_ring_mat: Handle<StandardMaterial>,
    pub flashlight_beam_mat: Handle<StandardMaterial>,
    pub flashlight_halo_mat: Handle<StandardMaterial>,
    pub flashlight_bulb_mat: Handle<StandardMaterial>,
    pub fibre_mat: Handle<StandardMaterial>,
    pub laser_mat: Handle<StandardMaterial>,
    pub pla_laser_mat: Handle<StandardMaterial>,
}

#[derive(Component)]
pub struct PedActor {
    pub idx: usize,
    feet: snow::Stride,
    /// Still on the way up or down to the ground there.
    rising: bool,
}

#[derive(Component)]
pub struct PooledActor;

#[derive(Component)]
pub struct InteriorPart;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum IndoorLightKind {
    Room,
    Stove,
    Flashlight,
    FlashlightBounce,
}

#[derive(Component)]
pub struct FlashlightSpot;

pub struct InteriorVisualSet {
    pub static_solid: Entity,
    pub window_glass: Option<Entity>,
    pub window_boards: Option<Entity>,
    pub curtains: Option<Entity>,
    pub barricade_front: Option<Entity>,
    pub barricade_back: Option<Entity>,
    pub floor_built: u8,
    pub revision: u32,
    pub furnished: (bool, bool),
}

#[derive(Resource, Default)]
pub struct InteriorVisuals {
    pub spawned: HashMap<usize, InteriorVisualSet>,
}

#[derive(Resource, Default)]
pub struct ActorPools {
    soldiers: HashMap<u32, Entity>,
    soldier_reactions: HashMap<u32, motion::Reaction>,
    militia_reactions: HashMap<u32, motion::Reaction>,
    /// The soldiers' and the militia's feet on the street.
    feet: [HashMap<u32, snow::Stride>; 2],
    militia: HashMap<u32, Entity>,
    soldier_guns: HashMap<u32, Entity>,
    militia_guns: HashMap<u32, Entity>,
    caches: HashMap<u32, Entity>,
    drops: HashMap<u32, Entity>,
    tracks: HashMap<u32, Entity>,
    room_npcs: HashMap<u32, Entity>,
    room_loots: HashMap<u32, Entity>,
    market_tables: HashMap<u32, Entity>,
    live_doors: HashMap<u32, Entity>,
    /// With snow on it or without.
    barricades: Vec<(Entity, BarricadeKind, bool)>,
    /// Each with the blur of its propellers.
    drone: [Option<Entity>; 2],
    fpv: [Option<Entity>; 2],
    fpv_fibre: Option<Entity>,
    lancet: [Option<Entity>; 2],
    friendly_fpv: [Option<Entity>; 2],
    tank_hulls: HashMap<u32, Entity>,
    rides: HashMap<u32, living::Ride>,
    tank_turrets: HashMap<u32, Entity>,
    tank_lasers: HashMap<u32, Entity>,
    tank_tracks: HashMap<u32, Entity>,
    ghost_preview: Option<Entity>,
    door_ring: Option<Entity>,
    entry_ring: Option<Entity>,
    stair_ring: Option<Entity>,
    craters: HashMap<u32, Entity>,
    sprays: HashMap<u32, Entity>,
    wrecks_hull: HashMap<u32, Entity>,
    wrecks_turret: HashMap<u32, Entity>,
    wrecks_wheel: HashMap<u32, Entity>,
    xray_silhouettes: HashMap<u32, Entity>,
    militia_rings: HashMap<u32, Entity>,
    cmd_ring: Option<Entity>,
    danger_rings: HashMap<u32, Entity>,
    grenades: HashMap<u32, Entity>,
    blood_marks: HashMap<u32, Entity>,
    flashlight_beam: Option<Entity>,
    flashlight_halo: Option<Entity>,
    flashlight_bulb: Option<Entity>,
}

#[derive(Component)]
pub struct TransientFx {
    pub ttl: f32,
    pub vel: Vec3,
    pub grow: f32,
}

#[derive(Component)]
pub struct SnowParticle {
    offset: Vec3,
    speed: f32,
    phase: f32,
}

#[derive(Component)]
pub struct SootMark;

#[derive(Component)]
pub struct PauseBtnText;

#[derive(Component)]
pub struct FlashlightBtnText;

#[derive(Component)]
pub enum HudRole {
    TopRight,
    Notice,
    Prompt,
    RadioFeed,
    Stats,
    Sms,
    Death,
    Objective,
}

pub fn install(app: &mut App, interactive: bool, combat_shots: bool) {
    let forces_path = sim::data_dir().join("russia/forces.json");
    let forces = sim::forces::Forces::from_json(&std::fs::read_to_string(forces_path).expect("forces.json"))
        .expect("valid forces.json");

    let show_hud = interactive || combat_shots;
    app.insert_resource(Interactive { play: interactive, hud: show_hud })
        .insert_resource(PlayStateSeed(forces))
        .init_resource::<ActorPools>()
        .init_resource::<take::Tape>()
        .init_resource::<SpeedActionQueue>()
        .add_systems(Startup, setup_play.after(crate::setup))
        .init_resource::<puffs::Puffs>()
        .add_systems(Startup, puffs::setup)
        .add_systems(Update, (models::supply, models::scorch, puffs::draw).after(sync_actors).after(sync_fx))
        .add_systems(PostStartup, (skin::setup, snow::setup, living::setup, errands::setup))
        .add_systems(PostUpdate, (living::rebuild,skin::apply,errands::draw).chain().before(TransformSystems::Propagate));

    if interactive {
        desk::install(app);
        app.add_systems(Update, step_play.after(crate::tick).before(crate::follow).before(crate::cut_away))
            .add_systems(Update, (sync_actors, sync_fx, sync_hud, autosave).after(step_play));
    } else if combat_shots {
        app.add_systems(Update, (sync_actors, sync_fx, sync_hud));
    }
}

#[derive(Resource)]
pub struct PlayStateSeed(pub sim::forces::Forces);

fn build_prop_soup(size: [f32; 3], col: Rgb) -> Soup {
    let mut s = Soup::default();
    s.boxed(P2::default(), 0.0, size, 0.0, col);
    s
}

/// Smooth 12-sided, 4-ring tapered cone extending along `-Z` (`0` -> `-1`) with per-vertex RGBA
/// attenuation so `AlphaMode::Add` creates a feathered volumetric light cone with no hard edges.
fn build_flashlight_beam_mesh() -> Mesh {
    const SIDES: usize = 12;
    const RINGS: [(f32, f32, [f32; 4]); 4] = [
        (0.0, 0.09, [1.0, 1.0, 1.0, 1.0]),
        (-0.35, 0.38, [0.42, 0.45, 0.48, 0.45]),
        (-0.70, 0.70, [0.12, 0.14, 0.16, 0.15]),
        (-1.0, 1.0, [0.0, 0.0, 0.0, 0.0]),
    ];
    let mut pos: Vec<[f32; 3]> = Vec::with_capacity(SIDES * RINGS.len());
    let mut nor: Vec<[f32; 3]> = Vec::with_capacity(SIDES * RINGS.len());
    let mut uv: Vec<[f32; 2]> = Vec::with_capacity(SIDES * RINGS.len());
    let mut col: Vec<[f32; 4]> = Vec::with_capacity(SIDES * RINGS.len());
    let mut idx: Vec<u32> = Vec::with_capacity(SIDES * (RINGS.len() - 1) * 6);

    for (ri, &(z, radius, rgba)) in RINGS.iter().enumerate() {
        let v = ri as f32 / (RINGS.len() - 1) as f32;
        for si in 0..SIDES {
            let a = si as f32 * std::f32::consts::TAU / SIDES as f32;
            let (sa, ca) = (a.sin(), a.cos());
            pos.push([ca * radius, sa * radius, z]);
            nor.push([ca, sa, 0.25]);
            uv.push([si as f32 / SIDES as f32, v]);
            col.push(rgba);
        }
    }
    for ri in 0..(RINGS.len() - 1) {
        let base0 = (ri * SIDES) as u32;
        let base1 = ((ri + 1) * SIDES) as u32;
        for si in 0..SIDES {
            let s0 = si as u32;
            let s1 = ((si + 1) % SIDES) as u32;
            idx.extend_from_slice(&[base0 + s0, base0 + s1, base1 + s1]);
            idx.extend_from_slice(&[base0 + s0, base1 + s1, base1 + s0]);
        }
    }
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, nor)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, col)
        .with_inserted_indices(Indices::U32(idx))
}

fn build_ring_soup() -> Soup {
    let mut s = Soup::default();
    let col = Rgb { r: 1.0, g: 0.85, b: 0.35 };
    let r = 1.4;
    s.boxed(P2::new(0.0, r), 0.0, [2.8, 0.05, 0.14], 0.0, col);
    s.boxed(P2::new(0.0, -r), 0.0, [2.8, 0.05, 0.14], 0.0, col);
    s.boxed(P2::new(r, 0.0), 0.0, [0.14, 0.05, 2.8], 0.0, col);
    s.boxed(P2::new(-r, 0.0), 0.0, [0.14, 0.05, 2.8], 0.0, col);
    s
}

fn build_circle_ring_soup(radius: f32, thickness: f32) -> Soup {
    let mut s = Soup::default();
    let col = Rgb { r: 1.0, g: 1.0, b: 1.0 };
    let r_in = (radius - thickness * 0.5).max(0.05);
    let r_out = radius + thickness * 0.5;
    let y = 0.05;
    let segs = 28usize;
    for i in 0..segs {
        let a0 = i as f32 * std::f32::consts::TAU / segs as f32;
        let a1 = (i + 1) as f32 * std::f32::consts::TAU / segs as f32;
        let o0 = [a0.cos() * r_out, y, -a0.sin() * r_out];
        let o1 = [a1.cos() * r_out, y, -a1.sin() * r_out];
        let i1 = [a1.cos() * r_in, y, -a1.sin() * r_in];
        let i0 = [a0.cos() * r_in, y, -a0.sin() * r_in];
        s.quad([o0, o1, i1, i0], [0.0, 1.0, 0.0], col);
    }
    s
}

/// The flash at a muzzle, half a metre or so of it: a tongue ahead (toward -Z) and
/// short ones round it.
fn build_flash_soup() -> Soup {
    let mut s = Soup::default();
    let (pale, deep) = (Rgb { r: 1.0, g: 0.96, b: 0.80 }, Rgb { r: 1.0, g: 0.62, b: 0.24 });
    let mut tongue = |dir: Vec3, long: f32, wide: f32| {
        let dir = dir.normalize();
        let (u, v) = dir.any_orthonormal_pair();
        let tip = dir * long;
        let ring: [Vec3; 5] = std::array::from_fn(|i| {
            let a = i as f32 * std::f32::consts::TAU / 5.0;
            dir * (long * 0.34) + (u * a.cos() + v * a.sin()) * wide
        });
        for i in 0..5 {
            let (a, b) = (ring[i], ring[(i + 1) % 5]);
            let out = (a + b - dir * (long * 0.68)).normalize().to_array();
            s.tri([[0.0; 3], b.to_array(), a.to_array()], out, pale);
            s.tri([a.to_array(), b.to_array(), tip.to_array()], out, deep);
        }
    };
    tongue(Vec3::NEG_Z, 0.62, 0.075);
    for i in 0..5 {
        let a = i as f32 * 1.2566 + 0.4;
        tongue(Vec3::new(a.cos(), a.sin(), -0.75), 0.26 + 0.05 * (i % 3) as f32, 0.034);
    }
    s
}

fn build_veh_track_soup() -> Soup {
    let mut s = Soup::default();
    let rut_col = Rgb { r: 0.30, g: 0.33, b: 0.38 };
    // A compressed centre, two broken tread edges and displaced snow.
    for side in [-1.,1.] {
        let x=side*0.92;
        s.boxed(P2::new(x,0.),0.,[0.43,0.012,2.33],0.,rut_col);
        s.boxed(P2::new(x+side*0.265,0.),0.,[0.11,0.048,2.29],0.,Rgb{r:0.71,g:0.75,b:0.82});
        for j in 0..8 {
            s.boxed(P2::new(x,-1.01+j as f32*0.29),0.012,[0.45,0.013,0.078],side*0.13,Rgb{r:0.44,g:0.46,b:0.52});
        }
    }
    s
}

pub fn setup_play(
    mut commands: Commands,
    heihe: Res<Heihe>,
    mats: Res<Mats>,
    seed: Res<PlayStateSeed>,
    interactive: Res<Interactive>,
    mut models: ResMut<models::Models>,
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    player_q: Single<Entity, With<Player>>,
    mut clock: ResMut<Clock>,
) {
    let mut map = HashMap::new();
    let mut pose = |role, variant, cycles: &[(AnimState, f32)]| {
        people::pose_all(&mut models, &mut meshes, &mut materials, &mut map, role, variant, cycles);
    };
    // The players bend live (skin); theirs are only for the shape seen through a dugout's roof.
    for v in 0..4 {
        pose(Role::Civilian, v, &[(AnimState::Crouch, 0.0)]);
    }
    for v in 10..15 {
        pose(Role::Civilian, v, &[(AnimState::Idle, 0.0), (AnimState::Walk, 1.18), (AnimState::Run, 3.54), (AnimState::Crouch, 0.0)]);
    }
    for v in 0..4 {
        pose(
            Role::Militia,
            v,
            &[
                (AnimState::Idle, 0.0),
                (AnimState::Walk, 2.5),
                (AnimState::Aim, 0.0),
                (AnimState::Shoot, 0.0),
                (AnimState::Crouch, 0.0),
                (AnimState::Prone, 0.0),
                (AnimState::Vault, 0.0),
                (AnimState::Dead, 0.0),
            ],
        );
    }
    for v in 0..2 {
        pose(
            Role::RussianSoldier,
            v,
            &[
                (AnimState::Idle, 0.0),
                (AnimState::Walk, 1.5),
                (AnimState::Run, 3.1),
                (AnimState::Aim, 0.0),
                (AnimState::Shoot, 0.0),
                (AnimState::Crouch, 0.0),
                (AnimState::Vault, 0.0),
                (AnimState::Dead, 0.0),
            ],
        );
    }

    commands.entity(*player_q).insert(skin::Live::default());

    let fire_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.65, 0.2),
        emissive: LinearRgba::new(16.0, 6.5, 1.4, 1.0),
        unlit: true,
        ..default()
    });
    let xray_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.10, 0.36, 0.66, 0.56),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    let snow_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.96, 0.98, 1.0, 0.88),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    let stain_mat = materials.add(StandardMaterial { alpha_mode: AlphaMode::Blend, perceptual_roughness: 0.96, reflectance: 0.1, ..default() });
    let rotor_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.10, 0.10, 0.11, 0.26),
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: 0.6,
        cull_mode: None,
        ..default()
    });
    let ghost_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(1.0, 0.78, 0.28, 0.42),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    let ring_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(1.0, 0.88, 0.35, 0.78),
        emissive: LinearRgba::new(2.4, 1.9, 0.6, 1.0),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    let entry_ring_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.32, 0.90, 0.96, 0.85),
        emissive: LinearRgba::new(0.85, 2.5, 2.8, 1.0),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    let white_ring_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.95, 0.98, 1.0, 0.86),
        emissive: LinearRgba::new(1.4, 1.6, 1.8, 1.0),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    let danger_ring_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(1.0, 0.16, 0.14, 0.90),
        emissive: LinearRgba::new(3.2, 0.4, 0.3, 1.0),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    let flashlight_beam_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.32, 0.38, 0.46, 1.0),
        alpha_mode: AlphaMode::Add,
        unlit: true,
        cull_mode: None,
        fog_enabled: false,
        ..default()
    });
    let flashlight_halo_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.16, 0.20, 0.26, 1.0),
        alpha_mode: AlphaMode::Add,
        unlit: true,
        cull_mode: None,
        fog_enabled: false,
        ..default()
    });
    let flashlight_bulb_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.96, 0.98, 1.0),
        emissive: LinearRgba::new(14.0, 16.0, 18.0, 1.0),
        unlit: true,
        fog_enabled: false,
        ..default()
    });
    let fibre_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.86, 0.96, 1.0),
        emissive: LinearRgba::new(2.2, 2.8, 3.2, 1.0),
        unlit: true,
        ..default()
    });
    let laser_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.16, 0.12),
        emissive: LinearRgba::new(10.0, 1.2, 0.8, 1.0),
        unlit: true,
        ..default()
    });
    let pla_laser_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.16, 0.96, 0.45),
        emissive: LinearRgba::new(0.8, 10.0, 4.5, 1.0),
        unlit: true,
        ..default()
    });

    let atlas = FigureAtlas {
        meshes: map,
        door_meshes: [
            meshes.add(to_mesh(&build_door_leaf_soup(DoorStyle::WoodFlat, 1.4))),
            meshes.add(to_mesh(&build_door_leaf_soup(DoorStyle::ShopGlass, 1.4))),
            meshes.add(to_mesh(&build_door_leaf_soup(DoorStyle::SteelSecurity, 1.4))),
            meshes.add(to_mesh(&build_door_leaf_soup(DoorStyle::WoodFlat, 1.4))),
        ],
        curtain_closed_mesh: meshes.add(to_mesh(&build_curtain_soup(false, 1.4))),
        curtain_open_mesh: meshes.add(to_mesh(&build_curtain_soup(true, 1.4))),
        laser_mesh: meshes.add(to_mesh(&build_prop_soup([0.05, 0.05, 1.0], Rgb { r: 1.0, g: 0.18, b: 0.14 }))),
        tracer_mesh: meshes.add(to_mesh(&build_prop_soup([0.05, 0.05, 1.0], Rgb { r: 1.0, g: 0.85, b: 0.4 }))),
        flash_mesh: meshes.add(to_mesh(&build_flash_soup())),
        flash_mat: materials.add(StandardMaterial { unlit: true, base_color: Color::linear_rgb(7.0, 4.6, 2.2), ..default() }),
        spray_mesh: meshes.add(scars::spray()),
        spoil: scars::spoil(),
        crater_meshes: std::array::from_fn(|k| meshes.add(to_mesh(&scars::hole(k as u32)))),
        track_mesh: meshes.add(to_mesh(&snow::boot())),
        veh_track_mesh: meshes.add(to_mesh(&build_veh_track_soup())),
        snow_mesh: meshes.add(to_mesh(&build_prop_soup([0.09, 0.09, 0.09], Rgb { r: 1.0, g: 1.0, b: 1.0 }))),
        ring_mesh: meshes.add(to_mesh(&build_ring_soup())),
        circle_ring_mesh: meshes.add(to_mesh(&build_circle_ring_soup(1.0, 0.09))),
        fibre_mesh: meshes.add(to_mesh(&build_prop_soup([0.04, 0.04, 1.0], Rgb { r: 0.88, g: 0.96, b: 1.0 }))),
        blood_mesh: meshes.add(scars::blood()),
        flashlight_beam_mesh: meshes.add(build_flashlight_beam_mesh()),
        flashlight_bulb_mesh: meshes.add(to_mesh(&build_prop_soup([0.16, 0.16, 0.16], Rgb { r: 1.0, g: 1.0, b: 1.0 }))),
        fire_mat,
        xray_mat,
        snow_mat,
        stain_mat,
        ghost_mat,
        rotor_mat,
        ring_mat,
        entry_ring_mat,
        white_ring_mat,
        danger_ring_mat,
        flashlight_beam_mat,
        flashlight_halo_mat,
        flashlight_bulb_mat,
        fibre_mat,
        laser_mat,
        pla_laser_mat,
    };

    let mut sim = WorldSim::new(&heihe.city);
    // Batch all exterior doorway frames; live doors/curtains render dynamically when interactive HUD is active.
    let mut portals = Soup::default();
    for intr in &sim.interiors {
        intr.append_exterior_portal(&heihe.palette, &mut portals, !interactive.hud);
    }
    for chunk in portals.chunks(120.0) {
        commands.spawn((
            Mesh3d(meshes.add(crate::patina::town(&chunk))),
            MeshMaterial3d(mats.town.clone()),
        ));
    }
    commands.insert_resource(InteriorVisuals::default());

    // Spawn ambient pedestrians on sidewalks (visible both in --shots and interactive play!).
    for (idx, ped) in sim.pedestrians.iter().enumerate() {
        let variant = 10 + (idx % 5) as u8;
        if let Some(h) = atlas.meshes.get(&AtlasKey { role: Role::Civilian, variant, anim: AnimState::Walk, frame: 0 }) {
            commands.spawn((
                Mesh3d(h.mesh.clone()),
                MeshMaterial3d(h.skin.clone()),
                Transform::from_xyz(ped.at.x, 0.0, -ped.at.y).with_rotation(Quat::from_rotation_y(ped.facing + std::f32::consts::FRAC_PI_2)),
                PedActor { idx, feet: default(), rising: false },
            ));
        }
    }

    if interactive.hud {
        for i in 0..90u32 {
            let h1 = sim::geom::hash01(i as i64, 11);
            let h2 = sim::geom::hash01(i as i64, 23);
            let h3 = sim::geom::hash01(i as i64, 37);
            let off = Vec3::new((h1 - 0.5) * 48.0, 1.0 + h2 * 22.0, (h3 - 0.5) * 48.0);
            commands.spawn((
                Mesh3d(atlas.snow_mesh.clone()),
                MeshMaterial3d(atlas.snow_mat.clone()),
                Transform::from_translation(Vec3::new(sim.player_at.x + off.x, off.y, -sim.player_at.y + off.z)),
                Visibility::Hidden,
                SnowParticle {
                    offset: off,
                    speed: 3.4 + (i % 5) as f32 * 0.55,
                    phase: h1 * std::f32::consts::TAU,
                },
            ));
        }
        sim.hour = clock.hour;
        clock.blackout = sim.hour >= sim::survival::BLACKOUT_HOUR;
        spawn_hud(&mut commands, assets.load("fonts/NotoSansSC-VF.ttf"));
        // 3 pooled dynamic indoor lights (overhead ceiling light, coal stove glow, player flashlight).
        commands.spawn((
            PointLight { color: Color::srgb(1.0, 0.90, 0.70), intensity: 65_000.0, range: 16.0, shadow_maps_enabled: false, ..default() },
            Transform::default(),
            Visibility::Hidden,
            IndoorLightKind::Room,
        ));
        commands.spawn((
            PointLight { color: Color::srgb(1.0, 0.44, 0.12), intensity: 56_000.0, range: 14.0, shadow_maps_enabled: false, ..default() },
            Transform::default(),
            Visibility::Hidden,
            IndoorLightKind::Stove,
        ));
        commands.spawn((
            PointLight { color: Color::srgb(0.90, 0.95, 1.0), intensity: 55_000.0, range: 14.0, shadow_maps_enabled: false, ..default() },
            Transform::default(),
            Visibility::Hidden,
            IndoorLightKind::Flashlight,
        ));
        commands.spawn((
            PointLight { color: Color::srgb(0.84, 0.92, 1.0), intensity: 120_000.0, range: 22.0, shadow_maps_enabled: false, ..default() },
            Transform::default(),
            Visibility::Hidden,
            IndoorLightKind::FlashlightBounce,
        ));
        commands.spawn((
            SpotLight {
                color: Color::srgb(0.95, 0.98, 1.0),
                intensity: 650_000.0,
                range: 30.0,
                inner_angle: 0.22,
                outer_angle: 0.44,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::default(),
            Visibility::Hidden,
            FlashlightSpot,
        ));
    }

    let init_yaw = sim.player_facing;
    commands.insert_resource(atlas);
    commands.insert_resource(PlayState {
        sim,
        started: !interactive.play,
        paused: false,
        forces: seed.0.clone(),
        cursor_world: None,
        aim_h: None,
        aim_vehicle: None,
        preview_barricade: false,
        click_cooldown: 0.0,
        flashlight_yaw: init_yaw,
        days_due: 0.0,
    });
}

fn spawn_speed_btn(
    parent: &mut ChildSpawnerCommands,
    font: &Handle<Font>,
    label: &str,
    action: SpeedAction,
    btn_speed: f32,
) {
    let normal_border = Color::srgba(0.45, 0.62, 0.80, 0.38);
    let hover_border = Color::srgba(0.92, 0.96, 1.0, 0.90);
    let mut ec = parent.spawn((
        Node {
            height: Val::Px(26.0),
            padding: UiRect::horizontal(Val::Px(9.0)),
            border: UiRect::all(Val::Px(1.0)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(Color::srgba(0.05, 0.08, 0.13, 0.82)),
        BorderColor::all(normal_border),
        SpeedBtn(btn_speed),
    ));
    ec.observe(move |ev: On<PointerOver>, mut q: Query<&mut BorderColor>, mut queue: ResMut<SpeedActionQueue>| {
        queue.hovered += 1;
        if let Ok(mut bd) = q.get_mut(ev.entity) {
            *bd = BorderColor::all(hover_border);
        }
    })
    .observe(move |ev: On<PointerOut>, mut q: Query<&mut BorderColor>, mut queue: ResMut<SpeedActionQueue>| {
        queue.hovered = queue.hovered.saturating_sub(1);
        if let Ok(mut bd) = q.get_mut(ev.entity) {
            *bd = BorderColor::all(normal_border);
        }
    })
    .observe(move |ev: On<PointerClick>, mut queue: ResMut<SpeedActionQueue>| {
        if ev.button == PointerButton::Primary {
            queue.actions.push(action);
        }
    });
    ec.with_children(|b| {
        let mut t = b.spawn((
            Text::new(label),
            TextFont {
                font: font.clone().into(),
                font_size: bevy::text::FontSize::Px(13.0),
                ..default()
            },
            TextColor(Color::WHITE),
            Pickable::IGNORE,
        ));
        match action {
            SpeedAction::TogglePause => {
                t.insert(PauseBtnText);
            }
            SpeedAction::ToggleFlashlight => {
                t.insert(FlashlightBtnText);
            }
            SpeedAction::Set(_) | SpeedAction::Life => {}
        }
    });
}

fn spawn_hud(commands: &mut Commands, font: Handle<Font>) {
    let tf = |px: f32| TextFont { font: font.clone().into(), font_size: bevy::text::FontSize::Px(px), ..default() };
    // On a phone the screen may be as narrow as 860 logical pixels, with the stick
    // on the left and the buttons on the right: the text boxes wrap short of them.
    let touch = crate::touch_wanted();
    let narrow = |desk: f32, phone: f32| Val::Percent(if touch { phone } else { desk });
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(74.0),
                left: Val::Px(26.0),
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(5.0),
                align_items: AlignItems::Center,
                ..default()
            },
            Visibility::Hidden,
            SpeedBarRoot,
        ))
        .with_children(|bar| {
            spawn_speed_btn(bar, &font, "蓝方 BLUE | 暂停 P", SpeedAction::TogglePause, -1.0);
            for spd in SPEED_LEVELS {
                let lbl = format!("{}x", spd as u32);
                spawn_speed_btn(bar, &font, &lbl, SpeedAction::Set(spd), spd);
            }
            // On a phone the torch has its own button (L 手电).
            if !touch {
                spawn_speed_btn(bar, &font, "手电 L: 关", SpeedAction::ToggleFlashlight, -2.0);
            spawn_speed_btn(bar, &font, "F3 街坊", SpeedAction::Life, -3.0);
            }
        });
    commands.spawn((
        Text::new(""),
        tf(15.0),
        TextColor(Color::srgb(0.86, 0.91, 0.96)),
        TextShadow::default(),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(112.0),
            left: Val::Px(26.0),
            max_width: if touch { Val::Percent(46.0) } else { Val::Px(520.0) },
            padding: if touch { UiRect::axes(Val::Px(9.), Val::Px(5.)) } else { default() },
            border_radius: BorderRadius::all(Val::Px(6.)),
            ..default()
        },
        BackgroundColor(if touch { Color::srgba(0.035, 0.064, 0.103, 0.82) } else { Color::NONE }),
        HudRole::Objective,
    ));
    commands.spawn((
        Text::new(""),
        tf(19.0),
        TextColor(Color::WHITE),
        TextShadow::default(),
        Node { position_type: PositionType::Absolute, top: Val::Px(20.0), right: Val::Px(26.0), max_width: narrow(100.0, 46.0), ..default() },
        HudRole::TopRight,
    ));
    if touch {
        // Warnings have a dedicated lane above the player.
        commands.spawn((
            Text::new(""),
            tf(17.0),
            TextColor(Color::srgb(1.0, 0.82, 0.45)),
            TextShadow::default(),
            TextLayout::justify(Justify::Center),
            BackgroundColor(Color::srgba(0.03, 0.03, 0.04, 0.80)),
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(146.0),
                left: Val::Percent(25.0),
                width: Val::Percent(50.0),
                padding: UiRect::axes(Val::Px(12.0), Val::Px(6.0)),
                ..default()
            },
            GlobalZIndex(5),
            Visibility::Hidden,
            HudRole::Notice,
        ));
    } else {
        commands.spawn((
            Text::new(""),
            tf(21.0),
            TextColor(Color::srgb(1.0, 0.82, 0.45)),
            TextShadow::default(),
            Node { position_type: PositionType::Absolute, top: Val::Px(22.0), left: Val::Percent(33.0), ..default() },
            HudRole::Notice,
        ));
    }
    commands.spawn((
        Text::new(""),
        tf(if touch { 17.0 } else { 20.0 }),
        TextColor(Color::srgb(1.0, 0.92, 0.58)),
        TextShadow::default(),
        if touch {
            Node {
                position_type: PositionType::Absolute, bottom: Val::Px(70.), left: Val::Px(216.),
                padding: UiRect::axes(Val::Px(12.), Val::Px(7.)),
                border_radius: BorderRadius::all(Val::Px(9.)),
                ..default()
            }
        } else {
            Node { position_type: PositionType::Absolute, bottom: Val::Px(124.0), left: Val::Percent(22.0), max_width: Val::Percent(56.0), ..default() }
        },
        BackgroundColor(if touch { Color::srgba(0.035, 0.064, 0.103, 0.9) } else { Color::NONE }),
        Pickable::IGNORE,
        HudRole::Prompt,
    ));
    commands.spawn((
        Text::new(""),
        tf(14.5),
        TextColor(Color::srgb(0.88, 0.95, 1.0)),
        TextShadow::default(),
        BackgroundColor(Color::srgba(0.03, 0.06, 0.10, 0.86)),
        BorderColor::all(Color::srgba(0.24, 0.62, 0.96, 0.65)),
        Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(74.0),
            left: Val::Percent(24.0),
            padding: UiRect::axes(Val::Px(14.0), Val::Px(7.0)),
            border: UiRect::all(Val::Px(1.2)),
            max_width: narrow(52.0, 44.0),
            ..default()
        },
        Visibility::Hidden,
        HudRole::RadioFeed,
    ));
    commands.spawn((
        Text::new(""),
        tf(15.0),
        TextColor(Color::srgb(0.92, 0.94, 0.90)),
        TextShadow::default(),
        Node {
            position_type: PositionType::Absolute, bottom: Val::Px(34.0), left: Val::Px(18.0),
            max_width: narrow(96.0, 64.0),
            padding: if touch { UiRect::axes(Val::Px(8.), Val::Px(3.)) } else { default() },
            border_radius: BorderRadius::all(Val::Px(6.)), ..default()
        },
        BackgroundColor(if touch { Color::srgba(0.035, 0.064, 0.103, 0.82) } else { Color::NONE }),
        HudRole::Stats,
    ));
    let mut messages = commands.spawn((
        Text::new(""),
        tf(if touch { 16. } else { 15. }),
        TextColor(Color::srgb(0.94, 0.97, 0.92)),
        TextShadow::default(),
        BackgroundColor(Color::srgba(0.03, 0.05, 0.08, if touch { 0.96 } else { 0.78 })),
        Node {
            position_type: PositionType::Absolute,
            top: if touch { Val::Px(205.0) } else { Val::Auto },
            bottom: if touch { Val::Auto } else { Val::Px(96.0) },
            right: if touch { Val::Auto } else { Val::Px(24.0) },
            padding: UiRect::all(Val::Px(12.0)),
            max_width: if touch { Val::Auto } else { Val::Px(340.0) },
            border_radius: BorderRadius::all(Val::Px(if touch { 12. } else { 0. })),
            ..default()
        },
        Visibility::Hidden,
        HudRole::Sms,
    ));
    if touch {
        messages.insert((crate::touch::PadButton::Dismiss, GlobalZIndex(4)));
    }
    commands.spawn((
        Text::new(""),
        tf(24.0),
        TextColor(Color::WHITE),
        TextShadow::default(),
        BackgroundColor(Color::srgba(0.02, 0.02, 0.03, 0.84)),
        Node { position_type: PositionType::Absolute, top: Val::Percent(28.0), left: Val::Percent(24.0), padding: UiRect::all(Val::Px(30.0)), ..default() },
        Visibility::Hidden,
        HudRole::Death,
    ));
}

/// Smoke farther off than this isn't drawn, metres.
const SMOKE_M: f32 = 260.0;

/// The point on the ground under a point on the screen (logical pixels).
pub fn ground_at(cam: &Camera, cam_tf: &GlobalTransform, screen: Vec2) -> Option<P2> {
    let ray = cam.viewport_to_world(cam_tf, screen).ok()?;
    if ray.direction.y.abs() < 1.0e-4 {
        return None;
    }
    let t = -ray.origin.y / ray.direction.y;
    if t <= 0.0 {
        return None;
    }
    let hit = ray.origin + ray.direction * t;
    Some(P2::new(hit.x, -hit.z))
}

pub fn spawn_fx(
    commands: &mut Commands,
    atlas: &FigureAtlas,
    surface: &snow::Surface,
    tracers: &[TracerFx],
    explosions: &[ExplosionFx],
    wait: f32,
) {
    crate::gunnery::spawn_rounds(commands, atlas, tracers, 0.0);
    for e in explosions {
        let street = e.h <= 2.5;
        let at = Vec3::new(e.at.x, if street { surface.at(e.at).max(0.0) } else { e.h }, -e.at.y);
        puffs::boom(commands, at, e.radius, street, (e.at.x.to_bits() ^ e.at.y.to_bits()) >> 7, wait);
        commands.spawn((
            PointLight {
                color: Color::srgb(1.0, 0.62, 0.28),
                intensity: 60_000.0 * e.radius.max(4.0),
                range: 30.0,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_translation(at + Vec3::Y * 1.6),
            TransientFx { ttl: 0.28, vel: Vec3::Y * 3.0, grow: 0.0 },
        ));
        // Upstairs the soot is on the wall (facade.rs), not on the street; a shell's
        // own hole has its spray round it.
        if e.h > 2.5 || e.radius >= 4.5 {
            continue;
        }
        commands.spawn((
            Mesh3d(atlas.spray_mesh.clone()),
            MeshMaterial3d(atlas.stain_mat.clone()),
            Transform::from_xyz(e.at.x, surface.at(e.at) + 0.012, -e.at.y).with_rotation(Quat::from_rotation_y(e.at.x * 3.1)).with_scale(Vec3::splat(e.radius * 0.20)),
            bevy::light::NotShadowCaster,
            SootMark,
        ));
    }
}

/// Save the run by itself every morning; when you die, its saves go with you
/// (one life, docs/DESIGN.md rule 1).
fn autosave(play: Option<Res<PlayState>>, mut last_morning: Local<Option<u32>>, mut buried: Local<bool>) {
    let Some(p) = play else { return };
    // A guest's world is the host's: never saved here, and a guest who falls
    // takes none of this device's saves with them.
    if crate::coop::is_guest() {
        *last_morning = None;
        return;
    }
    if !p.started {
        *last_morning = None;
        return;
    }
    if p.sim.dead {
        if !*buried {
            *buried = true;
            sim::save::delete_all();
        }
        return;
    }
    *buried = false;
    match *last_morning {
        Some(m) if p.sim.mornings > m => {
            if let Err(e) = sim::save::write(&p.sim, "auto") {
                eprintln!("autosave: {e}");
            }
            *last_morning = Some(p.sim.mornings);
        }
        Some(m) if p.sim.mornings == m => {}
        _ => *last_morning = Some(p.sim.mornings),
    }
}

pub fn step_play(
    mut commands: Commands,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut eye_q: Single<(&mut Eye, &Camera, &GlobalTransform)>,
    heihe: Res<Heihe>,
    (atlas, surface): (Res<FigureAtlas>, Res<snow::Surface>),
    mut play: ResMut<PlayState>,
    mut clock: ResMut<Clock>,
    mut player: Single<(&mut Player, &mut Transform, &mut Mesh3d)>,
    soot_q: Query<Entity, With<SootMark>>,
    mut tape:ResMut<take::Tape>,
    (menu, mut audio_q, mut audio_state, mut speed_q, mut desk, mut map, scenario, mut touch, mut coop, mut breaks): (
        Res<MenuScreen>,
        ResMut<AudioQueue>,
        ResMut<AudioState>,
        ResMut<SpeedActionQueue>,
        ResMut<desk::Desk>,
        Option<ResMut<crate::map_ui::TacticalMap>>,
        Option<Res<crate::menu_ui::StartScenario>>,
        Option<ResMut<crate::touch::TouchAim>>,
        Option<ResMut<crate::coop::Coop>>,
        Option<ResMut<crate::debris::Breaks>>,
    ),
) {
    if *menu != MenuScreen::Playing || !play.started {
        if let Some(root)=tape.exit(&mut play.paused,&mut eye_q.0.cam_pan) {
            player.0.at=play.sim.player_at;
            *player.1=root;
        }
        if !play.started {*tape=default();}
        audio_state.menu_open = true;
        speed_q.actions.clear();
        return;
    }
    audio_state.menu_open = false;
    play.click_cooldown = (play.click_cooldown - time.delta_secs()).max(0.0);
    let map_open = map.as_ref().is_some_and(|m| m.open);

    let local=play.sim.player_at;
    let enabled=!map_open && !play.sim.sleeping && !play.sim.passing && !play.sim.dead && play.sim.active_interior.is_none();
    let (who,tf,_)=&mut *player;
    if tape.controls(&keys,time.delta_secs().min(0.12),local,&mut play.paused,
        &mut eye_q.0.cam_pan,tf,enabled,crate::coop::active()) {
        who.at=if tape.active(){P2::new(tf.translation.x,-tf.translation.z)}else{local};
        if !tape.active(){tf.translation.x=local.x;tf.translation.z=-local.y;}
        speed_q.actions.clear();
        play.click_cooldown=0.24;
        return
    }

    // Drain HUD speed bar clicks first so click_cooldown suppresses accidental firing on click.
    // With others the host sets the clock, and nobody pauses; a guest's torch
    // goes to the host as a key.
    let mut guest_torch = false;
    for action in speed_q.actions.drain(..) {
        match action {
            SpeedAction::Set(_) if crate::coop::is_guest() => {
                play.click_cooldown = 0.24;
            }
            SpeedAction::TogglePause if crate::coop::active() => {
                play.click_cooldown = 0.24;
                if let Some(c) = coop.as_deref_mut() {
                    c.notice("联机时不能暂停。".into());
                }
            }
            SpeedAction::ToggleFlashlight if crate::coop::is_guest() => {
                guest_torch = true;
                play.click_cooldown = 0.24;
            }
            SpeedAction::Life => {},
            SpeedAction::Set(s) => {
                clock.speed = s;
                play.paused = false;
                play.click_cooldown = 0.24;
            }
            SpeedAction::TogglePause => {
                play.paused = !play.paused;
                play.click_cooldown = 0.24;
            }
            SpeedAction::ToggleFlashlight => {
                play.sim.flashlight_on = !play.sim.flashlight_on;
                clock.flashlight_on = play.sim.flashlight_on;
                play.click_cooldown = 0.24;
            }
        }
    }

    if play.sim.dead && keys.just_pressed(KeyCode::Enter) && !crate::coop::active() {
        let scen = scenario.map(|s| s.0).unwrap_or(0);
        let p_mut = &mut *play;
        crate::menu_ui::apply_scenario(
            scen,
            &heihe.city,
            &heihe.ground,
            &p_mut.forces,
            &mut p_mut.sim,
            &mut clock,
        );
        p_mut.paused = false;
        p_mut.preview_barricade = false;
        p_mut.flashlight_yaw = p_mut.sim.player_facing;
        eye_q.0.cam_pan = P2::default();
        player.0.at = p_mut.sim.player_at;
        player.1.translation = Vec3::new(p_mut.sim.player_at.x, 0.0, -p_mut.sim.player_at.y);
        for e in &soot_q {
            commands.entity(e).despawn();
        }
    }

    // Time acceleration hotkeys (Tab / =,+ / -,Numpad+- / [] / F5-F8).
    let step_speed = |cur: f32, dir: i32| -> f32 {
        let idx = SPEED_LEVELS
            .iter()
            .position(|&s| (s - cur).abs() < 0.1)
            .unwrap_or(0) as i32;
        let next = (idx + dir).clamp(0, (SPEED_LEVELS.len() - 1) as i32) as usize;
        SPEED_LEVELS[next]
    };
    if !play.sim.dead && !map_open && !crate::coop::is_guest() {
        if keys.just_pressed(KeyCode::Tab) {
            let idx = SPEED_LEVELS
                .iter()
                .position(|&s| (s - clock.speed).abs() < 0.1)
                .unwrap_or(0);
            clock.speed = SPEED_LEVELS[(idx + 1) % SPEED_LEVELS.len()];
        }
        if keys.just_pressed(KeyCode::Equal)
            || keys.just_pressed(KeyCode::NumpadAdd)
            || keys.just_pressed(KeyCode::BracketRight)
        {
            clock.speed = step_speed(clock.speed, 1);
        }
        if keys.just_pressed(KeyCode::Minus)
            || keys.just_pressed(KeyCode::NumpadSubtract)
            || keys.just_pressed(KeyCode::BracketLeft)
        {
            clock.speed = step_speed(clock.speed, -1);
        }
        if keys.just_pressed(KeyCode::F5) {
            clock.speed = 1.0;
        } else if keys.just_pressed(KeyCode::F6) {
            clock.speed = 2.0;
        } else if keys.just_pressed(KeyCode::F7) {
            clock.speed = 4.0;
        } else if keys.just_pressed(KeyCode::F8) {
            clock.speed = 8.0;
        }
    }

    let near_stairs = !map_open
        && play.sim.active_interior.is_some_and(|i| {
            play.sim.interiors[i].num_floors > 1
                && play.sim.player_at.dist(play.sim.interiors[i].stairwell_world()) <= 2.4
        });
    if !play.sim.dead && !map_open && !crate::coop::active() {
        if keys.just_pressed(KeyCode::KeyP) || (!near_stairs && keys.just_pressed(KeyCode::Space)) {
            play.paused = !play.paused;
        }
    }

    let up = P2::new(-0.7071, 0.7071);
    let right = P2::new(0.7071, 0.7071);
    let mut wish = P2::new(0.0, 0.0);
    if !map_open {
        if keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp) { wish = wish.add(up); }
        if keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown) { wish = wish.sub(up); }
        if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) { wish = wish.add(right); }
        if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft) { wish = wish.sub(right); }
    }

    // With touch controls the aim is where a finger last put it (touch.rs);
    // otherwise it is under the mouse.
    let (aim, aim_h, aim_vehicle) = match touch.as_deref() {
        Some(t) => (t.world, t.grip.map(|g| g.h), t.grip.map(|g| g.id)),
        None => window
            .cursor_position()
            .and_then(|c| crate::gunnery::pointed_at(&play.sim, &heihe.ground, eye_q.1, eye_q.2, c, false))
            .map_or((None, None, None), |p| (Some(p.at), p.h, p.vehicle)),
    };
    let touch_fire = touch.as_deref().is_some_and(|t| t.fire);
    let touch_militia = touch.as_deref_mut().is_some_and(|t| std::mem::take(&mut t.militia));
    if touch_militia && aim.is_none() && !map_open {
        play.sim.subtitle_zh = "先点一下地面，定下民兵要去的地方。".into();
        play.sim.subtitle_en = "Tap the ground first, where the militia should go.".into();
    }
    let touch_militia_to = if touch_militia && !map_open { aim } else { None };
    play.cursor_world = aim;
    play.aim_h = aim_h;
    play.aim_vehicle = aim_vehicle;
    if let Some(c) = aim {
        let d = c.sub(play.sim.player_at);
        if d.len() > 0.35 {
            play.flashlight_yaw = d.y.atan2(d.x);
        }
    } else if touch.is_some() {
        // Nothing aimed at on a phone: the torch goes the way you face, and
        // standing still does not swing you back to where it last pointed.
        play.flashlight_yaw = play.sim.player_facing;
    }

    let selected = if map_open {
        None
    } else if keys.just_pressed(KeyCode::Digit1) {
        Some(BarricadeKind::Sandbag)
    } else if keys.just_pressed(KeyCode::Digit2) {
        Some(BarricadeKind::IronGate)
    } else if keys.just_pressed(KeyCode::Digit3) {
        Some(BarricadeKind::FireBarrel)
    } else if keys.just_pressed(KeyCode::Digit4) {
        Some(BarricadeKind::DeadCar)
    } else if keys.just_pressed(KeyCode::Digit5) {
        Some(BarricadeKind::Concrete)
    } else if keys.just_pressed(KeyCode::Digit6) {
        Some(BarricadeKind::Trench)
    } else if keys.just_pressed(KeyCode::Digit7) {
        Some(BarricadeKind::TarpDugout)
    } else if keys.just_pressed(KeyCode::Digit8) {
        Some(BarricadeKind::BarbedWire)
    } else {
        None
    };
    if selected.is_some() {
        play.preview_barricade = true;
    }
    let build = !map_open && keys.just_pressed(KeyCode::KeyB);
    if build {
        play.preview_barricade = false;
    }

    let over_speed_bar = window
        .cursor_position()
        .is_some_and(|p| p.x >= 20.0 && p.x <= 555.0 && p.y >= 68.0 && p.y <= 106.0);
    let allow_mouse = !desk.block && !map_open && play.click_cooldown <= 0.0 && speed_q.hovered == 0 && !over_speed_bar;
    let map_militia_cmd = map.as_mut().and_then(|m| m.pending_militia_order.take());
    let frame_dt = time.delta_secs().clamp(0.0, 0.1);

    if play.paused && !play.sim.dead {
        if !map_open && keys.just_pressed(KeyCode::KeyL) {
            play.sim.flashlight_on = !play.sim.flashlight_on;
        }
        clock.flashlight_on = play.sim.flashlight_on;
        if wish.len() > 0.05 {
            let next_pan = eye_q.0.cam_pan.add(wish.norm().mul(28.0 * frame_dt));
            eye_q.0.cam_pan = P2::new(next_pan.x.clamp(-90.0, 90.0), next_pan.y.clamp(-90.0, 90.0));
        }
        if keys.just_pressed(KeyCode::Home) {
            eye_q.0.cam_pan = P2::default();
        }
        if let Some(sel) = selected {
            play.sim.selected_barricade = sel;
        }
        if let Some(dest) = map_militia_cmd
            .or(touch_militia_to)
            .or_else(|| if allow_mouse && mouse.just_pressed(MouseButton::Right) { aim } else { None })
        {
            play.sim.issue_militia_order(dest);
        }
        return;
    } else {
        let decay = (1.0 - frame_dt * 10.0).max(0.0);
        eye_q.0.cam_pan = eye_q.0.cam_pan.mul(decay);
    }

    let floor_delta = if map_open {
        0
    } else if (near_stairs && keys.just_pressed(KeyCode::Space)) || keys.just_pressed(KeyCode::PageUp) {
        1
    } else if keys.just_pressed(KeyCode::ControlLeft)
        || keys.just_pressed(KeyCode::ControlRight)
        || keys.just_pressed(KeyCode::PageDown)
    {
        -1
    } else {
        0
    };
    let input = sim::survival::SimInput {
        errand: desk.request.take(),
        wish_move: wish,
        sprinting: !map_open && (keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight)),
        interact_held: !map_open && keys.pressed(KeyCode::KeyE),
        interact_just_pressed: !map_open && keys.just_pressed(KeyCode::KeyE),
        use_bandage: !map_open && keys.just_pressed(KeyCode::KeyQ),
        use_food: !map_open && keys.just_pressed(KeyCode::KeyZ),
        use_water: !map_open && keys.just_pressed(KeyCode::KeyX),
        use_warmer: !map_open && keys.just_pressed(KeyCode::KeyC),
        rally_resistance: !map_open && keys.just_pressed(KeyCode::KeyH),
        select_barricade: selected,
        build_barricade: build,
        build_at: if build { aim } else { None },
        toggle_militia_order: !map_open && keys.just_pressed(KeyCode::KeyG),
        command_militia_to: map_militia_cmd
            .or(touch_militia_to)
            .or_else(|| if allow_mouse && mouse.just_pressed(MouseButton::Right) { aim } else { None }),
        // 开火 with nothing aimed at shoots the way you face.
        fire_at: if touch_fire && !map_open {
            aim.or_else(|| {
                let f = play.sim.player_facing;
                Some(play.sim.player_at.add(P2::new(f.cos(), f.sin()).mul(12.0)))
            })
        } else if allow_mouse && mouse.pressed(MouseButton::Left) {
            aim
        } else {
            None
        },
        fire_rpg_at: if !map_open && keys.just_pressed(KeyCode::KeyF) { aim } else { None },
        aim_h,
        throw_molotov_at: if !map_open && keys.just_pressed(KeyCode::KeyV) { aim } else { None },
        throw_grenade_at: if !map_open && keys.just_pressed(KeyCode::KeyY) { aim } else { None },
        throw_smoke_at: if !map_open && keys.just_pressed(KeyCode::KeyO) { aim } else { None },
        launch_fpv_at: if !map_open && keys.just_pressed(KeyCode::KeyI) { aim } else { None },
        call_radio_at: if !map_open && keys.just_pressed(KeyCode::KeyR) { aim } else { None },
        cycle_primary: !map_open && keys.just_pressed(KeyCode::KeyN),
        select_primary: None,
        cycle_at: !map_open && keys.just_pressed(KeyCode::KeyU),
        select_at: None,
        toggle_flashlight: guest_torch || (!map_open && keys.just_pressed(KeyCode::KeyL)),
        toggle_curtains: !map_open && keys.just_pressed(KeyCode::KeyK),
        fortify_or_stove: !map_open && keys.just_pressed(KeyCode::KeyT),
        floor_delta,
        clock_running: true,
        toggle_sleep: false,
        // The 「家」 panel's commands are applied by home_ui (a guest's go to the host).
        home: Vec::new(),
        // Backspace: wipe the phone. 0: at home, leave it there or take it.
        wipe_phone: !map_open && keys.just_pressed(KeyCode::Backspace),
        toggle_phone: !map_open && keys.just_pressed(KeyCode::Digit0),
    };
    // J: tired, lie down; not tired, let the days pass by the routine; again, stop.
    let mut input = input;
    if input.fortify_or_stove && play.sim.fire_here().burning() {
        input.fortify_or_stove = false;
        if let Some(i) = play.sim.work_room() {
            input.home.push(sim::home::HomeCmd::Douse(i, play.sim.player_floor));
        }
    }
    if !map_open && keys.just_pressed(KeyCode::KeyJ) && crate::coop::active() {
        // With others there are no days at a glance: everyone lies down, or nobody sleeps.
        input.toggle_sleep = true;
    } else if !map_open && keys.just_pressed(KeyCode::KeyJ) {
        if play.sim.passing {
            play.sim.passing = false;
            play.sim.subtitle_zh = "你停了下来。".into();
            play.sim.subtitle_en = "You stop.".into();
            play.sim.subtitle_ttl = 3.0;
        } else if !play.sim.sleeping && play.sim.body.fatigue < sim::survival::SLEEP_MIN_FATIGUE && play.sim.can_rest().is_ok() {
            play.sim.passing = true;
            play.days_due = 0.0;
        } else {
            input.toggle_sleep = true;
        }
    }
    if play.sim.passing {
        // Days at a glance: a day every two seconds, until something needs you.
        let state = &mut *play;
        let hours = sim::routine::whole_steps(&mut state.days_due, frame_dt * PASS_HOURS_PER_SECOND);
        let passed = state.sim.pass_time(&heihe.city, &heihe.ground, &state.forces, &sim::routine::Routine::default(), hours);
        if passed.stop != sim::routine::Stop::Done {
            state.sim.passing = false;
            if passed.stop != sim::routine::Stop::Dead {
                let (zh, en) = passed.stop.text();
                state.sim.subtitle_zh = zh.into();
                state.sim.subtitle_en = en.into();
                state.sim.subtitle_ttl = 8.0;
            }
        }
        clock.hour = state.sim.hour;
        clock.blackout = state.sim.blackout;
        clock.fog = state.sim.fog_density;
        clock.overcast = overcast(state.sim.weather);
        clock.flashlight_on = state.sim.flashlight_on;
        return;
    }

    let torch_facing = play.sim.flashlight_on && wish.len() < 0.05 && !play.sim.sleeping && !play.sim.dead && !map_open;
    if torch_facing {
        play.sim.player_facing = play.flashlight_yaw;
    }

    let was_danger = play.sim.fire_alarm()
        || play.sim.challenged
        || play.sim.under_fire_for > 0.0
        || play.sim.fpv.is_some()
        || play.sim.lancet.is_some()
        || play.sim.tank_lock_warning;
    // Asleep, the world runs fast in long steps (the sim watches for what wakes you
    // at every one); awake, at the chosen speed in short ones.
    let asleep = play.sim.sleeping || input.toggle_sleep;
    let (sim_dt, steps) = if asleep {
        let sim_dt = frame_dt.max(1.0 / 240.0) * sim::survival::SLEEP_PLAY_SPEED;
        (sim_dt, (sim_dt / 0.25).ceil().clamp(1.0, 16.0) as usize)
    } else {
        let sim_dt = frame_dt * clock.speed.max(1.0);
        (sim_dt, (sim_dt / 0.05).ceil().clamp(1.0, 20.0) as usize)
    };
    let sub_dt = (sim_dt / steps as f32).min(0.25);

    let mut fx = sim::survival::TickOutput::default();
    // A guest does not step the world: it sends what is pressed and takes the host's.
    let guest_fx = match coop.as_deref_mut() {
        Some(c) if crate::coop::is_guest() => {
            let facing = if torch_facing { Some(play.flashlight_yaw) } else { None };
            crate::coop::guest_frame(c, &mut play.sim, &input, facing, &mut clock)
        }
        _ => None,
    };
    if let Some(g) = guest_fx {
        fx = g;
        // What is past the walls, worked out once from the map (not sent).
        play.sim.know_walls(&heihe.ground);
    } else {
        let state = &mut *play;
        let mut host = coop.as_deref_mut().and_then(|c| c.host_mut());
        for s in 0..steps {
            if let Some(h) = host.as_deref_mut() {
                if s == 0 {
                    h.feed(&mut state.sim);
                } else {
                    net::host::Host::calm(&mut state.sim);
                }
            }
            let step_input = if s == 0 {
                input.clone()
            } else {
                sim::survival::SimInput {
                    wish_move: input.wish_move,
                    sprinting: input.sprinting,
                    interact_held: input.interact_held,
                    fire_at: input.fire_at,
                    aim_h: input.aim_h,
                    clock_running: input.clock_running,
                    ..Default::default()
                }
            };
            let out = state.sim.tick(&heihe.city, &heihe.ground, &state.forces, &step_input, sub_dt);
            if let Some(h) = host.as_deref_mut() {
                h.collect(&out);
            }
            fx.tracers.extend(out.tracers);
            fx.explosions.extend(out.explosions);
            fx.breaks.extend(out.breaks);
            fx.impacts.extend(out.impacts);
            fx.footstep |= out.footstep;
            fx.mortar_whistle |= out.mortar_whistle;
            fx.sms_arrived |= out.sms_arrived;
            fx.shout_stoy |= out.shout_stoy;
            fx.player_hit |= out.player_hit;
            fx.door_action |= out.door_action;
            fx.door_breach_thud |= out.door_breach_thud;
            fx.glass_break |= out.glass_break;
            fx.tank_cannon |= out.tank_cannon;
            fx.slab_collapse |= out.slab_collapse;
            if state.sim.dead || (asleep && !state.sim.sleeping) {
                break;
            }
        }
    }

    let now_danger = play.sim.fire_alarm()
        || play.sim.challenged
        || play.sim.under_fire_for > 0.0
        || play.sim.fpv.is_some()
        || play.sim.lancet.is_some()
        || play.sim.tank_lock_warning
        || fx.mortar_whistle
        || fx.player_hit
        || fx.tank_cannon
        || fx.slab_collapse
        || play.sim.dead;
    if !was_danger && now_danger && clock.speed > 1.0 {
        clock.speed = 1.0;
        if !play.sim.dead {
            play.sim.subtitle_zh = "发现险情，时间自动恢复 1x".into();
            play.sim.subtitle_ttl = play.sim.subtitle_ttl.max(3.5);
        }
    }

    clock.hour = play.sim.hour;
    clock.blackout = play.sim.blackout;
    clock.fog = play.sim.fog_density;
    clock.overcast = overcast(play.sim.weather);
    clock.flashlight_on = play.sim.flashlight_on;

    if fx.mortar_whistle {
        audio_q.whistle = true;
    }
    if fx.sms_arrived {
        audio_q.sms = true;
    }
    if fx.door_action {
        audio_q.door_action = true;
    }
    if fx.door_breach_thud {
        audio_q.door_thud = true;
    }
    if fx.glass_break {
        audio_q.glass_break = true;
    }
    if fx.tank_cannon {
        audio_q.tank_cannon = true;
    }
    if fx.slab_collapse {
        audio_q.slab_collapse = true;
    }
    // One sound to a shot, however many pieces its way is drawn in.
    for t in fx.tracers.iter().filter(|t| t.muzzle) {
        if t.rocket {
            audio_q.rocket = true;
        } else {
            audio_q.gunfire = audio_q.gunfire.saturating_add(1);
        }
    }
    for e in &fx.explosions {
        audio_q.explosions.push(e.at.dist(play.sim.player_at));
    }

    audio_state.sheltered = play.sim.body.sheltered;
    audio_state.fog = play.sim.fog_density;
    if let Some(i_idx) = play.sim.active_interior {
        let intr = &play.sim.interiors[i_idx];
        let broken = intr.has_unboarded_broken_window();
        audio_state.indoor_broken = broken;
        audio_state.indoor_sealed = !broken && intr.open_doors_count() == 0;
    } else {
        audio_state.indoor_broken = false;
        audio_state.indoor_sealed = false;
    }
    let d_recon = if play.sim.drone.active {
        Some(play.sim.drone.at.dist(play.sim.player_at))
    } else {
        None
    };
    let d_fpv = play.sim.fpv.as_ref().map(|f| f.at.dist(play.sim.player_at));
    audio_state.drone_dist = match (d_recon, d_fpv) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    };

    // Update player transform & articulated mesh pose (including floor elevation).
    let (who, tf, _) = &mut *player;
    who.at = play.sim.player_at;
    let floor_y = if play.sim.active_interior.is_some() {
        play.sim.player_floor as f32 * FLOOR_H + 0.07
    } else {
        0.0
    };
    let vault_y = vault_hop_y(play.sim.player_vault_t);
    tf.translation = Vec3::new(who.at.x, floor_y + vault_y, -who.at.y);
    tf.rotation = Quat::from_rotation_y(play.sim.player_facing + std::f32::consts::FRAC_PI_2);


    spawn_fx(&mut commands, &atlas, &surface, &fx.tracers, &fx.explosions, 0.0);
    crate::gunnery::spawn_impacts(&mut commands, &atlas, &fx.impacts);
    if let Some(b) = breaks.as_deref_mut() {
        b.0.append(&mut fx.breaks);
    }
}

/// Over a vehicle's engine, on the map.
fn engine_at(t: &sim::survival::TankUnit) -> P2 {
    let s = sim::armour::shape(t.kind);
    let z = if s.engine_front { s.hull.z1 * 0.62 } else { s.hull.z0 * 0.62 };
    t.at.add(P2::new(t.hull_yaw.cos(), t.hull_yaw.sin()).mul(z))
}

pub(crate) fn vault_hop_y(vault_t: f32) -> f32 {
    if vault_t > 0.0 {
        ((vault_t / 0.45).clamp(0.0, 1.0) * std::f32::consts::PI).sin() * 0.55
    } else {
        0.0
    }
}

type PoolQuery<'w, 's> = Query<
    'w,
    's,
    (&'static mut Transform, &'static mut Mesh3d, &'static mut MeshMaterial3d<StandardMaterial>, &'static mut Visibility),
    (With<PooledActor>, Without<PedActor>, Without<InteriorPart>, Without<IndoorLightKind>, Without<FlashlightSpot>),
>;

fn upsert_pooled(
    commands: &mut Commands,
    map: &mut HashMap<u32, Entity>,
    pool_q: &mut PoolQuery,
    key: u32,
    mesh_h: Handle<Mesh>,
    mat_h: &Handle<StandardMaterial>,
    tf: Transform,
    seen: &mut HashSet<u32>,
) {
    seen.insert(key);
    if let Some(&e) = map.get(&key) {
        if let Ok((mut t, mut m, mut s, mut v)) = pool_q.get_mut(e) {
            t.set_if_neq(tf);
            v.set_if_neq(Visibility::Inherited);
            if m.0 != mesh_h {
                m.0 = mesh_h;
            }
            if s.0 != *mat_h {
                s.0 = mat_h.clone();
            }
            return;
        }
    }
    let e = commands
        .spawn((
            Mesh3d(mesh_h),
            MeshMaterial3d(mat_h.clone()),
            tf,
            Visibility::Inherited,
            PooledActor,
        ))
        .id();
    map.insert(key, e);
}

fn prune_pool(commands: &mut Commands, map: &mut HashMap<u32, Entity>, seen: &HashSet<u32>) {
    map.retain(|k, e| {
        if seen.contains(k) {
            true
        } else {
            commands.entity(*e).despawn();
            false
        }
    });
}

fn upsert_slot(
    commands: &mut Commands,
    slot: &mut Option<Entity>,
    pool_q: &mut PoolQuery,
    mesh_h: Handle<Mesh>,
    mat_h: &Handle<StandardMaterial>,
    active_tf: Option<Transform>,
) {
    if let Some(tf) = active_tf {
        if let Some(e) = *slot {
            if let Ok((mut t, mut m, mut s, mut v)) = pool_q.get_mut(e) {
                t.set_if_neq(tf);
                v.set_if_neq(Visibility::Inherited);
                if m.0 != mesh_h {
                    m.0 = mesh_h;
                }
                if s.0 != *mat_h {
                    s.0 = mat_h.clone();
                }
                return;
            }
        }
        let e = commands
            .spawn((
                Mesh3d(mesh_h),
                MeshMaterial3d(mat_h.clone()),
                tf,
                Visibility::Inherited,
                PooledActor,
            ))
            .id();
        *slot = Some(e);
    } else if let Some(e) = *slot {
        if let Ok((.., mut v)) = pool_q.get_mut(e) {
            *v = Visibility::Hidden;
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn sync_actors(
    mut commands: Commands,
    time: Res<Time>,
    (mut puffs, surface, walkers): (ResMut<puffs::Puffs>, Res<snow::Surface>, Query<&skin::Live>),
    (heihe, fronts): (Res<Heihe>, Res<crate::facade::Fronts>),
    play: Res<PlayState>,
    atlas: Res<FigureAtlas>,
    (mats, models): (Res<Mats>, Res<models::Models>),
    mut meshes: ResMut<Assets<Mesh>>,
    mut pools: ResMut<ActorPools>,
    mut interiors_vis: Option<ResMut<InteriorVisuals>>,
    mut peds: Query<(&mut PedActor, &mut Transform, &mut Visibility, &mut Mesh3d)>,
    mut pool_q: PoolQuery,
    mut intr_vis_q: Query<&mut Visibility, (With<InteriorPart>, Without<PooledActor>, Without<PedActor>, Without<IndoorLightKind>, Without<FlashlightSpot>)>,
    (mut lights_q, mut spot_q, mut materials, mut last_beam_fog, mut lie): (
        Query<(&mut Transform, &mut PointLight, &mut Visibility, &IndoorLightKind), (Without<PooledActor>, Without<PedActor>, Without<InteriorPart>, Without<FlashlightSpot>)>,
        Query<(&mut Transform, &mut SpotLight, &mut Visibility), (With<FlashlightSpot>, Without<PooledActor>, Without<PedActor>, Without<InteriorPart>, Without<IndoorLightKind>)>,
        ResMut<Assets<StandardMaterial>>,
        Local<Option<f32>>,
        Local<snow::Lie>,
    ),
) {
    lie.tidy(surface.is_changed());
    for (mut pa, mut tf, mut vis, mut mesh) in &mut peds {
        let Some(ped) = play.sim.pedestrians.get(pa.idx) else {
            vis.set_if_neq(Visibility::Hidden);
            continue;
        };
        if ped.hidden {
            vis.set_if_neq(Visibility::Hidden);
            continue;
        }
        let visible_again = vis.set_if_neq(Visibility::Inherited);
        if surface.is_changed() || tf.is_added() || visible_again
            || tf.translation.x != ped.at.x || tf.translation.z != -ped.at.y || pa.rising
        {
            let ground = surface.at(ped.at);
            let y = pa.feet.on(ped.at, ground, play.sim.sim_time);
            pa.rising = !pa.feet.down(ground);
            tf.translation = Vec3::new(ped.at.x, y, -ped.at.y);
        }
        let rotation = Quat::from_rotation_y(ped.facing + std::f32::consts::FRAC_PI_2);
        if tf.rotation != rotation {
            tf.rotation = rotation;
        }
        let anim = if play.sim.alert_stage >= 2 && ped.fled_for<ped.hesitation() {
            AnimState::Crouch
        } else if ped.speed<0.08 {AnimState::Idle}
        else if ped.speed>1.85 {AnimState::Run} else {AnimState::Walk};
        let variant = 10 + (pa.idx % 5) as u8;
        let actor = motion::Actor { state: anim, speed: ped.speed, phase: ped.phase, low: false, vault: 0.0 };
        let (_, frame) = actor.frame(play.sim.sim_time+ped.id as f64*0.71, 0.0, f32::INFINITY);
        if let Some(h) = atlas.meshes.get(&AtlasKey { role: Role::Civilian, variant, anim, frame }) {
            if mesh.0 != h.mesh {
                mesh.0 = h.mesh.clone();
            }
        }
    }

    let mut seen = HashSet::new();
    let mut seen_guns = HashSet::new();
    for g in &play.sim.squads {
        for s in &g.men {
            let state = if s.hp <= 0.0 {
                AnimState::Dead
            } else if s.vault_t > 0.0 {
                AnimState::Vault
            } else if s.in_cover && s.speed < 0.2 {
                AnimState::Crouch
            } else if matches!(g.state, sim::survival::SquadState::Challenge | sim::survival::SquadState::Engage) && s.speed < 0.2 {
                AnimState::Aim
            } else if s.speed > 2.2 {
                AnimState::Run
            } else if s.speed > 0.2 {
                AnimState::Walk
            } else {
                AnimState::Idle
            };
            let actor = motion::Actor { state, speed: s.speed, phase: s.phase, low: s.in_cover, vault: s.vault_t };
            let reaction = pools.soldier_reactions.entry(s.id).or_default();
            let stagger = reaction.stagger(s.hp, play.sim.sim_time);
            let (anim, frame) = reaction.frame(actor, play.sim.sim_time, s.shot_cd);
            if let Some(h) = atlas.meshes.get(&AtlasKey { role: Role::RussianSoldier, variant: u8::from(s.optics), anim, frame }) {
                let sy = if s.floor > 0
                    || play.sim.interiors.iter().any(|it| {
                        (it.origin.x - s.at.x).abs() < 18.0 && (it.origin.y - s.at.y).abs() < 18.0 && it.contains(s.at)
                    })
                {
                    s.floor as f32 * FLOOR_H + 0.07
                } else {
                    pools.feet[0].entry(s.id).or_default().on(s.at, lie.at(&surface, s.at), play.sim.sim_time)
                };
                let tf = Transform::from_xyz(s.at.x, sy + vault_hop_y(s.vault_t), -s.at.y)
                    .with_rotation(Quat::from_rotation_y(s.facing + std::f32::consts::FRAC_PI_2) * Quat::from_rotation_x(-0.13 * stagger));
                upsert_pooled(&mut commands, &mut pools.soldiers, &mut pool_q, s.id, h.mesh.clone(), &h.skin, tf, &mut seen);
                if let Some(g) = &h.held {
                    upsert_pooled(&mut commands, &mut pools.soldier_guns, &mut pool_q, s.id, g.mesh.clone(), &g.skin, tf.mul_transform(g.at), &mut seen_guns);
                }
            }
        }
    }
    prune_pool(&mut commands, &mut pools.soldiers, &seen);
    prune_pool(&mut commands, &mut pools.soldier_guns, &seen_guns);
    pools.soldier_reactions.retain(|id, _| seen.contains(id));
    pools.feet[0].retain(|id, _| seen.contains(id));

    seen.clear();
    seen_guns.clear();
    for (mi, m) in play.sim.militia.iter().enumerate() {
        let state = if m.hp <= 0.0 {
            AnimState::Dead
        } else if m.downed {
            AnimState::Prone
        } else if m.vault_t > 0.0 {
            AnimState::Vault
        } else if m.in_cover && m.speed < 0.2 {
            AnimState::Crouch
        } else if m.fire_cd > 0.65 {
            AnimState::Aim
        } else if m.speed > 0.2 {
            AnimState::Walk
        } else {
            AnimState::Idle
        };
        let actor = motion::Actor { state, speed: m.speed, phase: m.phase, low: m.in_cover, vault: m.vault_t };
        let reaction = pools.militia_reactions.entry(m.id).or_default();
        let stagger = reaction.stagger(m.hp, play.sim.sim_time);
        let (anim, frame) = reaction.frame(actor, play.sim.sim_time, m.fire_cd);
        if let Some(h) = atlas.meshes.get(&AtlasKey { role: Role::Militia, variant: (mi % 4) as u8, anim, frame }) {
            let my = if m.floor > 0
                || play.sim.interiors.iter().any(|it| {
                    (it.origin.x - m.at.x).abs() < 18.0 && (it.origin.y - m.at.y).abs() < 18.0 && it.contains(m.at)
                })
            {
                m.floor as f32 * FLOOR_H + 0.07
            } else {
                pools.feet[1].entry(m.id).or_default().on(m.at, lie.at(&surface, m.at), play.sim.sim_time)
            };
            let tf = Transform::from_xyz(m.at.x, my + vault_hop_y(m.vault_t), -m.at.y)
                .with_rotation(Quat::from_rotation_y(m.facing + std::f32::consts::FRAC_PI_2) * Quat::from_rotation_x(-0.13 * stagger));
            upsert_pooled(&mut commands, &mut pools.militia, &mut pool_q, m.id, h.mesh.clone(), &h.skin, tf, &mut seen);
            if let Some(g) = &h.held {
                upsert_pooled(&mut commands, &mut pools.militia_guns, &mut pool_q, m.id, g.mesh.clone(), &g.skin, tf.mul_transform(g.at), &mut seen_guns);
            }
        }
    }
    prune_pool(&mut commands, &mut pools.militia, &seen);
    prune_pool(&mut commands, &mut pools.militia_guns, &seen_guns);
    pools.militia_reactions.retain(|id, _| seen.contains(id));
    pools.feet[1].retain(|id, _| seen.contains(id));

    // Lazy-spawn / dynamically rebuild cutaway interior meshes when player_floor or structural revision changes.
    if let Some(iv) = interiors_vis.as_deref_mut() {
        if let Some(active_idx) = play.sim.cutaway_interior {
            if let Some(intr) = play.sim.interiors.get(active_idx) {
                let want_floor = if play.sim.active_interior == Some(active_idx) {
                    play.sim.player_floor
                } else {
                    0
                };
                let want_rev = intr.revision;
                let furnished = (intr.loots.first().is_some_and(|l| l.searched), intr.stove_fuel_s > 0.);
                let stale = iv
                    .spawned
                    .get(&active_idx)
                    .is_none_or(|v| v.floor_built != want_floor || v.revision != want_rev || v.furnished != furnished);
                if stale {
                    if let Some(old) = iv.spawned.remove(&active_idx) {
                        commands.entity(old.static_solid).despawn();
                        for e in [old.window_glass, old.window_boards, old.curtains, old.barricade_front, old.barricade_back]
                            .into_iter()
                            .flatten()
                        {
                            commands.entity(e).despawn();
                        }
                    }
                    let im = intr.build_mesh_for_floor(want_floor);
                    let static_solid = commands
                        .spawn((
                            Mesh3d(meshes.add(to_mesh(&im.static_solid))),
                            MeshMaterial3d(mats.matte.clone()),
                            Visibility::Hidden,
                            InteriorPart,
                        ))
                        .id();
                    let spawn_opt = |commands: &mut Commands,
                                     meshes: &mut Assets<Mesh>,
                                     soup: &Soup,
                                     mat: &Handle<StandardMaterial>|
                     -> Option<Entity> {
                        (soup.triangles() > 0).then(|| {
                            commands
                                .spawn((
                                    Mesh3d(meshes.add(to_mesh(soup))),
                                    MeshMaterial3d(mat.clone()),
                                    Visibility::Hidden,
                                    InteriorPart,
                                ))
                                .id()
                        })
                    };
                    let window_glass = spawn_opt(&mut commands, &mut meshes, &im.window_glass, &mats.glass);
                    let window_boards = spawn_opt(&mut commands, &mut meshes, &im.window_boards, &mats.matte);
                    let curtains = spawn_opt(&mut commands, &mut meshes, &im.curtains, &mats.matte);
                    let barricade_front = spawn_opt(&mut commands, &mut meshes, &im.barricade_front, &mats.matte);
                    let barricade_back = spawn_opt(&mut commands, &mut meshes, &im.barricade_back, &mats.matte);
                    iv.spawned.insert(
                        active_idx,
                        InteriorVisualSet {
                            static_solid,
                            window_glass,
                            window_boards,
                            curtains,
                            barricade_front,
                            barricade_back,
                            floor_built: want_floor,
                            revision: want_rev,
                            furnished,
                        },
                    );
                }
            }
        }
        let set_v = |q: &mut Query<&mut Visibility, (With<InteriorPart>, Without<PooledActor>, Without<PedActor>, Without<IndoorLightKind>, Without<FlashlightSpot>)>, e: Entity, show: bool| {
            if let Ok(mut v) = q.get_mut(e) {
                let target = if show { Visibility::Inherited } else { Visibility::Hidden };
                if *v != target {
                    *v = target;
                }
            }
        };
        for (&idx, vis_set) in &iv.spawned {
            let Some(intr) = play.sim.interiors.get(idx) else { continue };
            let show = play.sim.cutaway_interior == Some(idx);
            set_v(&mut intr_vis_q, vis_set.static_solid, show);
            if let Some(e) = vis_set.window_glass {
                set_v(&mut intr_vis_q, e, show && intr.windows.iter().any(|w| !w.broken && !w.boarded));
            }
            if let Some(e) = vis_set.window_boards {
                set_v(&mut intr_vis_q, e, show && intr.windows.iter().any(|w| w.boarded));
            }
            if let Some(e) = vis_set.curtains {
                set_v(&mut intr_vis_q, e, show && intr.curtains_closed);
            }
            if let Some(e) = vis_set.barricade_front {
                set_v(&mut intr_vis_q, e, show && intr.front_door.barricade_hp > 0.0);
            }
            if let Some(e) = vis_set.barricade_back {
                set_v(&mut intr_vis_q, e, show && intr.back_door.as_ref().is_some_and(|b| b.barricade_hp > 0.0));
            }
        }
    }

    // Pooled indoor NPCs, searchable loot counter rings & stairwell marker inside cutaway_interior.
    seen.clear();
    let mut seen_loots = HashSet::new();
    let mut stair_tf = None;
    let active_intr_floor = play
        .sim
        .cutaway_interior
        .map(|ci| if play.sim.active_interior == Some(ci) { play.sim.player_floor } else { 0 })
        .unwrap_or(0);
    if let Some(idx) = play.sim.cutaway_interior {
        if let Some(intr) = play.sim.interiors.get(idx) {
            let _ = heihe;
            if active_intr_floor == 0 {
                for npc in &intr.npcs {
                    let variant = 10 + (npc.id % 5) as u8;
                    if let Some(h) = atlas.meshes.get(&AtlasKey { role: Role::Civilian, variant, anim: AnimState::Idle, frame: 0 }) {
                        let tf = Transform::from_xyz(npc.at.x, 0.07, -npc.at.y)
                            .with_rotation(Quat::from_rotation_y(npc.facing + std::f32::consts::FRAC_PI_2));
                        upsert_pooled(&mut commands, &mut pools.room_npcs, &mut pool_q, npc.id, h.mesh.clone(), &h.skin, tf, &mut seen);
                    }
                }
                for loot in &intr.loots {
                    if !loot.searched || play.sim.district.shelf(sim::district::Place::Shelf(idx,active_intr_floor,loot.id)).is_some_and(|items|items.iter().any(|&n|n>0)) {
                        let tf = Transform::from_xyz(loot.at.x, 0.08, -loot.at.y).with_scale(Vec3::splat(0.42));
                        upsert_pooled(&mut commands, &mut pools.room_loots, &mut pool_q, loot.id, atlas.ring_mesh.clone(), &atlas.ring_mat, tf, &mut seen_loots);
                    }
                }
                if let Some(at)=sim::district::fridge_handle(intr) {
                     let stored=play.sim.district.shelf(sim::district::Place::Chiller(idx)).is_some_and(|items|items.iter().any(|&n|n>0));
                     if stored || (!intr.gone.contains(&1) && !intr.loots[0].searched) {
                         let tf=Transform::from_xyz(at.x,0.145,-at.y).with_scale(Vec3::splat(0.38));
                         upsert_pooled(&mut commands,&mut pools.room_loots,&mut pool_q,1_900_000 + idx as u32,atlas.ring_mesh.clone(),&atlas.ring_mat,tf,&mut seen_loots);
                     }
                 }
                 if let Some(lk) = intr.locker_at {
                    let st = &intr.stash;
                    if st.food + st.water + st.bandage + st.warmer + st.ammo + st.scrap + st.coal > 0 {
                        let tf = Transform::from_xyz(lk.x, 0.08, -lk.y).with_scale(Vec3::splat(0.46));
                        upsert_pooled(&mut commands, &mut pools.room_loots, &mut pool_q, 99_000 + idx as u32, atlas.ring_mesh.clone(), &atlas.ring_mat, tf, &mut seen_loots);
                    }
                }
            } else if let Some(fl) = intr.floors.get(active_intr_floor as usize) {
                let fy = active_intr_floor as f32 * FLOOR_H + 0.08;
                for loot in &fl.loots {
                    if !loot.searched || play.sim.district.shelf(sim::district::Place::Shelf(idx,active_intr_floor,loot.id)).is_some_and(|items|items.iter().any(|&n|n>0)) {
                        let tf = Transform::from_xyz(loot.at.x, fy, -loot.at.y).with_scale(Vec3::splat(0.42));
                        upsert_pooled(&mut commands, &mut pools.room_loots, &mut pool_q, loot.id + active_intr_floor as u32 * 1_000_000, atlas.ring_mesh.clone(), &atlas.ring_mat, tf, &mut seen_loots);
                    }
                }
            }
            // The neighbours, each in their flat on their floor of the home building.
            if Some(idx) == play.sim.home_index() {
                // Family members keep their own place while the representative is away.
                let hour=sim::clock::time_of_day(play.sim.hour);
                if play.sim.assault_over {
                    for n in play.sim.people.flats.iter().filter(|n|n.at_home()&&n.floor==active_intr_floor) {
                        let Some(anchor)=play.sim.neighbour_at(n) else{continue};
                        let size=n.household.people().saturating_sub(n.man_taken as u8);
                        let cold=n.cold_days>0. || n.heat_days<0.5;
                        for member in 0..size {
                            if member==0 && play.sim.district.away(n.id){continue}
                            let id=sim::people::NPC_BASE+n.id+u32::from(member)*10_000;
                            let seed=(n.id*11+u32::from(member)) as f32;
                            let t=motion::sway(play.sim.sim_time);
                            let shift=if cold || !(6.0..21.0).contains(&hour) {0.0}else{0.21*(t*0.44+seed).sin()};
                            let at=if member==0 {anchor}else{
                                let side=if member==1 {-1.}else{1.};
                                let delta=intr.v.mul((0.87+shift)*side);
                                let p=anchor.add(delta);
                                if !intr.is_slab_intact(n.floor,p)||intr.step_inside_floor(p,0.24,n.floor).dist(p)>0.04 {continue}
                                p
                            };
                            if !intr.is_slab_intact(n.floor,at){continue}
                            let variant=10+(id.wrapping_add(u32::from(member))%5) as u8;
                            let anim=AnimState::Idle;
                            let pace=if n.household.old() || cold{1.16}else{2.07};
                            let frame=((play.sim.sim_time*pace+seed as f64) as u64 % motion::frames(anim) as u64) as u8;
                            if let Some(h)=atlas.meshes.get(&AtlasKey{role:Role::Civilian,variant,anim,frame}) {
                                let focus=if at.dist(play.sim.player_at)<2.5 {play.sim.player_at}
                                    else if member!=0 {anchor}else{intr.stairwell_world()};
                                let d=focus.sub(at);
                                let facing=d.y.atan2(d.x)+0.13*(t*0.51+seed).sin();
                                let tf=Transform::from_xyz(at.x,n.floor as f32*FLOOR_H+0.07,-at.y)
                                    .with_rotation(Quat::from_rotation_y(facing+std::f32::consts::FRAC_PI_2))
                                    .with_scale(Vec3::splat(if member==2{0.78}else if n.household.old(){0.935}else{1.}));
                                upsert_pooled(&mut commands,&mut pools.room_npcs,&mut pool_q,id,h.mesh.clone(),&h.skin,tf,&mut seen);
                            }
                        }
                    }
                }
            }
            if intr.stairs_to(active_intr_floor) || intr.stairs_to(active_intr_floor + 1) {
                let st = intr.stairwell_world();
                stair_tf = Some(Transform::from_xyz(st.x, active_intr_floor as f32 * FLOOR_H + 0.08, -st.y).with_scale(Vec3::splat(0.55)));
            }
        }
    }
    for c in play.sim.district.players.iter().filter_map(|p|p.friend.as_ref()) {
        if c.now.room!=play.sim.active_interior || c.now.floor!=play.sim.player_floor {continue}
        let id=sim::people::NPC_BASE+c.id;
        let variant=10+(id%5) as u8;
        let (anim,phase)=if c.pace>0.05 {(AnimState::Walk,c.phase)}
            else {(AnimState::Idle,(motion::sway(play.sim.sim_time)*1.35).rem_euclid(std::f32::consts::TAU))};
        let frame=(phase/std::f32::consts::TAU*motion::frames(anim) as f32) as u8 % motion::frames(anim);
        if let Some(h)=atlas.meshes.get(&AtlasKey{role:Role::Civilian,variant,anim,frame}) {
            let p=c.now.at;
            let y=if c.now.room.is_some(){c.now.floor as f32*FLOOR_H+0.07}else{surface.at(p)};
            let old=play.sim.people.flats.iter().any(|n| n.id==c.id && n.household.old());
            let tf=Transform::from_xyz(p.x,y,-p.y).with_rotation(Quat::from_rotation_y(c.yaw+std::f32::consts::FRAC_PI_2))
                .with_scale(Vec3::splat(if old{0.935}else{1.}));
            upsert_pooled(&mut commands,&mut pools.room_npcs,&mut pool_q,id,h.mesh.clone(),&h.skin,tf,&mut seen);
        }
    }
    // The morning market's sellers out on the street, each behind a table,
    // while it trades.
    let mut seen_tables = HashSet::new();
    if play.sim.market_trading() {
        for (k, (_, at)) in play.sim.market.stalls.iter().enumerate() {
            let id = sim::money::NPC_BASE + k as u32;
            let facing = play.sim.market.facing.get(k).copied().unwrap_or(0.0);
            let variant = 10 + (id % 5) as u8;
            if let Some(h) = atlas.meshes.get(&AtlasKey { role: Role::Civilian, variant, anim: AnimState::Idle, frame: 0 }) {
                let tf = Transform::from_xyz(at.x, lie.at(&surface, *at), -at.y).with_rotation(Quat::from_rotation_y(facing + std::f32::consts::FRAC_PI_2));
                upsert_pooled(&mut commands, &mut pools.room_npcs, &mut pool_q, id, h.mesh.clone(), &h.skin, tf, &mut seen);
            }
            let front = at.add(P2::new(facing.cos(), facing.sin()).mul(0.85));
            let tf = Transform::from_xyz(front.x, lie.at(&surface, front), -front.y).with_rotation(Quat::from_rotation_y(facing + std::f32::consts::FRAC_PI_2));
            if let Some((mesh, skin)) = models.prop("stall", models::Wear::Whole) {
                upsert_pooled(&mut commands, &mut pools.market_tables, &mut pool_q, id, mesh, &skin, tf, &mut seen_tables);
            }
        }
    }
    prune_pool(&mut commands, &mut pools.market_tables, &seen_tables);
    prune_pool(&mut commands, &mut pools.room_npcs, &seen);
    prune_pool(&mut commands, &mut pools.room_loots, &seen_loots);
    upsert_slot(&mut commands, &mut pools.stair_ring, &mut pool_q, atlas.ring_mesh.clone(), &atlas.ring_mat, stair_tf);

    // Update pooled indoor, directional spotlight & fog-reactive flashlight beams aligned with active floor.
    let active_intr = play.sim.cutaway_interior.and_then(|i| play.sim.interiors.get(i));
    let light_base_y = active_intr_floor as f32 * FLOOR_H;
    let fl_base_y = light_base_y + vault_hop_y(play.sim.player_vault_t);
    let fl_on = play.sim.flashlight_on && !play.sim.dead && !play.sim.sleeping;
    let (bright_mul, range_mul) = play.sim.flashlight_illumination_scale();
    let fog = play.sim.fog_density.clamp(0.0, 1.0);
    let beam_yaw = if play.cursor_world.is_some() { play.flashlight_yaw } else { play.sim.player_facing };
    let fwd = P2::new(beam_yaw.cos(), beam_yaw.sin());
    // Reuse these positions for light and smoke. Looking up a building
    // footprint is unnecessary for all the flats that aren't on fire.
    let fires: Vec<_> = play.sim.interiors.iter().enumerate().filter_map(|(i, intr)| {
        if !intr.burning() || play.sim.player_at.dist(intr.origin) > 180.0 {
            return None;
        }
        let inside = play.sim.cutaway_interior == Some(i);
        let at = if inside {
            intr.to_world(intr.half_w * 0.43, intr.depth * 0.28)
        } else {
            let floor = intr.floors.iter().position(|f| f.fire.burning()).unwrap_or(0);
            let at = crate::facade::fire_fronts(intr, floor, &heihe.city, &fronts)[0];
            P2::new(at.x, -at.z)
        };
        Some((i, intr, inside, at))
    }).collect();
    for (mut tf, mut pl, mut vis, kind) in &mut lights_q {
        match kind {
            IndoorLightKind::Room => {
                if let Some(intr) = active_intr.filter(|it| !play.sim.blackout && play.sim.hour < sim::survival::BLACKOUT_HOUR && it.kind != sim::interior::InteriorKind::BasementShelter) {
                    let c = intr.to_world(0.0, intr.depth * 0.48);
                    tf.translation = Vec3::new(c.x, light_base_y + 2.7, -c.y);
                    *vis = Visibility::Inherited;
                } else {
                    *vis = Visibility::Hidden;
                }
            }
            IndoorLightKind::Stove => {
                // Share the warm point light instead of adding lights for
                // every fire in the city on a phone.
                if let Some(intr) = active_intr.filter(|r| r.floors[active_intr_floor as usize].fire.burning()) {
                    let at = intr.to_world(intr.half_w * 0.43, intr.depth * 0.28);
                    tf.translation = Vec3::new(at.x, light_base_y + 1.28, -at.y);
                    pl.intensity = (if intr.floors[active_intr_floor as usize].fire.full() { 96_000.0 } else { 36_000.0 })
                        * (1.0 + 0.12 * (time.elapsed_secs() * 9.0).sin());
                    *vis = Visibility::Inherited;
                } else if active_intr.is_none() && !fires.is_empty() {
                    // One glow for the closest burning facade, even when
                    // several storeys have caught. Put it outside the shell.
                    let (_, r, _, at) = fires.iter().min_by(|a, b| {
                        a.3.dist(play.sim.player_at).total_cmp(&b.3.dist(play.sim.player_at))
                    }).unwrap();
                    let p = at.sub(r.v.mul(1.55));
                    let mut count = 0.0;
                    let mut sum = 0.0;
                    for (f, level) in r.floors.iter().enumerate().filter(|(_, level)| level.fire.burning()) {
                        let weight = if level.fire.full() { 1.0 } else { 0.5 };
                        count += weight;
                        sum += weight * f as f32;
                    }
                    tf.translation = Vec3::new(p.x, FLOOR_H * sum / count + 1.6, -p.y);
                    pl.intensity = (78_000.0 * count).min(215_000.0) * (1.0 + 0.13 * (time.elapsed_secs() * 7.1).sin());
                    *vis = Visibility::Inherited;
                } else if active_intr_floor == 0 {
                    pl.intensity = 56_000.0;
                    if let Some(st) = active_intr.filter(|it| it.stove_fuel_s > 0.0).and_then(|it| it.stove_at) {
                        tf.translation = Vec3::new(st.x, 0.85, -st.y);
                        *vis = Visibility::Inherited;
                    } else {
                        *vis = Visibility::Hidden;
                    }
                } else {
                    *vis = Visibility::Hidden;
                }
            }
            IndoorLightKind::Flashlight => {
                if fl_on {
                    let ahead = play.sim.player_at.add(fwd.mul(2.4 + 2.6 * fog));
                    tf.translation = Vec3::new(ahead.x, fl_base_y + 1.55 + 0.45 * fog, -ahead.y);
                    pl.intensity = 55_000.0 * bright_mul + 220_000.0 * fog;
                    pl.range = 14.0 * range_mul + 12.0 * fog;
                    *vis = Visibility::Inherited;
                } else {
                    *vis = Visibility::Hidden;
                }
            }
            IndoorLightKind::FlashlightBounce => {
                if fl_on && fog >= 0.08 && play.sim.active_interior.is_none() {
                    let ahead = play.sim.player_at.add(fwd.mul(6.8 + 4.5 * fog));
                    tf.translation = Vec3::new(ahead.x, fl_base_y + 1.9, -ahead.y);
                    pl.intensity = 320_000.0 * fog;
                    pl.range = 22.0 + 16.0 * fog;
                    *vis = Visibility::Inherited;
                } else {
                    *vis = Visibility::Hidden;
                }
            }
        }
    }

    let fl_origin = Vec3::new(play.sim.player_at.x + fwd.x * 0.45, fl_base_y + 1.38, -(play.sim.player_at.y + fwd.y * 0.45));
    let fl_aim = Vec3::new(play.sim.player_at.x + fwd.x * 13.0, fl_base_y + 0.15, -(play.sim.player_at.y + fwd.y * 13.0));
    for (mut tf, mut sp, mut vis) in &mut spot_q {
        if fl_on {
            *tf = Transform::from_translation(fl_origin).looking_at(fl_aim, Vec3::Y);
            sp.intensity = 650_000.0 * bright_mul;
            sp.range = 30.0 * range_mul;
            sp.inner_angle = 0.22 + 0.12 * fog;
            sp.outer_angle = 0.44 + 0.18 * fog;
            *vis = Visibility::Inherited;
        } else {
            *vis = Visibility::Hidden;
        }
    }

    if last_beam_fog.is_none_or(|prev| (fog - prev).abs() > 0.02) {
        *last_beam_fog = Some(fog);
        if let Some(mut bm) = materials.get_mut(&atlas.flashlight_beam_mat) {
            bm.base_color = Color::srgba(0.28 + 0.40 * fog, 0.34 + 0.44 * fog, 0.42 + 0.46 * fog, 1.0);
        }
        if let Some(mut hm) = materials.get_mut(&atlas.flashlight_halo_mat) {
            hm.base_color = Color::srgba(0.22 * fog, 0.28 * fog, 0.36 * fog, 1.0);
        }
    }

    let (beam_tf, halo_tf, bulb_tf) = if fl_on {
        let base_rot = Transform::from_translation(fl_origin).looking_at(fl_aim, Vec3::Y);
        let beam_len = 11.5 * range_mul;
        let beam_r = 2.4 + 2.6 * fog;
        let beam = base_rot.with_scale(Vec3::new(beam_r, beam_r, beam_len));
        let halo = if fog >= 0.08 {
            let halo_len = 13.5 + 11.5 * fog;
            let halo_r = 4.6 + 4.4 * fog;
            Some(base_rot.with_scale(Vec3::new(halo_r, halo_r, halo_len)))
        } else {
            None
        };
        (Some(beam), halo, Some(Transform::from_translation(fl_origin)))
    } else {
        (None, None, None)
    };
    upsert_slot(&mut commands, &mut pools.flashlight_beam, &mut pool_q, atlas.flashlight_beam_mesh.clone(), &atlas.flashlight_beam_mat, beam_tf);
    upsert_slot(&mut commands, &mut pools.flashlight_halo, &mut pool_q, atlas.flashlight_beam_mesh.clone(), &atlas.flashlight_halo_mat, halo_tf);
    upsert_slot(&mut commands, &mut pools.flashlight_bulb, &mut pool_q, atlas.flashlight_bulb_mesh.clone(), &atlas.flashlight_bulb_mat, bulb_tf);

    // Live hinged doors & cotton curtains within 48m of player (capped to closest 48 doors).
    let mut near_doors: Vec<(f32, u32, &sim::interior::RoomDoor)> = Vec::new();
    for (intr_idx, intr) in play.sim.interiors.iter().enumerate() {
        if (intr.origin.x - play.sim.player_at.x).abs() > 54.0 || (intr.origin.y - play.sim.player_at.y).abs() > 54.0 {
            continue;
        }
        let base_k = (intr_idx as u32) * 4;
        for (slot, door_opt) in [
            (0u32, Some(&intr.front_door)),
            (1u32, intr.back_door.as_ref()),
            (2u32, intr.inner_door.as_ref()),
        ] {
            if let Some(d) = door_opt {
                if !d.destroyed {
                    let dist = d.at.dist(play.sim.player_at);
                    if dist <= 48.0 {
                        near_doors.push((dist, base_k + slot, d));
                    }
                }
            }
        }
    }
    near_doors.sort_by(|a, b| a.0.total_cmp(&b.0));
    near_doors.truncate(48);
    let mut seen_doors = HashSet::new();
    for (_, key, door) in near_doors {
        let door_yaw = door.dir.y.atan2(door.dir.x);
        let scale_x = door.width / 1.4;
        let (mesh_h, tf) = if door.style == DoorStyle::CottonCurtain {
            let m = if door.open {
                atlas.curtain_open_mesh.clone()
            } else {
                atlas.curtain_closed_mesh.clone()
            };
            let t = Transform::from_xyz(door.at.x, 0.0, -door.at.y)
                .with_rotation(Quat::from_rotation_y(door_yaw))
                .with_scale(Vec3::new(scale_x, 1.0, 1.0));
            (m, t)
        } else {
            let mi = match door.style {
                DoorStyle::ShopGlass => 1,
                DoorStyle::SteelSecurity => 2,
                _ => 3,
            };
            let hinge = door.at.sub(door.dir.mul(door.width * 0.5));
            let cross_in = door.dir.x * (-door.out.y) - door.dir.y * (-door.out.x);
            let swing = if door.open {
                if cross_in >= 0.0 { 1.48 } else { -1.48 }
            } else {
                0.0
            };
            let t = Transform::from_xyz(hinge.x, 0.0, -hinge.y)
                .with_rotation(Quat::from_rotation_y(door_yaw + swing))
                .with_scale(Vec3::new(scale_x, 1.0, 1.0));
            (atlas.door_meshes[mi].clone(), t)
        };
        upsert_pooled(&mut commands, &mut pools.live_doors, &mut pool_q, key, mesh_h, &mats.matte, tf, &mut seen_doors);
    }
    prune_pool(&mut commands, &mut pools.live_doors, &seen_doors);

    seen.clear();
    for c in &play.sim.caches {
        if !c.collected && play.sim.hour >= c.unlock_hour {
            let tf = Transform::from_xyz(c.at.x, lie.at(&surface, c.at), -c.at.y).with_rotation(Quat::from_rotation_y(c.id as f32 * 1.9));
            if let Some((mesh, skin)) = models.prop("crate", models::Wear::Whole) {
                upsert_pooled(&mut commands, &mut pools.caches, &mut pool_q, c.id, mesh, &skin, tf, &mut seen);
            }
        }
    }
    prune_pool(&mut commands, &mut pools.caches, &seen);

    seen.clear();
    for (di, d) in play.sim.drops.iter().enumerate() {
        if !d.taken {
            let tf = Transform::from_xyz(d.at.x, lie.at(&surface, d.at), -d.at.y).with_rotation(Quat::from_rotation_y(di as f32 * 2.4));
            if let Some((mesh, skin)) = models.prop("pack", models::Wear::Whole) {
                upsert_pooled(&mut commands, &mut pools.drops, &mut pool_q, di as u32, mesh, &skin, tf, &mut seen);
            }
        }
    }
    prune_pool(&mut commands, &mut pools.drops, &seen);

    seen.clear();
    for tr in &play.sim.tracks {
        let yaw = tr.dir.y.atan2(tr.dir.x);
        let fade = (1.0 - tr.age / 120.0).clamp(0.35, 1.0);
        if tr.is_vehicle {
            let y=pools.tracks.get(&tr.id).filter(|_| !surface.is_changed())
                .and_then(|e|pool_q.get(*e).ok()).map(|(tf,..)|tf.translation.y)
                .unwrap_or_else(||surface.at(tr.at)+0.009);
            let tf = Transform::from_xyz(tr.at.x, y, -tr.at.y)
                .with_rotation(Quat::from_rotation_y(yaw + std::f32::consts::FRAC_PI_2))
                .with_scale(Vec3::new(1.0, 1.0, fade));
            upsert_pooled(&mut commands, &mut pools.tracks, &mut pool_q, tr.id, atlas.veh_track_mesh.clone(), &mats.matte, tf, &mut seen);
        } else {
            // Detailed prints temporarily replace the coarse simulation marker.
                // On reload the original history is still available, including remote tracks.
                if tr.by_player && walkers.iter().any(|v| v.trail.covers(tr.at, play.sim.sim_time - tr.age as f64)) {
                    continue;
                }
                let side = if tr.id % 2 == 0 { 0.14 } else { -0.14 };
            let perp = P2::new(-tr.dir.y, tr.dir.x);
            let pos = tr.at.add(perp.mul(side));
            // Footprints fade in place. Reuse the exact sample only while
            // both the terrain and the track match, including after load.
            let height = pools.tracks.get(&tr.id)
                .and_then(|&e| pool_q.get(e).ok())
                .filter(|(tf, mesh, ..)| !surface.is_changed() && mesh.0 == atlas.track_mesh
                    && tf.translation.x == pos.x && tf.translation.z == -pos.y)
                .map_or_else(|| surface.at(pos) + 0.009, |(tf, ..)| tf.translation.y);
            let tf = Transform::from_xyz(pos.x, height, -pos.y)
                .with_rotation(Quat::from_rotation_y(yaw + std::f32::consts::FRAC_PI_2))
                .with_scale(Vec3::new(fade, 1.0, fade));
            upsert_pooled(&mut commands, &mut pools.tracks, &mut pool_q, tr.id, atlas.track_mesh.clone(), &mats.matte, tf, &mut seen);
        }
    }
    prune_pool(&mut commands, &mut pools.tracks, &seen);

    seen.clear();
    let mut seen_sprays = HashSet::new();
    for c in &play.sim.craters {
        // The pit is painted for the one side it is seen from, so it is never turned.
        let size = c.radius * 0.8;
        let y = lie.over(&surface, c.at, size);
        let tf = Transform::from_xyz(c.at.x, y + 0.022, -c.at.y).with_scale(Vec3::splat(size));
        let mesh = &atlas.crater_meshes[c.id as usize % atlas.crater_meshes.len()];
        upsert_pooled(&mut commands, &mut pools.craters, &mut pool_q, c.id, mesh.clone(), &mats.matte, tf, &mut seen);
        let laid = lie.spoil.entry(c.id).or_insert_with(|| {
            let ground = snow::Patch::over(&surface, c.at, size * scars::SPOIL_REACH);
            meshes.add(atlas.spoil.laid(c.at, c.id as f32 * 2.399, size, |p| ground.at(p) + 0.014))
        });
        let fresh = !pools.sprays.contains_key(&c.id);
        upsert_pooled(&mut commands, &mut pools.sprays, &mut pool_q, c.id, laid.clone(), &atlas.stain_mat, Transform::from_xyz(c.at.x, 0.0, -c.at.y), &mut seen_sprays);
        if let Some(&e) = pools.sprays.get(&c.id).filter(|_| fresh) {
            commands.entity(e).insert(bevy::light::NotShadowCaster);
        }
    }
    lie.spoil.retain(|id, _| seen_sprays.contains(id));
    prune_pool(&mut commands, &mut pools.craters, &seen);
    prune_pool(&mut commands, &mut pools.sprays, &seen_sprays);

    seen.clear();
    let mut seen_wtur = HashSet::new();
    let mut seen_wwhl = HashSet::new();
    for w in &play.sim.wrecks {
        use sim::armour::Ending;
        // Left by its crew it stands there whole; the others are burnt black.
        let stands = w.ending == Ending::Left;
        let wear = if stands { models::Wear::Whole } else { models::Wear::Burnt };
        let Some((hull_mesh, turret_mesh, skin)) = models.vehicle(w.kind, wear) else { continue };
        let (sunk, pitch, roll) = if stands { (0.0, 0.0, 0.0) } else { (-0.05, 0.04, 0.06) };
        let ground = lie.at(&surface, w.at);
        let hull_tf = Transform::from_xyz(w.at.x, ground + sunk, -w.at.y)
            .with_rotation(Quat::from_euler(EulerRot::YXZ, w.hull_yaw + std::f32::consts::FRAC_PI_2, pitch, roll));
        upsert_pooled(&mut commands, &mut pools.wrecks_hull, &mut pool_q, w.id, hull_mesh.clone(), skin, hull_tf, &mut seen);

        let turret_y = w.kind.turret_mount_y();
        let shape = sim::armour::shape(w.kind);
        let turret_tf = if w.ending == Ending::Ammo {
            // Its ammunition went: the turret lies beside it, on its roof.
            let side = if w.id % 2 == 0 { 1.0 } else { -1.0 };
            let a = w.hull_yaw + side * (1.25 + (w.id % 5) as f32 * 0.2);
            let p = w.at.add(P2::new(a.cos(), a.sin()).mul(3.7));
            Transform::from_xyz(p.x, lie.at(&surface, p) + (shape.turret.y1 - shape.turret.y0) * 0.92, -p.y)
                .with_rotation(Quat::from_euler(EulerRot::YXZ, w.turret_yaw + 2.2 * side, 0.10, std::f32::consts::PI - 0.22))
        } else if stands {
            hull_tf.mul_transform(Transform::from_xyz(0.0, turret_y, 0.0).with_rotation(Quat::from_rotation_y(w.turret_yaw - w.hull_yaw)))
        } else {
            Transform::from_xyz(w.at.x, ground + turret_y - 0.04, -w.at.y)
                .with_rotation(Quat::from_euler(EulerRot::YXZ, w.turret_yaw + std::f32::consts::FRAC_PI_2 + 0.3, -0.06, 0.05))
        };
        upsert_pooled(&mut commands, &mut pools.wrecks_turret, &mut pool_q, w.id, turret_mesh.clone(), skin, turret_tf, &mut seen_wtur);

        if w.smoke_ttl > 0.0 && w.at.dist(play.sim.player_at) <= SMOKE_M {
            let at = Vec3::new(w.at.x, ground + shape.hull.y1 - 0.2, -w.at.y);
            puffs.fire(at, 1.5, w.id);
            puffs.column(at + Vec3::Y * 0.7, 1.5, 13.0, puffs::SOOT, w.id);
        }
        if stands {
            continue;
        }
        // A wheel thrown clear of it.
        let about = w.id as f32 * 2.4;
        let (ahead, right) = (about.cos() * (shape.hull.z1 + 1.4), about.sin() * (shape.hull.x + 1.4));
        let (s, c) = w.hull_yaw.sin_cos();
        let at = w.at.add(P2::new(c * ahead + s * right, s * ahead - c * right));
        if let Some((mesh, skin)) = models.prop(models::wheel_of(w.kind), models::Wear::Burnt) {
            let tf = Transform::from_xyz(at.x, lie.at(&surface, at), -at.y).with_rotation(Quat::from_euler(EulerRot::XYZ, 0.05, about, 0.04));
            upsert_pooled(&mut commands, &mut pools.wrecks_wheel, &mut pool_q, w.id, mesh, &skin, tf, &mut seen_wwhl);
        }
    }
    prune_pool(&mut commands, &mut pools.wrecks_hull, &seen);
    prune_pool(&mut commands, &mut pools.wrecks_turret, &seen_wtur);
    prune_pool(&mut commands, &mut pools.wrecks_wheel, &seen_wwhl);

    for sc in &play.sim.smoke_clouds {
        puffs.cloud(Vec3::new(sc.at.x, lie.at(&surface, sc.at), -sc.at.y), sc.radius, sc.ttl, sc.dark, sc.id);
    }

    // Above the cutaway, hide higher floors rather than drawing them over the hero.
    for (i, intr, inside, at) in fires {
        for (f, level) in intr.floors.iter().enumerate() {
            if !level.fire.burning() || (inside && f > active_intr_floor as usize) {
                continue;
            }
            let key = i as u32 * 256 + f as u32;
            let size = if level.fire.full() { 2.3 } else { 1.3 };
            if inside {
                let at = Vec3::new(at.x, f as f32 * FLOOR_H + 0.10, -at.y);
                puffs.fire(at, size, key);
                puffs.column(at + Vec3::Y * size * 0.55, size * 0.42, 2.6, puffs::SOOT, key);
                continue;
            }
            // Out of the windows of each storey, or of the balconies before them; out of
            // one only while it is small.
            let windows = crate::facade::fire_fronts(intr, f, &heihe.city, &fronts);
            let some = if level.fire.full() { 3 } else { 1 };
            for (j, at) in windows.into_iter().take(some).enumerate() {
                let key = key + j as u32 * 64;
                let size = size * if j == 0 { 1.0 } else { 0.8 };
                puffs.fire(at, size, key);
                puffs.column(at + Vec3::Y * size * 0.55, size * 0.42, 8.0, puffs::SOOT, key);
            }
        }
    }

    seen.clear();
    for b in &play.sim.blood_marks {
        let fade = (1.0 - b.age / 160.0).clamp(0.45, 1.0);
        let tf = Transform::from_xyz(b.at.x, lie.at(&surface, b.at) + 0.012, -b.at.y)
            .with_rotation(Quat::from_rotation_y(b.yaw + std::f32::consts::FRAC_PI_2))
            .with_scale(Vec3::new(fade, 1.0, fade));
        let fresh = !pools.blood_marks.contains_key(&b.id);
        upsert_pooled(&mut commands, &mut pools.blood_marks, &mut pool_q, b.id, atlas.blood_mesh.clone(), &atlas.stain_mat, tf, &mut seen);
        if let Some(&e) = pools.blood_marks.get(&b.id).filter(|_| fresh) {
            commands.entity(e).insert(bevy::light::NotShadowCaster);
        }
    }
    prune_pool(&mut commands, &mut pools.blood_marks, &seen);

    seen.clear();
    for g in &play.sim.grenades {
        let u = (g.flight_t / g.flight_dur.max(0.05)).clamp(0.0, 1.0);
        let arc_y = g.floor as f32 * FLOOR_H + 0.12 + (u * std::f32::consts::PI).sin() * 2.8;
        let tf = Transform::from_xyz(g.at.x, arc_y, -g.at.y)
            .with_rotation(Quat::from_euler(EulerRot::XYZ, u * 8.0, g.id as f32, u * 5.0));
        if let Some((mesh, skin)) = models.prop("grenade", models::Wear::Whole) {
            upsert_pooled(&mut commands, &mut pools.grenades, &mut pool_q, g.id, mesh, &skin, tf, &mut seen);
        }
    }
    prune_pool(&mut commands, &mut pools.grenades, &seen);

    for t in &play.sim.tanks {
        // The engine smokes when it has stopped it, and when it is on fire.
        let engine = t.hurt.stopped && !t.hurt.track;
        let burning = t.hurt.fire_s > 0.0;
        if t.hp > 0.0 && (engine || burning || t.hp < t.kind.max_hp() * 0.45) && t.at.dist(play.sim.player_at) <= SMOKE_M {
            let tail = if engine || burning { engine_at(t) } else { t.at };
            let at = Vec3::new(tail.x, sim::armour::shape(t.kind).hull.y1 - 0.05, -tail.y);
            if burning {
                puffs.fire(at, 1.25, t.id);
            }
            let (size, high, tint) = if burning { (1.1, 9.0, puffs::SOOT) } else { (0.7, 4.5, puffs::GREY) };
            puffs.column(at + Vec3::Y * 0.4, size, high, tint, t.id);
        }
    }

    if pools.barricades.len() > play.sim.barricades.len() {
        for (e, ..) in pools.barricades.drain(play.sim.barricades.len()..) {
            commands.entity(e).despawn();
        }
    }
    for (bi, b) in play.sim.barricades.iter().enumerate() {
        let (model, wear, about) = models::barricade(b.kind);
        let ground = lie.at(&surface, b.at);
        let mut tf = Transform::from_xyz(b.at.x, ground, -b.at.y)
            .with_rotation(Quat::from_rotation_y(b.yaw + std::f32::consts::FRAC_PI_2 + about));
        if b.shoved {
            // A tank has been over it.
            tf = tf.with_rotation(Quat::from_euler(EulerRot::YXZ, b.yaw + std::f32::consts::FRAC_PI_2 + about + 0.6, 0.16, 0.24));
            tf.translation.y = ground - 0.10;
        }
        if b.kind == BarricadeKind::FireBarrel && !b.shoved && b.at.dist(play.sim.player_at) <= SMOKE_M {
            puffs.fire(Vec3::new(b.at.x, ground + 0.80, -b.at.y), 0.52, 0x4000_0000 + bi as u32);
            puffs.column(Vec3::new(b.at.x, ground + 1.35, -b.at.y), 0.30, 2.6, puffs::GREY, 0x4000_0000 + bi as u32);
        }
        // Neither what burns nor what has burnt has snow lying on it.
        let snowy = models.winter() && !matches!(b.kind, BarricadeKind::FireBarrel | BarricadeKind::DeadCar);
        if pools.barricades.get(bi).is_some_and(|p| (p.1, p.2) == (b.kind, snowy)) {
            if let Ok((mut t, _, _, mut v)) = pool_q.get_mut(pools.barricades[bi].0) {
                t.set_if_neq(tf);
                v.set_if_neq(Visibility::Inherited);
            }
            continue;
        }
        let Some((mesh, skin)) = models.prop(model, wear) else { continue };
        if bi < pools.barricades.len() {
            commands.entity(pools.barricades[bi].0).despawn();
        }
        let mut made = commands.spawn((Mesh3d(mesh), MeshMaterial3d(skin.clone()), tf, PooledActor));
        if b.kind == BarricadeKind::FireBarrel {
            made.with_child((
                PointLight { color: Color::srgb(1.0, 0.45, 0.12), intensity: 48_000.0, range: 13.0, shadow_maps_enabled: false, ..default() },
                Transform::from_xyz(0.0, 1.15, 0.0),
            ));
        }
        if let Some(lies) = models.mesh(model, "snow").filter(|_| snowy) {
            made.with_child((Mesh3d(lies.clone()), MeshMaterial3d(skin)));
        }
        let e = (made.id(), b.kind, snowy);
        match pools.barricades.get_mut(bi) {
            Some(p) => *p = e,
            None => pools.barricades.push(e),
        }
    }

    // A racing quad flies nose down, the way it is going; a Lancet falls on its mark.
    let flying = |at: P2, height: f32, to: P2, dip: f32| {
        let d = to.sub(at);
        let yaw = if d.len() > 0.1 { d.y.atan2(d.x) } else { 0.0 };
        Transform::from_xyz(at.x, height, -at.y).with_rotation(Quat::from_euler(EulerRot::YXZ, yaw + std::f32::consts::FRAC_PI_2, dip, 0.0))
    };
    let fly = |commands: &mut Commands, slots: &mut [Option<Entity>; 2], pool_q: &mut PoolQuery, name: &str, tf: Option<Transform>| {
        if let Some((mesh, skin)) = models.prop(name, models::Wear::Whole) {
            upsert_slot(commands, &mut slots[0], pool_q, mesh, &skin, tf);
        }
        if let Some(mesh) = models.mesh(name, "rotor") {
            upsert_slot(commands, &mut slots[1], pool_q, mesh.clone(), &atlas.rotor_mat, tf);
        }
    };
    let drone = &play.sim.drone;
    let drone_tf = drone.active.then(|| flying(drone.at, drone.altitude, play.sim.player_at, 0.0));
    fly(&mut commands, &mut pools.drone, &mut pool_q, "quad", drone_tf);
    let fpv_tf = play.sim.fpv.as_ref().map(|f| flying(f.at, f.height, f.target, 0.42));
    fly(&mut commands, &mut pools.fpv, &mut pool_q, "fpv", fpv_tf);

    let fibre_tf = play.sim.fpv.as_ref().filter(|f| f.fibre_optic).map(|fpv| {
        let a = Vec3::new(fpv.at.x, fpv.height, -fpv.at.y);
        let b = if fpv.origin.dist(fpv.at) >= 2.0 {
            Vec3::new(fpv.origin.x, 2.2, -fpv.origin.y)
        } else {
            Vec3::new(fpv.at.x - 10.0, 2.2, -(fpv.at.y + 80.0))
        };
        let mid = (a + b) * 0.5;
        let len = a.distance(b).max(0.2);
        Transform::from_translation(mid).looking_at(b, Vec3::Y).with_scale(Vec3::new(1.0, 1.0, len))
    });
    upsert_slot(&mut commands, &mut pools.fpv_fibre, &mut pool_q, atlas.fibre_mesh.clone(), &atlas.fibre_mat, fibre_tf);

    let lancet_tf = play.sim.lancet.as_ref().map(|l| flying(l.at, l.height, l.target, l.height.atan2(l.at.dist(l.target)).min(1.2)));
    fly(&mut commands, &mut pools.lancet, &mut pool_q, "lancet", lancet_tf);
    let ours_tf = play.sim.friendly_fpv.as_ref().map(|f| flying(f.at, f.height, f.target, 0.42));
    fly(&mut commands, &mut pools.friendly_fpv, &mut pool_q, "fpv", ours_tf);

    let mut seen_hulls = HashSet::new();
    let mut seen_turrets = HashSet::new();
    let mut seen_lasers = HashSet::new();
    let mut seen_tracks = HashSet::new();
    for t in &play.sim.tanks {
        let Some((hull_mesh, turret_mesh, skin)) = models.vehicle(t.kind, models::Wear::Whole) else { continue };
        let mut hull_tf=pools.rides.entry(t.id).or_default().update(t.at,t.hull_yaw,play.sim.sim_time,&surface);
        if t.hurt.track {
            // Off its track it sits down on that side, and the track lies beside it.
            let shape = sim::armour::shape(t.kind);
            let side = if t.id % 2 == 0 { 1.0 } else { -1.0 };
            let lying = if shape.wheels {
                models.prop("tyre", models::Wear::Whole).map(|(m, s)| (m, s, Transform::from_xyz(side * (shape.gear.x + 0.90), 0.0, 1.1)))
            } else {
                let about = Quat::from_rotation_y(if side < 0.0 { std::f32::consts::PI } else { 0.0 });
                models.prop("loose_track", models::Wear::Whole).map(|(m, s)| (m, s, Transform::from_xyz(side * (shape.gear.x + 0.42), 0.02, 0.6).with_rotation(about)))
            };
            if let Some((mesh, skin, lie)) = lying {
                upsert_pooled(&mut commands, &mut pools.tank_tracks, &mut pool_q, t.id, mesh, &skin, hull_tf.mul_transform(lie), &mut seen_tracks);
            }
            hull_tf = hull_tf.mul_transform(Transform::from_rotation(Quat::from_rotation_z(-side * 0.028)));
        }
        upsert_pooled(&mut commands, &mut pools.tank_hulls, &mut pool_q, t.id, hull_mesh.clone(), skin, hull_tf, &mut seen_hulls);

        let turret_y = t.kind.turret_mount_y();
        let turret_tf=hull_tf.mul_transform(Transform::from_xyz(0.,turret_y,0.)
            .with_rotation(Quat::from_rotation_y(t.turret_yaw-t.hull_yaw)));
        upsert_pooled(&mut commands, &mut pools.tank_turrets, &mut pool_q, t.id, turret_mesh.clone(), skin, turret_tf, &mut seen_turrets);

        if let Some((tgt, tf_floor)) = t.locked_target {
            if t.lock_timer > 0.05 {
                let a = Vec3::new(t.at.x, turret_y + 0.30, -t.at.y);
                let b = Vec3::new(tgt.x, tf_floor as f32 * FLOOR_H + 1.0, -tgt.y);
                let mid = (a + b) * 0.5;
                let len = a.distance(b).max(0.2);
                let laser_tf = Transform::from_translation(mid)
                    .looking_at(b, Vec3::Y)
                    .with_scale(Vec3::new(1.0, 1.0, len));
                let lmat = if t.faction == Faction::Pla { &atlas.pla_laser_mat } else { &atlas.laser_mat };
                upsert_pooled(&mut commands, &mut pools.tank_lasers, &mut pool_q, t.id, atlas.laser_mesh.clone(), lmat, laser_tf, &mut seen_lasers);
            }
        }
    }
    pools.rides.retain(|id,_|seen_hulls.contains(id));
    prune_pool(&mut commands, &mut pools.tank_hulls, &seen_hulls);
    prune_pool(&mut commands, &mut pools.tank_turrets, &seen_turrets);
    prune_pool(&mut commands, &mut pools.tank_lasers, &seen_lasers);
    prune_pool(&mut commands, &mut pools.tank_tracks, &seen_tracks);

    let (ghost, _, ghost_about) = models::barricade(play.sim.selected_barricade);
    let ghost_tf = if play.preview_barricade && !play.sim.dead {
        let target = play.cursor_world.unwrap_or_else(|| {
            play.sim.player_at.add(P2::new(play.sim.player_facing.cos() * 2.6, play.sim.player_facing.sin() * 2.6))
        });
        let delta = target.sub(play.sim.player_at);
        let d = delta.len();
        let spot = if d > 5.5 {
            play.sim.player_at.add(delta.mul(5.5 / d))
        } else if d < 0.4 {
            play.sim.player_at.add(P2::new(play.sim.player_facing.cos() * 2.2, play.sim.player_facing.sin() * 2.2))
        } else {
            target
        };
        let yaw = if d > 0.25 { delta.y.atan2(delta.x) + std::f32::consts::FRAC_PI_2 } else { play.sim.player_facing + std::f32::consts::FRAC_PI_2 };
        Some(Transform::from_xyz(spot.x, lie.at(&surface, spot) + 0.02, -spot.y).with_rotation(Quat::from_rotation_y(yaw + ghost_about)))
    } else {
        None
    };
    if let Some(mesh) = models.mesh(ghost, "body") {
        upsert_slot(&mut commands, &mut pools.ghost_preview, &mut pool_q, mesh.clone(), &atlas.ghost_mat, ghost_tf);
    }

    let mut ring_pos: Option<(P2, f32)> = None;
    for d in &play.sim.doors {
        if !d.searched {
            let dist = d.at.dist(play.sim.player_at);
            if dist <= 18.0 && ring_pos.is_none_or(|(_, best)| dist < best) {
                ring_pos = Some((d.at, dist));
            }
        }
    }
    for c in &play.sim.caches {
        if !c.collected && play.sim.hour >= c.unlock_hour {
            let dist = c.at.dist(play.sim.player_at);
            if dist <= 18.0 && ring_pos.is_none_or(|(_, best)| dist < best) {
                ring_pos = Some((c.at, dist));
            }
        }
    }
    // A ring lies over the highest of the ground it goes round.
    let mut laid = |p: P2, size: f32| Transform::from_xyz(p.x, lie.over(&surface, p, size) + 0.018, -p.y).with_scale(Vec3::splat(size));
    let ring_tf = ring_pos.map(|(p, _)| laid(p, 1.0));
    upsert_slot(&mut commands, &mut pools.door_ring, &mut pool_q, atlas.ring_mesh.clone(), &atlas.ring_mat, ring_tf);

    let entry_tf = if play.sim.active_interior.is_none() {
        play.sim.nearest_enterable_door(play.sim.player_at, 24.0).map(|(_, d_at, d_out)| {
            laid(d_at.lerp(d_out, 0.35), 0.56)
        })
    } else {
        None
    };
    upsert_slot(
        &mut commands,
        &mut pools.entry_ring,
        &mut pool_q,
        atlas.ring_mesh.clone(),
        &atlas.entry_ring_mat,
        entry_tf,
    );

    // White circular selection rings under friendly militia + command destination ring.
    let mut seen_m_rings = HashSet::new();
    for m in &play.sim.militia {
        if m.hp > 0.0 {
            let tf = if m.floor > 0
                || play.sim.interiors.iter().any(|it| {
                    (it.origin.x - m.at.x).abs() < 18.0 && (it.origin.y - m.at.y).abs() < 18.0 && it.contains(m.at)
                })
            {
                Transform::from_xyz(m.at.x, m.floor as f32 * FLOOR_H + 0.09, -m.at.y).with_scale(Vec3::splat(0.95))
            } else {
                laid(m.at, 0.95)
            };
            upsert_pooled(
                &mut commands,
                &mut pools.militia_rings,
                &mut pool_q,
                m.id,
                atlas.circle_ring_mesh.clone(),
                &atlas.white_ring_mat,
                tf,
                &mut seen_m_rings,
            );
        }
    }
    prune_pool(&mut commands, &mut pools.militia_rings, &seen_m_rings);

    // A blue silhouette when player or friendly militia take cover underneath a TarpDugout.
    let mut seen_xray = HashSet::new();
    if !play.sim.dead && play.sim.under_tarp_dugout(play.sim.player_at) {
        let variant = u8::from(play.sim.body.coat_bonus > 0.0) | (u8::from(play.sim.inv.has_rifle) << 1);
        if let Some(h) = atlas.meshes.get(&AtlasKey { role: Role::Civilian, variant, anim: AnimState::Crouch, frame: 0 }) {
            let tf = Transform::from_xyz(play.sim.player_at.x, 1.88, -play.sim.player_at.y)
                .with_rotation(Quat::from_rotation_y(play.sim.player_facing + std::f32::consts::FRAC_PI_2))
                .with_scale(Vec3::splat(1.02));
            upsert_pooled(&mut commands, &mut pools.xray_silhouettes, &mut pool_q, 0, h.mesh.clone(), &atlas.xray_mat, tf, &mut seen_xray);
        }
    }
    for (mi, m) in play.sim.militia.iter().enumerate() {
        if m.hp > 0.0 && play.sim.under_tarp_dugout(m.at) {
            let xanim = if m.downed { AnimState::Prone } else { AnimState::Crouch };
            if let Some(h) = atlas.meshes.get(&AtlasKey { role: Role::Militia, variant: (mi % 4) as u8, anim: xanim, frame: 0 }) {
                let tf = Transform::from_xyz(m.at.x, 1.88, -m.at.y)
                    .with_rotation(Quat::from_rotation_y(m.facing + std::f32::consts::FRAC_PI_2))
                    .with_scale(Vec3::splat(1.02));
                upsert_pooled(&mut commands, &mut pools.xray_silhouettes, &mut pool_q, m.id, h.mesh.clone(), &atlas.xray_mat, tf, &mut seen_xray);
            }
        }
    }
    prune_pool(&mut commands, &mut pools.xray_silhouettes, &seen_xray);

    let cmd_tf = play.sim.militia_cmd_marker.map(|(p, _)| laid(p, 1.35));
    upsert_slot(
        &mut commands,
        &mut pools.cmd_ring,
        &mut pool_q,
        atlas.circle_ring_mesh.clone(),
        &atlas.white_ring_mat,
        cmd_tf,
    );

    // Thin red circular warning rings on incoming FPV / Lancet / mortar / grenade impact zones.
    let mut seen_danger = HashSet::new();
    if let Some(fpv) = &play.sim.fpv {
        let tf = laid(fpv.target, 2.8);
        upsert_pooled(&mut commands, &mut pools.danger_rings, &mut pool_q, 100_000, atlas.circle_ring_mesh.clone(), &atlas.danger_ring_mat, tf, &mut seen_danger);
    }
    if let Some(lan) = &play.sim.lancet {
        let tf = laid(lan.target, 3.5);
        upsert_pooled(&mut commands, &mut pools.danger_rings, &mut pool_q, 100_001, atlas.circle_ring_mesh.clone(), &atlas.danger_ring_mat, tf, &mut seen_danger);
    }
    for (mi, m) in play.sim.mortars.iter().enumerate() {
        if !m.friendly && m.fuse <= 2.5 {
            let tf = laid(m.target, 5.5);
            upsert_pooled(&mut commands, &mut pools.danger_rings, &mut pool_q, 200_000 + mi as u32, atlas.circle_ring_mesh.clone(), &atlas.danger_ring_mat, tf, &mut seen_danger);
        }
    }
    for g in &play.sim.grenades {
        let pulse = 1.0 + 0.08 * (g.fuse * 10.0).sin();
        let gy = if g.floor > 0 { g.floor as f32 * FLOOR_H + 0.05 } else { laid(g.target, 6.5).translation.y };
        let tf = Transform::from_xyz(g.target.x, gy, -g.target.y).with_scale(Vec3::splat(6.5 * pulse));
        upsert_pooled(&mut commands, &mut pools.danger_rings, &mut pool_q, 300_000 + g.id, atlas.circle_ring_mesh.clone(), &atlas.danger_ring_mat, tf, &mut seen_danger);
    }
    prune_pool(&mut commands, &mut pools.danger_rings, &seen_danger);
}

/// Rain falls from a sky that hides the sun. The winter's flurries and river fog
/// keep the light they were drawn with.
pub(crate) fn overcast(w: Weather) -> f32 {
    if w == Weather::Rain { 1.0 } else { 0.0 }
}

pub fn sync_fx(
    mut commands: Commands,
    time: Res<Time>,
    play: Option<Res<PlayState>>,
    player: Single<&Player>,
    mut q: Query<(Entity, &mut TransientFx, &mut Transform), Without<SnowParticle>>,
    mut snow_q: Query<(&mut SnowParticle, &mut Transform, &mut Visibility), Without<TransientFx>>,
) {
    let dt = time.delta_secs().clamp(0.0, 0.1);
    for (e, mut fx, mut tf) in &mut q {
        fx.ttl -= dt;
        tf.translation += fx.vel * dt;
        if fx.grow != 0.0 {
            let s = (1.0 + fx.grow * dt).max(0.1);
            tf.scale *= Vec3::splat(s);
        }
        if fx.ttl <= 0.0 {
            commands.entity(e).despawn();
        }
    }
    let show_snow = play.as_deref().is_some_and(|p| p.started && !matches!(p.sim.weather, Weather::Clear));
    // The same flakes, in summer rain: long streaks that fall several times faster and straight.
    let rain = play.as_deref().is_some_and(|p| p.sim.weather == Weather::Rain);
    let paused = play.as_deref().is_some_and(|p| p.paused);
    let px = player.at.x;
    let pz = -player.at.y;
    for (mut sp, mut tf, mut vis) in &mut snow_q {
        if !show_snow {
            *vis = Visibility::Hidden;
            continue;
        }
        *vis = Visibility::Inherited;
        tf.scale = if rain { Vec3::new(0.35, 7.0, 0.35) } else { Vec3::ONE };
        if !paused {
            if rain {
                sp.offset.y -= sp.speed * 4.0 * dt;
            } else {
                sp.offset.y -= sp.speed * dt;
                sp.offset.x += (time.elapsed_secs() * 1.4 + sp.phase).sin() * 0.9 * dt;
                sp.offset.z += 0.65 * dt;
            }
            if sp.offset.y < 0.1 {
                sp.offset.y = 22.0;
            }
            if sp.offset.x > 24.0 { sp.offset.x -= 48.0; }
            if sp.offset.x < -24.0 { sp.offset.x += 48.0; }
            if sp.offset.z > 24.0 { sp.offset.z -= 48.0; }
            if sp.offset.z < -24.0 { sp.offset.z += 48.0; }
        }
        tf.translation = Vec3::new(px + sp.offset.x, sp.offset.y, pz + sp.offset.z);
    }
}

#[allow(clippy::too_many_arguments)]
pub fn sync_hud(
    desk: Option<Res<desk::Desk>>,
    tape:Res<take::Tape>,
    play: Res<PlayState>,
    menu: Res<MenuScreen>,
    clock: Res<Clock>,
    interactive: Res<Interactive>,
    coop: Option<Res<crate::coop::Coop>>,
    pad: Option<Res<crate::touch::TouchPad>>,
    mut q: Query<(&HudRole, &mut Text, &mut TextColor, &mut Visibility)>,
    mut speed_bar_q: Query<&mut Visibility, (With<SpeedBarRoot>, Without<HudRole>)>,
    mut speed_btns: Query<(&SpeedBtn, &mut BackgroundColor)>,
    mut pause_txt: Query<&mut Text, (With<PauseBtnText>, Without<HudRole>, Without<FlashlightBtnText>)>,
    mut fl_txt: Query<&mut Text, (With<FlashlightBtnText>, Without<HudRole>, Without<PauseBtnText>)>,
) {
    let s = &play.sim;
    let active = play.started && *menu == MenuScreen::Playing;
    let show_speed = interactive.play && active && !s.dead && !s.sleeping && !s.passing && !tape.active();
    for mut v in &mut speed_bar_q {
        v.set_if_neq(if show_speed { Visibility::Inherited } else { Visibility::Hidden });
    }
    if show_speed {
        for (btn, mut bg) in &mut speed_btns {
            let next;
            if (btn.0 + 2.0).abs() < 0.01 {
                next = if s.flashlight_on {
                    Color::srgba(0.24, 0.50, 0.78, 0.94)
                } else {
                    Color::srgba(0.05, 0.08, 0.13, 0.82)
                };
            } else if btn.0 < 0.0 {
                next = if play.paused {
                    Color::srgba(0.72, 0.24, 0.16, 0.94)
                } else {
                    Color::srgba(0.14, 0.36, 0.64, 0.92)
                };
            } else if btn.0 == 0.0 {
                next = Color::srgba(0.14, 0.24, 0.34, 0.88);
            } else if !play.paused && (btn.0 - clock.speed).abs() < 0.1 {
                next = Color::srgba(0.66, 0.20, 0.14, 0.94);
            } else {
                next = Color::srgba(0.05, 0.08, 0.13, 0.82);
            }
            if bg.0 != next { bg.0 = next; }
        }
        for mut pt in &mut pause_txt {
            let next: String = if play.paused {
                "⏸ 已暂停 | P/Space 继续".into()
            } else {
                "蓝方 BLUE | 暂停 P".into()
            };
            let next = if crate::touch_wanted() { crate::touch::phone_words(&next).unwrap_or(next) } else { next };
            if pt.0 != next { pt.0 = next; }
        }
        for mut ft in &mut fl_txt {
            let next = if s.flashlight_on { "手电 L: 开" } else { "手电 L: 关" };
            if ft.0 != next { ft.0 = next.into(); }
        }
    }
    // Bevy re-shapes every changed Text. Compute the display value first
    // and leave the component untouched while its glyphs stay the same.
    for (role, mut shown, mut ink, mut visibility) in &mut q {
        let mut text = Text::default();
        let mut color = TextColor(ink.0);
        let mut visible = Visibility::Hidden;
        let vis = &mut visible;
        match role {
            HudRole::Objective | HudRole::Prompt | HudRole::Stats | HudRole::Sms | HudRole::RadioFeed if pad.is_some() => {
                let pad = pad.as_deref().unwrap();
                let reading = pad.brief.current();
                let walking = active && !s.dead && !s.sleeping && !s.passing;
                if walking && !pad.drawer_open {
                    use crate::touch::brief;
                    text.0 = match role {
                        HudRole::Objective => brief::objective(&s.objective_zh),
                        HudRole::Prompt if reading.is_none() => brief::cue(s, play.paused),
                        HudRole::Sms => reading.unwrap_or_default().to_owned(),
                        HudRole::Stats => {
                            let b = &s.body;
                            let bleed = if b.bleeding { "  流血" } else { "" };
                            let ill = if b.illness >= 5. { format!("  病 {:.0}", b.illness) } else { String::new() };
                            format!("生命 {:.0}{bleed}   饱 {:.0}   水 {:.0}   困 {:.0}{ill}   绷带 {}  食物 {}  水 {}",
                                b.hp, b.hunger, b.thirst, b.fatigue, s.inv.bandage, s.inv.food, s.inv.water)
                        }
                        _ => String::new(),
                    };
                    if !text.0.is_empty() {
                        *vis = Visibility::Inherited;
                    }
                }
            }
            HudRole::Objective => {
                *vis = if active && !s.dead && !s.sleeping && !s.passing { Visibility::Inherited } else { Visibility::Hidden };
                let bar = s.selected_barricade.label();
                let (cs, cc) = s.selected_barricade.cost();
                let pla_arm = s.tanks.iter().filter(|t| t.faction == Faction::Pla).count();
                let ru_arm = s.tanks.iter().filter(|t| t.faction == Faction::Russia).count();
                text.0 = format!(
                    "{}\n民兵 {} 人 · 我方装甲 {} · 俄军装甲 {} · 废铁 {} · 煤 {} · 柴 {} · 当前工事 [{} 铁{}煤{}]",
                    s.objective_zh,
                    s.militia.iter().filter(|m| m.hp > 0.0).count(),
                    pla_arm,
                    ru_arm,
                    s.inv.scrap,
                    s.inv.coal,
                    s.inv.wood,
                    bar,
                    cs,
                    cc
                );
            }
            HudRole::TopRight => {
                *vis = if active && !s.dead { Visibility::Inherited } else { Visibility::Hidden };
                let wx_tag = match s.weather {
                    Weather::Clear if s.outdoor_c() < 0.0 => "晴冷",
                    Weather::Clear => "晴",
                    Weather::Flurries => "小雪飘扬",
                    Weather::RiverFog => "江雾弥漫",
                    Weather::Rain => "下雨",
                };
                let curfew = if s.curfew_now() { "  ·  宵禁中" } else { "" };
                // Under the occupation: where the phone is, the slip, a checkpoint ahead.
                let occ_tag = if s.assault_over {
                    let p = &s.occ.phone;
                    let phone = if !p.has {
                        "手机被收走了"
                    } else if !p.carried {
                        "手机留在家里"
                    } else if p.militia > 0.0 {
                        "手机在身上（有民兵的消息，Backspace 删）"
                    } else {
                        "手机在身上"
                    };
                    let slip = if s.occ.slip {
                        " · 有登记纸条"
                    } else if s.occ.registration_ordered {
                        " · 还没登记"
                    } else {
                        ""
                    };
                    let post = s
                        .occ
                        .posts
                        .iter()
                        .filter(|p| p.at.dist(s.player_at) < 45.0)
                        .map(|p| format!(" · 前面是{}检查站", p.name))
                        .next()
                        .unwrap_or_default();
                    format!("\n{phone}{slip}{post}")
                } else {
                    String::new()
                };
                let fl_tag = if s.flashlight_on {
                    if s.fog_density >= 0.25 { " · [手电·雾中增亮]" } else { " · [手电]" }
                } else {
                    ""
                };
                if let Some(i_idx) = s.active_interior {
                    let intr = &s.interiors[i_idx];
                    let env_tag = if intr.stove_fuel_s > 0.0 {
                        "煤炉供暖"
                    } else if intr.has_unboarded_broken_window() {
                        "破窗灌风"
                    } else if intr.room_temp_c >= 10.0 {
                        "室内有暖"
                    } else {
                        "停暖阴冷"
                    };
                    let floor_tag = if intr.num_floors > 1 {
                        format!(" [{}F/{}F]", s.player_floor + 1, intr.num_floors)
                    } else {
                        String::new()
                    };
                    let cur_tag = if intr.curtains_closed { " · [窗帘合]" } else { "" };
                    text.0 = format!(
                        "体温 {:.1}°C  ·  {wx_tag}{curfew}\n{}{floor_tag}  {:+.1}°C ({env_tag}{cur_tag}{fl_tag}){occ_tag}",
                        s.body.temp, intr.name, intr.room_temp_c
                    );
                } else {
                    let state_tag = if s.body.on_ice {
                        "江面寒风"
                    } else if s.fire_barrels.iter().any(|b| b.dist(s.player_at) <= 3.5) {
                        "火桶取暖"
                    } else if s.body.sheltered && s.body.heated {
                        "门脸供暖"
                    } else if s.body.sheltered {
                        "21:00停暖 挡风"
                    } else {
                        "街头"
                    };
                    text.0 = format!("体温 {:.1}°C  ·  {wx_tag}{curfew}\n室外 {:+.0}°C ({state_tag}{fl_tag}){occ_tag}", s.body.temp, s.outdoor_c());
                }
                color.0 = if s.body.temp < 34.4 {
                    Color::srgb(0.55, 0.80, 1.0)
                } else if s.body.temp < 35.4 {
                    Color::srgb(1.0, 0.78, 0.45)
                } else {
                    Color::WHITE
                };
            }
            HudRole::Notice => {
                let fire = s.fire_notice();
                let meter;
                let msg = if let Some(ref warning) = fire {
                    warning.as_str()
                } else if s.tank_lock_warning {
                    "警告！俄军坦克主炮锁定你！快横向撤离或防楼板塌陷！"
                } else if s.under_fire_for > 0.0 {
                    "他们在朝你开枪！快找遮挡"
                } else if s.challenged {
                    "被喝令：Стой！站住别动，或拔腿逃跑"
                } else if s.lancet.is_some() {
                    "警告！俄军柳叶刀-3巡飞弹俯冲袭来！快进室内或击落！"
                } else if let Some(fpv) = &s.fpv {
                    if fpv.fibre_optic {
                        "FPV自杀机逼近！光纤不可干扰 · 快找遮挡"
                    } else {
                        "FPV自杀机逼近！快找门脸躲避"
                    }
                } else if s.drone.active && s.notice < 0.2 {
                    "头顶有侦察无人机"
                } else if s.notice >= 0.05 {
                    let bars = (s.notice * 5.0).ceil() as usize;
                    let on = "▮".repeat(bars.min(5));
                    let off = "▯".repeat(5 - bars.min(5));
                    meter = format!("有人在往这边看  {on}{off}");
                    meter.as_str()
                } else {
                    ""
                };
                text.0 = msg.into();
                *vis = if active && !msg.is_empty() { Visibility::Inherited } else { Visibility::Hidden };
            }
            HudRole::Prompt => {
                *vis = if active && !s.dead { Visibility::Inherited } else { Visibility::Hidden };
                let sub = if s.subtitle_ttl > 0.0 { &s.subtitle_zh } else { "" };
                text.0 = match (s.prompt.is_empty(), sub.is_empty()) {
                    (false, false) => format!("{}\n{}", s.prompt, sub),
                    (false, true) => s.prompt.clone(),
                    (true, false) => sub.into(),
                    (true, true) => String::new(),
                };
            }
            HudRole::RadioFeed => {
                if active && !s.dead && !s.sleeping && !s.passing {
                    if let Some(rf) = &s.radio_feed {
                        text.0 = format!("【{}】 {}  ·  {}", rf.unit, rf.code_en, rf.text_zh);
                        color.0 = if rf.urgent {
                            Color::srgb(1.0, 0.45, 0.38)
                        } else {
                            Color::srgb(0.62, 0.86, 1.0)
                        };
                        *vis = Visibility::Inherited;
                    } else if play.paused {
                        text.0 = "【战术暂停】 PAUSED  ·  WASD 移动视角 · 右键指挥民兵 · Home 复位 · P/Space 继续".into();
                        color.0 = Color::srgb(1.0, 0.86, 0.46);
                        *vis = Visibility::Inherited;
                    } else if !s.militia.is_empty() {
                        text.0 = "【蓝队频道】 AWAITING ORDERS  ·  右键点击地面或地图指派民兵".into();
                        color.0 = Color::srgb(0.72, 0.84, 0.95);
                        *vis = Visibility::Inherited;
                    } else {
                        *vis = Visibility::Hidden;
                    }
                } else {
                    *vis = Visibility::Hidden;
                }
            }
            HudRole::Stats => {
                *vis = if active && !s.dead && !s.sleeping && !s.passing { Visibility::Inherited } else { Visibility::Hidden };
                let bleed = if s.body.bleeding { "  [流血]" } else { "" };
                let coat = if s.body.coat_bonus > 0.0 { "  [厚棉袄]" } else { "" };
                let gun = if s.inv.has_rifle {
                    format!("  [主武器N: {} 弹{}]", s.inv.active_primary.short_label(), s.inv.ammo)
                } else {
                    String::new()
                };
                let at_cur = s.inv.at_ammo(s.inv.active_at);
                let at_tot = s.inv.total_at_ammo();
                let at_tag = if at_tot > 0 {
                    format!("  [反坦U/F: {}×{} (总{})]", s.inv.active_at.short_label(), at_cur, at_tot)
                } else {
                    String::new()
                };
                let gre_tag = if s.inv.grenades > 0 { format!("  手雷(Y){}", s.inv.grenades) } else { String::new() };
                let smk_tag = if s.inv.smoke_grenades > 0 { format!("  烟雾(O){}", s.inv.smoke_grenades) } else { String::new() };
                let fpv_tag = if s.inv.friendly_fpv > 0 { format!("  FPV(I){}", s.inv.friendly_fpv) } else { String::new() };
                let rad = if s.inv.has_radio {
                    if s.radio_cd > 0.5 {
                        format!("  [电台R×{} 冷却{:.0}s]", s.inv.radio_strikes, s.radio_cd)
                    } else {
                        format!("  [电台R×{}可用]", s.inv.radio_strikes)
                    }
                } else {
                    String::new()
                };
                let ill = if s.body.illness >= 5.0 { format!("   病 {:.0}", s.body.illness) } else { String::new() };
                let cash = if s.purse.dealt { format!("   现金 ¥{:.0}", s.purse.cash) } else { String::new() };
                let (b, m, f, w, h, v) = (s.inv.bandage, s.inv.medicine, s.inv.food, s.inv.water, s.inv.warmer, s.inv.molotov);
                // On a phone the keys are on the buttons; only the counts are left.
                let carried = if crate::touch_wanted() {
                    format!("绷带{b}/药{m}   吃的{f}   水{w}   暖贴{h}   火瓶{v}")
                } else {
                    format!("Q绷带{b}/药{m} Z吃{f} X水{w} C暖{h} V火瓶{v}   N换枪 U换炮 F发射 Y雷 O烟 I放FPV R电台   1-8/B工事 T顶门/炉 K窗帘 L手电   J睡觉/过日子 退格删手机 0手机放家   P/空格暂停   Space/Ctrl上下楼   M地图 Esc菜单")
                };
                text.0 = format!(
                    "伤势 {:.0}{bleed}   饱 {:.0}   水 {:.0}   困 {:.0}{ill}{cash}{coat}{gun}{at_tag}{gre_tag}{smk_tag}{fpv_tag}{rad}\n{carried}",
                    s.body.hp, s.body.hunger, s.body.thirst, s.body.fatigue
                );
            }
            HudRole::Sms => {
                if let Some(sms) = &s.sms {
                    text.0 = format!("【短信】{}\n{}", sms.sender, sms.zh);
                    *vis = if active { Visibility::Inherited } else { Visibility::Hidden };
                } else {
                    *vis = Visibility::Hidden;
                }
            }
            HudRole::Death => {
                if active && s.passing && !s.dead {
                    let room = s.active_interior.map(|i| &s.interiors[i]);
                    text.0 = format!(
                        "日子一天天过去……\n{}  ·  第{}天{}\n\n吃的 {} 份 · 水 {} 瓶 · 药 {}\n煤 {} · 柴 {} · 屋里还有家具 {} 件 · 屋里 {:+.0}°C\n饱 {:.0} · 水 {:.0} · 病 {:.0}\n现金 ¥{:.0} · 卡里 ¥{:.0}\n\n有事会停下   按 J 停",
                        sim::clock::dated(s.hour),
                        sim::clock::day_index(s.hour) + 1,
                        if s.sleeping { "  ·  夜里睡着" } else { "" },
                        s.inv.food,
                        s.inv.water,
                        s.inv.medicine,
                        s.inv.coal,
                        s.inv.wood,
                        room.map(|r| r.furniture).unwrap_or(0),
                        room.map(|r| r.room_temp_c).unwrap_or(s.outdoor_c()),
                        s.body.hunger,
                        s.body.thirst,
                        s.body.illness,
                        s.purse.cash,
                        s.purse.bank
                    );
                    *vis = Visibility::Inherited;
                } else if active && s.sleeping && !s.dead {
                    text.0 = format!(
                        "睡着了\n{}  ·  已睡 {:.1} 小时\n\n有动静会醒   按 J 起来",
                        sim::clock::dated(s.hour),
                        s.slept_hours
                    );
                    *vis = Visibility::Inherited;
                } else if active && s.dead && crate::coop::is_guest() {
                    text.0 = crate::coop::fallen_words(s, crate::coop::my_id(coop.as_deref())).unwrap_or_default();
                    *vis = Visibility::Inherited;
                } else if active && s.dead {
                    let h = s.hours_alive as u32;
                    let m = ((s.hours_alive - h as f32) * 60.0) as u32;
                    let lasted = if h >= 24 { format!("{} 天 {} 小时", h / 24, h % 24) } else { format!("{h} 小时 {m} 分") };
                    let taken = if s.detentions > 0 {
                        format!("  ·  被带走 {} 次，关了 {:.0} 天", s.detentions, s.days_detained)
                    } else {
                        String::new()
                    };
                    text.0 = format!(
                        "{}\n{}\n\n{}  ·  撑了 {lasted}{taken}\n\n按 Enter 重新开始   或按 Esc 返回主菜单",
                        s.death_zh,
                        s.death_en,
                        sim::clock::dated(s.hour)
                    );
                    *vis = Visibility::Inherited;
                } else {
                    *vis = Visibility::Hidden;
                }
            }
        }
        if active && matches!(role, HudRole::Prompt) {
            let covered = pad.as_ref().is_some_and(|p| p.drawer_open || (!tape.active() && p.brief.current().is_some()));
            if let Some(cue) = tape.caption(pad.is_some(), covered) {
                text.0 = cue.to_owned();
                visible = Visibility::Inherited;
                color.0 = Color::srgb(1., 0.89, 0.59);
            }
        } else if tape.active() && matches!(role, HudRole::RadioFeed | HudRole::Sms) {
            visible = Visibility::Hidden;
        }
        if matches!(role, HudRole::Prompt) && desk.as_deref().is_some_and(|d| d.open) {
            visible = Visibility::Hidden;
        }
        if visible != Visibility::Hidden {
            if pad.is_some() && !matches!(role, HudRole::Prompt | HudRole::Sms) {
                if let Some(words) = crate::touch::phone_words(&text.0) {
                    text.0 = words;
                }
            }
            if shown.0 != text.0 {
                shown.0 = text.0;
            }
            if ink.0 != color.0 {
                ink.0 = color.0;
            }
        }
        visibility.set_if_neq(visible);
    }
}
