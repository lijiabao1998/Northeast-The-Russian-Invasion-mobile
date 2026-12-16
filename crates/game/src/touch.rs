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
//! Two fingers off the pad pinch: the street view zooms, or the tactical map does
//! when it is up. On the map one finger drags it and a tap sends a militiaman
//! there. A pinch starting just after a tap takes back the aim that tap set.
//!
//! Every time the screen changes, the rectangles of the buttons on it go to the log
//! as `NEPAD` lines, so the emulator check in CI knows where to tap; a new aim goes
//! to the log as a `NEAIM` line, a pinch as `NEPINCH`, and what the fingers did to
//! the map as `NEMAP`.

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
    window::{AppLifecycle, PrimaryWindow, WindowRef},
};
use sim::geom::P2;

use crate::{
    map_ui::{MapImage, TacticalMap},
    menu_ui::MenuScreen,
    play::PlayState,
    Eye,
};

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

/// The game's own keys (菜单, 地图, 快进, 放大, 缩小): a row in the top right corner,
/// under the temperature, this far from the top.
const SIDE_TOP: f32 = 76.0;
const SIDE_BTN: Vec2 = Vec2::new(52.0, 38.0);

pub(crate) mod brief;

// Keep the stick and all four action columns clear, even at 860 × 480.
const CARD_LEFT: f32 = STICK_ZONE + 8.0;
pub(crate) const CARD_RIGHT: f32 = 10.0 + 4.0 * BTN + 3.0 * GAP + 10.0;
const TOP_RIGHT_TOP: f32 = 20.0;

/// The stick receives touches over its entire patch, including the invisible
/// margin. Leave a gutter on both sides at the minimum logical width.
pub(crate) fn household_span(window_width: f32) -> (f32, f32) {
    let left = CARD_LEFT + 8.;
    let available = (window_width - left - CARD_RIGHT).max(0.);
    let width = available.min(388.);
    (left + (available - width) * 0.5, width)
}

/// Where the mouse pointer goes when a finger stops pressing and starts scrolling:
/// nowhere on the screen, so it lifts over no button.
const OFF_SCREEN: Vec2 = Vec2::new(-100.0, -100.0);

/// A finger on the map that moves less than this (logical pixels) is a tap.
const TAP_SLOP: f32 = 14.0;

/// The street view's zoom, as the mouse wheel has it.
const EYE_ZOOM: (f32, f32) = (0.12, 6.5);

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
        .init_resource::<Gestures>()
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
        .add_systems(Update, apply_gestures.before(crate::map_ui::MapUpdate).after(crate::play::step_play))
        .add_systems(Update, save_when_hidden)
        .add_systems(Update, scroll_menus)
        .add_systems(Update, (show_pad, show_context, move_knob, log_buttons).after(crate::play::step_play))
        .add_systems(PostUpdate, stack_hud.after(bevy::ui::UiSystems::Layout));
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
    pub(crate) brief: brief::Brief,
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
    /// The pointer finger came down since the last frame: the aim it sets can be
    /// taken back by a pinch.
    aim_began: bool,
}

/// Two fingers off the pad, and where they are.
#[derive(Clone, Copy, Debug)]
struct Pinch {
    ids: [u64; 2],
    at: [Vec2; 2],
    on_map: bool,
}

impl Pinch {
    fn spread(&self) -> f32 {
        self.at[0].distance(self.at[1])
    }
    fn middle(&self) -> Vec2 {
        (self.at[0] + self.at[1]) * 0.5
    }
}

/// One finger on the map: it drags the map, or if it barely moves, it is a tap.
#[derive(Clone, Copy, Debug)]
struct MapFinger {
    finger: Finger,
    from: Vec2,
    last: Vec2,
    moved: bool,
}

/// What the fingers did to the views since the last frame, for `apply_gestures`.
#[derive(Resource, Debug)]
pub struct Gestures {
    /// Off-pad fingers that are down, and where.
    off_pad: Vec<(u64, Vec2)>,
    pinch: Option<Pinch>,
    /// Fingers left over from a pinch: ignored until they lift.
    spent: Vec<u64>,
    map_finger: Option<MapFinger>,
    /// Zoom by this much about `zoom_at` (1: none).
    zoom_by: f32,
    zoom_at: Vec2,
    /// Drag the map this far (screen, logical pixels).
    drag: Vec2,
    /// A tap on the map, to send a militiaman.
    map_tap: Option<Vec2>,
    /// A pinch began: take back the aim the first finger set.
    undo_aim: bool,
    /// A pinch or a drag ended: log where the view came to.
    ended: Option<&'static str>,
    /// In a menu: the finger that may drag a card that scrolls.
    menu_finger: Option<MapFinger>,
    /// Scroll the open menu this far down the screen (logical pixels).
    menu_scroll: f32,
    /// A finger that scrolled a menu lifted: log where the menu came to.
    scrolled: bool,
}

