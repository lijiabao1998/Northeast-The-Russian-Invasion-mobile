//! The 「家」 panel: E at the cupboard in your own flat opens it (sim::home).
//!
//! Three pages: 动手做 (the windows, the door, the hiding place, the tins),
//! 东西 (what you carry and what is in the cupboard) and 藏东西 (the gun and the
//! radio, the things worth selling). It is a menu screen like the pause menu, so
//! a phone's finger scrolls it and Back closes it; a lone player's world waits
//! while it is open, a host's keeps going for the others.
//!
//! The panel only sends commands (`HomeCmd`): a lone player or the host applies
//! them to the world here, a guest sends them to the host with its input.
//!
//! In any room, E where nothing else is at hand opens the same panel with one
//! page, 动手 (sim::walls): take the door beside you off, break up the furniture
//! beside you, knock through the wall in front of you, board a hole over.

use bevy::{
    picking::prelude::{Pickable, PointerButton, PointerClick, PointerOut, PointerOver},
    prelude::*,
};
use sim::home::{self, Good, HomeCmd, Holds, Job, Noise};
use sim::interior::Interior;
use sim::occupation::Contraband;
use sim::survival::WorldSim;

use crate::menu_ui::MenuScreen;
use crate::play::PlayState;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Tab {
    #[default]
    Work,
    Goods,
    Hide,
}

/// What a click on the panel asks for.
#[derive(Clone, Debug)]
enum Act {
    Cmd(HomeCmd),
    Tab(Tab),
    Close,
}

#[derive(Resource, Default)]
pub(crate) struct HomePanel {
    tab: Tab,
    /// Opened away from the cupboard: only the 动手 page, for the room you
    /// stand in.
    pub(crate) room: bool,
    /// What the pages last showed; they are built again when it changes.
    pub(crate) shown: String,
    clicks: Vec<Act>,
}

#[derive(Component)]
struct HomeRoot;

#[derive(Component)]
struct HomeHead;

#[derive(Component)]
struct HomeBody;

#[derive(Component)]
struct HomeTabBtn(Tab);

#[derive(Component)]
struct HomeTitle;

#[derive(Component)]
struct HomeTabs;

#[derive(Component)]
struct WorkSpotMark;

pub fn install(app: &mut App) {
    app.init_resource::<HomePanel>()
        .add_systems(Startup, setup_home.after(crate::play::setup_play))
        .add_systems(Update, open_home.after(crate::menu_ui::MenuDrive).before(crate::play::step_play))
        .add_systems(Update, (take_clicks, show_home).chain().after(crate::play::step_play))
        .add_systems(Update, mark_work_spot.after(crate::play::step_play));
    // On a phone (or trying its layout) touch.rs scrolls every open menu.
    if !crate::touch_wanted() {
        app.add_systems(Update, wheel_scroll);
    }
}

/// The mouse wheel scrolls the pages on a desktop.
fn wheel_scroll(
    screen: Res<MenuScreen>,
    mut wheel: MessageReader<bevy::input::mouse::MouseWheel>,
    mut body: Query<(&mut ScrollPosition, &ComputedNode), With<HomeBody>>,
) {
    let mut dy = 0.0;
    for w in wheel.read() {
        dy += match w.unit {
            bevy::input::mouse::MouseScrollUnit::Line => w.y * 40.0,
            bevy::input::mouse::MouseScrollUnit::Pixel => w.y,
        };
    }
    if dy == 0.0 || *screen != MenuScreen::Home {
        return;
    }
    for (mut pos, node) in &mut body {
        let room = ((node.content_size.y - node.size().y) * node.inverse_scale_factor()).max(0.0);
        let y = (pos.y - dy).clamp(0.0, room);
        if y != pos.y {
            pos.y = y;
        }
    }
}

// ---------------------------------------------------------------------------
// Looks.

const TEXT: Color = Color::srgb(0.90, 0.93, 0.96);
const DIM: Color = Color::srgb(0.62, 0.68, 0.76);
const WARM: Color = Color::srgb(0.95, 0.78, 0.45);
const BAD: Color = Color::srgb(0.95, 0.52, 0.46);
const GOOD: Color = Color::srgb(0.62, 0.88, 0.62);

#[derive(Clone, Copy)]
struct Look {
    bg: Color,
    hover: Color,
    border: Color,
    text: Color,
}

const GO: Look = Look {
    bg: Color::srgba(0.62, 0.17, 0.14, 0.94),
    hover: Color::srgba(0.76, 0.22, 0.18, 0.98),
    border: Color::srgba(0.95, 0.58, 0.45, 0.72),
    text: Color::WHITE,
};
const PLAIN: Look = Look {
    bg: Color::srgba(0.09, 0.13, 0.20, 0.90),
    hover: Color::srgba(0.16, 0.23, 0.34, 0.96),
    border: Color::srgba(0.50, 0.66, 0.82, 0.34),
    text: Color::WHITE,
};
const OFF: Look = Look {
    bg: Color::srgba(0.07, 0.08, 0.10, 0.70),
    hover: Color::srgba(0.07, 0.08, 0.10, 0.70),
    border: Color::srgba(0.40, 0.42, 0.46, 0.25),
    text: Color::srgb(0.50, 0.53, 0.58),
};
const PICKED: Look = Look {
    bg: Color::srgba(0.20, 0.30, 0.44, 0.96),
    hover: Color::srgba(0.24, 0.35, 0.50, 0.98),
    border: Color::srgba(0.84, 0.92, 1.0, 0.78),
    text: Color::WHITE,
};

