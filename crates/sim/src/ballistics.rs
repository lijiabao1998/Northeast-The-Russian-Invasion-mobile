//! Rounds in flight: how fast each kind goes and slows, what it has left after a
//! distance or a partition, how far a shooter's rounds stray, and whether a line
//! through the air meets a man.
//!
//! The numbers are data/ballistics.json, each with where it comes from; the
//! research is docs/research/armour-ballistics.md. The world's side of it (who
//! fires, what happens where a round ends) is survival.rs's `rounds` part.

use std::sync::OnceLock;

use crate::arsenal::{AtWeapon, PrimaryWeapon};
use crate::geom::P2;
use crate::interior::FLOOR_H;
use crate::shot::Spot;

pub struct Table {
    root: serde_json::Value,
}

static TABLE: OnceLock<Table> = OnceLock::new();

pub fn get() -> &'static Table {
    TABLE.get_or_init(|| {
        let path = crate::data_dir().join("ballistics.json");
        let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        Table::from_json(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    })
}

impl Table {
    pub fn from_json(source: &str) -> Result<Table, String> {
        serde_json::from_str(source).map(|root| Table { root }).map_err(|e| e.to_string())
    }

    /// A number that must be there.
    pub fn num(&self, part: &str, key: &str) -> f32 {
        self.root
            .get(part)
            .and_then(|p| p.get(key))
            .and_then(|v| v.as_f64())
            .unwrap_or_else(|| panic!("ballistics.json has no number {part}/{key}")) as f32
    }
}

/// What is flying.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Load {
    /// 5.8 × 42 mm, from the QBZ-191 and the QBU-191.
    R58,
    /// 5.45 × 39 mm: the AK-74M, and the soldiers' rifles.
    R545,
    /// 7.62 × 54 mm R: the PKM and the vehicles' machine guns.
    R762,
    /// 12 gauge buckshot.
    Buck,
    Rpg7,
    Pf98,
    Hj12,
    Shmel,
}

impl Load {
    pub const ALL: [Load; 8] = [Load::R58, Load::R545, Load::R762, Load::Buck, Load::Rpg7, Load::Pf98, Load::Hj12, Load::Shmel];

