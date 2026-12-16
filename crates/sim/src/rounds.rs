//! The world's side of a shot: where the shooter aims, how far the round strays,
//! what it meets on its way and what it does there. Part of `survival` (it works
//! on the world's own fields); the flight itself is crate::ballistics, the
//! openings a line goes through crate::shot, and the vehicles `strike`.

use super::*;
use crate::armour::{self, Hit};
use crate::ballistics::{self, By, End, Load, Place, Round, Stance};
use crate::shot::{self, Kind, Spot, Thing, Trace, MUZZLE_M};
use crate::walls::{BreakFx, BreakKind, Side};

/// A round hitting something, for the drawing and the sound.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ImpactFx {
    /// As the game draws it (x, up, -y).
    pub at: [f32; 3],
    /// Back the way it came, on the map.
    pub back: P2,
    pub kind: ImpactKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ImpactKind {
    Brick,
    Snow,
    Steel,
    Wood,
    Flesh,
}

/// What is wrong with a shot before it is fired, for the mark on the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bar {
    /// The wall of the room you are in.
    Wall,
    /// The wall under the window: you would see over it from closer.
    Sill,
    /// The floor or the ceiling.
    Slab,
    /// Your own door or window, barricaded (or shut, for a rocket).
    Shut,
    /// Something between here and there: another building.
    Other,
    /// A rocket: nearer than it arms, or than you would live through.
    Near,
}

impl Bar {
    pub fn zh(self) -> &'static str {
        match self {
            Bar::Wall => "墙挡着，只能从门、窗或墙洞往外打",
            Bar::Sill => "窗台挡着，再靠近窗口一点",
            Bar::Slab => "楼板挡着，打不过去",
            Bar::Shut => "门窗封着，打不出去",
            Bar::Other => "中间有东西挡着",
            Bar::Near => "太近了，会炸到自己",
        }
    }

    pub fn en(self) -> &'static str {
        match self {
            Bar::Wall => "A wall is in the way: shoot by a door, a window or a hole.",
            Bar::Sill => "The sill is in the way: stand closer to the window.",
            Bar::Slab => "The floor is in the way.",
            Bar::Shut => "The way out is shut.",
            Bar::Other => "Something is in the way.",
            Bar::Near => "Too near: you would be in the blast.",
        }
    }
}

/// Where a shot would go, for the mark on the screen and for firing it.
#[derive(Clone, Copy, Debug)]
pub struct Aim {
    pub from: Spot,
    pub to: Spot,
    /// One standard deviation, radians.
    pub spread: f32,
    /// What stops it short of `to`, and where.
    pub bar: Option<(Bar, Spot)>,
    /// What a rocket's back blast would take from the shooter here (health).
    pub back_hp: f32,
}

/// What a round met.
#[derive(Clone, Copy, Debug)]
enum Met {
    Man(u32, Place),
    Vehicle(u32, Hit),
    Wreck,
    Recon,
    Fpv,
    Lancet,
    /// The end of its line.
    End,
}

pub(super) struct Fire {
    pub load: Load,
    pub by: By,
    pub from: Spot,
    pub aim: Spot,
    /// One standard deviation, radians.
    pub spread: f32,
    /// How far the game follows it, metres of flight.
    pub range: f32,
    pub harm: f32,
    /// False: what it does was decided when it was fired, and it is only seen.
    pub live: bool,
}

fn stance_of(in_cover: bool) -> Stance {
    if in_cover { Stance::Covered } else { Stance::Up }
}

fn far3(a: Spot, b: Spot) -> f32 {
    let d = a.at.dist(b.at);
    (d * d + (a.h - b.h) * (a.h - b.h)).sqrt()
}

/// How far a point is from a piece of a line, and how far along it that is.
fn off_line(p: [f32; 3], a: [f32; 3], b: [f32; 3]) -> (f32, f32) {
    let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let l2 = d.iter().map(|x| x * x).sum::<f32>().max(1.0e-6);
    let t = ((0..3).map(|i| (p[i] - a[i]) * d[i]).sum::<f32>() / l2).clamp(0.0, 1.0);
    let o = (0..3).map(|i| (p[i] - a[i] - d[i] * t).powi(2)).sum::<f32>().sqrt();
    (o, t)
}

impl WorldSim {
    /// The floor the player's feet are on (0 in the street).
    pub(super) fn standing_floor(&self) -> u8 {
        if self.active_interior.is_some() { self.player_floor } else { 0 }
    }

    /// Standing still at a window, a doorway or a hole, or behind cover: the gun
    /// rests on something.
    pub fn gun_rests(&self) -> bool {
        self.player_gait == Gait::Still
            && (self.player_in_cover
                || self
                    .active_interior
                    .and_then(|i| self.interiors.get(i))
                    .is_some_and(|r| shot::at_opening(r, self.player_at, self.player_floor)))
    }

    /// The aim settling after a step or a shot, once a step for whoever's turn it is.
    pub(super) fn settle_aim(&mut self, dt: f32) {
        let t = ballistics::get();
        let floor = match self.player_gait {
            Gait::Run => t.num("gun", "run_sway"),
            Gait::Walk => 1.0,
            Gait::Still if self.under_fire_for > 0.0 => t.num("gun", "shot_at_sway"),
            Gait::Still => 0.0,
        };
        let left = (-dt / t.num("gun", "settle_s")).exp();
        self.player_sway = if self.player_sway > floor { floor + (self.player_sway - floor) * left } else { floor };
    }

    /// How far the player's next round may stray (one standard deviation, radians).
    pub fn player_spread(&self, light: Light) -> f32 {
        let t = ballistics::get();
        let mut s = ballistics::spread(self.inv.active_primary, self.player_sway, self.gun_rests()) * t.num("gun", "novice_mul");
        if self.body.temp < 35.0 {
            s *= t.num("gun", "cold_hands_mul");
        }
        if light == Light::NightDark && !self.flashlight_on {
            s = s.max(t.num("gun", "dark_mrad") * 0.001);
        }
        s
    }