fn font(assets: &AssetServer) -> Handle<Font> {
    assets.load("fonts/NotoSansSC-VF.ttf")
}

fn words(font: &Handle<Font>, s: &str, px: f32, c: Color) -> impl Bundle {
    (
        Text::new(s),
        TextFont { font: font.clone().into(), font_size: bevy::text::FontSize::Px(px), ..default() },
        TextColor(c),
        Pickable::IGNORE,
    )
}

/// A button: `act` None is one that cannot be pressed now.
fn button(parent: &mut ChildSpawnerCommands, font: &Handle<Font>, label: &str, look: Look, act: Option<Act>, extra: impl Bundle) {
    let look = if act.is_some() { look } else { OFF };
    let mut ec = parent.spawn((
        Node {
            min_height: Val::Px(36.0),
            padding: UiRect::axes(Val::Px(12.0), Val::Px(4.0)),
            border: UiRect::all(Val::Px(1.5)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            flex_shrink: 0.0,
            ..default()
        },
        BackgroundColor(look.bg),
        BorderColor::all(look.border),
        extra,
    ));
    if let Some(act) = act {
        ec.observe(move |ev: On<PointerOver>, mut q: Query<&mut BackgroundColor>| {
            if let Ok(mut bg) = q.get_mut(ev.entity) {
                bg.0 = look.hover;
            }
        })
        .observe(move |ev: On<PointerOut>, mut q: Query<&mut BackgroundColor>| {
            if let Ok(mut bg) = q.get_mut(ev.entity) {
                bg.0 = look.bg;
            }
        })
        .observe(move |ev: On<PointerClick>, mut panel: ResMut<HomePanel>| {
            if ev.button == PointerButton::Primary {
                panel.clicks.push(act.clone());
            }
        });
    }
    ec.with_children(|b| {
        b.spawn(words(font, label, 15.0, look.text));
    });
}

fn setup_home(mut commands: Commands, assets: Res<AssetServer>) {
    let font = font(&assets);
    let touch = crate::touch_wanted();
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.015, 0.025, 0.045, 0.45)),
            GlobalZIndex(22),
            Visibility::Hidden,
            HomeRoot,
        ))
        .with_children(|root| {
            root.spawn((
                crate::fit::FitToScreen,
                crate::fit::FitTall,
                Node {
                    width: Val::Px(if touch { 860.0 } else { 720.0 }),
                    // On a phone fit.rs sets this from the screen.
                    max_height: Val::Percent(92.0),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::all(Val::Px(20.0)),
                    row_gap: Val::Px(10.0),
                    border: UiRect::all(Val::Px(1.5)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.04, 0.06, 0.10, 0.95)),
                BorderColor::all(Color::srgba(0.56, 0.72, 0.88, 0.40)),
            ))
            .with_children(|card| {
                card.spawn((
                    Node { width: Val::Percent(100.0), height: Val::Px(3.0), flex_shrink: 0.0, ..default() },
                    BackgroundColor(Color::srgb(0.82, 0.22, 0.18)),
                    Pickable::IGNORE,
                ));
                card.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        flex_shrink: 0.0,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(12.0),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|top| {
                    top.spawn((words(&font, "家", 26.0, Color::WHITE), HomeTitle));
                    top.spawn((
                        Node { flex_grow: 1.0, flex_basis: Val::Px(0.0), min_width: Val::Px(0.0), ..default() },
                        Pickable::IGNORE,
                    ))
                    .with_children(|t| {
                        t.spawn((words(&font, "", 14.0, DIM), HomeHead));
                    });
                    button(top, &font, "关上", PLAIN, Some(Act::Close), ());
                });
                card.spawn((
                    Node { width: Val::Percent(100.0), flex_shrink: 0.0, column_gap: Val::Px(8.0), ..default() },
                    Pickable::IGNORE,
                    HomeTabs,
                ))
                .with_children(|tabs| {
                    for (tab, label) in [(Tab::Work, "动手做"), (Tab::Goods, "东西"), (Tab::Hide, "藏东西")] {
                        button(tabs, &font, label, PLAIN, Some(Act::Tab(tab)), HomeTabBtn(tab));
                    }
                });
                card.spawn((
                    crate::fit::ScrollBody,
                    ScrollPosition::default(),
                    Node {
                        flex_grow: 1.0,
                        min_height: Val::Px(0.0),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(8.0),
                        overflow: Overflow::scroll_y(),
                        ..default()
                    },
                    HomeBody,
                ));
            });
        });
}

// ---------------------------------------------------------------------------
// Opening and closing.

