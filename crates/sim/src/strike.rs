//! What a hit does to a vehicle. Part of `survival` (it works on the world's own
//! vehicles); the plates, the charges and their numbers are crate::armour and
//! data/armour.json.
//!
//! A vehicle has its strength (`hp`) and what is broken in it (`armour::Hurt`). A
//! hit that goes in takes a share of the strength and rolls for what is behind the
//! plate it went through: the ammunition, a fire, the drive, the gun, the turret's
//! motor, the crew. Most vehicles end one of three ways: the ammunition goes, they
//! burn, or the crew leaves one that will not move.

use super::*;
use crate::armour::{self, Bay, Charge, Ending, Face, Hit, Meets, Part};
use crate::ballistics::{Load, Round};
use crate::shot::Spot;

fn after(key: &str) -> f32 {
    armour::get().num("after", key)
}

fn weapon(key: &str) -> f32 {
    armour::get().num("weapon", key)
}

impl WorldSim {
    fn live_vehicle(&self, id: u32) -> Option<usize> {
        self.tanks.iter().position(|t| t.id == id && t.hp > 0.0 && t.hurt.ended.is_none())
    }

    fn roll(&mut self, p: f32) -> bool {
        p > 0.0 && self.next_rand(201) < p
    }

    /// Something that goes through plate, on a vehicle. `tell`: the player did it and
    /// is told where it hit and what it did. True when it went in.
    pub(super) fn charge_on_vehicle(&mut self, id: u32, hit: Hit, c: Charge, tell: bool) -> bool {
        let Some(i) = self.live_vehicle(id) else { return false };
        let kind = self.tanks[i].kind;
        let rolls = [self.next_rand(202), self.next_rand(203), self.next_rand(204)];
        let (met, blocks) = armour::meets(kind, &hit, c, self.tanks[i].hurt.blocks[hit.blocks()], rolls);
        if blocks {
            let n = &mut self.tanks[i].hurt.blocks[hit.blocks()];
            *n = n.saturating_add(1);
        }
        // A rocket or a tank's shot against a burst from a 30 mm gun.
        let big = !c.solid || c.mm >= 150.0;
        let mut what: Vec<&'static str> = Vec::new();
        if hit.part == Part::Gear && big && !self.tanks[i].hurt.stopped && self.roll(after("gear_stop_p")) {
            self.stop_vehicle(i, true);
            what.push(if armour::shape(kind).wheels { "轮子打掉了，动不了" } else { "履带断了，动不了" });
        }
        let max = kind.max_hp();
        if let Meets::Through(spare) = met {
            let zone = hit.zone();
            let much = (spare / 600.0).clamp(0.0, 1.0);
            let s = if big { 1.0 } else { after("small_mul") };
            let loss = if !big {
                after("small_hp")
            } else {
                after(if kind.is_heavy_armor() { "through_hp" } else { "light_hp" }) + after("left_hp") * much
            };
            self.tanks[i].hp -= max * loss;
            let p = |key: &str| after(&format!("{zone}_{key}_p")) * s;
            let (ammo, fire, stop, gun, drive, crew) = (p("ammo"), p("fire"), p("stop"), p("gun"), p("drive"), p("crew"));
            let ammo = if kind.is_thermobaric() && hit.part == Part::Turret {
                after("rocket_box_p") * s
            } else if kind.is_heavy_armor() {
                ammo * armour::ammo_mul(kind) * (1.0 + after("left_ammo_mul") * much)
            } else {
                armour::lost_p(kind) * s
            };
            if self.roll(ammo) {
                self.tanks[i].hurt.ended = Some(if kind.is_heavy_armor() { Ending::Ammo } else { Ending::Broken });
            }
            if self.roll(fire) {
                self.set_alight(i);
                what.push(if hit.bay == Bay::Engine { "动力舱起火" } else { "车里起火" });
            }
            if !self.tanks[i].hurt.stopped && self.roll(stop) {
                self.stop_vehicle(i, false);
                what.push("开不动了");
            }
            if !self.tanks[i].hurt.gun_out && self.roll(gun) {
                self.tanks[i].hurt.gun_out = true;
                what.push("炮打坏了");
            }
            if !self.tanks[i].hurt.drive_out && self.roll(drive) {
                self.tanks[i].hurt.drive_out = true;
                what.push("炮塔卡住了");
            }
            let men = armour::crew(kind).saturating_sub(self.tanks[i].hurt.crew_lost);
            let lost = (0..men).filter(|_| self.roll(crew)).count() as u8;
            if lost > 0 {
                self.lose_crew(i, lost, hit.part == Part::Turret || hit.bay == Bay::Fight);
                what.push("车组有伤亡");
            }
            // A crew that stayed after the last one thinks again.
            self.tanks[i].hurt.steady = false;
        } else if big {
            self.tanks[i].hp -= max * after("stopped_hp");
            if self.roll(after("sights_stopped_p")) {
                self.blind_vehicle(i);
                what.push("观瞄设备震坏了");
            }
        }
        self.crew_thinks(i);
        if tell {
            let (zh, en) = match met {
                Meets::Through(_) => ("打穿了", "it went in"),
                Meets::Plate => ("没打穿", "the plate held"),
                Meets::Blocks => ("被反应装甲挡住了", "reactive armour stopped it"),
                Meets::Bars => ("撞碎在格栅上", "it broke up on the bars"),
            };
            let mut line = format!("命中 {} 的{}：{zh}", kind.label(), hit.zh());
            for w in &what {
                line.push('，');
                line.push_str(w);
            }
            line.push('。');
            self.say(&line, &format!("Hit: {en}."));
        }
        matches!(met, Meets::Through(_))
    }

