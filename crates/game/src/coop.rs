//! Co-op on the screen (the network is `crates/net`).
//!
//! - The 联机 page (`MenuScreen::Lobby`): this device's address, the rooms found
//!   on the same Wi-Fi or hotspot, 建立房间, and a keypad to type a host's address.
//! - Playing as the host: the world runs here as always; `play::step_play` hands the
//!   guests' input to each step, and `net_frame` sends the world out. The pause menu
//!   does not stop the world for the others.
//! - Playing as a guest: `play::step_play` sends what is pressed and takes the
//!   host's world instead of stepping its own; nothing is saved here.
//! - The others drawn: their figures, a coloured ring under each, their names; a
//!   line at the top says who is in the room.

use crate::menu_ui::{MenuAction, MenuScreen};
use crate::play::{skin::Live, PlayState};
use crate::{Clock, Eye, Heihe, Player};
use bevy::picking::prelude::Pickable;
use bevy::prelude::*;
use net::find::{Finder, Found};
use net::guest::Guest;
use net::host::{Host, HostEvent};
use sim::geom::P2;
use sim::survival::{SimInput, TickOutput, WorldSim};
use std::net::SocketAddr;
use std::sync::atomic::{AtomicU8, Ordering};
use std::thread::JoinHandle;

static ROLE: AtomicU8 = AtomicU8::new(0);
const OFF: u8 = 0;
const HOST: u8 = 1;
const GUEST: u8 = 2;

/// This game is in someone else's room: the world on screen is theirs, and is
/// never saved here.
pub fn is_guest() -> bool {
    ROLE.load(Ordering::Relaxed) == GUEST
}

/// Playing with others.
pub fn active() -> bool {
    ROLE.load(Ordering::Relaxed) != OFF
}

/// The ring and name colour of each player, by seat (the host is 0).
pub const SEAT_COLOURS: [[f32; 3]; 4] = [[1.0, 0.62, 0.20], [0.25, 0.86, 1.0], [0.55, 1.0, 0.35], [0.95, 0.45, 1.0]];

