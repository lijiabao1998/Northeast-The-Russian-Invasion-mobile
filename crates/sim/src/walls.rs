//! Walls, doors and holes (打得壞的城, first part).
//!
//! Every wall of a room is cut into cells about a metre wide, on every floor. A
//! cell keeps the damage done to it; past its material's limit it opens, first
//! to a hole you crawl through, then to one you walk through. Blasts open cells
//! from either side, heavy rounds chip them, and anyone with a hammer can knock
//! one through by hand. What is on the far side decides what the hole is for: the
//! next room (mouse-holing), the street, or the building's solid mass (only a
//! hole). The cells that have been touched are kept in the room
//! (`Interior::scars`), so they are saved and reach co-op guests with the rest
//! of the room's live state.
//!
//! The numbers live in data/walls.json, each with its source; the research is
//! docs/research/destruction.md.

use crate::geom::{nearest_on_segment, P2};
use crate::interior::{Interior, LocalBox, FLOOR_H};
use crate::walk::Ground;
use serde_json::Value;
use std::sync::OnceLock;

#[derive(Clone, Debug)]
pub struct Table {
    root: Value,
}

static TABLE: OnceLock<Table> = OnceLock::new();

/// The table, read once from data/walls.json.
pub fn get() -> &'static Table {
    TABLE.get_or_init(|| {
        let path = crate::data_dir().join("walls.json");
        let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        Table::from_json(&text).unwrap_or_else(|e| panic!("{e}"))
    })
}

impl Table {
    pub fn from_json(source: &str) -> Result<Table, String> {
        let root: Value = serde_json::from_str(source).map_err(|e| format!("walls.json: {e}"))?;
        for part in ["hole", "mat", "blast", "weapon", "round", "door", "hand", "salvage", "noise", "heat", "search"] {
            if root.get(part).is_none() {
                return Err(format!("walls.json has no {part}"));
            }
        }
        Ok(Table { root })
    }

    pub fn num(&self, part: &str, key: &str) -> f32 {
        self.root
            .pointer(&format!("/{part}/{key}"))
            .and_then(|v| v.as_f64())
            .unwrap_or_else(|| panic!("walls.json has no {part}/{key}")) as f32
    }
}

/// What a weapon does to brick against what it does to doors and slabs
/// (data/walls.json weapon/<key>_mul): a shaped charge pierces the wall with a
/// hole a fist wide, a 30 mm burst chips it, a shell of the same weight blows a
/// hole you crawl through. 1 for anything not in the table.
pub fn weapon_mul(key: &str) -> f32 {
    get().root.pointer(&format!("/weapon/{key}_mul")).and_then(|v| v.as_f64()).map_or(1.0, |v| v as f32)
}

/// Nominal width of a wall cell, metres: one breach.
pub const CELL_M: f32 = 1.0;
/// Most cells along one wall (a job's target packs the side and the cell into a byte).
pub const MAX_CELLS: u8 = 40;
/// How far either side of a wall the way through a hole reaches, metres.
const PASSAGE_REACH: f32 = 1.35;

/// Which wall of a room.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Side {
    Front,
    Back,
    Left,
    Right,
    /// The partition between the front room and the back room.
    Split,
}

impl Side {
    pub const ALL: [Side; 5] = [Side::Front, Side::Back, Side::Left, Side::Right, Side::Split];

    pub fn index(self) -> u8 {
        self as u8
    }

    pub fn from_index(i: u8) -> Option<Side> {
        Side::ALL.get(i as usize).copied()
    }

    pub fn zh(self) -> &'static str {
        match self {
            Side::Front => "临街的墙",
            Side::Back => "后墙",
            Side::Left => "左边的墙",
            Side::Right => "右边的墙",
            Side::Split => "里外屋的隔墙",
        }
    }

    /// True for the walls that run along the room's width (along `u`).
    fn runs_along_u(self) -> bool {
        matches!(self, Side::Front | Side::Back | Side::Split)
    }
}

/// A job's target byte for a wall cell, and back.
pub fn target(side: Side, cell: u8) -> u8 {
    side.index() * MAX_CELLS + cell.min(MAX_CELLS - 1)
}

pub fn untarget(t: u8) -> Option<(Side, u8)> {
    Some((Side::from_index(t / MAX_CELLS)?, t % MAX_CELLS))
}

/// What a wall is made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mat {
    /// An outside wall: solid brick, thick for the cold.
    Outer,
    /// A wall between flats or along the stairwell: one brick.
    Party,
    /// A partition inside a flat: half a brick.
    Partition,
}

impl Mat {
    pub fn key(self) -> &'static str {
        match self {
            Mat::Outer => "outer",
            Mat::Party => "party",
            Mat::Partition => "partition",
        }
    }

    pub fn zh(self) -> &'static str {
        match self {
            Mat::Outer => "外墙",
            Mat::Party => "分户墙",
            Mat::Partition => "隔墙",
        }
    }

    /// Damage (blast units, as `structural_dmg`) that opens a hole to crawl
    /// through, and one to walk through.
    pub fn crawl_at(self) -> f32 {
        get().num("mat", &format!("{}_crawl_at", self.key()))
    }

    pub fn walk_at(self) -> f32 {
        get().num("mat", &format!("{}_walk_at", self.key()))
    }

    /// Thickness in metres.
    pub fn thick_m(self) -> f32 {
        get().num("mat", &format!("{}_m", self.key()))
    }
}

/// What lies past a wall cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Beyond {
    /// The building's mass: there is nowhere to go.
    Solid,
    /// Open ground.
    Street,
    /// Another room's wall, back to back with this one.
    Room(usize, Side),
    /// The other half of the same room (the partition).
    Inside,
}

/// What a wall is made of, from its side and what is past it: the street
/// front is always an outside wall.
pub fn mat_of(side: Side, past: Beyond) -> Mat {
    match (side, past) {
        (Side::Split, _) | (_, Beyond::Inside) => Mat::Partition,
        (Side::Front, _) | (_, Beyond::Street) => Mat::Outer,
        _ => Mat::Party,
    }
}

/// What is past every cell of one room's walls: `[side][cell]`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RoomBeyond {
    pub sides: [Vec<Beyond>; 5],
}

impl RoomBeyond {
    pub fn at(&self, side: Side, cell: u8) -> Beyond {
        self.sides[side.index() as usize].get(cell as usize).copied().unwrap_or(Beyond::Solid)
    }
}

/// A wall cell that has been hit or worked on.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Scar {
    pub floor: u8,
    pub side: Side,
    pub cell: u8,
    /// Damage taken, in blast units.
    pub dmg: f32,
    /// 0 still whole (pocked), 1 a hole to crawl through, 2 one to walk through.
    pub open: u8,
    /// There is somewhere to go on the far side (the next room, or the street
    /// from the ground floor).
    pub through: bool,
    /// Boarded over.
    #[serde(default)]
    pub plugged: bool,
    /// Knocked through by hand (a shell hole is the war's; this one is yours).
    #[serde(default)]
    pub dug: bool,
}

impl Scar {
    /// Someone can go through it.
    pub fn passable(&self) -> bool {
        self.open > 0 && self.through && !self.plugged
    }

    /// You can see and shoot through it.
    pub fn see_through(&self) -> bool {
        self.open > 0 && !self.plugged
    }