    fn stop_vehicle(&mut self, i: usize, track: bool) {
        let h = &mut self.tanks[i].hurt;
        h.stopped = true;
        h.track |= track;
    }

    fn blind_vehicle(&mut self, i: usize) {
        let h = &mut self.tanks[i].hurt;
        h.blind_s = h.blind_s.max(after("blind_s"));
    }

    fn set_alight(&mut self, i: usize) {
        if self.tanks[i].hurt.fire_s > 0.0 {
            return;
        }
        let out = self.roll(after("put_out_p"));
        let h = &mut self.tanks[i].hurt;
        h.fire_s = after("burn_s") * if out { 0.35 } else { 1.0 };
        h.doused = out;
    }

    fn lose_crew(&mut self, i: usize, n: u8, gunner: bool) {
        let all = armour::crew(self.tanks[i].kind);
        let h = &mut self.tanks[i].hurt;
        h.crew_lost = (h.crew_lost + n).min(all);
        // The others move over: the gun or the wheel is empty for a while.
        if gunner {
            h.gunner_s = after("driver_s");
        } else {
            h.driver_s = after("driver_s");
        }
        if h.crew_lost >= all && h.ended.is_none() {
            h.ended = Some(Ending::Left);
        }
    }

    /// A crew in something that will not move, burns or cannot shoot leaves it or
    /// makes up its mind to stay.
    fn crew_thinks(&mut self, i: usize) {
        let h = &self.tanks[i].hurt;
        if h.steady || h.bail_s > 0.0 || h.ended.is_some() || !(h.stopped || h.gun_out || h.fire_s > 0.0) {
            return;
        }
        if self.roll(after("bail_p")) {
            let r = self.next_rand(205);
            let (lo, hi) = (after("bail_low_s"), after("bail_high_s"));
            self.tanks[i].hurt.bail_s = lo + (hi - lo) * r;
        } else {
            self.tanks[i].hurt.steady = true;
        }
    }

