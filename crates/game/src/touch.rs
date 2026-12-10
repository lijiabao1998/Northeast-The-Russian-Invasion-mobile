//! Touch controls for a phone: a stick on the left and buttons on the right.
//!
//! Most buttons press the same keys the keyboard does (`ButtonInput<KeyCode>`), so
//! the game reads one set of inputs. The stick walks; running is its own button,
//! because running is heard. Each button shows its key, so the game's own words
//! ("按 E 化雪喝水") point at it.
//!
//! What the mouse does on a desktop, a finger does here in two steps. A finger on
//! the ground (anywhere off the pad) puts the aim there: a ring on the ground, or
//! on a soldier if it lands within reach of one, and then the ring follows him.
//! 开火 fires at the aim while held; 民兵 sends one of the militia to it; the
//! throws, the radio and the barricades in 更多 go to it as well. Firing is a
//! button of its own because in this game being seen is dying: a tap on the
//! ground never fires.
//!
//! Fingers are read from the raw touch messages and tested against the buttons'
//! rectangles, as DefendTaipei-Android does, so a tap that starts and ends between
//! two slow frames still counts. On a desktop `NORTHEAST_TOUCH=1` shows the pad and
//! the left mouse button stands in for one finger (it never fires there either).
//!
//! A finger off the pad also works the menus and the game's own buttons as the
//! mouse pointer would: it moves the pointer there, presses and lets go, always a
//! frame or more apart. Bevy's own touch pointers are turned off; a tap that
//! started and ended between two frames was lost with them (seen on the emulator
//! in CI, at a frame every two seconds). Only the pointer moves: the game's mouse
//! buttons are not pressed.
//!
//! Every time the screen changes, the rectangles of the buttons on it go to the log
//! as `NEPAD` lines, so the emulator check in CI knows where to tap; a new aim goes
//! to the log as a `NEAIM` line.

use bevy::{
    camera::RenderTarget,
    input::{
        mouse::{MouseButtonInput, MouseScrollUnit, MouseWheel},
        touch::{TouchInput, TouchPhase},
        ButtonState, InputSystems,
    },
    light::NotShadowCaster,
    picking::{
        input::PointerInputSettings,
        pointer::{Location, PointerAction, PointerButton, PointerId, PointerInput},
        prelude::Pickable,
    },
    prelude::*,
    window::{AppLifecycle, PrimaryWindow, WindowRef},
};
use sim::{geom::P2, interior::FLOOR_H};

use crate::{map_ui::TacticalMap, menu_ui::MenuScreen, play::PlayState, Eye};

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

/// The button grid's rows, and how far above the bottom edge its top is. The
/// HUD's boxes on the right sit above it.
const ROWS: f32 = 4.0;
const PAD_BOTTOM: f32 = 10.0;
pub const ABOVE_PAD: f32 = PAD_BOTTOM + ROWS * BTN + (ROWS - 1.0) * GAP + 10.0;

/// A tap this near a soldier (metres on the ground) aims at him, and keeps aiming
/// at him as he moves.
const LOCK_REACH: f32 = 2.5;

/// The speed and pause buttons at the top left (the same box `play.rs` keeps the
/// mouse out of). A tap there works them and leaves the aim alone.
const SPEED_BAR: Rect = Rect { min: Vec2::new(20.0, 68.0), max: Vec2::new(555.0, 106.0) };

/// The barricade kinds, 1 to 8 on the keyboard.
const KINDS: [KeyCode; 8] = [
    KeyCode::Digit1,
    KeyCode::Digit2,
    KeyCode::Digit3,
    KeyCode::Digit4,
    KeyCode::Digit5,
    KeyCode::Digit6,
    KeyCode::Digit7,
    KeyCode::Digit8,
];

