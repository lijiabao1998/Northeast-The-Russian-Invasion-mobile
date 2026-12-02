//! The occupation after the first night: the sweep, the order sheet and curfew,
//! being searched, being taken, the watchlist. The numbers live in
//! data/occupation.json, each with its source (`src`) and whether the source
//! gives it (`reported`), it was worked out (`derived`) or it was chosen for play
//! (`play`). The research is docs/research/occupation.md.

use crate::geom::hash01;
use serde_json::Value;
use std::sync::OnceLock;

#[derive(Clone, Debug)]
pub struct Occupation {
    root: Value,
}

static OCCUPATION: OnceLock<Occupation> = OnceLock::new();

pub fn get() -> &'static Occupation {
    OCCUPATION.get_or_init(|| {
        let path = crate::data_dir().join("occupation.json");
        let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        Occupation::from_json(&text).unwrap_or_else(|e| panic!("{e}"))
    })
}

impl Occupation {
    pub fn from_json(source: &str) -> Result<Occupation, String> {
        let root: Value = serde_json::from_str(source).map_err(|e| format!("occupation.json: {e}"))?;
        for part in [
            "sweep",
            "order",
            "inspection",
            "detention",
            "suspicion",
            "visits",
            "clean",
            "phone",
            "body_check",
            "checkpoints",
            "filtration",
            "waves",
        ] {
            if root.get(part).is_none() {
                return Err(format!("occupation.json has no {part}"));
            }
        }
        Ok(Occupation { root })
    }

    pub fn num(&self, part: &str, key: &str) -> f32 {
        self.root
            .pointer(&format!("/{part}/{key}"))
            .and_then(|v| v.as_f64())
            .unwrap_or_else(|| panic!("occupation.json has no {part}/{key}")) as f32
    }

    pub fn text(&self, part: &str, key: &str) -> &str {
        self.root
            .pointer(&format!("/{part}/{key}"))
            .and_then(|v| v.as_str())
            .unwrap_or_else(|| panic!("occupation.json has no text {part}/{key}"))
    }

    /// Item `i` of a list of texts.
    pub fn text_at(&self, part: &str, key: &str, i: usize) -> &str {
        self.root
            .pointer(&format!("/{part}/{key}/{i}"))
            .and_then(|v| v.as_str())
            .unwrap_or_else(|| panic!("occupation.json has no text {part}/{key}/{i}"))
    }

    /// A list of number pairs, such as the checkpoints' positions.
    pub fn pairs(&self, part: &str, key: &str) -> Vec<(f32, f32)> {
        self.root
            .pointer(&format!("/{part}/{key}"))
            .and_then(|v| v.as_array())
            .unwrap_or_else(|| panic!("occupation.json has no list {part}/{key}"))
            .iter()
            .map(|p| {
                let a = p.as_array().expect("pair");
                (a[0].as_f64().unwrap_or(0.0) as f32, a[1].as_f64().unwrap_or(0.0) as f32)
            })
            .collect()
    }

    /// A number drawn evenly between `<key>_from` and `<key>_to`.
    pub fn between(&self, part: &str, key: &str, roll: f32) -> f32 {
        let lo = self.num(part, &format!("{key}_from"));
        let hi = self.num(part, &format!("{key}_to"));
        lo + (hi - lo) * roll.clamp(0.0, 1.0)
    }

    /// Which neighbourhood (for the search waves) a point east-west `x` is in.
    pub fn district_of(&self, x: f32) -> usize {
        let d = self.pairs("waves", "districts");
        d.iter().position(|&(lo, hi)| x >= lo && x < hi).unwrap_or(d.len().saturating_sub(1))
    }

    /// When the sweep reaches building `building` (hours since 17 January 00:00):
    /// a daylight hour on one of the sweep's days, rolled from the run's seed and
    /// the building.
    pub fn sweep_hour(&self, seed: u64, building: i64) -> f32 {
        let first = self.num("sweep", "first_day");
        let last = self.num("sweep", "last_day");
        let from = self.num("sweep", "hour_from");
        let to = self.num("sweep", "hour_to");
        let s = (seed as i64) ^ building.wrapping_mul(0x2545_F491_4F6C_DD1D);
        let days = (last - first + 1.0).max(1.0);
        let day = first + (hash01(s, 0x5EE1) * days).floor().min(days - 1.0);
        day * 24.0 + from + hash01(s, 0x5EE2) * (to - from)
    }