    /// The player's rocket on a vehicle.
    pub(super) fn rocket_on_vehicle(&mut self, id: u32, hit: Hit, w: AtWeapon, out: &mut TickOutput) {
        out.tank_cannon = true;
        if let Some(c) = armour::rocket_charge(Load::of_at(w).key()) {
            self.charge_on_vehicle(id, hit, c, true);
            return;
        }
        // Blast and heat: the end of a light vehicle, a fright for a tank.
        let Some(i) = self.live_vehicle(id) else { return };
        let kind = self.tanks[i].kind;
        if !kind.is_heavy_armor() {
            if self.roll(weapon("shmel_light_lost_p")) {
                self.tanks[i].hurt.ended = Some(Ending::Burnt);
            } else {
                self.tanks[i].hp -= kind.max_hp() * after("light_hp");
                self.set_alight(i);
            }
        } else {
            self.tanks[i].hp -= kind.max_hp() * after("blast_heavy_hp");
            self.blind_vehicle(i);
            let fire = self.roll(weapon("shmel_fire_p"));
            if fire {
                self.set_alight(i);
            }
            self.crew_thinks(i);
            let more = if fire { "，动力舱起火" } else { "" };
            self.say(
                &format!("温压弹炸在 {} 的{}：装甲没破，车组一时看不见了{more}。", kind.label(), hit.zh()),
                "Thermobaric hit: the armour holds, the crew is blinded.",
            );
        }
    }

    /// A bullet on a vehicle: glass, tyres, a gunner in an open hatch. Plate stops it.
    pub(super) fn bullet_on_vehicle(&mut self, id: u32, hit: Hit, r: &Round, _out: &mut TickOutput) {
        let Some(i) = self.live_vehicle(id) else { return };
        let kind = self.tanks[i].kind;
        let shape = armour::shape(kind);
        let label = kind.label();
        if hit.part == Part::Turret && armour::open_gunner(kind) {
            if self.roll(after("gunner_hit_p")) {
                self.lose_crew(i, 1, true);
                self.say(&format!("{label} 的车顶机枪手倒下了，要等别人接上去。"), "The gunner in the hatch is down.");
            }
            return;
        }
        if hit.part == Part::Gear && shape.wheels {
            let h = &mut self.tanks[i].hurt;
            if h.tyres < 8 {
                h.tyres += 1;
                if h.tyres == 1 || h.tyres == 4 {
                    self.say(&format!("打瘪了 {label} 的轮胎，它跑不快了。"), "A tyre is holed: it slows down.");
                }
            }
            return;
        }
        let glass = hit.part == Part::Turret || matches!(hit.face, Face::Front);
        if glass && self.tanks[i].hurt.blind_s <= 0.0 && self.roll(after("sights_bullet_p")) {
            self.blind_vehicle(i);
            self.say(&format!("打碎了 {label} 的观察镜，车组一时看不见你。"), "Its sights are broken: the crew is blind for a while.");
            return;
        }
        // Ball against plate, by what it has left at this distance.
        let mm = weapon(&format!("{}_mm", r.load.key())) * (r.load.energy(r.gone) / r.load.energy(100.0)).powf(0.75);
        if self.charge_on_vehicle(id, hit, Charge { mm, solid: true, tandem: false }, false) {
            return;
        }
        if self.subtitle_ttl < 6.0 {
            if kind.is_heavy_armor() {
                self.say(
                    &format!("子弹在 {label} 的装甲上弹开了。用火箭筒打侧面、履带或车尾，或从楼上打顶部。"),
                    "Bullets bounce off. Rockets at the side, the tracks or the tail, or from above.",
                );
            } else {
                self.say(&format!("子弹打不穿 {label} 的装甲，打轮胎、观察镜或车顶的机枪手。"), "Bullets do not go in: tyres, glass, the gunner.");
            }
        }
    }

