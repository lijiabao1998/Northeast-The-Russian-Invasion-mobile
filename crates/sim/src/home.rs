//! The home and what you make for it (家和製作, first part): materials and tools,
//! carried or kept in the cupboard at home; the jobs done at a window, the front
//! door or the floor; what each does to the flat; and who hears the work. The
//! numbers live in data/home.json, each with its source; the research behind
//! them is docs/research/home.md.
//!
//! A job is chosen in the 「家」 panel and paid for when it starts (from what you
//! carry first, then the cupboard). It goes on while someone stands still at its
//! spot, at war-clock speed, and stops when they step away; the work is kept in
//! the flat, so anyone in it can finish it.

use crate::geom::P2;
use crate::interior::{HomeStash, Interior};
use crate::forces::TIME_SCALE;
use crate::survival::{Inventory, TickOutput, WorldSim};
use serde_json::Value;
use std::sync::OnceLock;

#[derive(Clone, Debug)]
pub struct Table {
    root: Value,
}

static TABLE: OnceLock<Table> = OnceLock::new();

/// The table, read once from data/home.json.
pub fn get() -> &'static Table {
    TABLE.get_or_init(|| {
        let path = crate::data_dir().join("home.json");
        let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        Table::from_json(&text).unwrap_or_else(|e| panic!("{e}"))
    })
}

impl Table {
    pub fn from_json(source: &str) -> Result<Table, String> {
        let root: Value = serde_json::from_str(source).map_err(|e| format!("home.json: {e}"))?;
        for part in ["start", "loot", "jobs", "heat", "door", "hiding", "noise"] {
            if root.get(part).is_none() {
                return Err(format!("home.json has no {part}"));
            }
        }
        Ok(Table { root })
    }

    pub fn num(&self, part: &str, key: &str) -> f32 {
        self.root
            .pointer(&format!("/{part}/{key}"))
            .and_then(|v| v.as_f64())
            .unwrap_or_else(|| panic!("home.json has no {part}/{key}")) as f32
    }
}

/// Tool bits, in `Inventory::tools` and `HomeStash::tools`.
pub const HAMMER: u8 = 1;
pub const SAW: u8 = 2;
/// For taking doors off and prying bricks out (crate::walls).
pub const CROWBAR: u8 = 4;
/// For knocking through walls (crate::walls).
pub const SLEDGE: u8 = 8;

/// What can be carried and kept in the cupboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Good {
    Food,
    Water,
    Bandage,
    Medicine,
    Warmer,
    Scrap,
    Coal,
    Wood,
    Boards,
    Nails,
    Film,
    Tape,
    Quilts,
    Tins,
    Hammer,
    Saw,
    Crowbar,
    Sledge,
}

impl Good {
    pub const ALL: [Good; 18] = [
        Good::Food,
        Good::Water,
        Good::Bandage,
        Good::Medicine,
        Good::Warmer,
        Good::Coal,
        Good::Wood,
        Good::Scrap,
        Good::Boards,
        Good::Nails,
        Good::Film,
        Good::Tape,
        Good::Quilts,
        Good::Tins,
        Good::Hammer,
        Good::Saw,
        Good::Crowbar,
        Good::Sledge,
    ];

    pub const TOOLS: [Good; 4] = [Good::Hammer, Good::Saw, Good::Crowbar, Good::Sledge];

    /// What you live on: "带上吃的喝的和药" takes these.
    pub fn is_supply(self) -> bool {
        matches!(self, Good::Food | Good::Water | Good::Bandage | Good::Medicine | Good::Warmer)
    }

    pub fn tool_bit(self) -> Option<u8> {
        match self {
            Good::Hammer => Some(HAMMER),
            Good::Saw => Some(SAW),
            Good::Crowbar => Some(CROWBAR),
            Good::Sledge => Some(SLEDGE),
            _ => None,
        }
    }

    pub fn zh(self) -> &'static str {
        match self {
            Good::Food => "吃的",
            Good::Water => "水",
            Good::Bandage => "绷带",
            Good::Medicine => "药",
            Good::Warmer => "暖宝宝",
            Good::Scrap => "废铁",
            Good::Coal => "煤",
            Good::Wood => "柴",
            Good::Boards => "木板",
            Good::Nails => "钉子",
            Good::Film => "塑料布",
            Good::Tape => "胶带",
            Good::Quilts => "棉被",
            Good::Tins => "空罐头",
            Good::Hammer => "锤子",
            Good::Saw => "锯子",
            Good::Crowbar => "撬棍",
            Good::Sledge => "大锤",
        }
    }

    /// How a count of it is said: 钉子 30 颗, 塑料布 1 块 (one window's).
    pub fn unit_zh(self) -> &'static str {
        match self {
            Good::Food => "份",
            Good::Water => "升",
            Good::Bandage | Good::Medicine | Good::Warmer => "个",
            Good::Scrap | Good::Coal | Good::Wood | Good::Boards | Good::Film => "块",
            Good::Nails => "颗",
            Good::Tape => "卷",
            Good::Quilts => "床",
            Good::Tins => "个",
            Good::Hammer | Good::Saw | Good::Crowbar | Good::Sledge => "把",
        }
    }
}

/// Counting and moving goods in what a person carries.
pub trait Holds {
    fn count(&self, g: Good) -> u32;
    fn put(&mut self, g: Good, n: u32);
    /// Takes up to `n`; returns how many were taken.
    fn take(&mut self, g: Good, n: u32) -> u32;
}

macro_rules! holds_counts {
    ($t:ty) => {
        impl $t {
            fn slot(&mut self, g: Good) -> Option<&mut u32> {
                Some(match g {
                    Good::Food => &mut self.food,
                    Good::Water => &mut self.water,
                    Good::Bandage => &mut self.bandage,
                    Good::Medicine => &mut self.medicine,
                    Good::Warmer => &mut self.warmer,
                    Good::Scrap => &mut self.scrap,
                    Good::Coal => &mut self.coal,
                    Good::Wood => &mut self.wood,
                    Good::Boards => &mut self.boards,
                    Good::Nails => &mut self.nails,
                    Good::Film => &mut self.film,
                    Good::Tape => &mut self.tape,
                    Good::Quilts => &mut self.quilts,
                    Good::Tins => &mut self.tins,
                    Good::Hammer | Good::Saw | Good::Crowbar | Good::Sledge => return None,
                })
            }
        }

        impl Holds for $t {
            fn count(&self, g: Good) -> u32 {
                if let Some(bit) = g.tool_bit() {
                    return u32::from(self.tools & bit != 0);
                }
                match g {
                    Good::Food => self.food,
                    Good::Water => self.water,
                    Good::Bandage => self.bandage,
                    Good::Medicine => self.medicine,
                    Good::Warmer => self.warmer,
                    Good::Scrap => self.scrap,
                    Good::Coal => self.coal,
                    Good::Wood => self.wood,
                    Good::Boards => self.boards,
                    Good::Nails => self.nails,
                    Good::Film => self.film,
                    Good::Tape => self.tape,
                    Good::Quilts => self.quilts,
                    Good::Tins => self.tins,
                    Good::Hammer | Good::Saw | Good::Crowbar | Good::Sledge => 0,
                }
            }

            fn put(&mut self, g: Good, n: u32) {
                if let Some(bit) = g.tool_bit() {
                    if n > 0 {
                        self.tools |= bit;
                    }
                } else if let Some(s) = self.slot(g) {
                    *s = s.saturating_add(n);
                }
            }

            fn take(&mut self, g: Good, n: u32) -> u32 {
                if let Some(bit) = g.tool_bit() {
                    if n > 0 && self.tools & bit != 0 {
                        self.tools &= !bit;
                        return 1;
                    }
                    return 0;
                }
                match self.slot(g) {
                    Some(s) => {
                        let k = (*s).min(n);
                        *s -= k;
                        k
                    }
                    None => 0,
                }
            }
        }
    };
}

holds_counts!(Inventory);
holds_counts!(HomeStash);

/// The jobs. Window jobs take the window's index as their target.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Job {
    Film,
    Quilt,
    Unquilt,
    Board,
    Bar,
    FixDoor,
    FloorCache,
    Alarm,
    SawUp,
    /// Take a door off its hinges for the boards (target 0 the inner door, 1
    /// the back door). In any room (crate::walls).
    TakeDoor,
    /// Break a piece of furniture up for the stove (target: its index in the
    /// room's `colliders`). In any room.
    Smash,
    /// Knock a hole through a wall, or make one bigger (target:
    /// `walls::target`). In any room, on any floor.
    Hole,
    /// Board a hole over (target: `walls::target`).
    Plug,
}

/// What the work sounds like.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Noise {
    Quiet,
    Saw,
    Hammer,
    /// A hammer and chisel or a sledgehammer on brick.
    Breach,
}

impl Job {
    pub const ALL: [Job; 9] = [Job::Alarm, Job::Film, Job::Quilt, Job::Unquilt, Job::SawUp, Job::Board, Job::Bar, Job::FixDoor, Job::FloorCache];

