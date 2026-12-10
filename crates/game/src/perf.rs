//! The frame time, on screen and in the log, for measuring on a phone.
//!
//! On screen, in a small line at the top middle (above the game's notices): the
//! median frame time of the last two seconds, the frames a second it comes to,
//! and the slowest frame in twenty (95th percentile). Every five seconds a line
//! goes to the log (logcat on Android), starting `NEPERF`, which the emulator
//! check in CI looks for:
//!
//! `NEPERF median_ms=… p95_ms=… fps=… frames=… rss_mb=… started=… paused=… player=x,y ammo=…`
//!
//! (`ammo` is the rounds left, so the check can tell that 开火 fired.)
//!
//! `rss_mb` is the memory the game holds (resident set, from /proc/self/status on
//! Android and Linux; 0 where there is no /proc).

use std::collections::VecDeque;

use bevy::prelude::*;

use crate::play::PlayState;

pub fn install(app: &mut App) {
    app.init_resource::<FrameLog>().add_systems(Startup, spawn_readout).add_systems(Last, measure);
}

/// Frame times kept for the readout: about two seconds at 60 frames a second.
const KEEP: usize = 120;

#[derive(Resource, Default)]
struct FrameLog {
    ms: VecDeque<f32>,
    frames: u64,
    since_shown: f32,
    since_logged: f32,
}

#[derive(Component)]
struct PerfText;

fn spawn_readout(mut commands: Commands, assets: Res<AssetServer>) {
    let font: Handle<Font> = assets.load("fonts/NotoSansSC-VF.ttf");
    commands.spawn((
        PerfText,
        Text::new(""),
        TextFont { font: font.into(), font_size: bevy::text::FontSize::Px(12.0), ..default() },
        TextColor(Color::srgba(1.0, 1.0, 0.85, 0.9)),
        Node { position_type: PositionType::Absolute, top: Val::Px(4.0), left: Val::Percent(50.0), margin: UiRect::left(Val::Px(-90.0)), ..default() },
        GlobalZIndex(40),
        bevy::picking::prelude::Pickable::IGNORE,
    ));
}

/// The memory the game holds, in MB: VmRSS from /proc/self/status (Android, Linux).
fn rss_mb() -> f32 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines()
                .find_map(|l| l.strip_prefix("VmRSS:"))
                .and_then(|v| v.trim().trim_end_matches("kB").trim().parse::<f32>().ok())
        })
        .map_or(0.0, |kb| kb / 1024.0)
}

/// The median and the 95th percentile of some frame times.
pub fn median_p95(ms: impl Iterator<Item = f32>) -> (f32, f32) {
    let mut v: Vec<f32> = ms.collect();
    if v.is_empty() {
        return (0.0, 0.0);
    }
    v.sort_by(|a, b| a.total_cmp(b));
    let at = |q: f32| v[((v.len() - 1) as f32 * q).round() as usize];
    (at(0.5), at(0.95))
}

fn measure(
    time: Res<Time<Real>>,
    mut log: ResMut<FrameLog>,
    mut text: Single<&mut Text, With<PerfText>>,
    play: Option<Res<PlayState>>,
) {
    let dt = time.delta_secs();
    if dt <= 0.0 {
        return;
    }
    log.frames += 1;
    log.ms.push_back(dt * 1000.0);
    while log.ms.len() > KEEP {
        log.ms.pop_front();
    }
    log.since_shown += dt;
    log.since_logged += dt;
    if log.since_shown < 0.5 {
        return;
    }
    log.since_shown = 0.0;
    let (median, p95) = median_p95(log.ms.iter().copied());
    let fps = if median > 0.0 { 1000.0 / median } else { 0.0 };
    text.0 = format!("每帧 {median:.1} ms · {fps:.0} fps · 慢帧 {p95:.0} ms");
    if log.since_logged >= 5.0 {
        log.since_logged = 0.0;
        let (started, paused, x, y, ammo) = match play.as_deref() {
            Some(p) => (p.started, p.paused, p.sim.player_at.x, p.sim.player_at.y, p.sim.inv.ammo),
            None => (false, false, 0.0, 0.0, 0),
        };
        info!(
            "NEPERF median_ms={median:.1} p95_ms={p95:.1} fps={fps:.1} frames={} rss_mb={:.0} started={started} paused={paused} player={x:.1},{y:.1} ammo={ammo}",
            log.frames,
            rss_mb()
        );
    }
}