    /// The soldier a line towards `far` is meant for: the first one it passes near
    /// whom a round can reach.
    fn man_on_line(&self, ground: &Ground, from: Spot, far: P2) -> Option<Spot> {
        let near = ballistics::get().num("aim", "assist_m");
        let mut men: Vec<(f32, &Soldier)> = self
            .squads
            .iter()
            .flat_map(|g| g.men.iter())
            .filter(|s| s.hp > 0.0)
            .filter_map(|s| {
                let q = nearest_on_segment(s.at, from.at, far);
                (q.dist(s.at) < near && q.dist(from.at) > 0.2).then_some((q.dist(from.at), s))
            })
            .collect();
        men.sort_by(|a, b| a.0.total_cmp(&b.0));
        men.into_iter().find_map(|(_, s)| {
            let at = Spot::on_floor(s.at, s.floor, ballistics::aim_height(stance_of(s.in_cover)));
            ground
                .trace(&self.interiors, from, at)
                .clear(Kind::Shot)
                .then(|| lead_man(s, Load::of(self.inv.active_primary), from, at))
        })
    }

    fn vehicle_on_line(&self, from: Spot, far: P2, near: f32) -> Option<P2> {
        self.tanks
            .iter()
            .filter(|t| t.hp > 0.0 && t.faction == Faction::Russia)
            .filter_map(|t| {
                let q = nearest_on_segment(t.at, from.at, far);
                (q.dist(t.at) < near).then_some((q.dist(from.at), t.at))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, at)| at)
    }

    /// The drone a line passes under, and where it will be when a round gets there.
    fn drone_on_line(&self, forces: &Forces, from: Spot, far: P2) -> Option<Spot> {
        let near = ballistics::get().num("aim", "assist_air_m");
        let range = from.at.dist(far);
        let load = Load::of(self.inv.active_primary);
        let under = |s: Spot| s.at.dist(from.at) <= range && nearest_on_segment(s.at, from.at, far).dist(s.at) < near;
        // What is coming at you before what is watching you.
        let dive = |at: P2, h: f32, target: P2, mps: f32, sink: f32| {
            let now = Spot::new(at, h);
            let t = load.time_to(far3(from, now));
            under(now).then(|| Spot::new(at.add(target.sub(at).norm().mul(mps * t)), (h - sink * t).max(1.2)))
        };
        if let Some(s) = self.fpv.as_ref().and_then(|f| dive(f.at, f.height, f.target, forces.num_or("fpv", "speed_mps", 28.0), 9.0)) {
            return Some(s);
        }
        if let Some(s) = self.lancet.as_ref().and_then(|l| dive(l.at, l.height, l.target, forces.num_or("lancet", "speed_mps", 34.0), 11.0)) {
            return Some(s);
        }
        let d = &self.drone;
        (d.active && under(Spot::new(d.at, d.altitude))).then(|| {
            let t = load.time_to(far3(from, Spot::new(d.at, d.altitude)));
            let r = d.at.dist(d.centre);
            if r < 1.0 {
                return Spot::new(d.at, d.altitude);
            }
            // It flies a circle (step_drone_and_mortars).
            let a = d.at.sub(d.centre);
            let turn = a.y.atan2(a.x) + forces.num_or("recon_drone", "orbit_mps", 9.0) / r * t;
            Spot::new(d.centre.add(P2::new(turn.cos() * r, turn.sin() * r)), d.altitude)
        })
    }

    /// An HJ-12 locks the vehicle nearest the pointer, if it can see it.
    fn locked_vehicle(&self, ground: &Ground, from: Spot, target: P2) -> Option<(u32, Spot)> {
        self.tanks
            .iter()
            .filter(|t| t.hp > 0.0 && t.faction == Faction::Russia && t.at.dist(target) <= 22.0 && t.at.dist(from.at) <= 125.0)
            .filter(|t| ground.burst_short(&self.interiors, from, Spot::new(t.at, 1.3)).is_none())
            .min_by(|a, b| a.at.dist(target).total_cmp(&b.at.dist(target)))
            .map(|t| (t.id, Spot::new(t.at, 1.3)))
    }

    /// The rocket in hand, or whichever there is.
    pub(super) fn rocket_in_hand(&self) -> AtWeapon {
        let at = self.inv.active_at;
        if self.inv.at_ammo(at) > 0 {
            return at;
        }
        AtWeapon::ALL.into_iter().find(|a| self.inv.at_ammo(*a) > 0).unwrap_or(at)
    }

    /// Where a shot at `target` goes. `aim_h` is the height the player points at,
    /// when they point at something that stands up (a vehicle); without it the
    /// line finds a man, a drone or a vehicle it passes near.
    pub fn aim(&self, ground: &Ground, forces: &Forces, light: Light, target: P2, aim_h: Option<f32>, rocket: bool) -> Aim {
        let t = ballistics::get();
        let floor = self.standing_floor();
        let from = Spot::on_floor(self.player_at, floor, MUZZLE_M);
        let d = target.sub(self.player_at);
        let dir = if d.len() > 0.05 { d.norm() } else { P2::new(self.player_facing.cos(), self.player_facing.sin()) };
        // Pointing into the room you are in is pointing at its floor.
        let level = if self.active_interior.is_some_and(|i| self.interiors[i].contains(target)) { floor } else { 0 };
        if !rocket {
            let far = self.player_at.add(dir.mul(self.inv.active_primary.range()));
            let to = match aim_h {
                Some(h) => Spot::new(target, h),
                None => {
                    let man = self.man_on_line(ground, from, far);
                    let air = self.drone_on_line(forces, from, far);
                    match (man, air) {
                        // Whichever the pointer is nearer.
                        (Some(m), Some(a)) if a.at.dist(target) < m.at.dist(target) => a,
                        (Some(m), _) => m,
                        (None, Some(a)) => a,
                        (None, None) => match self.vehicle_on_line(from, far, 2.3) {
                            Some(v) => Spot::new(v, 0.95),
                            None => Spot::on_floor(self.player_at.add(dir.mul(d.len().max(1.0))), level, 1.1),
                        },
                    }
                }
            };
            let bar = self.bar_of(&ground.trace(&self.interiors, from, to), None);
            return Aim { from, to, spread: self.player_spread(light), bar, back_hp: 0.0 };
        }
        let load = Load::of_at(self.rocket_in_hand());
        let (a, b) = (t.num("gun", "rocket_stand_mrad"), t.num("gun", "rocket_walk_mrad"));
        let spread = (a + (b - a) * self.player_sway.min(1.0)) * 0.001;
        let reach = if load == Load::Hj12 { 120.0 } else { 82.0 };
        let there = self.player_at.add(dir.mul(d.len().clamp(1.0, reach)));
        let to = if let Some((_, v)) = (load == Load::Hj12).then(|| self.locked_vehicle(ground, from, target)).flatten() {
            v
        } else if let Some(h) = aim_h {
            Spot::new(there, h)
        } else if let Some(v) = self.vehicle_on_line(from, there, 2.8) {
            Spot::new(v, 0.95)
        } else {
            Spot::on_floor(there, level, 0.05)
        };
        let bar = self.bar_of(&ground.trace(&self.interiors, from, to), Some(load));
        let back_hp = self.back_blast(ground, from, to.at.sub(from.at).norm(), load);
        Aim { from, to, spread, bar, back_hp }
    }