    pub fn key(self) -> &'static str {
        match self {
            Load::R58 => "r58",
            Load::R545 => "r545",
            Load::R762 => "r762",
            Load::Buck => "buck",
            Load::Rpg7 => "rpg7",
            Load::Pf98 => "pf98",
            Load::Hj12 => "hj12",
            Load::Shmel => "shmel",
        }
    }

    pub fn of(w: PrimaryWeapon) -> Load {
        match w {
            PrimaryWeapon::Qbz191 | PrimaryWeapon::Qbu191 => Load::R58,
            PrimaryWeapon::Ak74m => Load::R545,
            PrimaryWeapon::Pkm => Load::R762,
            PrimaryWeapon::Saiga12 | PrimaryWeapon::EwJammer => Load::Buck,
        }
    }

    pub fn of_at(w: AtWeapon) -> Load {
        match w {
            AtWeapon::Rpg7 => Load::Rpg7,
            AtWeapon::Pf98 => Load::Pf98,
            AtWeapon::Hj12 => Load::Hj12,
            AtWeapon::RpoShmel => Load::Shmel,
        }
    }

    pub fn at_weapon(self) -> Option<AtWeapon> {
        match self {
            Load::Rpg7 => Some(AtWeapon::Rpg7),
            Load::Pf98 => Some(AtWeapon::Pf98),
            Load::Hj12 => Some(AtWeapon::Hj12),
            Load::Shmel => Some(AtWeapon::RpoShmel),
            _ => None,
        }
    }

    /// It bursts on the first thing it meets.
    pub fn bursts(self) -> bool {
        self.at_weapon().is_some()
    }

    fn num(self, key: &str) -> f32 {
        get().num("round", &format!("{}_{key}", self.key()))
    }

    /// Speed after `gone` metres. A bullet slows by the same share every metre; a
    /// rocket's motor takes it from its launch speed to its top speed.
    pub fn speed(self, gone: f32) -> f32 {
        if self.bursts() {
            let (v0, v1, over) = (self.num("v0_mps"), self.num("top_mps"), self.num("boost_m"));
            v0 + (v1 - v0) * (gone / over.max(0.1)).clamp(0.0, 1.0)
        } else {
            self.num("v0_mps") * (-self.num("slow_per_m") * gone).exp()
        }
    }

    /// How far it is after another `dt` seconds.
    pub fn fly(self, gone: f32, dt: f32) -> f32 {
        if self.bursts() {
            let n = 4;
            let mut s = gone;
            for _ in 0..n {
                s += self.speed(s) * dt / n as f32;
            }
            s
        } else {
            // ds/dt = v0 e^(-ks), solved.
            let (v, k) = (self.speed(gone), self.num("slow_per_m").max(1.0e-6));
            gone + (1.0 + k * v * dt).ln() / k
        }
    }

    /// Seconds to a distance from the muzzle.
    pub fn time_to(self, dist: f32) -> f32 {
        if self.bursts() {
            let (mut s, mut t) = (0.0, 0.0);
            while s < dist {
                let step = (dist - s).min(2.0);
                t += step / self.speed(s + step * 0.5).max(1.0);
                s += step;
            }
            t
        } else {
            let (v, k) = (self.num("v0_mps"), self.num("slow_per_m").max(1.0e-6));
            ((k * dist).exp() - 1.0) / (k * v)
        }
    }

    /// The share of its muzzle energy it has left at a distance.
    pub fn energy(self, dist: f32) -> f32 {
        if self.bursts() {
            1.0
        } else {
            (self.speed(dist) / self.num("v0_mps")).powi(2)
        }
    }

    /// How far below the line of sight it is at a distance, metres, for a gun
    /// zeroed at `zero_m` (above it nearer than that). Centimetres at the
    /// distances of a street.
    pub fn drop(self, dist: f32) -> f32 {
        if self.bursts() {
            return 0.0;
        }
        let zero = get().num("gun", "zero_m");
        let fall = |d: f32| 0.5 * 9.81 * self.time_to(d).powi(2);
        fall(dist) - fall(zero) * dist / zero
    }

    /// The chance one round goes on through a 120 mm brick partition.
    pub fn through_partition(self) -> f32 {
        if self.bursts() { 0.0 } else { self.num("partition_p") }
    }

    /// What one round takes off a wall, in wall points (crate::walls).
    pub fn wall_points(self) -> f32 {
        if self.bursts() { 0.0 } else { self.num("wall_points") }
    }
}

/// What ended a round's line.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum End {
    /// Out of the distance the game follows it.
    Air,
    Ground,
    Wall { room: u32, side: crate::walls::Side, floor: u8, along: f32 },
    /// A barricaded door, or boards a rocket met.
    Door { room: u32, side: crate::walls::Side },
    /// A building with no rooms here, a floor, a ceiling.
    Mass,
}

/// Whose it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum By {
    /// A player: 0 the host.
    Seat(u8),
    Militia(u32),
    /// Theirs. What their fire does is decided when they shoot (forces.json's
    /// hit table); the round is what you see of it.
    Enemy,
    /// The PLA's vehicles, the same way.
    Pla,
}

/// A round on its way. Its line was worked out when it was fired: what it meets
/// in the way of walls is known, who steps into it is not.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Round {
    pub id: u32,
    pub load: Load,
    pub by: By,
    pub from: Spot,
    pub to: Spot,
    pub len: f32,
    pub gone: f32,
    pub end: End,
    /// What a body takes from it at the muzzle.
    pub harm: f32,
    /// Past this many metres it has been through a partition and has this share left.
    #[serde(default)]
    pub weak: Option<(f32, f32)>,
    /// Anyone in its way is hit. False for a round that is only seen.
    pub live: bool,
    /// Top attack: the vehicle it homes on, and how high it climbs.
    #[serde(default)]
    pub homing: Option<(u32, f32)>,
}