    pub fn zh(self) -> &'static str {
        match self {
            Job::Film => "窗户蒙塑料布",
            Job::Quilt => "窗户挂棉被",
            Job::Unquilt => "取下窗上的棉被",
            Job::Board => "钉木板封窗",
            Job::Bar => "给大门装门闩",
            Job::FixDoor => "修被砸坏的大门",
            Job::FloorCache => "撬开地板做夹层",
            Job::Alarm => "门后挂罐头铃",
            Job::SawUp => "锯一件家具取木板",
            Job::TakeDoor => "拆下门板",
            Job::Smash => "劈家具当柴",
            Job::Hole => "凿墙",
            Job::Plug => "钉木板封洞",
        }
    }

    /// Jobs that can be done in any room, not only your own (crate::walls).
    pub fn anywhere(self) -> bool {
        matches!(self, Job::TakeDoor | Job::Smash | Job::Hole | Job::Plug)
    }

    /// One line on what it does, for the panel.
    pub fn does_zh(self) -> &'static str {
        match self {
            Job::Film => "挡风：屋里少散四分之一的热，炉子省四分之一的煤。风大会刮破。",
            Job::Quilt => "夜里点灯外面看不见（两扇都挂才算），也挡一点风。",
            Job::Unquilt => "把棉被拿回来。",
            Job::Board => "窗外看不进来，屋里点灯也看不见；破窗钉上就不灌风。敲得响。",
            Job::Bar => "插上门闩，硬砸要多撑两分钟（木门一分钟）。在家时按 T 插上或拉开。",
            Job::FixDoor => "门砸坏了关不上，屋里存不住热，谁都能进。修好就能关、能顶。",
            Job::FloorCache => "藏枪和电台的地方，搜查时被找到的机会减半。",
            Job::Alarm => "有人进楼道你会先听见：搜查时来得及把东西藏好，睡着也会被吵醒。",
            Job::SawUp => "用锯子把一件家具锯成两块木板（钉窗、门闩、修门要用）。",
            Job::TakeDoor => "把门从合页上卸下来，拆成木板。门洞从此关不上。",
            Job::Smash => "用锤子把家具砸开，劈成能烧的柴。",
            Job::Hole => "在墙上掏个洞：先能爬过去，再凿一次能走过去。动静很大。",
            Job::Plug => "用木板把墙上的洞钉死：挡人、挡视线、少漏点风。",
        }
    }

    pub fn per_window(self) -> bool {
        matches!(self, Job::Film | Job::Quilt | Job::Unquilt | Job::Board)
    }

    /// War-clock minutes it takes one person.
    pub fn minutes(self) -> f32 {
        let t = get();
        let key = match self {
            Job::Film => "film_min",
            Job::Quilt => "quilt_min",
            Job::Unquilt => "unquilt_min",
            Job::Board => "board_min",
            Job::Bar => "bar_min",
            Job::FixDoor => "fix_min",
            Job::FloorCache => "cache_min",
            Job::Alarm => "alarm_min",
            Job::SawUp => "saw_min",
            Job::TakeDoor => return crate::walls::get().num("hand", "take_door_min"),
            Job::Smash => return crate::walls::get().num("hand", "smash_min"),
            Job::Hole => return crate::walls::get().num("hand", "hole_party_min"),
            Job::Plug => return crate::walls::get().num("hand", "plug_min"),
        };
        t.num("jobs", key)
    }

    /// What it uses up.
    pub fn uses(self) -> Vec<(Good, u32)> {
        let t = get();
        let n = |k: &str| t.num("jobs", k) as u32;
        match self {
            Job::Film => vec![(Good::Film, 1), (Good::Tape, 1)],
            Job::Quilt => vec![(Good::Quilts, 1)],
            Job::Unquilt | Job::SawUp => vec![],
            Job::Board => vec![(Good::Boards, n("board_boards")), (Good::Nails, n("board_nails"))],
            Job::Bar => vec![(Good::Boards, n("bar_boards")), (Good::Nails, n("bar_nails"))],
            Job::FixDoor => vec![(Good::Boards, n("fix_boards")), (Good::Nails, n("fix_nails"))],
            Job::FloorCache => vec![(Good::Nails, n("cache_nails"))],
            Job::Alarm => vec![(Good::Tins, n("alarm_tins"))],
            Job::TakeDoor | Job::Smash | Job::Hole => vec![],
            Job::Plug => {
                let w = crate::walls::get();
                vec![(Good::Boards, w.num("hand", "plug_boards") as u32), (Good::Nails, w.num("hand", "plug_nails") as u32)]
            }
        }
    }

    /// Tool bits it needs.
    pub fn tools(self) -> u8 {
        match self {
            Job::Board | Job::Bar | Job::FixDoor => HAMMER,
            Job::FloorCache => HAMMER | SAW,
            Job::SawUp => SAW,
            Job::TakeDoor | Job::Smash | Job::Hole | Job::Plug => HAMMER,
            _ => 0,
        }
    }

    /// A tool that is not needed but makes the job quicker, and by how much
    /// (the time is multiplied by it).
    pub fn quicker_with(self) -> Option<(Good, f32)> {
        let w = crate::walls::get();
        match self {
            Job::TakeDoor => Some((Good::Crowbar, w.num("hand", "take_door_crowbar_mul"))),
            Job::Smash => Some((Good::Sledge, w.num("hand", "smash_sledge_mul"))),
            Job::Hole => Some((Good::Sledge, w.num("hand", "hole_sledge_mul"))),
            _ => None,
        }
    }

    /// What it sounds like `done` (0..1) of the way through.
    pub fn noise(self, done: f32) -> Noise {
        match self {
            Job::Board | Job::Bar | Job::FixDoor | Job::Smash | Job::Plug => Noise::Hammer,
            Job::TakeDoor => Noise::Hammer,
            Job::Hole => Noise::Breach,
            Job::SawUp => Noise::Saw,
            // Cut the boards first, then nail them back down.
            Job::FloorCache => {
                if done < 0.67 {
                    Noise::Saw
                } else {
                    Noise::Hammer
                }
            }
            _ => Noise::Quiet,
        }
    }
}

/// A job under way in a flat: what is being done, where, how far it has got, and
/// what was paid for it (given back if it is put down).
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Work {
    pub job: Job,
    pub target: u8,
    pub done_min: f32,
    pub paid: Vec<(Good, u32)>,
    /// The floor it is on (jobs on the walls can be on any floor).
    #[serde(default)]
    pub floor: u8,
    /// How long it takes, worked out when it started (0: `Job::minutes`).
    #[serde(default)]
    pub total_min: f32,
}

impl Work {
    pub fn total(&self) -> f32 {
        if self.total_min > 0.0 {
            self.total_min
        } else {
            self.job.minutes()
        }
    }

    pub fn share_done(&self) -> f32 {
        (self.done_min / self.total().max(0.01)).clamp(0.0, 1.0)
    }
}

/// A command from the 「家」 panel.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum HomeCmd {
    /// Put `n` of a good in the cupboard.
    Store(Good, u32),
    /// Take `n` of a good from the cupboard.
    Take(Good, u32),
    /// Put down every material and tool.
    StoreKit,
    /// Take the food, water, bandages, medicine, warmers and rounds.
    TakeSupplies,
    /// Start (or go back to) a job.
    Start(Job, u8),
    /// Put the job down; what it used is given back to the cupboard.
    PutDown,
    /// Gun, rounds and radio into the hiding place, or out of it.
    Hide,
    Unhide,
    /// Things worth selling, for the market.
    Belongings,
    /// The room and floor shown when T was pressed, also in co-op.
    Douse(usize, u8),
}

/// What the windows and their covers do to the flat's heat: `mul` scales the
/// whole flat's loss (and the stove's fuel), `extra` is added for gone windows
/// that are covered, `open` counts gone windows left open (living.json's
/// `broken_window_mul` each).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cover {
    pub mul: f32,
    pub extra: f32,
    pub open: f32,
}

pub fn cover(intr: &Interior) -> Cover {
    let t = get();
    let n = intr.windows.len();
    if n == 0 {
        return Cover { mul: 1.0, extra: 0.0, open: 0.0 };
    }
    let mut saved = 0.0;
    let mut extra = 0.0;
    let mut open = 0.0;
    for w in &intr.windows {
        if w.broken {
            if w.boarded {
                extra += t.num("heat", "broken_boarded_extra");
            } else if w.film {
                extra += t.num("heat", "broken_film_extra");
            } else {
                open += 1.0;
            }
            continue;
        }
        let m = if w.film && w.quilt {
            t.num("heat", "film_quilt_mul")
        } else if w.film {
            t.num("heat", "film_mul")
        } else if w.boarded {
            t.num("heat", "boarded_mul")
        } else if w.quilt {
            t.num("heat", "quilt_mul")
        } else {
            1.0
        };
        saved += 1.0 - m;
    }
    Cover { mul: 1.0 - saved / n as f32, extra, open }
}

/// True if no light inside shows from the street: every window has a quilt over
/// it or is boarded.
pub fn blacked_out(intr: &Interior) -> bool {
    !intr.windows.is_empty() && intr.windows.iter().all(|w| w.quilt || w.boarded) && !outer_hole(intr)
}

/// A hole in an outside wall you can see through (crate::walls): light gets out
/// of it, and sound, as from a broken window.
pub fn outer_hole(intr: &Interior) -> bool {
    use crate::walls::Side;
    // `through` is someone getting through; upstairs on the street side there is
    // nowhere to go, but the light and the noise still get out.
    intr.scars.iter().any(|s| s.side != Side::Split && (s.through || s.side == Side::Front) && s.see_through())
}

