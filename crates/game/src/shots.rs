//! `northeast --shots <folder>`: stand in a list of places at a list of
//! hours, save what the camera sees, and quit. The window stays hidden; the
//! pictures are taken of it, at its real size (3200 x 1800 on a 1600 x 900
//! window at 200% scaling). NORTHEAST_SHOT_TARGET=image draws to a 1600 x 900
//! image instead, which leaks memory in Bevy 0.20 with this many meshes (see
//! to_window). The frame time at each view goes to frame_times.txt.

use crate::{
    map_ui::TacticalMap,
    menu_ui::{MenuScreen, ReturnScreen},
    play::{spawn_fx, FigureAtlas, PlayState},
    set_zoom, Clock, Eye, Player,
};
use bevy::{
    camera::RenderTarget,
    prelude::*,
    render::{
        render_resource::TextureFormat,
        view::screenshot::{save_to_disk, Capturing, Screenshot},
    },
};
use sim::{
    figure::AnimState,
    geom::P2,
    look::Rgb,
    survival::{
        hm, ActiveGrenade, Barricade, BarricadeKind, BloodMark, Crater, ExplosionFx, FpvDrone,
        MilitiaMember, MilitiaOrder, RadioCallout, SmokeCloud, SnowTrack, Soldier, Squad,
        SquadState, TracerFx, VehicleKind, VehicleWreck, Weather, WorldSim,
    },
};

mod guns;
mod looks;

pub(crate) struct View {
    pub(crate) name: &'static str,
    pub(crate) at: P2,
    pub(crate) zoom: f32,
    pub(crate) hour: f32,
    pub(crate) weather: Weather,
}

impl View {
    /// Sets the hour and the weather, with the air as thick as the rules have it in that
    /// weather (sim::survival::weather_at).
    pub(crate) fn wind(&self, clock: &mut Clock) {
        clock.hour = self.hour;
        let rain = self.weather == Weather::Rain || std::env::var_os("NORTHEAST_SHOT_RAIN").is_some();
        clock.overcast = f32::from(u8::from(rain));
        clock.fog = match self.weather {
            Weather::Clear => 0.0,
            Weather::Flurries => 0.3,
            Weather::Rain => 0.12,
            Weather::RiverFog => 0.92,
        };
    }
}

#[derive(Resource)]
struct Plan {
    dir: String,
    views: Vec<View>,
    index: usize,
    frames: u32,
    target: Handle<Image>,
    /// Frame times in ms at the current view, after it has settled.
    times: Vec<f32>,
    report: Vec<String>,
}

const WARM_UP_SECS: f32 = 10.0;
const SETTLE: u32 = 50;
const AFTER: u32 = 30;

/// The first seconds go to putting the town on the graphics card and to building
/// pipelines, and show nothing. At least this many seconds (NORTHEAST_SHOT_WARM), and
/// then until no pipeline is waiting any more, which depends on the machine.
fn warming(frames: &mut u32, time: &Time) -> bool {
    *frames += 1;
    let least = std::env::var("NORTHEAST_SHOT_WARM").ok().and_then(|v| v.parse::<f32>().ok()).unwrap_or(WARM_UP_SECS);
    let gone = time.elapsed_secs();
    gone < least || *frames < 60 || (gone < 300.0 && !crate::ready::for_frames(20))
}

/// NORTHEAST_SHOT_AT=x,y,zoom,hour;x,y,zoom,hour;... : pictures (or timings) of these
/// places instead. A word after the hour, snow, rain or mist, sets the weather there.
/// (NORTHEAST_SHOT_RAIN=1: all of them under rain cloud.)
pub(crate) fn asked() -> Option<Vec<View>> {
    Some(places(&std::env::var("NORTHEAST_SHOT_AT").ok()?)).filter(|v| !v.is_empty())
}

fn places(list: &str) -> Vec<View> {
    let mut views = Vec::new();
    for (k, one) in list.split(';').filter(|s| !s.trim().is_empty()).enumerate() {
        let words: Vec<&str> = one.split(',').map(str::trim).collect();
        let n: Vec<f32> = words.iter().take(4).filter_map(|v| v.parse().ok()).collect();
        let weather = match words.get(4) {
            None => Some(Weather::Clear),
            Some(&"snow") => Some(Weather::Flurries),
            Some(&"rain") => Some(Weather::Rain),
            Some(&"mist") => Some(Weather::RiverFog),
            Some(_) => None,
        };
        let (&[x, y, zoom, hour], Some(weather)) = (n.as_slice(), weather) else {
            warn!("NORTHEAST_SHOT_AT: {one} is not x,y,zoom,hour with or without snow, rain or mist after it");
            continue;
        };
        views.push(View { name: format!("at_{:02}", k + 1).leak(), at: P2::new(x, y), zoom, hour, weather });
    }
    views
}

pub fn install(app: &mut App, dir: String) {
    let _ = std::fs::create_dir_all(&dir);
    let views = asked().unwrap_or_else(views);
    app.insert_resource(PlanSeed { dir, views }).add_systems(Startup, retarget.after(crate::setup)).add_systems(Update, run);
}

/// The places, zooms and hours pictures are taken at (and --bench times).
pub(crate) fn views() -> Vec<View> {
    vec![
        View { name: "01_central_street_noon", at: P2::new(-262.0, -322.0), zoom: 1.0, hour: 12.5, weather: Weather::Clear },
        View { name: "02_central_street_wide", at: P2::new(-300.0, -300.0), zoom: 0.42, hour: 12.5, weather: Weather::Clear },
        View { name: "03_housing_noon", at: P2::new(-140.0, -250.0), zoom: 0.8, hour: 13.5, weather: Weather::Clear },
        View { name: "04_mother_square", at: P2::new(0.0, -8.0), zoom: 0.9, hour: 12.0, weather: Weather::Clear },
        View { name: "05_river_and_far_bank", at: P2::new(0.0, 120.0), zoom: 0.16, hour: 12.0, weather: Weather::Clear },
        View { name: "06_whole_town", at: P2::new(-180.0, -200.0), zoom: 0.14, hour: 13.0, weather: Weather::Clear },
        View { name: "07_central_street_dusk", at: P2::new(-262.0, -322.0), zoom: 1.0, hour: 16.2, weather: Weather::Clear },
        View { name: "08_housing_night", at: P2::new(-140.0, -250.0), zoom: 0.8, hour: 18.8, weather: Weather::Clear },
        View { name: "09_central_street_night", at: P2::new(-262.0, -322.0), zoom: 0.6, hour: 18.8, weather: Weather::Clear },
        View { name: "10_shop_boards_close", at: P2::new(-139.0, -221.0), zoom: 2.2, hour: 13.0, weather: Weather::Clear },
        View { name: "11_shop_boards_night", at: P2::new(-139.0, -221.0), zoom: 2.2, hour: 18.8, weather: Weather::Clear },
        View { name: "12_central_street_mist", at: P2::new(-262.0, -322.0), zoom: 1.0, hour: 9.0, weather: Weather::RiverFog },
        View { name: "13_central_street_snow", at: P2::new(-262.0, -322.0), zoom: 1.0, hour: 11.0, weather: Weather::Flurries },
    ]
}

#[derive(Resource)]
struct PlanSeed {
    dir: String,
    views: Vec<View>,
}

fn retarget(mut commands: Commands, mut images: ResMut<Assets<Image>>, eye: Single<Entity, With<Eye>>, seed: Option<ResMut<PlanSeed>>) {
    let Some(mut seed) = seed else { return };
    // Only when asked: see to_window.
    let target = if to_window() {
        Handle::default()
    } else {
        let target = images.add(Image::new_target_texture(1600, 900, TextureFormat::Rgba8Unorm, Some(TextureFormat::Rgba8UnormSrgb)));
        commands.entity(*eye).insert(RenderTarget::Image(target.clone().into()));
        target
    };
    commands.insert_resource(Plan { dir: seed.dir.clone(), views: std::mem::take(&mut seed.views), index: 0, frames: 0, target, times: Vec::new(), report: Vec::new() });
    commands.remove_resource::<PlanSeed>();
}

fn run(
    mut commands: Commands,
    plan: Option<ResMut<Plan>>,
    mut clock: ResMut<Clock>,
    mut player: Single<(&mut Player, &mut Transform)>,
    mut eye: Single<(&mut Eye, &mut Projection)>,
    mut exit: MessageWriter<AppExit>,
    mut warm: Local<u32>,
    time: Res<Time>,
    capturing: Query<(), With<Capturing>>,
    heihe: Res<crate::Heihe>,
) {
    let Some(mut plan) = plan else { return };
    if warming(&mut warm, &time) {
        return;
    }
    // A picture is read back from the GPU some frames after it is asked for.
    // Nothing moves, and the program does not end, until it is on disk.
    if !capturing.is_empty() {
        return;
    }
    if plan.index >= plan.views.len() {
        if plan.frames > AFTER {
            let text = plan.report.join("\n");
            println!("{text}");
            let _ = std::fs::write(format!("{}/frame_times.txt", plan.dir), text + "\n");
            exit.write(AppExit::Success);
        }
        plan.frames += 1;
        return;
    }
    let (name, at, zoom) = {
        let v = &plan.views[plan.index];
        (v.name, v.at, v.zoom)
    };
    if plan.frames == 0 {
        let (who, transform) = &mut *player;
        // Stand where a person could: a view point that falls inside a wall is pushed out of it.
        let at = heihe.ground.step(at, at, 0.35);
        who.at = at;
        transform.translation = Vec3::new(at.x, 0.0, -at.y);
        plan.views[plan.index].wind(&mut clock);
        let (eye, projection) = &mut *eye;
        eye.zoom = zoom;
        set_zoom(projection, zoom);
    }
    // Frame time while standing still at this view, before the picture is taken.
    if plan.frames > SETTLE / 2 && plan.frames < SETTLE {
        let ms = time.delta_secs() * 1000.0;
        plan.times.push(ms);
    }
    if plan.frames == SETTLE {
        let line = timed(name, std::mem::take(&mut plan.times));
        plan.report.push(line);
        let path = format!("{}/{}.png", plan.dir, name);
        let shot = if to_window() { Screenshot::primary_window() } else { Screenshot::image(plan.target.clone()) };
        commands.spawn(shot).observe(save_to_disk(path));
    }
    plan.frames += 1;
    if plan.frames > SETTLE + AFTER {
        plan.frames = 0;
        plan.index += 1;
    }
}

/// One view's line in frame_times.txt.
fn timed(name: &str, mut t: Vec<f32>) -> String {
    t.sort_by(|a, b| a.total_cmp(b));
    let mean = t.iter().sum::<f32>() / t.len().max(1) as f32;
    let p95 = t.get((t.len() as f32 * 0.95) as usize).copied().unwrap_or(0.0);
    format!("{name:<28} mean {mean:6.1} ms  p95 {p95:6.1} ms  over {} frames", t.len())
}

/// Pictures are taken of the hidden window. Drawing to an image target instead
/// (NORTHEAST_SHOT_TARGET=image) grows memory by about 80 MB a second with
/// this many meshes in Bevy 0.20, until the GPU runs out: measured 16 November 2026.
fn to_window() -> bool {
    std::env::var("NORTHEAST_SHOT_TARGET").map(|v| v != "image").unwrap_or(true)
}

pub fn install_combat(app: &mut App, dir: String) {
    let _ = std::fs::create_dir_all(&dir);
    app.insert_resource(CombatPlanSeed { dir })
        .add_systems(Startup, retarget_combat.after(crate::play::setup_play))
        .add_systems(Update, run_combat.before(crate::follow).before(crate::play::sync_actors));
}