pub fn install(app: &mut App) {
    app.init_resource::<TouchPad>()
        .init_resource::<TouchAim>()
        .insert_resource(PointerInputSettings { is_touch_enabled: false, is_mouse_enabled: true })
        .add_systems(Startup, spawn_pad)
        // After Bevy reads the keyboard, and before picking reads the pointer, so a
        // press and the release written a frame later are seen in different frames.
        .add_systems(
            PreUpdate,
            (read_fingers, press_keys).chain().after(InputSystems).before(bevy::picking::PickingSystems::ProcessInput),
        )
        .add_systems(Update, resolve_aim.before(crate::play::step_play))
        .add_systems(Update, save_when_hidden)
        .add_systems(Update, (show_pad, show_context, move_knob, draw_aim, log_buttons).after(crate::play::step_play));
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
    /// A thumb came down on the stick since the last frame.
    stick_began: bool,
    /// Keys held by a finger on a button.
    held: Vec<(Finger, KeyCode)>,
    /// Keys pressed since the last frame. Each is held for at least one frame, so a
    /// tap that starts and ends between two frames still counts.
    taps: Vec<KeyCode>,
    /// Keys the pad pressed last frame; only these does it release.
    pressed: Vec<KeyCode>,
    /// Zoom steps asked for since the last frame (+ is closer).
    zoom: f32,
    /// Fingers on 开火, and a tap on it since the last frame.
    fire_fingers: Vec<Finger>,
    fire_tap: bool,
    /// 民兵 was tapped since the last frame.
    militia_tap: bool,
    /// The drawer of less used keys (更多) is open.
    pub drawer_open: bool,
    /// The barricade kind 工事种类 last chose, 1 to 8 (0: none yet).
    kind: u8,
    /// Where a finger off the pad came down or moved to since the last frame, not
    /// yet turned into a point on the ground.
    aim_screen: Option<Vec2>,
    /// The mouse went down on the pad: keep the game from reading it.
    mouse_on_pad: bool,
    /// The mouse went down off the pad and is held: it drags the aim.
    mouse_aiming: bool,
    /// The finger working the menus through the mouse pointer, and where the
    /// pointer is.
    pointer_finger: Option<u64>,
    pointer_at: Vec2,
    /// The pointer was pressed this frame; a lift in the same frame waits here.
    pressed_now: bool,
    release_next: bool,
}

/// Where the guns, throws and orders go when the fingers are doing the work.
/// `play.rs` reads it in place of the mouse.
#[derive(Resource, Default)]
pub struct TouchAim {
    /// The aim, on the ground (x east, y north, as the sim has it).
    pub world: Option<P2>,
    /// The soldier the aim follows, if the tap landed on one.
    pub lock: Option<u32>,
    /// 开火 is held, or was tapped since the last frame.
    pub fire: bool,
    /// 民兵 was tapped: send one of them to the aim. `play.rs` clears it.
    pub militia: bool,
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

/// Words for keys a phone has no button for, and what the HUD says instead on a
/// phone. The rules (`crates/sim`) name the desktop's keys; the keys with a button
/// of their own (E, J, T, V…) stay, since each button shows its key. Applied in
/// order, so a longer phrase goes before a shorter one inside it.
const PHONE_WORDS: &[(&str, &str)] = &[
    ("按 Space 上楼 / Ctrl 下楼", "按上楼 / 下楼"),
    ("Space 上楼 · Ctrl 下楼", "上楼 · 下楼"),
    ("Space/Ctrl 切换楼层", "按上楼/下楼切换楼层"),
    ("Space/Ctrl去楼梯换层", "去楼梯按上楼/下楼换层"),
    ("沿楼梯 Space 上楼", "沿楼梯按上楼"),
    ("Space上楼", "上楼"),
    ("（按 Space）", "（按上楼）"),
    ("⏸ 已暂停 | P/Space 继续", "⏸ 已暂停 | 点此继续"),
    ("| 暂停 P", "| 暂停"),
    ("WASD 移动视角", "摇杆移动视角"),
    ("右键指挥民兵", "民兵键派民兵"),
    (" · Home 复位", ""),
    ("P/Space 继续", "点左上角继续"),
    ("右键点击地面或地图指派民兵", "点地面再按民兵，或在地图上点一下，指派民兵"),
    ("右键下达战术机动指令", "点地面再按民兵下达战术机动指令"),
    ("Backspace 删掉", "更多里的删手机删掉"),
    ("Backspace 删", "更多里删手机"),
    ("（Backspace）", "（更多里的删手机）"),
    ("Backspace", "删手机"),
];

/// `text` with the phone's words, if it names a key the phone has no button for.
pub fn phone_words(text: &str) -> Option<String> {
    if !PHONE_WORDS.iter().any(|(key, _)| text.contains(key)) {
        return None;
    }
    let mut out = text.to_string();
    for (key, say) in PHONE_WORDS {
        if out.contains(key) {
            out = out.replace(key, say);
        }
    }
    Some(out)
}

/// The living soldier nearest `at`, within `reach` metres: (id, where he is).
pub fn soldier_near(sim: &sim::survival::WorldSim, at: P2, reach: f32) -> Option<(u32, P2)> {
    sim.squads
        .iter()
        .flat_map(|g| g.men.iter())
        .filter(|s| s.hp > 0.0)
        .map(|s| (s.id, s.at, s.at.dist(at)))
        .filter(|&(_, _, d)| d <= reach)
        .min_by(|a, b| a.2.total_cmp(&b.2))
        .map(|(id, p, _)| (id, p))
}

#[derive(Component)]
struct PadRoot;

#[derive(Component)]
struct StickZone;

#[derive(Component)]
struct StickKnob;

/// The stairs buttons, shown only in a building with more than one floor.
#[derive(Component)]
struct Stairs;

/// The drawer of less used keys, and the buttons in it.
#[derive(Component)]
struct Drawer;

#[derive(Component)]
struct InDrawer;

/// The ring on the ground where the aim is.
#[derive(Component)]
struct AimRing;

/// One button.
#[derive(Component, Clone, Copy)]
enum PadButton {
    Key(KeyCode),
    /// The mouse wheel, + closer.
    Zoom(f32),
    /// Fires at the aim while held.
    Fire,
    /// Sends one of the militia to the aim.
    Militia,
    /// Opens and closes the drawer.
    More,
    /// The next barricade kind (1 to 8).
    Kind,
}

/// How a button looks.
#[derive(Clone, Copy, PartialEq)]
enum Look {
    Plain,
    /// E: the one used most.
    Action,
    /// 开火.
    Fire,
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