impl Round {
    /// Where it is after `s` metres.
    pub fn at(&self, s: f32) -> Spot {
        let t = (s / self.len.max(0.01)).clamp(0.0, 1.0);
        let mut p = self.from.lerp(self.to, t);
        if let Some((_, up)) = self.homing {
            p.h += 4.0 * up * t * (1.0 - t);
        } else {
            p.h -= self.load.drop(s);
        }
        p
    }

    /// What it would do to a body at `s` metres.
    pub fn harm_at(&self, s: f32) -> f32 {
        let left = self.weak.filter(|(past, _)| s >= *past).map_or(1.0, |(_, left)| left);
        self.harm * self.load.energy(s) * left
    }
}

/// Where a round meets a man.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Head,
    Chest,
    Limb,
}

impl Place {
    pub fn harm_mul(self) -> f32 {
        get().num("body", match self {
            Place::Head => "head_mul",
            Place::Chest => "chest_mul",
            Place::Limb => "limb_mul",
        })
    }
}

/// How a man stands: what of him a round can meet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stance {
    Up,
    /// Behind something that stops bullets, firing over it.
    Covered,
}

/// Where the top of what shields a covered man is, metres.
const COVER_TOP: f32 = 0.9;
const MAN_TOP: f32 = 1.75;

/// The height to aim at.
pub fn aim_height(stance: Stance) -> f32 {
    match stance {
        Stance::Up => 1.15,
        Stance::Covered => 1.25,
    }
}

/// Whether the piece of a line from `a` to `b` meets a man, how far along it
/// (0 to 1), and where on him. `wide` adds to his width (a spread of shot).
pub fn meets_man(a: Spot, b: Spot, at: P2, floor: u8, stance: Stance, wide: f32) -> Option<(f32, Place)> {
    let d = b.at.sub(a.at);
    let l2 = d.x * d.x + d.y * d.y;
    if l2 < 1.0e-6 {
        return None;
    }
    let v = at.sub(a.at);
    let t = (v.x * d.x + v.y * d.y) / l2;
    if !(0.0..=1.0).contains(&t) {
        return None;
    }
    let p = a.lerp(b, t);
    let off = p.at.dist(at);
    let up = p.h - floor as f32 * FLOOR_H;
    if up > MAN_TOP + wide * 0.5 || up < -wide * 0.5 || (stance == Stance::Covered && up < COVER_TOP) {
        return None;
    }
    let (half, place) = if up >= 1.5 {
        (0.10, Place::Head)
    } else if up >= 0.85 {
        (0.23, Place::Chest)
    } else {
        (0.17, Place::Limb)
    };
    (off <= half + wide).then_some((t, place))
}

/// How many of a load of buckshot find a man at a distance, as a share of it.
pub fn pellets_on_man(dist: f32) -> f32 {
    let t = get();
    // Nearly all of the pattern is within two standard deviations of its middle.
    let r = (2.0 * t.num("gun", "buck_spread_mrad") * 0.001 * dist).max(0.05);
    let pattern = std::f32::consts::PI * r * r;
    (t.num("body", "area_m2") / pattern).min(1.0)
}

/// A trained shooter's spread for a weapon, in radians: `sway` is 0 settled and 1
/// walking; a burst and being shot at come in between. `rested`: the gun lies on a
/// sill or on cover.
pub fn spread(w: PrimaryWeapon, sway: f32, rested: bool) -> f32 {
    let t = get();
    let key = gun_key(w);
    let steady = t.num("gun", &format!("{key}_{}_mrad", if rested { "rest" } else { "stand" }));
    let walk = t.num("gun", &format!("{key}_walk_mrad"));
    (steady + (walk - steady) * sway) * 0.001
}

/// What a shot adds to the sway.
pub fn kick(w: PrimaryWeapon) -> f32 {
    get().num("gun", &format!("{}_kick", gun_key(w)))
}

fn gun_key(w: PrimaryWeapon) -> &'static str {
    match w {
        PrimaryWeapon::Qbz191 => "qbz191",
        PrimaryWeapon::Ak74m => "ak74m",
        PrimaryWeapon::Qbu191 => "qbu191",
        PrimaryWeapon::Pkm => "pkm",
        PrimaryWeapon::Saiga12 | PrimaryWeapon::EwJammer => "saiga12",
    }
}