pub fn seat_colour(id: u8) -> Color {
    let c = SEAT_COLOURS[id as usize % 4];
    Color::srgb(c[0], c[1], c[2])
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CoopAction {
    /// Back from the 联机 page to the start menu.
    Back,
    /// 建立房间 with the start picked on the start menu.
    HostNew,
    /// 建立房间 from the last save.
    HostSave,
    /// Join the room listed `n`th.
    Join(u8),
    /// Show or hide the keypad.
    Keypad,
    Key(char),
    Delete,
    JoinTyped,
}

pub enum Net {
    Off,
    Host(Box<Host>),
    Guest(Box<Guest>),
}

type Joining = JoinHandle<Result<(Guest, WorldSim), (String, String)>>;

#[derive(Resource)]
pub struct Coop {
    pub net: Net,
    finder: Option<Finder>,
    rooms: Vec<Found>,
    joining: Option<(Joining, String)>,
    /// A join that came through: `menu_ui` puts it in play.
    pub joined: Option<(Guest, WorldSim)>,
    /// The game with others ended: why. `menu_ui` goes back to the 联机 page.
    pub ended: Option<String>,
    pub status: String,
    pub typed: String,
    pub keypad: bool,
    pub name: String,
    /// Who came and went, for the line at the top: (words, seconds left).
    notices: Vec<(String, f32)>,
    roster_seen: Vec<(u8, String)>,
}

impl Default for Coop {
    fn default() -> Self {
        let name = std::env::var("NORTHEAST_NAME").ok().filter(|n| !n.trim().is_empty()).unwrap_or_else(|| {
            match net::addrs::local_v4().first() {
                Some(l) => format!("玩家{}", l.ip.octets()[3]),
                None => "玩家".into(),
            }
        });
        Self {
            net: Net::Off,
            finder: None,
            rooms: Vec::new(),
            joining: None,
            joined: None,
            ended: None,
            status: String::new(),
            typed: String::new(),
            keypad: false,
            name,
            notices: Vec::new(),
            roster_seen: Vec::new(),
        }
    }
}

impl Coop {
    pub fn host_mut(&mut self) -> Option<&mut Host> {
        match &mut self.net {
            Net::Host(h) => Some(h),
            _ => None,
        }
    }

    pub fn guest_mut(&mut self) -> Option<&mut Guest> {
        match &mut self.net {
            Net::Guest(g) => Some(g),
            _ => None,
        }
    }

    /// Who is playing: (seat, name), the host first.
    pub fn roster(&self) -> Vec<(u8, String)> {
        match &self.net {
            Net::Host(h) => h.roster(),
            Net::Guest(g) => g.roster.clone(),
            Net::Off => Vec::new(),
        }
    }

    fn name_of(&self, id: u8) -> String {
        self.roster().into_iter().find(|(i, _)| *i == id).map(|(_, n)| n).unwrap_or_else(|| if id == 0 { "房主".into() } else { format!("队友{id}") })
    }

    /// What the 联机 page shows that moves its buttons: the keypad, and how many
    /// rooms are listed (touch.rs logs the buttons again when it changes).
    pub fn layout_key(&self) -> String {
        format!("keypad={} rooms={}", self.keypad, if self.keypad { 0 } else { self.rooms.len() })
    }

    pub fn notice(&mut self, words: String) {
        self.notices.push((words, 5.0));
        if self.notices.len() > 3 {
            self.notices.remove(0);
        }
    }

    /// Opens the 联机 page: looks for rooms.
    pub fn open_lobby(&mut self) {
        if self.finder.is_none() {
            // Hearing beacons listens on a port, which Windows asks about once;
            // NORTHEAST_COOP_BIND (trying it on this machine) only asks around.
            self.finder = Some(Finder::start_with(std::env::var("NORTHEAST_COOP_BIND").is_err()));
        }
        if self.status.is_empty() {
            self.status = "正在找同一个网络里的房间…".into();
        }
    }

    pub fn close_lobby(&mut self) {
        self.finder = None;
        self.rooms.clear();
        self.joining = None;
        self.keypad = false;
        self.status.clear();
    }

    /// Opens a room here. The world is the caller's to set up.
    /// `NORTHEAST_COOP_BIND=127.0.0.1` keeps it to this machine (trying it here
    /// without Windows asking about its firewall).
    pub fn start_host(&mut self) -> Result<(), String> {
        let opened = match std::env::var("NORTHEAST_COOP_BIND").ok().and_then(|b| b.parse::<std::net::IpAddr>().ok()) {
            Some(ip) => Host::open_on(&self.name, SocketAddr::new(ip, net::GAME_PORT), ip.is_unspecified()),
            None => Host::open(&self.name),
        };
        let host = opened.map_err(|e| format!("开不了房间（端口 {} 被占用或没有网络权限）：{e}", net::GAME_PORT))?;
        self.close_lobby();
        self.net = Net::Host(Box::new(host));
        self.roster_seen.clear();
        ROLE.store(HOST, Ordering::Relaxed);
        info!("NECOOP hosting name={} addr={}", self.name, net::addrs::shown());
        Ok(())
    }

    fn join(&mut self, addr: SocketAddr, label: String) {
        if self.joining.is_some() {
            return;
        }
        let name = self.name.clone();
        self.status = format!("正在加入{label}（{addr}）…");
        info!("NECOOP joining addr={addr}");
        match std::thread::Builder::new().name("coop-join".into()).spawn(move || Guest::join(addr, &name)) {
            Ok(h) => self.joining = Some((h, label)),
            Err(e) => self.status = format!("加入不了：{e}"),
        }
    }

    /// A join that has finished, if any: in play (`joined`) or a reason on the page.
    fn settle_join(&mut self) {
        let done = self.joining.as_ref().is_some_and(|(h, _)| h.is_finished());
        if !done {
            return;
        }
        let (h, label) = self.joining.take().unwrap();
        match h.join() {
            Ok(Ok((guest, world))) => {
                info!("NECOOP joined id={} host={}", guest.id, guest.host);
                self.joined = Some((guest, world));
            }
            Ok(Err((zh, en))) => {
                info!("NECOOP join-failed why={en}");
                self.status = format!("没能加入{label}：{zh}");
            }
            Err(_) => self.status = format!("没能加入{label}。"),
        }
    }

    /// Puts a joined game in play: called by `menu_ui` once the world is on screen.
    pub fn begin_guest(&mut self, guest: Guest) {
        self.close_lobby();
        self.notice(format!("已加入 {} 的房间", guest.host));
        self.net = Net::Guest(Box::new(guest));
        self.roster_seen.clear();
        ROLE.store(GUEST, Ordering::Relaxed);
    }

    /// Ends playing with others: the guests are told `why` (as host), or the
    /// host is told this one left (as guest).
    pub fn end(&mut self, sim: Option<&mut WorldSim>, why_zh: &str, why_en: &str) {
        match std::mem::replace(&mut self.net, Net::Off) {
            Net::Host(mut h) => h.close(sim, why_zh, why_en),
            Net::Guest(mut g) => g.leave(),
            Net::Off => {}
        }
        ROLE.store(OFF, Ordering::Relaxed);
        self.notices.clear();
        self.roster_seen.clear();
    }

    fn act(&mut self, a: CoopAction) {
        match a {
            CoopAction::Join(n) => {
                if let Some(r) = self.rooms.get(n as usize).cloned() {
                    self.join(r.addr, format!(" {} 的房间", r.info.host));
                }
            }
            CoopAction::Keypad => {
                self.keypad = !self.keypad;
                info!("NECOOP keypad={}", self.keypad);
            }
            CoopAction::Key(c) => {
                if self.typed.len() < 21 {
                    self.typed.push(c);
                }
                info!("NECOOP typed={}", self.typed);
            }
            CoopAction::Delete => {
                self.typed.pop();
                info!("NECOOP typed={}", self.typed);
            }
            CoopAction::JoinTyped => match parse_addr(&self.typed) {
                Some(addr) => self.join(addr, "房间".into()),
                None => self.status = "地址的样子是 192.168.43.1 这样的四段数字。".into(),
            },
            CoopAction::Back | CoopAction::HostNew | CoopAction::HostSave => {}
        }
    }
}

/// "192.168.1.5" or "192.168.1.5:47431".
pub fn parse_addr(s: &str) -> Option<SocketAddr> {
    let s = s.trim();
    if let Ok(a) = s.parse::<SocketAddr>() {
        return Some(a);
    }
    s.parse::<std::net::Ipv4Addr>().ok().map(|ip| SocketAddr::from((ip, net::GAME_PORT)))
}

/// `menu_ui` hands the 联机 page's buttons here; true if the page is to close.
pub fn act(coop: &mut Coop, a: CoopAction) {
    coop.act(a);
}

// ---------------------------------------------------------------------------
// A frame of play.

/// A guest's 「家」 panel: the command goes to the host with the input.
pub fn guest_home(coop: &mut Coop, cmd: sim::home::HomeCmd) {
    if let Some(g) = coop.guest_mut() {
        g.send(&SimInput { clock_running: true, home: vec![cmd], ..Default::default() }, None);
    }
}

/// A guest's frame in `step_play`: send what is pressed, take the host's world.
/// What it brought (shots, blasts, this player's footsteps and hits).
pub fn guest_frame(coop: &mut Coop, sim: &mut WorldSim, input: &SimInput, facing: Option<f32>, clock: &mut Clock) -> Option<TickOutput> {
    let g = coop.guest_mut()?;
    g.send(input, facing);
    let p = g.poll(sim);
    clock.speed = g.speed;
    let mut fx = p.fx;
    fx.footstep = p.mine.footstep;
    fx.door_action = p.mine.door_action;
    fx.player_hit = p.mine.player_hit;
    if let Some((zh, en)) = p.ended {
        info!("NECOOP ended why={en}");
        coop.ended = Some(zh);
    }
    Some(fx)
}

/// After `step_play`: who came and went; the world kept going (as host) or taken
/// in (as guest) while a menu is open; the world sent out.
#[allow(clippy::too_many_arguments)]
fn net_frame(
    time: Res<Time>,
    heihe: Res<Heihe>,
    screen: Res<MenuScreen>,
    mut play: ResMut<PlayState>,
    clock: Res<Clock>,
    mut coop: ResMut<Coop>,
) {
    let dt = time.delta_secs().clamp(0.0, 0.1);
    for n in &mut coop.notices {
        n.1 -= dt;
    }
    coop.notices.retain(|n| n.1 > 0.0);
    if !play.started {
        return;
    }
    let menu_open = *screen != MenuScreen::Playing;
    let state = &mut *play;
    let mut words: Vec<String> = Vec::new();
    let mut ended: Option<String> = None;
    let mut host_died = false;
    match &mut coop.net {
        Net::Off => {}
        Net::Host(host) => {
            let events = host.poll(&mut state.sim, &heihe.ground);
            if menu_open && !state.sim.dead {
                // The pause menu does not stop the world for the others.
                let still = SimInput { clock_running: true, ..Default::default() };
                let speed = if state.sim.sleeping { sim::survival::SLEEP_PLAY_SPEED } else { clock.speed.max(1.0) };
                let sim_dt = dt * speed;
                let steps = (sim_dt / 0.05).ceil().clamp(1.0, 20.0) as usize;
                for s in 0..steps {
                    if s == 0 {
                        host.feed(&mut state.sim);
                    } else {
                        Host::calm(&mut state.sim);
                    }
                    let out = state.sim.tick(&heihe.city, &heihe.ground, &state.forces, &still, (sim_dt / steps as f32).min(0.25));
                    host.collect(&out);
                }
            }
            host_died = state.sim.dead;
            host.send_frame(&mut state.sim, state.paused, clock.speed, host_died);
            for e in events {
                words.push(match e {
                    HostEvent::Joined { name, .. } => format!("{name} 加入了房间"),
                    HostEvent::Left { name, .. } => format!("{name} 离开了房间"),
                    HostEvent::Refused { name, why_zh } => format!("{name} 没能加入：{why_zh}"),
                });
            }
        }
        Net::Guest(g) => {
            if menu_open {
                g.send(&SimInput { clock_running: true, ..Default::default() }, None);
                let p = g.poll(&mut state.sim);
                if let Some((zh, en)) = p.ended {
                    info!("NECOOP ended why={en}");
                    ended = Some(zh);
                }
            }
        }
    }
    for w in words {
        info!("NECOOP {w}");
        coop.notice(w);
    }
    if ended.is_some() {
        coop.ended = ended;
    }
    if host_died {
        coop.end(Some(&mut state.sim), "房主倒下了，这一局结束了。", "The host died; the game is over.");
        coop.notice("你倒下了，房间关了。".into());
    }
    // Who came and went, as a guest sees it.
    if coop.ended.is_none() && is_guest() {
        let now = coop.roster();
        if !coop.roster_seen.is_empty() {
            let me = coop.guest_mut().map(|g| g.id).unwrap_or(255);
            let came: Vec<String> = now.iter().filter(|r| r.0 != me && !coop.roster_seen.contains(r)).map(|r| format!("{} 加入了房间", r.1)).collect();
            let went: Vec<String> = coop.roster_seen.iter().filter(|r| r.0 != me && !now.contains(r)).map(|r| format!("{} 离开了房间", r.1)).collect();
            for w in came.into_iter().chain(went) {
                coop.notice(w);
            }
        }
        if !now.is_empty() {
            coop.roster_seen = now;
        }
    }
}

// ---------------------------------------------------------------------------
// The 联机 page.

#[derive(Component)]
struct LobbyRoot;
#[derive(Component)]
struct LobbyStatus;
#[derive(Component)]
enum RoomSlot {
    Panel,
    Empty,
    Room(usize),
}

impl RoomSlot {
    fn display(&self, found: usize, keypad: bool) -> Display {
        let shown = match *self {
            Self::Panel => true,
            Self::Empty => found == 0,
            Self::Room(index) => index < found,
        };
        if shown && !keypad { Display::Flex } else { Display::None }
    }
}
#[derive(Component)]
struct RoomLabel(usize);
#[derive(Component)]
struct KeypadBox;
#[derive(Component)]
struct TypedLabel;
#[derive(Component)]
struct HostSaveSlot;

const ROOM_SLOTS: usize = 4;
const ROOM_GAP: f32 = 8.0;

fn room_buttons(list: &mut ChildSpawnerCommands, font: &Handle<Font>) {
    for i in 0..ROOM_SLOTS {
        list.spawn((
            Node { width: Val::Percent(100.0), flex_shrink: 0.0, display: Display::None, ..default() },
            RoomSlot::Room(i),
            Pickable::IGNORE,
        ))
        .with_children(|w| {
            crate::menu_ui::spawn_menu_btn(w, font, "", crate::menu_ui::BTN_PRIMARY, MenuAction::Coop(CoopAction::Join(i as u8)), false, Some(RoomLabel(i)));
        });
    }
}

fn setup_lobby(mut commands: Commands, assets: Res<AssetServer>) {
    let font: Handle<Font> = assets.load("fonts/NotoSansSC-VF.ttf");
    spawn_lobby(&mut commands, font, crate::touch_wanted());
}

fn spawn_lobby(commands: &mut Commands, font: Handle<Font>, touch: bool) {
    let text = |s: &str, px: f32, c: Color| {
        (
            Text::new(s),
            TextFont { font: font.clone().into(), font_size: bevy::text::FontSize::Px(px), ..default() },
            TextColor(c),
            Pickable::IGNORE,
        )
    };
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
            BackgroundColor(Color::srgba(0.015, 0.025, 0.045, 0.62)),
            GlobalZIndex(22),
            Visibility::Hidden,
            LobbyRoot,
        ))
        .with_children(|root| {
            root.spawn((
                crate::fit::FitToScreen,
                crate::fit::FitTall,
                Node {
                    width: Val::Px(if touch { 820.0 } else { 560.0 }),
                    flex_direction: if touch { FlexDirection::Row } else { FlexDirection::Column },
                    padding: UiRect::axes(Val::Px(24.0), Val::Px(if touch { 20.0 } else { 24.0 })),
                    row_gap: Val::Px(10.0),
                    column_gap: Val::Px(24.0),
                    border: UiRect::all(Val::Px(1.5)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.04, 0.06, 0.10, 0.95)),
                BorderColor::all(Color::srgba(0.56, 0.72, 0.88, 0.40)),
            ))
            .with_children(|card| {
                card.spawn((
                    Node {
                        width: Val::Percent(if touch { 42.0 } else { 100.0 }),
                        flex_shrink: 0.0,
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(10.0),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|left| {
                    left.spawn((
                        Node { width: Val::Percent(100.0), height: Val::Px(3.0), flex_shrink: 0.0, ..default() },
                        BackgroundColor(Color::srgb(0.82, 0.22, 0.18)),
                        Pickable::IGNORE,
                    ));
                    left.spawn(text("联机", 28.0, Color::WHITE));
                    left.spawn(text(
                        "连上同一个 Wi-Fi，或者连上同一个手机热点，就能一起在黑河活下去。电脑和手机都行，最多 4 人。一人建立房间，其他人加入。",
                        14.0,
                        Color::srgb(0.80, 0.86, 0.92),
                    ));
                    left.spawn((text("", 14.0, Color::srgb(0.95, 0.78, 0.45)), LobbyStatus));
                });
                card.spawn((
                    crate::fit::ScrollBody,
                    ScrollPosition::default(),
                    Node {
                        flex_grow: 1.0,
                        min_height: Val::Px(0.0),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(if touch { ROOM_GAP } else { 10.0 }),
                        overflow: Overflow::scroll_y(),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|list| {
                    crate::menu_ui::spawn_menu_btn::<crate::menu_ui::NoMarker>(
                        list,
                        &font,
                        "建立房间（我当房主）",
                        crate::menu_ui::BTN_PRIMARY,
                        MenuAction::Coop(CoopAction::HostNew),
                        false,
                        None,
                    );
                    list.spawn((Node { width: Val::Percent(100.0), ..default() }, HostSaveSlot, Pickable::IGNORE)).with_children(|w| {
                        crate::menu_ui::spawn_menu_btn::<crate::menu_ui::NoMarker>(
                            w,
                            &font,
                            "用上次的存档建立房间",
                            crate::menu_ui::BTN_SECONDARY,
                            MenuAction::Coop(CoopAction::HostSave),
                            false,
                            None,
                        );
                    });
                    if touch {
                        // Discovery can finish between finger-down and finger-up.
                        // Give it its own space so it cannot move the controls on
                        // either side, even when the centred card has no rooms.
                        let rows = ROOM_SLOTS as f32;
                        list.spawn((
                            Node {
                                width: Val::Percent(100.0),
                                height: Val::Px(rows * crate::menu_ui::BUTTON_HEIGHT + (rows - 1.0) * ROOM_GAP),
                                flex_shrink: 0.0,
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(ROOM_GAP),
                                ..default()
                            },
                            RoomSlot::Panel,
                            BackgroundColor(Color::srgba(0.02, 0.03, 0.05, 0.6)),
                            Pickable::IGNORE,
                        )).with_children(|panel| {
                            panel.spawn((
                                Node {
                                    width: Val::Percent(100.0),
                                    height: Val::Percent(100.0),
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::Center,
                                    ..default()
                                },
                                RoomSlot::Empty,
                                Pickable::IGNORE,
                            )).with_children(|empty| {
                                empty.spawn(text("同一网络的房间会显示在这里", 16.0, Color::srgb(0.67, 0.76, 0.84)));
                            });
                            room_buttons(panel, &font);
                        });
                    } else {
                        room_buttons(list, &font);
                    }
                    crate::menu_ui::spawn_menu_btn::<crate::menu_ui::NoMarker>(
                        list,
                        &font,
                        "输入房主的地址加入",
                        crate::menu_ui::BTN_SECONDARY,
                        MenuAction::Coop(CoopAction::Keypad),
                        false,
                        None,
                    );
                    list.spawn((
                        Node { width: Val::Percent(100.0), flex_direction: FlexDirection::Column, row_gap: Val::Px(8.0), display: Display::None, ..default() },
                        KeypadBox,
                        Pickable::IGNORE,
                    ))
                    .with_children(|pad| {
                        pad.spawn((
                            Node {
                                width: Val::Percent(100.0),
                                padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)),
                                border: UiRect::all(Val::Px(1.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.02, 0.03, 0.05, 0.95)),
                            BorderColor::all(Color::srgba(0.95, 0.75, 0.38, 0.5)),
                            Pickable::IGNORE,
                        ))
                        .with_children(|b| {
                            b.spawn((text("地址：", 18.0, Color::WHITE), TypedLabel));
                        });
                        for row in [["1", "2", "3", "4", "5", "6"], ["7", "8", "9", "0", ".", "删"]] {
                            pad.spawn((
                                Node { width: Val::Percent(100.0), flex_direction: FlexDirection::Row, justify_content: JustifyContent::SpaceBetween, ..default() },
                                Pickable::IGNORE,
                            ))
                            .with_children(|r| {
                                for k in row {
                                    let action = if k == "删" { CoopAction::Delete } else { CoopAction::Key(k.chars().next().unwrap()) };
                                    r.spawn((Node { width: Val::Percent(15.5), ..default() }, Pickable::IGNORE)).with_children(|c| {
                                        crate::menu_ui::spawn_menu_btn::<crate::menu_ui::NoMarker>(
                                            c,
                                            &font,
                                            k,
                                            crate::menu_ui::BTN_SECONDARY,
                                            MenuAction::Coop(action),
                                            true,
                                            None,
                                        );
                                    });
                                }
                            });
                        }
                        crate::menu_ui::spawn_menu_btn::<crate::menu_ui::NoMarker>(
                            pad,
                            &font,
                            "连接这个地址",
                            crate::menu_ui::BTN_PRIMARY,
                            MenuAction::Coop(CoopAction::JoinTyped),
                            true,
                            None,
                        );
                    });
                    crate::menu_ui::spawn_menu_btn::<crate::menu_ui::NoMarker>(
                        list,
                        &font,
                        if touch { "返回" } else { "返回  [Esc]" },
                        crate::menu_ui::BTN_SUBTLE_DANGER,
                        MenuAction::Coop(CoopAction::Back),
                        false,
                        None,
                    );
                });
            });
        });

    // The line at the top while playing with others.
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                // On a phone, under the frame-time line (perf.rs).
                top: Val::Px(if touch { 26.0 } else { 4.0 }),
                width: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                ..default()
            },
            GlobalZIndex(26),
            Visibility::Hidden,
            Pickable::IGNORE,
            CoopBadge,
        ))
        .with_children(|w| {
            w.spawn((
                Node { padding: UiRect::axes(Val::Px(10.0), Val::Px(3.0)), max_width: Val::Px(760.0), ..default() },
                BackgroundColor(Color::srgba(0.02, 0.03, 0.05, 0.66)),
                Pickable::IGNORE,
            ))
            .with_children(|b| {
                b.spawn((text("", 13.0, Color::srgb(0.90, 0.94, 0.98)), CoopBadgeText, TextLayout::justify(Justify::Center)));
            });
        });
}