#[derive(Resource)]
struct CombatPlanSeed {
    dir: String,
}

#[derive(Resource)]
struct CombatPlan {
    dir: String,
    index: usize,
    frames: u32,
    target: Handle<Image>,
}

const COMBAT_NAMES: [&str; 3] = [
    "01_ambush_central_street",
    "02_river_fog_blackout",
    "03_tactical_map",
];

fn retarget_combat(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    eye: Single<Entity, With<Eye>>,
    seed: Option<Res<CombatPlanSeed>>,
) {
    let Some(seed) = seed else { return };
    let target = if to_window() {
        Handle::default()
    } else {
        let target = images.add(Image::new_target_texture(
            1600,
            900,
            TextureFormat::Rgba8Unorm,
            Some(TextureFormat::Rgba8UnormSrgb),
        ));
        commands.entity(*eye).insert(RenderTarget::Image(target.clone().into()));
        target
    };
    commands.insert_resource(CombatPlan {
        dir: seed.dir.clone(),
        index: 0,
        frames: 0,
        target,
    });
    commands.remove_resource::<CombatPlanSeed>();
}

fn configure_combat_scene(
    idx: usize,
    heihe: &crate::Heihe,
    sim: &mut WorldSim,
    clock: &mut Clock,
    map: &mut TacticalMap,
    images: &mut Assets<Image>,
    forces: &sim::forces::Forces,
) -> (P2, f32, Vec<TracerFx>, Vec<ExplosionFx>, Option<P2>, bool) {
    *sim = WorldSim::new(&heihe.city);
    sim.inv.has_rifle = true;
    sim.inv.ammo = 24;
    sim.inv.has_radio = true;
    sim.inv.scrap = 18;
    sim.inv.coal = 12;
    sim.body.coat_bonus = 1.0;
    sim.resistance_active = true;
    sim.alert_stage = 2;

    let step = |p: P2| heihe.ground.step(p, p, 0.35);

    match idx {
        0 => {
            // 01: 18:12 Central St PLA vs Russia armored engagement + Lancet-3 + modern arsenal.
            let c = heihe.city.spawn;
            sim.hour = hm(18, 12);
            sim.blackout = false;
            sim.weather_override = Some(Weather::Clear);
            sim.weather = Weather::Clear;
            sim.fog_density = 0.0;
            sim.inv.unlock_all_arsenal();
            sim.player_at = c;
            sim.player_facing = 2.1;
            sim.player_anim = AnimState::Aim;
            sim.under_fire_for = 1.2;
            sim.selected_barricade = BarricadeKind::Sandbag;
            sim.objective_zh = "PLA 重装反击：ZTZ-99A + PGZ-09 迎战俄军 T-90M（带防无人机格栅）+ TOS-1A 温压炮".into();

            sim.spawn_tank_wave_at(sim::survival::VehicleKind::Ztz99A, c, forces);
            if let Some(t) = sim.tanks.last_mut() {
                t.at = step(c.add(P2::new(-5.5, -3.5)));
                t.hull_yaw = 1.6;
                t.turret_yaw = 1.65;
            }
            sim.spawn_tank_wave_at(sim::survival::VehicleKind::Pgz09, c, forces);
            if let Some(t) = sim.tanks.last_mut() {
                t.at = step(c.add(P2::new(6.2, -3.0)));
                t.hull_yaw = 1.5;
                t.turret_yaw = 1.55;
            }
            sim.spawn_tank_wave_at(sim::survival::VehicleKind::T90M, c, forces);
            if let Some(t) = sim.tanks.last_mut() {
                t.at = step(c.add(P2::new(-4.5, 16.5)));
                t.hull_yaw = -1.55;
                t.turret_yaw = -1.55;
                t.locked_target = Some((c.add(P2::new(-5.5, -3.5)), 0));
                t.lock_timer = 1.0;
            }
            sim.spawn_tank_wave_at(sim::survival::VehicleKind::Tos1A, c, forces);
            if let Some(t) = sim.tanks.last_mut() {
                t.at = step(c.add(P2::new(5.8, 18.0)));
                t.hull_yaw = -1.65;
                t.turret_yaw = -1.65;
            }
            sim.lancet = Some(sim::survival::LancetDrone {
                origin: c.add(P2::new(15.0, 26.0)),
                at: c.add(P2::new(6.0, 9.0)),
                height: 8.5,
                target: c,
                hp: 20.0,
                hit_tank_id: None,
            });

            sim.weather_override = Some(Weather::Flurries);
            sim.weather = Weather::Flurries;

            let b1 = step(c.add(P2::new(-2.8, 3.2)));
            let b2 = step(c.add(P2::new(1.8, 2.6)));
            let b_tarp = step(c.add(P2::new(-4.8, 1.4)));
            let b_trench = step(c.add(P2::new(3.6, 1.8)));
            let b_wire = step(c.add(P2::new(-0.5, 6.2)));
            sim.barricades.push(Barricade { at: b1, kind: BarricadeKind::Sandbag, yaw: 0.4, shoved: false, hp: 80.0 });
            sim.barricades.push(Barricade { at: b2, kind: BarricadeKind::FireBarrel, yaw: 0.0, shoved: false, hp: 40.0 });
            sim.barricades.push(Barricade { at: b_tarp, kind: BarricadeKind::TarpDugout, yaw: 0.4, shoved: false, hp: 150.0 });
            sim.barricades.push(Barricade { at: b_trench, kind: BarricadeKind::Trench, yaw: 0.15, shoved: false, hp: 180.0 });
            sim.barricades.push(Barricade { at: b_wire, kind: BarricadeKind::BarbedWire, yaw: 0.0, shoved: false, hp: 110.0 });
            sim.fire_barrels.push(b2);

            let crater_at = step(c.add(P2::new(1.2, 8.8)));
            sim.craters.push(Crater { id: 701, at: crater_at, radius: 3.1 });

            let wreck_at = step(c.add(P2::new(7.5, 9.5)));
            sim.wrecks.push(VehicleWreck {
                id: 702,
                kind: VehicleKind::Btr82A,
                at: wreck_at,
                hull_yaw: -1.1,
                turret_yaw: -0.7,
                smoke_ttl: 30.0,
                ending: sim::armour::Ending::Broken,
            });
            for vi in 0..4 {
                let vp = step(wreck_at.add(P2::new(vi as f32 * 0.9, vi as f32 * 1.45 + 1.5)));
                sim.tracks.push(SnowTrack {
                    id: 600 + vi as u32,
                    at: vp,
                    dir: P2::new(-0.5, -0.86).norm(),
                    age: 8.0 + vi as f32 * 2.0,
                    by_player: false,
                    is_vehicle: true,
                });
            }

            let smoke_at = step(c.add(P2::new(-5.8, 8.2)));
            sim.smoke_clouds.push(SmokeCloud {
                id: 703,
                at: smoke_at,
                radius: 4.5,
                ttl: 22.0,
                dark: false,
            });

            let m1 = b_tarp;
            let m2 = b_trench;
            let m3 = step(c.add(P2::new(-1.2, -3.2)));
            sim.militia = vec![
                MilitiaMember {
                    id: 1,
                    name: "老王",
                    at: m1,
                    floor: 0,
                    facing: 1.95,
                    hp: 100.0,
                    coat: Rgb { r: 0.25, g: 0.30, b: 0.38 },
                    order: MilitiaOrder::Hold(m1),
                    fire_cd: 0.85,
                    speed: 0.0,
                    phase: 0.0,
                    in_cover: true,
                    vault_t: 0.0,
                    downed: false,
                    bleedout_s: 0.0,
                    rescuing_id: None,
                    rescue_progress: 0.0,
                },
                MilitiaMember {
                    id: 2,
                    name: "小周",
                    at: m2,
                    floor: 0,
                    facing: 2.15,
                    hp: 100.0,
                    coat: Rgb { r: 0.32, g: 0.28, b: 0.22 },
                    order: MilitiaOrder::Hold(m2),
                    fire_cd: 0.80,
                    speed: 0.0,
                    phase: 0.0,
                    in_cover: true,
                    vault_t: 0.0,
                    downed: false,
                    bleedout_s: 0.0,
                    rescuing_id: None,
                    rescue_progress: 0.0,
                },
                MilitiaMember {
                    id: 3,
                    name: "李姐",
                    at: m3,
                    floor: 0,
                    facing: 0.4,
                    hp: 18.0,
                    coat: Rgb { r: 0.44, g: 0.22, b: 0.22 },
                    order: MilitiaOrder::Follow,
                    fire_cd: 0.0,
                    speed: 0.45,
                    phase: 1.2,
                    in_cover: false,
                    vault_t: 0.0,
                    downed: true,
                    bleedout_s: 22.0,
                    rescuing_id: None,
                    rescue_progress: 0.0,
                },
            ];
            for bi in 0..3 {
                sim.blood_marks.push(BloodMark {
                    id: 901 + bi as u32,
                    at: m3.add(P2::new(-(bi as f32) * 0.85, -(bi as f32) * 0.45)),
                    yaw: 0.4,
                    age: bi as f32 * 2.0,
                });
            }

            let s1 = step(c.add(P2::new(-9.5, 13.5)));
            let s2 = step(c.add(P2::new(-12.5, 15.0)));
            let s3 = step(c.add(P2::new(-6.8, 16.0)));
            sim.squads.push(Squad {
                target: 0,
                id: 1,
                state: SquadState::Engage,
                route_idx: 0,
                wp_idx: 0,
                wp_dir: 1,
                men: vec![
                    Soldier { id: 101, at: s1, floor: 0, facing: -0.95, hp: 65.0, optics: true, shot_cd: 0.2, speed: 0.0, phase: 0.0, in_cover: true, vault_t: 0.0, grenade_cd: 4.0 },
                    Soldier { id: 102, at: s2, floor: 0, facing: -0.90, hp: 65.0, optics: false, shot_cd: 0.4, speed: 1.4, phase: 0.8, in_cover: false, vault_t: 0.0, grenade_cd: 6.0 },
                    Soldier { id: 103, at: s3, floor: 0, facing: -1.05, hp: 65.0, optics: false, shot_cd: 0.6, speed: 0.0, phase: 0.0, in_cover: false, vault_t: 0.0, grenade_cd: 8.0 },
                ],
                meter: 1.0,
                last_seen: c,
                lost_for: 0.0,
                timer: 4.0,
                ignore_for: 0.0,
                held_at: s1,
                shouted: true,
                hostile: true,
                stuck_t: 0.0,
                last_lead_at: s1,
            });

            let g_tgt = step(c.add(P2::new(-8.2, 12.2)));
            sim.grenades.push(ActiveGrenade {
                id: 801,
                from: m2,
                at: m2.lerp(g_tgt, 0.52),
                target: g_tgt,
                floor: 0,
                fuse: 1.1,
                flight_t: 0.36,
                flight_dur: 0.70,
                friendly: true,
            });
            sim.militia_cmd_marker = Some((m2, 3.0));
            sim.radio_feed = Some(RadioCallout {
                unit: "蓝队-1".into(),
                code_en: "MAN DOWN",
                text_zh: "友军重伤倒地！队友正前往掩护抢救".into(),
                urgent: true,
                ttl: 5.0,
            });

            sim.drone.active = true;
            sim.drone.at = c.add(P2::new(-5.5, 7.5));
            sim.drone.centre = c;
            sim.drone.altitude = 9.5;
            sim.drone.tracking_trail = true;

            for i in 0..8 {
                let p = step(c.add(P2::new(i as f32 * 0.9 - 1.5, -(i as f32) * 1.1)));
                sim.tracks.push(SnowTrack {
                    id: 10 + i as u32,
                    at: p,
                    dir: P2::new(-0.6, 0.8).norm(),
                    age: i as f32 * 3.5,
                    by_player: true,
                    is_vehicle: false,
                });
            }

            let tracers = vec![
                TracerFx { from: [m1.x, 1.35, -m1.y], to: [s1.x, 1.3, -s1.y], friendly: true, muzzle: true, rocket: false },
                TracerFx { from: [s2.x, 1.35, -s2.y], to: [b1.x, 0.9, -b1.y], friendly: false, muzzle: true, rocket: false },
                TracerFx { from: [m2.x, 1.35, -m2.y], to: [s3.x, 1.2, -s3.y], friendly: true, muzzle: true, rocket: false },
            ];
            let cursor = Some(step(c.add(P2::new(-1.2, 4.0))));

            clock.hour = sim.hour;
            clock.speed = 1.0;
            clock.blackout = sim.blackout;
            clock.fog = sim.fog_density;
            clock.flashlight_on = sim.flashlight_on;
            map.open = false;
            (c, 1.15, tracers, Vec::new(), cursor, true)
        }
        1 => {
            // 02: 21:15 blackout + dense黑龙江 river fog at Mother Square / promenade + FireBarrel glow + incoming fibre FPV.
            let c = step(P2::new(0.0, -8.0));
            sim.hour = hm(21, 15);
            sim.blackout = true;
            sim.weather_override = Some(Weather::RiverFog);
            sim.weather = Weather::RiverFog;
            sim.fog_density = 0.92;
            sim.player_at = c;
            sim.player_facing = 1.05;
            sim.flashlight_on = true;
            sim.player_anim = AnimState::Idle;
            sim.body.sheltered = true;
            sim.body.heated = false;
            sim.body.temp = 35.1;
            sim.objective_zh = "21:15全城停电停暖 · 江雾中开启强光手电躲避光纤FPV".into();

            let b_fire = step(c.add(P2::new(2.2, 1.8)));
            let b_bag = step(c.add(P2::new(-2.4, 2.2)));
            sim.barricades.push(Barricade { at: b_fire, kind: BarricadeKind::FireBarrel, yaw: 0.0, shoved: false, hp: 40.0 });
            sim.barricades.push(Barricade { at: b_bag, kind: BarricadeKind::Sandbag, yaw: 0.3, shoved: false, hp: 80.0 });
            sim.fire_barrels.push(b_fire);

            sim.fpv = Some(FpvDrone {
                origin: c.add(P2::new(-4.0, 26.0)),
                at: c.add(P2::new(-5.2, 7.2)),
                height: 4.5,
                target: c,
                hit: true,
                fibre_optic: true,
                jammed: false,
            });

            for i in 0..9 {
                let p = step(c.add(P2::new(i as f32 * 0.7, -(i as f32) * 1.1)));
                sim.tracks.push(SnowTrack {
                    id: 50 + i as u32,
                    at: p,
                    dir: P2::new(-0.5, 0.85).norm(),
                    age: i as f32 * 2.5,
                    by_player: true,
                    is_vehicle: false,
                });
            }

            clock.hour = sim.hour;
            clock.speed = 1.0;
            clock.blackout = sim.blackout;
            clock.fog = sim.fog_density;
            clock.flashlight_on = sim.flashlight_on;
            map.open = false;
            (c, 0.85, Vec::new(), Vec::new(), None, false)
        }
        _ => {
            // 03: 19:48 Tactical Map open over active Central St resistance scene.
            let c = heihe.city.spawn;
            sim.hour = hm(19, 48);
            sim.blackout = true;
            sim.weather_override = Some(Weather::Flurries);
            sim.weather = Weather::Flurries;
            sim.fog_density = 0.25;
            sim.player_at = c;
            sim.player_facing = 2.0;

            for dx in -4..=3 {
                for dy in -3..=3 {
                    let p = c.add(P2::new(dx as f32 * 20.0, dy as f32 * 20.0));
                    sim.visited.insert(((p.x / 20.0).floor() as i32, (p.y / 20.0).floor() as i32));
                }
            }

            let m1 = step(c.add(P2::new(-18.0, 22.0)));
            let m2 = step(c.add(P2::new(22.0, -12.0)));
            sim.militia = vec![
                MilitiaMember {
                    id: 10,
                    name: "民兵一",
                    at: m1,
                    floor: 0,
                    facing: 1.5,
                    hp: 100.0,
                    coat: Rgb { r: 0.25, g: 0.30, b: 0.38 },
                    order: MilitiaOrder::Hold(m1),
                    fire_cd: 0.0,
                    speed: 0.0,
                    phase: 0.0,
                    in_cover: false,
                    vault_t: 0.0,
                    downed: false,
                    bleedout_s: 0.0,
                    rescuing_id: None,
                    rescue_progress: 0.0,
                },
                MilitiaMember {
                    id: 11,
                    name: "民兵二",
                    at: m2,
                    floor: 0,
                    facing: 1.5,
                    hp: 100.0,
                    coat: Rgb { r: 0.32, g: 0.28, b: 0.22 },
                    order: MilitiaOrder::Follow,
                    fire_cd: 0.0,
                    speed: 0.0,
                    phase: 0.0,
                    in_cover: false,
                    vault_t: 0.0,
                    downed: false,
                    bleedout_s: 0.0,
                    rescuing_id: None,
                    rescue_progress: 0.0,
                },
            ];
            let s1 = step(c.add(P2::new(-32.0, 52.0)));
            let s2 = step(c.add(P2::new(25.0, 65.0)));
            sim.squads.push(Squad {
                target: 0,
                id: 2,
                state: SquadState::Patrol,
                route_idx: 0,
                wp_idx: 0,
                wp_dir: 1,
                men: vec![
                    Soldier { id: 201, at: s1, floor: 0, facing: -1.4, hp: 65.0, optics: true, shot_cd: 0.0, speed: 1.5, phase: 0.0, in_cover: false, vault_t: 0.0, grenade_cd: 6.0 },
                    Soldier { id: 202, at: s2, floor: 0, facing: -1.4, hp: 65.0, optics: false, shot_cd: 0.0, speed: 1.5, phase: 0.0, in_cover: false, vault_t: 0.0, grenade_cd: 6.0 },
                ],
                meter: 0.2,
                last_seen: s1,
                lost_for: 0.0,
                timer: 0.0,
                ignore_for: 0.0,
                held_at: s1,
                shouted: false,
                hostile: false,
                stuck_t: 0.0,
                last_lead_at: s1,
            });
            sim.barricades.push(Barricade { at: c.add(P2::new(-8.0, 12.0)), kind: BarricadeKind::FireBarrel, yaw: 0.0, shoved: false, hp: 40.0 });
            sim.fire_barrels.push(c.add(P2::new(-8.0, 12.0)));
            sim.drone.active = true;
            sim.drone.at = c.add(P2::new(16.0, 38.0));
            sim.drone.centre = sim.drone.at;

            sim.spawn_tank_wave_at(sim::survival::VehicleKind::Ztz99A, c, forces);
            sim.spawn_tank_wave_at(sim::survival::VehicleKind::T90M, c.add(P2::new(0.0, 45.0)), forces);

            clock.hour = sim.hour;
            clock.speed = 1.0;
            clock.blackout = sim.blackout;
            clock.fog = sim.fog_density;
            clock.flashlight_on = sim.flashlight_on;
            map.open = true;
            map.set_view(c, 2.0);
            map.redraw_now(sim, &heihe.city, forces, images);
            (c, 1.0, Vec::new(), Vec::new(), None, false)
        }
    }
}

