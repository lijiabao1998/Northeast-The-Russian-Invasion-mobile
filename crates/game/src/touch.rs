//! Touch controls for a phone: a stick on the left and buttons on the right.
//!
//! They press the same keys the keyboard does (`ButtonInput<KeyCode>`), so the
//! game reads one set of inputs and nothing in `play.rs` had to change. The stick
//! walks; running is its own button, because running is heard.
//!
//! Fingers are read from the raw touch messages and tested against the buttons'
//! rectangles, as DefendTaipei-Android does, so a tap that starts and ends between
//! two slow frames still counts. On a desktop `NORTHEAST_TOUCH=1` shows the pad and
//! the left mouse button stands in for one finger.
//!
//! A finger that comes down anywhere else works the menus and the game's own
//! buttons as the mouse pointer would: it moves the pointer there, presses and lets
//! go, always a frame or more apart. Bevy's own touch pointers are turned off; a tap
//! that started and ended between two frames was lost with them (seen on the
//! emulator in CI, at a frame every two seconds). Only the pointer moves: the
//! game's mouse buttons are not pressed, so a tap is never a shot.
//!
//! Every time the screen changes, the rectangles of the buttons on it go to the log
//! as `NEPAD` lines, so the emulator check in CI knows where to tap.

use bevy::{
    camera::RenderTarget,
    input::{
        mouse::{MouseButtonInput, MouseScrollUnit, MouseWheel},
        touch::{TouchInput, TouchPhase},
        ButtonState, InputSystems,
    },
    picking::{
        input::PointerInputSettings,
        pointer::{Location, PointerAction, PointerButton, PointerId, PointerInput},
        prelude::Pickable,
    },
    prelude::*,
    window::{PrimaryWindow, WindowRef},
};

use crate::menu_ui::MenuScreen;

/// How far the stick's knob can travel from where the thumb came down, in logical pixels.
pub const STICK_RADIUS: f32 = 56.0;

/// Under this share of the radius the stick does nothing, so a resting thumb does not walk.
const STICK_DEAD: f32 = 0.25;

/// The stick's patch: from this far above the bottom edge (the body's line of
/// numbers runs along the bottom), this wide and tall.
pub const STICK_BOTTOM: f32 = 60.0;
pub const STICK_ZONE: f32 = 2.0 * STICK_RADIUS + 96.0;

/// The big buttons on the right, and the gap between buttons.
const BTN: f32 = 58.0;
const GAP: f32 = 6.0;

pub fn install(app: &mut App) {
    app.init_resource::<TouchPad>()
        .insert_resource(PointerInputSettings { is_touch_enabled: false, is_mouse_enabled: true })
        .add_systems(Startup, spawn_pad)
        // After Bevy reads the keyboard, and before picking reads the pointer, so a
        // press and the release written a frame later are seen in different frames.
        .add_systems(
            PreUpdate,
            (read_fingers, press_keys).chain().after(InputSystems).before(bevy::picking::PickingSystems::ProcessInput),
        )
        .add_systems(Update, (show_pad, move_knob, log_buttons));
}

/// A finger on the screen, or the left mouse button standing in for one.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Finger {
    Touch(u64),
    Mouse,
}

/// What the fingers on the pad are asking for.
#[derive(Resource, Default)]
pub struct TouchPad {
    /// The stick's push from where the thumb came down, in logical pixels, screen
    /// axes (+y is down).
    pub stick: Vec2,
    stick_finger: Option<Finger>,
    stick_origin: Vec2,
    /// Keys held by a finger on a button.
    held: Vec<(Finger, KeyCode)>,
    /// Keys pressed since the last frame. Each is held for at least one frame, so a
    /// tap that starts and ends between two frames still counts.
    taps: Vec<KeyCode>,
    /// Keys the pad pressed last frame; only these does it release.
    pressed: Vec<KeyCode>,
    /// Zoom steps asked for since the last frame (+ is closer).
    zoom: f32,
    /// The mouse went down on the pad: keep the game from reading it as a shot.
    mouse_on_pad: bool,
    /// The finger working the menus through the mouse pointer, and where the
    /// pointer is.
    pointer_finger: Option<u64>,
    pointer_at: Vec2,
    /// The pointer was pressed this frame; a lift in the same frame waits here.
    pressed_now: bool,
    release_next: bool,
}

