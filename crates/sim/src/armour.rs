//! Where a round meets a vehicle and whether it goes in.
//!
//! A vehicle is three boxes the size of its model (figure.rs): the running gear,
//! the hull over it, and the turret turned by its own angle. A line through the
//! air meets one of them on a face, some way along it; that gives the plate (its
//! thickness against shot and against a shaped charge, reactive armour) and what
//! is behind it (the driver, the crew and their ammunition, the engine).
//!
//! The thicknesses, the weapons' penetration and what follows a hit are
//! data/armour.json, each number with where it comes from; the research is
//! docs/research/armour-ballistics.md.

use std::sync::OnceLock;

use crate::arsenal::VehicleKind;
use crate::geom::P2;
use crate::shot::Spot;

pub struct Table {
    pub(crate) root: serde_json::Value,
}

static TABLE: OnceLock<Table> = OnceLock::new();

pub fn get() -> &'static Table {
    TABLE.get_or_init(|| {
        let path = crate::data_dir().join("armour.json");
        let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        Table::from_json(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    })
}

impl Table {
    pub fn from_json(source: &str) -> Result<Table, String> {
        serde_json::from_str(source).map(|root| Table { root }).map_err(|e| e.to_string())
    }

    pub fn maybe(&self, part: &str, key: &str) -> Option<f32> {
        self.root.get(part).and_then(|p| p.get(key)).and_then(|v| v.as_f64()).map(|v| v as f32)
    }

    /// A number that must be there.
    pub fn num(&self, part: &str, key: &str) -> f32 {
        self.maybe(part, key).unwrap_or_else(|| panic!("armour.json has no number {part}/{key}"))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Part {
    Hull,
    Turret,
    /// Tracks or wheels.
    Gear,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Face {
    Front,
    Side,
    Rear,
    Roof,
}

impl Face {
    pub fn key(self) -> &'static str {
        match self {
            Face::Front => "front",
            Face::Side => "side",
            Face::Rear => "rear",
            Face::Roof => "roof",
        }
    }
}

/// What is behind a plate.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Bay {
    Driver,
    /// The fighting compartment: the crew, the gun, the ammunition.
    Fight,
    Engine,
}

/// A hit: how far along the line (0 to 1), the plate, and the angle it meets it
/// at (`cos` 1 square on, towards 0 along it).
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Hit {
    pub t: f32,
    pub part: Part,
    pub face: Face,
    pub bay: Bay,
    pub cos: f32,
}

impl Hit {
    /// What comes down on the turret's roof.
    pub fn roof() -> Hit {
        Hit { t: 1.0, part: Part::Turret, face: Face::Roof, bay: Bay::Fight, cos: 0.77 }
    }

    /// The engine deck, from above.
    pub fn deck() -> Hit {
        Hit { t: 1.0, part: Part::Hull, face: Face::Roof, bay: Bay::Engine, cos: 0.77 }
    }

    /// The running gear, from the side.
    pub fn track() -> Hit {
        Hit { t: 1.0, part: Part::Gear, face: Face::Side, bay: Bay::Fight, cos: 1.0 }
    }

    /// Which row of `after` in armour.json a hit that goes in takes.
    pub fn zone(&self) -> &'static str {
        match (self.part, self.face, self.bay) {
            (Part::Turret, Face::Roof, _) => "roof",
            (Part::Turret, ..) => "turret",
            (_, _, Bay::Engine) => "engine",
            (Part::Gear, Face::Side | Face::Roof, _) => "low",
            (_, Face::Front, _) => "front",
            (_, Face::Roof, _) => "roof",
            _ => "side",
        }
    }

    /// The side of the vehicle whose reactive blocks it meets, for counting
    /// those that are gone (`Hurt::blocks`).
    pub fn blocks(&self) -> usize {
        match (self.part, self.face) {
            (Part::Turret, Face::Front) => 0,
            (Part::Turret, Face::Roof) => 1,
            (Part::Turret, _) => 2,
            (_, Face::Front) => 3,
            (_, Face::Roof) => 4,
            _ => 5,
        }
    }

