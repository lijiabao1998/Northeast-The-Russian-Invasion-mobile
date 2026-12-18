//! The light of Heihe, 50.25° north. On 17 January the sun never climbs above
//! nineteen degrees, it is down before four in the afternoon, and after that
//! the street belongs to sodium lamps and lit windows. The sun comes from the
//! sim's calendar (`sim::clock::sun_at`), so the days lengthen as a run goes on.

use crate::Clock;
use bevy::prelude::*;

#[derive(Component)]
pub struct Sun;

#[derive(Component)]
pub struct StreetLamp;

#[derive(Resource)]
pub struct GlowMaterials {
    pub lamps: Handle<StandardMaterial>,
    pub windows: Handle<StandardMaterial>,
}

/// The sun's height at noon on 17 January; the light was set against it, and a
/// higher sun later in the year is as bright as this one.
const NOON_ELEVATION: f32 = 18.8;

/// Elevation and azimuth of the sun in degrees. Azimuth is clockwise from north.
pub fn sun(hour: f32) -> (f32, f32) {
    sim::clock::sun_at(hour)
}

/// True when the cut-away glass is drawn unlit (in full day and full night); in
/// twilight it is lit, since no fixed colour matches the light there.
pub fn ghost_unlit(hour: f32) -> bool {
    let d = night(hour);
    d <= 0.0 || d >= 1.0
}

/// True when the street lamps are lit.
pub fn lamps_on(hour: f32) -> bool {
    night(hour) > 0.25
}

/// 0 in full day, 1 in full night.
pub fn night(hour: f32) -> f32 {
    let (elevation, _) = sun(hour);
    ((2.0 - elevation) / 9.0).clamp(0.0, 1.0)
}

/// The air as it is drawn: one colour laid over things by their distance from the camera.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Air {
    /// As bright as the screen is to show it: the engine lays this over a picture that has
    /// been exposed already, and does not expose it.
    colour: Vec3,
    /// How much of a thing is lost in it where it is thickest, 0 to 1.
    most: f32,
    /// Where it begins and where it is thickest, in metres from the camera. You stand 525
    /// from it; at zoom 1 the street is 494 at the foot of the picture and 559 at the top.
    from: f32,
    to: f32,
}

/// Air full of mist or snow by day, against a white wall in the shade. It is the bright haze
/// over Heihe in a photograph, #C6CFD9 (bus-2021 in docs/research/seasons-look.md), worked
/// back through the tone mapper; river mist over snow shows as #C6CED9 where it is thickest.
const DAY_AIR: Vec3 = Vec3::new(1.09, 1.27, 1.52);
/// At night, lit by the moon and the lamps there are.
const NIGHT_AIR: Vec3 = Vec3::new(0.312, 0.3952, 0.572);

/// How far river mist by day takes the sun's light and gives it back from every side, so
/// that hardly anything throws a shadow. Falling snow is too thin for that, and at night
/// nothing changes.
fn milky(fog: f32, dark: f32) -> f32 {
    ((fog - 0.45) / 0.45).clamp(0.0, 1.0) * (1.0 - dark)
}

/// The air at this thickness (`WorldSim::fog_density`). `white` is what a white wall in the
/// shade shows as on the screen; `room` is 1 in a room and 0 in the street.
fn air_at(dens: f32, dark: f32, white: f32, torch: bool, room: f32) -> Air {
    let day = 1.0 - dark;
    let torch = if torch { dens } else { 0.0 };
    let mut from = 485.0 + (1.0 - dens) * 60.0 + 16.0 * torch;
    let mut to = 578.0 + (1.0 - dens) * 80.0 + 26.0 * torch;
    // By day your room is clear of it: it begins behind the house.
    let inside = room * day;
    from += (from.max(536.0) - from) * inside;
    to += (to.max(580.0) - to) * inside;
    Air { colour: DAY_AIR * white * day + NIGHT_AIR * dark, most: dens * (0.85 * day + 0.58 * dark), from, to }
}

/// How fast the air clears when you come in, and closes when you go out: in a third of a second.
const ROOM_RATE: f32 = 3.0;

