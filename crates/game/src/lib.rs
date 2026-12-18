//! Northeast: The Russian Invasion. Heihe, drawn.
//!
//! This crate only shows things and reads keys. What Heihe is, what colour it
//! is and where you can walk are decided in the `sim` crate.
//!
//! It is a library so that two programs can start it: `src/main.rs` on a
//! desktop, and `crates/mobile` (loaded by Android's GameActivity) on a phone.

mod audio;
mod bench;
mod boards;
mod coop;
mod debris;
mod facade;
mod fit;
mod graphics;
mod gunnery;
mod home_ui;
mod map_ui;
mod menu_ui;
pub mod perf;
mod play;
mod ready;
mod shots;
mod sky;
mod patina;
mod surface;
mod film;
pub mod touch;

use bevy::{
    asset::RenderAssetUsages,
    camera::ScalingMode,
    input::mouse::MouseWheel,
    mesh::Indices,
    prelude::*,
    render::render_resource::PrimitiveTopology,
    tasks::{block_on, poll_once, AsyncComputeTaskPool, Task},
};
use sim::{city::City, geom::P2, look::Palette, soup::Soup, walk::Ground};

/// The map, the colours and the ground you can stand on.
#[derive(Resource)]
pub struct Heihe {
    pub city: City,
    pub palette: Palette,
    pub ground: Ground,
}

/// The war clock: hours since midnight on 17 January 2031.
#[derive(Resource)]
pub struct Clock {
    pub hour: f32,
    pub speed: f32,
    pub running: bool,
    pub blackout: bool,
    pub fog: f32,
    /// Cloud over the sun: 1 in rain, 0 otherwise.
    pub overcast: f32,
    pub flashlight_on: bool,
}

#[derive(Component)]
pub struct Player {
    pub at: P2,
}

#[derive(Component)]
pub struct Eye {
    pub zoom: f32,
    pub cam_pan: P2,
}

#[derive(Component)]
struct ClockText;

/// A building, which is cut away when it hides you.
#[derive(Component)]
struct Cut {
    /// The building up to its parapet, and its crown if it has one (sim::cutaway::Occluder).
    block: usize,
    building_id: i64,
    hidden: bool,
    peeled: bool,
    /// The pale outline drawn in its place, made the first time it hides you
    /// (sim::facade::Built::ghost).
    ghost: Option<Entity>,
    /// What is left of it on the ground, made when it first goes (sim::scene::plan).
    plan: Option<Entity>,
}

/// The speck that keeps the cut-away's shader built (see setup).
#[derive(Component)]
struct Speck;

/// A piece of the town drawn from the season's palette: thrown away and drawn again
/// when the season turns (see season_town).
#[derive(Component, Clone, Copy)]
struct TownMesh;

/// The materials the town is drawn with, kept to draw it again.
#[derive(Resource)]
struct TownMaterials {
    /// Walls, roofs, streets, snow banks and what stands in them (`surface`).
    town: Handle<surface::TownMaterial>,
    matte: Handle<StandardMaterial>,
    /// Leaves are seen from both sides.
    leafy: Handle<StandardMaterial>,
    glass: Handle<StandardMaterial>,
    window_glow: Handle<StandardMaterial>,
    lamp_glow: Handle<StandardMaterial>,
}

/// The season the town on screen is drawn in.
#[derive(Resource)]
pub struct SeasonShown(pub sim::look::Season);

/// The plain materials, for whatever else is drawn in the town.
#[derive(Resource)]
struct Mats {
    matte: Handle<StandardMaterial>,
    glass: Handle<StandardMaterial>,
    /// What the town itself is drawn with: for what stands in the street with it.
    town: Handle<surface::TownMaterial>,
}

#[derive(Resource)]
struct Cutaway {
    view: sim::cutaway::View,
    ghost: Handle<StandardMaterial>,
}

// Replaced atomically with the town, including on a season change.
#[derive(Resource, Default)]
struct TownCuts {
    blocks: Vec<(sim::cutaway::Occluder, bool)>,
    /// What stands in for each building, until it is first needed.
    ghosts: Vec<Soup>,
    /// Where one comes out of each.
    doors: Vec<Vec<(P2, P2)>>,
    last: Option<(f32, f32, bool, Option<i64>)>,
}