/// Where you stand for a job.
pub fn spot(intr: &Interior, job: Job, target: u8) -> P2 {
    match job {
        Job::Film | Job::Quilt | Job::Unquilt | Job::Board => {
            let w = &intr.windows[(target as usize).min(intr.windows.len().saturating_sub(1))];
            w.at.sub(w.out.mul(0.75))
        }
        Job::Bar | Job::FixDoor | Job::Alarm => intr.front_door.inside,
        Job::FloorCache => floor_spot(intr),
        Job::SawUp => intr.locker_at.unwrap_or(intr.front_door.inside),
        Job::TakeDoor => {
            let d = if target == 0 { intr.inner_door.as_ref() } else { intr.back_door.as_ref() };
            d.map_or(intr.front_door.inside, |d| d.at.lerp(d.inside, 0.75))
        }
        Job::Smash => match intr.colliders.get(target as usize) {
            Some(c) => {
                // Stand at the side of it that faces the middle of the room.
                let (mu, mv) = (0.0, intr.depth * 0.5);
                let (du, dv) = (mu - c.cx, mv - c.cy);
                if du.abs() * c.hd > dv.abs() * c.hw {
                    intr.to_world(c.cx + du.signum() * (c.hw + 0.45), c.cy)
                } else {
                    intr.to_world(c.cx, c.cy + dv.signum() * (c.hd + 0.45))
                }
            }
            None => intr.front_door.inside,
        },
        Job::Hole | Job::Plug => match crate::walls::untarget(target).and_then(|(side, i)| crate::walls::cell(intr, side, i)) {
            Some(c) => crate::walls::cell_point(intr, &c, -0.7),
            None => intr.front_door.inside,
        },
    }
}

/// A clear piece of the back room's floor for the hiding place: off the
/// furniture, the stairwell landing and the doors.
pub fn floor_spot(intr: &Interior) -> P2 {
    let hw = intr.half_w;
    let back_mid = (intr.split_v + intr.depth) * 0.5;
    let tries = [
        (-hw * 0.35, back_mid),
        (hw * 0.10, back_mid),
        (-hw * 0.35, intr.depth - 0.9),
        (0.0, intr.split_v + 0.9),
        (-hw * 0.6, back_mid),
    ];
    let clear = |u: f32, v: f32| {
        intr.colliders.iter().all(|c| !c.contains(u, v, 0.35))
            && intr.walk_walls.iter().all(|c| !c.contains(u, v, 0.3))
            && ((u - intr.stairwell_u).abs() > 1.3 || (v - intr.stairwell_v).abs() > 1.3 || intr.num_floors <= 1)
            && intr.back_door.as_ref().is_none_or(|b| intr.to_world(u, v).dist(b.at) > 1.2)
            && intr.locker_at.is_none_or(|l| intr.to_world(u, v).dist(l) > 0.9)
            && intr.stove_at.is_none_or(|s| intr.to_world(u, v).dist(s) > 0.9)
    };
    let (u, v) = tries.iter().copied().find(|&(u, v)| clear(u, v)).unwrap_or(tries[0]);
    intr.to_world(u, v)
}

/// Can `job` be done to `target` in this room, on `floor`, now? `beyond` is
/// what is past its walls (`WorldSim::beyond`). `Err` says why not.
pub fn possible_at(
    intr: &Interior,
    beyond: Option<&crate::walls::RoomBeyond>,
    floor: u8,
    job: Job,
    target: u8,
) -> Result<(), &'static str> {
    use crate::walls::{Beyond, Side};
    match job {
        Job::TakeDoor => {
            if floor != 0 {
                return Err("楼上没有能拆的门");
            }
            let d = if target == 0 { intr.inner_door.as_ref() } else { intr.back_door.as_ref() };
            match d {
                None => Err("这里没有这扇门"),
                Some(d) if d.removed => Err("门板已经拆走了"),
                Some(d) if d.destroyed => Err("门已经被砸烂了，拆不出整块的木板"),
                Some(d) if d.barricade_hp > 0.0 => Err("门顶着，先把东西挪开"),
                Some(_) => Ok(()),
            }
        }
        Job::Smash => {
            if floor != 0 {
                return Err("楼上没有能劈的家具");
            }
            if target as usize >= intr.colliders.len() || intr.gone.contains(&target) {
                return Err("这件家具已经劈了");
            }
            Ok(())
        }
        Job::Hole => {
            let Some((side, i)) = crate::walls::untarget(target) else { return Err("没有这面墙") };
            let Some(c) = crate::walls::cell(intr, side, i) else { return Err("没有这面墙") };
            if !crate::walls::cell_clear(intr, &c, floor) {
                return Err("墙前有家具挡着，先把它劈了");
            }
            let scar = intr.scars.iter().find(|s| s.floor == floor && s.side == side && s.cell == i);
            if scar.is_some_and(|s| s.open >= 2) {
                return Err("洞已经够大了");
            }
            if scar.is_some_and(|s| s.plugged) {
                return Err("洞钉着木板，先拆掉");
            }
            match beyond.map(|b| b.at(side, i)) {
                Some(Beyond::Solid) | None => Err("墙后是实心的楼体，凿穿了也过不去"),
                Some(Beyond::Street) if floor > 0 => Err("楼上凿到街上，只能往下跳"),
                Some(Beyond::Inside) if side != Side::Split => Err("没有这面墙"),
                _ => Ok(()),
            }
        }
        Job::Plug => {
            let Some((side, i)) = crate::walls::untarget(target) else { return Err("没有这面墙") };
            match intr.scars.iter().find(|s| s.floor == floor && s.side == side && s.cell == i) {
                Some(s) if s.open > 0 && !s.plugged => Ok(()),
                Some(s) if s.plugged => Err("已经钉上了"),
                _ => Err("这里没有洞"),
            }
        }
        _ if floor != 0 => Err("要在一楼做"),
        _ => possible(intr, job, target),
    }
}

/// Can `job` be done to `target` in this flat now? `Err` says why not.
pub fn possible(intr: &Interior, job: Job, target: u8) -> Result<(), &'static str> {
    if job.per_window() {
        let Some(w) = intr.windows.get(target as usize) else { return Err("没有这扇窗") };
        return match job {
            Job::Film if w.film => Err("已经蒙好了"),
            Job::Film if w.boarded => Err("窗已经钉死了"),
            Job::Quilt if w.quilt => Err("已经挂上了"),
            Job::Unquilt if !w.quilt => Err("窗上没有棉被"),
            Job::Board if w.boarded => Err("已经钉好了"),
            _ => Ok(()),
        };
    }
    match job {
        Job::Bar if intr.front_door.bar => Err("门闩已经装好了"),
        Job::Bar if intr.front_door.destroyed => Err("门砸坏了，先修门"),
        Job::FixDoor if !intr.front_door.destroyed => Err("门是好的"),
        Job::FloorCache if intr.cache_floor => Err("夹层已经做好了"),
        Job::Alarm if intr.alarm => Err("罐头铃已经挂上了"),
        Job::SawUp if intr.furniture == 0 => Err("屋里没有能锯的家具了"),
        Job::TakeDoor | Job::Smash | Job::Hole | Job::Plug => possible_at(intr, None, 0, job, target),
        _ => Ok(()),
    }
}

/// How far away the work is heard, in metres: the level at 10 m, less what the
/// walls and windows keep in, against the background; capped in streets.
/// `night` is the curfew's quiet.
pub fn heard_m(intr: &Interior, noise: Noise, night: bool) -> f32 {
    let t = get();
    let (level, steady) = match noise {
        Noise::Quiet => return 0.0,
        Noise::Hammer => (t.num("noise", "hammer_db"), false),
        Noise::Saw => (t.num("noise", "saw_db"), true),
        Noise::Breach => (crate::walls::get().num("noise", "breach_db"), false),
    };
    let mut keep_in = t.num("noise", "wall_db");
    for w in &intr.windows {
        let f = if w.broken && !w.boarded && !w.film {
            t.num("noise", "open_db")
        } else if w.boarded || w.film {
            t.num("noise", "covered_db")
        } else {
            t.num("noise", "wall_db")
        };
        keep_in = keep_in.min(f);
    }
    if intr.front_door.open || intr.front_door.destroyed || outer_hole(intr) {
        keep_in = keep_in.min(t.num("noise", "open_db"));
    } else if intr.scars.iter().any(|s| s.side != crate::walls::Side::Split && s.open > 0 && s.plugged) {
        keep_in = keep_in.min(t.num("noise", "covered_db"));
    }
    let bg = if night { t.num("noise", "night_bg_db") } else { t.num("noise", "day_bg_db") };
    let threshold = bg + if steady { t.num("noise", "steady_over_db") } else { 0.0 };
    let r = 10.0 * 10f32.powf((level - keep_in - threshold) / 20.0);
    r.min(t.num("noise", "cap_m"))
}

/// What a new home holds besides the old stash.
pub fn stock_home(st: &mut HomeStash) {
    let t = get();
    st.nails += t.num("start", "nails") as u32;
    st.tape += t.num("start", "tape") as u32;
    st.quilts += t.num("start", "quilts") as u32;
    st.tins += t.num("start", "tins") as u32;
    if t.num("start", "hammer") > 0.0 {
        st.tools |= HAMMER;
    }
    if t.num("start", "saw") > 0.0 {
        st.tools |= SAW;
    }
}

impl WorldSim {
    /// True if you stand in your own flat, on its ground floor.
    pub fn at_home_floor(&self) -> Option<usize> {
        let home = self.home_index()?;
        (self.active_interior == Some(home) && self.player_floor == 0).then_some(home)
    }