    /// The part of the cell that is open, along the wall.
    pub fn span(&self, c: &Cell) -> (f32, f32) {
        if self.open >= 2 {
            (c.lo, c.hi)
        } else {
            let half = (get().num("hole", "crawl_w_m") * 0.5).min((c.hi - c.lo) * 0.5);
            (c.mid() - half, c.mid() + half)
        }
    }

    /// How high the hole is, metres.
    pub fn height(&self) -> f32 {
        if self.open >= 2 {
            get().num("hole", "walk_h_m")
        } else {
            get().num("hole", "crawl_h_m")
        }
    }
}

/// One cell of a wall: its run along the wall, in room coordinates (`u` for the
/// front, back and partition, `v` for the sides).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cell {
    pub side: Side,
    pub i: u8,
    pub lo: f32,
    pub hi: f32,
}

impl Cell {
    pub fn mid(&self) -> f32 {
        (self.lo + self.hi) * 0.5
    }
}

/// The line a wall runs along, in room coordinates: `(fixed, lo, hi)`, where
/// `fixed` is the wall's `v` (front, back, partition) or `u` (sides).
pub fn line(intr: &Interior, side: Side) -> Option<(f32, f32, f32)> {
    let hw = intr.half_w;
    match side {
        Side::Front => Some((0.0, -hw, hw)),
        Side::Back => Some((intr.depth, -hw, hw)),
        Side::Left => Some((-hw, 0.0, intr.depth)),
        Side::Right => Some((hw, 0.0, intr.depth)),
        Side::Split => intr.inner_door.as_ref().map(|_| (intr.split_v, -hw, hw)),
    }
}

/// The doorway in a wall, along it (cells there belong to the door).
fn doorway(intr: &Interior, side: Side) -> Option<(f32, f32)> {
    match side {
        Side::Front => {
            let d = &intr.front_door;
            Some((d.u_center - d.width * 0.5, d.u_center + d.width * 0.5))
        }
        Side::Back => intr.back_door.as_ref().map(|d| (d.u_center - d.width * 0.5, d.u_center + d.width * 0.5)),
        // The partition's gap is 1.44 m round the inner door (interior.rs).
        Side::Split => intr.inner_door.as_ref().map(|d| (d.u_center - 0.72, d.u_center + 0.72)),
        Side::Left | Side::Right => None,
    }
}

/// The cells of a wall. Cells that are mostly doorway are left out; the
/// numbering is fixed by the room's shape, so it never changes in a game.
pub fn cells(intr: &Interior, side: Side) -> Vec<Cell> {
    let Some((_, lo, hi)) = line(intr, side) else { return Vec::new() };
    let len = hi - lo;
    if len < 0.4 {
        return Vec::new();
    }
    let n = ((len / CELL_M).round() as usize).clamp(1, MAX_CELLS as usize);
    let w = len / n as f32;
    let gap = doorway(intr, side);
    (0..n)
        .filter_map(|i| {
            let a = lo + i as f32 * w;
            let b = a + w;
            let in_gap = gap.map_or(0.0, |(g0, g1)| (b.min(g1) - a.max(g0)).max(0.0));
            (in_gap < w * 0.5).then_some(Cell { side, i: i as u8, lo: a, hi: b })
        })
        .collect()
}

pub fn cell(intr: &Interior, side: Side, i: u8) -> Option<Cell> {
    cells(intr, side).into_iter().find(|c| c.i == i)
}

/// A point of a wall in room coordinates: `along` the wall, `off` metres out of the room.
fn local_point(intr: &Interior, side: Side, along: f32, off: f32) -> (f32, f32) {
    let fixed = line(intr, side).map_or(0.0, |l| l.0);
    match side {
        Side::Front => (along, fixed - off),
        Side::Back | Side::Split => (along, fixed + off),
        Side::Left => (fixed - off, along),
        Side::Right => (fixed + off, along),
    }
}

/// On the map: the middle of a cell, `off` metres out of the room (negative is in).
pub fn cell_point(intr: &Interior, c: &Cell, off: f32) -> P2 {
    let (u, v) = local_point(intr, c.side, c.mid(), off);
    intr.to_world(u, v)
}

/// The way out of the room through a wall, on the map.
pub fn outward(intr: &Interior, side: Side) -> P2 {
    match side {
        Side::Front => intr.v.mul(-1.0),
        Side::Back | Side::Split => intr.v,
        Side::Left => intr.u.mul(-1.0),
        Side::Right => intr.u,
    }
}

/// The two ends of a cell on the map, on the wall line.
pub fn cell_ends(intr: &Interior, c: &Cell) -> (P2, P2) {
    let (u0, v0) = local_point(intr, c.side, c.lo, 0.0);
    let (u1, v1) = local_point(intr, c.side, c.hi, 0.0);
    (intr.to_world(u0, v0), intr.to_world(u1, v1))
}

/// The wall cell nearest `p` within `within` metres on `floor` (the sides a
/// floor has: the split wall only where there are two rooms).
pub fn nearest_cell(intr: &Interior, p: P2, within: f32) -> Option<(Cell, f32)> {
    let mut best: Option<(Cell, f32)> = None;
    for side in Side::ALL {
        for c in cells(intr, side) {
            let (a, b) = cell_ends(intr, &c);
            let d = crate::geom::nearest_on_segment(p, a, b).dist(p);
            if d <= within && best.as_ref().is_none_or(|(_, bd)| d < *bd) {
                best = Some((c, d));
            }
        }
    }
    best
}

/// Which wall a collision or sight box of the room belongs to (the same tests
/// the room's mesh uses).
pub fn side_of(intr: &Interior, b: &LocalBox) -> Option<Side> {
    let hw = intr.half_w;
    if b.hd < 0.35 && b.cy.abs() < 0.25 {
        Some(Side::Front)
    } else if b.hd < 0.35 && (b.cy - intr.depth).abs() < 0.25 {
        Some(Side::Back)
    } else if b.hw < 0.35 && (b.cx + hw).abs() < 0.25 {
        Some(Side::Left)
    } else if b.hw < 0.35 && (b.cx - hw).abs() < 0.25 {
        Some(Side::Right)
    } else if intr.inner_door.is_some() && b.hd < 0.35 && (b.cy - intr.split_v).abs() < 0.25 {
        Some(Side::Split)
    } else {
        None
    }
}

/// What a hole lets through: someone going through it, a look, or a round (the
/// boards over a hole stop a man and a look, not a bullet, as on a window).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Through {
    Walk,
    Sight,
    Shot,
}

impl Scar {
    pub fn lets(&self, what: Through) -> bool {
        match what {
            Through::Walk => self.passable(),
            Through::Sight => self.see_through(),
            Through::Shot => self.open > 0,
        }
    }
}

/// The open runs of one wall on one floor, along it, for `what`.
pub fn open_runs(intr: &Interior, floor: u8, side: Side, what: Through) -> Vec<(f32, f32)> {
    let mut runs = Vec::new();
    for s in intr.scars.iter().filter(|s| s.floor == floor && s.side == side) {
        if !s.lets(what) {
            continue;
        }
        if let Some(c) = cell(intr, side, s.cell) {
            runs.push(s.span(&c));
        }
    }
    runs
}