    /// A vehicle's gun at another vehicle: where on it the round lands, and what it
    /// does. False when it goes past.
    pub(super) fn shell_on_vehicle(&mut self, shooter: VehicleKind, from: P2, id: u32, out: &mut TickOutput) -> Option<Spot> {
        let i = self.live_vehicle(id)?;
        let key = shooter.key();
        let t = armour::get();
        let (mm, solid) = match t.maybe("weapon", &format!("{key}_ke")) {
            Some(mm) => (mm, true),
            None => (weapon(&format!("{key}_ce")), false),
        };
        let err = weapon("aim_err_m");
        let (gx, gy) = {
            let a = self.next_rand(206);
            let b = self.next_rand(207);
            crate::ballistics::scatter(a, b)
        };
        let v = &self.tanks[i];
        let d = v.at.sub(from).norm();
        let aim = Spot::new(v.at.add(P2::new(-d.y, d.x).mul(gx * err)), (1.1 + gy * err).max(0.25));
        let muzzle = Spot::new(from, 1.9);
        // On through it, so that a shot at the near side still has a far end.
        let end = muzzle.lerp(aim, 1.0 + 5.0 / from.dist(v.at).max(5.0));
        let hit = armour::ray(v.kind, v.at, v.hull_yaw, v.turret_yaw, muzzle, end)?;
        let at = muzzle.lerp(end, hit.t);
        if mm <= 0.0 {
            return Some(at);
        }
        out.impacts.push(ImpactFx { at: at.world(), back: d.mul(-1.0), kind: ImpactKind::Steel });
        self.charge_on_vehicle(id, hit, Charge { mm, solid, tandem: false }, false);
        Some(at)
    }

    /// A petrol bottle breaking at `drop`. True when it was on a vehicle.
    pub(super) fn bottle_on_vehicle(&mut self, drop: P2, from_above: bool) -> Option<u32> {
        let on = |t: &TankUnit, slack: f32| {
            let s = armour::shape(t.kind).hull;
            let v = drop.sub(t.at);
            let (sin, cos) = t.hull_yaw.sin_cos();
            let (x, z) = (v.x * sin - v.y * cos, v.x * cos + v.y * sin);
            (x.abs() <= s.x + slack && z >= s.z0 - slack && z <= s.z1 + slack).then_some(z)
        };
        let i = self.tanks.iter().position(|t| t.hp > 0.0 && t.faction == Faction::Russia && on(t, 0.9).is_some())?;
        let (id, kind) = (self.tanks[i].id, self.tanks[i].kind);
        let z = on(&self.tanks[i], 0.9).unwrap_or(0.0);
        let shape = armour::shape(kind);
        let on_engine = if shape.engine_front { z > 0.8 } else { z < -0.8 };
        let label = kind.label();
        let deck = kind.is_heavy_armor() && (from_above || on_engine);
        let p = if deck { after("petrol_deck_p") } else if kind.is_heavy_armor() { 0.0 } else { after("petrol_light_p") };
        if self.roll(p) {
            self.set_alight(i);
            self.tanks[i].hurt.steady = false;
            self.crew_thinks(i);
            self.say(&format!("火顺着 {label} 的发动机舱烧进去了！"), "The engine has caught fire!");
        } else if self.roll(after("petrol_blind_p")) {
            self.blind_vehicle(i);
            self.say(&format!("燃烧瓶在 {label} 上烧着，车组被火和烟挡住了视线。"), "Burning petrol blinds the crew.");
        } else {
            self.say(&format!("燃烧瓶在 {label} 上烧了一阵，没烧进去。往发动机盖上扔。"), "The petrol burns off the armour: aim for the engine deck.");
        }
        Some(id)
    }