#[derive(Component)]
struct CoopBadge;
#[derive(Component)]
struct CoopBadgeText;

/// The 联机 page: found rooms, the typed address, what is going on; a join that
/// came through goes to `menu_ui`.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn lobby(
    screen: Res<MenuScreen>,
    keys: Res<ButtonInput<KeyCode>>,
    mut coop: ResMut<Coop>,
    mut root: Query<&mut Visibility, With<LobbyRoot>>,
    mut status: Query<&mut Text, (With<LobbyStatus>, Without<RoomLabel>, Without<TypedLabel>)>,
    mut slots: Query<(&RoomSlot, &mut Node), (Without<KeypadBox>, Without<HostSaveSlot>)>,
    mut labels: Query<(&RoomLabel, &mut Text), (Without<LobbyStatus>, Without<TypedLabel>)>,
    mut keypad: Query<&mut Node, (With<KeypadBox>, Without<RoomSlot>, Without<HostSaveSlot>)>,
    mut typed: Query<&mut Text, (With<TypedLabel>, Without<LobbyStatus>, Without<RoomLabel>)>,
    mut save_slot: Query<&mut Node, (With<HostSaveSlot>, Without<RoomSlot>, Without<KeypadBox>)>,
    mut has_save: Local<Option<bool>>,
) {
    let open = *screen == MenuScreen::Lobby;
    for mut v in &mut root {
        let want = if open { Visibility::Inherited } else { Visibility::Hidden };
        if *v != want {
            *v = want;
        }
    }
    if !open {
        *has_save = None;
        return;
    }
    coop.settle_join();
    if let Some(rooms) = coop.finder.as_ref().map(|f| f.rooms()) {
        coop.rooms = rooms;
    }
    if coop.keypad {
        let digits = [
            (KeyCode::Digit0, '0'),
            (KeyCode::Digit1, '1'),
            (KeyCode::Digit2, '2'),
            (KeyCode::Digit3, '3'),
            (KeyCode::Digit4, '4'),
            (KeyCode::Digit5, '5'),
            (KeyCode::Digit6, '6'),
            (KeyCode::Digit7, '7'),
            (KeyCode::Digit8, '8'),
            (KeyCode::Digit9, '9'),
            (KeyCode::Numpad0, '0'),
            (KeyCode::Numpad1, '1'),
            (KeyCode::Numpad2, '2'),
            (KeyCode::Numpad3, '3'),
            (KeyCode::Numpad4, '4'),
            (KeyCode::Numpad5, '5'),
            (KeyCode::Numpad6, '6'),
            (KeyCode::Numpad7, '7'),
            (KeyCode::Numpad8, '8'),
            (KeyCode::Numpad9, '9'),
            (KeyCode::Period, '.'),
            (KeyCode::NumpadDecimal, '.'),
            (KeyCode::Semicolon, ':'),
        ];
        for (k, c) in digits {
            if keys.just_pressed(k) {
                coop.act(CoopAction::Key(c));
            }
        }
        if keys.just_pressed(KeyCode::Backspace) {
            coop.act(CoopAction::Delete);
        }
        if keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::NumpadEnter) {
            coop.act(CoopAction::JoinTyped);
        }
    }

    let here = net::addrs::shown();
    let mut words = if here.is_empty() {
        "这台设备没连上 Wi-Fi 或热点：先连上同一个网络（或者打开手机热点让别人连你）。".to_string()
    } else {
        format!("你的地址：{here}\n你的名字：{}", coop.name)
    };
    let scans = coop.finder.as_ref().map(|f| f.scans()).unwrap_or(0);
    let found = coop.rooms.len();
    if coop.joining.is_none() && found > 0 && (coop.status.starts_with("正在找") || coop.status.starts_with("还没找到")) {
        coop.status = format!("找到 {found} 个房间，点一下加入。");
    } else if coop.joining.is_none() && found == 0 && scans > 0 && (coop.status.starts_with("正在找") || coop.status.starts_with("找到")) {
        coop.status = "还没找到房间：要有一个人先「建立房间」。也可以输入房主屏幕上显示的地址。".into();
    }
    if !coop.status.is_empty() {
        words.push_str("\n\n");
        words.push_str(&coop.status);
    }
    for mut t in &mut status {
        if t.0 != words {
            t.0.clone_from(&words);
        }
    }
    // While the keypad is open the rooms found are put away, so a room turning
    // up does not move the keys under a finger.
    for (slot, mut node) in &mut slots {
        let want = slot.display(found, coop.keypad);
        if node.display != want {
            node.display = want;
        }
    }
    for (l, mut t) in &mut labels {
        if let Some(r) = coop.rooms.get(l.0) {
            let other = if net::builds_agree(net::build_id(), &r.info.build) && r.info.net == net::NET_VERSION { "" } else { "（版本不同）" };
            let full = if r.info.players >= r.info.max { "，满了" } else { "" };
            let s = format!("加入「{}」的房间  {}  {}/{} 人{full}{other}", r.info.host, r.addr.ip(), r.info.players, r.info.max);
            if t.0 != s {
                t.0 = s;
            }
        }
    }
    for mut node in &mut keypad {
        let want = if coop.keypad { Display::Flex } else { Display::None };
        if node.display != want {
            node.display = want;
        }
    }
    let shown = format!("地址：{}{}", coop.typed, if coop.keypad { "_" } else { "" });
    for mut t in &mut typed {
        if t.0 != shown {
            t.0.clone_from(&shown);
        }
    }
    let saved = *has_save.get_or_insert_with(|| sim::save::latest().is_some());
    for mut node in &mut save_slot {
        let want = if saved { Display::Flex } else { Display::None };
        if node.display != want {
            node.display = want;
        }
    }
}