    /// How many days a detention lasts for a roll in [0, 1), or None when the
    /// person is moved away and never comes back.
    pub fn detention_days(&self, roll: f32, within: f32) -> Option<f32> {
        let split = self.root.pointer("/detention/length_split").and_then(|v| v.as_array()).expect("length_split");
        let mut acc = 0.0f32;
        for band in split {
            let b = band.as_array().expect("band");
            let share = b[0].as_f64().unwrap_or(0.0) as f32;
            acc += share;
            if roll < acc {
                let lo = b[1].as_f64().unwrap_or(-1.0) as f32;
                let hi = b[2].as_f64().unwrap_or(-1.0) as f32;
                if lo < 0.0 {
                    return None;
                }
                return Some(lo + (hi - lo) * within);
            }
        }
        None
    }
}

/// Who the player is, as far as the occupation is concerned.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Profile {
    pub male: bool,
    pub age: u8,
}

impl Default for Profile {
    fn default() -> Self {
        // The game's figure: a man in his thirties. Choosing who you are comes later.
        Self { male: true, age: 34 }
    }
}

/// The phone in your pocket, as a search reads it (docs/research/occupation.md
/// 1.2, 1.3): who you have been talking to, and the building's group chat, where
/// neighbours curse the occupiers and say where the soldiers are. The same group
/// is what warns you when a search party is on your street.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Phone {
    /// You own a phone (detention takes it).
    pub has: bool,
    /// It is on you; otherwise it is at home.
    pub carried: bool,
    /// In the building's group chat.
    pub in_group: bool,
    /// Messages from the militia, and the chat of the militia you raised.
    pub militia: f32,
    /// Days of the group's chat on it since it was last wiped.
    pub group_days: f32,
    /// When it was last wiped (hour), if it has been.
    pub wiped_at: Option<f32>,
}

impl Default for Phone {
    fn default() -> Self {
        Self { has: true, carried: true, in_group: true, militia: 0.0, group_days: 1.0, wiped_at: None }
    }
}

/// L3's second part, kept together so that a save from before it reads as the
/// defaults: the phone, the marks a body check reads, the order to register and
/// the slip, the checkpoints, and the search waves.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Occupied {
    pub phone: Phone,
    /// Gun oil on your fingers until this hour (handling or firing a gun).
    pub gun_oil_until: f32,
    /// A rifle's bruise on your shoulder until this hour (firing one).
    pub bruise_until: f32,
    /// The order to register at the commandant's office is up.
    pub registration_ordered: bool,
    pub deadline_passed: bool,
    /// You have been through filtration and carry the slip.
    pub slip: bool,
    /// Hours of the line at the office still ahead of you, once you have joined it.
    pub office_queue_h: Option<f32>,
    pub checkpoints_up: bool,
    pub posts: Vec<Post>,
    /// Per interior: when the search wave reaches it, and the warnings you have had.
    pub wave_at: Vec<Option<f32>>,
    pub wave_warned: Vec<bool>,
    pub wave_group_warned: Vec<bool>,
    /// Per interior: this turn of the wave brings dogs (a reprisal).
    pub wave_dogs: Vec<bool>,
    /// A reprisal wave owed to a neighbourhood, by this hour.
    pub reprisal: Option<(usize, f32)>,
    /// Warnings from the group, and boots on the stairs (counted, so days that
    /// pass at a glance can stop for them).
    pub group_warnings: u32,
    pub boots: u32,
    /// What has happened, for the record and the bots.
    /// Searches you have been through, of any kind.
    pub inspections: u32,
    pub waves: u32,
    pub checkpoint_checks: u32,
    pub filtrations: u32,
}

/// A checkpoint: where it stands, which way the road runs, who mans it.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Post {
    pub at: crate::geom::P2,
    pub yaw: f32,
    pub name: String,
    /// The squad standing at it, by id.
    pub squad: Option<u32>,
    /// Shot up: nobody mans it until this hour.
    pub down_until: f32,
    /// You have just been through it (cleared when you are well away).
    pub passed: bool,
    /// You are close enough for them to call you over and they have seen you;
    /// walking on past without joining the line is noted.
    #[serde(default)]
    pub near: bool,
}