    /// How many of `g` you have to hand in `room`: on you, and in your own flat
    /// in the cupboard too.
    pub fn have_here(&self, room: usize, g: Good) -> u32 {
        let stash = if self.home_index() == Some(room) { self.interiors[room].stash.count(g) } else { 0 };
        self.inv.count(g) + stash
    }

    /// The tools to hand in `room`.
    pub fn tools_here(&self, room: usize) -> u8 {
        let stash = if self.home_index() == Some(room) { self.interiors[room].stash.tools } else { 0 };
        self.inv.tools | stash
    }

    /// The room you stand in, if any (the jobs on walls, doors and furniture
    /// are done in any room).
    pub fn work_room(&self) -> Option<usize> {
        self.active_interior.filter(|&i| i < self.interiors.len())
    }

    /// How long `job` takes here: a wall by what it is made of and whether the
    /// hole is being made or widened, less with the tool that makes it quicker.
    pub fn minutes_for(&self, room: usize, job: Job, target: u8) -> f32 {
        let w = crate::walls::get();
        let mut m = match job {
            Job::Hole => match crate::walls::untarget(target) {
                Some((side, i)) => {
                    let past = self.beyond.get(room).map_or(crate::walls::Beyond::Solid, |b| b.at(side, i));
                    let mat = crate::walls::mat_of(side, past);
                    let base = w.num("hand", &format!("hole_{}_min", mat.key()));
                    let open = self.hole_here(room, target).map_or(0, |s| s.open);
                    if open >= 1 {
                        base * w.num("hand", "widen_mul")
                    } else {
                        base
                    }
                }
                None => job.minutes(),
            },
            Job::Plug if self.hole_here(room, target).is_some_and(|s| s.open >= 2) => job.minutes() * 2.0,
            _ => job.minutes(),
        };
        if let Some((g, mul)) = job.quicker_with() {
            if self.tools_here(room) & g.tool_bit().unwrap_or(0) != 0 {
                m *= mul;
            }
        }
        m
    }

