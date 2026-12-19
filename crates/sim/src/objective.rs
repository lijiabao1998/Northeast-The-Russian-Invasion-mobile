//! The line in the corner that says what there is to do. The first days' events set it
//! as they happen (survival.rs), up to the order to register. Once that is behind you,
//! with the slip in hand or the deadline gone by without one, it is worked out from
//! what you lack, so it never asks for what is already done.

use crate::home::{Good, Holds};
use crate::money::hhmm;
use crate::survival::WorldSim;

impl WorldSim {
    /// Once registering is behind you, keep the line to what there is to do now.
    pub(crate) fn step_objective(&mut self) {
        if !self.assault_over || !self.occ.registration_ordered || !(self.occ.slip || self.occ.deadline_passed) {
            return;
        }
        let (zh, en) = self.what_to_do();
        if self.objective_zh != zh {
            self.objective_zh = zh;
            self.objective_en = en;
        }
    }

    /// The first sentence is all a phone shows while walking, so it says the thing itself.
    fn what_to_do(&self) -> (String, String) {
        let o = crate::occupation::get();
        if !self.occ.slip {
            let (from, to) = (hhmm(o.num("filtration", "open_from")), hhmm(o.num("filtration", "open_to")));
            return (
                format!("登记的期限过了，你没有纸条。\n检查站和巡逻碰上没纸条的就带走审查：绕开检查站，或者去爱辉区人民政府（军管处）补登记，{from} 到 {to}，去之前把枪藏好，手机里的东西删掉（Backspace）。"),
                format!("The deadline has passed and you have no slip.\nCheckpoints and patrols take anyone without one: keep clear of them, or register late at the district government building, {from} to {to}. Hide the gun first, and wipe the phone (Backspace)."),
            );
        }
        let e = crate::money::get();
        let home = self.home_index();
        // What is on you and in the cupboard at home.
        let own = |g: Good| self.inv.count(g) + home.map_or(0, |h| self.interiors[h].stash.count(g));
        let market = self.market.open.then(|| {
            let (from, to) = (hhmm(e.num("market", "open_from")), hhmm(e.num("market", "open_to")));
            (
                format!("{}的早市 {from} 到 {to} 有人摆摊", e.text("market", "street")),
                format!("the morning market runs {from} to {to}"),
            )
        });
        let hub = |zh: &str, en: &str| {
            let (from, to) = (hhmm(e.num("hub", "open_from")), hhmm(e.num("hub", "open_to")));
            (format!("{} {from} 到 {to} {zh}", e.text("hub", "place")), format!("the workers' palace {en}, {from} to {to}"))
        };
        let elsewhere = ("没搜过的铺子和屋子里也许还有".to_string(), "shops and flats nobody has searched may still have some".to_string());
        let tell = |zh: String, en: String, ways: Vec<(String, String)>| {
            let z: Vec<&str> = ways.iter().map(|w| w.0.as_str()).collect();
            let n: Vec<&str> = ways.iter().map(|w| w.1.as_str()).collect();
            (format!("{zh}。\n{}。", z.join("，")), format!("{en}.\nTry: {}.", n.join("; ")))
        };

        let rations = own(Good::Food);
        if self.food_days() < e.num("routine", "low_food_days") {
            let mut ways = Vec::new();
            if self.market.hub_open && self.aid_refusal().is_none() {
                ways.push(hub("发救济，要看登记纸条", "gives out aid and wants the slip"));
            }
            ways.extend(market.clone());
            ways.push(elsewhere.clone());
            return match rations {
                0 => tell("没有吃的了".into(), "There is nothing left to eat".into(), ways),
                n => tell(format!("吃的只剩 {n} 份"), format!("Only {n} rations are left"), ways),
            };
        }
        let fuel = own(Good::Coal) + own(Good::Wood);
        let furniture = home.map_or(0, |h| self.interiors[h].furniture);
        let can_melt = self.water_to_melt() && fuel + furniture > 0;
        if own(Good::Water) == 0 && !can_melt {
            let mut ways = Vec::new();
            if self.market.hub_open && self.next_water_day().is_none() {
                ways.push(hub("发水", "gives out water"));
            }
            ways.extend(market.clone());
            ways.push(elsewhere.clone());
            return tell("家里没有水了".into(), "There is no water at home".into(), ways);
        }
        let cold = self.outdoor_c() < 5.0;
        if cold && fuel == 0 {
            let mut ways = vec![("街上的废料堆里能捡到煤".to_string(), "there is coal in the scrap in the streets".to_string())];
            ways.extend(market);
            if furniture > 0 {
                ways.push(("家具也能劈了烧".into(), "furniture burns too".into()));
            }
            return tell("没有煤和柴了".into(), "There is no coal or firewood left".into(), ways);
        }
        let back = hhmm(o.num("order", "curfew_from"));
        let (water, coal, wood) = (own(Good::Water), own(Good::Coal), own(Good::Wood));
        (
            format!("{back} 以前回到家。\n宵禁时上街，他们直接开枪；白天过检查站要看登记纸条。家里和身上：吃的 {rations} 份，水 {water} 升，煤 {coal}，柴 {wood}。"),
            format!("Be home by {back}.\nAfter curfew they shoot on sight; by day the checkpoints ask for the slip. At home and on you: {rations} rations, {water} litres of water, {coal} coal, {wood} wood."),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::city::City;
    use crate::forces::Forces;
    use crate::survival::{SimInput, DAWN_HOUR};
    use crate::walk::Ground;

    /// At home at ten in the morning, `days` after the assault, every building swept,
    /// with the slip and enough of everything.
    fn settled(city: &City, ground: &Ground, forces: &Forces, days: f32) -> WorldSim {
        let mut sim = WorldSim::with_seed(city, 5);
        sim.hour = DAWN_HOUR + 0.001;
        for _ in 0..2 {
            sim.tick(city, ground, forces, &SimInput::default(), 0.05);
        }
        for i in 0..sim.interiors.len() {
            sim.mark_swept(i);
        }
        let home = sim.home_index().unwrap();
        sim.player_at = sim.interiors[home].stove_at.unwrap();
        sim.interiors[home].stash = Default::default();
        sim.visit_at = None;
        sim.hour = DAWN_HOUR + days * 24.0 + 3.0;
        sim.mornings = days as u32 + 1;
        sim.occ.slip = true;
        sim.inv.food = 12;
        sim.inv.water = 6;
        sim.inv.coal = 6;
        step(&mut sim, city, ground, forces);
        sim
    }

    fn step(sim: &mut WorldSim, city: &City, ground: &Ground, forces: &Forces) {
        sim.squads.clear();
        sim.spawn_wait = 1.0e6;
        sim.tick(city, ground, forces, &SimInput::default(), 0.05);
        assert!(!sim.dead, "{}", sim.death_zh);
    }

    fn world() -> (City, Ground, Forces) {
        let (city, _) = crate::load_heihe().unwrap();
        let ground = Ground::new_with_interiors(&city, &WorldSim::new(&city).interiors);
        let forces = Forces::from_json(&std::fs::read_to_string(crate::data_dir().join("russia/forces.json")).unwrap()).unwrap();
        (city, ground, forces)
    }

    /// A phone shows the first sentence and has room for eighteen characters of it.
    fn heading(sim: &WorldSim) -> String {
        let first = sim.objective_zh.split(['。', '\n']).next().unwrap().to_string();
        assert!(first.chars().count() <= 18, "{first}");
        first
    }

    #[test]
    fn the_line_stops_asking_once_you_are_registered() {
        let (city, ground, forces) = world();
        let mut sim = settled(&city, &ground, &forces, 20.0);
        assert!(sim.occ.registration_ordered);
        assert_eq!(heading(&sim), "20:00 以前回到家", "{}", sim.objective_zh);
        // A run saved while the old line was still up puts it right when it goes on.
        sim.objective_zh = "第2号布告：1月31日前去爱辉区人民政府（军管处）登记：排队、按手印。".into();
        let saved = serde_json::to_string(&sim).unwrap();
        let mut sim: WorldSim = serde_json::from_str(&saved).unwrap();
        step(&mut sim, &city, &ground, &forces);
        assert_eq!(heading(&sim), "20:00 以前回到家", "{}", sim.objective_zh);
        // It stays the same from one minute to the next.
        let line = sim.objective_zh.clone();
        sim.hour += 0.5;
        step(&mut sim, &city, &ground, &forces);
        assert_eq!(sim.objective_zh, line);
    }

    #[test]
    fn before_the_deadline_it_still_asks_and_after_it_says_what_is_left() {
        let (city, ground, forces) = world();
        let mut sim = settled(&city, &ground, &forces, 6.0);
        sim.occ = Default::default();
        step(&mut sim, &city, &ground, &forces);
        assert!(sim.occ.registration_ordered && !sim.occ.deadline_passed);
        assert!(sim.objective_zh.starts_with("第2号布告"), "{}", sim.objective_zh);
        sim.hour = crate::occupation::get().num("filtration", "deadline_hour") + 0.01;
        step(&mut sim, &city, &ground, &forces);
        assert!(sim.occ.deadline_passed && !sim.occ.slip);
        assert_eq!(heading(&sim), "登记的期限过了，你没有纸条");
        assert!(sim.objective_zh.contains("08:00 到 17:00"), "the office still takes people: {}", sim.objective_zh);
        sim.occ.slip = true;
        step(&mut sim, &city, &ground, &forces);
        assert_eq!(heading(&sim), "20:00 以前回到家", "{}", sim.objective_zh);
    }

    #[test]
    fn it_names_what_you_are_short_of_and_where_there_is_some() {
        let (city, ground, forces) = world();
        let base = settled(&city, &ground, &forces, 20.0);
        let home = base.home_index().unwrap();
        let with = |f: &dyn Fn(&mut WorldSim)| {
            let mut sim = base.clone();
            f(&mut sim);
            step(&mut sim, &city, &ground, &forces);
            (heading(&sim), sim.objective_zh.clone())
        };
        let (head, all) = with(&|s| s.inv.food = 2);
        assert_eq!(head, "吃的只剩 2 份", "{all}");
        assert!(all.contains("早市") && all.contains("救济"), "{all}");
        let (head, _) = with(&|s| s.inv.food = 0);
        assert_eq!(head, "没有吃的了");
        // What is in the cupboard counts.
        let (head, all) = with(&|s| {
            s.inv.food = 0;
            s.interiors[home].stash.food = 12;
        });
        assert_eq!(head, "20:00 以前回到家", "{all}");
        let (head, all) = with(&|s| {
            s.inv.coal = 0;
            s.inv.wood = 0;
        });
        assert_eq!(head, "没有煤和柴了", "{all}");
        let (head, all) = with(&|s| {
            s.inv.water = 0;
            s.inv.coal = 0;
            s.inv.wood = 0;
            s.interiors[home].furniture = 0;
        });
        assert_eq!(head, "家里没有水了", "{all}");
        assert!(all.contains("发水"), "{all}");
        // In the aid's last weeks the desk would send you away: it is not named.
        let late = settled(&city, &ground, &forces, 150.0);
        let mut sim = late.clone();
        sim.inv.food = 1;
        step(&mut sim, &city, &ground, &forces);
        assert!(!sim.objective_zh.contains("救济"), "{}", sim.objective_zh);
    }
}