/// Lays the air over the picture.
pub fn air(
    time: Res<Time>,
    clock: Res<Clock>,
    ambient: Res<GlobalAmbientLight>,
    play: Option<Res<crate::play::PlayState>>,
    eye: Single<(&bevy::camera::Exposure, &mut bevy::pbr::DistanceFog), With<crate::Eye>>,
    mut room: Local<Option<f32>>,
    mut shown: Local<Option<Air>>,
) {
    let inside = if play.is_some_and(|p| p.sim.active_interior.is_some()) { 1.0 } else { 0.0 };
    let step = ROOM_RATE * time.delta_secs();
    let now = room.map_or(inside, |r| r + (inside - r).clamp(-step, step));
    *room = Some(now);
    let dens = clock.fog.clamp(0.0, 1.0);
    let (exposure, mut fog) = eye.into_inner();
    // Nothing to lay: the shaders leave the sum out as well (`apply`).
    let air = (dens >= 0.01)
        .then(|| air_at(dens, night(clock.hour), ambient.brightness * exposure.exposure(), clock.flashlight_on, now));
    if *shown == air && !fog.is_added() {
        return;
    }
    *shown = air;
    let (colour, start, end) = match air {
        Some(a) => (Color::linear_rgba(a.colour.x, a.colour.y, a.colour.z, a.most), a.from, a.to),
        None => (Color::NONE, 900.0, 1200.0),
    };
    fog.color = colour;
    fog.falloff = bevy::pbr::FogFalloff::Linear { start, end };
}

pub fn setup(mut commands: Commands) {
    commands.spawn((
        DirectionalLight { shadow_maps_enabled: true, illuminance: 20_000.0, ..default() },
        shadow_slab(1.0),
        Transform::default(),
        Sun,
    ));
}

/// One shadow cascade holding exactly what the camera sees at this zoom.
///
/// The camera is orthographic and looks down at 36°, so everything on screen
/// lies between D − 0.684·H + 1.7 − 1.695·h and D + 0.684·H + 1.7 from it, where
/// D is its distance from you, H the height of the view in metres and h the
/// height of a roof. The tallest things drawn are three 17-storey CMAB towers,
/// 51.7 m to the top of the parapet; the 100 m margin below covers roofs up to
/// 59 m. Casters nearer the sun than the slab are clamped onto it, so they still
/// cast. Orthographic depth does not change how big things are on screen,
/// so splitting the slab into several cascades buys little; one slab at zoom 1 is
/// about 0.09 m a texel, where three fixed cascades gave 0.15–0.20 m.
pub fn shadow_slab(zoom: f32) -> bevy::light::CascadeShadowConfig {
    let d = Vec3::from_array(sim::cutaway::EYE_OFFSET).length();
    let h = crate::VIEW_METRES / zoom;
    let far = d + 0.69 * h + 5.0;
    bevy::light::CascadeShadowConfigBuilder {
        num_cascades: 1,
        minimum_distance: (d - 0.69 * h - 100.0).max(1.0),
        first_cascade_far_bound: far,
        maximum_distance: far,
        ..default()
    }
    .build()
}

/// Rebuild the shadow slab when the zoom changes.
pub fn follow_zoom(eye: Single<&crate::Eye>, mut sun: Single<&mut bevy::light::CascadeShadowConfig, With<Sun>>, mut last: Local<f32>) {
    if eye.zoom == *last {
        return;
    }
    *last = eye.zoom;
    **sun = shadow_slab(eye.zoom);
}