    /// The place in words, as the game says it.
    pub fn zh(&self) -> &'static str {
        match (self.part, self.face) {
            (Part::Gear, _) => "行走部分",
            (Part::Turret, Face::Front) => "炮塔正面",
            (Part::Turret, Face::Side) => "炮塔侧面",
            (Part::Turret, Face::Rear) => "炮塔后部",
            (Part::Turret, Face::Roof) => "炮塔顶部",
            (Part::Hull, Face::Front) => "车体正面",
            (Part::Hull, Face::Side) => if self.bay == Bay::Engine { "侧后动力舱" } else { "车体侧面" },
            (Part::Hull, Face::Rear) => "车尾",
            (Part::Hull, Face::Roof) => if self.bay == Bay::Engine { "发动机盖" } else { "车体顶部" },
        }
    }
}

/// A box in the vehicle's own measure: `x` half its width, `z` its ends (forward
/// is +), `y` its bottom and top over the street, metres.
#[derive(Clone, Copy, Debug)]
pub struct BoxM {
    pub x: f32,
    pub z0: f32,
    pub z1: f32,
    pub y0: f32,
    pub y1: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Shape {
    pub gear: BoxM,
    pub hull: BoxM,
    pub turret: BoxM,
    /// The engine is in front (the BMP-like ones with a rear door, and cars).
    pub engine_front: bool,
    pub wheels: bool,
}

/// Read off the models (tools/models; a test holds them together): a tank's width
/// is over its skirts, its length without the log and the barrels behind.
pub fn shape(kind: VehicleKind) -> Shape {
    use VehicleKind::*;
    let mount = kind.turret_mount_y();
    // Half its width, tail, nose and where the hull's side starts; half the
    // turret's width, its back, its front and how high it stands.
    let ((side, tail, nose, low), (wide, back, front, high)) = match kind {
        T72B3 => ((1.80, -3.50, 3.20, 0.88), (1.25, -1.80, 1.50, 0.66)),
        T90M => ((1.85, -3.50, 3.20, 0.88), (1.36, -1.98, 1.55, 0.74)),
        T80Bvm => ((1.80, -3.50, 3.25, 0.88), (1.30, -1.73, 1.55, 0.66)),
        T62M => ((1.72, -3.35, 3.15, 0.88), (1.15, -1.44, 1.30, 0.66)),
        Tos1A => ((1.74, -3.50, 3.20, 0.88), (1.25, -1.90, 1.80, 1.50)),
        Bmpt => ((1.85, -3.50, 3.20, 0.88), (1.38, -1.22, 1.00, 0.80)),
        Ztz99A => ((1.83, -3.50, 3.45, 0.88), (1.25, -2.45, 1.60, 0.70)),
        Ztz96B => ((1.74, -3.25, 3.15, 0.88), (1.15, -1.84, 1.50, 0.66)),
        Ztq15 => ((1.68, -3.40, 3.38, 0.86), (1.05, -2.05, 1.45, 0.66)),
        Bmp3 => ((1.58, -3.45, 3.00, 0.90), (0.94, -1.14, 1.00, 0.56)),
        Bmd4M => ((1.46, -3.05, 2.70, 0.86), (0.94, -1.14, 1.00, 0.56)),
        Zbd04A => ((1.58, -3.45, 3.10, 0.92), (1.00, -1.36, 1.05, 0.62)),
        Pgz09 => ((1.60, -3.35, 3.00, 0.92), (1.28, -1.41, 1.25, 0.95)),
        Btr82A => ((1.45, -3.75, 3.40, 0.92), (0.60, -0.85, 0.70, 0.56)),
        Zbl08 => ((1.47, -3.95, 3.60, 0.95), (0.90, -1.30, 0.85, 0.60)),
        TigrM => ((1.15, -2.65, 2.75, 0.80), (0.55, -0.50, 0.60, 0.56)),
        Csk181 => ((1.17, -2.72, 2.70, 0.80), (0.55, -0.50, 0.60, 0.56)),
    };
    let wheels = matches!(kind, Btr82A | Zbl08 | TigrM | Csk181);
    // Wheels stand in from the ends; tracks run the whole way.
    let end = if wheels { 0.45 } else { 0.0 };
    Shape {
        gear: BoxM { x: side, z0: tail + end, z1: nose - end, y0: 0.0, y1: low },
        hull: BoxM { x: side - 0.02, z0: tail, z1: nose, y0: low, y1: mount },
        turret: BoxM { x: wide, z0: back, z1: front, y0: mount, y1: mount + high },
        engine_front: matches!(kind, Zbd04A | Pgz09 | Zbl08 | TigrM | Csk181),
        wheels,
    }
}

/// A map vector in the frame of something facing `yaw`: (to its right, ahead).
fn local(v: P2, yaw: f32) -> (f32, f32) {
    let (s, c) = yaw.sin_cos();
    (v.x * s - v.y * c, v.x * c + v.y * s)
}

/// Where the line from `a` to `b` first meets a box facing `yaw` at `at`.
fn meets_box(a: Spot, b: Spot, at: P2, yaw: f32, m: &BoxM) -> Option<(f32, Face, f32, f32)> {
    let (x0, z0) = local(a.at.sub(at), yaw);
    let (x1, z1) = local(b.at.sub(at), yaw);
    let d = [x1 - x0, b.h - a.h, z1 - z0];
    let p = [x0, a.h, z0];
    let lo = [-m.x, m.y0, m.z0];
    let hi = [m.x, m.y1, m.z1];
    let (mut t0, mut t1) = (0.0f32, 1.0f32);
    let mut face = None;
    for i in 0..3 {
        if d[i].abs() < 1.0e-6 {
            if p[i] < lo[i] || p[i] > hi[i] {
                return None;
            }
            continue;
        }
        let (n, f) = if d[i] > 0.0 { (lo[i], hi[i]) } else { (hi[i], lo[i]) };
        let (tn, tf) = ((n - p[i]) / d[i], (f - p[i]) / d[i]);
        if tn > t0 {
            t0 = tn;
            face = Some(i);
        }
        t1 = t1.min(tf);
    }
    if t0 >= t1 {
        return None;
    }
    let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(1.0e-6);
    // From inside the box (point blank): square on.
    let (f, cos) = match face {
        None => (Face::Side, 1.0),
        Some(0) => (Face::Side, d[0].abs() / len),
        Some(1) => (Face::Roof, d[1].abs() / len),
        Some(_) => (if d[2] < 0.0 { Face::Front } else { Face::Rear }, d[2].abs() / len),
    };
    let z = z0 + d[2] * t0;
    Some((t0, f, cos, (z - m.z0) / (m.z1 - m.z0)))
}

/// Where a line meets a vehicle, if it does.
pub fn ray(kind: VehicleKind, at: P2, hull_yaw: f32, turret_yaw: f32, a: Spot, b: Spot) -> Option<Hit> {
    let s = shape(kind);
    let mut best: Option<Hit> = None;
    let mut keep = |h: Hit| {
        if best.is_none_or(|o| h.t < o.t) {
            best = Some(h);
        }
    };
    let bay = |along: f32| {
        // `along` runs from the tail (0) to the nose (1).
        if s.engine_front {
            if along > 0.72 {
                Bay::Engine
            } else if along > 0.52 {
                Bay::Driver
            } else {
                Bay::Fight
            }
        } else if along < 0.33 {
            Bay::Engine
        } else if along > 0.78 {
            Bay::Driver
        } else {
            Bay::Fight
        }
    };
    if let Some((t, face, cos, along)) = meets_box(a, b, at, hull_yaw, &s.hull) {
        keep(Hit { t, part: Part::Hull, face, bay: bay(along), cos });
    }
    if let Some((t, face, cos, along)) = meets_box(a, b, at, hull_yaw, &s.gear) {
        keep(Hit { t, part: Part::Gear, face, bay: bay(along), cos });
    }
    if let Some((t, face, cos, _)) = meets_box(a, b, at, turret_yaw, &s.turret) {
        keep(Hit { t, part: Part::Turret, face, bay: Bay::Fight, cos });
    }
    best
}

/// What comes at the armour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Charge {
    /// What it goes through, mm of armour steel.
    pub mm: f32,
    /// Solid shot (its nose), not a shaped charge's jet.
    pub solid: bool,
    /// A first small charge for the reactive blocks, then the main one.
    pub tandem: bool,
}