    /// Can `job` be done here now (`Err` says why not)?
    pub fn job_possible(&self, room: usize, job: Job, target: u8) -> Result<(), &'static str> {
        if !job.anywhere() && self.home_index() != Some(room) {
            return Err("这活只在自己家做");
        }
        possible_at(&self.interiors[room], self.beyond.get(room), self.player_floor, job, target)
    }

    /// What `job` on `target` takes from the stores: as `Job::uses`, except
    /// that boarding over a hole you can walk through takes twice what a crawl
    /// hole does (data/walls.json hand/plug_*).
    pub fn uses_for(&self, room: usize, job: Job, target: u8) -> Vec<(Good, u32)> {
        let mut uses = job.uses();
        if job == Job::Plug && self.hole_here(room, target).is_some_and(|s| s.open >= 2) {
            for (_, n) in uses.iter_mut() {
                *n *= 2;
            }
        }
        uses
    }

    /// The hole at `target` on the floor you stand on, if there is one.
    pub fn hole_here(&self, room: usize, target: u8) -> Option<&crate::walls::Scar> {
        let (side, i) = crate::walls::untarget(target)?;
        self.interiors.get(room)?.scars.iter().find(|s| s.floor == self.player_floor && s.side == side && s.cell == i)
    }

    /// What is missing for `job`, said as a list ("还缺 木板 2 块、锯子").
    pub fn missing_for(&self, home: usize, job: Job, target: u8) -> Option<String> {
        let mut miss = Vec::new();
        for (g, n) in self.uses_for(home, job, target) {
            let have = self.have_here(home, g);
            if have < n {
                miss.push(format!("{} {} {}", g.zh(), n - have, g.unit_zh()));
            }
        }
        let tools = self.tools_here(home);
        for g in Good::TOOLS {
            if job.tools() & g.tool_bit().unwrap_or(0) != 0 && tools & g.tool_bit().unwrap_or(0) == 0 {
                miss.push(g.zh().to_string());
            }
        }
        (!miss.is_empty()).then(|| format!("还缺 {}", miss.join("、")))
    }

    /// A command from the 「家」 panel: the cupboard in your own flat; the jobs
    /// on walls, doors and furniture in whatever room you stand in.
    pub fn home_cmd(&mut self, cmd: &HomeCmd) {
        if self.dead {
            return;
        }
        let Some(room) = self.work_room() else { return };
        match cmd {
            HomeCmd::Douse(i, floor) => {
                self.douse(*i, *floor);
                return;
            }
            HomeCmd::Start(job, target) => {
                self.start_job(room, *job, *target);
                return;
            }
            HomeCmd::PutDown => {
                self.put_down(room);
                return;
            }
            _ => {}
        }
        let Some(home) = self.home_index() else { return };
        if room != home {
            return;
        }
        match cmd {
            HomeCmd::Store(g, n) => {
                let k = self.inv.take(*g, *n);
                self.interiors[home].stash.put(*g, k);
            }
            HomeCmd::Take(g, n) => {
                let k = self.interiors[home].stash.take(*g, *n);
                self.inv.put(*g, k);
            }
            HomeCmd::StoreKit => {
                for g in Good::ALL {
                    if !g.is_supply() {
                        let k = self.inv.take(g, u32::MAX);
                        self.interiors[home].stash.put(g, k);
                    }
                }
                self.say("把材料和工具都放进了柜子。", "You put the materials and tools in the cupboard.");
            }
            HomeCmd::TakeSupplies => {
                for g in Good::ALL {
                    if g.is_supply() {
                        let k = self.interiors[home].stash.take(g, u32::MAX);
                        self.inv.put(g, k);
                    }
                }
                let ammo = std::mem::take(&mut self.interiors[home].stash.ammo);
                self.inv.ammo += ammo;
                self.say("从柜子里拿上了吃的、水和药。", "You take the food, water and medicine from the cupboard.");
            }
            HomeCmd::Start(..) | HomeCmd::PutDown | HomeCmd::Douse(..) => {}
            HomeCmd::Hide => {
                if self.carried_contraband().is_empty() {
                    return;
                }
                let c = self.take_contraband();
                if c.armed() {
                    self.mark_hands(false);
                }
                self.interiors[home].hidden.add(c);
                let where_zh = if self.interiors[home].cache_floor { "地板下的夹层" } else { "柜子后面的夹层" };
                self.say(&format!("把枪、弹药和电台塞进了{where_zh}。"), "You hide the gun, the rounds and the radio.");
            }
            HomeCmd::Unhide => {
                let c = std::mem::take(&mut self.interiors[home].hidden);
                if c.is_empty() {
                    return;
                }
                if c.armed() {
                    self.mark_hands(false);
                }
                self.give_contraband(c);
                self.say("取出了藏着的东西。", "You take the hidden things out.");
            }
            HomeCmd::Belongings => {
                if self.seat_id != 0 || !self.assault_over || self.purse.at_home.is_empty() || !self.carried_contraband().is_empty() {
                    return;
                }
                let n = self.take_belongings();
                self.say(&format!("从柜子里拿出 {n} 件值钱的东西揣在身上，可以拿去市场卖。"), "You take the things worth selling from the cupboard.");
            }
        }
    }

    /// Put the job under way in `room` down: what it used goes back (to the
    /// cupboard at home, to you elsewhere).
    fn put_down(&mut self, room: usize) {
        let Some(w) = self.interiors[room].work.take() else { return };
        let at_home = self.home_index() == Some(room);
        for (g, n) in w.paid {
            if at_home {
                self.interiors[room].stash.put(g, n);
            } else {
                self.inv.put(g, n);
            }
        }
        if w.job == Job::SawUp {
            self.interiors[room].furniture += 1;
        }
        if at_home {
            self.say(&format!("{}先放下了，用的东西放回柜子。", w.job.zh()), "You put the job down; what it used is back in the cupboard.");
        } else {
            self.say(&format!("{}先放下了。", w.job.zh()), "You put the job down.");
        }
    }

    /// Start `job`, or go back to it if it is the one under way here.
    fn start_job(&mut self, home: usize, job: Job, target: u8) {
        if let Some(w) = &self.interiors[home].work {
            if w.job == job && w.target == target && w.floor == self.player_floor {
                self.say(&format!("接着{}：走到地方站着别动就开工。", job.zh()), "Back to the job: stand still at it.");
            } else {
                self.say(&format!("手上还有活：{}。先做完，或者在「家」里先放下它。", w.job.zh()), "There is a job under way; finish it or put it down first.");
            }
            return;
        }
        if let Err(why) = self.job_possible(home, job, target) {
            self.say(why, why);
            return;
        }
        if let Some(miss) = self.missing_for(home, job, target) {
            self.say(&format!("{}：{miss}。", job.zh()), "Something is missing for that job.");
            return;
        }
        let at_home = self.home_index() == Some(home);
        let mut paid = Vec::new();
        for (g, n) in self.uses_for(home, job, target) {
            let from_inv = self.inv.take(g, n);
            let from_stash = if at_home { self.interiors[home].stash.take(g, n - from_inv) } else { 0 };
            paid.push((g, from_inv + from_stash));
        }
        if job == Job::SawUp {
            self.interiors[home].furniture -= 1;
        }
        let total = self.minutes_for(home, job, target);
        self.interiors[home].work = Some(Work { job, target, done_min: 0.0, paid, floor: self.player_floor, total_min: total });
        let where_zh = match job {
            Job::Film | Job::Quilt | Job::Unquilt | Job::Board => "走到窗前",
            Job::Bar | Job::FixDoor | Job::Alarm => "走到大门里面",
            Job::FloorCache => "走到里屋地上的记号那里",
            Job::SawUp => "在柜子前",
            Job::TakeDoor => "走到门边",
            Job::Smash => "走到那件家具旁边",
            Job::Hole | Job::Plug => "走到墙上的记号那里",
        };
        self.say(&format!("开始{}：{where_zh}站着别动，约 {total:.0} 分钟。走开就停。", job.zh()), "Job started: stand still at it. Step away to stop.");
    }

    /// A step of whoever is in turn now (the host, or a mate in their turn): if
    /// they stand still at the job's spot, the job goes on and is heard.
    pub(crate) fn step_home_work(&mut self, wish_moving: bool, dt: f32, out: &mut TickOutput) {
        let Some(home) = self.work_room() else { return };
        let Some(w) = &self.interiors[home].work else { return };
        let (job, target, total) = (w.job, w.target, w.total());
        if w.floor != self.player_floor {
            return;
        }
        let reach = get().num("jobs", "reach_m");
        let at = spot(&self.interiors[home], job, target);
        if self.player_at.dist(at) > reach || self.dead || self.body.asleep {
            return;
        }
        if wish_moving {
            self.prompt = format!("{}：{:.0}/{total:.0} 分钟（站着别动才干活）", job.zh(), w.done_min);
            return;
        }
        let game_min = dt * TIME_SCALE / 60.0;
        let done = {
            let w = self.interiors[home].work.as_mut().expect("work");
            w.done_min += game_min;
            w.done_min
        };
        let noise = job.noise((done / total).min(1.0));
        let night = self.curfew_now();
        let heard = heard_m(&self.interiors[home], noise, night);
        if heard > 0.0 {
            self.noise_m = self.noise_m.max(heard);
            self.noise_t = self.noise_t.max(0.6);
            if night {
                self.people.heard_work_night = true;
                self.night_work_heard(home, heard);
            }
        }
        self.prompt = if heard > 0.0 {
            format!("{}：{:.0}/{total:.0} 分钟 · 这动静 {heard:.0} 米内听得见", job.zh(), done.min(total))
        } else {
            format!("{}：{:.0}/{total:.0} 分钟", job.zh(), done.min(total))
        };
        if done >= total {
            self.finish_job(home, out);
        }
    }

    /// A job on a wall, a door or the furniture is done (crate::walls).
    fn finish_room_job(&mut self, room: usize, w: &Work, out: &mut TickOutput) {
        use crate::walls::{BreakFx, BreakKind};
        let s = crate::walls::get();
        let floor = w.floor;
        let (zh, en): (String, &str) = match w.job {
            Job::TakeDoor => {
                let intr = &mut self.interiors[room];
                let Some(d) = (if w.target == 0 { intr.inner_door.as_mut() } else { intr.back_door.as_mut() }) else { return };
                d.removed = true;
                d.destroyed = true;
                d.open = true;
                d.hp = 0.0;
                d.barricade_hp = 0.0;
                d.barred = false;
                let fx = BreakFx { at: d.at, y: 1.0, out: d.inside.sub(d.at).norm(), kind: BreakKind::Door, size: d.width, by_hand: true };
                out.breaks.push(fx);
                let boards = s.num("salvage", "door_boards") as u32;
                let wood = s.num("salvage", "door_wood") as u32;
                self.inv.boards += boards;
                self.inv.wood += wood;
                (format!("门从合页上卸了下来，拆出 {boards} 块木板、{wood} 块柴。"), "The door is off its hinges and broken into boards.")
            }
            Job::Smash => {
                let intr = &mut self.interiors[room];
                let k = w.target;
                if intr.gone.contains(&k) {
                    return;
                }
                intr.gone.push(k);
                intr.furniture = intr.furniture.saturating_sub(1);
                if let Some(c) = intr.colliders.get(k as usize).copied() {
                    let at = intr.to_world(c.cx, c.cy);
                    out.breaks.push(BreakFx { at, y: c.h * 0.5, out: intr.v, kind: BreakKind::Wood, size: (c.hw.max(c.hd) * 2.0).min(2.0), by_hand: true });
                }
                let wood = s.num("salvage", "smash_wood") as u32;
                self.inv.wood += wood;
                (format!("家具砸开了，劈出 {wood} 块柴。"), "The furniture is broken up for the stove.")
            }
            Job::Hole => {
                let Some((side, i)) = crate::walls::untarget(w.target) else { return };
                let beyond = self.beyond.get(room).cloned();
                let Some(o) = crate::walls::knock(&mut self.interiors[room], beyond.as_ref(), floor, side, i) else { return };
                out.breaks.push(o.fx(true));
                if let Some(crate::walls::Beyond::Room(j, js)) = beyond.as_ref().map(|b| b.at(side, i)) {
                    if let Some(other) = self.interiors.get_mut(j) {
                        crate::walls::open_twin(other, js, floor, o.at, o.open, true);
                    }
                }
                let past = match beyond.as_ref().map(|b| b.at(side, i)) {
                    Some(crate::walls::Beyond::Room(j, _)) => self.interiors.get(j).map_or("隔壁".to_string(), |r| r.name.clone()),
                    Some(crate::walls::Beyond::Street) => "外面".to_string(),
                    _ => "那边".to_string(),
                };
                if o.open >= 2 {
                    (format!("洞凿大了，能弯腰走过去，通到{past}。"), "The hole is big enough to walk through.")
                } else {
                    (format!("墙凿穿了，能爬过去，通到{past}。再凿一次能走过去。"), "You are through the wall; the hole is big enough to crawl through.")
                }
            }
            Job::Plug => {
                let Some((side, i)) = crate::walls::untarget(w.target) else { return };
                let intr = &mut self.interiors[room];
                if let Some(sc) = intr.scars.iter_mut().find(|sc| sc.floor == floor && sc.side == side && sc.cell == i) {
                    sc.plugged = true;
                }
                ("洞用木板钉死了。".into(), "The hole is boarded over.")
            }
            _ => return,
        };
        self.interiors[room].revision += 1;
        out.door_action = true;
        self.say(&zh, en);
    }

    /// In the curfew a patrol within earshot of the work comes to the door.
    fn night_work_heard(&mut self, home: usize, heard: f32) {
        if self.visit_at.is_some() || !self.assault_over {
            return;
        }
        let door = self.interiors[home].front_door.outside;
        let near = self.squads.iter().any(|s| s.men.iter().any(|m| m.hp > 0.0 && m.at.dist(door) <= heard));
        if !near {
            return;
        }
        let t = get();
        self.visit_at = Some(self.hour + t.num("noise", "night_knock_after_h"));
        self.visit_noise = true;
        self.add_suspicion_raw(t.num("noise", "night_suspicion"));
        self.say("外面有人用俄语喊了一声，脚步声朝这栋楼过来了。他们听见了。", "Someone shouts outside in Russian. Footsteps turn towards the building. They heard it.");
    }

    /// The job is done: it changes the flat.
    fn finish_job(&mut self, home: usize, out: &mut TickOutput) {
        let Some(w) = self.interiors[home].work.take() else { return };
        if w.job.anywhere() {
            self.finish_room_job(home, &w, out);
            return;
        }
        let t = get();
        let i = w.target as usize;
        let intr = &mut self.interiors[home];
        let (zh, en): (String, &str) = match w.job {
            Job::Film => {
                intr.windows[i].film = true;
                ("窗户蒙好了塑料布，缝都用胶带封上了。屋里没那么透风了。".into(), "The window is sheeted and taped.")
            }
            Job::Quilt => {
                intr.windows[i].quilt = true;
                ("棉被钉在了窗框上。".into(), "The quilt is up over the window.")
            }
            Job::Unquilt => {
                intr.windows[i].quilt = false;
                self.inv.quilts += 1;
                ("把窗上的棉被取了下来。".into(), "You take the quilt down.")
            }
            Job::Board => {
                intr.windows[i].boarded = true;
                ("窗户用木板钉死了。".into(), "The window is boarded up.")
            }
            Job::Bar => {
                intr.front_door.bar = true;
                ("门闩装好了。在家时走到门边按 T 插上或拉开。".into(), "The bar is fitted. T at the door to bar or unbar it.")
            }
            Job::FixDoor => {
                let d = &mut intr.front_door;
                d.destroyed = false;
                d.open = false;
                d.barricade_hp = 0.0;
                d.barred = false;
                d.patched = true;
                d.hp = if d.is_security { t.num("door", "steel_hp") } else { t.num("door", "wood_hp") };
                ("大门修好了，钉了几块板子，能关上了。".into(), "The door is mended and shuts again.")
            }
            Job::FloorCache => {
                intr.cache_floor = true;
                // What was behind the cupboard goes under the floor.
                ("地板下的夹层做好了。以后藏的东西都放这里。".into(), "The hiding place under the floor is done.")
            }
            Job::Alarm => {
                intr.alarm = true;
                ("罐头用绳子串好挂在门后，有人开门就会响。".into(), "The tins hang behind the door on a string.")
            }
            Job::SawUp => {
                let n = t.num("jobs", "saw_boards") as u32;
                self.inv.boards += n;
                (format!("锯出了 {n} 块木板。"), "You saw it into boards.")
            }
            Job::TakeDoor | Job::Smash | Job::Hole | Job::Plug => unreachable!("finish_room_job"),
        };
        self.interiors[home].revision += 1;
        out.door_action = true;
        self.say(&zh, en);
    }

    /// T at the front door of your flat, when the bar is fitted: bar it, or lift it.
    pub(crate) fn toggle_bar(&mut self, home: usize) {
        let t = get();
        let d = &mut self.interiors[home].front_door;
        if d.destroyed || !d.bar {
            return;
        }
        if d.barred {
            d.barred = false;
            d.barricade_hp = 0.0;
            self.say("拉开了门闩。", "You lift the bar.");
        } else {
            let s = if d.is_security { t.num("door", "bar_steel_s") } else { t.num("door", "bar_wood_s") };
            let hp = s * t.num("door", "breach_hp_s");
            d.barred = true;
            d.open = false;
            d.barricade_hp = hp;
            d.max_barricade_hp = d.max_barricade_hp.max(hp);
            self.say("插上了门闩。", "You drop the bar into its brackets.");
        }
        self.interiors[home].revision += 1;
    }

    /// The chance a search finds what is hidden in flat `i`, from the search's own.
    pub(crate) fn hidden_find_p(&self, i: usize, base: f32) -> f32 {
        let mul = if self.interiors[i].cache_floor { get().num("hiding", "floor_mul") } else { 1.0 };
        (base * mul).min(0.95)
    }

    /// They come to the door of flat `i` with you in it. The bar is lifted from
    /// inside rather than broken; the tins or the bar give a moment to push what
    /// you carry into the hiding place. True if the door was forced.
    pub(crate) fn door_with_you_in(&mut self, i: usize) -> bool {
        let home = self.home_index() == Some(i);
        let barred = home && self.interiors[i].front_door.barred;
        let warned = home && (barred || self.interiors[i].alarm);
        if warned && !self.carried_contraband().is_empty() {
            let c = self.take_contraband();
            if c.armed() {
                self.mark_hands(false);
            }
            self.interiors[i].hidden.add(c);
            let how = if self.interiors[i].alarm { "门后的罐头一响" } else { "门闩挡了他们一下" };
            let where_zh = if self.interiors[i].cache_floor { "地板下" } else { "柜子后面" };
            self.say(&format!("{how}，你赶紧把枪和电台塞进了{where_zh}。"), "The warning gives you a moment to hide the gun and the radio.");
        }
        if barred {
            let d = &mut self.interiors[i].front_door;
            d.barred = false;
            d.barricade_hp = 0.0;
            d.open = true;
            self.interiors[i].revision += 1;
            return false;
        }
        Self::force_door(&mut self.interiors[i])
    }

    /// Each morning: wind tears some of the film.
    pub(crate) fn tear_film(&mut self, day: u32) {
        let Some(home) = self.home_index() else { return };
        let t = get();
        let p = t.num("heat", "tear_p_day");
        let mut torn = 0;
        for (k, w) in self.interiors[home].windows.iter_mut().enumerate() {
            if !w.film {
                continue;
            }
            let pk = if w.broken { p * t.num("heat", "tear_broken_mul") } else { p };
            let roll = crate::geom::hash01(self.seed as i64 ^ ((day as i64) << 8) ^ k as i64, 0x7EA0);
            if roll < pk {
                w.film = false;
                torn += 1;
            }
        }
        if torn > 0 {
            self.interiors[home].revision += 1;
            let zh = "夜里风大，窗上的塑料布被刮破了，得重新蒙。";
            if self.active_interior == Some(home) {
                self.say(zh, "The wind tore the film on a window in the night.");
            } else {
                self.home_note = Some((zh.into(), "The wind tore the film on a window.".into()));
            }
        }
    }
}