/// Buildings between the camera and you turn to glass; enterable buildings peel completely off.
fn cut_away(
    mut commands: Commands,
    eye: Single<&Eye>,
    cutaway: Option<Res<Cutaway>>,
    cache: Option<ResMut<TownCuts>>,
    play: Option<Res<play::PlayState>>,
    player: Single<&Player>,
    (heihe, mats): (Option<Res<Heihe>>, Option<Res<Mats>>),
    mut meshes: ResMut<Assets<Mesh>>,
    mut parts: Query<(&mut Cut, &mut Visibility)>,
    mut ghosts: Query<&mut Visibility, Without<Cut>>,
) {
    let (Some(cutaway), Some(mut cache)) = (cutaway, cache) else { return };
    let cache = &mut *cache;
    let peel_bid = play
        .as_deref()
        .and_then(|p| p.sim.cutaway_interior.and_then(|i| p.sim.interiors.get(i)).map(|it| it.building_id));
    // A long stride can put the toe in front of the standing silhouette.
    // In a close view test its full reach as well, including the low snow plane.
    let key = (player.at.x, player.at.y, eye.zoom > 1.5, peel_bid);
    if cache.last == Some(key) {
        return;
    }
    let mut changed = cache.last.is_none_or(|last| last.3 != peel_bid);
    cache.last = Some(key);
    let toe = key.2.then(|| {
        let towards = P2::new(EYE_OFFSET.x, -EYE_OFFSET.z).norm();
        player.at.add(towards.mul(0.86))
    });
    for (occluder, hidden) in &mut cache.blocks {
        let hide = occluder.hides(player.at, &cutaway.view, 2.5)
            || toe.is_some_and(|p| occluder.hides(p, &cutaway.view, 2.5));
        changed |= *hidden != hide;
        *hidden = hide;
    }
    if !changed {
        return;
    }
    let seen = |on: bool| if on { Visibility::Inherited } else { Visibility::Hidden };
    for (mut cut, mut visibility) in &mut parts {
        let hide = cache.blocks[cut.block].1;
        let peel = peel_bid == Some(cut.building_id);
        if hide == cut.hidden && peel == cut.peeled {
            continue;
        }
        cut.hidden = hide;
        cut.peeled = peel;
        *visibility = seen(!hide && !peel);
        let pale = hide && !peel;
        match cut.ghost {
            Some(ghost) => {
                if let Ok(mut v) = ghosts.get_mut(ghost) {
                    *v = seen(pale);
                }
            }
            None if pale => {
                if let Some(shape) = cache.ghosts.get_mut(cut.block).map(std::mem::take).filter(|s| s.triangles() > 0) {
                    cut.ghost = Some(commands.spawn((Mesh3d(meshes.add(patina::pale(&shape))), MeshMaterial3d(cutaway.ghost.clone()), Visibility::Inherited, TownMesh)).id());
                }
            }
            None => {}
        }
        match cut.plan {
            Some(plan) => {
                if let Ok(mut v) = ghosts.get_mut(plan) {
                    *v = seen(hide || peel);
                }
            }
            None if hide || peel => {
                let (Some(heihe), Some(mats)) = (heihe.as_deref(), mats.as_deref()) else { continue };
                let Some(b) = heihe.city.buildings.iter().find(|b| b.id == cut.building_id) else { continue };
                let rooms: Vec<_> = play.as_deref().map_or(&[][..], |p| &p.sim.interiors).iter().filter(|r| r.building_id == b.id).collect();
                let doors = cache.doors.get(cut.block).map_or(&[][..], Vec::as_slice);
                let plan = sim::scene::plan(&b.footprint, doors, &rooms, b.id, &heihe.palette);
                cut.plan = Some(commands.spawn((Mesh3d(meshes.add(patina::town(&plan))), MeshMaterial3d(mats.town.clone()), Visibility::Inherited, TownMesh)).id());
            }
            None => {}
        }
    }
}

pub const VIEW_METRES: f32 = 46.0;
/// The camera stands south-east of you and looks north-west, so the river is up and to the right.
/// It is orthographic, so its distance changes nothing on screen (see sim::cutaway::EYE_OFFSET).
const EYE_OFFSET: Vec3 = Vec3::from_array(sim::cutaway::EYE_OFFSET);