/// What the armour does to it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Meets {
    /// It goes in, with this many mm to spare.
    Through(f32),
    /// The plate stops it.
    Plate,
    /// A reactive block went off under it and the plate stopped the rest.
    Blocks,
    /// It broke up on the bar screens.
    Bars,
}

/// A vehicle's number in armour.json (a light one has no `_ce` of its own).
fn veh(kind: VehicleKind, key: &str) -> f32 {
    get()
        .root
        .get("vehicle")
        .and_then(|v| v.get(kind.key()))
        .and_then(|v| v.get(key))
        .and_then(|v| v.as_f64())
        .unwrap_or_else(|| panic!("armour.json has no number vehicle/{}/{key}", kind.key())) as f32
}

/// How many men are in it.
pub fn crew(kind: VehicleKind) -> u8 {
    veh(kind, "crew") as u8
}

/// How likely its ammunition is to go, against a T-72B3's; and for a light
/// vehicle the chance a shaped charge that goes in is the end of it.
pub fn ammo_mul(kind: VehicleKind) -> f32 {
    if kind.is_heavy_armor() { veh(kind, "ammo_mul") } else { 0.0 }
}

pub fn lost_p(kind: VehicleKind) -> f32 {
    if kind.is_heavy_armor() { 0.0 } else { veh(kind, "lost_p") }
}