impl Default for Gestures {
    fn default() -> Self {
        Gestures {
            off_pad: Vec::new(),
            pinch: None,
            spent: Vec::new(),
            map_finger: None,
            zoom_by: 1.0,
            zoom_at: Vec2::ZERO,
            drag: Vec2::ZERO,
            map_tap: None,
            menu_finger: None,
            menu_scroll: 0.0,
            scrolled: false,
            undo_aim: false,
            ended: None,
        }
    }
}

/// How much two fingers that went from `before` to `now` apart zoom.
pub fn pinch_zoom(before: f32, now: f32) -> f32 {
    if before < 1.0 || now < 1.0 {
        1.0
    } else {
        now / before
    }
}

/// Where the guns, throws and orders go when the fingers are doing the work.
/// `play.rs` reads it in place of the mouse.
#[derive(Resource, Default)]
pub struct TouchAim {
    /// The aim, on the ground (x east, y north, as the sim has it).
    pub world: Option<P2>,
    /// The soldier the aim follows, if the tap landed on one.
    pub lock: Option<u32>,
    /// The place on a vehicle the aim follows, if the tap landed on one.
    pub grip: Option<Grip>,
    /// 开火 is held, or was tapped since the last frame.
    pub fire: bool,
    /// 民兵 was tapped: send one of them to the aim. `play.rs` clears it.
    pub militia: bool,
    /// The aim before the finger now down set it, in case a pinch takes it back.
    before: Option<(Option<P2>, Option<u32>, Option<Grip>)>,
}

/// A place on a vehicle: the track, the tail, the turret, wherever the finger was.
#[derive(Clone, Copy, Debug)]
pub struct Grip {
    pub id: u32,
    /// From its middle, along the hull and to its left, metres.
    on: P2,
    pub h: f32,
}

impl Grip {
    fn new(t: &sim::survival::TankUnit, at: P2, h: f32) -> Grip {
        let d = at.sub(t.at);
        let (s, c) = t.hull_yaw.sin_cos();
        Grip { id: t.id, on: P2::new(d.x * c + d.y * s, d.y * c - d.x * s), h }
    }