fn run_combat(
    mut commands: Commands,
    plan: Option<ResMut<CombatPlan>>,
    mut clock: ResMut<Clock>,
    mut player: Single<(&mut Player, &mut Transform)>,
    mut eye: Single<(&mut Eye, &mut Projection)>,
    mut exit: MessageWriter<AppExit>,
    mut warm: Local<u32>,
    (mut pending_tracers, mut pending_bursts): (Local<Vec<TracerFx>>, Local<Vec<ExplosionFx>>),
    time: Res<Time>,
    capturing: Query<(), With<Capturing>>,
    heihe: Res<crate::Heihe>,
    mut play: Option<ResMut<PlayState>>,
    mut map: Option<ResMut<TacticalMap>>,
    (atlas, surface): (Option<Res<FigureAtlas>>, Res<crate::play::snow::Surface>),
    mut images: ResMut<Assets<Image>>,
) {
    let Some(mut plan) = plan else { return };
    let (Some(play), Some(map), Some(atlas)) = (play.as_deref_mut(), map.as_deref_mut(), atlas.as_deref()) else {
        return;
    };

    if warming(&mut warm, &time) {
        return;
    }
    if !capturing.is_empty() {
        return;
    }
    if plan.index >= COMBAT_NAMES.len() {
        if plan.frames > AFTER {
            exit.write(AppExit::Success);
        }
        plan.frames += 1;
        return;
    }

    if plan.frames == 0 {
        let forces = play.forces.clone();
        let (at, zoom, tracers, bursts, cursor, preview) = configure_combat_scene(
            plan.index,
            &heihe,
            &mut play.sim,
            &mut clock,
            map,
            &mut images,
            &forces,
        );
        play.started = true;
        play.cursor_world = cursor;
        play.preview_barricade = preview;
        *pending_tracers = tracers;
        *pending_bursts = bursts;

        let (who, tf) = &mut *player;
        who.at = at;
        tf.translation = Vec3::new(at.x, 0.0, -at.y);
        tf.rotation = Quat::from_rotation_y(play.sim.player_facing + std::f32::consts::FRAC_PI_2);
        let (eye_c, proj) = &mut *eye;
        eye_c.zoom = zoom;
        set_zoom(proj, zoom);
    }

    if plan.frames == SETTLE - 2 && (!pending_tracers.is_empty() || !pending_bursts.is_empty()) {
        spawn_fx(&mut commands, atlas, &surface, &[], &pending_bursts, 0.0);
        crate::gunnery::spawn_rounds(&mut commands, atlas, &pending_tracers, 0.3);
        pending_tracers.clear();
        pending_bursts.clear();
    }

    if plan.frames == SETTLE {
        let path = format!("{}/{}.png", plan.dir, COMBAT_NAMES[plan.index]);
        let shot = if to_window() {
            Screenshot::primary_window()
        } else {
            Screenshot::image(plan.target.clone())
        };
        commands.spawn(shot).observe(save_to_disk(path));
    }

    plan.frames += 1;
    if plan.frames > SETTLE + AFTER {
        plan.frames = 0;
        plan.index += 1;
    }
}

pub fn install_menu(app: &mut App, dir: String) {
    let _ = std::fs::create_dir_all(&dir);
    app.insert_resource(MenuPlanSeed { dir })
        .add_systems(Startup, retarget_menu.after(crate::play::setup_play))
        .add_systems(Update, run_menu.before(crate::follow));
}

#[derive(Resource)]
struct MenuPlanSeed {
    dir: String,
}

#[derive(Resource)]
struct MenuPlan {
    dir: String,
    index: usize,
    frames: u32,
}