/// The gunner stands in a hatch behind a shield.
pub fn open_gunner(kind: VehicleKind) -> bool {
    !kind.is_heavy_armor() && veh(kind, "open_gunner") > 0.5
}

/// The plate a hit meets: mm of steel along its line, what a reactive block would
/// add, the share of the zone the blocks cover, and bar screens where they do not.
pub fn plate(kind: VehicleKind, h: &Hit, solid: bool) -> (f32, f32, f32, bool) {
    let t = get();
    let v = |key: &str| veh(kind, key);
    let slope = (1.0 / h.cos.max(0.05)).min(t.num("zone", "slope_cap"));
    if !kind.is_heavy_armor() {
        let mm = match (h.part, h.face) {
            (Part::Turret, Face::Front) => v("turret_front"),
            (Part::Turret, Face::Roof) | (_, Face::Roof) => v("roof"),
            (Part::Turret, _) => v("turret_side"),
            (_, Face::Front) => v("front"),
            (_, Face::Rear) => v("rear"),
            (Part::Gear, Face::Side) => v("side_low"),
            (Part::Hull, Face::Side) => v("side_up"),
        };
        return (mm * slope, 0.0, 0.0, false);
    }
    let bars = v("bars") > 0.5;
    match (h.part, h.face) {
        (Part::Gear, Face::Side) => {
            let wheel = if solid { 0.0 } else { t.num("zone", "wheel_ce_mm") };
            (t.num("zone", "lower_side_mm") * slope + wheel, 0.0, 0.0, false)
        }
        (Part::Gear, Face::Front) => (t.num("zone", "lower_front_mm"), 0.0, 0.0, false),
        (Part::Gear, Face::Rear) | (Part::Hull, Face::Rear) => (v("rear_ce") * slope, 0.0, 0.0, bars),
        (Part::Gear, Face::Roof) | (Part::Hull, Face::Roof) => {
            (v(if h.bay == Bay::Engine { "deck_ce" } else { "roof_ce" }) * slope, 0.0, 0.0, false)
        }
        // The figures against solid shot are with the blocks on.
        (Part::Hull, Face::Front) if solid => (v("hull_front_ke") * slope, 0.0, 0.0, false),
        (Part::Turret, Face::Front) if solid => (v("turret_front_ke") * slope, 0.0, 0.0, false),
        (Part::Hull, Face::Front) => (v("hull_front_ce") * slope, v("hull_front_era"), v("hull_front_share"), false),
        (Part::Turret, Face::Front) => (v("turret_front_ce") * slope, v("turret_front_era"), v("turret_front_share"), false),
        (Part::Hull, Face::Side) => (v("hull_side_ce") * slope, if solid { 0.0 } else { v("hull_side_era") }, v("hull_side_share"), bars),
        (Part::Turret, Face::Roof) => (v("roof_ce") * slope, if solid { 0.0 } else { v("turret_roof_era") }, v("turret_roof_share"), false),
        (Part::Turret, Face::Rear) => (v("turret_side_ce") * slope, 0.0, 0.0, bars),
        (Part::Turret, Face::Side) => (v("turret_side_ce") * slope, if solid { 0.0 } else { v("turret_side_era") }, v("turret_side_share"), false),
    }
}