    // The buttons, bottom right, rows from the top. Each shows its key, so the
    // game's prompts ("按 T 添煤或柴") point at it. 开火 and E are twice as wide.
    let rows: [&[(&str, PadButton, f32, Look)]; 4] = [
        &[
            ("民兵", PadButton::Militia, 1.0, Look::Plain),
            ("更多", PadButton::More, 1.0, Look::Plain),
            ("开火", PadButton::Fire, 2.0, Look::Fire),
        ],
        &[
            ("Q 绷带", PadButton::Key(KeyCode::KeyQ), 1.0, Look::Plain),
            ("Z 吃", PadButton::Key(KeyCode::KeyZ), 1.0, Look::Plain),
            ("X 喝", PadButton::Key(KeyCode::KeyX), 1.0, Look::Plain),
            ("C 暖贴", PadButton::Key(KeyCode::KeyC), 1.0, Look::Plain),
        ],
        &[
            ("L 手电", PadButton::Key(KeyCode::KeyL), 1.0, Look::Plain),
            ("T 顶门\n添火", PadButton::Key(KeyCode::KeyT), 1.0, Look::Plain),
            ("上楼", PadButton::Key(KeyCode::PageUp), 1.0, Look::Plain),
            ("下楼", PadButton::Key(KeyCode::PageDown), 1.0, Look::Plain),
        ],
        &[
            ("J 睡觉", PadButton::Key(KeyCode::KeyJ), 1.0, Look::Plain),
            ("跑", PadButton::Key(KeyCode::ShiftLeft), 1.0, Look::Plain),
            ("E 动作", PadButton::Key(KeyCode::KeyE), 2.0, Look::Action),
        ],
    ];
    let grid = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(10.0),
                bottom: Val::Px(PAD_BOTTOM),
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
        for &(label, what, span, look) in row {
            let width = BTN * span + GAP * (span - 1.0);
            let b = spawn_button(&mut commands, &font, label, what, Vec2::new(width, BTN), look);
            if matches!(what, PadButton::Key(KeyCode::PageUp | KeyCode::PageDown)) {
                commands.entity(b).insert(Stairs);
            }
            commands.entity(line).add_child(b);
        }
        commands.entity(grid).add_child(line);
    }
    commands.entity(root).add_child(grid);