    /// The first thing in the way of a shot, as the player is told it.
    fn bar_of(&self, tr: &Trace, rocket: Option<Load>) -> Option<(Bar, Spot)> {
        let len = tr.from.at.dist(tr.to.at);
        let m = tr.met.iter().copied().find(|m| if rocket.is_some() { m.thing.bursts() } else { m.thing.stops(Kind::Shot) });
        let least = rocket.map_or(0.0, |l| ballistics::get().num("rocket", &format!("{}_least_m", l.key())));
        let Some(m) = m else {
            return (len < least).then_some((Bar::Near, tr.to));
        };
        let ours = m.room.is_some() && m.room == self.active_interior;
        let bar = match m.thing {
            Thing::Slab { .. } if ours => Bar::Slab,
            Thing::Sill { .. } if ours => Bar::Sill,
            Thing::Wall { .. } if ours => Bar::Wall,
            Thing::Door { .. } | Thing::Boards if ours => Bar::Shut,
            _ if m.t * len < least => Bar::Near,
            _ => Bar::Other,
        };
        Some((bar, tr.short_of(m.t, 0.05)))
    }

    /// What the blast out of the back of the tube does to whoever fires it in a
    /// room: nothing with the clear space behind them and the room the manuals ask
    /// for, or an opening behind; a slap in a small closed one; burns with a wall at
    /// their back (armour-ballistics.md E1 and F6).
    fn back_blast(&self, ground: &Ground, from: Spot, dir: P2, load: Load) -> f32 {
        let Some(room) = self.active_interior.and_then(|i| self.interiors.get(i)) else { return 0.0 };
        let t = ballistics::get();
        let need = t.num("rocket", &format!("{}_behind_m", load.key()));
        let volume = t.num("rocket", &format!("{}_room_m3", load.key()));
        let tail = Spot::new(from.at.sub(dir.mul(0.3)), from.h);
        let reach = need + 2.0;
        let tr = ground.trace(&self.interiors, tail, Spot::new(tail.at.sub(dir.mul(reach)), from.h));
        let Some(behind) = tr.met.iter().find(|m| m.thing.bursts()).map(|m| m.t * reach) else { return 0.0 };
        let (_, v) = room.to_local(from.at);
        let deep = if room.inner_door.is_none() {
            room.depth
        } else if v < room.split_v {
            room.split_v
        } else {
            room.depth - room.split_v
        };
        let size = room.half_w * 2.0 * deep * 2.7;
        if behind < t.num("rocket", "burn_m") {
            t.num("rocket", "burn_hp")
        } else if behind < need || size < volume {
            t.num("rocket", "slap_hp")
        } else {
            0.0
        }
    }

    /// Sends a round on its way. How it strays and what its line meets in the way
    /// of walls are settled here.
    pub(super) fn send(&mut self, ground: &Ground, f: Fire, out: &mut TickOutput) {
        let (gx, gy) = if f.spread > 0.0 {
            let a = self.next_rand(17);
            let b = self.next_rand(18);
            ballistics::scatter(a, b)
        } else {
            (0.0, 0.0)
        };
        let d = f.aim.at.sub(f.from.at);
        let dist = d.len().max(0.1);
        let yaw = d.y.atan2(d.x) + gx * f.spread;
        let slope = (f.aim.h - f.from.h) / dist + gy * f.spread;
        let flat = f.range / (1.0 + slope * slope).sqrt();
        let mut to = Spot::new(f.from.at.add(P2::new(yaw.cos(), yaw.sin()).mul(flat)), f.from.h + slope * flat);
        let mut end = End::Air;
        if to.h < 0.02 {
            to = f.from.lerp(to, ((f.from.h - 0.02) / (f.from.h - to.h).max(0.01)).clamp(0.0, 1.0));
            end = End::Ground;
        }
        let tr = ground.trace(&self.interiors, f.from, to);
        let len = far3(f.from, to).max(0.01);
        let mut weak = None;
        let mut left = 1.0;
        let mut stop = 1.0;
        let mut panes: Vec<(usize, usize)> = Vec::new();
        for m in &tr.met {
            let room = m.room.unwrap_or(0);
            let ended = match m.thing {
                Thing::Glass(Some(i)) => {
                    panes.push((room, i as usize));
                    None
                }
                // Through drawn curtains: the pane behind them goes too.
                Thing::Curtain => {
                    if tr.at(m.t).h < FLOOR_H {
                        if let Some(r) = self.interiors.get(room) {
                            let u = r.to_local(tr.at(m.t).at).0;
                            if let Some(i) = r.windows.iter().position(|w| u >= w.u_a.min(w.u_b) && u <= w.u_a.max(w.u_b)) {
                                panes.push((room, i));
                            }
                        }
                    }
                    None
                }
                Thing::Glass(None) => None,
                Thing::Boards => f.load.bursts().then_some(End::Door { room: room as u32, side: Side::Front }),
                Thing::Door { side, barred } => (barred || f.load.bursts()).then_some(End::Door { room: room as u32, side }),
                Thing::Wall { side: Side::Split, floor, along } => {
                    let p = f.load.through_partition();
                    if p > 0.0 && self.next_rand(21) < p {
                        left *= 0.4;
                        weak = Some((m.t * len, left));
                        None
                    } else {
                        Some(End::Wall { room: room as u32, side: Side::Split, floor, along })
                    }
                }
                Thing::Wall { side, floor, along } | Thing::Sill { side, floor, along } => Some(End::Wall { room: room as u32, side, floor, along }),
                Thing::Slab { .. } | Thing::Mass => Some(End::Mass),
            };
            if let Some(e) = ended {
                end = e;
                stop = m.t;
                break;
            }
        }
        for (room, i) in panes {
            self.break_pane(room, i, out);
        }
        // A rocket bursts on the near side of the wall, a hand's breadth short.
        if stop < 1.0 {
            to = tr.short_of(stop, if f.load.bursts() { 0.12 } else { 0.02 });
        }
        self.next_id += 1;
        self.rounds.push(Round {
            id: self.next_id,
            load: f.load,
            by: f.by,
            from: f.from,
            to,
            len: far3(f.from, to).max(0.05),
            gone: 0.0,
            end,
            harm: f.harm,
            weak,
            live: f.live,
            homing: None,
        });
    }