    /// A blast beside vehicles: splinters and pressure for the light ones, a big shell
    /// for sights and tracks, and one that lands on the roof goes in.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn blast_on_vehicles(&mut self, at: P2, radius: f32, raw_dmg: f32, structural_dmg: f32, friendly: bool, struck: Option<u32>) {
        // Petrol, a hand grenade's splinters: nothing that breaks steel.
        if structural_dmg < 60.0 {
            return;
        }
        let foe = if friendly { Faction::Russia } else { Faction::Pla };
        let near: Vec<(u32, f32)> = self
            .tanks
            .iter()
            .filter(|t| t.hp > 0.0 && t.faction == foe && Some(t.id) != struck && t.at.dist(at) <= radius)
            .map(|t| (t.id, t.at.dist(at)))
            .collect();
        let big = structural_dmg >= 180.0;
        for (id, d) in near {
            let Some(i) = self.live_vehicle(id) else { continue };
            let kind = self.tanks[i].kind;
            // From the side of it, not its middle.
            let close = (1.0 - (d - 1.8).max(0.0) / radius.max(1.0)).clamp(0.0, 1.0);
            if big && d < 1.8 {
                self.charge_on_vehicle(id, Hit::roof(), Charge { mm: weapon("he_big_mm"), solid: true, tandem: false }, false);
            }
            let Some(i) = self.live_vehicle(id) else { continue };
            if kind.is_heavy_armor() {
                if !big {
                    continue;
                }
                self.tanks[i].hp -= kind.max_hp() * after("blast_heavy_hp") * close;
            } else {
                self.tanks[i].hp -= raw_dmg * after("blast_light_mul") * close;
            }
            if big {
                if self.roll(after("sights_he_p") * close) {
                    self.blind_vehicle(i);
                }
                if self.roll(after("track_he_p") * close) {
                    self.stop_vehicle(i, true);
                }
                self.crew_thinks(i);
            }
        }
    }

    /// Fires, empty seats and crews making up their minds, one step on.
    pub(super) fn step_hurt(&mut self, dt: f32) {
        for t in &mut self.tanks {
            let h = &mut t.hurt;
            h.blind_s = (h.blind_s - dt).max(0.0);
            h.driver_s = (h.driver_s - dt).max(0.0);
            h.gunner_s = (h.gunner_s - dt).max(0.0);
            if h.fire_s > 0.0 {
                h.fire_s -= dt;
                if h.fire_s <= 0.0 {
                    h.fire_s = 0.0;
                    if h.doused {
                        h.doused = false;
                        t.hp -= t.kind.max_hp() * 0.12;
                    } else if h.ended.is_none() {
                        h.ended = Some(Ending::Burnt);
                    }
                }
            }
            if h.bail_s > 0.0 {
                h.bail_s -= dt;
                if h.bail_s <= 0.0 && h.ended.is_none() {
                    // A burning one burns out behind them.
                    h.ended = Some(if h.fire_s > 0.0 && !h.doused { Ending::Burnt } else { Ending::Left });
                }
            }
        }
    }

    /// Vehicles that are finished become wrecks, each in its own way.
    pub(super) fn bury_vehicles(&mut self, out: &mut TickOutput) {
        while let Some(i) = self.tanks.iter().position(|t| t.hp <= 0.0 || t.hurt.ended.is_some()) {
            let dead = self.tanks.remove(i);
            let (kind, at) = (dead.kind, dead.at);
            let end = dead.hurt.ended.unwrap_or_default();
            self.push_wreck(dead, end);
            let boom = match end {
                Ending::Ammo => 9.5,
                Ending::Broken => 7.5,
                Ending::Burnt => 5.0,
                Ending::Left => 0.0,
            };
            if boom > 0.0 {
                out.explosions.push(ExplosionFx { at, radius: boom, h: 1.2 });
                out.tank_cannon |= end == Ending::Ammo;
            }
            let label = kind.label();
            if kind.faction() != Faction::Russia {
                self.say(&format!("一辆我方{label}被打掉了！"), "PLA vehicle lost!");
                continue;
            }
            self.inv.scrap += 6;
            self.inv.ammo += 12;
            if kind.is_thermobaric() && end != Ending::Left {
                self.rockets_cook_off(at, out);
                continue;
            }
            let (zh, en) = match end {
                Ending::Ammo => (format!("{label}的弹药殉爆，炮塔飞了出去！"), "Its ammunition went up!"),
                Ending::Burnt => (format!("{label}烧毁了！"), "It burned out!"),
                Ending::Left => (format!("{label}的车组弃车跑了！"), "The crew has left it!"),
                Ending::Broken => (format!("击毁一辆俄军{label}！"), "Russian armoured vehicle knocked out!"),
            };
            self.say(&format!("{zh}（废铁×6、弹药×12）"), en);
        }
    }

    fn rockets_cook_off(&mut self, at: P2, out: &mut TickOutput) {
        out.explosions.push(ExplosionFx { at, radius: 12.0, h: 1.2 });
        out.tank_cannon = true;
        self.blast_rooms(at, 0, 11.5, 260.0, 1.0, out);
        for gi in 0..self.squads.len() {
            for si in 0..self.squads[gi].men.len() {
                if self.squads[gi].men[si].at.dist(at) <= 11.0 {
                    self.damage_soldier(gi, si, 140.0);
                }
            }
        }
        self.say("TOS-1A「喷火坦克」殉爆！温压弹药库发生惊天连环爆炸！", "TOS-1A catastrophic ammunition cook-off!");
    }
}