    // The drawer: the keys used now and then, left of the grid. A tap on one of
    // them closes it again (工事种类 excepted: it is tapped until the right kind
    // shows). The names are the HUD's own.
    let drawer_keys: [(&str, PadButton); 15] = [
        ("N 换枪", PadButton::Key(KeyCode::KeyN)),
        ("U 换炮", PadButton::Key(KeyCode::KeyU)),
        ("F 发射", PadButton::Key(KeyCode::KeyF)),
        ("Y 手雷", PadButton::Key(KeyCode::KeyY)),
        ("V 火瓶", PadButton::Key(KeyCode::KeyV)),
        ("O 烟", PadButton::Key(KeyCode::KeyO)),
        ("I 放FPV", PadButton::Key(KeyCode::KeyI)),
        ("R 电台", PadButton::Key(KeyCode::KeyR)),
        ("工事种类", PadButton::Kind),
        ("B 修工事", PadButton::Key(KeyCode::KeyB)),
        ("K 窗帘", PadButton::Key(KeyCode::KeyK)),
        ("G 民兵令", PadButton::Key(KeyCode::KeyG)),
        ("H 召集", PadButton::Key(KeyCode::KeyH)),
        ("删手机", PadButton::Key(KeyCode::Backspace)),
        ("0 手机", PadButton::Key(KeyCode::Digit0)),
    ];
    let drawer = commands
        .spawn((
            Drawer,
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(10.0 + 4.0 * BTN + 3.0 * GAP + 12.0),
                bottom: Val::Px(PAD_BOTTOM),
                width: Val::Px(4.0 * 66.0 + 3.0 * GAP + 16.0),
                flex_direction: FlexDirection::Row,
                flex_wrap: FlexWrap::Wrap,
                row_gap: Val::Px(GAP),
                column_gap: Val::Px(GAP),
                padding: UiRect::all(Val::Px(8.0)),
                border_radius: BorderRadius::all(Val::Px(12.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.02, 0.03, 0.04, 0.72)),
            Pickable::IGNORE,
            Visibility::Hidden,
        ))
        .id();
    for (label, what) in drawer_keys {
        let b = spawn_button(&mut commands, &font, label, what, Vec2::new(66.0, 42.0), Look::Plain);
        commands.entity(b).insert(InDrawer);
        commands.entity(drawer).add_child(b);
    }
    commands.entity(root).add_child(drawer);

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
        let b = spawn_button(&mut commands, &font, label, what, Vec2::new(54.0, 36.0), Look::Plain);
        commands.entity(column).add_child(b);
    }
    commands.entity(root).add_child(column);
}