/// Two rolls in 0..1 as a pair of offsets with a spread of 1 (Box-Muller).
pub fn scatter(a: f32, b: f32) -> (f32, f32) {
    let r = (-2.0 * a.clamp(1.0e-5, 1.0).ln()).sqrt();
    let th = b * std::f32::consts::TAU;
    (r * th.cos(), r * th.sin())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounds_slow_down_and_the_time_to_a_place_agrees_with_the_flight() {
        for load in Load::ALL {
            let mut s = 0.0;
            let mut t = 0.0;
            let mut last = f32::MAX;
            while s < 80.0 {
                let next = load.fly(s, 0.002);
                assert!(next > s);
                s = next;
                t += 0.002;
                if !load.bursts() {
                    assert!(load.speed(s) < last);
                    last = load.speed(s);
                }
            }
            let worked = load.time_to(s);
            assert!((worked - t).abs() < 0.02 * t + 0.003, "{load:?}: {worked} against {t}");
        }
        // Rifles cross a street before anyone can move; a rocket can be seen coming.
        assert!(Load::R58.time_to(80.0) < 0.12);
        assert!(Load::Rpg7.time_to(80.0) > 0.25);
    }

    #[test]
    fn drop_is_centimetres_at_street_distances() {
        for load in [Load::R58, Load::R545, Load::R762] {
            assert!(load.drop(get().num("gun", "zero_m")).abs() < 0.001);
            for d in [20.0, 50.0, 120.0] {
                assert!(load.drop(d).abs() < 0.06, "{load:?} at {d}: {}", load.drop(d));
            }
            assert!(load.energy(100.0) < 0.95 && load.energy(100.0) > 0.6);
        }
    }

    #[test]
    fn a_line_meets_a_man_where_it_passes_him() {
        let man = P2::new(30.0, 0.0);
        let from = Spot::new(P2::new(0.0, 0.0), 1.35);
        let hit = |to: Spot, st| meets_man(from, to, man, 0, st, 0.0);
        let over = |h: f32| Spot::new(P2::new(60.0, 0.0), 1.35 + (h - 1.35) * 2.0);
        assert_eq!(hit(over(1.1), Stance::Up).unwrap().1, Place::Chest);
        assert_eq!(hit(over(1.62), Stance::Up).unwrap().1, Place::Head);
        assert_eq!(hit(over(0.4), Stance::Up).unwrap().1, Place::Limb);
        assert!(hit(over(0.4), Stance::Covered).is_none(), "behind the sandbags");
        assert!(hit(over(2.1), Stance::Up).is_none());
        // 0.4 m to one side at his distance.
        assert!(hit(Spot::new(P2::new(60.0, 0.8), 1.2), Stance::Up).is_none());
        // He is on the floor above.
        assert!(meets_man(from, over(1.1), man, 1, Stance::Up, 0.0).is_none());
    }

    #[test]
    fn a_burst_strays_further_than_a_settled_shot_and_a_rest_steadies_it() {
        for w in PrimaryWeapon::ALL.into_iter().filter(|w| w.uses_ammo()) {
            let (rest, stand, walk) = (spread(w, 0.0, true), spread(w, 0.0, false), spread(w, 1.0, false));
            assert!(rest < stand && stand < walk, "{w:?}");
            // Held on the trigger the sway comes to rest where the shots' kicks and
            // the settling between them balance.
            let left = (-w.cooldown() / get().num("gun", "settle_s")).exp();
            let burst = kick(w) * left / (1.0 - left);
            assert!((0.1..0.8).contains(&burst), "{w:?}: a burst sways {burst}");
        }
        assert!(pellets_on_man(10.0) > 0.99 && pellets_on_man(38.0) < 0.75);
    }

    #[test]
    fn every_number_says_where_it_comes_from() {
        let src = std::fs::read_to_string(crate::data_dir().join("ballistics.json")).unwrap();
        crate::armour::check_sourced(&get().root, &src, 40);
    }
}
