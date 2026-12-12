//! D2. A flat is one fire compartment per floor of an Interior. The city's
//! clock runs at 15x. Use whole play seconds, including when days go by at
//! a glance, and light the next rooms only after every room has had its turn.
//! Times and game choices: docs/rust-d2-receipt.md.
use crate::forces::TIME_SCALE;
use crate::geom::hash01;
use crate::interior::{Interior, InteriorKind};
use crate::survival::WorldSim;
use crate::walls::{self, Beyond};

#[cfg(test)]
mod tests;

const MIN: u16 = (60.0 / TIME_SCALE) as u16;
const GLASS: u16 = 5 * MIN;
const FULL: u16 = 6 * MIN;
const SMOKE: u16 = 8 * MIN;
const UP: u16 = 12 * MIN;
const OUT: u16 = 30 * MIN;

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Fire {
    #[default]
    Clear,
    Lit(u16),
    Burnt,
}

impl Fire {
    pub fn is_clear(&self) -> bool {
        *self == Self::Clear
    }
    pub fn burning(self) -> bool {
        matches!(self, Self::Lit(_))
    }
    pub fn full(self) -> bool {
        matches!(self, Self::Lit(t) if t >= FULL)
    }
    pub fn small(self) -> bool {
        self.burning() && !self.full()
    }
    pub fn charred(self) -> bool {
        self == Self::Burnt || self.full()
    }
}

impl Interior {
    pub fn burning(&self) -> bool {
        self.floors.iter().any(|f| f.fire.burning())
    }

    /// Is the flight *up to* this landing still there?
    pub fn stairs_to(&self, floor: u8) -> bool {
        floor > 0
            && floor < self.num_floors
            && self.is_slab_intact(floor, self.stairwell_world())
            && self.is_slab_intact(floor - 1, self.stairwell_world())
    }

    /// Drop just the stair bay, leaving the rest of the building in place.
    /// A lost landing cuts the flights that touch it. Three missing panels
    /// upstairs (four on the ground) bring down the column of landings.
    pub fn collapse_stairs(&mut self) -> u32 {
        if self.num_floors < 2
            || !self.floors.iter().enumerate().any(|(i, f)| {
                f.slabs.iter().flatten().filter(|s| !s.intact).count() >= if i == 0 { 4 } else { 3 }
            })
        {
            return 0;
        }
        let Some((row, col)) = self.slab_cell_at(self.stairwell_world()) else {
            return 0;
        };
        let mut fallen = 0;
        for f in self.floors.iter_mut().skip(1) {
            let cell = &mut f.slabs[row][col];
            if cell.intact {
                cell.hp = 0.0;
                cell.intact = false;
                fallen += 1;
            }
        }
        if fallen > 0 {
            let at = self.stairwell_world();
            self.floors[0].rubble.push(at);
            self.revision = self.revision.wrapping_add(1);
        }
        fallen
    }

    fn lose_windows(&mut self) {
        self.curtains_closed = false;
        for w in &mut self.windows {
            w.broken = true;
            w.boarded = false;
            w.film = false;
            w.quilt = false;
        }
        self.revision = self.revision.wrapping_add(1);
    }