pub fn to_mesh(soup: &Soup) -> Mesh {
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, soup.pos.clone())
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, soup.nor.clone())
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, soup.uv.clone())
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, soup.col.clone())
        .with_inserted_indices(Indices::U32(soup.idx.clone()))
}

fn arg(name: &str) -> Option<String> {
    let args: Vec<String> = std::env::args().collect();
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1).cloned())
}

/// Touch controls and the frame-time readout: always on a phone, and on a desktop
/// when NORTHEAST_TOUCH=1 (to try the layout with a mouse).
pub fn touch_wanted() -> bool {
    cfg!(target_os = "android") || std::env::var("NORTHEAST_TOUCH").is_ok_and(|v| v.trim() == "1")
}

/// The window on a desktop: 1600×900, or with NORTHEAST_TOUCH=1 a phone held
/// sideways, about 20:9 (NORTHEAST_WINDOW=WxH for another, in the desktop's own
/// logical pixels). On a phone the window is the screen.
fn window_size() -> (u32, u32) {
    let asked = std::env::var("NORTHEAST_WINDOW").ok().and_then(|v| {
        let (w, h) = v.trim().split_once('x')?;
        Some((w.parse::<u32>().ok()?, h.parse::<u32>().ok()?))
    });
    match asked {
        Some((w, h)) if touch_wanted() && w >= 320 && h >= 240 => (w, h),
        _ if touch_wanted() => (1600, 720),
        _ => (1600, 900),
    }
}

/// Starts the game. `src/main.rs` calls it on a desktop; on Android the mobile
/// crate first unpacks the data from the APK and sets NORTHEAST_DATA.
pub fn run() {
    let (city, palette) = match sim::load_heihe() {
        Ok(found) => found,
        Err(why) => {
            eprintln!("Heihe would not load: {why}");
            // A phone has no console: a panic reaches logcat (crates/mobile).
            if cfg!(target_os = "android") {
                panic!("Heihe would not load: {why}");
            }
            std::process::exit(1);
        }
    };
    let interiors = sim::interior::build_interiors(&city);
    let ground = Ground::new_with_interiors(&city, &interiors);
    let assets = sim::data_dir().parent().map(|p| p.join("assets")).unwrap_or_else(|| "assets".into());
    let film_dir = arg("--winter-film");
    let shots_dir = arg("--shots");
    let bench_dir = arg("--bench");
    let combat_dir = arg("--combat-shots");
    let menu_dir = arg("--menu-shots");
    let interior_dir = arg("--interior-shots");
    // Taking pictures or timing: no window on anyone's screen, and no waiting for the
    // screen's refresh, which would put a floor of one refresh (16.7 ms at 60 Hz) under every frame.
    let unattended = film_dir.is_some()
        || shots_dir.is_some()
        || bench_dir.is_some()
        || combat_dir.is_some()
        || menu_dir.is_some()
        || interior_dir.is_some();
    let interactive = !unattended;
    let default_hour = if interactive || menu_dir.is_some() { sim::survival::START_HOUR } else { 13.0 };
    let hour = arg("--hour").and_then(|h| h.parse::<f32>().ok()).unwrap_or(default_hour);

    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: "东北：俄罗斯入侵 — 黑河".into(),
                    resolution: if film_dir.is_some() {
                        bevy::window::WindowResolution::new(1440, 810).with_scale_factor_override(1.0)
                    } else { window_size().into() },
                    visible: !unattended,
                    present_mode: if unattended { bevy::window::PresentMode::AutoNoVsync } else { bevy::window::PresentMode::Fifo },
                    ..default()
                }),
                ..default()
            })
            .set(AssetPlugin { file_path: assets.to_string_lossy().into_owned(), ..default() }),
    )
    .insert_resource(Heihe { city, palette, ground })
    .insert_resource(graphics::Graphics::from_env())
    .insert_resource(Clock { hour, speed: 1.0, running: interactive && arg("--hour").is_none(), blackout: false, fog: 0.0, overcast: 0.0, flashlight_on: false })
    .insert_resource(ClearColor(Color::srgb(0.62, 0.70, 0.80)))
    .add_systems(Startup, (setup, sky::setup))
    .add_systems(Update, (zoom, follow, tick, sky::apply, sky::air.after(sky::apply), sky::follow_zoom.after(zoom), hud, cut_away, season_town));
    if unattended {
        app.add_systems(Update, walk);
        // A hidden window may count as unfocused, which would hold it to 60 updates a second.
        app.insert_resource(bevy::winit::WinitSettings::continuous());
    }
    surface::install(&mut app);
    ready::install(&mut app);
    audio::install(&mut app, interactive);
    play::install(&mut app, interactive, combat_dir.is_some() || interior_dir.is_some());
    map_ui::install(&mut app, interactive || combat_dir.is_some() || interior_dir.is_some(), interactive);
    menu_ui::install(&mut app, interactive || menu_dir.is_some(), interactive || menu_dir.is_some());
    if interactive {
        coop::install(&mut app);
    }
    if interactive || interior_dir.is_some() {
        home_ui::install(&mut app);
    }
    if interactive || interior_dir.is_some() || combat_dir.is_some() {
        debris::install(&mut app);
        facade::install(&mut app);
        gunnery::install(&mut app);
    }
    if touch_wanted() {
        touch::install(&mut app);
        perf::install(&mut app);
        fit::install(&mut app);
    }
    if let Some(dir) = film_dir {
        film::install(&mut app, dir);
    } else if let Some(dir) = shots_dir {
        shots::install(&mut app, dir);
    } else if let Some(dir) = bench_dir {
        bench::install(&mut app, dir);
    } else if let Some(dir) = combat_dir {
        shots::install_combat(&mut app, dir);
    } else if let Some(dir) = menu_dir {
        shots::install_menu(&mut app, dir);
    } else if let Some(dir) = interior_dir {
        shots::install_interior(&mut app, dir);
    }
    app.run();
}