const MENU_NAMES: [&str; 3] = ["01_start_menu", "02_controls_menu", "03_pause_menu"];

fn retarget_menu(mut commands: Commands, seed: Option<Res<MenuPlanSeed>>) {
    let Some(seed) = seed else { return };
    commands.insert_resource(MenuPlan {
        dir: seed.dir.clone(),
        index: 0,
        frames: 0,
    });
    commands.remove_resource::<MenuPlanSeed>();
}

fn run_menu(
    mut commands: Commands,
    plan: Option<ResMut<MenuPlan>>,
    mut clock: ResMut<Clock>,
    mut screen: ResMut<MenuScreen>,
    mut play: Option<ResMut<PlayState>>,
    mut eye: Single<(&mut Eye, &mut Projection)>,
    mut exit: MessageWriter<AppExit>,
    mut warm: Local<u32>,
    time: Res<Time>,
    capturing: Query<(), With<Capturing>>,
) {
    let Some(mut plan) = plan else { return };
    if warming(&mut warm, &time) {
        return;
    }
    if !capturing.is_empty() {
        return;
    }
    if plan.index >= MENU_NAMES.len() {
        if plan.frames > AFTER {
            exit.write(AppExit::Success);
        }
        plan.frames += 1;
        return;
    }

    if plan.frames == 0 {
        let (eye_c, proj) = &mut *eye;
        eye_c.zoom = 1.0;
        set_zoom(proj, 1.0);
        clock.blackout = false;
        clock.fog = 0.0;
        clock.flashlight_on = false;
        match plan.index {
            0 => {
                clock.hour = sim::survival::START_HOUR;
                if let Some(p) = play.as_deref_mut() {
                    p.started = false;
                }
                *screen = MenuScreen::Start;
            }
            1 => {
                clock.hour = sim::survival::START_HOUR;
                *screen = MenuScreen::Controls {
                    return_to: ReturnScreen::Start,
                };
            }
            _ => {
                clock.hour = sim::survival::hm(18, 10);
                if let Some(p) = play.as_deref_mut() {
                    p.started = true;
                }
                *screen = MenuScreen::Paused;
            }
        }
    }

    if plan.frames == SETTLE {
        let path = format!("{}/{}.png", plan.dir, MENU_NAMES[plan.index]);
        commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
    }

    plan.frames += 1;
    if plan.frames > SETTLE + AFTER {
        plan.frames = 0;
        plan.index += 1;
    }
}

pub fn install_interior(app: &mut App, dir: String) {
    let _ = std::fs::create_dir_all(&dir);
    app.insert_resource(InteriorPlanSeed { dir })
        .add_systems(Startup, retarget_interior.after(crate::play::setup_play))
        .add_systems(Update, run_interior.before(crate::follow).before(crate::play::sync_actors));
}

#[derive(Resource)]
struct InteriorPlanSeed {
    dir: String,
}

#[derive(Resource)]
struct InteriorPlan {
    dir: String,
    index: usize,
    frames: u32,
    times: Vec<f32>,
    report: Vec<String>,
}

const INTERIOR_NAMES: [&str; 41] = [
    "01_shop_interior_lit",
    "02_blackout_ambush_indoor",
    "03_player_home_stove",
    "04_day2_noon_street",
    "05_basement_asleep",
    "06_march_five_pm",
    "07_curfew_order",
    "08_days_passing",
    "09_april_thaw_street",
    "10_may_river_open",
    "11_july_noon_street",
    "12_july_rain_river",
    "13_october_street",
    "14_november_freeze_up",
    "15_checkpoint_line",
    "16_morning_market",
    "17_neighbours",
    "18_home_made",
    "19_home_panel",
    "20_knocked_through",
    "21_shelled_front",
    "22_room_panel",
    "23_first_smoke",
    "24_fire_upstairs",
    "25_stairwell_down",
    "26_upstairs_window",
    "27_wall_in_the_way",
    "28_rocket_on_a_tank",
    "29_how_they_end",
    "30_russian_vehicles",
    "31_pla_vehicles",
    "32_two_close",
    "33_works",
    "34_after_the_fight",
    "35_soldiers_militia",
    "36_townspeople",
    "37_shell_burst",
    "38_parked_cars",
    "39_shelled_across_the_street",
    "40_the_same_wall_in_april",
    "41_the_same_wall_lit",
];

/// The next picture to take, from this one on: NORTHEAST_INTERIOR_ONLY=21,24 takes only
/// those (counted from 1).
fn next_interior(from: usize) -> usize {
    let only: Vec<usize> = std::env::var("NORTHEAST_INTERIOR_ONLY").ok().map_or(Vec::new(), |v| v.split(',').filter_map(|n| n.trim().parse().ok()).collect());
    (from..INTERIOR_NAMES.len()).find(|i| only.is_empty() || only.contains(&(i + 1))).unwrap_or(INTERIOR_NAMES.len())
}

fn retarget_interior(mut commands: Commands, seed: Option<Res<InteriorPlanSeed>>) {
    let Some(seed) = seed else { return };
    // NORTHEAST_INTERIOR_FROM=<n> starts at the n-th picture (counted from 1).
    let from = std::env::var("NORTHEAST_INTERIOR_FROM").ok().and_then(|v| v.parse::<usize>().ok()).unwrap_or(1);
    let from = next_interior(from.max(1) - 1);
    commands.insert_resource(InteriorPlan {
        dir: seed.dir.clone(),
        index: from,
        frames: 0,
        times: Vec::new(),
        report: Vec::new(),
    });
    commands.remove_resource::<InteriorPlanSeed>();
}