fn spawn_button(commands: &mut Commands, font: &Handle<Font>, label: &str, what: PadButton, size: Vec2, look: Look) -> Entity {
    let fill = match look {
        Look::Plain => Color::srgba(0.06, 0.07, 0.09, 0.50),
        Look::Action => Color::srgba(0.80, 0.52, 0.16, 0.55),
        Look::Fire => Color::srgba(0.72, 0.12, 0.10, 0.60),
    };
    let font_px = if look == Look::Plain { if size.y < 50.0 { 13.0 } else { 14.0 } } else { 18.0 };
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
            BackgroundColor(fill),
            BorderColor::all(Color::srgba(0.92, 0.94, 0.97, 0.50)),
            Pickable::IGNORE,
        ))
        .with_children(|b| {
            b.spawn((
                Text::new(label),
                TextFont { font: font.clone().into(), font_size: bevy::text::FontSize::Px(font_px), ..default() },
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
    buttons: Query<(&PadButton, &ComputedNode, &UiGlobalTransform, &InheritedVisibility, Has<InDrawer>)>,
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
        if pad.stick_finger == Some(Finger::Mouse) || pad.mouse_aiming {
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
                    pad.stick_began = true;
                    on_pad = true;
                } else {
                    for (what, node, t, vis, in_drawer) in &buttons {
                        if !vis.get() || !node_rect(node, t).contains(at) {
                            continue;
                        }
                        on_pad = true;
                        match *what {
                            PadButton::Key(k) => {
                                pad.held.push((finger, k));
                                pad.taps.push(k);
                                if in_drawer {
                                    pad.drawer_open = false;
                                }
                            }
                            PadButton::Zoom(step) => pad.zoom += step,
                            PadButton::Fire => {
                                pad.fire_fingers.push(finger);
                                pad.fire_tap = true;
                            }
                            PadButton::Militia => pad.militia_tap = true,
                            PadButton::More => pad.drawer_open = !pad.drawer_open,
                            PadButton::Kind => {
                                pad.kind = pad.kind % 8 + 1;
                                let k = KINDS[pad.kind as usize - 1];
                                pad.taps.push(k);
                            }
                        }
                    }
                }
                match finger {
                    Finger::Mouse => {
                        pad.mouse_on_pad = on_pad;
                        if !on_pad {
                            pad.mouse_aiming = true;
                            pad.aim_screen = Some(at);
                        }
                    }
                    Finger::Touch(id) => {
                        if !on_pad && pad.pointer_finger.is_none() {
                            pad.pointer_finger = Some(id);
                            let delta = at - pad.pointer_at;
                            pad.pointer_at = at;
                            pad.pressed_now = true;
                            pad.aim_screen = Some(at);
                            send(PointerAction::Move { delta }, at);
                            send(PointerAction::Press(PointerButton::Primary), at);
                        }
                    }
                }
            }
            Phase::Move => {
                if pad.stick_finger == Some(finger) {
                    pad.stick = (at - pad.stick_origin).clamp_length_max(STICK_RADIUS);
                }
                if finger == Finger::Mouse && pad.mouse_aiming {
                    pad.aim_screen = Some(at);
                }
                if matches!(finger, Finger::Touch(id) if pad.pointer_finger == Some(id)) && at != pad.pointer_at {
                    let delta = at - pad.pointer_at;
                    pad.pointer_at = at;
                    pad.aim_screen = Some(at);
                    send(PointerAction::Move { delta }, at);
                }
            }
            Phase::Up => {
                if pad.stick_finger == Some(finger) {
                    pad.stick_finger = None;
                    pad.stick = Vec2::ZERO;
                }
                pad.held.retain(|(f, _)| *f != finger);
                pad.fire_fingers.retain(|f| *f != finger);
                if finger == Finger::Mouse {
                    pad.mouse_on_pad = false;
                    pad.mouse_aiming = false;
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
    pad.fire_fingers.retain(|f| !gone(f));
    if pad.pointer_finger.is_some_and(|id| gone(&Finger::Touch(id))) {
        pad.pointer_finger = None;
        if pad.pressed_now {
            pad.release_next = true;
        } else {
            send(PointerAction::Release(PointerButton::Primary), pad.pointer_at);
        }
    }

    // With touch on, the left mouse button is a finger: it aims and presses the
    // pad's buttons, and never fires by itself.
    mouse.reset(MouseButton::Left);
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

/// Turn a tap on the ground into the aim, follow a soldier the aim is on, and pass
/// on 开火 and 民兵. Runs just before the game reads its inputs.
#[allow(clippy::too_many_arguments)]
fn resolve_aim(
    mut pad: ResMut<TouchPad>,
    mut aim: ResMut<TouchAim>,
    play: Option<Res<PlayState>>,
    screen: Option<Res<MenuScreen>>,
    map: Option<Res<TacticalMap>>,
    eye: Option<Single<(&Camera, &GlobalTransform), With<Eye>>>,
) {
    let tap = pad.aim_screen.take();
    let stick_began = std::mem::take(&mut pad.stick_began);
    aim.fire = !pad.fire_fingers.is_empty() || std::mem::take(&mut pad.fire_tap);
    if std::mem::take(&mut pad.militia_tap) {
        aim.militia = true;
    }
    let Some(play) = play else { return };
    let playing = screen.as_deref().is_none_or(|s| *s == MenuScreen::Playing);
    if !playing || !play.started {
        aim.fire = false;
        aim.militia = false;
        if !play.started {
            aim.world = None;
            aim.lock = None;
        }
        return;
    }
    let map_open = map.as_ref().is_some_and(|m| m.open);

    if let (Some(at), false, Some(eye)) = (tap, map_open, eye) {
        if !SPEED_BAR.contains(at) {
            if let Some(ground) = crate::play::ground_at(eye.0, eye.1, at) {
                match soldier_near(&play.sim, ground, LOCK_REACH) {
                    Some((id, there)) => {
                        aim.lock = Some(id);
                        aim.world = Some(there);
                    }
                    None => {
                        aim.lock = None;
                        aim.world = Some(ground);
                    }
                }
                let w = aim.world.unwrap_or(ground);
                match aim.lock {
                    Some(id) => info!("NEAIM at={:.1},{:.1} lock={id}", w.x, w.y),
                    None => info!("NEAIM at={:.1},{:.1} lock=none", w.x, w.y),
                }
            }
        }
    } else if stick_began && aim.lock.is_none() {
        // Setting off again: a point on the ground was for where you stood.
        aim.world = None;
    }

    if let Some(id) = aim.lock {
        let him = play.sim.squads.iter().flat_map(|g| g.men.iter()).find(|s| s.id == id && s.hp > 0.0);
        match him {
            Some(s) => aim.world = Some(s.at),
            None => {
                aim.lock = None;
                aim.world = None;
                info!("NEAIM cleared");
            }
        }
    }
}

/// Android may end a game in the background without asking. When the app is sent
/// there (home, another app, the screen going off), save to the "auto" slot, the
/// one the morning save uses, and open the pause menu, so coming back finds the
/// game waiting rather than running on unseen. Logs `NELIFE` lines.
fn save_when_hidden(
    mut life: MessageReader<AppLifecycle>,
    play: Option<Res<PlayState>>,
    mut screen: Option<ResMut<MenuScreen>>,
    mut pad: ResMut<TouchPad>,
    mut aim: ResMut<TouchAim>,
    mut saved: Local<bool>,
) {
    for &l in life.read() {
        match l {
            AppLifecycle::WillSuspend | AppLifecycle::Suspended => {
                if std::mem::replace(&mut *saved, true) {
                    continue;
                }
                // Fingers down as it went are never heard lifting.
                pad.stick_finger = None;
                pad.stick = Vec2::ZERO;
                pad.held.clear();
                pad.fire_fingers.clear();
                aim.fire = false;
                let Some(play) = play.as_deref() else { continue };
                if !play.started || play.sim.dead {
                    info!("NELIFE suspended saved=none started={} dead={}", play.started, play.sim.dead);
                    continue;
                }
                let t0 = std::time::Instant::now();
                match sim::save::write(&play.sim, "auto") {
                    Ok(_) => info!("NELIFE suspended saved=auto ms={}", t0.elapsed().as_millis()),
                    Err(e) => warn!("NELIFE suspended saved=failed why={e}"),
                }
                if let Some(s) = screen.as_deref_mut() {
                    if *s == MenuScreen::Playing {
                        *s = MenuScreen::Paused;
                    }
                }
            }
            AppLifecycle::WillResume | AppLifecycle::Running => {
                if std::mem::replace(&mut *saved, false) {
                    info!("NELIFE resumed");
                }
            }
            AppLifecycle::Idle => {}
        }
    }
}

/// The pad shows only while playing; the menus have their own buttons.
fn show_pad(
    screen: Option<Res<MenuScreen>>,
    mut root: Single<&mut Visibility, (With<PadRoot>, Without<Drawer>)>,
    mut drawer: Single<&mut Visibility, (With<Drawer>, Without<PadRoot>)>,
    mut pad: ResMut<TouchPad>,
) {
    let playing = screen.is_none_or(|s| *s == MenuScreen::Playing);
    let want = if playing { Visibility::Inherited } else { Visibility::Hidden };
    if **root != want {
        **root = want;
        if !playing {
            pad.stick_finger = None;
            pad.stick = Vec2::ZERO;
            pad.held.clear();
            pad.fire_fingers.clear();
            pad.drawer_open = false;
        }
    }
    let open = if pad.drawer_open { Visibility::Inherited } else { Visibility::Hidden };
    if **drawer != open {
        **drawer = open;
    }
}

/// Buttons that only make sense in some places: the stairs, in a building with
/// more than one floor. And 工事种类 shows the kind picked, once one is.
fn show_context(
    play: Option<Res<PlayState>>,
    pad: Res<TouchPad>,
    mut stairs: Query<&mut Visibility, With<Stairs>>,
    buttons: Query<(&PadButton, &Children)>,
    mut texts: Query<&mut Text>,
) {
    let Some(play) = play else { return };
    let s = &play.sim;
    let floors = s.active_interior.is_some_and(|i| s.interiors[i].num_floors > 1);
    let want = if floors { Visibility::Inherited } else { Visibility::Hidden };
    for mut v in &mut stairs {
        if *v != want {
            *v = want;
        }
    }
    if pad.kind > 0 {
        let label = format!("工事：{}", s.selected_barricade.label());
        for (what, children) in &buttons {
            if !matches!(what, PadButton::Kind) {
                continue;
            }
            for c in children.iter() {
                if let Ok(mut t) = texts.get_mut(c) {
                    if t.0 != label {
                        t.0.clone_from(&label);
                    }
                }
            }
        }
    }
}

fn move_knob(pad: Res<TouchPad>, mut knob: Single<&mut UiTransform, With<StickKnob>>) {
    knob.translation = Val2::px(pad.stick.x, pad.stick.y);
}

/// A ring on the ground where the aim is: cyan on a spot, red on a soldier. Not
/// white, which the militia stand on, nor amber, which vanished under the
/// streetlights on the emulator.
#[allow(clippy::too_many_arguments)]
fn draw_aim(
    mut commands: Commands,
    aim: Res<TouchAim>,
    play: Option<Res<PlayState>>,
    screen: Option<Res<MenuScreen>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut ring: Query<(&mut Transform, &mut Visibility, &mut MeshMaterial3d<StandardMaterial>), With<AimRing>>,
    mut colours: Local<Option<(Handle<StandardMaterial>, Handle<StandardMaterial>)>>,
) {
    let (spot, soldier) = colours
        .get_or_insert_with(|| {
            let mat = |c: Color| StandardMaterial { base_color: c, unlit: true, alpha_mode: AlphaMode::Blend, ..default() };
            (materials.add(mat(Color::srgba(0.30, 0.92, 1.0, 0.95))), materials.add(mat(Color::srgba(1.0, 0.22, 0.16, 0.95))))
        })
        .clone();
    let Ok((mut tf, mut vis, mut mat)) = ring.single_mut() else {
        commands.spawn((
            AimRing,
            Mesh3d(meshes.add(Torus::new(0.68, 0.95))),
            MeshMaterial3d(spot),
            Transform::default(),
            Visibility::Hidden,
            NotShadowCaster,
        ));
        return;
    };
    let playing = screen.as_deref().is_none_or(|s| *s == MenuScreen::Playing);
    let (Some(play), Some(at), true) = (play, aim.world, playing) else {
        *vis = Visibility::Hidden;
        return;
    };
    let floor = aim
        .lock
        .and_then(|id| play.sim.squads.iter().flat_map(|g| g.men.iter()).find(|s| s.id == id))
        .map_or(0, |s| s.floor);
    tf.translation = Vec3::new(at.x, floor as f32 * FLOOR_H + 0.06, -at.y);
    *vis = Visibility::Inherited;
    let want = if aim.lock.is_some() { soldier } else { spot };
    if mat.0 != want {
        mat.0 = want;
    }
}

/// After the screen changes and has been still for half a second, log where its
/// buttons are: `NEPAD screen=Playing window=1600x720 label="吃" rect=1342,476,1400,534`
/// (logical pixels, left, top, right, bottom). Any shown node with a background and
/// a line of text in it counts as a button, so the menus' buttons are listed too.
/// Opening the drawer counts as a change.
#[allow(clippy::too_many_arguments)]
fn log_buttons(
    time: Res<Time<Real>>,
    screen: Option<Res<MenuScreen>>,
    pad: Res<TouchPad>,
    window: Option<Single<&Window, With<PrimaryWindow>>>,
    nodes: Query<(&ComputedNode, &UiGlobalTransform, &InheritedVisibility, &Children), With<BackgroundColor>>,
    texts: Query<&Text>,
    stick: Option<Single<(&ComputedNode, &UiGlobalTransform), With<StickZone>>>,
    mut last: Local<Option<(String, f32)>>,
    mut changed_at: Local<f32>,
    mut logged: Local<bool>,
) {
    let Some(window) = window else { return };
    let key = format!("{:?} {}x{} {}", screen.as_deref(), window.width(), window.height(), pad.drawer_open);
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
        // Long enough for the start menu's 开局时段 line; paragraphs are left out.
        if label.is_empty() || label.chars().count() > 40 {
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

    #[test]
    fn the_phone_names_its_buttons_and_says_it_once() {
        assert_eq!(phone_words("按 E 开门"), None);
        let said = phone_words("走到室内金色楼梯口再按 Space 上楼 / Ctrl 下楼。").unwrap();
        assert_eq!(said, "走到室内金色楼梯口再按上楼 / 下楼。");
        let said = phone_words("手机在身上（有民兵的消息，Backspace 删）").unwrap();
        assert_eq!(said, "手机在身上（有民兵的消息，更多里删手机）");
        // What it says names no key, so saying it again changes nothing.
        for (_, say) in PHONE_WORDS {
            assert_eq!(phone_words(say), None, "{say}");
        }
    }
}