    /// Where it is now.
    fn at(&self, t: &sim::survival::TankUnit) -> P2 {
        let (s, c) = t.hull_yaw.sin_cos();
        t.at.add(P2::new(self.on.x * c - self.on.y * s, self.on.x * s + self.on.y * c))
    }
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
    ("右键点击地面或地图指派民兵", "点地面再按民兵派人"),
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

/// The row of the game's own keys in the top right corner.
#[derive(Component)]
struct SideRow;

/// One button.
#[derive(Component, Clone, Copy)]
pub(crate) enum PadButton {
    Brief,
    Dismiss,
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
    let drawer_keys: [(&str, PadButton); 16] = [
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
        ("回看", PadButton::Key(KeyCode::F9)),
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

    // The game's own keys in a row in the top right corner, under the temperature,
    // clear of the big buttons however short the screen.
    let side = [
        ("街坊", PadButton::Key(KeyCode::F3)),
        ("简报", PadButton::Brief),
        ("菜单", PadButton::Key(KeyCode::Escape)),
        ("地图", PadButton::Key(KeyCode::KeyM)),
        ("快进", PadButton::Key(KeyCode::Tab)),
        ("放大", PadButton::Zoom(1.0)),
        ("缩小", PadButton::Zoom(-1.0)),
    ];
    let row = commands
        .spawn((
            SideRow,
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(10.0),
                top: Val::Px(SIDE_TOP),
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(GAP),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    for (label, what) in side {
        let b = spawn_button(&mut commands, &font, label, what, SIDE_BTN, Look::Plain);
        commands.entity(row).add_child(b);
    }
    commands.entity(root).add_child(row);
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

/// A node's rectangle on screen, in logical pixels (the units touches come in),
/// shrunk as its panel is (`fit::FitToScreen`).
fn node_rect(node: &ComputedNode, at: &UiGlobalTransform) -> Rect {
    let inv = node.inverse_scale_factor();
    let half = node.size() * 0.5;
    let a = at.transform_point2(-half) * inv;
    let b = at.transform_point2(half) * inv;
    Rect::from_corners(a, b)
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
    play: Option<Res<PlayState>>,
    mut touches: MessageReader<TouchInput>,
    mut clicks: MessageReader<MouseButtonInput>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    window: Option<Single<(Entity, &Window), With<PrimaryWindow>>>,
    zone: Option<Single<(&ComputedNode, &UiGlobalTransform, &InheritedVisibility), With<StickZone>>>,
    buttons: Query<(&PadButton, &ComputedNode, &UiGlobalTransform, &InheritedVisibility, Has<InDrawer>)>,
    live: Res<Touches>,
    mut pointer: MessageWriter<PointerInput>,
    mut pad: ResMut<TouchPad>,
    mut gest: ResMut<Gestures>,
    views: (
        Option<Res<MenuScreen>>,
        Option<Res<TacticalMap>>,
        Option<Single<(&ComputedNode, &UiGlobalTransform, &InheritedVisibility), With<MapImage>>>,
    ),
) {
    let (screen, map, map_img) = views;
    let playing = screen.as_deref().is_none_or(|s| *s == MenuScreen::Playing);
    let map_open = playing && map.as_ref().is_some_and(|m| m.open);
    let map_rect = map_img.as_ref().filter(|m| m.2.get()).map(|m| node_rect(m.0, m.1));
    if !playing {
        gest.pinch = None;
        gest.map_finger = None;
    } else {
        gest.menu_finger = None;
    }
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
                                if k == KeyCode::F3 {
                                    pad.brief.close();
                                    pad.drawer_open = false;
                                }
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
                            PadButton::More => {
                                pad.brief.close();
                                pad.drawer_open = !pad.drawer_open;
                            }
                            PadButton::Brief => {
                                pad.drawer_open = false;
                                if let Some(play) = play.as_deref() {
                                    pad.brief.advance(&play.sim);
                                }
                            }
                            PadButton::Dismiss => pad.brief.close(),
                            PadButton::Kind => {
                                pad.kind = pad.kind % 8 + 1;
                                let k = KINDS[pad.kind as usize - 1];
                                pad.taps.push(k);
                            }
                        }
                    }
                }
                // A second finger off the pad, while the first is still down: a pinch.
                if let Finger::Touch(id) = finger {
                    // Where each finger lands: the emulator check places its fingers
                    // with raw events and makes sure they land where it meant.
                    info!("NEFINGER down id={id} at={:.0},{:.0} pad={on_pad}", at.x, at.y);
                    if !on_pad {
                        gest.off_pad.retain(|(f, _)| *f != id);
                        gest.off_pad.push((id, at));
                        let other = gest
                            .off_pad
                            .iter()
                            .find(|(f, _)| *f != id && !gest.spent.contains(f))
                            .copied();
                        if playing && gest.pinch.is_none() {
                            if let Some((first, first_at)) = other {
                                let on_map = map_open;
                                gest.pinch = Some(Pinch { ids: [first, id], at: [first_at, at], on_map });
                                gest.map_finger = None;
                                if !on_map {
                                    gest.undo_aim = true;
                                    pad.aim_screen = None;
                                }
                                info!("NEPINCH began on={}", if on_map { "map" } else { "street" });
                                continue;
                            }
                        }
                        if gest.pinch.is_some_and(|p| !p.ids.contains(&id)) {
                            // A third finger: left out.
                            gest.spent.push(id);
                            continue;
                        }
                    }
                }
                // On the map, one finger drags it or taps it.
                if map_open && !on_pad && gest.map_finger.is_none() && map_rect.is_some_and(|r| r.contains(at)) {
                    gest.map_finger = Some(MapFinger { finger, from: at, last: at, moved: false });
                }
                // In a menu, the finger also drags a card that scrolls.
                if !playing && gest.menu_finger.is_none() && matches!(finger, Finger::Touch(_)) {
                    gest.menu_finger = Some(MapFinger { finger, from: at, last: at, moved: false });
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
                            pad.aim_began = true;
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
                let mut gesture = false;
                if let Finger::Touch(id) = finger {
                    if let Some(f) = gest.off_pad.iter_mut().find(|(f, _)| *f == id) {
                        f.1 = at;
                    }
                    if let Some(mut p) = gest.pinch.filter(|p| p.ids.contains(&id)) {
                        let (spread, middle) = (p.spread(), p.middle());
                        p.at[usize::from(p.ids[1] == id)] = at;
                        gest.zoom_by *= pinch_zoom(spread, p.spread());
                        gest.zoom_at = p.middle();
                        if p.on_map {
                            gest.drag += p.middle() - middle;
                        }
                        gest.pinch = Some(p);
                        gesture = true;
                    }
                    if gest.spent.contains(&id) {
                        gesture = true;
                    }
                }
                let g = &mut *gest;
                if let Some(m) = g.map_finger.as_mut().filter(|m| m.finger == finger) {
                    if !m.moved && at.distance(m.from) > TAP_SLOP {
                        m.moved = true;
                        g.drag += at - m.from;
                        m.last = at;
                    } else if m.moved {
                        g.drag += at - m.last;
                        m.last = at;
                    }
                }
                let mut began_scroll = false;
                if let Some(m) = g.menu_finger.as_mut().filter(|m| m.finger == finger) {
                    if !m.moved && at.distance(m.from) > TAP_SLOP {
                        m.moved = true;
                        began_scroll = true;
                        g.menu_scroll += at.y - m.from.y;
                        m.last = at;
                    } else if m.moved {
                        g.menu_scroll += at.y - m.last.y;
                        m.last = at;
                    }
                    gesture |= m.moved;
                }
                // A finger that scrolls a menu presses nothing: its press is taken off
                // every button, so lifting it does not click the one under it.
                if began_scroll && matches!(finger, Finger::Touch(id) if pad.pointer_finger == Some(id)) {
                    pad.pointer_finger = None;
                    let delta = OFF_SCREEN - pad.pointer_at;
                    pad.pointer_at = OFF_SCREEN;
                    send(PointerAction::Move { delta }, OFF_SCREEN);
                    if pad.pressed_now {
                        pad.release_next = true;
                    } else {
                        send(PointerAction::Release(PointerButton::Primary), OFF_SCREEN);
                    }
                }
                if gesture {
                    continue;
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
                if let Finger::Touch(id) = finger {
                    lift(&mut gest, id);
                }
                if let Some(m) = gest.menu_finger.filter(|m| m.finger == finger) {
                    gest.menu_finger = None;
                    gest.scrolled |= m.moved;
                }
                if let Some(m) = gest.map_finger.filter(|m| m.finger == finger) {
                    gest.map_finger = None;
                    if m.moved {
                        gest.ended = Some("drag");
                    } else if map_open {
                        gest.map_tap = Some(m.from);
                    }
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
    let lost: Vec<u64> = gest.off_pad.iter().map(|(f, _)| *f).filter(|f| !down.contains(f)).collect();
    for id in lost {
        lift(&mut gest, id);
    }
    if gest.map_finger.as_ref().is_some_and(|m| gone(&m.finger)) {
        gest.map_finger = None;
    }
    if gest.menu_finger.as_ref().is_some_and(|m| gone(&m.finger)) {
        gest.menu_finger = None;
    }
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

/// A finger off the pad lifted: it leaves a pinch (the other finger is left over
/// until it lifts too).
fn lift(gest: &mut Gestures, id: u64) {
    gest.off_pad.retain(|(f, _)| *f != id);
    gest.spent.retain(|f| *f != id);
    if let Some(p) = gest.pinch.filter(|p| p.ids.contains(&id)) {
        gest.pinch = None;
        let other = if p.ids[0] == id { p.ids[1] } else { p.ids[0] };
        if gest.off_pad.iter().any(|(f, _)| *f == other) {
            gest.spent.push(other);
        }
        gest.ended = Some(if p.on_map { "map" } else { "street" });
    }
}

/// Zoom and drag the view the fingers are on, and send the militia where a tap on
/// the map says. Logs `NEPINCH ended on=street zoom=1.62` and
/// `NEMAP zoom=2.31 center=-210.4,-330.0`, and `NEMAP order at=…` for a tap.
#[allow(clippy::too_many_arguments)]
fn apply_gestures(
    mut gest: ResMut<Gestures>,
    mut aim: ResMut<TouchAim>,
    play: Option<Res<PlayState>>,
    screen: Option<Res<MenuScreen>>,
    mut map: Option<ResMut<TacticalMap>>,
    picture: Option<Single<(&ComputedNode, &UiGlobalTransform), With<MapImage>>>,
    mut eye: Option<Single<(&mut Eye, &mut Projection)>>,
) {
    let zoom_by = std::mem::replace(&mut gest.zoom_by, 1.0);
    let zoom_at = gest.zoom_at;
    let drag = std::mem::take(&mut gest.drag);
    let tap = gest.map_tap.take();
    let ended = gest.ended.take();
    if std::mem::take(&mut gest.undo_aim) {
        if let Some((world, lock, grip)) = aim.before.take() {
            aim.world = world;
            aim.lock = lock;
            aim.grip = grip;
            info!("NEAIM undone by a pinch");
        }
    }
    let playing = screen.as_deref().is_none_or(|s| *s == MenuScreen::Playing);
    if !playing || !play.as_deref().is_some_and(|p| p.started) {
        return;
    }
    let rect = picture.map(|p| node_rect(p.0, p.1));
    if let (Some(map), Some(rect)) = (map.as_deref_mut().filter(|m| m.open), rect) {
        if (zoom_by - 1.0).abs() > 1e-4 {
            map.zoom_about(rect, zoom_at, zoom_by);
        }
        if drag != Vec2::ZERO {
            map.drag(rect, drag);
        }
        if let Some(at) = tap.filter(|at| rect.contains(*at)) {
            let w = map.world_at(rect, at);
            map.pending_militia_order = Some(w);
            info!("NEMAP order at={:.1},{:.1}", w.x, w.y);
        }
        if ended.is_some() {
            info!("NEMAP zoom={:.2} center={:.1},{:.1} by={}", map.zoom, map.center.x, map.center.y, ended.unwrap_or(""));
        }
        return;
    }
    let Some(eye) = eye.as_deref_mut() else { return };
    let (eye, projection) = (&mut eye.0, &mut eye.1);
    if (zoom_by - 1.0).abs() > 1e-4 {
        eye.zoom = (eye.zoom * zoom_by).clamp(EYE_ZOOM.0, EYE_ZOOM.1);
        crate::set_zoom(projection, eye.zoom);
    }
    if ended == Some("street") {
        info!("NEPINCH ended on=street zoom={:.2}", eye.zoom);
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

/// Turn a tap on the ground into the aim, follow a soldier the aim is on, and pass
/// on 开火 and 民兵. Runs just before the game reads its inputs.
#[allow(clippy::too_many_arguments)]
fn resolve_aim(
    mut pad: ResMut<TouchPad>,
    mut aim: ResMut<TouchAim>,
    heihe: Res<crate::Heihe>,
    play: Option<Res<PlayState>>,
    screen: Option<Res<MenuScreen>>,
    map: Option<Res<TacticalMap>>,
    eye: Option<Single<(&Camera, &GlobalTransform), With<Eye>>>,
) {
    let tap = pad.aim_screen.take();
    let stick_began = std::mem::take(&mut pad.stick_began);
    if std::mem::take(&mut pad.aim_began) {
        aim.before = Some((aim.world, aim.lock, aim.grip));
    }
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
            aim.grip = None;
        }
        return;
    }
    let map_open = map.as_ref().is_some_and(|m| m.open);

    if let (Some(at), false, Some(eye)) = (tap, map_open, eye) {
        if !SPEED_BAR.contains(at) {
            // On a vehicle, or on a soldier, or near enough to a vehicle.
            let on = crate::gunnery::pointed_at(&play.sim, &heihe.ground, eye.0, eye.1, at, false);
            if let Some(on) = on {
                aim.lock = None;
                aim.grip = None;
                let man = if on.vehicle.is_none() { soldier_near(&play.sim, on.at, LOCK_REACH) } else { None };
                let wheel = match (on.vehicle, man) {
                    (None, None) => crate::gunnery::pointed_at(&play.sim, &heihe.ground, eye.0, eye.1, at, true).filter(|p| p.vehicle.is_some()),
                    (Some(_), _) => Some(on),
                    _ => None,
                };
                if let Some((id, there)) = man {
                    aim.lock = Some(id);
                    aim.world = Some(there);
                } else if let Some((p, t)) = wheel.and_then(|p| play.sim.tanks.iter().find(|t| Some(t.id) == p.vehicle).map(|t| (p, t))) {
                    aim.grip = Some(Grip::new(t, p.at, p.h.unwrap_or(0.95)));
                    aim.world = Some(p.at);
                } else {
                    aim.world = Some(on.at);
                }
                let w = aim.world.unwrap_or(on.at);
                match (aim.lock, aim.grip) {
                    (Some(id), _) => info!("NEAIM at={:.1},{:.1} lock={id}", w.x, w.y),
                    (None, Some(g)) => info!("NEAIM at={:.1},{:.1} lock=vehicle{} h={:.1}", w.x, w.y, g.id, g.h),
                    (None, None) => info!("NEAIM at={:.1},{:.1} lock=none", w.x, w.y),
                }
            }
        }
    } else if stick_began && aim.lock.is_none() && aim.grip.is_none() {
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
    if let Some(g) = aim.grip {
        match play.sim.tanks.iter().find(|t| t.id == g.id && t.hp > 0.0) {
            Some(t) => aim.world = Some(g.at(t)),
            None => {
                aim.grip = None;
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
                if !play.started || play.sim.dead || crate::coop::is_guest() {
                    info!("NELIFE suspended saved=none started={} dead={} guest={}", play.started, play.sim.dead, crate::coop::is_guest());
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

/// The pad shows only while playing, and not over the tactical map, which has its
/// own buttons and takes the fingers; the menus have their own buttons too.
fn show_pad(
    screen: Option<Res<MenuScreen>>,
    map: Option<Res<TacticalMap>>,
    mut root: Single<&mut Visibility, (With<PadRoot>, Without<Drawer>)>,
    mut drawer: Single<&mut Visibility, (With<Drawer>, Without<PadRoot>)>,
    mut pad: ResMut<TouchPad>,
) {
    let playing = screen.is_none_or(|s| *s == MenuScreen::Playing) && !map.is_some_and(|m| m.open);
    let want = if playing { Visibility::Inherited } else { Visibility::Hidden };
    if **root != want {
        **root = want;
        if !playing {
            pad.stick_finger = None;
            pad.stick = Vec2::ZERO;
            pad.held.clear();
            pad.fire_fingers.clear();
            pad.drawer_open = false;
            pad.brief.close();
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
    let kind = (pad.kind > 0).then(|| format!("工事：{}", s.selected_barricade.label()));
    for (what, children) in &buttons {
        let label = match what {
            PadButton::Brief => pad.brief.label(),
            PadButton::Kind => kind.as_deref().unwrap_or("工事种类"),
            PadButton::Key(KeyCode::KeyT) if s.fire_here().small() && s.inv.water == 0 => "缺水\n快撤",
            PadButton::Key(KeyCode::KeyT) if s.fire_here().small() => "T 扑火\n水 ×1",
            PadButton::Key(KeyCode::KeyT) if s.fire_here().full() => "火太大\n快撤",
            PadButton::Key(KeyCode::KeyT) => "T 顶门\n添火",
            _ => continue,
        };
        for c in children.iter() {
            if let Ok(mut t) = texts.get_mut(c) {
                if t.0 != label {
                    t.0 = label.into();
                }
            }
        }
    }
}

/// Measure the weather block after layout. Bound all central cards by the
/// actual free width between the two thumb zones, in logical pixels.
fn stack_hud(
    mut roles: Query<(&crate::play::HudRole, &mut Node, &ComputedNode, &InheritedVisibility), Without<SideRow>>,
    side: Option<Single<&mut Node, With<SideRow>>>,
    window: Option<Single<&Window, With<PrimaryWindow>>>,
) {
    use crate::play::HudRole;
    let Some(window) = window else { return };
    let (w, h) = (window.width(), window.height());
    let tall = |c: &ComputedNode| c.size().y * c.inverse_scale_factor();
    let corner = roles.iter()
        .find(|(role, _, _, _)| matches!(role, HudRole::TopRight))
        .map_or(0., |(_, _, c, _)| TOP_RIGHT_TOP + tall(c));
    // The keys go under the corner's words, but never down onto the buttons.
    let side_top = (corner + 8.0).max(SIDE_TOP).min(h - ABOVE_PAD - SIDE_BTN.y).round();
    let px = |v: f32| Val::Px(v.round());
    let share = |frac: f32| px(w * frac);
    // Reads through `Mut` leave the box unchanged; only a new value marks it.
    macro_rules! keep {
        ($node:ident . $field:ident = $want:expr) => {{
            let want = $want;
            if $node.$field != want {
                $node.$field = want;
            }
        }};
    }
    for (role, mut node, _, _) in &mut roles {
        match role {
            HudRole::Objective => keep!(node.max_width = share(0.46)),
            HudRole::TopRight => keep!(node.max_width = share(0.44)),
            HudRole::Notice | HudRole::Prompt | HudRole::Sms => {
                let width = (w - CARD_LEFT - CARD_RIGHT).min(510.);
                keep!(node.width = px(width));
                keep!(node.left = px(((w - width) * 0.5).min(w - CARD_RIGHT - width)));
            }
            HudRole::Stats => keep!(node.max_width = px(w - CARD_RIGHT - 20.)),
            _ => {}
        }
    }
    if let Some(mut side) = side {
        keep!(side.top = px(side_top));
    }
}
/// Scroll the open menu's card by what a finger dragged, or by the mouse wheel
/// when trying the phone's layout on a desktop.
fn scroll_menus(
    mut gest: ResMut<Gestures>,
    mut wheel: MessageReader<MouseWheel>,
    screen: Option<Res<MenuScreen>>,
    mut bodies: Query<(&mut ScrollPosition, &ComputedNode, &InheritedVisibility), With<crate::fit::ScrollBody>>,
) {
    let mut dy = std::mem::take(&mut gest.menu_scroll);
    let ended = std::mem::take(&mut gest.scrolled);
    let in_menu = screen.is_some_and(|s| *s != MenuScreen::Playing);
    for w in wheel.read() {
        if in_menu {
            dy += match w.unit {
                MouseScrollUnit::Line => w.y * 40.0,
                MouseScrollUnit::Pixel => w.y,
            };
        }
    }
    if dy == 0.0 && !ended {
        return;
    }
    for (mut pos, node, vis) in &mut bodies {
        if !vis.get() {
            continue;
        }
        let room = ((node.content_size.y - node.size().y) * node.inverse_scale_factor()).max(0.0);
        let y = (pos.y - dy).clamp(0.0, room);
        if y != pos.y {
            pos.y = y;
        }
        if ended {
            info!("NESCROLL y={y:.0} room={room:.0}");
        }
    }
}

fn move_knob(pad: Res<TouchPad>, mut knob: Single<&mut UiTransform, With<StickKnob>>) {
    let next = Val2::px(pad.stick.x, pad.stick.y);
    if knob.translation != next { knob.translation = next; }
}

/// After the screen changes and has been still for half a second, log where its
/// buttons are: `NEPAD screen=Playing window=1600x720 label="吃" rect=1342,476,1400,534`
/// (logical pixels, left, top, right, bottom). Any shown node with a background and
/// a line of text in it counts as a button, so the menus' buttons are listed too.
/// Opening the drawer counts as a change.
#[allow(clippy::too_many_arguments)]
fn log_buttons(
    cards: Query<(&ComputedNode, &UiGlobalTransform, &InheritedVisibility), (With<crate::play::HudRole>, With<PadButton>)>,
    time: Res<Time<Real>>,
    screen: Option<Res<MenuScreen>>,
    pad: Res<TouchPad>,
    map: Option<Res<TacticalMap>>,
    window: Option<Single<&Window, With<PrimaryWindow>>>,
    nodes: Query<(&ComputedNode, &UiGlobalTransform, &InheritedVisibility, &Children), With<BackgroundColor>>,
    texts: Query<&Text>,
    stick: Option<Single<(&ComputedNode, &UiGlobalTransform), With<StickZone>>>,
    picture: Option<Single<(&ComputedNode, &UiGlobalTransform), With<MapImage>>>,
    mut last: Local<Option<(String, f32)>>,
    mut changed_at: Local<f32>,
    mut logged: Local<bool>,
    coop: Option<Res<crate::coop::Coop>>,
) {
    let Some(window) = window else { return };
    let map_open = map.is_some_and(|m| m.open);
    let lobby = match (screen.as_deref(), coop.as_deref()) {
        (Some(MenuScreen::Lobby), Some(c)) => c.layout_key(),
        _ => String::new(),
    };
    let key = format!("{:?} {}x{} {} {map_open} {lobby} {}", screen.as_deref(), window.width(), window.height(), pad.drawer_open, pad.brief.page);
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
    // The UI must have been laid out at the window's scale: 界面大小 changes the
    // scale at once, and the layout catches up a frame or two later (seconds on
    // the emulator), so the old places would be logged under the new size.
    if nodes.iter().next().is_some_and(|(n, ..)| (n.inverse_scale_factor() * window.scale_factor() - 1.0).abs() > 0.01) {
        return;
    }
    let name = match screen.as_deref() {
        Some(MenuScreen::Start) => "Start",
        Some(MenuScreen::Playing) | None if map_open => "Map",
        Some(MenuScreen::Playing) | None => "Playing",
        Some(MenuScreen::Paused) => "Paused",
        Some(MenuScreen::Controls { .. }) => "Controls",
        Some(MenuScreen::Lobby) => "Lobby",
        Some(MenuScreen::Home) => "Home",
    };
    let head = format!("NEPAD screen={name} window={:.0}x{:.0}", window.width(), window.height());
    let mut said = 0;
    if name == "Playing" {
        for (node, t, vis) in &cards {
            if vis.get() && pad.brief.page > 0 {
                let r = node_rect(node, t);
                info!("{head} label=\"brief-card\" rect={:.0},{:.0},{:.0},{:.0} NEBRIEF page={}", r.min.x, r.min.y, r.max.x, r.max.y, pad.brief.page);
            }
        }
        if let Some(s) = stick {
            let r = node_rect(s.0, s.1);
            info!("{head} label=\"stick\" rect={:.0},{:.0},{:.0},{:.0}", r.min.x, r.min.y, r.max.x, r.max.y);
            said += 1;
        }
    }
    if name == "Map" {
        if let Some(m) = picture {
            let r = node_rect(m.0, m.1);
            info!("{head} label=\"map\" rect={:.0},{:.0},{:.0},{:.0}", r.min.x, r.min.y, r.max.x, r.max.y);
            said += 1;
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
        // Not laid out (inside a hidden part of the page, such as the 联机 keypad
        // before it is opened): nothing to tap.
        if r.width() < 1.0 || r.height() < 1.0 {
            continue;
        }
        info!("{head} label=\"{label}\" rect={:.0},{:.0},{:.0},{:.0}", r.min.x, r.min.y, r.max.x, r.max.y);
        said += 1;
    }
    // A screen whose buttons were not on show yet (going to the background, say)
    // is tried again the next frame, so its lines come when it is drawn.
    *logged = said > 0;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn households_keep_both_thumb_zones_clear_at_large_text_sizes() {
        for w in [crate::fit::MIN_WIDE, 869., 960., 1067., 1280., 1600.] {
            let (left, width) = household_span(w);
            assert!(left >= 8. + STICK_ZONE + 8.);
            assert!(left + width <= w - 10. - 4. * BTN - 3. * GAP - 10.);
            assert!((width - 22.) * 0.18 >= 58.);
        }
    }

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
    fn fingers_spreading_apart_zoom_in() {
        assert_eq!(pinch_zoom(100.0, 200.0), 2.0);
        assert_eq!(pinch_zoom(200.0, 100.0), 0.5);
        // Fingers on top of each other zoom nothing.
        assert_eq!(pinch_zoom(0.0, 100.0), 1.0);
        // Step by step comes to the same as all at once.
        let steps = [100.0, 120.0, 150.0, 180.0];
        let by: f32 = steps.windows(2).map(|w| pinch_zoom(w[0], w[1])).product();
        assert!((by - 1.8).abs() < 1e-5);
    }

    #[test]
    fn a_second_finger_makes_a_pinch_and_the_first_one_lifting_ends_it() {
        let mut g = Gestures::default();
        g.off_pad.push((1, Vec2::ZERO));
        g.off_pad.push((2, Vec2::new(100.0, 0.0)));
        g.pinch = Some(Pinch { ids: [1, 2], at: [Vec2::ZERO, Vec2::new(100.0, 0.0)], on_map: false });
        lift(&mut g, 1);
        assert!(g.pinch.is_none());
        assert_eq!(g.ended, Some("street"));
        // The other finger is left over: it does not aim when it moves on.
        assert_eq!(g.spent, vec![2]);
        lift(&mut g, 2);
        assert!(g.spent.is_empty() && g.off_pad.is_empty());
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