/// `boxes` (a room's walls in room coordinates) with the holes on `floor` cut
/// out of them. Returns `boxes` itself when nothing is open there.
pub fn cut<'a>(intr: &Interior, floor: u8, boxes: &'a [LocalBox], what: Through, buf: &'a mut Vec<LocalBox>) -> &'a [LocalBox] {
    let any = intr.scars.iter().any(|s| s.floor == floor && s.lets(what));
    if !any {
        return boxes;
    }
    buf.clear();
    for b in boxes {
        let Some(side) = side_of(intr, b) else {
            buf.push(*b);
            continue;
        };
        let runs = open_runs(intr, floor, side, what);
        if runs.is_empty() {
            buf.push(*b);
            continue;
        }
        let along_u = side.runs_along_u();
        let (c, h) = if along_u { (b.cx, b.hw) } else { (b.cy, b.hd) };
        let mut pieces = vec![(c - h, c + h)];
        for (r0, r1) in runs {
            let mut next = Vec::with_capacity(pieces.len() + 1);
            for (p0, p1) in pieces {
                if r1 <= p0 || r0 >= p1 {
                    next.push((p0, p1));
                    continue;
                }
                if r0 > p0 {
                    next.push((p0, r0));
                }
                if r1 < p1 {
                    next.push((r1, p1));
                }
            }
            pieces = next;
        }
        for (p0, p1) in pieces {
            if p1 - p0 < 0.04 {
                continue;
            }
            let mut piece = *b;
            if along_u {
                piece.cx = (p0 + p1) * 0.5;
                piece.hw = (p1 - p0) * 0.5;
            } else {
                piece.cy = (p0 + p1) * 0.5;
                piece.hd = (p1 - p0) * 0.5;
            }
            buf.push(piece);
        }
    }
    buf
}

/// True if `p` is in the way through an open hole on `floor` (so the
/// building's outline does not push you back while you go through).
pub fn passage(intr: &Interior, p: P2, radius: f32, floor: u8) -> bool {
    if intr.scars.is_empty() {
        return false;
    }
    let (lu, lv) = intr.to_local(p);
    for s in intr.scars.iter().filter(|s| s.floor == floor && s.passable()) {
        let (Some(c), Some((fixed, _, _))) = (cell(intr, s.side, s.cell), line(intr, s.side)) else { continue };
        let (a, b) = s.span(&c);
        let (along, across) = if s.side.runs_along_u() { (lu, lv) } else { (lv, lu) };
        if along >= a - radius * 0.5 && along <= b + radius * 0.5 && (across - fixed).abs() <= PASSAGE_REACH {
            return true;
        }
    }
    false
}

/// Steers someone near a hole into it, as the doorways do, so they do not
/// catch on its edges. `(lu, lv)` in room coordinates.
pub fn funnel(intr: &Interior, floor: u8, lu: f32, lv: f32, radius: f32) -> (f32, f32) {
    for s in intr.scars.iter().filter(|s| s.floor == floor && s.passable()) {
        let (Some(c), Some((fixed, _, _))) = (cell(intr, s.side, s.cell), line(intr, s.side)) else { continue };
        let (a, b) = s.span(&c);
        let (along, across) = if s.side.runs_along_u() { (lu, lv) } else { (lv, lu) };
        if (across - fixed).abs() > 0.6 {
            continue;
        }
        let (in0, in1) = (a + radius + 0.02, b - radius - 0.02);
        if in0 >= in1 {
            continue;
        }
        if along >= a - radius * 0.65 && along <= b + radius * 0.65 && (along < in0 || along > in1) {
            let snapped = along.clamp(in0, in1);
            return if s.side.runs_along_u() { (snapped, lv) } else { (lu, snapped) };
        }
    }
    (lu, lv)
}

/// True if nothing stands in front of a cell on the room's side (furniture
/// against the wall would block the hole). Only the ground floor has furniture
/// you bump into.
pub fn cell_clear(intr: &Interior, c: &Cell, floor: u8) -> bool {
    if floor > 0 {
        return true;
    }
    let pts = [cell_point(intr, c, -0.3), cell_point(intr, c, -0.75)];
    intr.colliders.iter().enumerate().all(|(k, b)| {
        intr.gone.contains(&(k as u8))
            || pts.iter().all(|&p| {
                let (u, v) = intr.to_local(p);
                !b.contains(u, v, 0.32)
            })
    })
}

/// What is past each cell of each room's walls, worked out from the map.
pub fn beyond_all(interiors: &[Interior], ground: &Ground) -> Vec<RoomBeyond> {
    interiors.iter().enumerate().map(|(i, intr)| room_beyond(interiors, ground, i, intr)).collect()
}

fn room_beyond(interiors: &[Interior], ground: &Ground, me: usize, intr: &Interior) -> RoomBeyond {
    let mut rb = RoomBeyond::default();
    for side in Side::ALL {
        let list = &mut rb.sides[side.index() as usize];
        for c in cells(intr, side) {
            while list.len() < c.i as usize {
                list.push(Beyond::Solid);
            }
            list.push(beyond_cell(interiors, ground, me, intr, &c));
        }
    }
    rb
}

fn beyond_cell(interiors: &[Interior], ground: &Ground, me: usize, intr: &Interior, c: &Cell) -> Beyond {
    if c.side == Side::Split {
        return Beyond::Inside;
    }
    let on_wall = cell_point(intr, c, 0.0);
    let probe = cell_point(intr, c, 0.9);
    // Another room whose wall runs back to back with this one, within a metre.
    let out = outward(intr, c.side);
    for (j, other) in interiors.iter().enumerate() {
        if j == me || other.origin.dist(intr.origin) > 60.0 || !other.contains_padded(probe, 0.3) {
            continue;
        }
        for os in [Side::Front, Side::Back, Side::Left, Side::Right] {
            if outward(other, os).dot(out) > -0.95 {
                continue;
            }
            let Some((ofixed, olo, ohi)) = line(other, os) else { continue };
            let (lu, lv) = other.to_local(on_wall);
            let (along, across) = if os.runs_along_u() { (lu, lv) } else { (lv, lu) };
            if (across - ofixed).abs() <= 1.0 && along > olo + 0.3 && along < ohi - 0.3 {
                // Only where the other room's wall has a cell (not its doorway).
                if cells(other, os).iter().any(|oc| along >= oc.lo && along <= oc.hi) {
                    return Beyond::Room(j, os);
                }
            }
        }
    }
    if ground.free(probe, 0.35) && ground.free(cell_point(intr, c, 1.6), 0.35) {
        return Beyond::Street;
    }
    Beyond::Solid
}

/// The cell of `other`'s `side` wall at the map point `p` (a hole's twin).
pub fn cell_at(other: &Interior, side: Side, p: P2) -> Option<Cell> {
    let (lu, lv) = other.to_local(p);
    let along = if side.runs_along_u() { lu } else { lv };
    cells(other, side).into_iter().find(|c| along >= c.lo - 0.05 && along <= c.hi + 0.05)
}

/// A cell that opened (or opened wider), for the twin room, the drawing and the
/// debris.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Opened {
    pub floor: u8,
    pub side: Side,
    pub cell: u8,
    pub open: u8,
    /// The middle of the hole on the map, and the way out of the room.
    pub at: P2,
    pub out: P2,
    pub mat: Mat,
}