/// Something a search turned up that is not a weapon: what it does to the odds,
/// what it adds to their file, and what it is.
#[derive(Clone, Debug, PartialEq)]
pub struct Finding {
    pub taken_p: f32,
    pub suspicion: f32,
    pub zh: &'static str,
    pub en: &'static str,
}

impl Phone {
    /// Freshly wiped and not yet filled again: having nothing is a flag too.
    pub fn looks_wiped(&self, o: &Occupation) -> bool {
        self.wiped_at.is_some() && self.militia <= 0.0 && self.group_days < o.num("phone", "empty_days")
    }

    /// Delete the chats: the militia's messages and the group's history go; you
    /// stay in the group, so it fills again.
    pub fn wipe(&mut self, hour: f32) {
        self.militia = 0.0;
        self.group_days = 0.0;
        self.wiped_at = Some(hour);
    }

    /// What reading this phone turns up.
    pub fn findings(&self, o: &Occupation) -> Vec<Finding> {
        let mut f = Vec::new();
        if self.militia > 0.0 {
            f.push(Finding {
                taken_p: o.num("phone", "militia_taken_p"),
                suspicion: o.num("phone", "militia_suspicion"),
                zh: "手机里有民兵的消息。",
                en: "The phone has the militia's messages on it.",
            });
        }
        let full = (self.group_days / o.num("phone", "group_full_days")).clamp(0.0, 1.0);
        if full > 0.0 {
            f.push(Finding {
                taken_p: o.num("phone", "group_taken_p") * full,
                suspicion: o.num("phone", "group_suspicion") * full,
                zh: "楼里的群聊里全是骂他们的话。",
                en: "The building's group chat is full of curses on them.",
            });
        }
        if self.looks_wiped(o) {
            f.push(Finding {
                taken_p: o.num("phone", "empty_taken_p"),
                suspicion: 0.0,
                zh: "手机干净得像是刚删过。",
                en: "The phone is so clean it looks freshly wiped.",
            });
        }
        f
    }
}

/// What a search is looking for: weapons and communication devices
/// (docs/research/occupation.md, 1.1 and 1.2).
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Contraband {
    pub primaries: u8,
    pub ammo: u32,
    pub rpg: u32,
    pub pf98: u32,
    pub hj12: u32,
    pub rpo_shmel: u32,
    pub grenades: u32,
    pub smoke_grenades: u32,
    pub molotov: u32,
    pub friendly_fpv: u32,
    pub radio: bool,
    pub radio_strikes: u32,
}

impl Contraband {
    pub fn is_empty(&self) -> bool {
        *self == Contraband::default()
    }

    /// Something that fires: a gun or an anti-tank weapon.
    pub fn armed(&self) -> bool {
        self.primaries != 0 || self.rpg + self.pf98 + self.hj12 + self.rpo_shmel > 0
    }

    pub fn add(&mut self, o: Contraband) {
        self.primaries |= o.primaries;
        self.ammo += o.ammo;
        self.rpg += o.rpg;
        self.pf98 += o.pf98;
        self.hj12 += o.hj12;
        self.rpo_shmel += o.rpo_shmel;
        self.grenades += o.grenades;
        self.smoke_grenades += o.smoke_grenades;
        self.molotov += o.molotov;
        self.friendly_fpv += o.friendly_fpv;
        self.radio |= o.radio;
        self.radio_strikes += o.radio_strikes;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sweep_falls_on_its_days_by_daylight() {
        let o = get();
        for b in 0..200 {
            let h = o.sweep_hour(7, b);
            let day = (h / 24.0).floor();
            let t = h - day * 24.0;
            assert!(day >= o.num("sweep", "first_day") && day <= o.num("sweep", "last_day"), "{h}");
            assert!(t >= o.num("sweep", "hour_from") && t <= o.num("sweep", "hour_to"), "{h}");
        }
        assert_ne!(o.sweep_hour(7, 3), o.sweep_hour(8, 3));
    }

    #[test]
    fn detention_lengths_follow_the_split() {
        let o = get();
        let n = 1000;
        let mut short = 0;
        let mut never = 0;
        for i in 0..n {
            match o.detention_days((i as f32 + 0.5) / n as f32, 0.5) {
                None => never += 1,
                Some(d) if d < 4.0 => short += 1,
                Some(_) => {}
            }
        }
        assert!((380..420).contains(&short), "{short}");
        assert!((40..60).contains(&never), "{never}");
    }
}