/// Kept for the screen: is `p` standing at the job in `intr`, and how far along.
pub fn working_at(intr: &Interior, p: P2) -> Option<(Job, f32)> {
    let w = intr.work.as_ref()?;
    (p.dist(spot(intr, w.job, w.target)) <= get().num("jobs", "reach_m")).then(|| (w.job, w.share_done()))
}

/// Materials and tools found in a search.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Kit {
    pub boards: u32,
    pub nails: u32,
    pub film: u32,
    pub tape: u32,
    pub quilts: u32,
    pub tools: u8,
}

impl Kit {
    /// Into what you carry; says what it was ("钉子×40、锤子"), empty if nothing.
    pub fn give(&self, inv: &mut Inventory) -> String {
        let mut parts = Vec::new();
        for (g, n) in [(Good::Boards, self.boards), (Good::Nails, self.nails), (Good::Film, self.film), (Good::Tape, self.tape), (Good::Quilts, self.quilts)] {
            if n > 0 {
                inv.put(g, n);
                parts.push(format!("{}×{n}", g.zh()));
            }
        }
        for g in Good::TOOLS {
            let bit = g.tool_bit().unwrap_or(0);
            if self.tools & bit != 0 {
                if inv.tools & bit == 0 {
                    parts.push(g.zh().to_string());
                }
                inv.tools |= bit;
            }
        }
        parts.join("、")
    }
}

/// What a search of a shop or a flat's back room turns up for the jobs at home:
/// a hardware shop's nails, sheeting, tape and tools, a clothes shop's bedding,
/// a flat's jar of nails, tape and the tools a household keeps.
pub fn roll_kit(kind: crate::survival::ShopKind, flat: bool, seed: i64) -> Kit {
    use crate::survival::ShopKind;
    let t = get();
    let roll = |salt: u32| crate::geom::hash01(seed, 0x4B00 ^ salt);
    let upto = |salt: u32, hi: f32| ((roll(salt) * (hi + 1.0)).floor() as u32).min(hi as u32);
    let mut k = Kit::default();
    match kind {
        ShopKind::Hardware => {
            let (lo, hi) = (t.num("loot", "hardware_nails_min"), t.num("loot", "hardware_nails_max"));
            k.nails = (lo + roll(1) * (hi - lo)).round() as u32;
            k.film = 1 + upto(2, t.num("loot", "hardware_film_max") - 1.0);
            k.tape = 1 + upto(3, t.num("loot", "hardware_tape_max") - 1.0);
            k.boards = upto(4, t.num("loot", "hardware_boards_max"));
            let p = t.num("loot", "hardware_tool_p");
            if roll(5) < p {
                k.tools |= HAMMER;
            }
            if roll(6) < p {
                k.tools |= SAW;
            }
        }
        ShopKind::Clothes if !flat => {
            k.quilts = 1 + upto(7, t.num("loot", "clothes_quilts_max") - 1.0);
        }
        _ => {}
    }
    if flat {
        if roll(8) < t.num("loot", "flat_tape_p") {
            k.tape += 1;
        }
        k.nails += upto(9, t.num("loot", "flat_nails_max"));
        if roll(10) < t.num("loot", "flat_quilt_p") {
            k.quilts += 1;
        }
        if roll(11) < t.num("loot", "flat_hammer_p") {
            k.tools |= HAMMER;
        }
        if roll(12) < t.num("loot", "flat_saw_p") {
            k.tools |= SAW;
        }
    }
    k
}

impl WorldSim {
    /// Standing at the cupboard in your own flat (where E opens the 「家」
    /// panel), unless a shelf not yet searched is nearer.
    pub fn at_cupboard(&self) -> Option<usize> {
        let home = self.at_home_floor()?;
        let intr = &self.interiors[home];
        let d = intr.locker_at?.dist(self.player_at);
        if d > 1.6 {
            return None;
        }
        let shelf_nearer = intr.loots.iter().any(|l| !l.searched && l.at.dist(self.player_at) < d);
        (!shelf_nearer).then_some(home)
    }
}

impl WorldSim {
    /// How many of `g` you can use now: what you carry, and in your own flat what
    /// is in the cupboard too.
    pub fn have(&self, g: Good) -> u32 {
        let home = self.home_index().filter(|&h| self.active_interior == Some(h));
        self.inv.count(g) + home.map_or(0, |h| self.interiors[h].stash.count(g))
    }