    fn burn_out(&mut self, floor: usize) {
        let f = &mut self.floors[floor];
        f.fire = Fire::Burnt;
        f.loots.clear();
        let l = crate::living::get();
        let pieces = if floor == 0 {
            self.loots.clear();
            self.gone = (0..self.colliders.len() as u8).collect();
            self.lose_windows();
            self.stove_fuel_s = 0.0;
            self.alarm = false;
            self.work = None;
            for d in std::iter::once(&mut self.front_door)
                .chain(&mut self.back_door)
                .chain(&mut self.inner_door)
            {
                d.open = true;
                d.destroyed = true;
                d.hp = 0.0;
                d.bar = false;
                d.barred = false;
                d.patched = false;
                d.barricade_hp = 0.0;
            }
            let home = matches!(
                self.kind,
                InteriorKind::PlayerHome | InteriorKind::NeighbourHome
            );
            l.num("fuel", "furniture_ground_floor")
                + if home {
                    l.num("fuel", "furniture_home_extra")
                } else {
                    0.0
                }
        } else {
            l.num("fuel", "furniture_per_upper_floor")
        };
        self.furniture = self.furniture.saturating_sub(pieces.round() as u32);

        // Heat weakens this floor and the ceiling. Sound concrete survives,
        // cracked panels can give way. Debris belongs on the floor below.
        for level in floor.max(1)..=(floor + 1).min(self.floors.len() - 1) {
            for r in 0..2 {
                for c in 0..3 {
                    let cell = &mut self.floors[level].slabs[r][c];
                    if cell.intact {
                        cell.hp = (cell.hp - 35.0).max(0.0);
                        if cell.hp == 0.0 {
                            cell.intact = false;
                            let at = self.slab_center_world(r, c);
                            self.floors[level - 1].rubble.push(at);
                        }
                    }
                }
            }
        }
        self.collapse_stairs();
        self.revision = self.revision.wrapping_add(1);
    }
}

impl WorldSim {
    pub fn ignite(&mut self, room: usize, floor: u8) -> bool {
        let Some(intr) = self.interiors.get_mut(room) else {
            return false;
        };
        let Some(f) = intr.floors.get_mut(floor as usize) else {
            return false;
        };
        if !f.fire.is_clear() {
            return false;
        }
        f.fire = Fire::Lit(0);
        intr.revision = intr.revision.wrapping_add(1);
        true
    }

    /// First evening, just after the blackout. Pick one of D1's adjacent
    /// flats; no coordinates baked into the game and no roll on the run RNG.
    pub(crate) fn fire_next_door(&mut self) {
        let Some(home) = self.home_index() else {
            return;
        };
        let Some(walls) = self.beyond.get(home) else {
            return;
        };
        let next = walls.sides.iter().flatten().find_map(|b| match *b {
            Beyond::Room(i, _) if self.interiors[i].kind == InteriorKind::Residential => Some(i),
            _ => None,
        });
        if let Some(i) = next {
            if self.ignite(i, 0) {
                self.push_sms("楼里邻居", "你家隔壁一楼冒烟了！地图上有橙圈。火小还能抢救，进屋按 T 要用一份水。", "Smoke next door to your flat. Orange ring on the map. T inside spends one water while the fire is small.");
                self.say(
                    "家隔壁着火了！看地图上的橙圈。",
                    "Fire next door. Look for the orange ring on the map.",
                );
            }
        }
    }

    pub fn fire_here(&self) -> Fire {
        self.work_room()
            .and_then(|i| self.interiors[i].floors.get(self.player_floor as usize))
            .map_or(Fire::Clear, |f| f.fire)
    }

    pub fn smoke_here(&self) -> bool {
        let Some(i) = self.work_room() else {
            return false;
        };
        self.player_floor > 0
            && self.interiors[i]
                .floors
                .get(self.player_floor as usize - 1)
                .is_some_and(|f| matches!(f.fire, Fire::Lit(t) if t >= SMOKE))
    }

    fn alarm_in(&self, i: usize) -> bool {
        self.interiors.get(i).is_some_and(Interior::burning)
            || self.beyond.get(i).is_some_and(|b| {
                b.sides
                    .iter()
                    .flatten()
                    .any(|wall| matches!(wall, Beyond::Room(j, _) if self.interiors[*j].burning()))
            })
    }

    pub fn fire_alarm(&self) -> bool {
        self.work_room().is_some_and(|i| self.alarm_in(i))
    }

    pub(crate) fn wake_for_fire(&self) -> bool {
        self.fire_alarm()
            || self.mates.iter().any(|m| {
                m.present
                    && !m.seat.dead
                    && m.seat.active_interior.is_some_and(|i| self.alarm_in(i))
            })
    }