    /// A pane broken by a round through it.
    fn break_pane(&mut self, room: usize, i: usize, out: &mut TickOutput) {
        let Some(r) = self.interiors.get_mut(room) else { return };
        let street = crate::walls::outward(r, Side::Front);
        let Some(w) = r.windows.get_mut(i) else { return };
        if w.broken || w.boarded {
            return;
        }
        w.broken = true;
        out.breaks.push(BreakFx { at: w.at, y: 1.6, out: street, kind: BreakKind::Glass, size: (w.u_b - w.u_a).abs(), by_hand: false });
        out.glass_break = true;
        r.revision = r.revision.wrapping_add(1);
    }

    /// The player's gun, fired (the round is already out of the magazine).
    pub(super) fn fire_gun(&mut self, ground: &Ground, forces: &Forces, light: Light, target: P2, aim_h: Option<f32>, out: &mut TickOutput) {
        let w = self.inv.active_primary;
        let a = self.aim(ground, forces, light, target, aim_h, false);
        let d = a.to.at.sub(a.from.at);
        if d.len() > 0.05 {
            self.player_facing = d.y.atan2(d.x);
        }
        self.draw_curtains_to_fire(a.to.at);
        if self.gunfire_reveal_timer <= 0.0 && self.under_fire_for > 0.0 {
            self.add_suspicion("fired_at_troops", 1.0);
        }
        self.gunfire_reveal_timer = 5.5;
        let load = Load::of(w);
        let harm = if load == Load::Buck { ballistics::get().num("gun", "buck_harm") } else { w.damage() };
        // At something in the air the range is what it takes to get up there.
        let range = if a.to.h > 6.0 { w.range().max(far3(a.from, a.to) + 8.0) } else { w.range() };
        self.send(ground, Fire { load, by: By::Seat(self.seat_id), from: a.from, aim: a.to, spread: a.spread, range, harm, live: true }, out);
        self.player_sway = (self.player_sway + ballistics::kick(w)).min(1.5);
        if let Some((bar, _)) = a.bar.filter(|(b, _)| matches!(b, Bar::Wall | Bar::Sill | Bar::Slab | Bar::Shut)) {
            self.say(&format!("{}！", bar.zh()), bar.en());
        }
        self.alert_squads_near(self.player_at, self.player_at, forces);
    }

    /// Something thrown at `target` would meet the wall of the room you are in: it
    /// stays in your hand, and you are told. Thrown out through a pane it takes it.
    pub(super) fn throw_is_walled_in(&mut self, ground: &Ground, target: P2, out: &mut TickOutput) -> bool {
        let Some(room) = self.active_interior else { return false };
        if self.interiors[room].contains(target) || self.player_at.dist(target) < 0.3 {
            return false;
        }
        // Over the sill, level, as far as the wall.
        let from = Spot::on_floor(self.player_at, self.standing_floor(), 1.6);
        let tr = ground.trace(&self.interiors, from, Spot::new(target, from.h));
        for m in tr.met.iter().filter(|m| m.room == Some(room)) {
            match m.thing {
                Thing::Glass(Some(i)) => self.break_pane(room, i as usize, out),
                Thing::Glass(None) | Thing::Curtain => {}
                Thing::Boards | Thing::Door { .. } => {
                    self.say("门窗封着，扔不出去。", "The way out is shut.");
                    return true;
                }
                _ => {
                    self.say("墙挡着，只能从门、窗或墙洞往外扔。", "A wall is in the way: throw by a door, a window or a hole.");
                    return true;
                }
            }
        }
        false
    }

    /// Firing out of a room opens its curtains.
    fn draw_curtains_to_fire(&mut self, to: P2) {
        if let Some(r) = self.active_interior.and_then(|i| self.interiors.get_mut(i)) {
            if r.curtains_closed && !r.contains(to) {
                r.curtains_closed = false;
                r.revision = r.revision.wrapping_add(1);
            }
        }
    }