pub fn setup(
    mut commands: Commands,
    heihe: Res<Heihe>,
    gfx: Res<graphics::Graphics>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut town_materials: ResMut<Assets<surface::TownMaterial>>,
    mut images: ResMut<Assets<Image>>,
    assets: Res<AssetServer>,
    clock: Res<Clock>,
    interactive: Res<play::Interactive>,
    can: Option<Res<bevy::image::CompressedImageFormatSupport>>,
) {
    let season = sim::look::Season::at(clock.hour);
    let drawn = Drawn::of(&heihe.city, &heihe.palette, season);

    let matte = materials.add(StandardMaterial { perceptual_roughness: 0.92, reflectance: 0.18, ..default() });
    let leafy = materials.add(StandardMaterial { perceptual_roughness: 0.92, reflectance: 0.18, cull_mode: None, ..default() });
    let packing = can.map(|c| play::blocks::Packing::of(c.0)).unwrap_or_default();
    info!("pictures: {packing:?}");
    let (walls, coming) = surface::setup(&heihe.palette, &season, !interactive.play, packing, &mut town_materials, &mut images);
    commands.insert_resource(coming);
    let glass = materials.add(StandardMaterial { perceptual_roughness: 0.18, reflectance: 0.6, ..default() });
    // Their light is in real units, so the camera's exposure must apply to it:
    // a lit window is invisible at noon and bright at night, as it is.
    // A lit room behind glass and a curtain: a few tens of candelas per square metre.
    let window_glow = materials.add(StandardMaterial {
        perceptual_roughness: 0.4,
        emissive: LinearRgba::new(22.0, 14.5, 6.6, 1.0),
        emissive_exposure_weight: 1.0,
        ..default()
    });
    let lamp_glow = materials.add(StandardMaterial { perceptual_roughness: 0.5, emissive_exposure_weight: 1.0, ..default() });

    let ghost = materials.add(StandardMaterial {
        base_color: Color::srgba(1.0, 1.0, 1.0, 0.16),
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: 0.9,
        unlit: !gfx.ghost_lit,
        ..default()
    });
    let view = sim::cutaway::View::from_offset(EYE_OFFSET.to_array());
    let town = TownMaterials {
        town: walls.clone(),
        matte: matte.clone(),
        leafy,
        glass: glass.clone(),
        window_glow: window_glow.clone(),
        lamp_glow: lamp_glow.clone(),
    };
    let mut models = play::models::Models::load(&mut meshes, &mut materials, !interactive.play, packing);
    let sodium = heihe.palette.get("lamp_sodium");
    // One light per lamp head, or one per post as bright as its heads together.
    let lights: Vec<([f32; 3], f32)> = if gfx.lamp_per_head {
        drawn.scene.lamp_heads.iter().map(|h| (*h, 1.0)).collect()
    } else {
        drawn.scene.lamp_posts.iter().map(|(at, heads)| (*at, *heads as f32)).collect()
    };
    boards::spawn(&mut commands, &drawn.scene.boards, &mut meshes, &mut materials, &mut images);
    put_up(&mut commands, drawn, &mut meshes, &mut materials, &mut models, &town);
    commands.insert_resource(models);
    commands.insert_resource(town);
    // A speck of the cut-away material that is always on screen, so its shader is built at the
    // start. Otherwise the first time a building is cut away the whole frame comes out empty.
    // Made by patina::pale like their outlines, so it has the same vertex layout and the
    // pipeline built for it is the one a cut-away building uses.
    let mut dot = Soup::default();
    dot.boxed(P2::new(0.0, 0.0), 0.0, [0.02, 0.02, 0.02], 0.0, sim::look::Rgb { r: 1.0, g: 1.0, b: 1.0 });
    let speck = commands.spawn((Mesh3d(meshes.add(patina::pale(&dot))), MeshMaterial3d(ghost.clone()), Transform::from_xyz(0.0, 0.01, 0.0), Speck)).id();
    commands.insert_resource(Cutaway { view, ghost });
    commands.insert_resource(Mats { matte: matte.clone(), glass: glass.clone(), town: walls });
    commands.insert_resource(sky::GlowMaterials { lamps: lamp_glow, windows: window_glow.clone() });

    for (head, heads) in &lights {
        commands.spawn((
            // A 250 W sodium lamp gives about 28,000 lumens. sky::apply shows the lights after dark.
            PointLight {
                color: Color::srgb(sodium.r, sodium.g, sodium.b),
                intensity: 62_000.0 * heads,
                range: 22.0,
                radius: graphics::lamp_radius(&gfx),
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_xyz(head[0], head[1], head[2]),
            Visibility::Hidden,
            sky::StreetLamp,
        ));
    }

    // Their body comes with play::skin::setup.
    let spawn = heihe.city.spawn;
    commands.spawn((Transform::from_xyz(spawn.x, 0.0, -spawn.y), Visibility::default(), Player { at: spawn })).add_child(speck);

    let eye = commands.spawn((
        Camera3d::default(),
        Projection::from(OrthographicProjection {
            scaling_mode: ScalingMode::FixedVertical { viewport_height: VIEW_METRES },
            near: graphics::near_plane(1.0),
            far: 2200.0,
            ..OrthographicProjection::default_3d()
        }),
        Transform::from_translation(Vec3::new(spawn.x, 0.0, -spawn.y) + EYE_OFFSET).looking_at(Vec3::new(spawn.x, 1.0, -spawn.y), Vec3::Y),
        gfx.msaa,
        gfx.shadows,
        bevy::camera::Exposure { ev100: 12.0 },
        bevy::pbr::DistanceFog {
            color: Color::NONE,
            falloff: bevy::pbr::FogFalloff::Linear { start: 900.0, end: 1200.0 },
            ..default()
        },
        Eye { zoom: 1.0, cam_pan: P2::default() },
    )).id();
    if gfx.prepass {
        commands.entity(eye).insert(bevy::core_pipeline::prepass::DepthPrepass);
    }

    let font: Handle<Font> = assets.load("fonts/NotoSansSC-VF.ttf");
    commands.spawn((
        Text::new(""),
        TextFont { font: font.clone().into(), font_size: bevy::text::FontSize::Px(22.0), ..default() },
        TextColor(Color::WHITE),
        TextShadow::default(),
        Node { position_type: PositionType::Absolute, top: Val::Px(20.0), left: Val::Px(26.0), ..default() },
        ClockText,
    ));
    commands.spawn((
        // On a phone the keys are on the buttons; the credits stay.
        Text::new(if touch_wanted() {
            "地图数据 © OpenStreetMap 贡献者（ODbL）· 建筑轮廓 CMAB（CC BY 4.0）"
        } else {
            "地图数据 © OpenStreetMap 贡献者（ODbL）· 建筑轮廓 CMAB（CC BY 4.0）   WASD 走 · Shift 跑 · 滚轮 缩放 · Tab / +- / [] 调速(1x-16x)"
        }),
        TextFont { font: font.into(), font_size: bevy::text::FontSize::Px(13.0), ..default() },
        TextColor(Color::srgba(1.0, 1.0, 1.0, 0.8)),
        TextShadow::default(),
        Node { position_type: PositionType::Absolute, bottom: Val::Px(10.0), left: Val::Px(16.0), ..default() },
    ));
}

/// The town of one season, drawn and not yet put up. Drawing it takes a second or two,
/// so when the season turns that is done on another thread while the old town stands.
struct Drawn {
    season: sim::look::Season,
    scene: sim::scene::Scene,
    surface: play::snow::Surface,
    /// The ground in tiles, the far bank, the street furniture.
    streets: Vec<Mesh>,
    /// The Chinese bank one building at a time, so the one in front of you can be cut away.
    blocks: Vec<Mesh>,
    trees: Vec<Mesh>,
    lamps: Vec<Mesh>,
    cuts: TownCuts,
    fronts: facade::Fronts,
}

impl Drawn {
    fn of(city: &City, palette: &Palette, season: sim::look::Season) -> Drawn {
        let mut scene = sim::scene::build(city, &palette.seasonal(&season));
        let view = sim::cutaway::View::from_offset(EYE_OFFSET.to_array());
        let town = |soups: &[Soup]| -> Vec<Mesh> { soups.iter().map(patina::town).collect() };
        let mut streets = town(&patina::tiles(&scene.ground));
        streets.extend(town(&patina::tiles(&scene.heaps)));
        streets.push(patina::town(&scene.buildings));
        streets.extend(town(&scene.props.chunks(54.0)));
        Drawn {
            season,
            surface: play::snow::Surface::bake(&scene.ground),
            streets,
            blocks: scene.blocks.iter().map(|b| patina::town(&b.solid)).collect(),
            trees: scene.tree_shapes.iter().map(patina::plain).collect(),
            lamps: scene.lamp_glow.chunks(120.0).iter().map(patina::plain).collect(),
            fronts: facade::Fronts::of(&scene),
            cuts: TownCuts {
                // The same occluder the sim's tests check.
                blocks: scene.blocks.iter().map(|b| (sim::cutaway::Occluder::of_block(b, &view), false)).collect(),
                ghosts: scene.blocks.iter_mut().map(|b| std::mem::take(&mut b.ghost)).collect(),
                doors: scene.blocks.iter_mut().map(|b| std::mem::take(&mut b.doors)).collect(),
                last: None,
            },
            scene,
        }
    }
}

/// Put a town up: its meshes, the cars and the landmarks that stand in it, and what the
/// game asks about it. The lamps' lights and the signboards stand where they stand
/// whatever the season, so they are not here.
fn put_up(
    commands: &mut Commands,
    town: Drawn,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    models: &mut play::models::Models,
    m: &TownMaterials,
) {
    let Drawn { season, scene, surface, streets, blocks, trees, lamps, cuts, fronts } = town;
    for mesh in streets {
        commands.spawn((Mesh3d(meshes.add(mesh)), MeshMaterial3d(m.town.clone()), TownMesh));
    }
    for (index, (mesh, block)) in blocks.into_iter().zip(&scene.blocks).enumerate() {
        commands.spawn((
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(m.town.clone()),
            Cut { block: index, building_id: block.id, hidden: false, peeled: false, ghost: None, plan: None },
            TownMesh,
        ));
    }
    let shapes: Vec<_> = trees.into_iter().map(|s| meshes.add(s)).collect();
    let bark = if matches!(season.foliage, sim::look::Foliage::Bare | sim::look::Foliage::Fallen) { &m.matte } else { &m.leafy };
    for t in &scene.trees {
        let at = Transform::from_xyz(t.at.x, surface.at(t.at).max(0.0), -t.at.y).with_rotation(Quat::from_rotation_y(t.yaw)).with_scale(Vec3::splat(t.scale));
        commands.spawn((Mesh3d(shapes[t.shape].clone()), MeshMaterial3d(bark.clone()), at, TownMesh));
    }
    for mesh in lamps {
        commands.spawn((Mesh3d(meshes.add(mesh)), MeshMaterial3d(m.lamp_glow.clone()), TownMesh));
    }
    play::models::park(commands, &scene, &surface, models, materials, season.snow != sim::look::SnowCover::None, TownMesh);
    commands.insert_resource(cuts);
    commands.insert_resource(fronts);
    commands.insert_resource(surface);
    commands.insert_resource(SeasonShown(season));
}

/// When the season turns (the snow goes or comes, the river opens or freezes, the
/// leaves come out or turn or fall), the town is drawn again in the new season's
/// colours. That is a handful of times a year.
fn season_town(
    mut commands: Commands,
    clock: Res<Clock>,
    heihe: Res<Heihe>,
    interactive: Res<play::Interactive>,
    (town, shown): (Option<Res<TownMaterials>>, Option<Res<SeasonShown>>),
    mut next: Local<Option<(sim::look::Season, std::time::Instant, Task<Drawn>)>>,
    mut hour: Local<f32>,
    mut meshes: ResMut<Assets<Mesh>>,
    (mut models, mut materials): (ResMut<play::models::Models>, ResMut<Assets<StandardMaterial>>),
    mut town_materials: ResMut<Assets<surface::TownMaterial>>,
    old: Query<Entity, With<TownMesh>>,
) {
    let (Some(town), Some(shown)) = (town, shown) else { return };
    let season = sim::look::Season::at(clock.hour);
    // After a save is loaded, and for a picture, the old town has no business on the screen.
    let wait = !interactive.play || (clock.hour - std::mem::replace(&mut *hour, clock.hour)).abs() > 6.0;
    if next.as_ref().is_some_and(|n| n.0 != season) {
        *next = None;
    }
    if season == shown.0 {
        return;
    }
    let (_, began, work) = next.get_or_insert_with(|| {
        let (city, palette) = (heihe.city.clone(), heihe.palette.clone());
        (season, std::time::Instant::now(), AsyncComputeTaskPool::get().spawn(async move { Drawn::of(&city, &palette, season) }))
    });
    let drawn = if wait { Some(block_on(&mut *work)) } else { block_on(poll_once(&mut *work)) };
    let Some(drawn) = drawn else { return };
    let took = began.elapsed();
    *next = None;
    let t0 = std::time::Instant::now();
    for e in &old {
        commands.entity(e).despawn();
    }
    put_up(&mut commands, drawn, &mut meshes, &mut materials, &mut models, &town);
    if let Some(mut m) = town_materials.get_mut(&town.town) {
        surface::season(&mut m, &heihe.palette, &season);
    }
    info!("the town drawn again for {season:?} in {took:?}, put up in {:?}", t0.elapsed());
}

fn walk(time: Res<Time>, keys: Res<ButtonInput<KeyCode>>, heihe: Res<Heihe>, mut player: Single<(&mut Player, &mut Transform)>) {
    // Screen up is north-west on the map, screen right is north-east.
    let up = P2::new(-0.7071, 0.7071);
    let right = P2::new(0.7071, 0.7071);
    let mut wish = P2::new(0.0, 0.0);
    if keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp) {
        wish = wish.add(up);
    }
    if keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown) {
        wish = wish.sub(up);
    }
    if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) {
        wish = wish.add(right);
    }
    if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft) {
        wish = wish.sub(right);
    }
    if wish.len() < 0.1 {
        return;
    }
    let speed = if keys.pressed(KeyCode::ShiftLeft) { 6.0 } else { 3.4 };
    let (who, transform) = &mut *player;
    let to = who.at.add(wish.norm().mul(speed * time.delta_secs()));
    who.at = heihe.ground.step(who.at, to, 0.35);
    transform.translation = Vec3::new(who.at.x, 0.0, -who.at.y);
    let face = wish.norm();
    // The figure is built facing map south, which is +z in the world.
    transform.rotation = Quat::from_rotation_y(face.x.atan2(-face.y));
}