/// The line at the top: who is in the room, and who came and went.
fn badge(
    screen: Res<MenuScreen>,
    play: Res<PlayState>,
    coop: Res<Coop>,
    mut root: Query<&mut Visibility, With<CoopBadge>>,
    mut text: Query<&mut Text, With<CoopBadgeText>>,
) {
    let notices: Vec<&str> = coop.notices.iter().map(|n| n.0.as_str()).collect();
    let line = match &coop.net {
        Net::Host(h) => {
            let names: Vec<String> = h.roster().into_iter().map(|(_, n)| n).collect();
            format!("联机房间开着 · 地址 {} · {}/{} 人：{}", net::addrs::shown(), h.players(), 1 + sim::survival::MAX_MATES, names.join("、"))
        }
        Net::Guest(g) => {
            let names: Vec<String> = g.roster.iter().map(|(_, n)| n.clone()).collect();
            format!("在「{}」的房间里 · {} 人：{}", g.host, g.roster.len(), names.join("、"))
        }
        Net::Off => String::new(),
    };
    let mut words = line;
    for n in notices {
        if !words.is_empty() {
            words.push('\n');
        }
        words.push_str(n);
    }
    let show = !words.is_empty() && play.started && matches!(*screen, MenuScreen::Playing | MenuScreen::Paused);
    for mut v in &mut root {
        let want = if show { Visibility::Inherited } else { Visibility::Hidden };
        if *v != want {
            *v = want;
        }
    }
    for mut t in &mut text {
        if t.0 != words {
            t.0.clone_from(&words);
        }
    }
}