#[cfg(test)]
mod tests {
    use super::super::rounds::tests::open_road;
    use super::*;
    use crate::walls::tests::heihe;

    fn with_vehicle(kind: VehicleKind) -> WorldSim {
        let h = heihe();
        let mut sim = WorldSim::new(&h.city);
        sim.spawn_wait = 1.0e9;
        sim.tank_wave_mask = u16::MAX;
        let (a, b) = open_road(&sim, 40.0);
        sim.player_at = a;
        sim.spawn_tank_wave_at(kind, b, &h.forces);
        let d = a.sub(b);
        let t = &mut sim.tanks[0];
        t.at = b;
        t.waypoints.clear();
        t.hull_yaw = d.y.atan2(d.x);
        t.turret_yaw = t.hull_yaw;
        sim
    }

    fn face(part: Part, face: Face, bay: Bay) -> Hit {
        Hit { t: 0.5, part, face, bay, cos: 1.0 }
    }

    /// How many hits on one place it takes before the vehicle is out of the fight
    /// (a wreck, or stopped with its gun out), and before it is gone.
    fn hits_to_stop(kind: VehicleKind, hit: Hit, w: AtWeapon, n: u32) -> (f32, f32) {
        let mut sim = with_vehicle(kind);
        let fresh = sim.tanks[0].clone();
        let mut out = TickOutput::default();
        let (mut fight, mut gone) = (0, 0);
        for _ in 0..n {
            sim.tanks = vec![fresh.clone()];
            sim.wrecks.clear();
            let mut out_of_it = false;
            for k in 1..=40 {
                sim.rocket_on_vehicle(fresh.id, hit, w, &mut out);
                // Ten seconds between rockets: fires burn, crews leave.
                for _ in 0..10 {
                    sim.step_hurt(1.0);
                }
                sim.bury_vehicles(&mut out);
                let dead = sim.tanks.is_empty();
                let toothless = dead || sim.tanks[0].hurt.gun_out;
                if !out_of_it {
                    fight += 1;
                    out_of_it = toothless;
                }
                gone += 1;
                if dead {
                    break;
                }
                assert!(k < 40, "{kind:?} {hit:?} {w:?}: forty rockets and still there");
            }
            out = TickOutput::default();
        }
        (fight as f32 / n as f32, gone as f32 / n as f32)
    }