pub fn apply(
    clock: Res<Clock>,
    mut sun_light: Single<(&mut DirectionalLight, &mut Transform), With<Sun>>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut clear: ResMut<ClearColor>,
    mut lamps: Query<&mut Visibility, With<StreetLamp>>,
    boards: Query<&MeshMaterial3d<StandardMaterial>, With<crate::boards::BoardMark>>,
    mut exposure: Single<&mut bevy::camera::Exposure>,
    glow: Option<Res<GlowMaterials>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    (cutaway, gfx, town, mut walls): (
        Option<Res<crate::Cutaway>>,
        Res<crate::graphics::Graphics>,
        Option<Res<crate::TownMaterials>>,
        ResMut<Assets<crate::surface::TownMaterial>>,
    ),
    (mut last, mut lamps_were_on, mut blackout_was, mut ghost_state, mut last_fog, mut last_cloud, mut flashlight_was, mut rained): (
        Local<f32>,
        Local<Option<bool>>,
        Local<Option<bool>>,
        Local<Option<u8>>,
        Local<f32>,
        Local<f32>,
        Local<Option<bool>>,
        Local<Option<f32>>,
    ),
) {
    let lamp_on = lamps_on(clock.hour) && !clock.blackout;
    if (clock.hour - *last).abs() < 0.004
        && *last != 0.0
        && *lamps_were_on == Some(lamp_on)
        && *blackout_was == Some(clock.blackout)
        && (clock.fog < 0.01) == (*last_fog < 0.01)
        && (clock.fog - *last_fog).abs() < 0.01
        && (clock.overcast - *last_cloud).abs() < 0.01
        && *flashlight_was == Some(clock.flashlight_on)
    {
        return;
    }
    *last = clock.hour;
    *last_fog = clock.fog;
    *last_cloud = clock.overcast;
    *flashlight_was = Some(clock.flashlight_on);
    let (elevation, azimuth) = sun(clock.hour);
    let dark = night(clock.hour);
    let (light, transform) = &mut *sun_light;

    // Where the sun is, or after dark a high pale moon so the roofs keep a shape.
    let (el, az) = if elevation > 0.5 { (elevation.max(4.0), azimuth) } else { (48.0, 150.0) };
    let (el, az) = (el.to_radians(), az.to_radians());
    let toward = Vec3::new(az.sin() * el.cos(), el.sin(), -az.cos() * el.cos());
    **transform = Transform::from_translation(toward * 400.0).looking_at(Vec3::ZERO, Vec3::Y);

    // Everything is in real units, so the lamps and the windows are always
    // as bright as they are. What changes between noon and night is the
    // camera: twelve stops of exposure by day, four after dark.
    let height = (elevation / NOON_ELEVATION).clamp(0.0, 1.0);
    if elevation > 0.5 {
        // Near white at noon, amber only as it nears the horizon.
        light.color = Color::srgb(1.0, 0.96 - 0.30 * (1.0 - height).powi(2), 0.90 - 0.55 * (1.0 - height).powi(2));
        light.illuminance = 3_000.0 + 19_000.0 * height;
    } else {
        light.color = Color::srgb(0.62, 0.72, 0.95);
        light.illuminance = 0.6;
    }
    let day_sky = Color::srgb(0.70, 0.81, 0.98);
    let night_sky = Color::srgb(0.30, 0.38, 0.62);
    ambient.color = day_sky.mix(&night_sky, dark);
    ambient.brightness = 2_100.0 * (1.6f32 / 2_100.0).powf(dark);
    exposure.ev100 = 10.7 - 6.3 * dark;
    clear.0 = Color::srgb(0.56, 0.68, 0.84).mix(&Color::srgb(0.015, 0.02, 0.05), dark);
    // Under rain cloud the sun is a fifth as bright and casts almost no shadow; the
    // light comes from the whole grey sky, and the eye opens a little for it.
    let cloud = clock.overcast.clamp(0.0, 1.0);
    if cloud > 0.0 {
        light.illuminance *= 1.0 - 0.8 * cloud;
        ambient.color = ambient.color.mix(&Color::srgb(0.72, 0.74, 0.78), cloud);
        exposure.ev100 -= 0.7 * cloud * (1.0 - dark);
        clear.0 = clear.0.mix(&Color::srgb(0.60, 0.62, 0.66).mix(&Color::srgb(0.015, 0.02, 0.05), dark), cloud);
    }
    let milk = milky(clock.fog, dark);
    if milk > 0.0 {
        light.illuminance *= 1.0 - 0.8 * milk;
        ambient.color = ambient.color.mix(&Color::srgb(0.78, 0.82, 0.88), milk);
        ambient.brightness *= 1.0 + 0.2 * milk;
        clear.0 = clear.0.mix(&Color::srgb(0.78, 0.81, 0.85), milk);
    }
    if clock.flashlight_on && clock.fog >= 0.01 {
        exposure.ev100 -= 0.25 * clock.fog.min(1.0) * dark;
    }

    // The lamps are hidden by day rather than dimmed to nothing: a light of zero
    // intensity is still clustered and still shaded in every pixel it reaches, which
    // cost 3 to 7 ms of GPU time a frame at 3200 x 1800 by day, with the depth prepass
    // on, and more without it (--bench, November 2026). Lights
    // and materials are touched only when the lamps switch, since changing a
    // material makes Bevy prepare everything drawn with it again.
    // The cut-away glass. Unlit, it costs nothing extra, but an unlit colour takes
    // neither light nor exposure, so its colour is set by hand: white in full day, the
    // night sky's dark in full night (both match the lit glass). In twilight the light
    // and the exposure change too fast for any fixed colour to match, and an unlit
    // tint there was a grey veil twice as bright as the lit glass, so in twilight it is
    // lit. Lit and unlit share one pipeline (unlit is a flag in the material's uniform),
    // so switching only prepares the material again.
    if !gfx.ghost_lit {
        let state = if dark <= 0.0 { 0 } else if dark >= 1.0 { 2 } else { 1 };
        if *ghost_state != Some(state) {
            *ghost_state = Some(state);
            if let Some(mut ghost) = cutaway.as_ref().and_then(|c| materials.get_mut(&c.ghost)) {
                ghost.unlit = state != 1;
                let colour = if state == 2 { Color::srgb(0.07, 0.08, 0.13) } else { Color::WHITE };
                ghost.base_color = colour.with_alpha(0.16);
            }
        }
    }

    let lamp_on = lamps_on(clock.hour) && !clock.blackout;
    if *lamps_were_on != Some(lamp_on) {
        *lamps_were_on = Some(lamp_on);
        for mut lamp in &mut lamps {
            *lamp = if lamp_on { Visibility::Inherited } else { Visibility::Hidden };
        }
        if let Some(mut m) = glow.as_ref().and_then(|g| materials.get_mut(&g.lamps)) {
            let k = if lamp_on { 1.0 } else { 0.0 };
            m.emissive = LinearRgba::new(160.0 * k, 96.0 * k, 34.0 * k, 1.0);
        }
    }
    if *blackout_was != Some(clock.blackout) {
        *blackout_was = Some(clock.blackout);
        if let Some(mut wm) = glow.as_ref().and_then(|g| materials.get_mut(&g.windows)) {
            if clock.blackout {
                wm.emissive = LinearRgba::BLACK;
                wm.base_color = Color::srgb(0.04, 0.05, 0.08);
            } else {
                wm.emissive = LinearRgba::new(22.0, 14.5, 6.6, 1.0);
                wm.base_color = Color::WHITE;
            }
        }
        let board_em = if clock.blackout { LinearRgba::BLACK } else { LinearRgba::new(30.0, 30.0, 30.0, 1.0) };
        for mat_h in &boards {
            if let Some(mut bm) = materials.get_mut(&mat_h.0) {
                bm.emissive = board_em;
            }
        }
    }

    // Skip the per-fragment fog calculation only while its alpha is zero.
    // Keep the camera pipeline warm and change uniforms once per transition.
    if let Some(town) = town.as_deref() {
        let on = clock.fog >= 0.01;
        for handle in [&town.matte, &town.leafy, &town.glass, &town.window_glow, &town.lamp_glow]
            .into_iter().chain(cutaway.as_ref().map(|c| &c.ghost))
        {
            if materials.get(handle).is_some_and(|m| m.fog_enabled != on) {
                if let Some(mut m) = materials.get_mut(handle) {
                    m.fog_enabled = on;
                }
            }
        }
        // The streets stay wet for a while after the rain. In a few steps: every change
        // has the whole town prepared again.
        if cloud > 0.0 {
            *rained = Some(clock.hour);
        }
        let dry = rained.map_or(f32::MAX, |at| (clock.hour - at).abs());
        let wet = if cloud > 0.0 { 1.0 } else if dry < 0.6 { 0.6 } else if dry < 1.6 { 0.3 } else { 0.0 };
        let now = crate::surface::Weather { power: !clock.blackout, wet, fog: on };
        if walls.get(&town.town).is_some_and(|m| crate::surface::weather_now(m) != now) {
            if let Some(mut m) = walls.get_mut(&town.town) {
                crate::surface::set_weather(&mut m, now);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::pbr::{DistanceFog, FogFalloff};

    /// The sky as the game has it, with a camera under it and nothing to light.
    fn sky() -> (App, Entity) {
        let mut app = App::new();
        app.insert_resource(Clock { hour: 1.0, speed: 1.0, running: false, blackout: false, fog: 0.0, overcast: 0.0, flashlight_on: false })
            .insert_resource(crate::graphics::Graphics::from_env())
            .init_resource::<Time>()
            .init_resource::<GlobalAmbientLight>()
            .init_resource::<ClearColor>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<Assets<crate::surface::TownMaterial>>()
            .add_systems(Startup, setup)
            .add_systems(Update, (apply, air).chain());
        let eye = app.world_mut().spawn((crate::Eye { zoom: 1.0, cam_pan: default() }, bevy::camera::Exposure::default(), DistanceFog::default())).id();
        (app, eye)
    }

    /// The air and the light at this hour: its colour, how much is lost in it at the far
    /// end, from where to where, and what a white wall in the shade shows as.
    fn at(app: &mut App, eye: Entity, hour: f32, fog: f32, overcast: f32, torch: bool) -> (Vec3, f32, f32, f32, f32) {
        let mut clock = app.world_mut().resource_mut::<Clock>();
        (clock.hour, clock.fog, clock.overcast, clock.flashlight_on) = (hour, fog, overcast, torch);
        app.update();
        let seen = app.world().entity(eye);
        let air = seen.get::<DistanceFog>().unwrap();
        let FogFalloff::Linear { start, end } = air.falloff else { panic!("not linear") };
        let colour = air.color.to_linear();
        let wall = app.world().resource::<GlobalAmbientLight>().brightness * seen.get::<bevy::camera::Exposure>().unwrap().exposure();
        (Vec3::new(colour.red, colour.green, colour.blue), colour.alpha, start, end, wall)
    }

    /// Flurries at both ends of what the rules have, rain, river mist, and the most there can be.
    const AIRS: [(f32, f32); 5] = [(0.25, 0.0), (0.35, 0.0), (0.12, 1.0), (0.92, 0.0), (1.0, 0.0)];

    #[test]
    fn the_air_is_lit_like_the_street_it_is_in() {
        // It used to be given in candelas, 900 times what the screen shows as white, and
        // any of it by day was a white sheet.
        let (mut app, eye) = sky();
        let mut days = 0;
        for day in (0..365).step_by(13) {
            for quarter in 0..96 {
                let hour = day as f32 * 24.0 + quarter as f32 * 0.25 + 0.01;
                for (fog, overcast) in AIRS {
                    for torch in [false, true] {
                        let (colour, most, from, to, wall) = at(&mut app, eye, hour, fog, overcast, torch);
                        assert!(colour.max_element() < 3.0, "{colour} at {hour}");
                        assert!((0.0..=0.85).contains(&most) && to > from + 40.0, "{most} from {from} to {to} at {hour}");
                        if night(hour) <= 0.0 {
                            days += 1;
                            assert!(colour.min_element() > wall && colour.max_element() < 1.6 * wall, "{colour} against {wall} at {hour}");
                        }
                    }
                }
            }
        }
        assert!(days > 5_000, "{days}");
    }

    #[test]
    fn the_night_keeps_the_air_it_had() {
        let (mut app, eye) = sky();
        for hour in [0.5, 3.0, 18.0, 21.0, 23.9, 24.0 * 180.0 + 0.5] {
            assert_eq!(night(hour), 1.0, "{hour}");
            for (fog, overcast) in AIRS {
                for torch in [false, true] {
                    let (colour, most, from, to, wall) = at(&mut app, eye, hour, fog, overcast, torch);
                    let lit = if torch { fog } else { 0.0 };
                    assert!(colour.abs_diff_eq(Vec3::new(0.30, 0.38, 0.55) * 1.6 * 0.65, 1e-4), "{colour}");
                    assert!((most - fog * 0.58).abs() < 1e-5);
                    assert!((from - (485.0 + (1.0 - fog) * 60.0 + 16.0 * lit)).abs() < 1e-3);
                    assert!((to - (578.0 + (1.0 - fog) * 80.0 + 26.0 * lit)).abs() < 1e-3);
                    let ev = 10.7f32 - 6.3 - 0.25 * lit;
                    assert!((wall - 1.6 * 2f32.powf(-ev) / 1.2).abs() < 1e-5);
                }
            }
        }
    }

    #[test]
    fn your_room_is_clear_by_day_and_the_night_the_same_indoors_and_out() {
        let you = Vec3::from_array(sim::cutaway::EYE_OFFSET).length();
        for (fog, _) in AIRS {
            for torch in [false, true] {
                let day = air_at(fog, 0.0, 1.05, torch, 1.0);
                assert!(day.from >= you + 10.0 && day.to >= day.from + 40.0, "{day:?}");
                assert_eq!(air_at(fog, 1.0, 0.06, torch, 1.0), air_at(fog, 1.0, 0.06, torch, 0.0));
            }
        }
    }

    #[test]
    fn only_river_mist_by_day_softens_the_sun() {
        for (fog, _) in &AIRS[..3] {
            assert_eq!(milky(*fog, 0.0), 0.0);
        }
        assert_eq!(milky(0.92, 0.0), 1.0);
        assert_eq!(milky(0.92, 1.0), 0.0);
    }
}