// ---------------------------------------------------------------------------
// The others, drawn.

#[derive(Component)]
struct MateFigure(usize);
#[derive(Component)]
struct MateRing(usize);
#[derive(Component)]
struct MateTag(usize);

const SHOWN: usize = sim::survival::MAX_MATES;

fn setup_mates(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    player_mat: Query<&MeshMaterial3d<StandardMaterial>, With<Player>>,
    player_mesh: Query<&Mesh3d, With<Player>>,
) {
    let font: Handle<Font> = assets.load("fonts/NotoSansSC-VF.ttf");
    let (Ok(mat), Ok(mesh)) = (player_mat.single(), player_mesh.single()) else { return };
    let ring = meshes.add(Annulus::new(0.48, 0.66));
    for i in 0..SHOWN {
        commands.spawn((Mesh3d(mesh.0.clone()), MeshMaterial3d(mat.0.clone()), Transform::default(), Visibility::Hidden, MateFigure(i), Live::mate(i)));
        let m = materials.add(StandardMaterial { base_color: Color::WHITE, unlit: true, alpha_mode: AlphaMode::Blend, ..default() });
        commands.spawn((
            Mesh3d(ring.clone()),
            MeshMaterial3d(m),
            Transform::default(),
            Visibility::Hidden,
            bevy::light::NotShadowCaster,
            MateRing(i),
        ));
        commands.spawn((
            Text::new(""),
            TextFont { font: font.clone().into(), font_size: bevy::text::FontSize::Px(13.0), ..default() },
            TextColor(Color::WHITE),
            TextShadow::default(),
            Node { position_type: PositionType::Absolute, ..default() },
            GlobalZIndex(5),
            Visibility::Hidden,
            Pickable::IGNORE,
            MateTag(i),
        ));
    }
}