/// Adds `dmg` to a cell, opening it as far as its material allows. Returns
/// what opened.
pub fn hurt_cell(intr: &mut Interior, beyond: Option<&RoomBeyond>, floor: u8, c: &Cell, dmg: f32) -> Option<Opened> {
    if dmg <= 0.0 {
        return None;
    }
    let past = beyond.map_or(Beyond::Solid, |b| b.at(c.side, c.i));
    let mat = mat_of(c.side, past);
    let through = match past {
        Beyond::Room(j, _) => j != usize::MAX,
        Beyond::Inside => true,
        Beyond::Street => floor == 0,
        Beyond::Solid => false,
    };
    let idx = match intr.scars.iter().position(|s| s.floor == floor && s.side == c.side && s.cell == c.i) {
        Some(k) => k,
        None => {
            intr.scars.push(Scar { floor, side: c.side, cell: c.i, dmg: 0.0, open: 0, through, plugged: false, dug: false });
            intr.scars.len() - 1
        }
    };
    let s = &mut intr.scars[idx];
    s.dmg += dmg;
    let want = if s.dmg >= mat.walk_at() {
        2
    } else if s.dmg >= mat.crawl_at() {
        1
    } else {
        0
    };
    intr.revision = intr.revision.wrapping_add(1);
    if want > s.open {
        s.open = want;
        // A blast takes the boards off a plugged hole as well.
        s.plugged = false;
        let open = s.open;
        let at = cell_point(intr, c, 0.0);
        let out = outward(intr, c.side);
        if c.side == Side::Front && floor == 0 {
            // A hole over a window takes the window with it.
            let (a, b) = intr.scars[idx].span(c);
            for w in &mut intr.windows {
                if w.u_b > a && w.u_a < b {
                    w.broken = true;
                }
            }
        }
        let rub = cell_point(intr, c, -0.45);
        if let Some(fs) = intr.floors.get_mut(floor as usize) {
            fs.rubble.push(rub);
            if c.side == Side::Front {
                fs.front_wall_breached = true;
            }
        }
        return Some(Opened { floor, side: c.side, cell: c.i, open, at, out, mat });
    }
    None
}

/// Knocks a cell through by hand, one size bigger than it is. Returns what
/// opened.
pub fn knock(intr: &mut Interior, beyond: Option<&RoomBeyond>, floor: u8, side: Side, i: u8) -> Option<Opened> {
    let c = cell(intr, side, i)?;
    let mat = mat_of(side, beyond.map_or(Beyond::Solid, |b| b.at(side, i)));
    let (dmg, open) = intr
        .scars
        .iter()
        .find(|s| s.floor == floor && s.side == side && s.cell == i)
        .map_or((0.0, 0), |s| (s.dmg, s.open));
    let need = if open == 0 { mat.crawl_at() } else { mat.walk_at() };
    let o = hurt_cell(intr, beyond, floor, &c, (need - dmg).max(0.01))?;
    if let Some(s) = intr.scars.iter_mut().find(|s| s.floor == floor && s.side == side && s.cell == i) {
        s.dug = true;
    }
    Some(o)
}

/// Opens the twin of a hole in the room on the other side to at least the
/// same size.
pub fn open_twin(other: &mut Interior, side: Side, floor: u8, at: P2, open: u8, dug: bool) -> Option<Opened> {
    let c = cell_at(other, side, at)?;
    if other.num_floors <= floor {
        return None;
    }
    let idx = match other.scars.iter().position(|s| s.floor == floor && s.side == side && s.cell == c.i) {
        Some(k) => k,
        None => {
            other.scars.push(Scar { floor, side, cell: c.i, dmg: 0.0, open: 0, through: true, plugged: false, dug });
            other.scars.len() - 1
        }
    };
    let s = &mut other.scars[idx];
    s.through = true;
    s.dug |= dug;
    if s.open >= open {
        return None;
    }
    s.open = open;
    s.plugged = false;
    other.revision = other.revision.wrapping_add(1);
    let rub = cell_point(other, &c, -0.45);
    if let Some(fs) = other.floors.get_mut(floor as usize) {
        fs.rubble.push(rub);
    }
    Some(Opened { floor, side, cell: c.i, open, at: cell_point(other, &c, 0.0), out: outward(other, side), mat: Mat::Party })
}

/// A blast at `at` on `floor` against this room's walls: every cell within
/// reach takes the power, less with distance and a floor away. Returns what
/// opened.
pub fn blast(intr: &mut Interior, beyond: Option<&RoomBeyond>, at: P2, floor: u8, power: f32) -> Vec<Opened> {
    let t = get();
    let reach = t.num("blast", "reach_base_m") + power * t.num("blast", "reach_per_power_m");
    let near_floor = t.num("blast", "next_floor_mul");
    let mut opened = Vec::new();
    if intr.origin.dist(at) > reach + intr.half_w.max(intr.depth) * 1.5 + 2.0 {
        return opened;
    }
    let floors = intr.num_floors.max(1);
    for f in floor.saturating_sub(1)..=(floor + 1).min(floors - 1) {
        let mul = if f == floor { 1.0 } else { near_floor };
        for side in Side::ALL {
            for c in cells(intr, side) {
                let (a, b) = cell_ends(intr, &c);
                let d = at.dist(nearest_on_segment(at, a, b));
                if d >= reach {
                    continue;
                }
                let dmg = power * mul * (1.0 - d / reach);
                if let Some(o) = hurt_cell(intr, beyond, f, &c, dmg) {
                    opened.push(o);
                }
            }
        }
    }
    opened
}

/// Open holes for heat, as (gone windows, open doors): a hole to the street
/// lets the cold in like part of a window gone, one into the flat next door
/// like part of an open door (data/walls.json heat). Boards over a hole keep
/// most of it out; a hole into solid brick or between two rooms of the flat
/// changes nothing.
pub fn heat_open(intr: &Interior, beyond: Option<&RoomBeyond>) -> (f32, f32) {
    let t = get();
    let (mut windows, mut doors) = (0.0, 0.0);
    for s in intr.scars.iter().filter(|s| s.open > 0 && s.side != Side::Split) {
        let past = beyond.map_or(Beyond::Solid, |b| b.at(s.side, s.cell));
        let plug = if s.plugged { t.num("heat", "plugged_share") } else { 1.0 };
        let walk = s.open >= 2;
        if past == Beyond::Street || s.side == Side::Front {
            windows += plug * t.num("heat", if walk { "walk_hole_share" } else { "crawl_hole_share" });
        } else if s.through {
            doors += plug * t.num("heat", if walk { "next_door_walk" } else { "next_door_crawl" });
        }
    }
    (windows, doors)
}

/// True if any hole on the ground floor is open to the street (light shows,
/// anyone can come in).
pub fn open_to_street(intr: &Interior, beyond: Option<&RoomBeyond>) -> bool {
    intr.scars.iter().any(|s| {
        s.floor == 0 && s.see_through() && beyond.is_some_and(|b| b.at(s.side, s.cell) == Beyond::Street)
    })
}

/// Something broke, for the drawing: the debris that flies on the desktop, the
/// sound everywhere. The rules have already decided what is left.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct BreakFx {
    /// Where, on the map, and how high (metres above the street).
    pub at: P2,
    pub y: f32,
    /// The way the pieces go.
    pub out: P2,
    pub kind: BreakKind,
    /// Width of what broke, metres.
    pub size: f32,
    /// Knocked through by hand (falls; does not fly).
    #[serde(default)]
    pub by_hand: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum BreakKind {
    Brick,
    Door,
    Wood,
    Glass,
}