    pub fn fire_notice(&self) -> Option<String> {
        match self.fire_here() {
            Fire::Lit(t) if t < FULL && self.inv.water == 0 => {
                Some(format!("起火 · 身上没水 · {} 秒后火势失控", FULL - t))
            }
            Fire::Lit(t) if t < FULL => Some(format!(
                "{} · {} 秒内按 T 扑火 · 剩水 {}",
                if self.smoke_here() {
                    "浓烟伤身"
                } else {
                    "起火"
                },
                FULL - t,
                self.inv.water
            )),
            Fire::Lit(_) => Some("火势失控 · 正在受伤，快离开！".into()),
            _ if self.smoke_here() => Some("楼下浓烟涌入 · 正在受伤！".into()),
            _ if self
                .work_room()
                .is_some_and(|i| self.interiors[i].burning()) =>
            {
                Some("楼里有火 · 留意楼梯".into())
            }
            _ if self.fire_alarm() => Some("隔壁起火 · 地图橙圈标出入口".into()),
            _ => None,
        }
    }

    pub(crate) fn douse(&mut self, room: usize, floor: u8) {
        // A delayed co-op command must not act on a different floor or
        // charge the second person after the first one saved the room.
        if self.work_room() != Some(room) || self.player_floor != floor || !self.fire_here().small()
        {
            return;
        }
        if self.inv.water == 0 {
            self.say("身上没水了。", "You have no water on you.");
            return;
        }
        self.inv.water -= 1;
        let intr = &mut self.interiors[room];
        intr.floors[floor as usize].fire = Fire::Clear;
        intr.revision = intr.revision.wrapping_add(1);
        self.say("火灭了。用掉一份水。", "Fire out. One water spent.");
    }

    /// One host turn, including the long steps in sleep, queues and detention.
    pub fn step_room_fires(&mut self, dt: f32) {
        self.fire_clock += dt;
        let steps = self.fire_clock.floor() as u32;
        self.fire_clock -= steps as f32;
        let mut light = Vec::new();
        for _ in 0..steps {
            let mut active = false;
            for (i, intr) in self.interiors.iter_mut().enumerate() {
                for level in 0..intr.floors.len() {
                    let Fire::Lit(t) = intr.floors[level].fire else {
                        continue;
                    };
                    active = true;
                    let age = t.saturating_add(1);
                    intr.floors[level].fire = Fire::Lit(age);
                    if age == GLASS && level == 0 {
                        intr.lose_windows();
                    }
                    if age == FULL {
                        intr.revision = intr.revision.wrapping_add(1);
                        if let Some(b) = self.beyond.get(i) {
                            for s in &intr.scars {
                                if s.floor as usize == level && s.passable() {
                                    if let Beyond::Room(j, side) = b.at(s.side, s.cell) {
                                        if let Some(c) = walls::cell(intr, s.side, s.cell) {
                                            let at = walls::cell_point(intr, &c, 0.0);
                                            light.push((j, s.floor, Some((side, at))));
                                        }
                                    }
                                }
                            }
                        }
                    }
                    if age == UP && level + 1 < intr.floors.len() {
                        let upstairs = &intr.floors[level + 1];
                        let hole = upstairs.slabs.iter().flatten().any(|s| !s.intact);
                        let open = upstairs.front_wall_breached
                            || intr.scars.iter().any(|s| {
                                s.floor as usize == level + 1
                                    && s.side == crate::walls::Side::Front
                                    && s.see_through()
                            });
                        let roll = hash01((self.seed ^ i as u64) as i64, 0xD200 + level as u32);
                        if hole || roll < if open { 0.8 } else { 0.5 } {
                            light.push((i, level as u8 + 1, None));
                        }
                    }
                    if age >= OUT {
                        intr.burn_out(level);
                    }
                }
            }
            if !active {
                break;
            }
            for (i, floor, via) in light.drain(..) {
                // Boards are fitted on one face only. Check the receiving
                // flat too, even when the fire started on the other side.
                if let Some((side, at)) = via {
                    let r = &self.interiors[i];
                    if walls::cell_at(r, side, at).is_some_and(|c| {
                        r.scars.iter().any(|s| {
                            s.floor == floor && s.side == side && s.cell == c.i && s.plugged
                        })
                    }) {
                        continue;
                    }
                }
                self.ignite(i, floor);
            }
        }
    }
}