#[allow(clippy::type_complexity)]
fn draw_mates(
    play: Res<PlayState>,
    coop: Res<Coop>,
    ui_scale: Res<UiScale>,
    eye: Query<(&Camera, &GlobalTransform), With<Eye>>,
    mut figs: Query<(&MateFigure, &mut Transform, &mut Visibility), (Without<MateRing>, Without<MateTag>)>,
    mut rings: Query<(&MateRing, &mut Transform, &MeshMaterial3d<StandardMaterial>, &mut Visibility), (Without<MateFigure>, Without<MateTag>)>,
    mut tags: Query<(&MateTag, &mut Text, &mut TextColor, &mut Node, &mut Visibility), (Without<MateFigure>, Without<MateRing>)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let on = active() && play.started;
    let shown: Vec<&sim::survival::Seat> = if on { play.sim.mates.iter().filter(|m| m.present && !m.seat.dead).map(|m| &m.seat).take(SHOWN).collect() } else { Vec::new() };
    let lift = |s: &sim::survival::Seat| {
        let floor = if s.active_interior.is_some() { s.floor as f32 * sim::interior::FLOOR_H + 0.07 } else { 0.0 };
        floor + crate::play::vault_hop_y(s.vault_t)
    };
    for (f, mut tf, mut vis) in &mut figs {
        let Some(s) = shown.get(f.0) else {
            *vis = Visibility::Hidden;
            continue;
        };
        *vis = Visibility::Inherited;
        tf.translation = Vec3::new(s.at.x, lift(s), -s.at.y);
        tf.rotation = Quat::from_rotation_y(s.facing + std::f32::consts::FRAC_PI_2);
    }
    for (r, mut tf, mat, mut vis) in &mut rings {
        let Some(s) = shown.get(r.0) else {
            *vis = Visibility::Hidden;
            continue;
        };
        *vis = Visibility::Inherited;
        tf.translation = Vec3::new(s.at.x, lift(s) + 0.04, -s.at.y);
        tf.rotation = Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2);
        let c = seat_colour(s.id).with_alpha(0.85);
        // Touched only when it changes, so it is not sent to the GPU every frame.
        if materials.get(&mat.0).is_some_and(|m| m.base_color != c) {
            if let Some(mut m) = materials.get_mut(&mat.0) {
                m.base_color = c;
            }
        }
    }
    let cam = eye.single().ok();
    for (t, mut text, mut colour, mut node, mut vis) in &mut tags {
        let at = shown.get(t.0).and_then(|s| {
            let (c, gt) = cam?;
            let p = c.world_to_viewport(gt, Vec3::new(s.at.x, lift(s) + 2.05, -s.at.y)).ok()?;
            Some((s, p))
        });
        let Some((s, p)) = at else {
            *vis = Visibility::Hidden;
            continue;
        };
        *vis = Visibility::Inherited;
        let name = coop.name_of(s.id);
        if text.0 != name {
            text.0 = name;
        }
        colour.0 = seat_colour(s.id);
        let scale = ui_scale.0.max(0.1);
        node.left = Val::Px(p.x / scale - 24.0);
        node.top = Val::Px(p.y / scale - 18.0);
    }
}