fn zoom(
    mut wheel: MessageReader<MouseWheel>,
    mut eye: Single<(&mut Eye, &mut Projection)>,
    menu: Option<Res<menu_ui::MenuScreen>>,
    map: Option<Res<map_ui::TacticalMap>>,
) {
    if menu.is_some_and(|m| *m != menu_ui::MenuScreen::Playing) || map.is_some_and(|m| m.open) {
        wheel.clear();
        return;
    }
    let mut turn = 0.0;
    for m in wheel.read() {
        turn += m.y;
    }
    if turn == 0.0 {
        return;
    }
    let (eye, projection) = &mut *eye;
    eye.zoom = (eye.zoom * 1.1f32.powf(turn)).clamp(0.12, 6.5);
    set_zoom(projection, eye.zoom);
}

pub fn set_zoom(projection: &mut Projection, zoom: f32) {
    if let Projection::Orthographic(ortho) = projection {
        ortho.scaling_mode = ScalingMode::FixedVertical { viewport_height: VIEW_METRES / zoom };
        ortho.near = graphics::near_plane(zoom);
    }
}

fn follow(game:Option<Res<play::PlayState>>,tape:Res<play::take::Tape>, player: Single<&Transform, (With<Player>, Without<Eye>)>, mut eye: Single<(&Eye, &mut Transform)>) {
    let (eye_c, eye_tf) = &mut *eye;
    let mut offset=eye_c.cam_pan.add(tape.lead);
     if let Some(play)=game.filter(|p|p.started&&!tape.active()&&p.sim.active_interior.is_some()){
         if let Some(job)=&play.sim.errands().job {
             let t=(job.elapsed/job.plan.task.seconds()).clamp(0.,1.);
             let ease=(t*std::f32::consts::PI).sin().powi(2);
             offset=offset.add(job.focus.sub(job.from).mul(0.28*ease));
         }
     }
    let target = player.translation + Vec3::new(offset.x, 1.0, -offset.y);
    let next = Transform::from_translation(target + EYE_OFFSET).looking_at(target, Vec3::Y);
    if eye_tf.translation != next.translation || eye_tf.rotation != next.rotation {
        eye_tf.translation = next.translation;
        eye_tf.rotation = next.rotation;
    }
}