/// A charge against a plate. `gone`: how many hits that side's blocks have taken.
/// `rolls`: the round's luck, whether it lands on a block, whether on a bar. The
/// second answer is whether blocks went off.
pub fn meets(kind: VehicleKind, h: &Hit, c: Charge, gone: u8, rolls: [f32; 3]) -> (Meets, bool) {
    let t = get();
    let (mm, era, share, bars) = plate(kind, h, c.solid);
    let (lo, hi) = (t.num("zone", "roll_low"), t.num("zone", "roll_high"));
    let goes = c.mm * (lo + (hi - lo) * rolls[0]);
    let share = share * (1.0 - t.num("zone", "era_spent")).powi(gone as i32);
    if era > 0.0 && rolls[1] < share {
        let adds = era * if c.tandem { t.num("zone", "tandem_left") } else { 1.0 };
        let left = goes - mm - adds;
        return (if left > 0.0 { Meets::Through(left) } else { Meets::Blocks }, true);
    }
    if bars && !c.solid && !c.tandem && rolls[2] < t.num("zone", "bars_p") {
        return (Meets::Bars, false);
    }
    (if goes > mm { Meets::Through(goes - mm) } else { Meets::Plate }, false)
}

/// A rocket's charge by its name in armour.json; `None` for one that is blast and
/// heat (the Shmel).
pub fn rocket_charge(key: &str) -> Option<Charge> {
    let t = get();
    let mm = t.num("weapon", &format!("{key}_ce"));
    (mm > 0.0).then(|| Charge { mm, solid: false, tandem: t.num("weapon", &format!("{key}_tandem")) > 0.5 })
}

/// How often a charge goes in there, 0 to 1: what `meets` comes to over all its
/// rolls.
pub fn odds(kind: VehicleKind, h: &Hit, c: Charge, gone: u8) -> f32 {
    let t = get();
    let (mm, era, share, bars) = plate(kind, h, c.solid);
    let (lo, hi) = (t.num("zone", "roll_low"), t.num("zone", "roll_high"));
    let beats = |mm: f32| ((hi - mm / c.mm) / (hi - lo)).clamp(0.0, 1.0);
    let share = if era > 0.0 { share * (1.0 - t.num("zone", "era_spent")).powi(gone as i32) } else { 0.0 };
    let adds = era * if c.tandem { t.num("zone", "tandem_left") } else { 1.0 };
    let past = if bars && !c.solid && !c.tandem { 1.0 - t.num("zone", "bars_p") } else { 1.0 };
    share * beats(mm + adds) + (1.0 - share) * past * beats(mm)
}

/// What is broken in a vehicle that still fights. Saved with it, and sent to the
/// other players' screens.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Hurt {
    /// A track off, a wheel station gone, the engine dead: it stays where it is.
    pub stopped: bool,
    /// It was the running gear and not the engine.
    pub track: bool,
    /// The turret is turned by hand.
    pub drive_out: bool,
    pub gun_out: bool,
    /// Seconds before the crew sees out again.
    pub blind_s: f32,
    /// Seconds a fire has left to burn; at the end the vehicle is lost, or the
    /// fire is out (`doused`).
    pub fire_s: f32,
    pub doused: bool,
    /// Seconds before the crew leaves it; 0: they stay.
    pub bail_s: f32,
    /// They have had the fright that makes a crew leave, and stayed.
    pub steady: bool,
    pub crew_lost: u8,
    /// Seconds before someone is at the wheel again, and at the gun.
    pub driver_s: f32,
    pub gunner_s: f32,
    /// Tyres holed.
    pub tyres: u8,
    /// Hits each side's reactive blocks have taken (`Hit::blocks`).
    pub blocks: [u8; 6],
    /// It is finished, and becomes a wreck at the end of the step.
    pub ended: Option<Ending>,
}

impl Hurt {
    /// What you can see is wrong with it, for the label on the screen.
    pub fn signs(&self, wheels: bool) -> Vec<&'static str> {
        let mut s = Vec::new();
        if self.fire_s > 0.0 {
            s.push("着火");
        }
        if self.bail_s > 0.0 {
            s.push("车组要弃车");
        }
        if self.stopped {
            s.push(match (self.track, wheels) {
                (true, true) => "轮子掉了，动不了",
                (true, false) => "履带断了，动不了",
                _ => "熄火，动不了",
            });
        } else if self.tyres > 0 {
            s.push("轮胎瘪了");
        }
        if self.gun_out {
            s.push("炮坏了");
        } else if self.drive_out {
            s.push("炮塔卡住");
        }
        if self.blind_s > 0.0 {
            s.push("看不见");
        }
        if self.gunner_s > 0.0 && !self.gun_out {
            s.push("炮位没人");
        }
        s
    }
}