/// For trying co-op without clicking: `NORTHEAST_COOP=host` opens a room at once,
/// `NORTHEAST_COOP=join:<ip>` joins one, `lobby` and `keypad` only open the page; `NORTHEAST_SNAP=<file.png>@<seconds>,...`
/// saves the window at those seconds after the start.
fn by_env(
    mut commands: Commands,
    time: Res<Time<Real>>,
    screen: Res<MenuScreen>,
    mut queue: ResMut<crate::menu_ui::MenuActionQueue>,
    mut coop: ResMut<Coop>,
    mut done: Local<bool>,
    mut snaps: Local<Option<Vec<(String, f32)>>>,
) {
    let snaps = snaps.get_or_insert_with(|| {
        std::env::var("NORTHEAST_SNAP")
            .unwrap_or_default()
            .split(',')
            .filter_map(|s| {
                let (path, at) = s.rsplit_once('@')?;
                Some((path.to_string(), at.parse().ok()?))
            })
            .collect()
    });
    let now = time.elapsed_secs();
    snaps.retain(|(path, at)| {
        if now < *at {
            return true;
        }
        info!("NECOOP snap {path}");
        commands.spawn(bevy::render::view::screenshot::Screenshot::primary_window()).observe(bevy::render::view::screenshot::save_to_disk(path.clone()));
        false
    });
    if *done || *screen != MenuScreen::Start || now < 2.0 {
        return;
    }
    *done = true;
    match std::env::var("NORTHEAST_COOP").ok().as_deref() {
        Some("lobby") => queue.0.push(MenuAction::OpenLobby),
        Some("keypad") => {
            queue.0.push(MenuAction::OpenLobby);
            queue.0.push(MenuAction::Coop(CoopAction::Keypad));
        }
        Some("host") => {
            queue.0.push(MenuAction::OpenLobby);
            queue.0.push(MenuAction::Coop(CoopAction::HostNew));
        }
        Some(j) if j.starts_with("join:") => {
            queue.0.push(MenuAction::OpenLobby);
            coop.typed = j["join:".len()..].to_string();
            queue.0.push(MenuAction::Coop(CoopAction::JoinTyped));
        }
        _ => {}
    }
}