    /// The player's rocket. False when it was not fired (and not spent).
    pub(super) fn fire_rocket(&mut self, ground: &Ground, forces: &Forces, light: Light, target: P2, aim_h: Option<f32>, out: &mut TickOutput) -> bool {
        let w = self.rocket_in_hand();
        self.inv.active_at = w;
        let load = Load::of_at(w);
        let a = self.aim(ground, forces, light, target, aim_h, true);
        if let Some((bar, _)) = a.bar.filter(|(b, _)| *b != Bar::Other) {
            // Nobody fires a rocket into the wall in front of their face.
            self.say(&format!("{}，没有发射。", bar.zh()), bar.en());
            return false;
        }
        let d = a.to.at.sub(a.from.at);
        let lock = (load == Load::Hj12).then(|| self.locked_vehicle(ground, a.from, target)).flatten();
        self.inv.consume_at(w);
        self.mark_hands(true);
        if d.len() > 0.05 {
            self.player_facing = d.y.atan2(d.x);
        }
        self.draw_curtains_to_fire(a.to.at);
        // Aimed at the ground it goes off there; past a vehicle it flies on.
        let reach = far3(a.from, a.to);
        let range = if a.to.h < 0.3 { reach + 0.5 } else { (reach + 30.0).min(150.0) };
        let spread = if lock.is_some() { 0.0 } else { a.spread };
        self.send(ground, Fire { load, by: By::Seat(self.seat_id), from: a.from, aim: a.to, spread, range, harm: 120.0, live: true }, out);
        if let (Some((id, _)), Some(r)) = (lock, self.rounds.last_mut()) {
            r.homing = Some((id, reach * ballistics::get().num("rocket", "hj12_climb_mul")));
            r.to = a.to;
            r.len = reach.max(0.05);
            r.end = End::Ground;
        }
        out.tank_cannon = true;
        self.player_sway = 1.5;
        self.gunfire_reveal_timer = 5.5;
        self.say(&format!("发射 {}！", w.label()), "AT rocket fired!");
        if a.back_hp > 0.0 {
            out.player_hit = true;
            let roll = self.next_rand(51);
            if self.body.hurt(a.back_hp, 0.0, roll) {
                self.kill_player("火箭筒的尾焰被身后的墙挡回来，把你烧死在屋里。", "The back blast came off the wall behind you.");
            } else if a.back_hp >= ballistics::get().num("rocket", "burn_hp") {
                self.say("背后就是墙，尾焰弹回来烧伤了你！身后要留出三米。", "The back blast burned you: keep three metres clear behind.");
            } else {
                self.say("屋子太小，尾焰的冲击波把你拍得头昏耳鸣。", "The room is too small for it: the blast slaps you.");
            }
        }
        // Whoever stands behind the tube.
        let dir = d.norm();
        let tail = self.player_at.sub(dir.mul(1.4));
        let reach = ballistics::get().num("rocket", "other_burn_m");
        let floor = self.standing_floor();
        for mi in 0..self.militia.len() {
            let m = &self.militia[mi];
            let to = m.at.sub(self.player_at);
            if m.hp > 0.0 && m.floor == floor && m.at.dist(tail) < reach && to.x * dir.x + to.y * dir.y < -0.3 {
                self.damage_militia(mi, 30.0);
            }
        }
        self.alert_squads_near(self.player_at, self.player_at, forces);
        true
    }

    /// A militia fighter's shot at a soldier.
    pub(super) fn militia_shot(&mut self, ground: &Ground, id: u32, at: P2, floor: u8, gi: usize, si: usize, out: &mut TickOutput) {
        let Some(s) = self.squads.get(gi).and_then(|g| g.men.get(si)) else { return };
        let from = Spot::on_floor(at, floor, MUZZLE_M);
        let aim = lead_man(s, Load::R545, from, Spot::on_floor(s.at, s.floor, ballistics::aim_height(stance_of(s.in_cover))));
        let spread = ballistics::get().num("gun", "militia_mrad") * 0.001;
        self.send(ground, Fire { load: Load::R545, by: By::Militia(id), from, aim, spread, range: 90.0, harm: 24.0, live: true }, out);
    }

    /// A shot of theirs whose effect is already decided, to be seen: it ends at the
    /// man it hits, or goes past him into whatever is behind.
    pub(super) fn seen_shot(&mut self, ground: &Ground, load: Load, by: By, from: Spot, to: Spot, hit: bool, out: &mut TickOutput) {
        let range = far3(from, to) + if hit { 0.0 } else { 25.0 };
        self.send(ground, Fire { load, by, from, aim: to, spread: 0.0, range, harm: 0.0, live: false }, out);
        if hit {
            if let Some(r) = self.rounds.last_mut().filter(|r| r.end == End::Ground) {
                r.end = End::Air;
            }
        }
    }

    /// What a round's way over the next piece of its line meets first.
    fn met_on(&self, r: &Round, a: Spot, b: Spot, s1: f32, forces: &Forces, dt: f32) -> Option<(f32, Met)> {
        let t = ballistics::get();
        let wide = if r.load == Load::Buck { 1.4 * t.num("gun", "buck_spread_mrad") * 0.001 * s1 } else { 0.0 };
        let mut met: Vec<(f32, Met)> = Vec::new();
        for s in self.squads.iter().flat_map(|g| g.men.iter()).filter(|s| s.hp > 0.0) {
            if let Some((at, place)) = ballistics::meets_man(a, b, s.at, s.floor, stance_of(s.in_cover), wide) {
                met.push((at, Met::Man(s.id, place)));
            }
        }
        let reach = a.at.dist(b.at) + 6.0;
        for v in self.tanks.iter().filter(|v| v.hp > 0.0 && v.faction == Faction::Russia && v.at.dist(a.at) <= reach) {
            if let Some(h) = armour::ray(v.kind, v.at, v.hull_yaw, v.turret_yaw, a, b) {
                met.push((h.t, Met::Vehicle(v.id, h)));
            }
        }
        for w in self.wrecks.iter().filter(|w| w.at.dist(a.at) <= reach) {
            // Over the wreck you shelter behind, and the one they shelter behind.
            if w.at.dist(r.from.at) < 3.6 {
                continue;
            }
            if let Some(h) = armour::ray(w.kind, w.at, w.hull_yaw, w.turret_yaw, a, b) {
                met.push((h.t, Met::Wreck));
            }
        }
        let (aw, bw) = (a.world(), b.world());
        let mut air = |at: P2, h: f32, size: f32, m: Met| {
            let (off, along) = off_line(Spot::new(at, h).world(), aw, bw);
            if off <= size + wide {
                met.push((along, m));
            }
        };
        // Each moves on in its own part of the step: add what it covers in one.
        if self.drone.active {
            air(self.drone.at, self.drone.altitude, t.num("aim", "drone_m") + forces.num_or("recon_drone", "orbit_mps", 9.0) * dt, Met::Recon);
        }
        if let Some(f) = &self.fpv {
            air(f.at, f.height, t.num("aim", "drone_m") + forces.num_or("fpv", "speed_mps", 28.0) * dt, Met::Fpv);
        }
        if let Some(l) = &self.lancet {
            air(l.at, l.height, t.num("aim", "lancet_m") + forces.num_or("lancet", "speed_mps", 34.0) * dt, Met::Lancet);
        }
        met.into_iter().min_by(|x, y| x.0.total_cmp(&y.0))
    }