fn configure_interior_scene(
    idx: usize,
    heihe: &crate::Heihe,
    forces: &sim::forces::Forces,
    sim: &mut WorldSim,
    clock: &mut Clock,
    breaks: &mut Vec<sim::walls::BreakFx>,
    aim: &mut Option<crate::gunnery::Pointed>,
    bursts: &mut Vec<ExplosionFx>,
) -> (P2, f32, Vec<TracerFx>) {
    use sim::interior::InteriorKind;
    *sim = WorldSim::new(&heihe.city);
    sim.inv.scrap = 10;
    sim.inv.coal = 6;
    sim.inv.bandage = 2;
    sim.inv.food = 2;
    sim.inv.water = 2;
    sim.body.coat_bonus = 0.35;

    match idx {
        29..=37 => looks::scene(idx - 29, heihe, forces, sim, clock, bursts),
        25..=28 => guns::scene(idx - 25, heihe, forces, sim, clock, aim),
        22..=24 => {
            // D2. Use the real clock for every stage of the same fire.
            let eye = P2::new(sim::cutaway::EYE_OFFSET[0], -sim::cutaway::EYE_OFFSET[2]).norm();
            let home = sim.home_index().unwrap();
            let i = sim.interiors.iter().enumerate()
                .filter(|(_, r)| r.num_floors >= 3 && r.half_w >= 3.1 && r.v.dot(eye) < -0.6)
                .min_by(|(_, a), (_, b)| a.origin.dist(sim.interiors[home].origin).total_cmp(&b.origin.dist(sim.interiors[home].origin)))
                .map(|(i, _)| i).unwrap_or(home);
            let r = &mut sim.interiors[i];
            r.floors[1].slabs[0][1].intact = false;
            r.floors[1].slabs[0][1].hp = 0.0;
            for c in [0, 2] {
                r.floors[1].slabs[0][c].hp = 24.0;
            }
            sim.ignite(i, 0);
            sim.step_room_fires([7.0, 80.0, 440.0][idx - 22]);
            let r = &sim.interiors[i];
            let pat = match idx {
                22 => r.to_world(-0.8, r.depth * 0.32),
                23 => r.origin.sub(r.v.mul(4.0)),
                _ => r.to_world(0.0, r.depth * 0.72),
            };
            sim.hour = if idx == 24 { 24.0 + hm(11, 30) } else { hm(19, 47) + (idx-22) as f32 * 0.3 };
            sim.blackout = true;
            sim.weather = Weather::Clear;
            sim.fog_density = 0.0;
            sim.player_at = pat;
            sim.player_floor = u8::from(idx == 24);
            if idx != 23 {
                sim.active_interior = Some(i);
                sim.cutaway_interior = Some(i);
                sim.active_interior_name = r.name.clone();
                sim.current_room_temp = Some(r.room_temp_c);
            }
            sim.player_anim = AnimState::Idle;
            sim.subtitle_ttl = 0.0;
            sim.objective_zh.clear();
            clock.hour = sim.hour;
            clock.blackout = true;
            clock.fog = 0.0;
            (pat, if idx == 23 { 2.4 } else { 3.4 }, Vec::new())
        }
        0 => {
            // 01: 17:10 inside Pharmacy — lit overhead ceiling light, tiles, counters, NPC shopkeeper, loot rings.
            let room_i = sim
                .interiors
                .iter()
                .position(|it| it.kind == InteriorKind::Pharmacy)
                .unwrap_or(0);
            let intr = &mut sim.interiors[room_i];
            let pat = intr.to_world(-0.3, intr.split_v * 0.55);
            intr.curtains_closed = false;
            intr.room_temp_c = 18.2;

            sim.hour = hm(17, 10);
            sim.blackout = false;
            sim.weather_override = Some(Weather::Clear);
            sim.weather = Weather::Clear;
            sim.fog_density = 0.0;
            sim.player_at = pat;
            sim.player_facing = 1.9;
            sim.player_anim = AnimState::Idle;
            sim.active_interior = Some(room_i);
            sim.cutaway_interior = Some(room_i);
            sim.current_room_temp = Some(18.2);
            sim.active_interior_name = intr.name.clone();
            sim.body.sheltered = true;
            sim.body.heated = true;
            sim.objective_zh = "推开药店棉门帘进屋 · 按 E 翻找药柜与后屋库房".into();
            sim.prompt = "按 E：翻找屋内的 [前厅柜台/货架]".into();

            clock.hour = sim.hour;
            clock.blackout = false;
            clock.fog = 0.0;
            clock.flashlight_on = sim.flashlight_on;
            (pat, 1.55, Vec::new())
        }
        1 => {
            // 02: 20:15 2F multi-story room after T-72B3 tank 125mm hit — blown floor slab hole looking onto 1F, tank turret locking on outside.
            let room_i = sim
                .interiors
                .iter()
                .position(|it| it.num_floors >= 3 && !it.windows.is_empty())
                .unwrap_or(0);
            let spots = sim.interiors[room_i].firing_spots.clone();
            let fd_out = sim.interiors[room_i].front_door.outside;
            let hole_pos = sim.interiors[room_i].to_world(
                sim.interiors[room_i].half_w * 0.42,
                sim.interiors[room_i].depth * 0.25,
            );
            let pat = sim.interiors[room_i].to_world(
                -sim.interiors[room_i].half_w * 0.35,
                sim.interiors[room_i].depth * 0.52,
            );
            {
                let intr = &mut sim.interiors[room_i];
                intr.curtains_closed = false;
                intr.front_door.barricade_hp = intr.front_door.max_barricade_hp;
                if let Some(w) = intr.windows.first_mut() {
                    w.broken = true;
                }
                intr.blast_at(hole_pos, 1, 3.6, 240.0);
                intr.room_temp_c = 1.4;
            }

            sim.hour = hm(20, 15);
            sim.blackout = true;
            sim.alert_stage = 2;
            sim.weather_override = Some(Weather::Flurries);
            sim.weather = Weather::Flurries;
            sim.fog_density = 0.20;
            sim.inv.has_rifle = true;
            sim.inv.ammo = 22;
            sim.inv.rpg = 2;
            sim.flashlight_on = true;
            sim.player_at = pat;
            sim.player_floor = 1;
            sim.player_facing = fd_out.sub(pat).y.atan2(fd_out.sub(pat).x);
            sim.player_anim = AnimState::Aim;
            sim.active_interior = Some(room_i);
            sim.cutaway_interior = Some(room_i);
            sim.current_room_temp = Some(1.4);
            sim.active_interior_name = format!("{} 2F", sim.interiors[room_i].name);
            sim.body.sheltered = true;
            sim.body.heated = false;
            sim.objective_zh = "二楼架枪拒止 T-72B3 坦克 · 防楼板被 125mm 炮弹打穿 · F射RPG / V俯掷火瓶".into();

            let s_pos1 = heihe.ground.step(fd_out.add(P2::new(2.0, 4.5)), fd_out.add(P2::new(2.0, 4.5)), 0.35);
            let s_pos2 = heihe.ground.step(fd_out.add(P2::new(-1.8, 5.2)), fd_out.add(P2::new(-1.8, 5.2)), 0.35);
            let tank_pos = heihe.ground.step(fd_out.add(P2::new(-2.8, 8.5)), fd_out.add(P2::new(-2.8, 8.5)), 1.0);
            sim.spawn_tank_wave_at(sim::survival::VehicleKind::T72B3, tank_pos, forces);
            if let Some(t) = sim.tanks.first_mut() {
                t.at = tank_pos;
                t.hull_yaw = fd_out.sub(tank_pos).y.atan2(fd_out.sub(tank_pos).x);
                t.turret_yaw = pat.sub(tank_pos).y.atan2(pat.sub(tank_pos).x);
                t.locked_target = Some((pat, 1));
                t.lock_timer = 1.1;
            }
            sim.squads.push(Squad {
                target: 0,
                id: 5,
                state: SquadState::Engage,
                route_idx: 0,
                wp_idx: 0,
                wp_dir: 1,
                men: vec![
                    Soldier { id: 501, at: s_pos1, floor: 0, facing: pat.sub(s_pos1).y.atan2(pat.sub(s_pos1).x), hp: 65.0, optics: true, shot_cd: 0.2, speed: 0.0, phase: 0.0, in_cover: false, vault_t: 0.0, grenade_cd: 4.0 },
                    Soldier { id: 502, at: s_pos2, floor: 0, facing: pat.sub(s_pos2).y.atan2(pat.sub(s_pos2).x), hp: 65.0, optics: false, shot_cd: 0.4, speed: 1.5, phase: 0.5, in_cover: false, vault_t: 0.0, grenade_cd: 6.0 },
                ],
                meter: 1.0,
                last_seen: pat,
                lost_for: 0.0,
                timer: 5.0,
                ignore_for: 0.0,
                held_at: s_pos1,
                shouted: true,
                hostile: true,
                stuck_t: 0.0,
                last_lead_at: s_pos1,
            });

            for (mi, sp) in spots.iter().take(2).enumerate() {
                sim.militia.push(MilitiaMember {
                    id: 30 + mi as u32,
                    name: if mi == 0 { "老周" } else { "阿敏" },
                    at: *sp,
                    floor: 1,
                    facing: s_pos1.sub(*sp).y.atan2(s_pos1.sub(*sp).x),
                    hp: 85.0,
                    coat: Rgb { r: 0.22, g: 0.26, b: 0.34 },
                    order: MilitiaOrder::Garrison(*sp),
                    fire_cd: 0.85,
                    speed: 0.0,
                    phase: 0.0,
                    in_cover: true,
                    vault_t: 0.0,
                    downed: false,
                    bleedout_s: 0.0,
                    rescuing_id: None,
                    rescue_progress: 0.0,
                });
            }

            let y2 = sim::interior::FLOOR_H + 1.35;
            let tracers = if let Some(sp0) = spots.first() {
                vec![
                    TracerFx { from: [sp0.x, y2, -sp0.y], to: [s_pos1.x, 1.3, -s_pos1.y], friendly: true, muzzle: true, rocket: false },
                    TracerFx { from: [s_pos2.x, 1.35, -s_pos2.y], to: [pat.x, y2, -pat.y], friendly: false, muzzle: true, rocket: false },
                ]
            } else {
                Vec::new()
            };

            clock.hour = sim.hour;
            clock.speed = 1.0;
            clock.blackout = true;
            clock.fog = sim.fog_density;
            clock.flashlight_on = sim.flashlight_on;
            (pat, 1.15, tracers)
        }
        2 => {
            // 03: 21:30 PlayerHome safehouse post-heating-cutoff with lit coal stove orange glow, closed curtains, barricaded steel door.
            let room_i = sim
                .interiors
                .iter()
                .position(|it| it.kind == InteriorKind::PlayerHome)
                .unwrap_or(0);
            let stove_p = sim.interiors[room_i].stove_at.unwrap_or_else(|| sim.interiors[room_i].to_world(0.5, sim.interiors[room_i].depth * 0.7));
            let pat = stove_p.lerp(sim.interiors[room_i].to_world(0.0, sim.interiors[room_i].split_v + 0.8), 0.55);
            {
                let intr = &mut sim.interiors[room_i];
                intr.curtains_closed = true;
                intr.front_door.barricade_hp = intr.front_door.max_barricade_hp;
                intr.stove_fuel_s = 92.0;
                intr.room_temp_c = 15.8;
            }

            sim.hour = hm(21, 30);
            sim.blackout = true;
            sim.alert_stage = 2;
            sim.weather_override = Some(Weather::RiverFog);
            sim.weather = Weather::RiverFog;
            sim.fog_density = 0.85;
            sim.inv.has_rifle = true;
            sim.inv.ammo = 18;
            sim.inv.has_radio = true;
            sim.player_at = pat;
            sim.player_facing = stove_p.sub(pat).y.atan2(stove_p.sub(pat).x);
            sim.player_anim = AnimState::Idle;
            sim.active_interior = Some(room_i);
            sim.cutaway_interior = Some(room_i);
            sim.current_room_temp = Some(15.8);
            sim.active_interior_name = sim.interiors[room_i].name.clone();
            sim.body.sheltered = true;
            sim.body.heated = true;
            sim.body.temp = 36.6;
            sim.objective_zh = "21:30 全城停暖 · 守住自己家安全屋与煤炉，熬过寒夜到 07:00".into();
            sim.prompt = format!("炉火还能烧 {:.1} 小时 · 按 E 化雪喝水 · 按 T 添煤或柴（屋里还有 {} 件家具）", 92.0 * 15.0 / 3600.0, sim.interiors[room_i].furniture);

            clock.hour = sim.hour;
            clock.speed = 1.0;
            clock.blackout = true;
            clock.fog = sim.fog_density;
            clock.flashlight_on = sim.flashlight_on;
            (pat, 1.55, Vec::new())
        }
        7 => {
            // 08: days passing at a glance in the basement shelter, 26 January.
            let room_i = sim
                .interiors
                .iter()
                .position(|it| it.kind == InteriorKind::BasementShelter)
                .unwrap_or(0);
            let stove_p = sim.interiors[room_i].stove_at.unwrap_or_else(|| sim.interiors[room_i].to_world(0.5, sim.interiors[room_i].depth * 0.7));
            let pat = stove_p.lerp(sim.interiors[room_i].to_world(0.0, sim.interiors[room_i].split_v + 0.8), 0.55);
            {
                let intr = &mut sim.interiors[room_i];
                intr.stove_fuel_s = 300.0;
                intr.room_temp_c = 13.0;
                intr.furniture = 5;
            }
            sim.hour = 24.0 * 9.0 + hm(14, 0);
            sim.mornings = 9;
            sim.dawn_survived = true;
            sim.assault_over = true;
            sim.order_posted = true;
            sim.blackout = true;
            sim.weather_override = Some(Weather::Clear);
            sim.weather = Weather::Clear;
            sim.fog_density = 0.0;
            sim.player_at = pat;
            sim.player_anim = AnimState::Idle;
            sim.active_interior = Some(room_i);
            sim.cutaway_interior = Some(room_i);
            sim.current_room_temp = Some(13.0);
            sim.active_interior_name = sim.interiors[room_i].name.clone();
            sim.body.sheltered = true;
            sim.body.hunger = 88.0;
            sim.body.thirst = 72.0;
            sim.body.illness = 12.0;
            sim.inv.food = 3;
            sim.inv.water = 1;
            sim.inv.coal = 0;
            sim.inv.wood = 1;
            sim.inv.medicine = 1;
            sim.passing = true;

            clock.hour = sim.hour;
            clock.speed = 1.0;
            clock.blackout = true;
            clock.fog = 0.0;
            clock.flashlight_on = sim.flashlight_on;
            (pat, 1.55, Vec::new())
        }
        17 | 18 => {
            // 18: 16:40 on 20 January, the fourth day, in your own flat after a
            // few days' work (sim::home): one window sheeted and quilted, one
            // boarded, the bar dropped across the door, tins on a string behind
            // it, the floor cut for a hiding place; boarding the first window is
            // half done, the yellow ring where you stand to go on with it.
            // 19: the same at 13:10, at the cupboard with the 「家」 panel open.
            let still = sim::survival::SimInput { clock_running: true, ..Default::default() };
            sim.hour = sim::survival::DAWN_HOUR + 0.001;
            sim.tick(&heihe.city, &heihe.ground, forces, &still, 0.05);
            let home = sim.interiors.iter().position(|it| it.kind == InteriorKind::PlayerHome).unwrap_or(0);
            sim.assault_over = true;
            sim.order_posted = true;
            sim.dawn_survived = true;
            for i in 0..sim.interiors.len() {
                sim.mark_swept(i);
            }
            // 18 after sunset, lit by the stove: by day, and in twilight, the floors
            // above the cutaway wash the room out. 19 by day.
            sim.hour = 24.0 * 3.0 + if idx == 17 { hm(16, 40) } else { hm(13, 10) };
            sim.mornings = 4;
            {
                let intr = &mut sim.interiors[home];
                let n = intr.windows.len();
                for (k, w) in intr.windows.iter_mut().enumerate() {
                    match k % 3 {
                        0 => {
                            w.film = true;
                            w.quilt = n == 1;
                        }
                        1 => w.boarded = true,
                        _ => w.quilt = true,
                    }
                }
                intr.curtains_closed = false;
                intr.front_door.bar = true;
                intr.front_door.barred = true;
                intr.front_door.open = false;
                intr.front_door.barricade_hp = 1440.0;
                intr.alarm = true;
                intr.cache_floor = true;
                intr.stove_fuel_s = 400.0;
                intr.room_temp_c = 9.5;
                intr.work = Some(sim::home::Work { job: sim::home::Job::Board, target: 0, done_min: 21.0, paid: vec![], floor: 0, total_min: 0.0 });
                intr.windows[0].quilt = false;
                intr.revision = intr.revision.wrapping_add(1);
            }
            sim.inv.boards = 2;
            sim.inv.nails = 24;
            sim.inv.tools = sim::home::HAMMER;
            sim.squads.clear();
            sim.weather_override = Some(Weather::Clear);
            sim.weather = Weather::Clear;
            sim.fog_density = 0.0;
            let pat = if idx == 17 {
                sim::home::spot(&sim.interiors[home], sim::home::Job::Board, 0)
            } else {
                sim.interiors[home].locker_at.unwrap_or(sim.interiors[home].front_door.inside)
            };
            sim.player_at = pat;
            sim.player_floor = 0;
            sim.tick(&heihe.city, &heihe.ground, forces, &still, 0.05);
            sim.player_at = pat;
            sim.player_floor = 0;
            sim.active_interior = Some(home);
            sim.cutaway_interior = Some(home);
            sim.active_interior_name = sim.interiors[home].name.clone();
            let door = sim.interiors[home].front_door.inside.sub(pat);
            sim.player_facing = door.y.atan2(door.x);
            sim.player_anim = AnimState::Idle;
            sim.sms = None;
            sim.subtitle_ttl = 0.0;

            clock.hour = sim.hour;
            clock.speed = 1.0;
            clock.blackout = sim.blackout;
            clock.fog = 0.0;
            clock.flashlight_on = sim.flashlight_on;
            (pat, if idx == 17 { 2.6 } else { 1.45 }, Vec::new())
        }
        19..=21 | 38..=40 => {
            // 20: 13:10 on 20 January in your own flat after knocking through to
            // the flat next door (sim::walls): a hole you walk through in the party
            // wall, you standing in it; a crawl hole boarded over beside it; the
            // door between the rooms taken off for boards; a cupboard broken up
            // for the stove; a third hole half knocked through (the yellow ring).
            // 21: 11:30 the same day on the street in front: a T-72's round and a
            // second one upstairs went off on the front wall (Ground::burst_short),
            // holes and soot on the shell and brick in the street.
            // 22: 13:10, in front of the party wall with the 动手 panel open.
            // 39: the same two rounds on a block that nothing hides, from further off:
            // the holes in a wall that is there.
            // 40: the same wall on 20 April, 13:00: planks over one hole, plastic or
            // boards over the windows, a hole dug to the street from within, and a flat
            // that has burnt out.
            // 41: the wall of 39 at 18:45 on the first evening, the windows round the holes
            // and the lamps in the street lit.
            use sim::shot::Spot;
            use sim::walls::{self as w, Beyond, Side};
            let still = sim::survival::SimInput { clock_running: true, ..Default::default() };
            sim.hour = sim::survival::DAWN_HOUR + 0.001;
            sim.tick(&heihe.city, &heihe.ground, forces, &still, 0.05);
            let home = sim.interiors.iter().position(|it| it.kind == InteriorKind::PlayerHome).unwrap_or(0);
            sim.assault_over = true;
            sim.order_posted = true;
            sim.dawn_survived = true;
            for i in 0..sim.interiors.len() {
                sim.mark_swept(i);
            }
            let day = match idx {
                39 => 93,
                40 => 0,
                _ => 3,
            };
            sim.hour = 24.0 * day as f32
                + match idx {
                    19 => hm(16, 40),
                    20 | 38 => hm(11, 30),
                    39 => hm(13, 0),
                    40 => hm(18, 45),
                    _ => hm(13, 10),
                };
            sim.mornings = day + 1;
            sim.squads.clear();
            sim.weather_override = Some(Weather::Clear);
            sim.weather = Weather::Clear;
            sim.fog_density = 0.0;
            sim.know_walls(&heihe.ground);
            let past = sim.beyond[home].clone();
            // The party wall's cells you can reach (no furniture in front), on the
            // side away from the camera (the near walls are cut down).
            let toward_eye = P2::new(sim::cutaway::EYE_OFFSET[0], -sim::cutaway::EYE_OFFSET[2]).norm();
            let far = Side::ALL
                .iter()
                .copied()
                .filter(|&s| s != Side::Split && w::cells(&sim.interiors[home], s).iter().any(|c| matches!(past.at(c.side, c.i), Beyond::Room(..))))
                .max_by(|a, b| {
                    // How far from the camera the wall stands, on average.
                    let view = sim::cutaway::View::from_offset(sim::cutaway::EYE_OFFSET);
                    let d = |s: Side| {
                        let cs = w::cells(&sim.interiors[home], s);
                        cs.iter().map(|c| sim::cutaway::depth_of(w::cell_point(&sim.interiors[home], c, 0.0), &view)).sum::<f32>() / cs.len().max(1) as f32
                    };
                    d(*a).total_cmp(&d(*b))
                });
            let party: Vec<w::Cell> = w::cells(&sim.interiors[home], far.unwrap_or(Side::Left))
                .into_iter()
                .filter(|c| matches!(past.at(c.side, c.i), Beyond::Room(..)) && w::cell_clear(&sim.interiors[home], c, 0))
                .collect();
            let mut pat = sim.interiors[home].front_door.inside;
            let mut face = sim.interiors[home].v;
            // The room the camera cuts open: your own, unless the knocked-through
            // wall is on the side the cutaway cuts down; then the flat next door,
            // where the same wall is a far one.
            let mut seen_from = home;
            if idx == 19 && party.len() >= 3 {
                // The middle of the wall to walk through, two cells along for the
                // boarded one, the first for the one under way.
                let mid = party.len() / 2;
                let (c0, c1, c2) = (party[mid], party[(mid + 2) % party.len()], party[0]);
                let mut next_door = None;
                for (c, times, plug) in [(c0, 2, false), (c1, 1, true)] {
                    for _ in 0..times {
                        if let Some(o) = w::knock(&mut sim.interiors[home], Some(&past), 0, c.side, c.i) {
                            breaks.push(o.fx(true));
                            if let Beyond::Room(j, js) = past.at(c.side, c.i) {
                                w::open_twin(&mut sim.interiors[j], js, 0, o.at, o.open, true);
                                if !plug {
                                    next_door = Some((j, js, o.at));
                                }
                            }
                        }
                    }
                    if plug {
                        if let Some(sc) = sim.interiors[home].scars.iter_mut().find(|s| s.side == c.side && s.cell == c.i) {
                            sc.plugged = true;
                        }
                    }
                }
                let intr = &mut sim.interiors[home];
                if let Some(d) = intr.inner_door.as_mut() {
                    d.removed = true;
                    d.destroyed = true;
                    d.open = true;
                    d.hp = 0.0;
                }
                if !intr.colliders.is_empty() {
                    let k = (intr.colliders.len() - 1) as u8;
                    intr.gone.push(k);
                    intr.furniture = intr.furniture.saturating_sub(1);
                }
                if c2.i != c0.i && c2.i != c1.i {
                    intr.work = Some(sim::home::Work {
                        job: sim::home::Job::Hole,
                        target: w::target(c2.side, c2.i),
                        done_min: 40.0,
                        paid: vec![],
                        floor: 0,
                        total_min: 120.0,
                    });
                }
                intr.curtains_closed = false;
                intr.stove_fuel_s = 400.0;
                intr.room_temp_c = 9.5;
                intr.revision = intr.revision.wrapping_add(1);
                pat = w::cell_point(&sim.interiors[home], &c0, -1.1);
                face = w::outward(&sim.interiors[home], c0.side);
                let view = sim::cutaway::View::from_offset(sim::cutaway::EYE_OFFSET);
                let centre = sim.interiors[home].origin;
                let near_side = sim::cutaway::depth_of(w::cell_point(&sim.interiors[home], &c0, 0.0), &view) < sim::cutaway::depth_of(centre, &view);
                if let (true, Some((j, js, at))) = (near_side, next_door) {
                    let them = &mut sim.interiors[j];
                    them.curtains_closed = false;
                    them.room_temp_c = 3.0;
                    them.revision = them.revision.wrapping_add(1);
                    let out = w::outward(&sim.interiors[j], js);
                    seen_from = j;
                    pat = at.sub(out.mul(1.6));
                    face = out;
                    // No stove next door: the last of the light, and a torch on the hole.
                    sim.hour = 24.0 * 3.0 + hm(15, 50);
                    sim.flashlight_on = true;
                }
            } else if idx == 21 && !party.is_empty() {
                // The party-wall cell farthest from the partition between the two
                // rooms, so the wall in front of you is the one to next door.
                let intr = &sim.interiors[home];
                let split: Vec<P2> = w::cells(intr, Side::Split).iter().map(|c| w::cell_point(intr, c, 0.0)).collect();
                let clear_of = |c: &w::Cell| {
                    let p = w::cell_point(intr, c, 0.0);
                    split.iter().map(|s| s.dist(p)).fold(f32::MAX, f32::min)
                };
                // ...and one the panel takes as the wall in front (not a corner).
                let picked = |c: &w::Cell| {
                    w::nearest_cell(intr, w::cell_point(intr, c, -0.75), 2.2).is_some_and(|(n, _)| n.side == c.side && n.i == c.i)
                };
                let c = *party
                    .iter()
                    .filter(|c| picked(c))
                    .max_by(|a, b| clear_of(a).total_cmp(&clear_of(b)))
                    .unwrap_or(&party[party.len() / 2]);
                pat = w::cell_point(&sim.interiors[home], &c, -0.75);
                face = w::outward(&sim.interiors[home], c.side);
            }
            let mut tracers = Vec::new();
            if matches!(idx, 20 | 38..=40) {
                // Two T-72B3 125 mm HE rounds (structural damage from
                // data/russia/forces.json) on the front of a block near yours whose
                // street side faces the camera, on the first and second floors up
                // (a round at a ground-floor front of glass comes in through it).
                let faces_eye = |j: usize| w::outward(&sim.interiors[j], Side::Front).dot(toward_eye);
                let near_home = sim.interiors[home].origin;
                let mut blocks: Vec<usize> = (0..sim.interiors.len())
                    .filter(|&j| {
                        let r = &sim.interiors[j];
                        r.num_floors >= 3 && r.kind != InteriorKind::BasementShelter && faces_eye(j) > 0.6
                    })
                    .collect();
                blocks.sort_by(|a, b| sim.interiors[*a].origin.dist(near_home).total_cmp(&sim.interiors[*b].origin.dist(near_home)));
                let mut target = None;
                let view = sim::cutaway::View::from_offset(sim::cutaway::EYE_OFFSET);
                let hidden = |at: P2| {
                    let near = heihe.city.buildings.iter().filter(|b| b.bank == sim::city::Bank::China && b.centroid.dist(at) < 120.0);
                    near.into_iter().any(|b| sim::cutaway::Prism::new(&b.footprint, b.height, &view).hides(at, &view, 1.0))
                };
                for j in blocks {
                    let intr = &sim.interiors[j];
                    let out_dir = w::outward(intr, Side::Front);
                    if idx > 37 && hidden(intr.front_door.outside.add(out_dir.mul(7.0))) {
                        continue;
                    }
                    let past_j = &sim.beyond[j];
                    let hits: Vec<(P2, P2, u8)> = w::cells(intr, Side::Front)
                        .iter()
                        .filter(|c| past_j.at(Side::Front, c.i) == Beyond::Street)
                        .enumerate()
                        .filter_map(|(k, c)| {
                            let floor = 1 + (k % 2) as u8;
                            let on = w::cell_point(intr, c, 0.0);
                            let street = on.add(out_dir.mul(60.0)).add(intr.u.mul(8.0));
                            let at = heihe.ground.burst_short(&sim.interiors, Spot::new(street, 1.9), Spot::on_floor(on.sub(out_dir.mul(1.5)), floor, 1.1))?.at;
                            (at.dist(on) < 0.6).then_some((street, at, floor))
                        })
                        .collect();
                    let picks: Vec<(P2, P2, u8)> = [1u8, 2u8].iter().filter_map(|f| hits.iter().find(|b| b.2 == *f).copied()).collect();
                    if picks.len() == 2 {
                        target = Some((j, picks));
                        break;
                    }
                }
                let sdmg = forces.vehicle_num("t72b3", "structural_dmg", 240.0);
                let wall = w::weapon_mul("t72b3");
                let mut out = sim::survival::TickOutput::default();
                if let Some((j, picks)) = target {
                    for (street, at, floor) in picks {
                        sim.explode_on_walls(at, floor, 7.8, 95.0, sdmg, wall, false, forces, false, &mut out);
                        tracers.push(TracerFx { from: [street.x, 1.9, -street.y], to: [at.x, floor as f32 * sim::interior::FLOOR_H + 1.1, -at.y], friendly: false, muzzle: true, rocket: false });
                    }
                    let intr = &sim.interiors[j];
                    pat = intr.front_door.outside.add(w::outward(intr, Side::Front).mul(if idx > 37 { 4.5 } else { 3.0 }));
                    face = w::outward(intr, Side::Front).mul(-1.0);
                    let house = intr.building_id;
                    if idx == 40 {
                        tracers.clear();
                    }
                    if idx == 39 {
                        tracers.clear();
                        out.breaks.clear();
                        let mut n = 0;
                        for k in 0..sim.interiors.len() {
                            if sim.interiors[k].building_id != house || sim.interiors[k].kind == InteriorKind::BasementShelter {
                                continue;
                            }
                            for win in &mut sim.interiors[k].windows {
                                (win.broken, win.film, win.boarded) = [(true, true, false), (true, false, true), (true, false, false), (false, false, false)][n % 4];
                                n += 1;
                            }
                            if k != j {
                                // Between the door and the windows, if there is wall there.
                                let dug = w::cells(&sim.interiors[k], Side::Front).last().map(|c| c.i);
                                let past_k = sim.beyond[k].clone();
                                for _ in 0..2 {
                                    dug.and_then(|i| w::knock(&mut sim.interiors[k], Some(&past_k), 0, Side::Front, i));
                                }
                            }
                            for s in sim.interiors[k].scars.iter_mut().filter(|s| s.floor == 1 && s.open > 0) {
                                s.plugged = true;
                            }
                        }
                        if let Some(f) = sim.interiors[j].floors.last_mut() {
                            f.fire = sim::fire::Fire::Burnt;
                        }
                    }
                }
                breaks.extend(out.breaks);
                sim.body = sim::survival::Body::default();
                sim.body.coat_bonus = 0.35;
            }
            sim.inv.tools = sim::home::HAMMER | sim::home::CROWBAR;
            sim.inv.boards = 4;
            sim.inv.nails = 30;
            sim.player_at = pat;
            sim.player_floor = 0;
            // The tick above was at dawn: the power was still on at 18:45 the evening before.
            sim.blackout &= idx != 40;
            sim.tick(&heihe.city, &heihe.ground, forces, &still, 0.05);
            sim.player_at = pat;
            sim.player_floor = 0;
            if matches!(idx, 20 | 38..=40) {
                sim.active_interior = None;
                sim.cutaway_interior = None;
            } else {
                sim.active_interior = Some(seen_from);
                sim.cutaway_interior = Some(seen_from);
                sim.active_interior_name = sim.interiors[seen_from].name.clone();
                sim.hands_free = true;
            }
            sim.player_facing = face.y.atan2(face.x);
            sim.player_anim = AnimState::Idle;
            sim.sms = None;
            sim.subtitle_ttl = 0.0;

            clock.hour = sim.hour;
            clock.speed = 1.0;
            clock.blackout = sim.blackout;
            clock.fog = 0.0;
            clock.flashlight_on = sim.flashlight_on;
            (pat, match idx { 19 | 20 => 2.3, 38..=40 => 1.8, _ => 1.45 }, tracers)
        }
        16 => {
            // 17: 11:20 on 27 January, the eleventh day, one floor up in your own
            // stairwell: a neighbour out of food (an old one, if the floor has one)
            // has come to the door, and you have rations.
            let still = sim::survival::SimInput { clock_running: true, ..Default::default() };
            sim.hour = sim::survival::DAWN_HOUR + 0.001;
            sim.tick(&heihe.city, &heihe.ground, forces, &still, 0.05);
            let home = sim.interiors.iter().position(|it| it.kind == InteriorKind::PlayerHome).unwrap_or(0);
            sim.player_at = sim.interiors[home].front_door.outside;
            sim.assault_over = true;
            sim.order_posted = true;
            sim.dawn_survived = true;
            for i in 0..sim.interiors.len() {
                sim.mark_swept(i);
            }
            sim.hour = sim::survival::DAWN_HOUR + 24.0 * 9.0 + 4.0 + 20.0 / 60.0;
            sim.mornings = 10;
            sim.deal_people();
            // The old household one floor up, or failing that anyone living there.
            let pick = (0..sim.people.flats.len())
                .filter(|&i| sim.people.flats[i].floor == 1 && sim.people.flats[i].household != sim::people::Household::Empty)
                .max_by_key(|&i| sim.people.flats[i].household.old() as u8);
            let mut pat = sim.interiors[home].stairwell_world();
            if let Some(i) = pick {
                let n = &mut sim.people.flats[i];
                n.fate = sim::people::Fate::Home;
                n.food_days = 0.5;
                n.hungry_days = 1.0;
                n.asking = Some(sim::people::Need::Food);
                n.trust = 0.3;
                let n = sim.people.flats[i].clone();
                if let Some(at) = sim.neighbour_at(&n) {
                    let st = sim.interiors[home].stairwell_world();
                    let d = st.sub(at);
                    let l = d.len().max(0.01);
                    pat = at.add(d.mul(1.6 / l));
                    let f = at.sub(pat);
                    sim.player_facing = f.y.atan2(f.x);
                }
            }
            sim.inv.food = 6;
            sim.inv.coal = 4;
            sim.player_at = pat;
            sim.player_floor = 1;
            sim.active_interior = Some(home);
            sim.cutaway_interior = Some(home);
            sim.active_interior_name = sim.interiors[home].name.clone();
            sim.squads.clear();
            sim.weather_override = Some(Weather::Clear);
            sim.weather = Weather::Clear;
            sim.fog_density = 0.0;
            sim.tick(&heihe.city, &heihe.ground, forces, &still, 0.05);
            sim.player_at = pat;
            sim.player_floor = 1;
            sim.player_anim = AnimState::Idle;
            sim.sms = None;
            sim.subtitle_ttl = 0.0;

            clock.hour = sim.hour;
            clock.speed = 1.0;
            clock.blackout = sim.blackout;
            clock.fog = 0.0;
            clock.flashlight_on = sim.flashlight_on;
            (pat, 1.5, Vec::new())
        }
        15 => {
            // 16: 08:40 on the ninth day of the occupation, at the morning market on
            // 文化街: sellers behind folding tables on the pavement, the grocer's
            // price in front of you.
            let still = sim::survival::SimInput { clock_running: true, ..Default::default() };
            sim.hour = sim::survival::DAWN_HOUR + 0.001;
            sim.tick(&heihe.city, &heihe.ground, forces, &still, 0.05);
            let home = sim.interiors.iter().position(|it| it.kind == InteriorKind::PlayerHome).unwrap_or(0);
            sim.player_at = sim.interiors[home].front_door.outside;
            sim.assault_over = true;
            sim.order_posted = true;
            sim.dawn_survived = true;
            for i in 0..sim.interiors.len() {
                sim.mark_swept(i);
            }
            sim.hour = sim::survival::DAWN_HOUR + 24.0 * 9.0 + 1.0 + 40.0 / 60.0;
            sim.mornings = 10;
            sim.tick(&heihe.city, &heihe.ground, forces, &still, 0.05);
            sim.place_stalls(&heihe.city, &heihe.ground);
            let tins = sim::money::get().goods.iter().position(|g| g.id == "tins").unwrap_or(0);
            let grocer = sim.seller_of(tins).unwrap_or(0);
            let mut pat = sim.player_at;
            if let Some((_, at)) = sim.market.stalls.get(grocer) {
                let f = sim.market.facing.get(grocer).copied().unwrap_or(0.0);
                let want = at.add(P2::new(f.cos(), f.sin()).mul(2.0));
                pat = heihe.ground.snap_walkable(want, 0.35, 2.0).unwrap_or(want);
                let d = at.sub(pat);
                sim.player_facing = d.y.atan2(d.x);
            }
            sim.player_at = pat;
            sim.squads.clear();
            sim.weather_override = Some(Weather::Clear);
            sim.weather = Weather::Clear;
            sim.fog_density = 0.0;
            sim.tick(&heihe.city, &heihe.ground, forces, &still, 0.05);
            sim.player_at = pat;
            sim.player_anim = AnimState::Idle;
            sim.sms = None;
            sim.subtitle_ttl = 0.0;

            clock.hour = sim.hour;
            clock.speed = 1.0;
            clock.blackout = sim.blackout;
            clock.fog = 0.0;
            clock.flashlight_on = sim.flashlight_on;
            (pat, 1.5, Vec::new())
        }
        14 => {
            // 15: 10:30 on 20 January, twelve metres short of the checkpoint by the
            // district government: concrete blocks across the road, sandbags at the
            // kerb, three men holding it.
            let still = sim::survival::SimInput { clock_running: true, ..Default::default() };
            sim.hour = sim::survival::DAWN_HOUR + 0.001;
            sim.tick(&heihe.city, &heihe.ground, forces, &still, 0.05);
            let home = sim.interiors.iter().position(|it| it.kind == InteriorKind::PlayerHome).unwrap_or(0);
            sim.player_at = sim.interiors[home].front_door.outside;
            sim.hour = 24.0 * 3.0 + hm(10, 30);
            sim.tick(&heihe.city, &heihe.ground, forces, &still, 0.05);
            let post = sim.occ.posts.get(1).cloned();
            let mut pat = sim.player_at;
            if let Some(p) = &post {
                let along = P2::new(p.yaw.cos(), p.yaw.sin());
                let want = p.at.add(along.mul(12.0));
                pat = heihe.ground.snap_walkable(want, 0.35, 3.0).unwrap_or(want);
                let d = p.at.sub(pat);
                sim.player_facing = d.y.atan2(d.x);
            }
            sim.player_at = pat;
            sim.blackout = true;
            sim.weather_override = Some(Weather::Clear);
            sim.weather = Weather::Clear;
            sim.fog_density = 0.0;
            sim.player_anim = AnimState::Idle;
            let posts = &sim.occ.posts;
            sim.squads.retain(|g| posts.iter().any(|p| p.squad == Some(g.id)));
            sim.sms = None;
            sim.subtitle_ttl = 0.0;
            sim.prompt.clear();

            clock.hour = sim.hour;
            clock.speed = 1.0;
            clock.blackout = true;
            clock.fog = 0.0;
            clock.flashlight_on = sim.flashlight_on;
            (pat, 1.7, Vec::new())
        }
        6 => {
            // 07: the evening of 18 January: the order sheet is up and the curfew on.
            let home = sim.interiors.iter().position(|it| it.kind == InteriorKind::PlayerHome).unwrap_or(0);
            let pat = sim.interiors[home].front_door.outside;
            let still = sim::survival::SimInput { clock_running: true, ..Default::default() };
            sim.hour = sim::survival::DAWN_HOUR + 0.001;
            sim.tick(&heihe.city, &heihe.ground, forces, &still, 0.05);
            sim.hour = 24.0 + hm(12, 1);
            sim.player_at = pat;
            sim.tick(&heihe.city, &heihe.ground, forces, &still, 0.05);
            sim.hour = 24.0 + hm(20, 10);
            sim.blackout = true;
            sim.weather_override = Some(Weather::Clear);
            sim.weather = Weather::Clear;
            sim.fog_density = 0.0;
            sim.player_at = pat;
            sim.player_anim = AnimState::Idle;
            sim.squads.clear();
            sim.subtitle_ttl = 0.0;

            clock.hour = sim.hour;
            clock.speed = 1.0;
            clock.blackout = true;
            clock.fog = 0.0;
            clock.flashlight_on = sim.flashlight_on;
            (pat, 1.0, Vec::new())
        }
        3 | 5 => {
            // 04: noon on 18 January, the morning after; 06: 17:00 on 3 March, the
            // evenings long by then. The clock no longer stops at 07:00.
            let pat = P2::new(-262.0, -322.0);
            // Step over 07:00 once, so the morning's own text is on screen.
            sim.hour = sim::survival::DAWN_HOUR + 0.001;
            let still = sim::survival::SimInput { clock_running: true, ..Default::default() };
            sim.tick(&heihe.city, &heihe.ground, forces, &still, 0.05);
            sim.sms = None;
            sim.hour = if idx == 3 { 24.0 + hm(12, 30) } else { 24.0 * 45.0 + hm(17, 0) };
            sim.blackout = true;
            sim.weather_override = Some(Weather::Clear);
            sim.weather = Weather::Clear;
            sim.fog_density = 0.0;
            sim.player_at = pat;
            sim.player_facing = 1.9;
            sim.player_anim = AnimState::Idle;
            sim.squads.clear();
            sim.tanks.clear();

            clock.hour = sim.hour;
            clock.speed = 1.0;
            clock.blackout = true;
            clock.fog = 0.0;
            clock.flashlight_on = sim.flashlight_on;
            (pat, 1.0, Vec::new())
        }
        8..=13 => {
            // The seasons, on Zhongyang Street and on the bank: 20 April (the snow
            // gone, the ice still in), 15 May (the river open, the first leaves),
            // 10 July at noon, 12 July in the rain, 5 October (the leaves turned),
            // 25 November (a week after freeze-up). Days counted from 17 January.
            let street = P2::new(-262.0, -322.0);
            let spawn = heihe.city.spawn;
            let bank = P2::new(spawn.x, heihe.city.bank_y(spawn.x) - 7.0);
            let (day, at_hour, weather, pat, zoom) = match idx {
                8 => (93.0, hm(13, 0), Weather::Clear, street, 1.0),
                9 => (118.0, hm(11, 0), Weather::Clear, bank, 0.75),
                10 => (174.0, hm(12, 30), Weather::Clear, street, 1.0),
                11 => (176.0, hm(15, 0), Weather::Rain, bank, 0.75),
                12 => (261.0, hm(14, 0), Weather::Clear, street, 1.0),
                _ => (312.0, hm(13, 0), Weather::Clear, bank, 0.75),
            };
            sim.hour = sim::survival::DAWN_HOUR + 0.001;
            let still = sim::survival::SimInput { clock_running: true, ..Default::default() };
            sim.tick(&heihe.city, &heihe.ground, forces, &still, 0.05);
            sim.sms = None;
            sim.hour = 24.0 * day + at_hour;
            sim.mornings = day as u32;
            sim.assault_over = true;
            sim.order_posted = true;
            sim.active_interior = None;
            sim.cutaway_interior = None;
            sim.passing = false;
            sim.sleeping = false;
            sim.body.asleep = false;
            sim.blackout = true;
            sim.weather_override = Some(weather);
            sim.weather = weather;
            sim.fog_density = 0.0;
            sim.tracks.clear();
            sim.player_floor = 0;
            sim.player_at = pat;
            sim.player_facing = 1.9;
            sim.player_anim = AnimState::Idle;
            sim.squads.clear();
            sim.tanks.clear();
            sim.subtitle_ttl = 0.0;

            clock.hour = sim.hour;
            clock.speed = 1.0;
            clock.blackout = true;
            clock.fog = 0.0;
            clock.flashlight_on = sim.flashlight_on;
            (pat, zoom, Vec::new())
        }
        _ => {
            // 05: asleep in the basement shelter at 22:00 on 18 January.
            let room_i = sim
                .interiors
                .iter()
                .position(|it| it.kind == InteriorKind::BasementShelter)
                .unwrap_or(0);
            let stove_p = sim.interiors[room_i].stove_at.unwrap_or_else(|| sim.interiors[room_i].to_world(0.5, sim.interiors[room_i].depth * 0.7));
            let pat = stove_p.lerp(sim.interiors[room_i].to_world(0.0, sim.interiors[room_i].split_v + 0.8), 0.55);
            {
                let intr = &mut sim.interiors[room_i];
                intr.curtains_closed = true;
                intr.stove_fuel_s = 60.0;
                intr.room_temp_c = 12.0;
            }
            sim.hour = 24.0 + hm(22, 0);
            sim.mornings = 1;
            sim.dawn_survived = true;
            sim.blackout = true;
            sim.weather_override = Some(Weather::Clear);
            sim.weather = Weather::Clear;
            sim.fog_density = 0.0;
            sim.player_at = pat;
            sim.player_anim = AnimState::Idle;
            sim.active_interior = Some(room_i);
            sim.cutaway_interior = Some(room_i);
            sim.current_room_temp = Some(12.0);
            sim.active_interior_name = sim.interiors[room_i].name.clone();
            sim.body.sheltered = true;
            sim.sleeping = true;
            sim.body.asleep = true;
            sim.slept_hours = 2.4;

            clock.hour = sim.hour;
            clock.speed = 1.0;
            clock.blackout = true;
            clock.fog = 0.0;
            clock.flashlight_on = sim.flashlight_on;
            (pat, 1.55, Vec::new())
        }
    }
}