    #[test]
    fn where_a_rocket_hits_decides_how_many_it_takes() {
        let places = [
            ("front", face(Part::Hull, Face::Front, Bay::Driver)),
            ("side", face(Part::Hull, Face::Side, Bay::Fight)),
            ("wheels", Hit::track()),
            ("rear", face(Part::Hull, Face::Rear, Bay::Engine)),
            ("deck", Hit::deck()),
            ("roof", Hit::roof()),
        ];
        println!("hits on one place before the vehicle is lost");
        let mut at = std::collections::HashMap::new();
        for kind in [VehicleKind::T72B3, VehicleKind::T90M, VehicleKind::T62M, VehicleKind::Btr82A, VehicleKind::Bmp3] {
            for w in [AtWeapon::Rpg7, AtWeapon::Pf98, AtWeapon::Hj12] {
                let row: Vec<String> = places
                    .iter()
                    .map(|(name, hit)| {
                        let (_, gone) = hits_to_stop(kind, *hit, w, 120);
                        at.insert((kind, w, *name), gone);
                        format!("{name} {gone:.1}")
                    })
                    .collect();
                println!("{kind:?} {w:?}: {}", row.join(", "));
            }
        }
        let n = |k, w, p| at[&(k, w, p)];
        use AtWeapon::*;
        use VehicleKind::*;
        assert!(n(T72B3, Rpg7, "front") > 2.0 * n(T72B3, Rpg7, "wheels"), "the front is the wrong place for an RPG-7");
        assert!(n(T90M, Pf98, "front") > n(T90M, Pf98, "side"));
        assert!((1.0..3.5).contains(&n(T72B3, Hj12, "roof")), "{}", n(T72B3, Hj12, "roof"));
        assert!(n(T72B3, Rpg7, "wheels") < 4.5, "{}", n(T72B3, Rpg7, "wheels"));
        assert!(n(Btr82A, Rpg7, "side") < 2.0, "{}", n(Btr82A, Rpg7, "side"));
    }

    #[test]
    fn a_stopped_vehicle_stays_put_and_a_blind_one_does_not_shoot() {
        let h = heihe();
        let mut sim = with_vehicle(VehicleKind::Btr82A);
        sim.hour = hm(18, 30);
        sim.gunfire_reveal_timer = 1.0e6;
        sim.under_fire_for = 1.0e6;
        // Blind, it does not find you though you stand in the open before it.
        sim.tanks[0].hurt.blind_s = 1.0e6;
        sim.tanks[0].hurt.steady = true;
        let shots = |sim: &mut WorldSim, s: f32| {
            let mut n = 0;
            for _ in 0..(s / 0.1) as u32 {
                sim.body.hp = 100.0;
                sim.dead = false;
                sim.under_fire_for = 10.0;
                sim.gunfire_reveal_timer = 10.0;
                let out = sim.tick(&h.city, &h.ground, &h.forces, &SimInput::default(), 0.1);
                n += out.tracers.iter().filter(|t| t.muzzle && !t.friendly).count();
            }
            n
        };
        assert_eq!(shots(&mut sim, 12.0), 0);
        sim.tanks[0].hurt.blind_s = 0.0;
        assert!(shots(&mut sim, 12.0) > 0, "with its sights back it shoots");

        // On the road with its track off.
        let mut sim = with_vehicle(VehicleKind::T72B3);
        sim.player_at = P2::new(0.0, -2000.0);
        let (a, b) = open_road(&sim, 40.0);
        for stopped in [false, true] {
            sim.tanks[0].at = a;
            sim.tanks[0].waypoints = vec![a, b];
            sim.tanks[0].wp_idx = 1;
            sim.tanks[0].hurt.stopped = stopped;
            sim.tanks[0].hurt.steady = true;
            let mut out = TickOutput::default();
            for _ in 0..40 {
                sim.step_tanks(&h.city, &h.ground, &h.forces, Light::NightDark, 0.1, &mut out);
            }
            assert_eq!(sim.tanks[0].at.dist(a) > 2.0, !stopped, "stopped {stopped}: {}", sim.tanks[0].at.dist(a));
        }
    }