#[allow(clippy::too_many_arguments)]
fn open_home(
    keys: Res<ButtonInput<KeyCode>>,
    mut screen: ResMut<MenuScreen>,
    play: Option<Res<PlayState>>,
    map: Option<Res<crate::map_ui::TacticalMap>>,
    mut panel: ResMut<HomePanel>,
) {
    let Some(play) = play else { return };
    let s = &play.sim;
    match *screen {
        MenuScreen::Playing => {
            let map_open = map.is_some_and(|m| m.open);
            if play.started && !s.dead && !s.sleeping && !s.passing && !map_open && keys.just_pressed(KeyCode::KeyE) {
                let room = if s.at_cupboard().is_some() {
                    false
                } else if s.hands_free && s.work_room().is_some() {
                    true
                } else {
                    return;
                };
                *screen = MenuScreen::Home;
                panel.room = room;
                panel.shown.clear();
                panel.clicks.clear();
                info!("NEHOME open room={room}");
            }
        }
        // Taken away, or fallen, with the panel open.
        MenuScreen::Home if s.dead || (!panel.room && s.at_home_floor().is_none()) || (panel.room && s.work_room().is_none()) => {
            *screen = MenuScreen::Playing;
        }
        _ => {}
    }
}

fn take_clicks(
    mut panel: ResMut<HomePanel>,
    mut screen: ResMut<MenuScreen>,
    mut play: Option<ResMut<PlayState>>,
    mut coop: Option<ResMut<crate::coop::Coop>>,
    mut body: Query<&mut ScrollPosition, With<HomeBody>>,
) {
    let clicks = std::mem::take(&mut panel.clicks);
    if *screen != MenuScreen::Home {
        return;
    }
    for act in clicks {
        match act {
            Act::Close => {
                *screen = MenuScreen::Playing;
                if let Some(p) = play.as_deref_mut() {
                    p.click_cooldown = 0.22;
                }
            }
            Act::Tab(t) => {
                if panel.tab != t {
                    panel.tab = t;
                    for mut pos in &mut body {
                        *pos = ScrollPosition::default();
                    }
                }
            }
            Act::Cmd(c) => {
                info!("NEHOME cmd={c:?}");
                if crate::coop::is_guest() {
                    if let Some(co) = coop.as_deref_mut() {
                        crate::coop::guest_home(co, c);
                    }
                } else if let Some(p) = play.as_deref_mut() {
                    p.sim.home_cmd(&c);
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// What the pages show.

#[derive(Clone, Debug, PartialEq)]
struct Btn {
    label: String,
    cmd: Option<HomeCmd>,
    go: bool,
}

impl Btn {
    fn go(label: impl Into<String>, cmd: Option<HomeCmd>) -> Btn {
        Btn { label: label.into(), cmd, go: true }
    }
    fn plain(label: impl Into<String>, cmd: Option<HomeCmd>) -> Btn {
        Btn { label: label.into(), cmd, go: false }
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Line {
    /// A heading over a group of rows.
    Head(String),
    /// A line of words.
    Say(String, Color),
    /// A title, its lines and its buttons.
    Row { title: String, lines: Vec<(String, Color)>, btns: Vec<Btn> },
}

/// The status at the top: the room, the stove, the door, the windows.
fn status(s: &WorldSim, intr: &Interior) -> String {
    let mut parts = vec![format!("屋里 {:.0}°C，外面 {:.0}°C", intr.room_temp_c, s.outdoor_c())];
    let play_s_per_h = 3600.0 / sim::forces::TIME_SCALE;
    if intr.stove_fuel_s > 1.0 {
        parts.push(format!("炉子烧着，还能烧 {:.1} 小时", intr.stove_fuel_s / play_s_per_h));
    } else {
        parts.push("炉子灭了".into());
    }
    let d = &intr.front_door;
    let kind = if d.is_security { "铁门" } else { "木门" };
    parts.push(if d.destroyed {
        format!("大门（{kind}）被砸坏了")
    } else if d.barred {
        format!("大门（{kind}）闩上了")
    } else if d.bar {
        format!("大门（{kind}）有门闩，没闩")
    } else if d.patched {
        format!("大门（{kind}）修补过")
    } else {
        format!("大门（{kind}）")
    });
    parts.push(windows_said(intr));
    if home::blacked_out(intr) {
        parts.push("夜里点灯外面看不见".into());
    }
    if intr.cache_floor {
        parts.push("地板下有夹层".into());
    }
    if intr.alarm {
        parts.push("门后挂着罐头铃".into());
    }
    parts.join(" · ")
}

/// The line at the top of the 动手 page: the room, the floor, the holes.
fn room_status(s: &WorldSim, room: usize) -> String {
    let intr = &s.interiors[room];
    let pf = s.player_floor;
    let mut parts = vec![if intr.num_floors > 1 { format!("{} {}楼", intr.name, pf + 1) } else { intr.name.clone() }];
    parts.push(format!("屋里 {:.0}°C", intr.room_temp_c));
    let holes: Vec<_> = intr.scars.iter().filter(|sc| sc.open > 0).collect();
    if holes.is_empty() {
        parts.push("墙都是好的".into());
    } else {
        let walk = holes.iter().filter(|sc| sc.open >= 2 && !sc.plugged).count();
        let plugged = holes.iter().filter(|sc| sc.plugged).count();
        let mut bit = format!("墙上 {} 个洞", holes.len());
        if walk > 0 {
            bit.push_str(&format!("，{walk} 个能走过去"));
        }
        if plugged > 0 {
            bit.push_str(&format!("，{plugged} 个钉上了"));
        }
        parts.push(bit);
    }
    parts.join(" · ")
}

fn windows_said(intr: &Interior) -> String {
    let n = intr.windows.len();
    let count = |f: &dyn Fn(&sim::interior::RoomWindow) -> bool| intr.windows.iter().filter(|w| f(w)).count();
    let mut bits = Vec::new();
    for (k, zh) in [
        (count(&|w| w.broken && !w.boarded), "破了"),
        (count(&|w| w.film), "蒙了塑料布"),
        (count(&|w| w.quilt), "挂了棉被"),
        (count(&|w| w.boarded), "钉了木板"),
    ] {
        if k > 0 {
            bits.push(format!("{k} 扇{zh}"));
        }
    }
    if bits.is_empty() {
        format!("{n} 扇窗")
    } else {
        format!("{n} 扇窗：{}", bits.join("，"))
    }
}

fn window_state(w: &sim::interior::RoomWindow) -> String {
    let mut bits = vec![if w.broken { "玻璃碎了" } else { "玻璃完好" }];
    if w.film {
        bits.push("蒙了塑料布");
    }
    if w.quilt {
        bits.push("挂着棉被");
    }
    if w.boarded {
        bits.push("钉了木板");
    }
    bits.join("，")
}

/// "木板 4 块（有 2）、锤子（有）"
fn needs(s: &WorldSim, home: usize, job: Job, target: u8) -> (String, bool) {
    let mut bits = Vec::new();
    let mut ok = true;
    for (g, n) in s.uses_for(home, job, target) {
        let have = s.have_here(home, g);
        ok &= have >= n;
        bits.push(format!("{} {n} {}（有 {have}）", g.zh(), g.unit_zh()));
    }
    let tools = s.tools_here(home);
    for g in Good::TOOLS {
        let bit = g.tool_bit().unwrap_or(0);
        if job.tools() & bit != 0 {
            let has = tools & bit != 0;
            ok &= has;
            bits.push(format!("{}（{}）", g.zh(), if has { "有" } else { "没有" }));
        }
    }
    if let Some((g, mul)) = job.quicker_with() {
        let has = tools & g.tool_bit().unwrap_or(0) != 0;
        let pct = ((1.0 - mul) * 100.0).round();
        bits.push(if has { format!("有{}，快 {pct:.0}%", g.zh()) } else { format!("有{}能快 {pct:.0}%", g.zh()) });
    }
    if bits.is_empty() {
        ("不用材料".into(), true)
    } else {
        (format!("要：{}", bits.join("、")), ok)
    }
}

/// How the work sounds, now: "敲打声，现在 158 米内听得见".
fn heard(s: &WorldSim, intr: &Interior, job: Job) -> String {
    let night = s.curfew_now();
    let loud = [Noise::Saw, Noise::Hammer, Noise::Breach]
        .into_iter()
        .filter(|&n| (0..=10).any(|k| job.noise(k as f32 / 10.0) == n))
        .map(|n| (n, home::heard_m(intr, n, night)))
        .max_by(|a, b| a.1.total_cmp(&b.1));
    let when = if night { "宵禁里" } else { "白天" };
    match loud {
        None => "没什么动静".into(),
        Some((n, m)) => {
            let what = match n {
                Noise::Hammer => "敲打声",
                Noise::Breach => "凿墙声",
                _ => "锯木头的声音",
            };
            let warn = if night { "，巡逻听见会来敲门" } else { "" };
            format!("{what}{when} {m:.0} 米内听得见{warn}")
        }
    }
}

fn minutes(job: Job) -> String {
    format!("约 {:.0} 分钟", job.minutes())
}

fn minutes_here(s: &WorldSim, room: usize, job: Job, target: u8) -> String {
    format!("约 {:.0} 分钟", s.minutes_for(room, job, target))
}

fn start_btn(s: &WorldSim, home: usize, job: Job, target: u8, label: &str) -> Btn {
    let same = |w: &home::Work| w.job == job && w.target == target && w.floor == s.player_floor;
    let busy = s.interiors[home].work.as_ref().filter(|w| !same(w));
    let again = s.interiors[home].work.as_ref().is_some_and(same);
    if again {
        return Btn::go("接着做", Some(HomeCmd::Start(job, target)));
    }
    let (_, ok) = needs(s, home, job, target);
    if busy.is_some() || !ok || s.job_possible(home, job, target).is_err() {
        return Btn::plain(label, None);
    }
    Btn::go(label, Some(HomeCmd::Start(job, target)))
}

/// A row for one of the jobs on walls, doors and furniture: what it does, what
/// it needs, how long, how far it is heard, and why not if it cannot be done.
fn room_row(s: &WorldSim, room: usize, job: Job, target: u8, title: String, what: String, label: &str) -> Line {
    let intr = &s.interiors[room];
    let (need, ok) = needs(s, room, job, target);
    let mut lines = vec![(what, DIM), (format!("{need} · {}", minutes_here(s, room, job, target)), if ok { DIM } else { BAD })];
    lines.push((heard(s, intr, job), if s.curfew_now() { WARM } else { DIM }));
    let btns = match s.job_possible(room, job, target) {
        Ok(()) => vec![start_btn(s, room, job, target, label)],
        Err(why) => {
            lines.push((why.to_string(), BAD));
            vec![]
        }
    };
    Line::Row { title, lines, btns }
}

/// What is past a wall cell, said.
fn past_said(s: &WorldSim, room: usize, side: sim::walls::Side, i: u8) -> String {
    use sim::walls::Beyond;
    match s.beyond.get(room).map(|b| b.at(side, i)) {
        Some(Beyond::Room(j, _)) => format!("后面是{}", s.interiors.get(j).map_or("别人家", |r| r.name.as_str())),
        Some(Beyond::Street) if s.player_floor == 0 => "后面是街上".into(),
        Some(Beyond::Street) => "后面是楼外，悬空".into(),
        Some(Beyond::Inside) => "后面是里屋".into(),
        _ => "后面是实心的楼体".into(),
    }
}

/// The 动手 page in any room: the wall in front of you, the doors and the
/// furniture beside you, the holes to board over.
fn room_page(s: &WorldSim, room: usize) -> Vec<Line> {
    use sim::walls;
    let intr = &s.interiors[room];
    let pf = s.player_floor;
    let p = s.player_at;
    let mut out = Vec::new();

    out.push(Line::Head("面前的墙".into()));
    match walls::nearest_cell(intr, p, 2.2) {
        Some((c, _)) => {
            let past = s.beyond.get(room).map_or(walls::Beyond::Solid, |b| b.at(c.side, c.i));
            let mat = walls::mat_of(c.side, past);
            let open = intr.scars.iter().find(|sc| sc.floor == pf && sc.side == c.side && sc.cell == c.i).map_or(0, |sc| sc.open);
            let (label, what) = if open == 0 {
                ("凿洞", "先凿一个能爬过去的洞，再凿一次能弯腰走过去。")
            } else {
                ("凿大", "把洞凿到能弯腰走过去。")
            };
            let title = format!("{}（{}，{}）", c.side.zh(), mat.zh(), past_said(s, room, c.side, c.i));
            out.push(room_row(s, room, Job::Hole, walls::target(c.side, c.i), title, what.into(), label));
        }
        None => out.push(Line::Say("走到墙边再按 E，才能凿那面墙。".into(), DIM)),
    }

    let holes: Vec<&walls::Scar> = intr.scars.iter().filter(|sc| sc.floor == pf && sc.open > 0 && !sc.plugged).collect();
    if !holes.is_empty() {
        out.push(Line::Head("墙上的洞".into()));
        for sc in holes {
            let size = if sc.open >= 2 { "能走过去" } else if sc.passable() { "能爬过去" } else { "凿穿了但过不去" };
            let title = format!("{}上的洞（{size}，{}）", sc.side.zh(), past_said(s, room, sc.side, sc.cell));
            out.push(room_row(s, room, Job::Plug, walls::target(sc.side, sc.cell), title, Job::Plug.does_zh().into(), "封上"));
        }
    }

    if pf == 0 {
        let doors = [(0u8, intr.inner_door.as_ref(), "里外屋之间的门"), (1u8, intr.back_door.as_ref(), "后门")];
        let near: Vec<_> = doors.iter().filter(|(_, d, _)| d.is_some_and(|d| !d.removed && d.at.dist(p) <= 3.0)).collect();
        if !near.is_empty() {
            out.push(Line::Head("门".into()));
            for (t, _, zh) in near {
                out.push(room_row(s, room, Job::TakeDoor, *t, zh.to_string(), Job::TakeDoor.does_zh().into(), "拆下来"));
            }
        }
        let piece = intr
            .colliders
            .iter()
            .enumerate()
            .filter(|(k, _)| !intr.gone.contains(&(*k as u8)))
            .map(|(k, c)| {
                let (u, v) = intr.to_local(p);
                let du = ((u - c.cx).abs() - c.hw).max(0.0);
                let dv = ((v - c.cy).abs() - c.hd).max(0.0);
                (k as u8, (du * du + dv * dv).sqrt())
            })
            .filter(|(_, d)| *d <= 1.4)
            .min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((k, _)) = piece {
            out.push(Line::Head("家具".into()));
            let title = format!("旁边的家具（屋里还剩 {} 件）", intr.furniture);
            out.push(room_row(s, room, Job::Smash, k, title, Job::Smash.does_zh().into(), "劈了"));
        }
    }
    out.push(Line::Say("开始之后到地上的黄圈那儿站着别动就在干；走开就停，回来接着干。白天的动静小，宵禁里凿墙半条街都听得见。".into(), DIM));
    out
}

fn work_page(s: &WorldSim, home: usize) -> Vec<Line> {
    let intr = &s.interiors[home];
    let mut out = Vec::new();
    // The windows, one row each.
    out.push(Line::Head("窗户".into()));
    for (t, w) in intr.windows.iter().enumerate() {
        let t8 = t as u8;
        let mut btns = Vec::new();
        for (job, label) in [(Job::Film, "蒙塑料布"), (Job::Quilt, "挂棉被"), (Job::Unquilt, "取下棉被"), (Job::Board, "钉木板")] {
            if home::possible(intr, job, t8).is_ok() {
                btns.push(start_btn(s, home, job, t8, label));
            }
        }
        out.push(Line::Row { title: format!("窗 {}", t + 1), lines: vec![(window_state(w), DIM)], btns });
    }
    // What each job needs, for the jobs a window can still take.
    for job in [Job::Film, Job::Quilt, Job::Board] {
        if !(0..intr.windows.len()).any(|t| home::possible(intr, job, t as u8).is_ok()) {
            continue;
        }
        let (need, ok) = needs(s, home, job, 0);
        out.push(Line::Say(
            format!("{}：{need}，{}。{}", job.zh(), minutes(job), job.does_zh()),
            if ok { DIM } else { BAD },
        ));
    }
    if (0..intr.windows.len()).any(|t| home::possible(intr, Job::Board, t as u8).is_ok()) {
        out.push(Line::Say(format!("钉木板的{}。", heard(s, intr, Job::Board)), DIM));
    }

    // The rest, one row each.
    out.push(Line::Head("门和屋里".into()));
    for job in [Job::Alarm, Job::Bar, Job::FixDoor, Job::SawUp, Job::FloorCache] {
        if job == Job::FixDoor && !intr.front_door.destroyed {
            continue;
        }
        let (need, ok) = needs(s, home, job, 0);
        let mut lines = vec![(job.does_zh().to_string(), DIM), (format!("{need} · {}", minutes(job)), if ok { DIM } else { BAD })];
        if job.noise(0.0) != Noise::Quiet || job.noise(1.0) != Noise::Quiet {
            lines.push((heard(s, intr, job), if s.curfew_now() { WARM } else { DIM }));
        }
        let btns = match home::possible(intr, job, 0) {
            Ok(()) => vec![start_btn(s, home, job, 0, "做")],
            Err(why) => {
                lines.push((why.to_string(), GOOD));
                vec![]
            }
        };
        out.push(Line::Row { title: job.zh().into(), lines, btns });
    }
    out.push(Line::Say("开始之后到那儿站着别动就在干；走开就停，回来接着干。活计算的是游戏里的钟点。".into(), DIM));
    out
}

fn goods_page(s: &WorldSim, home: usize) -> Vec<Line> {
    let st = &s.interiors[home].stash;
    let mut out = vec![Line::Row {
        title: "一次拿放".into(),
        lines: vec![("出门前带上吃的喝的；回家把材料和工具放下，身上轻，被搜也少些麻烦。".into(), DIM)],
        btns: vec![
            Btn::go("拿上吃的喝的和药", Some(HomeCmd::TakeSupplies)),
            Btn::plain("材料和工具放进柜子", Some(HomeCmd::StoreKit)),
        ],
    }];
    out.push(Line::Head("身上 / 柜子里".into()));
    let mut any = false;
    for g in Good::ALL {
        let (on, kept) = (s.inv.count(g), st.count(g));
        if on == 0 && kept == 0 {
            continue;
        }
        any = true;
        let said = |n: u32| {
            if g.tool_bit().is_some() {
                if n > 0 { "有".to_string() } else { "没有".to_string() }
            } else {
                format!("{n} {}", g.unit_zh())
            }
        };
        let one = |n: u32| n.min(1);
        let btns = vec![
            Btn::plain("存 1", (on > 0).then(|| HomeCmd::Store(g, one(on)))),
            Btn::plain("全存", (on > 1).then_some(HomeCmd::Store(g, u32::MAX))),
            Btn::plain("取 1", (kept > 0).then(|| HomeCmd::Take(g, one(kept)))),
            Btn::plain("全取", (kept > 1).then_some(HomeCmd::Take(g, u32::MAX))),
        ];
        out.push(Line::Row { title: g.zh().into(), lines: vec![(format!("身上 {} · 柜子里 {}", said(on), said(kept)), DIM)], btns });
    }
    if !any {
        out.push(Line::Say("身上和柜子里都空了。".into(), DIM));
    }
    out.push(Line::Say("在家吃饭、喝水、包扎、生炉子，身上没有就从柜子里拿。".into(), DIM));
    out
}

fn contraband_said(c: &Contraband) -> String {
    let mut bits = Vec::new();
    let guns = c.primaries.count_ones();
    if guns > 0 {
        bits.push(format!("枪 {guns} 支"));
    }
    if c.ammo > 0 {
        bits.push(format!("子弹 {} 发", c.ammo));
    }
    let at = c.rpg + c.pf98 + c.hj12 + c.rpo_shmel;
    if at > 0 {
        bits.push(format!("反坦克武器 {at} 具"));
    }
    let nades = c.grenades + c.smoke_grenades;
    if nades > 0 {
        bits.push(format!("手榴弹 {nades} 颗"));
    }
    if c.molotov > 0 {
        bits.push(format!("燃烧瓶 {} 个", c.molotov));
    }
    if c.friendly_fpv > 0 {
        bits.push(format!("无人机 {} 架", c.friendly_fpv));
    }
    if c.radio {
        bits.push("电台".into());
    }
    bits.join("、")
}

fn hide_page(s: &WorldSim, home: usize) -> Vec<Line> {
    let intr = &s.interiors[home];
    let carried = s.carried_contraband();
    let mut out = Vec::new();
    let where_zh = if intr.cache_floor { "地板下的夹层（搜查时被找到的机会减半）" } else { "柜子后面的夹层" };
    out.push(Line::Row {
        title: "身上带着".into(),
        lines: vec![if carried.is_empty() {
            ("身上没有枪、弹药和电台。".into(), GOOD)
        } else {
            (format!("{}。清查、检查站和上门搜查都会搜身。", contraband_said(&carried)), BAD)
        }],
        btns: vec![Btn::go("藏起来", (!carried.is_empty()).then_some(HomeCmd::Hide))],
    });
    out.push(Line::Row {
        title: "藏着的".into(),
        lines: vec![
            if intr.hidden.is_empty() {
                ("什么都没藏。".into(), DIM)
            } else {
                (contraband_said(&intr.hidden), WARM)
            },
            (format!("藏在{where_zh}。"), DIM),
        ],
        btns: vec![Btn::plain("拿出来", (!intr.hidden.is_empty()).then_some(HomeCmd::Unhide))],
    });
    let mut tips = Vec::new();
    if !intr.cache_floor {
        tips.push("撬开地板做夹层（动手做里），被找到的机会减半。");
    }
    if !intr.alarm && !intr.front_door.bar {
        tips.push("挂上罐头铃或装上门闩：搜查的人进门前，你来得及把身上的东西藏好。");
    }
    for t in tips {
        out.push(Line::Say(t.into(), DIM));
    }
    // The things worth selling (L4): the host's.
    let n = s.purse.at_home.len();
    let (lines, cmd) = if s.seat_id != 0 {
        (vec![("联机时家当归房主。".to_string(), DIM)], None)
    } else if n == 0 {
        (vec![("柜子里没有值钱的东西了。".to_string(), DIM)], None)
    } else if !s.assault_over {
        (vec![(format!("柜子里有 {n} 件值钱的东西。仗还在打，市场没开。"), DIM)], None)
    } else if !carried.is_empty() {
        (vec![(format!("柜子里有 {n} 件值钱的东西。身上带着枪去市场就是找死：先藏起来。"), BAD)], None)
    } else {
        (vec![(format!("柜子里有 {n} 件值钱的东西，可以带去早市卖。"), DIM)], Some(HomeCmd::Belongings))
    };
    out.push(Line::Row { title: "家当".into(), lines, btns: vec![Btn::plain("带上家当", cmd)] });
    out
}

/// What is under way, for the line over the pages.
fn work_said(s: &WorldSim, home: usize) -> Option<(String, Btn)> {
    let intr = &s.interiors[home];
    let w = intr.work.as_ref()?;
    let place = match w.job {
        j if j.per_window() => format!("窗 {} 前", w.target + 1),
        Job::Bar | Job::FixDoor | Job::Alarm => "大门里边".into(),
        Job::FloorCache => "里屋的地板上".into(),
        Job::SawUp => "柜子旁边".into(),
        Job::TakeDoor => "那扇门边".into(),
        Job::Smash => "那件家具旁边".into(),
        Job::Hole | Job::Plug => match sim::walls::untarget(w.target) {
            Some((side, _)) if w.floor > 0 => format!("{}楼{}下", w.floor + 1, side.zh()),
            Some((side, _)) => format!("{}下", side.zh()),
            None => "墙下".into(),
        },
        _ => "那儿".into(),
    };
    let left = (w.total() - w.done_min).max(0.0);
    let line = format!("正在做：{} {:.0}%，还要约 {left:.0} 分钟。到{place}站着别动（地上有黄圈）。", w.job.zh(), w.share_done() * 100.0);
    let put = if s.home_index() == Some(home) { "放下，东西放回柜子" } else { "放下" };
    Some((line, Btn::plain(put, Some(HomeCmd::PutDown))))
}

fn page(s: &WorldSim, home: usize, tab: Tab, room: bool) -> Vec<Line> {
    let mut out = Vec::new();
    if let Some((line, btn)) = work_said(s, home) {
        out.push(Line::Row { title: "手上的活".into(), lines: vec![(line, WARM)], btns: vec![btn] });
    }
    out.extend(match tab {
        _ if room => room_page(s, home),
        Tab::Work => work_page(s, home),
        Tab::Goods => goods_page(s, home),
        Tab::Hide => hide_page(s, home),
    });
    if s.subtitle_ttl > 0.0 && !s.subtitle_zh.is_empty() {
        out.push(Line::Say(s.subtitle_zh.clone(), WARM));
    }
    out
}

#[allow(clippy::too_many_arguments)]
fn show_home(
    mut commands: Commands,
    assets: Res<AssetServer>,
    screen: Res<MenuScreen>,
    play: Option<Res<PlayState>>,
    mut panel: ResMut<HomePanel>,
    mut root: Query<&mut Visibility, With<HomeRoot>>,
    mut head: Query<&mut Text, (With<HomeHead>, Without<HomeTitle>)>,
    mut title: Query<&mut Text, (With<HomeTitle>, Without<HomeHead>)>,
    mut tab_row: Query<&mut Node, With<HomeTabs>>,
    body: Query<Entity, With<HomeBody>>,
    mut tabs: Query<(&HomeTabBtn, &mut BackgroundColor, &mut BorderColor)>,
) {
    let open = *screen == MenuScreen::Home;
    for mut v in &mut root {
        let want = if open { Visibility::Inherited } else { Visibility::Hidden };
        if *v != want {
            *v = want;
        }
    }
    if !open {
        return;
    }
    let Some(play) = play else { return };
    let s = &play.sim;
    let here = if panel.room { s.work_room() } else { s.home_index() };
    let Some(home) = here else { return };
    let lines = page(s, home, panel.tab, panel.room);
    let head_text = if panel.room { room_status(s, home) } else { status(s, &s.interiors[home]) };
    let sig = format!("{:?}|{}|{head_text}|{lines:?}", panel.tab, panel.room);
    if sig == panel.shown {
        return;
    }
    panel.shown = sig;
    for mut t in &mut head {
        t.0 = head_text.clone();
    }
    for mut t in &mut title {
        t.0 = if panel.room { "动手".into() } else { "家".into() };
    }
    for mut n in &mut tab_row {
        n.display = if panel.room { Display::None } else { Display::Flex };
    }
    for (tab, mut bg, mut bd) in &mut tabs {
        let look = if tab.0 == panel.tab { PICKED } else { PLAIN };
        bg.0 = look.bg;
        *bd = BorderColor::all(look.border);
    }
    let font = font(&assets);
    for e in &body {
        commands.entity(e).despawn_related::<Children>();
        commands.entity(e).with_children(|b| {
            for line in &lines {
                spawn_line(b, &font, line);
            }
        });
    }
}

fn spawn_line(b: &mut ChildSpawnerCommands, font: &Handle<Font>, line: &Line) {
    match line {
        Line::Head(t) => {
            b.spawn((Node { margin: UiRect::top(Val::Px(6.0)), flex_shrink: 0.0, ..default() }, Pickable::IGNORE))
                .with_children(|h| {
                    h.spawn(words(font, t, 17.0, Color::WHITE));
                });
        }
        Line::Say(t, c) => {
            b.spawn((Node { flex_shrink: 0.0, ..default() }, Pickable::IGNORE)).with_children(|h| {
                h.spawn(words(font, t, 14.0, *c));
            });
        }
        Line::Row { title, lines, btns } => {
            b.spawn((
                Node {
                    width: Val::Percent(100.0),
                    flex_shrink: 0.0,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(10.0),
                    padding: UiRect::all(Val::Px(8.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.07, 0.10, 0.15, 0.85)),
                BorderColor::all(Color::srgba(0.50, 0.66, 0.82, 0.18)),
                Pickable::IGNORE,
            ))
            .with_children(|row| {
                row.spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        flex_grow: 1.0,
                        flex_basis: Val::Px(0.0),
                        min_width: Val::Px(0.0),
                        row_gap: Val::Px(2.0),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|col| {
                    col.spawn(words(font, title, 16.0, TEXT));
                    for (t, c) in lines {
                        col.spawn(words(font, t, 13.0, *c));
                    }
                });
                row.spawn((
                    Node {
                        flex_wrap: FlexWrap::Wrap,
                        justify_content: JustifyContent::FlexEnd,
                        column_gap: Val::Px(6.0),
                        row_gap: Val::Px(6.0),
                        max_width: Val::Px(330.0),
                        flex_shrink: 0.0,
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|bs| {
                    for btn in btns {
                        let look = if btn.go { GO } else { PLAIN };
                        button(bs, font, &btn.label, look, btn.cmd.clone().map(Act::Cmd), ());
                    }
                });
            });
        }
    }
}

// ---------------------------------------------------------------------------
// The ring on the floor where the job is.

#[allow(clippy::too_many_arguments)]
fn mark_work_spot(
    mut commands: Commands,
    play: Option<Res<PlayState>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut mark: Query<(&mut Transform, &mut Visibility), With<WorkSpotMark>>,
) {
    let Ok((mut tf, mut vis)) = mark.single_mut() else {
        commands.spawn((
            Mesh3d(meshes.add(Annulus::new(0.42, 0.55).mesh().resolution(40))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: Color::srgba(1.0, 0.78, 0.18, 0.85),
                emissive: LinearRgba::rgb(1.6, 1.1, 0.2),
                alpha_mode: AlphaMode::Blend,
                unlit: true,
                ..default()
            })),
            Transform::default(),
            Visibility::Hidden,
            bevy::light::NotShadowCaster,
            WorkSpotMark,
        ));
        return;
    };
    let spot = play.as_deref().and_then(|p| {
        let s = &p.sim;
        let room = s.work_room()?;
        let intr = &s.interiors[room];
        let w = intr.work.as_ref()?;
        (w.floor == s.player_floor).then(|| (home::spot(intr, w.job, w.target), sim::walls::storey_base(w.floor)))
    });
    let want = if spot.is_some() { Visibility::Inherited } else { Visibility::Hidden };
    if *vis != want {
        *vis = want;
    }
    if let Some((at, y)) = spot {
        tf.translation = Vec3::new(at.x, y + 0.04, -at.y);
        tf.rotation = Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2);
    }
}