/// The keys the stick presses: up, down, left and right of the screen, the way
/// W, S, A and D walk, and two of them on the diagonals (eight directions).
pub fn stick_keys(push: Vec2) -> Vec<KeyCode> {
    let len = push.length();
    if len < STICK_RADIUS * STICK_DEAD {
        return Vec::new();
    }
    let d = push / len;
    // sin 22.5°: past it, a direction is part of the push.
    const SIDE: f32 = 0.3827;
    let mut keys = Vec::new();
    if d.y < -SIDE {
        keys.push(KeyCode::KeyW);
    }
    if d.y > SIDE {
        keys.push(KeyCode::KeyS);
    }
    if d.x > SIDE {
        keys.push(KeyCode::KeyD);
    }
    if d.x < -SIDE {
        keys.push(KeyCode::KeyA);
    }
    keys
}

#[derive(Component)]
struct PadRoot;

#[derive(Component)]
struct StickZone;

#[derive(Component)]
struct StickKnob;

/// One button. `Zoom` sends the mouse wheel instead of a key.
#[derive(Component, Clone, Copy)]
enum PadButton {
    Key(KeyCode),
    Zoom(f32),
}

fn spawn_pad(mut commands: Commands, assets: Res<AssetServer>) {
    let font: Handle<Font> = assets.load("fonts/NotoSansSC-VF.ttf");
    let root = commands
        .spawn((
            PadRoot,
            Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() },
            GlobalZIndex(10),
            Pickable::IGNORE,
            Visibility::Hidden,
        ))
        .id();

    // The stick: a wide patch in the lower left, so the thumb finds it without looking.
    // The ring and knob are drawn in its middle; the push is measured from wherever
    // the thumb comes down.
    let stick = commands
        .spawn((
            StickZone,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(8.0),
                bottom: Val::Px(STICK_BOTTOM),
                width: Val::Px(STICK_ZONE),
                height: Val::Px(STICK_ZONE),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|z| {
            z.spawn((
                Node {
                    width: Val::Px(2.0 * STICK_RADIUS),
                    height: Val::Px(2.0 * STICK_RADIUS),
                    border: UiRect::all(Val::Px(2.0)),
                    border_radius: BorderRadius::MAX,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BackgroundColor(Color::srgba(0.05, 0.06, 0.08, 0.28)),
                BorderColor::all(Color::srgba(0.9, 0.92, 0.95, 0.45)),
                Pickable::IGNORE,
            ))
            .with_children(|ring| {
                ring.spawn((
                    StickKnob,
                    Node { width: Val::Px(48.0), height: Val::Px(48.0), border_radius: BorderRadius::MAX, ..default() },
                    BackgroundColor(Color::srgba(0.92, 0.94, 0.97, 0.55)),
                    Pickable::IGNORE,
                ));
            });
        })
        .id();
    commands.entity(root).add_child(stick);

    // The buttons, bottom right. Rows from the top; the action key is twice as wide.
    let rows: [&[(&str, PadButton, f32)]; 3] = [
        &[
            ("吃", PadButton::Key(KeyCode::KeyZ), 1.0),
            ("喝", PadButton::Key(KeyCode::KeyX), 1.0),
            ("绷带", PadButton::Key(KeyCode::KeyQ), 1.0),
            ("暖贴", PadButton::Key(KeyCode::KeyC), 1.0),
        ],
        &[
            ("手电", PadButton::Key(KeyCode::KeyL), 1.0),
            ("顶门\n添火", PadButton::Key(KeyCode::KeyT), 1.0),
            ("上楼", PadButton::Key(KeyCode::PageUp), 1.0),
            ("下楼", PadButton::Key(KeyCode::PageDown), 1.0),
        ],
        &[
            ("睡觉", PadButton::Key(KeyCode::KeyJ), 1.0),
            ("跑", PadButton::Key(KeyCode::ShiftLeft), 1.0),
            ("E 动作", PadButton::Key(KeyCode::KeyE), 2.0),
        ],
    ];
    let grid = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(10.0),
                bottom: Val::Px(10.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(GAP),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    for row in rows {
        let line = commands
            .spawn((Node { flex_direction: FlexDirection::Row, column_gap: Val::Px(GAP), ..default() }, Pickable::IGNORE))
            .id();
        for &(label, what, span) in row {
            let width = BTN * span + GAP * (span - 1.0);
            let big = matches!(what, PadButton::Key(KeyCode::KeyE));
            let b = spawn_button(&mut commands, &font, label, what, Vec2::new(width, BTN), big);
            commands.entity(line).add_child(b);
        }
        commands.entity(grid).add_child(line);
    }
    commands.entity(root).add_child(grid);

    // The game's own keys in a column on the right edge, under the clock and above
    // the big buttons.
    let side: [(&str, PadButton); 5] = [
        ("菜单", PadButton::Key(KeyCode::Escape)),
        ("地图", PadButton::Key(KeyCode::KeyM)),
        ("快进", PadButton::Key(KeyCode::Tab)),
        ("放大", PadButton::Zoom(1.0)),
        ("缩小", PadButton::Zoom(-1.0)),
    ];
    let column = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(10.0),
                top: Val::Px(130.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(GAP),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    for (label, what) in side {
        let b = spawn_button(&mut commands, &font, label, what, Vec2::new(54.0, 36.0), false);
        commands.entity(column).add_child(b);
    }
    commands.entity(root).add_child(column);
}

fn spawn_button(commands: &mut Commands, font: &Handle<Font>, label: &str, what: PadButton, size: Vec2, big: bool) -> Entity {
    commands
        .spawn((
            what,
            Node {
                width: Val::Px(size.x),
                height: Val::Px(size.y),
                border: UiRect::all(Val::Px(1.5)),
                border_radius: BorderRadius::all(Val::Px(10.0)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(if big { Color::srgba(0.80, 0.52, 0.16, 0.55) } else { Color::srgba(0.06, 0.07, 0.09, 0.50) }),
            BorderColor::all(Color::srgba(0.92, 0.94, 0.97, 0.50)),
            Pickable::IGNORE,
        ))
        .with_children(|b| {
            b.spawn((
                Text::new(label),
                TextFont { font: font.clone().into(), font_size: bevy::text::FontSize::Px(if big { 18.0 } else { 14.0 }), ..default() },
                TextColor(Color::WHITE),
                TextLayout::justify(Justify::Center),
                Pickable::IGNORE,
            ));
        })
        .id()
}

/// A node's rectangle on screen, in logical pixels (the units touches come in).
fn node_rect(node: &ComputedNode, at: &UiGlobalTransform) -> Rect {
    let inv = node.inverse_scale_factor();
    Rect::from_center_size(at.translation * inv, node.size() * inv)
}

/// What a finger coming down, moving or lifting does.
enum Phase {
    Down,
    Move,
    Up,
}

/// Read the fingers (and the mouse) and work out what they hold.
#[allow(clippy::too_many_arguments)]
fn read_fingers(
    mut touches: MessageReader<TouchInput>,
    mut clicks: MessageReader<MouseButtonInput>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    window: Option<Single<(Entity, &Window), With<PrimaryWindow>>>,
    zone: Option<Single<(&ComputedNode, &UiGlobalTransform, &InheritedVisibility), With<StickZone>>>,
    buttons: Query<(&PadButton, &ComputedNode, &UiGlobalTransform, &InheritedVisibility)>,
    live: Res<Touches>,
    mut pointer: MessageWriter<PointerInput>,
    mut pad: ResMut<TouchPad>,
) {
    // The mouse pointer, moved by a finger that is not on the pad.
    let target = window.as_ref().and_then(|w| RenderTarget::Window(WindowRef::Primary).normalize(Some(w.0)));
    let mut send = |action: PointerAction, at: Vec2| {
        if let Some(target) = target.clone() {
            pointer.write(PointerInput::new(PointerId::Mouse, Location { target, position: at }, action));
        }
    };
    pad.pressed_now = false;
    if std::mem::take(&mut pad.release_next) {
        send(PointerAction::Release(PointerButton::Primary), pad.pointer_at);
    }

    let mut seen: Vec<(Finger, Phase, Vec2)> = Vec::new();
    for t in touches.read() {
        let phase = match t.phase {
            TouchPhase::Started => Phase::Down,
            TouchPhase::Moved => Phase::Move,
            TouchPhase::Ended | TouchPhase::Canceled => Phase::Up,
        };
        seen.push((Finger::Touch(t.id), phase, t.position));
    }
    let cursor = window.as_ref().and_then(|w| w.1.cursor_position());
    for c in clicks.read() {
        if c.button != MouseButton::Left {
            continue;
        }
        let phase = if c.state == ButtonState::Pressed { Phase::Down } else { Phase::Up };
        seen.push((Finger::Mouse, phase, cursor.unwrap_or(Vec2::NEG_ONE)));
    }
    if let Some(at) = cursor {
        if pad.stick_finger == Some(Finger::Mouse) {
            seen.push((Finger::Mouse, Phase::Move, at));
        }
    }

    for (finger, phase, at) in seen {
        match phase {
            Phase::Down => {
                let on_stick = zone.as_ref().is_some_and(|z| z.2.get() && node_rect(z.0, z.1).contains(at));
                let mut on_pad = false;
                if on_stick && pad.stick_finger.is_none() {
                    pad.stick_finger = Some(finger);
                    pad.stick_origin = at;
                    pad.stick = Vec2::ZERO;
                    on_pad = true;
                } else {
                    for (what, node, t, vis) in &buttons {
                        if !vis.get() || !node_rect(node, t).contains(at) {
                            continue;
                        }
                        on_pad = true;
                        match *what {
                            PadButton::Key(k) => {
                                pad.held.push((finger, k));
                                pad.taps.push(k);
                            }
                            PadButton::Zoom(step) => pad.zoom += step,
                        }
                    }
                }
                if finger == Finger::Mouse {
                    pad.mouse_on_pad = on_pad;
                }
                if let (Finger::Touch(id), false, None) = (finger, on_pad, pad.pointer_finger) {
                    pad.pointer_finger = Some(id);
                    let delta = at - pad.pointer_at;
                    pad.pointer_at = at;
                    pad.pressed_now = true;
                    send(PointerAction::Move { delta }, at);
                    send(PointerAction::Press(PointerButton::Primary), at);
                }
            }
            Phase::Move => {
                if pad.stick_finger == Some(finger) {
                    pad.stick = (at - pad.stick_origin).clamp_length_max(STICK_RADIUS);
                }
                if matches!(finger, Finger::Touch(id) if pad.pointer_finger == Some(id)) && at != pad.pointer_at {
                    let delta = at - pad.pointer_at;
                    pad.pointer_at = at;
                    send(PointerAction::Move { delta }, at);
                }
            }
            Phase::Up => {
                if pad.stick_finger == Some(finger) {
                    pad.stick_finger = None;
                    pad.stick = Vec2::ZERO;
                }
                pad.held.retain(|(f, _)| *f != finger);
                if finger == Finger::Mouse {
                    // Let the game see this release, then stop hiding the mouse.
                    pad.mouse_on_pad = false;
                }
                if matches!(finger, Finger::Touch(id) if pad.pointer_finger == Some(id)) {
                    pad.pointer_finger = None;
                    if pad.pressed_now {
                        pad.release_next = true;
                    } else {
                        send(PointerAction::Release(PointerButton::Primary), pad.pointer_at);
                    }
                }
            }
        }
    }

    // A touch the pad never heard lift (a lost message) must not leave a key down.
    let down: Vec<u64> = live.iter().map(|t| t.id()).collect();
    let gone = |f: &Finger| matches!(f, Finger::Touch(id) if !down.contains(id));
    if pad.stick_finger.as_ref().is_some_and(gone) {
        pad.stick_finger = None;
        pad.stick = Vec2::ZERO;
    }
    pad.held.retain(|(f, _)| !gone(f));
    if pad.pointer_finger.is_some_and(|id| gone(&Finger::Touch(id))) {
        pad.pointer_finger = None;
        if pad.pressed_now {
            pad.release_next = true;
        } else {
            send(PointerAction::Release(PointerButton::Primary), pad.pointer_at);
        }
    }

    // A mouse press on the pad is a finger on a button, not a shot.
    if pad.mouse_on_pad {
        mouse.reset(MouseButton::Left);
    }
}

/// Turn what the fingers ask for into key presses, after Bevy has read the real
/// keyboard and before the game reads the keys.
fn press_keys(
    mut pad: ResMut<TouchPad>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut wheel: MessageWriter<MouseWheel>,
    window: Option<Single<Entity, With<PrimaryWindow>>>,
) {
    let mut want = stick_keys(pad.stick);
    let held: Vec<KeyCode> = pad.held.iter().map(|&(_, k)| k).collect();
    let taps = std::mem::take(&mut pad.taps);
    for k in held.into_iter().chain(taps) {
        if !want.contains(&k) {
            want.push(k);
        }
    }
    for k in std::mem::take(&mut pad.pressed) {
        if !want.contains(&k) {
            keys.release(k);
        }
    }
    for &k in &want {
        if !keys.pressed(k) {
            keys.press(k);
        }
    }
    pad.pressed = want;
    if pad.zoom != 0.0 {
        if let Some(w) = window {
            wheel.write(MouseWheel { unit: MouseScrollUnit::Line, x: 0.0, y: pad.zoom, window: *w, phase: TouchPhase::Ended });
        }
        pad.zoom = 0.0;
    }
}

/// The pad shows only while playing; the menus have their own buttons.
fn show_pad(screen: Option<Res<MenuScreen>>, mut root: Single<&mut Visibility, With<PadRoot>>, mut pad: ResMut<TouchPad>) {
    let playing = screen.is_none_or(|s| *s == MenuScreen::Playing);
    let want = if playing { Visibility::Inherited } else { Visibility::Hidden };
    if **root != want {
        **root = want;
        if !playing {
            pad.stick_finger = None;
            pad.stick = Vec2::ZERO;
            pad.held.clear();
        }
    }
}

fn move_knob(pad: Res<TouchPad>, mut knob: Single<&mut UiTransform, With<StickKnob>>) {
    knob.translation = Val2::px(pad.stick.x, pad.stick.y);
}

/// After the screen changes and has been still for half a second, log where its
/// buttons are: `NEPAD screen=Playing window=1600x720 label="吃" rect=1342,476,1400,534`
/// (logical pixels, left, top, right, bottom). Any shown node with a background and
/// a line of text in it counts as a button, so the menus' buttons are listed too.
#[allow(clippy::too_many_arguments)]
fn log_buttons(
    time: Res<Time<Real>>,
    screen: Option<Res<MenuScreen>>,
    window: Option<Single<&Window, With<PrimaryWindow>>>,
    nodes: Query<(&ComputedNode, &UiGlobalTransform, &InheritedVisibility, &Children), With<BackgroundColor>>,
    texts: Query<&Text>,
    stick: Option<Single<(&ComputedNode, &UiGlobalTransform), With<StickZone>>>,
    mut last: Local<Option<(String, f32)>>,
    mut changed_at: Local<f32>,
    mut logged: Local<bool>,
) {
    let Some(window) = window else { return };
    let key = format!("{:?} {}x{}", screen.as_deref(), window.width(), window.height());
    let now = time.elapsed_secs();
    if last.as_ref().map(|(k, _)| k) != Some(&key) {
        *last = Some((key, now));
        *changed_at = now;
        *logged = false;
        return;
    }
    if *logged || now - *changed_at < 0.5 {
        return;
    }
    *logged = true;
    let name = match screen.as_deref() {
        Some(MenuScreen::Start) => "Start",
        Some(MenuScreen::Playing) | None => "Playing",
        Some(MenuScreen::Paused) => "Paused",
        Some(MenuScreen::Controls { .. }) => "Controls",
    };
    let head = format!("NEPAD screen={name} window={:.0}x{:.0}", window.width(), window.height());
    if name == "Playing" {
        if let Some(s) = stick {
            let r = node_rect(s.0, s.1);
            info!("{head} label=\"stick\" rect={:.0},{:.0},{:.0},{:.0}", r.min.x, r.min.y, r.max.x, r.max.y);
        }
    }
    for (node, at, vis, children) in &nodes {
        if !vis.get() {
            continue;
        }
        let Some(label) = children.iter().find_map(|c| texts.get(c).ok()) else { continue };
        let label = label.0.replace('\n', "");
        if label.is_empty() || label.chars().count() > 16 {
            continue;
        }
        let r = node_rect(node, at);
        info!("{head} label=\"{label}\" rect={:.0},{:.0},{:.0},{:.0}", r.min.x, r.min.y, r.max.x, r.max.y);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stick_walks_eight_ways_and_rests_in_the_middle() {
        let r = STICK_RADIUS;
        assert!(stick_keys(Vec2::ZERO).is_empty());
        assert!(stick_keys(Vec2::new(0.0, -r * 0.2)).is_empty());
        assert_eq!(stick_keys(Vec2::new(0.0, -r)), vec![KeyCode::KeyW]);
        assert_eq!(stick_keys(Vec2::new(0.0, r)), vec![KeyCode::KeyS]);
        assert_eq!(stick_keys(Vec2::new(r, 0.0)), vec![KeyCode::KeyD]);
        assert_eq!(stick_keys(Vec2::new(-r, 0.0)), vec![KeyCode::KeyA]);
        assert_eq!(stick_keys(Vec2::new(r, -r) * 0.7), vec![KeyCode::KeyW, KeyCode::KeyD]);
        assert_eq!(stick_keys(Vec2::new(-r, r) * 0.7), vec![KeyCode::KeyS, KeyCode::KeyA]);
        // A little off straight up is still straight up.
        assert_eq!(stick_keys(Vec2::new(r * 0.3, -r)), vec![KeyCode::KeyW]);
    }
}