    /// Every round in the air, one step on.
    pub(super) fn step_rounds(&mut self, forces: &Forces, dt: f32, out: &mut TickOutput) {
        let mut ended: Vec<(Round, Spot, Met)> = Vec::new();
        for mut r in std::mem::take(&mut self.rounds) {
            if let Some(v) = r.homing.and_then(|(id, _)| self.tanks.iter().find(|v| v.id == id)) {
                r.to = Spot::new(v.at, armour::shape(v.kind).turret.y1);
                r.len = far3(r.from, r.to).max(0.05);
            }
            let s0 = r.gone;
            let s1 = r.load.fly(s0, dt).min(r.len);
            let (a, b) = (r.at(s0), r.at(s1));
            let hit = if r.live && s1 > s0 { self.met_on(&r, a, b, s1, forces, dt) } else { None };
            let (stop, met) = match hit {
                Some((t, m)) => (s0 + (s1 - s0) * t, Some(m)),
                None => (s1, (s1 >= r.len - 1.0e-3).then_some(Met::End)),
            };
            let here = r.at(stop);
            out.tracers.push(TracerFx {
                from: a.world(),
                to: here.world(),
                friendly: !matches!(r.by, By::Enemy),
                muzzle: s0 <= 0.0,
                rocket: r.load.bursts(),
            });
            r.gone = stop;
            match met {
                Some(m) => ended.push((r, here, m)),
                None => self.rounds.push(r),
            }
        }
        for (r, at, met) in ended {
            // What it does, and what is said about it, belongs to whoever fired it.
            let k = match r.by {
                By::Seat(id) if id != self.seat_id => self.mates.iter().position(|m| m.id == id),
                _ => None,
            };
            match k {
                Some(k) => {
                    let mut mo = TickOutput::default();
                    self.toggle_seat(k);
                    self.round_ends(&r, at, met, forces, &mut mo);
                    self.toggle_seat(k);
                    self.settle_mate_out(k, mo, out);
                }
                None => self.round_ends(&r, at, met, forces, out),
            }
        }
    }

    fn round_ends(&mut self, r: &Round, at: Spot, met: Met, forces: &Forces, out: &mut TickOutput) {
        match met {
            Met::Recon => {
                self.drone.active = false;
                self.say("击落高空俄军侦察无人机！", "Shot down Russian recon drone!");
                return;
            }
            Met::Fpv => {
                self.fpv = None;
                self.say("凌空击碎来袭 FPV 自杀无人机！", "Shot down incoming FPV drone!");
                return;
            }
            Met::Lancet => {
                self.lancet = None;
                self.say("击落来袭「柳叶刀-3」巡飞弹！", "Shot down Lancet-3!");
                return;
            }
            _ => {}
        }
        if let Some(w) = r.load.at_weapon() {
            self.rocket_bursts(r, w, at, met, forces, out);
            return;
        }
        let back = r.from.at.sub(at.at).norm();
        let mut mark = |kind: ImpactKind| out.impacts.push(ImpactFx { at: at.world(), back, kind });
        match met {
            Met::Man(id, place) => {
                mark(ImpactKind::Flesh);
                let Some((gi, si)) = self.squads.iter().enumerate().find_map(|(gi, g)| g.men.iter().position(|s| s.id == id).map(|si| (gi, si))) else {
                    return;
                };
                let part = if r.load == Load::Buck { ballistics::pellets_on_man(r.gone) } else { place.harm_mul() };
                let was = self.squads[gi].men[si].at;
                self.damage_soldier(gi, si, r.harm_at(r.gone) * part);
                self.alert_squads_near(was, r.from.at, forces);
            }
            Met::Vehicle(id, hit) => {
                mark(ImpactKind::Steel);
                self.bullet_on_vehicle(id, hit, r, out);
                self.alert_squads_near(at.at, r.from.at, forces);
            }
            Met::Wreck => mark(ImpactKind::Steel),
            _ => match r.end {
                End::Wall { room, side, floor, along } => {
                    mark(ImpactKind::Brick);
                    self.chip_wall(room as usize, side, floor, along, r.load.wall_points(), out);
                }
                End::Mass => mark(ImpactKind::Brick),
                End::Door { .. } => mark(ImpactKind::Wood),
                End::Ground => mark(ImpactKind::Snow),
                End::Air => {}
            },
        }
    }

    /// What a bullet takes off a wall. It opens a hole in the end, as the manuals
    /// say it does (destruction.md): a hundred-odd rounds on one spot for a thin
    /// partition, hundreds for an outer wall.
    fn chip_wall(&mut self, room: usize, side: Side, floor: u8, along: f32, points: f32, out: &mut TickOutput) {
        let Some(r) = self.interiors.get_mut(room) else { return };
        let Some(c) = crate::walls::cells(r, side).into_iter().find(|c| along >= c.lo && along <= c.hi) else { return };
        // The pocks drawn for a piece of wall (walls::draw_scars counts them so).
        let pocks = |r: &Interior| r.scars.iter().find(|s| s.floor == floor && s.side == side && s.cell == c.i).map_or(0, |s| 1 + (s.dmg / 12.0) as u32);
        let (before, was) = (r.revision, pocks(r));
        let opened = crate::walls::hurt_cell(r, self.beyond.get(room), floor, &c, points);
        if opened.is_none() && pocks(r) == was {
            // Nothing new to draw: the room stays as it is on every screen.
            r.revision = before;
        }
        let Some(o) = opened else { return };
        out.breaks.push(o.fx(false));
        if let Some(crate::walls::Beyond::Room(j, side)) = self.beyond.get(room).map(|b| b.at(o.side, o.cell)) {
            if let Some(other) = self.interiors.get_mut(j) {
                crate::walls::open_twin(other, side, o.floor, o.at, o.open, false);
            }
        }
    }