    #[test]
    fn bullets_do_not_hurt_armour_but_holed_tyres_slow_it() {
        let h = heihe();
        for (kind, w) in [(VehicleKind::T72B3, PrimaryWeapon::Qbu191), (VehicleKind::Btr82A, PrimaryWeapon::Pkm)] {
            let mut sim = with_vehicle(kind);
            sim.inv.unlock_primary(w);
            sim.inv.active_primary = w;
            let hp = sim.tanks[0].hp;
            let at = sim.tanks[0].at;
            // Side on.
            sim.tanks[0].hull_yaw += std::f32::consts::FRAC_PI_2;
            let mut out = TickOutput::default();
            for _ in 0..120 {
                sim.player_gait = Gait::Still;
                sim.settle_aim(2.0);
                sim.fire_gun(&h.ground, &h.forces, Light::NightLit, at, Some(0.35), &mut out);
                for _ in 0..4 {
                    sim.step_rounds(&h.forces, 0.05, &mut out);
                }
            }
            assert_eq!(sim.tanks[0].hp, hp, "{kind:?}");
            assert!(out.impacts.iter().any(|i| i.kind == ImpactKind::Steel), "sparks");
            assert_eq!(sim.tanks[0].hurt.tyres > 0, kind == VehicleKind::Btr82A, "{:?}", sim.tanks[0].hurt);
        }
    }

    #[test]
    fn a_crew_that_cannot_move_leaves_and_the_wreck_says_how_it_ended() {
        let mut sim = with_vehicle(VehicleKind::T72B3);
        let fresh = sim.tanks[0].clone();
        let mut out = TickOutput::default();
        let (mut left, mut stayed) = (0, 0);
        for _ in 0..100 {
            sim.tanks = vec![fresh.clone()];
            sim.wrecks.clear();
            sim.stop_vehicle(0, true);
            sim.crew_thinks(0);
            for _ in 0..60 {
                sim.step_hurt(1.0);
            }
            sim.bury_vehicles(&mut out);
            if let Some(w) = sim.wrecks.first() {
                assert_eq!(w.ending, Ending::Left);
                assert_eq!(w.smoke_ttl, 0.0, "it stands there whole");
                left += 1;
            } else {
                stayed += 1;
            }
        }
        assert!(left > 50 && stayed > 10, "{left} left, {stayed} stayed");
        // A fire nobody puts out burns it down.
        sim.tanks = vec![fresh.clone()];
        sim.wrecks.clear();
        sim.tanks[0].hurt.fire_s = 5.0;
        for _ in 0..6 {
            sim.step_hurt(1.0);
        }
        sim.bury_vehicles(&mut out);
        assert_eq!(sim.wrecks[0].ending, Ending::Burnt);
    }

    #[test]
    fn rounds_in_the_air_and_hurt_vehicles_are_saved() {
        let h = heihe();
        let mut sim = with_vehicle(VehicleKind::T90M);
        sim.inv.active_at = AtWeapon::Hj12;
        sim.inv.hj12 = 1;
        let at = sim.tanks[0].at;
        let mut out = TickOutput::default();
        assert!(sim.fire_rocket(&h.ground, &h.forces, Light::NightLit, at, None, &mut out));
        sim.step_rounds(&h.forces, 0.1, &mut out);
        sim.tanks[0].hurt = armour::Hurt { stopped: true, track: true, crew_lost: 1, ..Default::default() };
        let text = serde_json::to_string(&sim).unwrap();
        let back: WorldSim = serde_json::from_str(&text).unwrap();
        assert_eq!(back.rounds.len(), 1);
        assert_eq!(back.rounds[0].gone, sim.rounds[0].gone);
        assert_eq!(back.tanks[0].hurt, sim.tanks[0].hurt);
        // An older save has neither.
        let mut v: serde_json::Value = serde_json::from_str(&text).unwrap();
        v.as_object_mut().unwrap().remove("rounds");
        v.as_object_mut().unwrap().remove("player_sway");
        v["tanks"][0].as_object_mut().unwrap().remove("hurt");
        let old: WorldSim = serde_json::from_value(v).unwrap();
        assert!(old.rounds.is_empty() && old.tanks[0].hurt == armour::Hurt::default());
    }
}