fn tick(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut clock: ResMut<Clock>,
    play: Option<Res<play::PlayState>>,
    menu: Option<Res<menu_ui::MenuScreen>>,
) {
    if menu.is_some_and(|m| *m != menu_ui::MenuScreen::Playing) {
        return;
    }
    if play.is_some() {
        return;
    }
    if clock.running {
        clock.hour += time.delta_secs() * clock.speed * 15.0 / 3600.0;
    }
    // [ and ] turn the clock by hand, to look at the city in any light.
    if keys.pressed(KeyCode::BracketRight) {
        clock.hour += time.delta_secs() * 2.0;
    }
    if keys.pressed(KeyCode::BracketLeft) {
        clock.hour = (clock.hour - time.delta_secs() * 2.0).max(0.0);
    }
}

/// The date, the day of the run, the time and the street, as the HUD writes them.
fn clock_line(hour: f32, speed: f32, place: &str) -> String {
    let speed = if speed > 1.05 { format!("  [{}x加速]", speed as u32) } else { String::new() };
    let dated = sim::clock::dated(hour);
    let (date, time) = dated.split_once(' ').unwrap_or((&dated, ""));
    let day_n = sim::clock::day_index(hour) + 1;
    format!("{date}  第{day_n}天  黑河\n{time}{speed}  {place}    北 ↗")
}

fn hud(clock: Res<Clock>, player: Single<&Player>, heihe: Res<Heihe>, mut text: Single<&mut Text, With<ClockText>>, mut address: Local<Option<(f32, f32, String)>>) {
    // The nearest named street, so you know where in Heihe you are.
    if heihe.is_changed() || address.as_ref().is_none_or(|(x, y, _)| (*x, *y) != (player.at.x, player.at.y)) {
        let mut street = "";
        let mut best = 40.0;
        for road in heihe.city.roads.iter().filter(|r| !r.name.is_empty()) {
            let d = sim::geom::dist_to_polyline(player.at, &road.line);
            if d < best {
                best = d;
                street = &road.name;
            }
        }
        let ice = if heihe.ground.on_ice(player.at) { "黑龙江冰面" } else { street };
        *address = Some((player.at.x, player.at.y, ice.to_owned()));
    }
    let line = clock_line(clock.hour, clock.speed, &address.as_ref().unwrap().2);
    // Only when it changes: setting the text lays it out again.
    if text.0 != line {
        text.0 = line;
    }
}

#[cfg(test)]
mod frame_tests;