    fn rocket_bursts(&mut self, r: &Round, w: AtWeapon, at: Spot, met: Met, forces: &Forces, out: &mut TickOutput) {
        let floor = match (met, r.end) {
            (Met::Man(id, _), _) => self.squads.iter().flat_map(|g| g.men.iter()).find(|s| s.id == id).map_or(0, |s| s.floor),
            (Met::End, End::Wall { floor, .. }) => floor,
            (Met::End, End::Ground | End::Air) if !self.interiors.iter().any(|it| it.contains(at.at)) => 0,
            (Met::End, _) => (at.h / FLOOR_H).max(0.0) as u8,
            _ => 0,
        };
        // Top attack comes down on the roof it homed on.
        let homed = r.homing.map(|(id, _)| id).filter(|id| self.tanks.iter().any(|t| t.id == *id && t.hp > 0.0));
        let struck = match met {
            Met::Vehicle(id, _) if homed == Some(id) => Some((id, Hit::roof())),
            Met::Vehicle(id, h) => Some((id, h)),
            Met::End => homed.map(|id| (id, Hit::roof())),
            _ => None,
        };
        if let Some((id, h)) = struck {
            self.rocket_on_vehicle(id, h, w, out);
        }
        if w == AtWeapon::RpoShmel {
            self.add_fire(at.at, THERMOBARIC_FIRE_S);
        }
        let wall = crate::walls::weapon_mul(r.load.key());
        self.explode_past(at.at, floor, w.radius(), w.splash_dmg(), w.structural_dmg(), wall, false, forces, true, struck.map(|(id, _)| id), out);
        self.alert_squads_near(at.at, r.from.at, forces);
    }
}