pub fn install(app: &mut App) {
    app.init_resource::<Coop>()
        .add_systems(Update, by_env.before(crate::menu_ui::MenuDrive))
        .add_systems(Startup, (setup_lobby, setup_mates.after(crate::play::setup_play)))
        .add_systems(Update, lobby.after(crate::menu_ui::MenuDrive))
        .add_systems(Update, (net_frame, badge, draw_mates).chain().after(crate::play::step_play).before(crate::play::sync_actors));
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::app::{HierarchyPropagatePlugin, PropagateSet};
    use bevy::camera::{ComputedCameraValues, RenderTargetInfo};
    use bevy::ui::{ui_layout_system, ui_surface::UiSurface, update::propagate_ui_target_cameras};

    #[test]
    fn discovering_and_losing_rooms_keeps_the_same_touch_targets() {
        // Exercise the real flex layout at the emulator's logical size, without a GPU.
        let mut app = App::new();
        app.add_plugins((
            bevy::app::TaskPoolPlugin::default(),
            HierarchyPropagatePlugin::<ComputedUiTargetCamera>::new(PostUpdate),
            HierarchyPropagatePlugin::<ComputedUiRenderTargetInfo>::new(PostUpdate),
        ))
        .init_resource::<UiScale>()
        .init_resource::<UiSurface>()
        .init_resource::<bevy::text::TextPipeline>()
        .init_resource::<bevy::text::FontCx>()
        .init_resource::<bevy::text::RemSize>()
        .init_resource::<bevy::text::ScaleCx>()
        .add_systems(Startup, |mut commands: Commands| spawn_lobby(&mut commands, Handle::default(), true))
        .add_systems(PostUpdate, (propagate_ui_target_cameras, bevy::ui::sync_font_size_to_em_size, ui_layout_system).chain())
        .configure_sets(PostUpdate, (
            PropagateSet::<ComputedUiTargetCamera>::default().after(propagate_ui_target_cameras).before(ui_layout_system),
            PropagateSet::<ComputedUiRenderTargetInfo>::default().after(propagate_ui_target_cameras).before(ui_layout_system),
        ));
        let size = UVec2::new(1067, 480);
        app.world_mut().spawn((Camera2d, Camera {
            computed: ComputedCameraValues {
                target_info: Some(RenderTargetInfo { physical_size: size, scale_factor: 1.0 }),
                ..default()
            },
            viewport: Some(bevy::camera::Viewport { physical_size: size, ..default() }),
            ..default()
        }));
        app.update();
        for saved in [true, false] {
            let mut baseline = None;
            for found in [0, 1, ROOM_SLOTS, 2, 0] {
                let w = app.world_mut();
                for (slot, mut node) in w.query::<(&RoomSlot, &mut Node)>().iter_mut(w) {
                    node.display = slot.display(found, false);
                }
                for mut node in w.query_filtered::<&mut Node, With<HostSaveSlot>>().iter_mut(w) {
                    node.display = if saved { Display::Flex } else { Display::None };
                }
                app.update();
                let w = app.world_mut();
                let mut targets = Vec::new();
                let mut visible_rooms = 0;
                for (label, parent, room) in w.query::<(&Text, &ChildOf, Has<RoomLabel>)>().iter(w) {
                    let n = w.get::<ComputedNode>(parent.parent()).unwrap();
                    if room && n.size().y > 0.0 {
                        visible_rooms += 1;
                    }
                    if matches!(label.0.as_str(), "建立房间（我当房主）" | "输入房主的地址加入" | "返回") {
                        let centre = w.get::<UiGlobalTransform>(parent.parent()).unwrap().transform_point2(Vec2::ZERO);
                        assert!(n.size().y >= 43.0 && (22.0..=458.0).contains(&centre.y));
                        targets.push((label.0.clone(), centre, n.size()));
                    }
                }
                assert_eq!(visible_rooms, found);
                assert_eq!(targets.len(), 3);
                assert_eq!(&targets, baseline.get_or_insert_with(|| targets.clone()));
            }
        }
    }
}

/// Where a player who is not here is drawn on the tactical map.
pub fn map_marks(sim: &WorldSim) -> Vec<(P2, [u8; 4])> {
    if !active() {
        return Vec::new();
    }
    sim.mates
        .iter()
        .filter(|m| m.present && !m.seat.dead)
        .map(|m| {
            let c = SEAT_COLOURS[m.seat.id as usize % 4];
            (m.seat.at, [(c[0] * 255.0) as u8, (c[1] * 255.0) as u8, (c[2] * 255.0) as u8, 255])
        })
        .collect()
}

/// The words over a guest who has fallen.
pub fn fallen_words(sim: &WorldSim, coop_id: Option<u8>) -> Option<String> {
    if !is_guest() {
        return None;
    }
    let left = coop_id.and_then(|id| sim.mates.iter().find(|m| m.id == id)).map(|m| m.respawn_s).unwrap_or(0.0);
    Some(format!(
        "{}\n\n你倒下了。{:.0} 秒后在房主身边重新出发，身上的东西留在倒下的地方。\n\n按 Esc 离开房间",
        sim.death_zh,
        left.max(0.0).ceil()
    ))
}

/// This guest's seat, for `fallen_words`.
pub fn my_id(coop: Option<&Coop>) -> Option<u8> {
    match &coop?.net {
        Net::Guest(g) => Some(g.id),
        _ => None,
    }
}