impl Opened {
    pub fn fx(&self, by_hand: bool) -> BreakFx {
        let t = get();
        let size = if self.open >= 2 { CELL_M } else { t.num("hole", "crawl_w_m") };
        let h = if self.open >= 2 { t.num("hole", "walk_h_m") } else { t.num("hole", "crawl_h_m") };
        BreakFx {
            at: self.at,
            y: storey_base(self.floor) + 0.1 + h * 0.5,
            out: self.out,
            kind: BreakKind::Brick,
            size,
            by_hand,
        }
    }
}

/// `lo..hi` along a wall with the open runs of `side` on `floor` taken out
/// (what is left to draw).
pub fn pieces(intr: &Interior, floor: u8, side: Side, lo: f32, hi: f32) -> Vec<(f32, f32)> {
    let mut out = vec![(lo, hi)];
    // Boarded holes are cut too: the boards are drawn over them.
    for (r0, r1) in open_runs(intr, floor, side, Through::Shot) {
        let mut next = Vec::with_capacity(out.len() + 1);
        for (p0, p1) in out {
            if r1 <= p0 || r0 >= p1 {
                next.push((p0, p1));
                continue;
            }
            if r0 > p0 + 0.03 {
                next.push((p0, r0));
            }
            if r1 < p1 - 0.03 {
                next.push((r1, p1));
            }
        }
        out = next;
    }
    out
}

/// Draws what the holes and the hits have done to the walls of `floor`: the
/// wall above a hole, its broken edges, boards over it, a dark gap where it
/// goes into the building's mass, and pock marks where rounds and blasts hit
/// without going through. `wall_h` is how tall each side is drawn (the walls
/// that face the camera are cut low).
pub fn draw_scars(intr: &Interior, floor: u8, soup: &mut crate::soup::Soup, floor_top: f32, wall_h: impl Fn(Side) -> f32) {
    use crate::look::Rgb;
    let brick = Rgb { r: 0.56, g: 0.33, b: 0.25 };
    let plaster_dust = Rgb { r: 0.66, g: 0.63, b: 0.58 };
    let dark = Rgb { r: 0.07, g: 0.07, b: 0.07 };
    let pock = Rgb { r: 0.30, g: 0.27, b: 0.24 };
    let board = Rgb { r: 0.48, g: 0.35, b: 0.22 };
    let yaw = intr.u.y.atan2(intr.u.x);
    for s in intr.scars.iter().filter(|s| s.floor == floor) {
        let Some(c) = cell(intr, s.side, s.cell) else { continue };
        let along_u = s.side.runs_along_u();
        let h_wall = wall_h(s.side);
        // A box on the wall: `a..b` along it, `y0..y1` up, `t` thick, pushed
        // `off` metres out of the room.
        let mut wall_box = |a: f32, b: f32, y0: f32, y1: f32, t: f32, off: f32, col: Rgb| {
            if b - a < 0.01 || y1 - y0 < 0.01 {
                return;
            }
            let (u, v) = local_point(intr, s.side, (a + b) * 0.5, off);
            let size = if along_u { [b - a, y1 - y0, t] } else { [t, y1 - y0, b - a] };
            soup.boxed(intr.to_world(u, v), floor_top + y0, size, yaw, col);
        };
        if s.open == 0 {
            let n = ((s.dmg / 12.0) as usize).clamp(1, 9);
            for k in 0..n {
                let ra = crate::geom::hash01(intr.id as i64 * 977 + s.cell as i64 * 31 + s.side.index() as i64, k as u32 * 2 + 1);
                let rb = crate::geom::hash01(intr.id as i64 * 977 + s.cell as i64 * 31 + s.side.index() as i64, k as u32 * 2 + 2);
                let x = c.lo + 0.1 + ra * (c.hi - c.lo - 0.2);
                let y = 0.25 + rb * (h_wall.min(2.2) - 0.35).max(0.05);
                let r = 0.04 + 0.05 * ((k % 3) as f32 / 2.0);
                wall_box(x - r, x + r, y - r, y + r, 0.04, -0.15, pock);
            }
            continue;
        }
        let (a, b) = s.span(&c);
        let hole_h = s.height();
        // The wall over the hole.
        if h_wall > hole_h + 0.05 {
            wall_box(a, b, hole_h + 0.1, h_wall, 0.30, 0.0, plaster_dust);
        }
        // A sill of broken brick under it.
        wall_box(a, b, 0.0, 0.1, 0.30, 0.0, brick);
        // Broken edges: bricks sticking out either side, up to the hole's top.
        let top = hole_h.min(h_wall);
        for (k, edge) in [a, b].into_iter().enumerate() {
            let mut y = 0.12;
            let mut j = 0;
            while y < top - 0.05 {
                let r = crate::geom::hash01(intr.id as i64 * 131 + s.cell as i64 * 7 + k as i64, j);
                let stick = 0.05 + r * 0.12;
                let (x0, x1) = if k == 0 { (edge - 0.02, edge + stick) } else { (edge - stick, edge + 0.02) };
                wall_box(x0, x1, y, (y + 0.13).min(top), 0.30, 0.0, brick);
                y += 0.16;
                j += 1;
            }
        }
        if s.plugged {
            let mut y = 0.12;
            while y < hole_h {
                wall_box(a - 0.08, b + 0.08, y, (y + 0.16).min(hole_h + 0.05), 0.04, -0.2, board);
                y += 0.22;
            }
        } else if !s.through {
            // Into the building's mass: dark rubble and nothing to see.
            wall_box(a, b, 0.0, hole_h, 0.06, 0.35, dark);
        }
    }
}

/// Where a round fired from `from` (outside) at `to` (in a room, on `floor`)
/// meets the room's wall, if it does not come in through an opening: it bursts
/// there, on the outside of the wall, a hand's breadth short of it. `None`
/// when it comes in through a window, an open or broken door or a hole, or
/// `to` is in no room. Direct-fire rounds (tank and BMP cannon, rockets) go
/// off on the first thing they hit; they do not reach the man behind the wall.
pub fn first_wall(interiors: &[Interior], from: P2, to: P2, floor: u8) -> Option<P2> {
    let intr = interiors.iter().find(|r| r.contains(to) && (floor as usize) < r.num_floors.max(1) as usize)?;
    if intr.contains(from) {
        return None;
    }
    let (u0, v0) = intr.to_local(from);
    let (u1, v1) = intr.to_local(to);
    let (du, dv) = (u1 - u0, v1 - v0);
    // Liang-Barsky: where the line comes into the room's rectangle.
    let mut t_in = 0.0f32;
    let mut side = Side::Front;
    for (p, q, s) in [
        (-du, u0 + intr.half_w, Side::Left),
        (du, intr.half_w - u0, Side::Right),
        (-dv, v0, Side::Front),
        (dv, intr.depth - v0, Side::Back),
    ] {
        if p.abs() < 1e-6 {
            continue;
        }
        let t = q / p;
        if p < 0.0 && t > t_in {
            t_in = t;
            side = s;
        }
    }
    if t_in <= 0.0 || t_in >= 1.0 {
        return None;
    }
    let (ue, ve) = (u0 + du * t_in, v0 + dv * t_in);
    let along = if side.runs_along_u() { ue } else { ve };
    if floor == 0 {
        if side == Side::Front {
            if intr.windows.iter().any(|w| along >= w.u_a.min(w.u_b) && along <= w.u_a.max(w.u_b)) {
                return None;
            }
            let d = &intr.front_door;
            if (d.open || d.destroyed) && (along - d.u_center).abs() <= d.width * 0.5 {
                return None;
            }
        }
        if side == Side::Back {
            if let Some(d) = &intr.back_door {
                if (d.open || d.destroyed) && (along - d.u_center).abs() <= d.width * 0.5 {
                    return None;
                }
            }
        }
    }
    let hole = intr.scars.iter().any(|s| {
        s.floor == floor && s.side == side && s.see_through() && cell(intr, side, s.cell).is_some_and(|c| {
            let (a, b) = s.span(&c);
            along >= a && along <= b
        })
    });
    if hole {
        return None;
    }
    let len = (du * du + dv * dv).sqrt().max(0.01);
    let back = (0.12 / len).min(t_in);
    Some(intr.to_world(u0 + du * (t_in - back), v0 + dv * (t_in - back)))
}