/// Where a walking man will be when the round gets there.
fn lead_man(s: &Soldier, load: Load, from: Spot, at: Spot) -> Spot {
    if s.speed < 0.3 {
        return at;
    }
    let t = load.time_to(far3(from, at));
    Spot::new(at.at.add(P2::new(s.facing.cos(), s.facing.sin()).mul(s.speed * t)), at.h)
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::walls::tests::heihe;

    /// A world of one soldier, standing where he is put, who does nothing.
    pub fn one_man(sim: &mut WorldSim, at: P2) {
        sim.spawn_wait = 1.0e9;
        sim.squads.clear();
        sim.squads.push(Squad {
            target: 0,
            id: 1,
            state: SquadState::Patrol,
            route_idx: 0,
            wp_idx: 0,
            wp_dir: 1,
            men: vec![Soldier { id: 10, at, floor: 0, facing: 0.0, hp: 1.0e6, optics: false, shot_cd: 1.0e6, speed: 0.0, phase: 0.0, in_cover: false, vault_t: 0.0, grenade_cd: 1.0e6 }],
            meter: 0.0,
            last_seen: at,
            lost_for: 0.0,
            timer: 0.0,
            ignore_for: 1.0e6,
            held_at: at,
            shouted: false,
            hostile: false,
            stuck_t: 0.0,
            last_lead_at: at,
        });
    }

    /// A straight open stretch of road, `len` metres of it.
    pub fn open_road(sim: &WorldSim, len: f32) -> (P2, P2) {
        sim.patrol_roads
            .iter()
            .flat_map(|r| r.windows(2))
            .filter(|w| w[0].dist(w[1]) > len + 2.0)
            .map(|w| (w[0], w[0].lerp(w[1], len / w[0].dist(w[1]))))
            .find(|(a, b)| heihe().ground.clear_between(&sim.interiors, *a, 0, *b, 0, Kind::Shot))
            .unwrap_or_else(|| panic!("no open road of {len} m"))
    }

    /// The share of shots that hit a man in the open at a distance.
    fn hits(w: PrimaryWeapon, dist: f32, gap_s: f32, walking: bool, n: u32) -> f32 {
        let h = heihe();
        let mut sim = WorldSim::new(&h.city);
        let (a, b) = open_road(&sim, dist);
        sim.player_at = a;
        one_man(&mut sim, b);
        sim.inv.unlock_primary(w);
        sim.inv.active_primary = w;
        let mut out = TickOutput::default();
        let mut hit = 0;
        for _ in 0..n {
            sim.player_gait = if walking { Gait::Walk } else { Gait::Still };
            sim.settle_aim(gap_s);
            let before = sim.squads[0].men[0].hp;
            sim.fire_gun(&h.ground, &h.forces, Light::NightDark, b, None, &mut out);
            sim.flashlight_on = true;
            for _ in 0..20 {
                sim.step_rounds(&h.forces, 0.05, &mut out);
            }
            assert!(sim.rounds.is_empty());
            hit += u32::from(sim.squads[0].men[0].hp < before);
        }
        hit as f32 / n as f32
    }

    #[test]
    fn a_settled_shot_hits_more_than_a_burst_and_a_burst_more_than_a_walk() {
        println!("share of shots that hit a man in the open (one second between / held down / walking; the old table still)");
        for w in [PrimaryWeapon::Qbz191, PrimaryWeapon::Ak74m, PrimaryWeapon::Qbu191, PrimaryWeapon::Pkm, PrimaryWeapon::Saiga12] {
            for d in [10.0, 20.0, 40.0, 60.0] {
                if d > w.range() {
                    continue;
                }
                let settled = hits(w, d, 2.0, false, 300);
                let held = hits(w, d, w.cooldown(), false, 300);
                let walk = hits(w, d, w.cooldown(), true, 300);
                println!("{w:?} {d:>3} m: {settled:.2} / {held:.2} / {walk:.2}; {:.2}", heihe().forces.hit_chance(d));
                assert!(settled + 0.05 >= held && held + 0.05 >= walk, "{w:?} at {d}");
                if w == PrimaryWeapon::Ak74m && d == 20.0 {
                    assert!(settled > 0.75, "{settled}");
                    assert!(walk < 0.7, "{walk}");
                }
            }
        }
    }

    #[test]
    fn a_shot_goes_out_by_the_window_and_not_through_the_wall_you_stand_behind() {
        let h = heihe();
        let mut sim = WorldSim::new(&h.city);
        // A room on open ground with a stretch of front wall beside its window.
        let (room, win, wall, man) = (0..sim.interiors.len())
            .find_map(|i| {
                let r = &sim.interiors[i];
                let w = r.windows.first()?;
                let win = (w.u_a + w.u_b) * 0.5;
                let man = r.to_world(win, -20.0);
                let wall = crate::walls::cells(r, Side::Left).into_iter().find(|c| c.lo > 1.0 && c.hi < r.split_v)?;
                (!w.boarded
                    && h.ground.trace(&sim.interiors, Spot::on_floor(r.to_world(win, 0.9), 0, MUZZLE_M), Spot::new(man, 1.2)).clear(Kind::Shot))
                .then_some((i, win, (wall.lo + wall.hi) * 0.5, man))
            })
            .expect("a window on open ground");
        one_man(&mut sim, man);
        sim.active_interior = Some(room);
        sim.inv.unlock_primary(PrimaryWeapon::Qbz191);
        sim.inv.active_primary = PrimaryWeapon::Qbz191;
        sim.interiors[room].curtains_closed = true;
        let r = sim.interiors[room].clone();
        let mut out = TickOutput::default();

        // At the side wall, aiming through it.
        sim.player_at = r.to_world(-r.half_w + 0.5, wall);
        let through = r.to_world(-r.half_w - 12.0, wall);
        let a = sim.aim(&h.ground, &h.forces, Light::NightLit, through, None, false);
        assert!(matches!(a.bar, Some((Bar::Wall, _))), "{:?}", a.bar);
        sim.fire_gun(&h.ground, &h.forces, Light::NightLit, through, None, &mut out);
        sim.step_rounds(&h.forces, 0.1, &mut out);
        assert!(sim.subtitle_zh.contains("墙挡着"), "{}", sim.subtitle_zh);
        assert!(out.impacts.iter().any(|i| i.kind == ImpactKind::Brick), "the round marks the wall");
        let inside = out.impacts[0].at;
        assert!(r.contains_padded(P2::new(inside[0], -inside[2]), 0.1), "and stays in the room");

        // At the window: the curtain opens, the pane goes, he is hit.
        out = TickOutput::default();
        sim.player_at = r.to_world(win, 0.9);
        sim.player_gait = Gait::Still;
        sim.settle_aim(5.0);
        assert!(sim.gun_rests(), "the sill is there");
        assert!(sim.player_spread(Light::NightLit) < 0.004);
        let a = sim.aim(&h.ground, &h.forces, Light::NightLit, man, None, false);
        assert!(a.bar.is_none(), "{:?}", a.bar);
        let before = sim.squads[0].men[0].hp;
        sim.fire_gun(&h.ground, &h.forces, Light::NightLit, man, None, &mut out);
        assert_eq!(sim.squads[0].men[0].hp, before, "it has not got there yet");
        sim.step_rounds(&h.forces, 0.1, &mut out);
        assert!(sim.squads[0].men[0].hp < before);
        assert!(!sim.interiors[room].curtains_closed && sim.interiors[room].windows[0].broken);
        assert_eq!(out.tracers.iter().filter(|t| t.muzzle).count(), 1);
    }

    #[test]
    fn a_rocket_is_not_fired_into_your_own_wall_and_its_back_blast_wants_room() {
        let h = heihe();
        let mut sim = WorldSim::new(&h.city);
        let home = sim.interiors.iter().position(|i| i.kind == InteriorKind::PlayerHome).unwrap();
        let r = sim.interiors[home].clone();
        sim.active_interior = Some(home);
        sim.inv.active_at = AtWeapon::Pf98;
        sim.inv.pf98 = 3;
        sim.inv.rpg = 0;
        let mut out = TickOutput::default();
        let c = crate::walls::cells(&r, Side::Left).into_iter().find(|c| c.lo > 1.0).unwrap();
        sim.player_at = r.to_world(-r.half_w + 0.6, (c.lo + c.hi) * 0.5);
        let side = r.to_world(-r.half_w - 30.0, (c.lo + c.hi) * 0.5);
        assert!(!sim.fire_rocket(&h.ground, &h.forces, Light::NightLit, side, None, &mut out));
        assert_eq!(sim.inv.pf98, 3, "it is still there");
        assert!(sim.rounds.is_empty());

        // Out of the window with the back wall of the room behind: PF-98's manual
        // wants more than a flat has.
        let w = &r.windows[0];
        let u = (w.u_a + w.u_b) * 0.5;
        sim.interiors[home].curtains_closed = false;
        sim.player_at = r.to_world(u, 0.9);
        let street = r.to_world(u, -40.0);
        let a = sim.aim(&h.ground, &h.forces, Light::NightLit, street, None, true);
        if a.bar.is_none_or(|(b, _)| b == Bar::Other) {
            assert!(a.back_hp > 0.0, "{a:?}");
            let hp = sim.body.hp;
            assert!(sim.fire_rocket(&h.ground, &h.forces, Light::NightLit, street, None, &mut out));
            assert!(sim.body.hp < hp);
        }

        // In the street there is room behind, and it takes its time to get there.
        let (a, b) = open_road(&sim, 60.0);
        sim.active_interior = None;
        sim.rounds.clear();
        sim.player_at = a;
        let hp = sim.body.hp;
        assert!(sim.fire_rocket(&h.ground, &h.forces, Light::NightLit, b, None, &mut out));
        assert_eq!(sim.body.hp, hp);
        let mut t = 0.0;
        while !sim.rounds.is_empty() {
            sim.step_rounds(&h.forces, 0.02, &mut out);
            t += 0.02;
        }
        assert!((0.15..1.0).contains(&t), "60 m in {t} s");
        assert!(out.explosions.iter().any(|e| e.at.dist(b) < 6.0), "{:?}", out.explosions);
    }

    #[test]
    fn every_post_in_a_room_can_shoot_out() {
        let h = heihe();
        let sim = WorldSim::new(&h.city);
        let (mut posts, mut blind) = (0, 0);
        for r in &sim.interiors {
            for floor in 0..r.num_floors.max(1) {
                for p in r.posts(floor) {
                    let (u, v) = r.to_local(p);
                    // The third one of a wide shop is by the inner door.
                    if v > 1.6 {
                        continue;
                    }
                    posts += 1;
                    // Any direction out over a right angle and a bit.
                    let out = (-6..=6).any(|k| {
                        let far = r.to_world(u + k as f32, -(v + 5.0));
                        let tr = h.ground.trace(&sim.interiors, Spot::on_floor(p, floor, MUZZLE_M), Spot::on_floor(far, floor, MUZZLE_M));
                        !tr.met.iter().any(|m| m.room.is_some() && matches!(m.thing, Thing::Wall { .. } | Thing::Sill { .. } | Thing::Slab { .. }))
                    });
                    blind += u32::from(!out);
                }
            }
        }
        println!("{posts} posts, {blind} of them see nothing");
        assert!(posts > 400);
        assert!((blind as f32) < posts as f32 * 0.02, "{blind} of {posts}");
    }
}