fn run_interior(
    mut commands: Commands,
    plan: Option<ResMut<InteriorPlan>>,
    mut clock: ResMut<Clock>,
    mut player: Single<(&mut Player, &mut Transform)>,
    mut eye: Single<(&mut Eye, &mut Projection)>,
    mut exit: MessageWriter<AppExit>,
    mut warm: Local<u32>,
    (mut pending_tracers, mut pending_bursts, mut hold): (Local<Vec<TracerFx>>, Local<Vec<ExplosionFx>>, Local<f32>),
    time: Res<Time>,
    capturing: Query<(), With<Capturing>>,
    heihe: Res<crate::Heihe>,
    mut play: Option<ResMut<PlayState>>,
    (atlas, surface): (Option<Res<FigureAtlas>>, Res<crate::play::snow::Surface>),
    mut screen: Option<ResMut<MenuScreen>>,
    mut panel: Option<ResMut<crate::home_ui::HomePanel>>,
    (mut debris, mut clear_debris, floating): (Option<ResMut<crate::debris::Breaks>>, Option<ResMut<crate::debris::ClearDebris>>, Query<Entity, With<crate::play::TransientFx>>),
) {
    let Some(mut plan) = plan else { return };
    let (Some(play), Some(atlas)) = (play.as_deref_mut(), atlas.as_deref()) else {
        return;
    };

    if warming(&mut warm, &time) {
        return;
    }
    if !capturing.is_empty() {
        return;
    }
    if plan.index >= INTERIOR_NAMES.len() {
        if plan.frames > AFTER {
            let _ = std::fs::write(format!("{}/frame_times.txt", plan.dir), plan.report.join("\n") + "\n");
            exit.write(AppExit::Success);
        }
        plan.frames += 1;
        return;
    }

    if plan.frames == 0 {
        // The last picture's smoke stays in the last picture.
        for e in &floating {
            commands.entity(e).despawn();
        }
        let mut thrown = Vec::new();
        let mut aim = None;
        pending_bursts.clear();
        let (pat, zoom, tracers) = configure_interior_scene(plan.index, &heihe, &play.forces, &mut play.sim, &mut clock, &mut thrown, &mut aim, &mut pending_bursts);
        clock.overcast = crate::play::overcast(play.sim.weather);
        play.cursor_world = aim.map(|a| a.at);
        play.aim_h = aim.and_then(|a| a.h);
        play.aim_vehicle = aim.and_then(|a| a.vehicle);
        if let Some(d) = debris.as_deref_mut() {
            d.0.extend(thrown);
        }
        if let Some(c) = clear_debris.as_deref_mut() {
            c.0 = true;
        }
        play.started = true;
        if let Some(s) = screen.as_deref_mut() {
            let name = INTERIOR_NAMES[plan.index];
            *s = if name == "19_home_panel" || name == "22_room_panel" { MenuScreen::Home } else { MenuScreen::Playing };
            if let Some(p) = panel.as_deref_mut() {
                p.room = name == "22_room_panel";
                p.shown.clear();
            }
        }
        *pending_tracers = tracers;

        let (who, tf) = &mut *player;
        who.at = pat;
        let fy = if play.sim.active_interior.is_some() {
            play.sim.player_floor as f32 * sim::interior::FLOOR_H + 0.07
        } else {
            0.0
        };
        tf.translation = Vec3::new(pat.x, fy, -pat.y);
        tf.rotation = Quat::from_rotation_y(play.sim.player_facing + std::f32::consts::FRAC_PI_2);
        let (eye_c, proj) = &mut *eye;
        eye_c.zoom = zoom;
        set_zoom(proj, zoom);
    }

    if plan.frames == SETTLE - 2 && !pending_tracers.is_empty() {
        crate::gunnery::spawn_rounds(&mut commands, atlas, &pending_tracers, 0.3);
        pending_tracers.clear();
    }

    // A burst is taken a second and a bit after it goes off; the second and the
    // third go off after the first, the last of them only just now.
    if plan.frames == SETTLE - 2 && !pending_bursts.is_empty() {
        for (burst, wait) in pending_bursts.drain(..).zip([0.0, 0.62, 1.04]) {
            spawn_fx(&mut commands, atlas, &surface, &[], &[burst], wait);
        }
        *hold = time.elapsed_secs() + 1.15;
    }
    if time.elapsed_secs() < *hold {
        return;
    }

    if plan.frames > SETTLE / 2 && plan.frames < SETTLE {
        plan.times.push(time.delta_secs() * 1000.0);
    }
    if plan.frames == SETTLE {
        let line = timed(INTERIOR_NAMES[plan.index], std::mem::take(&mut plan.times));
        plan.report.push(line);
        let path = format!("{}/{}.png", plan.dir, INTERIOR_NAMES[plan.index]);
        commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
    }

    plan.frames += 1;
    if plan.frames > SETTLE + AFTER {
        plan.frames = 0;
        plan.index = next_interior(plan.index + 1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_place_asked_for_can_have_its_weather() {
        let views = places("1,-2,0.5,9;3,4,1,11.5, snow ;5,6,1,12,rain;7,8,1,9,mist;9,9,1,9,hail;9,9,1;");
        let seen: Vec<_> = views.iter().map(|v| (v.name, v.at.x, v.at.y, v.zoom, v.hour, v.weather)).collect();
        assert_eq!(
            seen,
            [
                ("at_01", 1.0, -2.0, 0.5, 9.0, Weather::Clear),
                ("at_02", 3.0, 4.0, 1.0, 11.5, Weather::Flurries),
                ("at_03", 5.0, 6.0, 1.0, 12.0, Weather::Rain),
                ("at_04", 7.0, 8.0, 1.0, 9.0, Weather::RiverFog),
            ]
        );
    }
}