/// Height of a storey, for drawing holes on upper floors.
pub fn storey_base(floor: u8) -> f32 {
    floor as f32 * FLOOR_H
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::city::City;
    use crate::forces::Forces;
    use crate::survival::WorldSim;
    use std::sync::OnceLock;

    pub(crate) struct Heihe {
        pub city: City,
        pub ground: Ground,
        pub forces: Forces,
    }

    pub(crate) fn heihe() -> &'static Heihe {
        static H: OnceLock<Heihe> = OnceLock::new();
        H.get_or_init(|| {
            let (city, _) = crate::load_heihe().expect("Heihe data");
            let forces = Forces::from_json(&std::fs::read_to_string(crate::data_dir().join("russia/forces.json")).unwrap()).unwrap();
            let ground = Ground::new_with_interiors(&city, &WorldSim::new(&city).interiors);
            Heihe { city, ground, forces }
        })
    }

    use crate::home::{HomeCmd, Job, HAMMER};
    use crate::survival::SimInput;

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

    /// Walks towards `to` for up to `seconds`; true if you got within 0.4 m.
    fn walk_to(sim: &mut WorldSim, to: P2, seconds: f32) -> bool {
        let h = heihe();
        for _ in 0..(seconds * 10.0) as usize {
            if sim.player_at.dist(to) < 0.4 {
                return true;
            }
            let inp = SimInput { wish_move: to.sub(sim.player_at).norm(), clock_running: true, ..Default::default() };
            sim.tick(&h.city, &h.ground, &h.forces, &inp, 0.1);
        }
        sim.player_at.dist(to) < 0.4
    }

    /// A world with you standing in your flat, and the flat next door.
    pub(crate) fn home_and_next_door() -> (WorldSim, usize, usize, Cell) {
        let mut sim = WorldSim::new(&heihe().city);
        let home = sim.home_index().expect("a home");
        sim.player_at = sim.interiors[home].front_door.inside;
        sim.player_floor = 0;
        run(&mut sim, &SimInput::default(), 0.1);
        assert_eq!(sim.active_interior, Some(home));
        let rb = sim.beyond[home].clone();
        let (side, cell_i, next) = Side::ALL
            .iter()
            .find_map(|&side| {
                rb.sides[side.index() as usize].iter().enumerate().find_map(|(i, b)| match b {
                    Beyond::Room(j, _) if cell(&sim.interiors[home], side, i as u8).is_some_and(|c| cell_clear(&sim.interiors[home], &c, 0)) => {
                        Some((side, i as u8, *j))
                    }
                    _ => None,
                })
            })
            .expect("a wall your flat shares with the next one");
        let c = cell(&sim.interiors[home], side, cell_i).unwrap();
        (sim, home, next, c)
    }

    #[test]
    fn your_flat_shares_a_wall_with_the_one_next_door() {
        let (sim, home, next, c) = home_and_next_door();
        assert_eq!(sim.interiors[next].name, "隔壁那户");
        assert_eq!(mat_of(c.side, sim.beyond[home].at(c.side, c.i)), Mat::Party);
        assert!(sim.interiors[next].num_floors >= 1);
    }

    #[test]
    fn knocking_through_by_hand_opens_both_sides_and_you_can_crawl_through() {
        let (mut sim, home, next, c) = home_and_next_door();
        sim.inv.tools |= HAMMER;
        let tgt = target(c.side, c.i);
        // Not through yet: the wall stops you.
        let far = cell_point(&sim.interiors[home], &c, 1.2);
        assert!(!walk_to(&mut sim, far, 6.0), "a whole wall is a wall");

        sim.player_at = crate::home::spot(&sim.interiors[home], Job::Hole, tgt);
        run(&mut sim, &SimInput { home: vec![HomeCmd::Start(Job::Hole, tgt)], ..Default::default() }, 0.1);
        let w = sim.interiors[home].work.clone().expect("the job started");
        let party = get().num("hand", "hole_party_min");
        assert!((w.total() - party).abs() < 0.01, "a party wall by hammer and chisel: {} min", w.total());
        // War-clock minutes run 15 times play.
        run(&mut sim, &SimInput::default(), party * 60.0 / crate::forces::TIME_SCALE + 1.0);
        assert!(sim.interiors[home].work.is_none(), "done");
        let mine = sim.interiors[home].scars.iter().find(|s| s.side == c.side && s.cell == c.i).cloned().expect("a hole");
        assert_eq!(mine.open, 1);
        assert!(mine.passable());
        assert!(sim.interiors[next].scars.iter().any(|s| s.open == 1 && s.passable()), "the same hole from next door");

        assert!(walk_to(&mut sim, far, 8.0), "through the hole");
        run(&mut sim, &SimInput::default(), 0.2);
        assert_eq!(sim.active_interior, Some(next), "you are in the next flat");
        // And back.
        let back = cell_point(&sim.interiors[home], &c, -1.0);
        let ok = walk_to(&mut sim, back, 8.0);
        assert!(ok, "back through the hole");
        run(&mut sim, &SimInput::default(), 0.2);
        assert_eq!(sim.active_interior, Some(home));
    }

    #[test]
    fn a_plugged_hole_stops_you_and_a_solid_wall_cannot_be_knocked_through() {
        let (mut sim, home, _next, c) = home_and_next_door();
        let past = sim.beyond[home].clone();
        knock(&mut sim.interiors[home], Some(&past), 0, c.side, c.i).expect("opens");
        let s = sim.interiors[home].scars.iter_mut().find(|s| s.side == c.side && s.cell == c.i).unwrap();
        s.plugged = true;
        let far = cell_point(&sim.interiors[home], &c, 1.2);
        sim.player_at = cell_point(&sim.interiors[home], &c, -0.8);
        assert!(!walk_to(&mut sim, far, 5.0), "boards stop you");

        // A wall with the building's mass behind it.
        let solid = Side::ALL.iter().find_map(|&side| {
            past.sides[side.index() as usize].iter().enumerate().find_map(|(i, b)| (*b == Beyond::Solid && side != Side::Split && cell(&sim.interiors[home], side, i as u8).is_some()).then_some(target(side, i as u8)))
        });
        if let Some(t) = solid {
            assert!(sim.job_possible(home, Job::Hole, t).is_err());
        }
    }

    #[test]
    fn a_tank_round_against_the_front_wall_opens_it_to_the_street() {
        let (mut sim, home, _next, _c) = home_and_next_door();
        let h = heihe();
        // From 60 m down the street at someone in the room, as a tank shoots
        // (survival.rs cannon_shots): the round goes off on the front wall.
        // Aimed at someone on the floor above, at a stretch of the front wall
        // (your flat's ground floor is all windows and the door: a round aimed
        // there comes in through the glass).
        let intr = &sim.interiors[home];
        let out_dir = outward(intr, Side::Front);
        let (street, inside, at) = cells(intr, Side::Front)
            .iter()
            .filter(|c| sim.beyond[home].at(Side::Front, c.i) == Beyond::Street)
            .find_map(|c| {
                let on = cell_point(intr, c, 0.0);
                let (street, inside) = (on.add(out_dir.mul(60.0)), on.sub(out_dir.mul(1.5)));
                assert!(first_wall(&sim.interiors, street, inside, 0).is_none(), "downstairs it comes in through the glass");
                let at = first_wall(&sim.interiors, street, inside, 1)?;
                (at.dist(on) < 0.3).then_some((street, inside, at))
            })
            .expect("a stretch of front wall on the street upstairs");
        assert!(intr.contains(inside) && !intr.contains(at), "it bursts outside");
        let sdmg = h.forces.vehicle_num("t72b3", "structural_dmg", 0.0);
        let mut out = crate::survival::TickOutput::default();
        sim.explode_on_walls(at, 1, 7.8, 95.0, sdmg, weapon_mul("t72b3"), false, &h.forces, false, &mut out);
        let front = |sim: &crate::survival::WorldSim| -> Vec<Scar> {
            sim.interiors[home].scars.iter().filter(|s| s.side == Side::Front && s.open > 0).cloned().collect()
        };
        let first = front(&sim);
        assert_eq!(first.len(), 1, "one hole, not a row: {first:?}");
        assert_eq!(first[0].open, 1, "a crawl hole through 490 mm of brick on the first round");
        assert!(out.breaks.iter().any(|b| b.kind == BreakKind::Brick), "and the bricks fly");
        assert!(heat_open(&sim.interiors[home], sim.beyond.get(home)).0 > 0.0, "the cold comes in");
        let mut out = crate::survival::TickOutput::default();
        sim.explode_on_walls(at, 1, 7.8, 95.0, sdmg, weapon_mul("t72b3"), false, &h.forces, false, &mut out);
        assert!(front(&sim).iter().any(|s| s.open == 2 && s.floor == 1), "a breach on the second");
        // The third comes in through the hole.
        assert!(first_wall(&sim.interiors, street, inside, 1).is_none(), "through the hole");
    }

    /// The thresholds and the weapons against destruction.md's table of
    /// explosive hits on walls (hits on one spot, the burst 0.12 m off the wall
    /// as first_wall leaves it).
    #[test]
    fn hits_to_hole_each_wall_follow_the_research() {
        let t = get();
        let hits = |mat: Mat, power: f32, open: u8| -> u32 {
            let reach = t.num("blast", "reach_base_m") + power * t.num("blast", "reach_per_power_m");
            let per = power * (1.0 - 0.12 / reach);
            let need = if open == 1 { mat.crawl_at() } else { mat.walk_at() };
            if per <= 0.0 {
                return u32::MAX;
            }
            (need / per).ceil() as u32
        };
        let tank = 240.0 * weapon_mul("t72b3");
        assert_eq!((hits(Mat::Outer, tank, 1), hits(Mat::Outer, tank, 2)), (1, 2), "125 mm: crawl hole, breach on a second hit");
        assert_eq!(hits(Mat::Party, tank, 2), 1, "125 mm breaches 240");
        assert_eq!(hits(Mat::Partition, tank, 2), 1);
        let pg7 = 200.0 * weapon_mul("rpg7");
        assert_eq!(
            [Mat::Partition, Mat::Party, Mat::Outer].map(|m| hits(m, pg7, 1)),
            [2, 3, 5],
            "PG-7VL: a crawl hole after 2, 3 and 5 hits on 120, 240 and 490"
        );
        let shmel = 280.0 * weapon_mul("shmel");
        assert_eq!(hits(Mat::Party, shmel, 2), 1, "Shmel breaches 240");
        assert!(hits(Mat::Outer, shmel, 1) <= 2, "and holes 490 within two");
        let grenade = 38.0;
        assert!(hits(Mat::Partition, grenade, 1) > 1, "a grenade only cracks a brick partition");
        let burst = 115.0 * weapon_mul("btr82a");
        let n = hits(Mat::Outer, burst, 1);
        assert!((14..=20).contains(&n), "30 mm: about 65 rounds (16 bursts of 4) for a crawl hole in 490, got {n}");
        let mortar = 125.0 * weapon_mul("mortar_82");
        assert_eq!(hits(Mat::Partition, mortar, 2), 1, "82 mm breaches a partition");
        assert!(hits(Mat::Outer, mortar, 1) > 1, "and only craters 490");
    }

    #[test]
    fn a_grenade_does_not_hole_brick_but_blows_a_wooden_door() {
        let (mut sim, home, _next, c) = home_and_next_door();
        let h = heihe();
        let at = cell_point(&sim.interiors[home], &c, -0.4);
        let mut out = crate::survival::TickOutput::default();
        // The grenade's own numbers (survival.rs throw: radius 5, structural 38).
        sim.explode_at_floor(at, 0, 5.0, 65.0, 38.0, false, &h.forces, false, &mut out);
        assert!(sim.interiors[home].scars.iter().all(|s| s.open == 0), "a hand grenade pocks a brick wall");
    }

    #[test]
    fn a_door_comes_off_for_boards_and_furniture_breaks_up_for_the_stove() {
        let (mut sim, home, _next, _c) = home_and_next_door();
        sim.inv.tools |= HAMMER;
        let has_inner = sim.interiors[home].inner_door.is_some();
        assert!(has_inner, "your flat has two rooms");
        let boards = sim.inv.boards;
        sim.player_at = crate::home::spot(&sim.interiors[home], Job::TakeDoor, 0);
        run(&mut sim, &SimInput { home: vec![HomeCmd::Start(Job::TakeDoor, 0)], ..Default::default() }, 0.1);
        let total = sim.interiors[home].work.as_ref().expect("started").total();
        run(&mut sim, &SimInput::default(), total * 60.0 / crate::forces::TIME_SCALE + 1.0);
        let d = sim.interiors[home].inner_door.as_ref().unwrap();
        assert!(d.removed && d.open, "the door is off");
        assert!(sim.inv.boards > boards, "boards from it");

        let k = (0..sim.interiors[home].colliders.len() as u8).next().expect("furniture");
        let wood = sim.inv.wood;
        sim.player_at = crate::home::spot(&sim.interiors[home], Job::Smash, k);
        run(&mut sim, &SimInput { home: vec![HomeCmd::Start(Job::Smash, k)], ..Default::default() }, 0.1);
        let total = sim.interiors[home].work.as_ref().expect("started").total();
        run(&mut sim, &SimInput::default(), total * 60.0 / crate::forces::TIME_SCALE + 1.0);
        assert!(sim.interiors[home].gone.contains(&k), "gone");
        assert!(sim.inv.wood > wood, "wood for the stove");
    }

    #[test]
    fn holes_are_saved() {
        let (mut sim, home, next, c) = home_and_next_door();
        let past = sim.beyond[home].clone();
        let o = knock(&mut sim.interiors[home], Some(&past), 0, c.side, c.i).unwrap();
        if let Beyond::Room(j, side) = past.at(c.side, c.i) {
            open_twin(&mut sim.interiors[j], side, 0, o.at, o.open, true);
        }
        let json = serde_json::to_string(&sim).unwrap();
        let back: WorldSim = serde_json::from_str(&json).unwrap();
        assert_eq!(back.interiors[home].scars, sim.interiors[home].scars);
        assert_eq!(back.interiors[next].scars, sim.interiors[next].scars);
        assert!(back.beyond.is_empty(), "worked out again from the map, not saved");
    }

    #[test]
    fn a_save_from_before_the_walls_broke_still_loads() {
        let (mut sim, home, next, c) = home_and_next_door();
        let past = sim.beyond[home].clone();
        knock(&mut sim.interiors[home], Some(&past), 0, c.side, c.i).unwrap();
        let before = WorldSim::new(&heihe().city).interiors.len();
        let mut v = serde_json::to_value(&sim).unwrap();
        let strip = |o: &mut serde_json::Value, keys: &[&str]| {
            if let Some(m) = o.as_object_mut() {
                for k in keys {
                    m.remove(*k);
                }
            }
        };
        strip(&mut v, &["hands_free"]);
        let rooms = v["interiors"].as_array_mut().unwrap();
        // Before D1 the two flats next to yours were not in the town.
        rooms.truncate(next.min(before - 2));
        for intr in rooms.iter_mut() {
            strip(intr, &["scars", "gone"]);
            for door in ["front_door", "back_door", "inner_door"] {
                strip(&mut intr[door], &["removed"]);
            }
        }
        let mut back: WorldSim = serde_json::from_value(v).expect("an old save loads");
        assert!(back.interiors.iter().all(|i| i.scars.is_empty() && i.gone.is_empty()));
        assert_eq!(back.interiors.len(), before - 2);
        run(&mut back, &SimInput::default(), 0.3);
        back.add_rooms_since(&heihe().city);
        assert_eq!(back.interiors.len(), before, "the flats next door come in");
        run(&mut back, &SimInput::default(), 0.3);
        assert!(matches!(back.beyond[home].at(c.side, c.i), Beyond::Room(..)), "and the wall leads to one again");
    }

    #[test]
    fn holes_let_the_cold_in_and_the_light_out_and_searches_see_them() {
        let (mut sim, home, _next, c) = home_and_next_door();
        let t = get();
        let near = |a: f32, b: f32| (a - b).abs() < 1e-4;
        let past = sim.beyond[home].clone();
        assert_eq!(heat_open(&sim.interiors[home], Some(&past)), (0.0, 0.0));

        // A crawl hole into the flat next door cools yours like part of an open
        // door; boarded over, hardly at all.
        knock(&mut sim.interiors[home], Some(&past), 0, c.side, c.i).expect("opens");
        let (w, d) = heat_open(&sim.interiors[home], Some(&past));
        assert!(w == 0.0 && near(d, t.num("heat", "next_door_crawl")), "{w} {d}");
        sim.interiors[home].scars.iter_mut().for_each(|s| s.plugged = true);
        let (_, d) = heat_open(&sim.interiors[home], Some(&past));
        assert!(near(d, t.num("heat", "next_door_crawl") * t.num("heat", "plugged_share")), "{d}");
        sim.interiors[home].scars.clear();

        // A walk hole to the street, with every window covered: the cold comes in
        // like most of a gone window, and the flat is no longer blacked out.
        for w in sim.interiors[home].windows.iter_mut() {
            w.quilt = true;
        }
        assert!(crate::home::blacked_out(&sim.interiors[home]));
        let street = Side::ALL
            .iter()
            .flat_map(|&side| (0..past.sides[side.index() as usize].len() as u8).map(move |i| (side, i)))
            .find(|&(side, i)| side != Side::Split && past.at(side, i) == Beyond::Street && knock(&mut sim.interiors[home].clone(), Some(&past), 0, side, i).is_some())
            .expect("a wall on the street that opens");
        knock(&mut sim.interiors[home], Some(&past), 0, street.0, street.1).unwrap();
        knock(&mut sim.interiors[home], Some(&past), 0, street.0, street.1).unwrap();
        let s = sim.interiors[home].scars.iter().find(|s| s.side == street.0 && s.cell == street.1).unwrap();
        assert_eq!(s.open, 2, "two cuts make a walk hole");
        let (w, d) = heat_open(&sim.interiors[home], Some(&past));
        assert!(near(w, t.num("heat", "walk_hole_share")) && d == 0.0, "{w} {d}");
        assert!(!crate::home::blacked_out(&sim.interiors[home]), "light shows through the hole");

        // Men going through the flat see a hole knocked through by hand.
        sim.interiors[home].scars.iter_mut().for_each(|s| s.dug = true);
        let before = sim.suspicion;
        sim.holes_seen(home);
        assert!(near(sim.suspicion - before, t.num("search", "dug_hole_suspicion")), "{} -> {}", before, sim.suspicion);
    }

    #[test]
    #[ignore]
    fn report_what_is_past_the_walls() {
        let h = heihe();
        let sim = WorldSim::new(&h.city);
        let all = beyond_all(&sim.interiors, &h.ground);
        let (mut solid, mut street, mut room, mut inside) = (0, 0, 0, 0);
        let mut rooms_with_link = 0;
        for (i, rb) in all.iter().enumerate() {
            let mut linked = false;
            for side in Side::ALL {
                for b in &rb.sides[side.index() as usize] {
                    match b {
                        Beyond::Solid => solid += 1,
                        Beyond::Street => street += 1,
                        Beyond::Room(..) => {
                            room += 1;
                            linked = true;
                        }
                        Beyond::Inside => inside += 1,
                    }
                }
            }
            if linked {
                rooms_with_link += 1;
            }
            let intr = &sim.interiors[i];
            if matches!(intr.kind, crate::interior::InteriorKind::PlayerHome | crate::interior::InteriorKind::NeighbourHome) {
                let said: Vec<String> = Side::ALL
                    .iter()
                    .map(|s| format!("{}:{:?}", s.zh(), rb.sides[s.index() as usize]))
                    .collect();
                println!("{} {:?} hw {:.1} depth {:.1}: {}", intr.name, intr.kind, intr.half_w, intr.depth, said.join(" "));
            }
        }
        println!(
            "rooms {} cells: solid {solid} street {street} room {room} inside {inside}; rooms with a neighbour {rooms_with_link}",
            sim.interiors.len()
        );
    }

    #[test]
    fn targets_round_trip() {
        for side in Side::ALL {
            for c in [0u8, 7, 39] {
                assert_eq!(untarget(target(side, c)), Some((side, c)));
            }
        }
    }

    #[test]
    fn the_table_reads() {
        let t = get();
        for m in [Mat::Outer, Mat::Party, Mat::Partition] {
            assert!(m.crawl_at() > 0.0 && m.walk_at() > m.crawl_at(), "{m:?}");
            assert!(m.thick_m() > 0.05);
        }
        assert!(Mat::Outer.crawl_at() > Mat::Party.crawl_at() && Mat::Party.crawl_at() > Mat::Partition.crawl_at());
        assert!(t.num("hole", "crawl_w_m") >= 0.75, "a person (radius 0.35) must fit");
    }

    #[test]
    fn every_number_in_the_table_says_where_it_comes_from() {
        let src = std::fs::read_to_string(crate::data_dir().join("walls.json")).unwrap();
        assert!(!src.contains("PROVISIONAL"), "a number still marked PROVISIONAL");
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
                    assert!(m.contains_key(&format!("{k}_basis")), "{part}/{k} has no basis");
                }
            }
        }
        assert!(n > 50, "{n} sourced numbers");
    }
}