/// How a vehicle ended.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Ending {
    /// Knocked out.
    #[default]
    Broken,
    /// Its ammunition went: the turret is off.
    Ammo,
    Burnt,
    /// The crew left it.
    Left,
}

/// Every number in a data file says where it comes from (its `_src`) and what
/// kind of number it is (its `_basis`).
#[cfg(test)]
pub(crate) fn check_sourced(root: &serde_json::Value, text: &str, at_least: usize) {
    assert!(!text.contains("PROVISIONAL"), "a number still marked PROVISIONAL");
    let mut n = 0;
    for (part, v) in root.as_object().unwrap() {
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
    assert!(n >= at_least, "{n} sourced numbers");
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Facing east (yaw 0) at the origin; a shot from `from` at height `h`.
    fn shoot(kind: VehicleKind, turret: f32, from: P2, h: f32, to: P2, th: f32) -> Option<Hit> {
        ray(kind, P2::new(0.0, 0.0), 0.0, turret, Spot::new(from, h), Spot::new(to, th))
    }

    #[test]
    fn a_line_names_the_plate_it_meets() {
        let k = VehicleKind::T72B3;
        let east = P2::new(40.0, 0.0);
        let west = P2::new(-40.0, 0.0);
        let north = P2::new(0.0, 40.0);
        let o = P2::new(0.0, 0.0);
        let h = shoot(k, 0.0, east, 0.9, west, 0.9).unwrap();
        assert_eq!((h.part, h.face, h.bay), (Part::Hull, Face::Front, Bay::Driver));
        assert!(h.cos > 0.99);
        let h = shoot(k, 0.0, west, 0.9, east, 0.9).unwrap();
        assert_eq!((h.part, h.face, h.bay), (Part::Hull, Face::Rear, Bay::Engine));
        let h = shoot(k, 0.0, north, 0.9, P2::new(0.0, -40.0), 0.9).unwrap();
        assert_eq!((h.part, h.face, h.bay), (Part::Hull, Face::Side, Bay::Fight));
        // The tail end of the same side.
        let h = shoot(k, 0.0, P2::new(-2.6, 40.0), 0.9, P2::new(-2.6, -40.0), 0.9).unwrap();
        assert_eq!((h.face, h.bay), (Face::Side, Bay::Engine));
        let h = shoot(k, 0.0, north, 0.3, P2::new(0.0, -40.0), 0.3).unwrap();
        assert_eq!(h.part, Part::Gear);
        // The turret turned north shows its front to the north, its side to the east.
        let up = std::f32::consts::FRAC_PI_2;
        let h = shoot(k, up, north, 1.4, o, 1.4).unwrap();
        assert_eq!((h.part, h.face), (Part::Turret, Face::Front));
        let h = shoot(k, up, east, 1.4, west, 1.4).unwrap();
        assert_eq!((h.part, h.face), (Part::Turret, Face::Side));
        // Over it, and past it.
        assert!(shoot(k, 0.0, north, 2.4, P2::new(0.0, -40.0), 2.4).is_none());
        assert!(shoot(k, 0.0, P2::new(5.0, 40.0), 0.9, P2::new(5.0, -40.0), 0.9).is_none());
        // From a third-floor window, down onto the back deck.
        let h = shoot(k, 0.0, P2::new(-9.0, 0.0), 9.0, P2::new(-2.4, 0.0), 1.12 - 0.3).unwrap();
        assert_eq!((h.part, h.face, h.bay), (Part::Hull, Face::Roof, Bay::Engine));
    }

    const MID: [f32; 3] = [0.5, 0.0, 0.0];
    const BARE: [f32; 3] = [0.5, 0.999, 0.999];

    fn rpg(tandem: bool) -> Charge {
        Charge { mm: if tandem { 800.0 } else { 500.0 }, solid: false, tandem }
    }

    #[test]
    fn a_tank_is_hard_in_front_and_thin_at_the_side_the_tail_and_the_roof() {
        let k = VehicleKind::T72B3;
        let front = Hit { t: 0.5, part: Part::Hull, face: Face::Front, bay: Bay::Driver, cos: 1.0 };
        let side = Hit { t: 0.5, part: Part::Hull, face: Face::Side, bay: Bay::Fight, cos: 1.0 };
        let rear = Hit { t: 0.5, part: Part::Hull, face: Face::Rear, bay: Bay::Engine, cos: 1.0 };
        let through = |h: &Hit, c, r| matches!(meets(k, h, c, 0, r).0, Meets::Through(_));
        assert!(!through(&front, rpg(false), [1.0, 0.0, 0.9]));
        // A block on the side stops a single charge, not a tandem one; bare plate stops neither.
        assert_eq!(meets(k, &side, rpg(false), 0, MID), (Meets::Blocks, true));
        assert!(through(&side, rpg(true), MID));
        assert!(through(&side, rpg(false), BARE));
        assert!(through(&Hit::track(), rpg(false), MID), "past the wheels there are no blocks");
        assert_eq!(meets(k, &rear, rpg(false), 0, [0.5, 0.9, 0.1]).0, Meets::Bars);
        assert!(through(&rear, rpg(false), BARE));
        assert!(through(&Hit::deck(), rpg(false), BARE));
        // The blocks wear out: what was covered is bare after some hits.
        assert_eq!(meets(k, &side, rpg(false), 0, [0.5, 0.6, 0.9]).0, Meets::Blocks);
        assert!(matches!(meets(k, &side, rpg(false), 1, [0.5, 0.6, 0.9]).0, Meets::Through(_)));
    }

    #[test]
    fn rifles_do_not_go_through_any_vehicle_and_rockets_go_through_the_light_ones() {
        let square = |part, face, bay| Hit { t: 0.5, part, face, bay, cos: 1.0 };
        for kind in VehicleKind::ALL {
            assert!(crew(kind) >= 3);
            for (p, f, b) in [
                (Part::Hull, Face::Front, Bay::Driver),
                (Part::Hull, Face::Side, Bay::Fight),
                (Part::Gear, Face::Side, Bay::Fight),
                (Part::Hull, Face::Rear, Bay::Engine),
                (Part::Hull, Face::Roof, Bay::Engine),
                (Part::Turret, Face::Front, Bay::Fight),
                (Part::Turret, Face::Side, Bay::Fight),
                (Part::Turret, Face::Rear, Bay::Fight),
                (Part::Turret, Face::Roof, Bay::Fight),
            ] {
                let h = square(p, f, b);
                let ball = Charge { mm: get().num("weapon", "r762_mm"), solid: true, tandem: false };
                // A shield before an open gunner is not armour.
                if !(open_gunner(kind) && p == Part::Turret) && kind != VehicleKind::Csk181 {
                    assert!(!matches!(meets(kind, &h, ball, 0, [0.5, 0.9, 0.9]).0, Meets::Through(_)), "{kind:?} {h:?}");
                }
                if !kind.is_heavy_armor() {
                    assert!(matches!(meets(kind, &h, rpg(false), 0, BARE).0, Meets::Through(_)), "{kind:?} {h:?}");
                }
            }
        }
        // 30 mm goes through a BTR anywhere and through a tank's side only where it is thin.
        let gun = Charge { mm: get().num("weapon", "btr82a_ke"), solid: true, tandem: false };
        let side = square(Part::Hull, Face::Side, Bay::Fight);
        assert!(matches!(meets(VehicleKind::Btr82A, &side, gun, 0, BARE).0, Meets::Through(_)));
        assert_eq!(meets(VehicleKind::Ztz99A, &side, gun, 0, BARE).0, Meets::Plate);
    }

    #[test]
    fn every_armour_number_says_where_it_comes_from() {
        let src = std::fs::read_to_string(crate::data_dir().join("armour.json")).unwrap();
        check_sourced(&get().root, &src, 90);
        for kind in VehicleKind::ALL {
            let v = &get().root["vehicle"][kind.key()];
            assert!(v["src"].as_str().is_some_and(|s| s.len() > 10), "{kind:?}");
            assert!(["reported", "derived", "play"].contains(&v["basis"].as_str().unwrap_or("")), "{kind:?}");
        }
    }

    /// Where along one axis this much of a shape's surface lies behind.
    fn reach(g: &crate::model::Group, axis: usize, part: f32) -> f32 {
        let mut bits: Vec<(f32, f32)> = g.idx.chunks_exact(3).map(|t| {
            let [a, b, c] = [g.pos[t[0] as usize], g.pos[t[1] as usize], g.pos[t[2] as usize]];
            let (u, v) = ([b[0] - a[0], b[1] - a[1], b[2] - a[2]], [c[0] - a[0], c[1] - a[1], c[2] - a[2]]);
            let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
            ((a[axis] + b[axis] + c[axis]) / 3.0, (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt())
        }).collect();
        bits.sort_by(|a, b| a.0.total_cmp(&b.0));
        let all: f32 = bits.iter().map(|b| b.1).sum();
        let mut sum = 0.0;
        bits.iter().find(|b| { sum += b.1; sum >= all * part }).map_or(0.0, |b| b.0)
    }

    #[test]
    fn the_boxes_are_the_size_of_the_models() {
        for kind in VehicleKind::ALL {
            let s = shape(kind);
            let m = crate::model::Model::load(kind.key()).unwrap();
            let (hull, turret) = (m.group("hull").unwrap(), m.group("turret").unwrap());
            let x = reach(hull, 0, 0.99);
            assert!((x - s.gear.x).abs() < 0.25, "{kind:?}: {x} to a side, {} in the rules", s.gear.x);
            // Behind a tank hang its log and barrels.
            let (tail, nose) = (reach(hull, 2, 0.01), reach(hull, 2, 0.99));
            assert!((tail - s.hull.z0).abs() < 0.42 && (nose - s.hull.z1).abs() < 0.12, "{kind:?}: {tail} to {nose}, {} to {} in the rules", s.hull.z0, s.hull.z1);
            let top = reach(hull, 1, 0.94);
            assert!((top - s.hull.y1).abs() < 0.10, "{kind:?}: {top} high, {} in the rules", s.hull.y1);
            assert!((s.turret.y0 - s.hull.y1).abs() < 0.01 && turret.lo[1].abs() < 0.06, "{kind:?}: the turret sits on the hull");
            let wide = reach(turret, 0, 0.98);
            assert!((wide - s.turret.x).abs() < 0.20, "{kind:?}: a turret {wide} to a side, {} in the rules", s.turret.x);
            let (back, half) = (reach(turret, 2, 0.02), reach(turret, 1, 0.5));
            assert!((back - s.turret.z0).abs() < 0.25, "{kind:?}: a turret from {back}, {} in the rules", s.turret.z0);
            let high = s.turret.y1 - s.turret.y0;
            assert!(high > half + 0.1 && high < turret.hi[1], "{kind:?}: a turret {high} high, half of it under {half}");
        }
    }

    #[test]
    fn the_odds_on_the_label_are_what_the_rolls_come_to() {
        use VehicleKind::*;
        let faces = [
            Hit { t: 0.0, part: Part::Hull, face: Face::Front, bay: Bay::Driver, cos: 0.9 },
            Hit { t: 0.0, part: Part::Hull, face: Face::Side, bay: Bay::Fight, cos: 0.8 },
            Hit { t: 0.0, part: Part::Turret, face: Face::Side, bay: Bay::Fight, cos: 1.0 },
            Hit { t: 0.0, part: Part::Hull, face: Face::Rear, bay: Bay::Engine, cos: 1.0 },
            Hit::roof(),
            Hit::track(),
        ];
        let mut seed = 7u32;
        let mut roll = || {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 8) as f32 / (1u32 << 24) as f32
        };
        for kind in [T72B3, T90M, T62M, Btr82A] {
            for w in ["rpg7", "pf98", "hj12"] {
                let c = rocket_charge(w).unwrap();
                for h in &faces {
                    for gone in [0, 2] {
                        let n = 4000;
                        let went = (0..n).filter(|_| matches!(meets(kind, h, c, gone, [roll(), roll(), roll()]).0, Meets::Through(_))).count();
                        let (seen, said) = (went as f32 / n as f32, odds(kind, h, c, gone));
                        assert!((seen - said).abs() < 0.04, "{kind:?} {w} {h:?} {gone}: {seen} against {said}");
                    }
                }
            }
        }
        assert!(rocket_charge("shmel").is_none());
    }
}