    /// Use one of `g`: from what you carry, or at home from the cupboard.
    pub(crate) fn use_one(&mut self, g: Good) -> bool {
        if self.inv.take(g, 1) == 1 {
            return true;
        }
        match self.home_index().filter(|&h| self.active_interior == Some(h)) {
            Some(h) => self.interiors[h].stash.take(g, 1) == 1,
            None => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::city::City;
    use crate::forces::Forces;
    use crate::survival::{SimInput, Soldier, Squad, SquadState};
    use crate::walk::Ground;
    use std::sync::OnceLock;

    struct Heihe {
        city: City,
        ground: Ground,
        forces: Forces,
    }

    fn heihe() -> &'static Heihe {
        static H: OnceLock<Heihe> = OnceLock::new();
        H.get_or_init(|| {
            let (city, _) = crate::load_heihe().expect("Heihe data");
            let forces = Forces::from_json(&std::fs::read_to_string(crate::data_dir().join("russia/forces.json")).unwrap()).unwrap();
            let ground = Ground::new_with_interiors(&city, &WorldSim::new(&city).interiors);
            Heihe { city, ground, forces }
        })
    }

    fn run(sim: &mut WorldSim, input: &SimInput, seconds: f32) {
        let h = heihe();
        let mut first = input.clone();
        first.clock_running = true;
        let still = SimInput { wish_move: input.wish_move, clock_running: true, ..Default::default() };
        let n = (seconds * 10.0).ceil().max(1.0) as usize;
        for k in 0..n {
            sim.tick(&h.city, &h.ground, &h.forces, if k == 0 { &first } else { &still }, 0.1);
        }
    }

    /// A world with you standing at `at` in your own flat.
    fn at_home(at: impl Fn(&Interior) -> P2) -> (WorldSim, usize) {
        let mut sim = WorldSim::new(&heihe().city);
        let home = sim.home_index().expect("a home");
        sim.player_at = at(&sim.interiors[home]);
        sim.player_floor = 0;
        run(&mut sim, &SimInput::default(), 0.1);
        assert_eq!(sim.active_interior, Some(home), "standing in the flat");
        (sim, home)
    }

    fn cmd(sim: &mut WorldSim, c: HomeCmd) {
        run(sim, &SimInput { home: vec![c], ..Default::default() }, 0.1);
    }

    #[test]
    fn the_cupboard_takes_and_gives_and_a_new_home_has_the_first_jobs_kit() {
        let (mut sim, home) = at_home(|i| i.locker_at.unwrap());
        assert_eq!(sim.at_cupboard(), Some(home));
        let st = &sim.interiors[home].stash;
        assert!(st.nails >= 50 && st.tins >= 3 && st.tape >= 1 && st.quilts >= 1 && st.tools & HAMMER != 0, "{st:?}");
        assert_eq!(st.tools & SAW, 0, "no saw at home");

        let food = sim.inv.food;
        cmd(&mut sim, HomeCmd::TakeSupplies);
        assert!(sim.inv.food >= food + 2, "took the food");
        let carried = sim.inv.food;
        cmd(&mut sim, HomeCmd::Store(Good::Food, 1));
        assert_eq!(sim.inv.food, carried - 1);
        assert_eq!(sim.interiors[home].stash.food, 1);

        cmd(&mut sim, HomeCmd::Take(Good::Hammer, 1));
        assert!(sim.inv.tools & HAMMER != 0 && sim.interiors[home].stash.tools & HAMMER == 0, "the hammer moved");
        sim.inv.nails = 7;
        cmd(&mut sim, HomeCmd::StoreKit);
        assert_eq!(sim.inv.nails, 0);
        assert!(sim.inv.tools == 0 && sim.interiors[home].stash.tools & HAMMER != 0, "the tools went back");
        assert!(sim.inv.food == carried - 1, "food is not part of the kit");
    }

    #[test]
    fn a_job_goes_on_only_while_you_stand_still_at_it_and_is_paid_when_it_starts() {
        let (mut sim, home) = at_home(|i| i.front_door.inside);
        let tins = sim.interiors[home].stash.tins;
        cmd(&mut sim, HomeCmd::Start(Job::Alarm, 0));
        assert_eq!(sim.interiors[home].stash.tins, tins - 3, "three tins used");
        assert!(sim.interiors[home].work.is_some());

        // 5 war-clock minutes are 20 s of play. Walking on the spot does nothing.
        run(&mut sim, &SimInput { wish_move: P2::new(0.0, 0.0001), ..Default::default() }, 0.0);
        let before = sim.interiors[home].work.as_ref().unwrap().done_min;
        let mut walk = SimInput { wish_move: P2::new(0.3, 0.0), ..Default::default() };
        walk.clock_running = true;
        sim.player_at = spot(&sim.interiors[home], Job::Alarm, 0);
        let h = heihe();
        sim.tick(&h.city, &h.ground, &h.forces, &walk, 0.1);
        assert!(sim.interiors[home].work.as_ref().unwrap().done_min <= before + 1e-4, "no work while moving");

        sim.player_at = spot(&sim.interiors[home], Job::Alarm, 0);
        run(&mut sim, &SimInput::default(), 12.0);
        assert!(!sim.interiors[home].alarm, "not yet");
        run(&mut sim, &SimInput::default(), 10.0);
        assert!(sim.interiors[home].alarm && sim.interiors[home].work.is_none(), "done in 20 s");
    }

    #[test]
    fn putting_a_job_down_gives_back_what_it_used() {
        let (mut sim, home) = at_home(|i| i.locker_at.unwrap());
        sim.inv.boards = 4;
        let nails = sim.have_here(home, Good::Nails);
        cmd(&mut sim, HomeCmd::Start(Job::Board, 0));
        assert_eq!(sim.inv.boards, 0);
        assert_eq!(sim.have_here(home, Good::Nails), nails - 30);
        cmd(&mut sim, HomeCmd::PutDown);
        assert!(sim.interiors[home].work.is_none());
        assert_eq!(sim.have_here(home, Good::Boards), 4);
        assert_eq!(sim.have_here(home, Good::Nails), nails);
    }

    #[test]
    fn a_job_says_what_is_missing_and_does_not_start() {
        let (mut sim, home) = at_home(|i| i.locker_at.unwrap());
        assert_eq!(sim.missing_for(home, Job::SawUp, 0).as_deref(), Some("还缺 锯子"));
        assert!(sim.missing_for(home, Job::Board, 0).unwrap().contains("木板 4 块"));
        cmd(&mut sim, HomeCmd::Start(Job::Board, 0));
        assert!(sim.interiors[home].work.is_none());
    }

    #[test]
    fn sawing_furniture_needs_the_saw_and_gives_two_boards() {
        let (mut sim, home) = at_home(|i| i.locker_at.unwrap());
        sim.inv.tools |= SAW;
        let pieces = sim.interiors[home].furniture;
        cmd(&mut sim, HomeCmd::Start(Job::SawUp, 0));
        assert_eq!(sim.interiors[home].furniture, pieces - 1);
        run(&mut sim, &SimInput::default(), 41.0);
        assert_eq!(sim.inv.boards, 2);
        assert!(sim.noise_m > 5.0, "sawing is heard a little");
    }

    #[test]
    fn covers_cut_the_flats_loss_as_the_research_works_out() {
        let (mut sim, home) = at_home(|i| i.locker_at.unwrap());
        let intr = &mut sim.interiors[home];
        assert!(!intr.windows.is_empty(), "the home has street windows");
        assert_eq!(cover(intr), Cover { mul: 1.0, extra: 0.0, open: 0.0 });
        for w in &mut intr.windows {
            w.film = true;
        }
        assert!((cover(intr).mul - 0.75).abs() < 1e-4);
        for w in &mut intr.windows {
            w.quilt = true;
        }
        assert!((cover(intr).mul - 0.71).abs() < 1e-4);
        assert!(blacked_out(intr));
        intr.windows[0].film = false;
        intr.windows[0].quilt = false;
        intr.windows[0].broken = true;
        let c = cover(intr);
        assert_eq!(c.open, 1.0, "a gone window left open");
        intr.windows[0].boarded = true;
        let c = cover(intr);
        assert_eq!(c.open, 0.0);
        assert!((c.extra - 0.05).abs() < 1e-4, "boarded, it adds 0.05 not 5.67");
    }

    #[test]
    fn a_sheeted_flat_stays_warmer_and_its_stove_burns_slower() {
        let h = heihe();
        let mut runs = Vec::new();
        for film in [false, true] {
            let (mut sim, home) = at_home(|i| i.locker_at.unwrap());
            for w in &mut sim.interiors[home].windows {
                w.film = film;
            }
            sim.interiors[home].stove_fuel_s = 400.0;
            sim.pass_time(&h.city, &h.ground, &h.forces, &crate::routine::Routine::default(), 0.5);
            let fuel = sim.interiors[home].stove_fuel_s;
            sim.interiors[home].stove_fuel_s = 0.0;
            sim.interiors[home].room_temp_c = 18.0;
            sim.hour = 30.0;
            for _ in 0..40 {
                sim.step_rooms(15.0 * 60.0 / 15.0, &mut TickOutput::default());
            }
            runs.push((fuel, sim.interiors[home].room_temp_c));
        }
        assert!(runs[1].0 > runs[0].0 + 1.0, "fuel left: {:?}", runs);
        assert!(runs[1].1 > runs[0].1 + 0.3, "room after ten hours: {:?}", runs);
    }

    #[test]
    fn hammering_is_heard_as_far_as_the_research_works_out() {
        let (sim, home) = at_home(|i| i.locker_at.unwrap());
        let mut intr = sim.interiors[home].clone();
        intr.front_door.open = false;
        for w in &mut intr.windows {
            w.broken = false;
        }
        let night = heard_m(&intr, Noise::Hammer, true);
        let day = heard_m(&intr, Noise::Hammer, false);
        let saw = heard_m(&intr, Noise::Saw, true);
        assert!((night - 158.0).abs() < 2.0, "night {night}");
        assert!((day - 50.0).abs() < 1.0, "day {day}");
        assert!((saw - 28.0).abs() < 1.0, "saw {saw}");
        intr.windows[0].broken = true;
        assert_eq!(heard_m(&intr, Noise::Hammer, true), 300.0, "a broken window lets it all out");
        assert_eq!(heard_m(&intr, Noise::Quiet, true), 0.0);
    }

    #[test]
    fn the_bar_drops_and_lifts_with_t_and_holds_two_minutes_on_a_steel_door() {
        let (mut sim, home) = at_home(|i| i.front_door.inside);
        sim.interiors[home].front_door.bar = true;
        let steel = sim.interiors[home].front_door.is_security;
        run(&mut sim, &SimInput { fortify_or_stove: true, ..Default::default() }, 0.1);
        let d = &sim.interiors[home].front_door;
        assert!(d.barred && !d.open);
        let secs = if steel { 120.0 } else { 60.0 };
        assert!((d.barricade_hp - secs * 12.0).abs() < 1.0, "hp {}", d.barricade_hp);
        run(&mut sim, &SimInput { fortify_or_stove: true, ..Default::default() }, 0.1);
        let d = &sim.interiors[home].front_door;
        assert!(!d.barred && d.barricade_hp == 0.0);
    }

    #[test]
    fn with_you_in_a_barred_door_is_opened_not_forced_and_the_gun_goes_under_the_floor() {
        let (mut sim, home) = at_home(|i| i.locker_at.unwrap());
        sim.inv.unlock_primary(crate::survival::PrimaryWeapon::Qbz191);
        assert!(!sim.carried_contraband().is_empty());
        sim.interiors[home].front_door.bar = true;
        sim.interiors[home].front_door.barred = true;
        sim.interiors[home].front_door.barricade_hp = 1440.0;
        sim.interiors[home].cache_floor = true;
        let forced = sim.door_with_you_in(home);
        assert!(!forced, "they did not have to break it");
        assert!(!sim.interiors[home].front_door.destroyed);
        assert!(sim.carried_contraband().is_empty(), "the gun is hidden");
        assert!(!sim.interiors[home].hidden.is_empty());
        assert!((sim.hidden_find_p(home, 0.5) - 0.25).abs() < 1e-5, "under the floor it is found half as often");

        // No bar, no tins: no warning, and a barricade is forced as before.
        let (mut sim, home) = at_home(|i| i.locker_at.unwrap());
        sim.inv.unlock_primary(crate::survival::PrimaryWeapon::Qbz191);
        sim.interiors[home].front_door.barricade_hp = 65.0;
        assert!(sim.door_with_you_in(home));
        assert!(!sim.carried_contraband().is_empty(), "nothing gave you the moment");
        assert!(sim.interiors[home].front_door.destroyed);
    }

    #[test]
    fn a_forced_door_can_be_mended() {
        let (mut sim, home) = at_home(|i| i.front_door.inside);
        let d = &mut sim.interiors[home].front_door;
        d.destroyed = true;
        d.open = true;
        sim.inv.boards = 3;
        assert!(possible(&sim.interiors[home], Job::Bar, 0).is_err(), "no bar on a broken door");
        cmd(&mut sim, HomeCmd::Start(Job::FixDoor, 0));
        assert!(sim.interiors[home].work.is_some());
        sim.player_at = spot(&sim.interiors[home], Job::FixDoor, 0);
        run(&mut sim, &SimInput::default(), 4.0 * 60.0 + 1.0);
        let d = &sim.interiors[home].front_door;
        assert!(!d.destroyed && d.patched && d.hp > 100.0, "{d:?}");
    }

    #[test]
    fn hammering_in_the_curfew_brings_the_patrol_that_hears_it_to_the_door() {
        let (mut sim, home) = at_home(|i| i.front_door.inside);
        sim.order_posted = true;
        sim.assault_over = true;
        sim.hour = 24.0 + 23.0;
        assert!(sim.curfew_now());
        let door = sim.interiors[home].front_door.outside;
        let from = door.add(P2::new(60.0, 0.0));
        let men = (0..3)
            .map(|i| Soldier {
                id: 9000 + i,
                at: from.add(P2::new(0.0, i as f32 * 1.5)),
                floor: 0,
                facing: 0.0,
                hp: 100.0,
                optics: false,
                shot_cd: 0.0,
                speed: 0.0,
                phase: 0.0,
                in_cover: false,
                vault_t: 0.0,
                grenade_cd: 99.0,
            })
            .collect();
        sim.squads.push(Squad {
            target: 0,
            id: 8000,
            state: SquadState::Patrol,
            route_idx: 0,
            wp_idx: 0,
            wp_dir: 1,
            men,
            meter: 0.0,
            last_seen: from,
            lost_for: 0.0,
            timer: 0.0,
            ignore_for: 0.0,
            held_at: from,
            shouted: false,
            hostile: false,
            stuck_t: 0.0,
            last_lead_at: from,
        });
        sim.interiors[home].work = Some(Work { job: Job::Bar, target: 0, done_min: 0.0, paid: vec![], floor: 0, total_min: 0.0 });
        sim.player_at = spot(&sim.interiors[home], Job::Bar, 0);
        let suspicion = sim.suspicion;
        sim.step_home_work(false, 0.1, &mut TickOutput::default());
        assert!(sim.noise_m > 150.0, "heard {}", sim.noise_m);
        assert!(sim.visit_at.is_some() && sim.visit_noise, "they are coming");
        assert!(sim.suspicion > suspicion);
        assert!(sim.people.heard_work_night, "the stairwell heard it too");
    }

    #[test]
    fn film_tears_some_mornings() {
        let (mut sim, home) = at_home(|i| i.locker_at.unwrap());
        let mut torn_days = 0;
        for day in 0..200 {
            for w in &mut sim.interiors[home].windows {
                w.film = true;
            }
            sim.tear_film(day);
            torn_days += usize::from(sim.interiors[home].windows.iter().any(|w| !w.film));
        }
        let n = sim.interiors[home].windows.len() as f32;
        let expect = 200.0 * (1.0 - 0.95f32.powf(n));
        assert!((torn_days as f32 - expect).abs() < 12.0, "torn on {torn_days} days, about {expect:.0} expected");
    }

    #[test]
    fn shops_and_flats_turn_up_materials_and_tools() {
        use crate::survival::ShopKind;
        let mut hammers = 0;
        let mut saws = 0;
        for seed in 0..400 {
            let k = roll_kit(ShopKind::Hardware, false, seed);
            assert!((30..=80).contains(&k.nails) && k.film >= 1 && k.tape >= 1, "{k:?}");
            let f = roll_kit(ShopKind::Pharmacy, true, seed);
            hammers += usize::from(f.tools & HAMMER != 0);
            saws += usize::from(f.tools & SAW != 0);
            assert_eq!(roll_kit(ShopKind::Pharmacy, false, seed), Kit::default(), "a pharmacy has none");
        }
        assert!((200..280).contains(&hammers), "flats with a hammer: {hammers}/400");
        assert!((70..130).contains(&saws), "flats with a saw: {saws}/400");
    }

    #[test]
    fn eating_leaves_a_tin_and_at_home_you_eat_from_the_cupboard() {
        let (mut sim, home) = at_home(|i| i.locker_at.unwrap());
        sim.inv.food = 0;
        let stash = sim.interiors[home].stash.food;
        assert!(stash > 0);
        sim.body.hunger = 20.0;
        run(&mut sim, &SimInput { use_food: true, ..Default::default() }, 0.1);
        assert_eq!(sim.interiors[home].stash.food, stash - 1, "from the cupboard");
        assert_eq!(sim.inv.tins, 1);
    }

    #[test]
    fn every_number_in_the_table_says_where_it_comes_from() {
        let src = std::fs::read_to_string(crate::data_dir().join("home.json")).unwrap();
        assert!(!src.contains("DRAFT"), "a number still marked DRAFT");
        let mut n = 0;
        for (part, v) in get().root.as_object().unwrap() {
            let Some(m) = v.as_object() else { continue };
            for (k, x) in m {
                if let Some(stem) = k.strip_suffix("_basis") {
                    let b = x.as_str().unwrap_or("");
                    assert!(["reported", "derived", "play"].contains(&b), "{part}/{k} = {b}");
                    assert!(m.contains_key(&format!("{stem}_src")), "{part}/{stem} has a basis but no source");
                    n += 1;
                } else if x.is_number() {
                    let stem = k.strip_suffix("_min").or_else(|| k.strip_suffix("_max")).unwrap_or(k);
                    assert!(
                        m.contains_key(&format!("{k}_basis")) || m.contains_key(&format!("{stem}_basis")),
                        "{part}/{k} has no basis"
                    );
                }
            }
        }
        assert!(n > 40, "{n} sourced numbers");
    }

    #[test]
    fn a_save_from_before_the_home_jobs_still_loads() {
        let (sim, _) = at_home(|i| i.locker_at.unwrap());
        let mut v = serde_json::to_value(&sim).unwrap();
        let strip = |o: &mut serde_json::Value, keys: &[&str]| {
            if let Some(m) = o.as_object_mut() {
                for k in keys {
                    m.remove(*k);
                }
            }
        };
        strip(&mut v, &["visit_noise"]);
        strip(&mut v["inv"], &["boards", "nails", "film", "tape", "quilts", "tins", "tools"]);
        for intr in v["interiors"].as_array_mut().unwrap() {
            strip(intr, &["work", "cache_floor", "alarm"]);
            strip(&mut intr["stash"], &["medicine", "wood", "boards", "nails", "film", "tape", "quilts", "tins", "tools"]);
            strip(&mut intr["front_door"], &["bar", "barred", "patched"]);
            for w in intr["windows"].as_array_mut().unwrap() {
                strip(w, &["film", "quilt"]);
            }
        }
        let back: WorldSim = serde_json::from_value(v).expect("an old save loads");
        assert!(back.interiors.iter().all(|i| i.work.is_none() && !i.alarm));
    }
}
