//! L4's first part: money and the market (docs/DESIGN.md, "Money and goods").
//! Cash in your pocket; money in the bank that you can reach only through a
//! changer, by a transfer from your phone, at a cut; things at home worth
//! selling; prices on two tracks (packaged goods dear, local produce not); a
//! market by day; and the occupier's hub, with water for anyone and parcels
//! for the registered. The numbers live in data/money.json, each with its
//! source (`src`) and whether the source gives it (`reported`), it was worked
//! out (`derived`) or it was chosen for play (`play`). The research is
//! docs/research/money.md.

use crate::city::City;
use crate::clock;
use crate::geom::{hash01, P2};
use crate::interior::RoomNpc;
use crate::look::Rgb;
use crate::survival::{SimInput, WorldSim, DAWN_HOUR};
use crate::walk::Ground;
use serde_json::Value;
use std::sync::OnceLock;

/// What a good puts in your hands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gives {
    Food,
    Water,
    Coal,
    Medicine,
    Bandage,
    Warmer,
}

/// Who stands in the market: four kinds of seller, the man who changes money,
/// and the man who buys your things.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Stall {
    /// Farmers from the villages: potatoes, cabbage, pickled cabbage, grain.
    Produce,
    /// Traders with packaged goods: tins, noodles, bottled water.
    Grocer,
    /// Coal by the sack.
    Fuel,
    /// Medicine from under the counter.
    Medicine,
    /// Cash for a transfer from your phone, at a cut.
    Changer,
    /// Buys what you bring from home.
    Buyer,
}

impl Stall {
    pub fn label(self) -> &'static str {
        match self {
            Stall::Produce => "乡下来卖菜的",
            Stall::Grocer => "倒腾货的",
            Stall::Fuel => "卖煤的",
            Stall::Medicine => "卖药的",
            Stall::Changer => "换钱的",
            Stall::Buyer => "收旧货的",
        }
    }

    fn from_id(s: &str) -> Option<Stall> {
        match s {
            "produce" => Some(Stall::Produce),
            "grocer" => Some(Stall::Grocer),
            "fuel" => Some(Stall::Fuel),
            "medicine" => Some(Stall::Medicine),
            _ => None,
        }
    }

    pub fn coat(self) -> Rgb {
        match self {
            Stall::Produce => Rgb { r: 0.30, g: 0.27, b: 0.20 },
            Stall::Grocer => Rgb { r: 0.22, g: 0.25, b: 0.33 },
            Stall::Fuel => Rgb { r: 0.16, g: 0.16, b: 0.17 },
            Stall::Medicine => Rgb { r: 0.36, g: 0.30, b: 0.30 },
            Stall::Changer => Rgb { r: 0.12, g: 0.13, b: 0.15 },
            Stall::Buyer => Rgb { r: 0.34, g: 0.24, b: 0.18 },
        }
    }
}

#[derive(Clone, Debug)]
pub struct Good {
    pub id: String,
    pub zh: String,
    pub en: String,
    /// One unit, as the seller says it ("一袋", "两斤").
    pub unit_zh: String,
    pub stall: Stall,
    /// Which price curve it follows (`prices/<track>`).
    pub track: String,
    /// One unit before the war, yuan.
    pub base_yuan: f32,
    pub gives: Gives,
    /// How many of that (rations, litres, coal units, doses) one unit is.
    pub amount: u32,
    /// How many units a day the stall has for you, at most and at least.
    pub stock_from: u32,
    pub stock_to: u32,
    /// From which day of the occupation it is sold at all.
    pub from_day: f32,
}

#[derive(Clone, Debug)]
pub struct Belonging {
    pub zh: String,
    pub en: String,
    pub value_yuan: f32,
}

#[derive(Clone, Debug)]
pub struct Economy {
    root: Value,
    pub goods: Vec<Good>,
    pub belongings: Vec<Belonging>,
}

static ECONOMY: OnceLock<Economy> = OnceLock::new();

/// The table, read once from data/money.json.
pub fn get() -> &'static Economy {
    ECONOMY.get_or_init(|| {
        let path = crate::data_dir().join("money.json");
        let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        Economy::from_json(&text).unwrap_or_else(|e| panic!("{e}"))
    })
}

fn f(v: &Value, key: &str) -> Result<f32, String> {
    v.get(key).and_then(|x| x.as_f64()).map(|x| x as f32).ok_or_else(|| format!("money.json: {key} missing in {v}"))
}

fn s(v: &Value, key: &str) -> Result<String, String> {
    v.get(key).and_then(|x| x.as_str()).map(str::to_string).ok_or_else(|| format!("money.json: {key} missing"))
}

impl Economy {
    pub fn from_json(source: &str) -> Result<Economy, String> {
        let root: Value = serde_json::from_str(source).map_err(|e| format!("money.json: {e}"))?;
        for part in ["purse", "prices", "goods", "belongings", "market", "changer", "buyer", "hub", "looting", "routine"] {
            if root.get(part).is_none() {
                return Err(format!("money.json has no {part}"));
            }
        }
        let mut goods = Vec::new();
        for g in root["goods"].as_array().ok_or("money.json: goods is not a list")? {
            let stall_id = s(g, "stall")?;
            let gives = match s(g, "gives")?.as_str() {
                "food" => Gives::Food,
                "water" => Gives::Water,
                "coal" => Gives::Coal,
                "medicine" => Gives::Medicine,
                "bandage" => Gives::Bandage,
                "warmer" => Gives::Warmer,
                other => return Err(format!("money.json: a good gives {other}")),
            };
            let track = s(g, "track")?;
            if root.pointer(&format!("/prices/{track}")).and_then(|v| v.as_array()).is_none() {
                return Err(format!("money.json: no price curve prices/{track}"));
            }
            goods.push(Good {
                id: s(g, "id")?,
                zh: s(g, "zh")?,
                en: s(g, "en")?,
                unit_zh: s(g, "unit_zh")?,
                stall: Stall::from_id(&stall_id).ok_or_else(|| format!("money.json: stall {stall_id}"))?,
                track,
                base_yuan: f(g, "base_yuan")?,
                gives,
                amount: f(g, "amount")? as u32,
                stock_from: f(g, "stock_from")? as u32,
                stock_to: f(g, "stock_to")? as u32,
                from_day: f(g, "from_day")?,
            });
        }
        let mut belongings = Vec::new();
        for b in root.pointer("/belongings/items").and_then(|v| v.as_array()).ok_or("money.json: belongings/items")? {
            belongings.push(Belonging { zh: s(b, "zh")?, en: s(b, "en")?, value_yuan: f(b, "value_yuan")? });
        }
        if belongings.len() > u8::MAX as usize {
            return Err("money.json: too many belongings".into());
        }
        Ok(Economy { root, goods, belongings })
    }

    pub fn num(&self, part: &str, key: &str) -> f32 {
        self.root
            .pointer(&format!("/{part}/{key}"))
            .and_then(|v| v.as_f64())
            .unwrap_or_else(|| panic!("money.json has no {part}/{key}")) as f32
    }

    pub fn text(&self, part: &str, key: &str) -> &str {
        self.root
            .pointer(&format!("/{part}/{key}"))
            .and_then(|v| v.as_str())
            .unwrap_or_else(|| panic!("money.json has no text {part}/{key}"))
    }

    /// A number drawn evenly between `<key>_from` and `<key>_to`.
    pub fn between(&self, part: &str, key: &str, roll: f32) -> f32 {
        let lo = self.num(part, &format!("{key}_from"));
        let hi = self.num(part, &format!("{key}_to"));
        lo + (hi - lo) * roll.clamp(0.0, 1.0)
    }

    /// A curve given as `[[day, value], ...]`, read at `day`: straight between
    /// its points, flat beyond its ends.
    pub fn curve(&self, part: &str, key: &str, day: f32) -> f32 {
        let pts = self
            .root
            .pointer(&format!("/{part}/{key}"))
            .and_then(|v| v.as_array())
            .unwrap_or_else(|| panic!("money.json has no curve {part}/{key}"));
        let at = |i: usize| {
            let p = pts[i].as_array().expect("curve point");
            (p[0].as_f64().unwrap_or(0.0) as f32, p[1].as_f64().unwrap_or(0.0) as f32)
        };
        let (d0, v0) = at(0);
        if day <= d0 {
            return v0;
        }
        for i in 1..pts.len() {
            let (d1, v1) = at(i);
            if day <= d1 {
                let (da, va) = at(i - 1);
                let t = if d1 > da { (day - da) / (d1 - da) } else { 1.0 };
                return va + (v1 - va) * t;
            }
        }
        at(pts.len() - 1).1
    }

    /// What one unit of good `g` costs on occupation day `day`, before the
    /// day's own ups and downs.
    pub fn price_level(&self, g: usize, day: f32) -> f32 {
        let good = &self.goods[g];
        good.base_yuan * self.curve("prices", &good.track, day)
    }

    /// The cut the changer takes on day `day`.
    pub fn changer_cut(&self, day: f32) -> f32 {
        self.curve("changer", "cut", day)
    }
}

/// The money you have and the things you could sell. Older saves read as
/// empty and are dealt the starting purse when they load.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Purse {
    pub dealt: bool,
    /// Yuan in your pocket.
    pub cash: f32,
    /// Yuan in the bank, behind the phone's payment app.
    pub bank: f32,
    /// Things worth selling, by index into money.json's belongings: on you, and at home.
    pub carried: Vec<u8>,
    pub at_home: Vec<u8>,
    /// Bank money the changer has given you as cash today, and which day that is.
    pub changed: f32,
    pub changed_day: u32,
    /// When you last had an aid parcel (hour).
    pub aid_at: Option<f32>,
    /// The day you last fetched water at the hub.
    pub water_day: Option<u32>,
    /// For the record and the bots.
    pub aid_parcels: u32,
    pub water_trips: u32,
    pub spent: f32,
    pub fees: f32,
    pub sold: f32,
    pub lost: f32,
    pub bought_food: u32,
}

/// The market as it is today: what each good costs and how much of it there is
/// for you; where the stalls stand.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Market {
    /// The day (clock::day_index) the prices and stock are for.
    pub day: u32,
    pub rolled: bool,
    pub price: Vec<f32>,
    pub stock: Vec<u32>,
    /// The stalls are set up in the hall (the market has opened).
    pub open: bool,
    pub stalls: Vec<(Stall, P2)>,
    /// The hub's two desks, once it has opened: water, then aid.
    pub hub_open: bool,
    pub desks: Vec<P2>,
    /// What each seller in `stalls` has: one of the goods (index into
    /// money.json goods), or None for the changer and the buyer.
    pub wares: Vec<Option<u8>>,
    /// The stalls' places on the street have been worked out.
    pub placed: bool,
    /// Which way each seller faces (towards the road), as `player_facing`.
    pub facing: Vec<f32>,
}

/// How near a stall or desk you must stand to deal with it (m).
const REACH: f32 = 2.3;
/// RoomNpc ids for the market's sellers and the hub's clerks.
pub const NPC_BASE: u32 = 900_000;

impl WorldSim {
    /// Days since the first dawn (18 January 07:00): the occupation's day.
    pub fn occupation_day(&self) -> f32 {
        ((self.hour - DAWN_HOUR) / 24.0).max(0.0)
    }

    /// Give the starting purse, once.
    pub(crate) fn deal_purse(&mut self) {
        if self.purse.dealt {
            return;
        }
        let e = get();
        self.purse.dealt = true;
        self.purse.cash = e.num("purse", "cash_yuan");
        self.purse.bank = e.num("purse", "bank_yuan");
        self.purse.at_home = (0..e.belongings.len() as u8).collect();
    }

    /// The occupier's hub: water, and parcels for the registered.
    pub fn hub_place(&self) -> Option<usize> {
        let name = get().text("hub", "place");
        self.interiors.iter().position(|i| i.name == name)
    }

    /// Is the market trading now?
    pub fn market_trading(&self) -> bool {
        let e = get();
        let t = clock::time_of_day(self.hour);
        self.market.open && !self.curfew_now() && t >= e.num("market", "open_from") && t < e.num("market", "open_to")
    }

    pub fn hub_working(&self) -> bool {
        let e = get();
        let t = clock::time_of_day(self.hour);
        self.market.hub_open && t >= e.num("hub", "open_from") && t < e.num("hub", "open_to")
    }

    /// Good `g`'s price today.
    pub fn price_today(&self, g: usize) -> f32 {
        self.market.price.get(g).copied().unwrap_or_else(|| get().price_level(g, self.occupation_day()))
    }

    /// How many days the food you have (on you and in the home's cupboard) lasts
    /// at what a body burns in this room.
    pub fn food_days(&self) -> f32 {
        let l = crate::living::get();
        let room = self.active_interior.map(|i| self.interiors[i].room_temp_c).unwrap_or(self.outdoor_c());
        let stash = self.home_index().map(|h| self.interiors[h].stash.food).unwrap_or(0);
        (self.inv.food + stash) as f32 * l.num("body", "food_item_kcal") / l.kcal_per_day(room)
    }

    /// Each tick: the purse dealt, the day's prices and stock, the market and the
    /// hub opening on their days.
    pub(crate) fn step_money(&mut self) {
        self.deal_purse();
        if !self.assault_over {
            return;
        }
        let e = get();
        let day = clock::day_index(self.hour);
        if !self.market.rolled || self.market.day != day {
            self.roll_market(day);
        }
        let od = self.occupation_day();
        if !self.market.open && od >= e.num("market", "from_day") {
            self.open_market();
        }
        if !self.market.hub_open && od >= e.num("hub", "from_day") {
            self.open_hub();
        }
    }

    /// Prices and stock for day `day`, from the run's seed: the level on each
    /// good's track, give or take the day's own spread.
    fn roll_market(&mut self, day: u32) {
        let e = get();
        let od = self.occupation_day();
        let spread = e.num("market", "price_spread");
        let seed = self.seed as i64;
        self.market.day = day;
        self.market.rolled = true;
        self.market.price.clear();
        self.market.stock.clear();
        for (gi, g) in e.goods.iter().enumerate() {
            let k = seed ^ (day as i64 * 7_368_787 + gi as i64 * 2_750_159);
            let wobble = 1.0 + spread * (hash01(k, 0xA1CE) * 2.0 - 1.0);
            let p = e.price_level(gi, od) * wobble;
            // Sellers round to the yuan, or the half yuan under ten.
            let p = if p < 10.0 { (p * 2.0).round() / 2.0 } else { p.round() };
            self.market.price.push(p.max(0.5));
            let stock = if od < g.from_day {
                0
            } else {
                let r = hash01(k, 0x570C);
                (g.stock_from as f32 + (g.stock_to as f32 - g.stock_from as f32 + 0.999) * r).floor() as u32
            };
            self.market.stock.push(stock);
        }
    }

    /// The morning market comes back to its street.
    fn open_market(&mut self) {
        let e = get();
        self.market.open = true;
        let zh = format!(
            "{}的早市又有人摆摊了：乡下来卖菜的、倒腾货的、卖煤卖药的，还有换钱的。{} 到 {}。",
            e.text("market", "street"),
            hhmm(e.num("market", "open_from")),
            hhmm(e.num("market", "open_to"))
        );
        let en = "The morning market is back on its street: produce, packaged goods, coal, medicine, and a money changer.";
        if self.group_reaches_you() {
            self.push_sms("楼里的群", &zh, en);
        } else {
            self.say(&zh, en);
        }
    }

    /// Where the sellers stand: along the market street from a little past the
    /// crossing where it starts, on the pavement, a stall every few metres.
    pub fn place_stalls(&mut self, city: &City, ground: &Ground) {
        let sellers = sellers();
        let spots = stall_spots(city, ground, sellers.len());
        self.market.stalls = sellers.iter().map(|s| s.0).zip(spots.iter().map(|s| s.0)).collect();
        self.market.wares = sellers.iter().map(|s| s.1).take(spots.len()).collect();
        self.market.facing = spots.iter().map(|s| s.1).collect();
        self.market.placed = true;
    }

    /// The seller nearest to you, within reach, out on the street (an index
    /// into `market.stalls`).
    pub fn stall_near(&self) -> Option<usize> {
        if self.active_interior.is_some() || !self.market.open {
            return None;
        }
        self.market
            .stalls
            .iter()
            .enumerate()
            .filter(|(_, (_, at))| at.dist(self.player_at) <= REACH)
            .min_by(|a, b| a.1 .1.dist(self.player_at).total_cmp(&b.1 .1.dist(self.player_at)))
            .map(|(k, _)| k)
    }

    /// The seller who has good `g`, if there is one on the street.
    pub fn seller_of(&self, g: usize) -> Option<usize> {
        self.market.wares.iter().position(|w| *w == Some(g as u8))
    }

    /// The first seller of this kind (the changer, the buyer).
    pub fn seller(&self, stall: Stall) -> Option<usize> {
        self.market.stalls.iter().position(|(s, _)| *s == stall)
    }

    /// The occupier's hub opens: a water desk and an aid desk in the hall.
    fn open_hub(&mut self) {
        let Some(hi) = self.hub_place() else { return };
        self.market.hub_open = true;
        let intr = &mut self.interiors[hi];
        let hw = intr.half_w;
        let lv = (intr.split_v * 0.5).max(1.6);
        let water = intr.to_world(-hw * 0.5, lv);
        let aid = intr.to_world(hw * 0.5, lv);
        intr.npcs.retain(|n| n.id < NPC_BASE + 100 || n.id >= NPC_BASE + 200);
        intr.npcs.push(RoomNpc { id: NPC_BASE + 100, at: water, facing: 0.0, label: "水站", line_calm: "", line_war: "", coat: Rgb { r: 0.30, g: 0.34, b: 0.30 } });
        intr.npcs.push(RoomNpc { id: NPC_BASE + 101, at: aid, facing: 0.0, label: "发救济的", line_calm: "", line_war: "", coat: Rgb { r: 0.30, g: 0.34, b: 0.30 } });
        intr.revision += 1;
        self.market.desks = vec![water, aid];
        let place = get().text("hub", "place");
        let e = get();
        let zh = format!(
            "{place}贴出告示：每周发一次水，一人 {:.0} 升；每周发一次救济。{} 到 {}。门口挂着三色旗，有人扛着摄像机。",
            e.num("hub", "water_litres"),
            hhmm(e.num("hub", "open_from")),
            hhmm(e.num("hub", "open_to"))
        );
        let en = "A notice at the hub: water once a week, aid once a week. A tricolour over the door, and a man with a camera.";
        if self.group_reaches_you() {
            self.push_sms("楼里的群", &zh, en);
        } else {
            self.say(&zh, en);
        }
    }

    /// At the market's stalls or the hub's desks: what E does there. True if it
    /// took the E key (or the time) this tick.
    pub(crate) fn step_money_places(&mut self, city: &City, ground: &Ground, input: &SimInput) -> bool {
        if self.dead || self.player_floor != 0 {
            return false;
        }
        if !self.market.placed {
            self.place_stalls(city, ground);
        }
        if let Some(k) = self.stall_near() {
            return self.at_stall(k, input);
        }
        let Some(i) = self.active_interior else { return false };
        if Some(i) == self.hub_place() && self.market.hub_open {
            let near = self.market.desks.iter().position(|at| at.dist(self.player_at) <= REACH);
            if let Some(k) = near {
                return self.at_desk(k, city, input);
            }
        }
        false
    }

    fn at_stall(&mut self, k: usize, input: &SimInput) -> bool {
        let e = get();
        let stall = self.market.stalls[k].0;
        if !self.market_trading() {
            self.prompt = format!(
                "{}：早市 {} 到 {} 有人",
                stall.label(),
                hhmm(e.num("market", "open_from")),
                hhmm(e.num("market", "open_to"))
            );
            return true;
        }
        match stall {
            Stall::Changer => self.at_changer(input),
            Stall::Buyer => self.at_buyer(input),
            _ => {
                // Each seller has one thing; E buys one unit of it.
                let Some(g) = self.market.wares.get(k).copied().flatten().map(|g| g as usize) else {
                    return false;
                };
                let good = &e.goods[g];
                if self.market.stock.get(g).copied().unwrap_or(0) == 0 {
                    self.prompt = format!("{}：{}今天卖完了。明天早点来。", stall.label(), good.zh);
                    return true;
                }
                let price = self.price_today(g);
                let left = self.market.stock[g];
                if input.interact_just_pressed {
                    self.buy(g);
                    return true;
                }
                self.prompt = format!(
                    "按 E：买{}{}（¥{}，平时 ¥{}）· 还剩 {left} · 你有现金 ¥{:.0}",
                    good.unit_zh,
                    good.zh,
                    yuan(price),
                    yuan(good.base_yuan),
                    self.purse.cash
                );
                true
            }
        }
    }

    /// Buy one unit of good `g` with cash. False if you cannot.
    pub fn buy(&mut self, g: usize) -> bool {
        let e = get();
        let good = &e.goods[g];
        let price = self.price_today(g);
        if !self.market_trading() || self.market.stock.get(g).copied().unwrap_or(0) == 0 {
            return false;
        }
        if self.purse.cash + 1e-3 < price {
            self.say(
                &format!("{}要 ¥{}，你兜里只有 ¥{:.0}。他们不收转账。", good.zh, yuan(price), self.purse.cash),
                "Not enough cash, and they won't take a transfer.",
            );
            return false;
        }
        self.purse.cash -= price;
        self.purse.spent += price;
        self.market.stock[g] -= 1;
        let n = good.amount;
        match good.gives {
            crate::money::Gives::Food => {
                self.inv.food += n;
                self.purse.bought_food += n;
            }
            crate::money::Gives::Water => self.inv.water += n,
            crate::money::Gives::Coal => self.inv.coal += n,
            crate::money::Gives::Medicine => self.inv.medicine += n,
            crate::money::Gives::Bandage => self.inv.bandage += n,
            crate::money::Gives::Warmer => self.inv.warmer += n,
        }
        let ratio = price / good.base_yuan.max(0.01);
        let dear = if ratio >= 2.5 { "，贵得吓人" } else if ratio >= 1.5 { "，比以前贵" } else { "" };
        self.say(
            &format!("¥{} 买了{}{}{dear}。还剩现金 ¥{:.0}。", yuan(price), good.unit_zh, good.zh, self.purse.cash),
            &format!("Bought {} for ¥{}. ¥{:.0} cash left.", good.en, yuan(price), self.purse.cash),
        );
        true
    }

    /// The changer: you send him money from the bank on your phone, he counts
    /// out cash less his cut, up to what he has for you today.
    fn at_changer(&mut self, input: &SimInput) -> bool {
        let e = get();
        let day = clock::day_index(self.hour);
        let changed = if self.purse.changed_day == day { self.purse.changed } else { 0.0 };
        let room = (e.num("changer", "daily_cap_yuan") - changed).max(0.0);
        let cut = e.changer_cut(self.occupation_day());
        if !self.occ.phone.has || !self.occ.phone.carried {
            self.prompt = if self.occ.phone.has {
                "换钱的：要转账，你得带着手机来。".into()
            } else {
                "换钱的：没手机？那没法转账，我只收现钱换现钱。".into()
            };
            return true;
        }
        let send = e.num("changer", "step_yuan").min(room).min(self.purse.bank);
        if send < 1.0 {
            self.prompt = if self.purse.bank < 1.0 {
                format!("换钱的：你卡里没钱了。（银行 ¥{:.0}）", self.purse.bank)
            } else {
                "换钱的：今天手头的现钱就这么多，明天再来。".into()
            };
            return true;
        }
        let get_cash = (send * (1.0 - cut)).floor();
        if input.interact_just_pressed {
            self.change_money(send);
            return true;
        }
        self.prompt = format!(
            "按 E：给换钱的转 ¥{send:.0}，拿现金 ¥{get_cash:.0}（抽 {:.0}%）· 卡里 ¥{:.0} · 今天还能换 ¥{room:.0}",
            cut * 100.0,
            self.purse.bank
        );
        true
    }

    /// Change `send` yuan of bank money into cash at today's cut. False if not possible.
    pub fn change_money(&mut self, send: f32) -> bool {
        let e = get();
        let day = clock::day_index(self.hour);
        if self.purse.changed_day != day {
            self.purse.changed_day = day;
            self.purse.changed = 0.0;
        }
        let room = (e.num("changer", "daily_cap_yuan") - self.purse.changed).max(0.0);
        let send = send.min(room).min(self.purse.bank);
        if send < 1.0 || !self.occ.phone.has || !self.occ.phone.carried || !self.market_trading() {
            return false;
        }
        let cut = e.changer_cut(self.occupation_day());
        let cash = (send * (1.0 - cut)).floor();
        self.purse.bank -= send;
        self.purse.changed += send;
        self.purse.cash += cash;
        self.purse.fees += send - cash;
        self.say(
            &format!("转了 ¥{send:.0} 过去，他数给你 ¥{cash:.0} 现金。卡里还剩 ¥{:.0}。", self.purse.bank),
            &format!("You send ¥{send:.0}; he counts out ¥{cash:.0} in cash. ¥{:.0} left in the bank.", self.purse.bank),
        );
        true
    }

    /// The buyer of second-hand things: what you carry from home, one at a time.
    fn at_buyer(&mut self, input: &SimInput) -> bool {
        let e = get();
        let Some(&item) = self.purse.carried.first() else {
            self.prompt = if self.purse.at_home.is_empty() {
                "收旧货的：有值钱的东西就拿来。".into()
            } else {
                format!("收旧货的：有值钱的东西就拿来。（家里柜子里还有 {} 件，按 E 在柜子边带上）", self.purse.at_home.len())
            };
            return true;
        };
        let b = &e.belongings[item as usize];
        let offer = self.buyer_offer(item);
        if input.interact_just_pressed {
            self.sell_carried();
            return true;
        }
        self.prompt = format!("按 E：把{}卖给收旧货的，他出 ¥{offer:.0}（买的时候 ¥{:.0}）", b.zh, b.value_yuan);
        true
    }

    /// What the buyer pays for belonging `item` today.
    pub fn buyer_offer(&self, item: u8) -> f32 {
        let e = get();
        let b = &e.belongings[item as usize];
        (b.value_yuan * e.curve("buyer", "share", self.occupation_day())).floor()
    }

    /// Sell the first thing you carry. False if there is nothing or no buyer.
    pub fn sell_carried(&mut self) -> bool {
        if self.purse.carried.is_empty() || !self.market_trading() {
            return false;
        }
        let item = self.purse.carried.remove(0);
        let offer = self.buyer_offer(item);
        let e = get();
        let b = &e.belongings[item as usize];
        self.purse.cash += offer;
        self.purse.sold += offer;
        self.say(
            &format!("{}卖了 ¥{offer:.0}。现金 ¥{:.0}。", b.zh, self.purse.cash),
            &format!("Sold the {} for ¥{offer:.0}. ¥{:.0} in cash.", b.en, self.purse.cash),
        );
        true
    }

    /// Take the things worth selling from the home's cupboard.
    pub(crate) fn take_belongings(&mut self) -> usize {
        let n = self.purse.at_home.len();
        let items = std::mem::take(&mut self.purse.at_home);
        self.purse.carried.extend(items);
        n
    }

    /// At the hub: desk 0 is water, desk 1 is aid.
    fn at_desk(&mut self, k: usize, city: &City, input: &SimInput) -> bool {
        let e = get();
        if !self.hub_working() {
            self.prompt = format!("{} {} 到 {} 办", get().text("hub", "place"), hhmm(e.num("hub", "open_from")), hhmm(e.num("hub", "open_to")));
            return true;
        }
        if k == 0 {
            if let Some(next) = self.next_water_day() {
                self.prompt = format!("水站：一人一周一次，{:.0} 升。下次第 {} 天。", e.num("hub", "water_litres"), next + 1);
                return true;
            }
            if input.interact_just_pressed {
                self.fetch_water(city);
                return true;
            }
            self.prompt = format!("按 E：排队打水（一人一周一次，{:.0} 升；队要排好几个钟头）", e.num("hub", "water_litres"));
            return true;
        }
        match self.aid_refusal() {
            Some(why) => {
                self.prompt = format!("发救济的：{why}");
                true
            }
            None => {
                if input.interact_just_pressed {
                    self.get_aid(city);
                    return true;
                }
                self.prompt = "按 E：排队领救济（一周一份，要登记名字）".into();
                true
            }
        }
    }

    /// If you filled your cans at the hub too recently, the day you may come again.
    pub fn next_water_day(&self) -> Option<u32> {
        let every = get().num("hub", "water_every_days").max(1.0) as u32;
        let day = clock::day_index(self.hour);
        self.purse.water_day.map(|d| d + every).filter(|&next| day < next)
    }

    /// Why the aid desk would send you away now, if it would. No papers in
    /// the first weeks; then the registration slip; then only pensioners, the
    /// disabled and large families.
    pub fn aid_refusal(&self) -> Option<String> {
        let e = get();
        let od = self.occupation_day();
        if od >= e.num("hub", "aid_until_day") {
            return Some("现在只发给退休的、残疾的和孩子多的人家。你这样的壮劳力，没有。".into());
        }
        if od >= e.num("hub", "aid_papers_from_day") && !self.occ.slip {
            return Some("现在要看登记纸条，没有不发。先去军管处登记。".into());
        }
        if let Some(at) = self.purse.aid_at {
            let next = at + e.num("hub", "aid_every_days") * 24.0;
            if self.hour < next {
                return Some(format!("上一份是 {} 领的，下一份 {} 以后。", clock::label(at), clock::label(next)));
            }
        }
        None
    }

    /// Stand in the water line in the hub's hall and carry two cans home.
    pub fn fetch_water(&mut self, city: &City) -> bool {
        let e = get();
        let day = clock::day_index(self.hour);
        if self.next_water_day().is_some() || !self.hub_working() {
            return false;
        }
        let q = e.between("hub", "water_queue_h", self.next_rand(0x3A7E));
        let stood = self.wait_in_line(city, q, true);
        if self.dead {
            return false;
        }
        if stood + 1e-3 < q {
            self.say("在水站排了很久，冷得站不住了，你离开了队伍。", "You stood in the water line until the cold drove you out of it.");
            return false;
        }
        let l = e.num("hub", "water_litres");
        self.purse.water_day = Some(day);
        self.purse.water_trips += 1;
        self.inv.water += l as u32;
        self.say(
            &format!("排了 {stood:.1} 小时，灌满一桶，{l:.0} 升。下一次要等一个星期。"),
            &format!("After {stood:.1} hours in line you fill a can: {l:.0} litres. The next is a week away."),
        );
        true
    }

    /// The aid line: hours in the hall, papers, a camera, a parcel.
    pub fn get_aid(&mut self, city: &City) -> bool {
        let e = get();
        if self.aid_refusal().is_some() || !self.hub_working() {
            return false;
        }
        let q = e.between("hub", "aid_queue_h", self.next_rand(0x41D0));
        let stood = self.wait_in_line(city, q, true);
        if self.dead {
            return false;
        }
        if stood + 1e-3 < q {
            self.say("领救济的队太长，冷得站不住了，你离开了队伍。", "The aid line was too long; the cold drove you out of it.");
            return false;
        }
        let food = e.num("hub", "aid_food_rations") as u32;
        self.inv.food += food;
        self.purse.aid_at = Some(self.hour);
        self.purse.aid_parcels += 1;
        self.say(
            &format!("排了 {stood:.1} 小时，登了名字，领到一袋：一包面条、一罐炼乳、一罐鱼、一罐肉，合 {food} 份吃的。旁边有人拿着摄像机拍。"),
            &format!("After {stood:.1} hours, your name written down: a pack of noodles, a can of condensed milk, a can of fish and a can of meat ({food} rations). Someone filmed it."),
        );
        true
    }

    /// A search takes this share of the cash on you. Returns what was taken.
    pub(crate) fn take_cash(&mut self, share: f32) -> f32 {
        let took = (self.purse.cash * share.clamp(0.0, 1.0)).floor();
        self.purse.cash -= took;
        self.purse.lost += took;
        took
    }

    /// Taken away: the cash and the things on you go with the phone.
    pub(crate) fn lose_purse_on_detention(&mut self) {
        self.purse.lost += self.purse.cash;
        self.purse.cash = 0.0;
        self.purse.carried.clear();
    }

    /// Soldiers in your flat while you were away take some of what is worth taking.
    pub(crate) fn loot_home_belongings(&mut self, share: f32) -> usize {
        let n = self.purse.at_home.len();
        let take = ((n as f32) * share.clamp(0.0, 1.0)).ceil() as usize;
        // The most valuable go first.
        let e = get();
        self.purse.at_home.sort_by(|a, b| e.belongings[*b as usize].value_yuan.total_cmp(&e.belongings[*a as usize].value_yuan));
        let took = take.min(n);
        self.purse.at_home.drain(0..took);
        took
    }
}

/// The sellers on the street, in order from the crossing: one for each good
/// (money.json goods, in the table's order), then the changer and the buyer.
pub fn sellers() -> Vec<(Stall, Option<u8>)> {
    let mut v: Vec<(Stall, Option<u8>)> = get().goods.iter().enumerate().map(|(k, g)| (g.stall, Some(k as u8))).collect();
    v.push((Stall::Changer, None));
    v.push((Stall::Buyer, None));
    v
}

/// "38" for 38.0, "4.5" for 4.5.
pub fn yuan(p: f32) -> String {
    if (p - p.round()).abs() < 0.05 {
        format!("{:.0}", p)
    } else {
        format!("{:.1}", p)
    }
}

/// "06:30" for 6.5.
pub fn hhmm(h: f32) -> String {
    let m = (h * 60.0).round() as u32;
    format!("{:02}:{:02}", m / 60 % 24, m % 60)
}

/// Spots for `n` stalls along the market street (money.json market/street),
/// starting `first_m` past where it crosses `cross_street`, every `spacing_m`,
/// on the pavement beside the road; each with the way the seller faces (to the road).
pub fn stall_spots(city: &City, ground: &Ground, n: usize) -> Vec<(P2, f32)> {
    let e = get();
    let street = e.text("market", "street");
    let cross = e.text("market", "cross_street");
    let Some(road) = city.roads.iter().filter(|r| r.name == street).max_by(|a, b| crate::route::length(&a.line).total_cmp(&crate::route::length(&b.line))) else {
        return Vec::new();
    };
    // Where the two streets cross: the nearest approach of their lines.
    let mut best = (f32::MAX, 0usize, 0.0f32);
    for other in city.roads.iter().filter(|r| r.name == cross) {
        for (si, w) in road.line.windows(2).enumerate() {
            for p in &other.line {
                let q = crate::geom::nearest_on_segment(*p, w[0], w[1]);
                let d = q.dist(*p);
                if d < best.0 {
                    best = (d, si, w[0].dist(q));
                }
            }
            for v in other.line.windows(2) {
                for p in [w[0], w[1]] {
                    let q = crate::geom::nearest_on_segment(p, v[0], v[1]);
                    let d = q.dist(p);
                    if d < best.0 {
                        best = (d, si, w[0].dist(p));
                    }
                }
            }
        }
    }
    // Distance along the street of the crossing, and which way is east.
    let along_at = |si: usize, t: f32| road.line[..=si].windows(2).map(|w| w[0].dist(w[1])).sum::<f32>() + t;
    let cross_s = along_at(best.1, best.2);
    let total = crate::route::length(&road.line);
    let east = if road.line[road.line.len() - 1].x > road.line[0].x { 1.0 } else { -1.0 };
    let point_at = |s: f32| -> (P2, P2) {
        let mut left = s.clamp(0.0, total);
        for w in road.line.windows(2) {
            let l = w[0].dist(w[1]);
            if left <= l || l <= 0.0 {
                let dir = w[1].sub(w[0]).norm();
                return (w[0].add(dir.mul(left)), dir);
            }
            left -= l;
        }
        let k = road.line.len();
        (road.line[k - 1], road.line[k - 1].sub(road.line[k - 2]).norm())
    };
    let first = e.num("market", "first_m");
    let gap = e.num("market", "spacing_m");
    let side = road.width * 0.5 + e.num("market", "side_m");
    let mut out = Vec::new();
    let mut k = 0;
    while out.len() < n && k < n * 4 {
        let s = cross_s + east * (first + gap * k as f32);
        k += 1;
        let (p, dir) = point_at(s);
        // The pavement on the south side (smaller y), else the other.
        let mut normal = dir.right();
        if normal.y > 0.0 {
            normal = normal.mul(-1.0);
        }
        let spot = [p.add(normal.mul(side)), p.sub(normal.mul(side))]
            .into_iter()
            .find_map(|q| ground.snap_walkable(q, 0.45, 1.5));
        if let Some(q) = spot {
            let to_road = p.sub(q);
            out.push((q, to_road.y.atan2(to_road.x)));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::forces::Forces;

    fn world() -> (City, Ground, Forces) {
        let (city, _) = crate::load_heihe().unwrap();
        let ground = Ground::new_with_interiors(&city, &WorldSim::new(&city).interiors);
        let forces = Forces::from_json(&std::fs::read_to_string(crate::data_dir().join("russia/forces.json")).unwrap()).unwrap();
        (city, ground, forces)
    }

    /// 10:00 on occupation day `day`, the assault long over, nobody about.
    fn on_day(city: &City, ground: &Ground, forces: &Forces, seed: u64, day: f32) -> WorldSim {
        let mut sim = WorldSim::with_seed(city, seed);
        sim.hour = DAWN_HOUR + day * 24.0 + 3.0;
        sim.mornings = 1 + day as u32;
        sim.dawn_survived = true;
        sim.assault_over = true;
        sim.order_posted = true;
        sim.spawn_wait = 1.0e6;
        // Past the sweep and with no visit due, so nothing comes to the door.
        for i in 0..sim.interiors.len() {
            sim.mark_swept(i);
        }
        sim.tick(city, ground, forces, &SimInput::default(), 0.05);
        sim.squads.clear();
        sim
    }

    fn step_into(sim: &mut WorldSim, city: &City, ground: &Ground, forces: &Forces, i: usize) {
        sim.player_at = sim.interiors[i].front_door.inside;
        sim.player_floor = 0;
        sim.tick(city, ground, forces, &SimInput::default(), 0.05);
        assert_eq!(sim.active_interior, Some(i), "inside {}", sim.interiors[i].name);
    }

    fn press(sim: &mut WorldSim, city: &City, ground: &Ground, forces: &Forces, at: P2) {
        sim.player_at = at;
        sim.squads.clear();
        sim.tick(city, ground, forces, &SimInput { interact_just_pressed: true, ..Default::default() }, 0.05);
    }

    #[test]
    fn the_market_opens_on_its_day_and_sells_for_cash() {
        let (city, ground, forces) = world();
        let e = get();
        let early = on_day(&city, &ground, &forces, 3, e.num("market", "from_day") - 1.0);
        assert!(!early.market.open, "no market before its day");
        let mut sim = on_day(&city, &ground, &forces, 3, e.num("market", "from_day") + 1.0);
        assert!(sim.market.open && sim.market_trading(), "the market trades at ten in the morning");
        assert_eq!(sim.market.stalls.len(), sellers().len(), "every seller has a place on the street");
        let g = e.goods.iter().position(|g| g.id == "tins").unwrap();
        let grocer = sim.market.stalls[sim.seller_of(g).unwrap()].1;
        assert!(ground.in_playable_land(grocer) && ground.free(grocer, 0.4), "on the pavement");
        let cash0 = sim.purse.cash;
        let food0 = sim.inv.food;
        sim.market.stock[g] = 5;
        let price = sim.price_today(g);
        assert!(price > e.goods[g].base_yuan * 2.0, "packaged food is dear in the first weeks: ¥{price}");
        press(&mut sim, &city, &ground, &forces, grocer);
        assert_eq!(sim.purse.cash, cash0 - price, "{}", sim.subtitle_zh);
        assert_eq!(sim.inv.food, food0 + e.goods[g].amount, "{}", sim.subtitle_zh);
        assert_eq!(sim.market.stock[g], 4);
        // No cash, no sale; a transfer is not taken.
        sim.purse.cash = 0.0;
        assert!(!sim.buy(g));
        // At four in the afternoon the stalls are packed up.
        sim.hour = (sim.hour / 24.0).floor() * 24.0 + 16.0;
        sim.purse.cash = 500.0;
        assert!(!sim.market_trading() && !sim.buy(g));
    }

    #[test]
    fn the_changer_wants_your_phone_and_takes_his_cut() {
        let (city, ground, forces) = world();
        let mut sim = on_day(&city, &ground, &forces, 4, 20.0);
        let e = get();
        let cash0 = sim.purse.cash;
        let bank0 = sim.purse.bank;
        assert!(sim.change_money(500.0));
        let cut = e.changer_cut(sim.occupation_day());
        assert!((sim.purse.cash - cash0 - (500.0 * (1.0 - cut)).floor()).abs() < 1.0);
        assert_eq!(sim.purse.bank, bank0 - 500.0);
        // Up to what he has for you today.
        while sim.change_money(500.0) {}
        assert!(sim.purse.changed <= e.num("changer", "daily_cap_yuan") + 1e-3);
        // Without the phone there is no transfer.
        sim.hour += 24.0;
        sim.tick(&city, &ground, &forces, &SimInput::default(), 0.05);
        sim.occ.phone.carried = false;
        assert!(!sim.change_money(500.0));
        sim.occ.phone.carried = true;
        assert!(sim.change_money(500.0));
    }

    #[test]
    fn what_you_bring_from_home_sells_for_a_fraction() {
        let (city, ground, forces) = world();
        let mut sim = on_day(&city, &ground, &forces, 5, 10.0);
        let home = sim.home_index().unwrap();
        step_into(&mut sim, &city, &ground, &forces, home);
        let locker = sim.interiors[home].locker_at.unwrap();
        // The cupboard's own stash comes out first, then the things worth selling.
        press(&mut sim, &city, &ground, &forces, locker);
        if sim.purse.carried.is_empty() {
            press(&mut sim, &city, &ground, &forces, locker);
        }
        assert_eq!(sim.purse.carried.len(), get().belongings.len(), "{}", sim.subtitle_zh);
        assert!(sim.purse.at_home.is_empty());
        let item = sim.purse.carried[0];
        let offer = sim.buyer_offer(item);
        let value = get().belongings[item as usize].value_yuan;
        assert!(offer > 0.0 && offer < value * 0.6, "{offer} of {value}");
        let cash0 = sim.purse.cash;
        assert!(sim.sell_carried());
        assert_eq!(sim.purse.cash, cash0 + offer);
    }

    #[test]
    fn aid_comes_weekly_then_wants_the_slip_then_stops() {
        let (city, ground, forces) = world();
        let e = get();
        let mut sim = on_day(&city, &ground, &forces, 6, 15.0);
        sim.body.temp = 37.0;
        assert!(sim.market.hub_open);
        assert!(sim.aid_refusal().is_none(), "no papers in the first weeks");
        let hour = sim.hour;
        sim.hour = DAWN_HOUR + (e.num("hub", "aid_papers_from_day") + 1.0) * 24.0 + 3.0;
        assert!(sim.aid_refusal().is_some(), "then no slip, no parcel");
        sim.occ.slip = true;
        assert!(sim.aid_refusal().is_none());
        sim.hour = DAWN_HOUR + (e.num("hub", "aid_until_day") + 1.0) * 24.0 + 3.0;
        assert!(sim.aid_refusal().is_some(), "then only pensioners, the disabled and large families");
        sim.hour = hour;
        let hub = sim.hub_place().unwrap();
        step_into(&mut sim, &city, &ground, &forces, hub);
        let food0 = sim.inv.food;
        let h0 = sim.hour;
        assert!(sim.get_aid(&city), "{}", sim.subtitle_zh);
        assert!(sim.hour - h0 >= get().num("hub", "aid_queue_h_from") - 1e-3, "the line takes hours");
        assert_eq!(sim.inv.food, food0 + get().num("hub", "aid_food_rations") as u32);
        assert!(sim.aid_refusal().is_some(), "not again so soon");
        sim.hour += get().num("hub", "aid_every_days") * 24.0;
        assert!(sim.aid_refusal().is_none(), "a week on");
    }

    #[test]
    fn water_at_the_hub_once_a_week() {
        let (city, ground, forces) = world();
        let mut sim = on_day(&city, &ground, &forces, 7, 12.0);
        sim.body.temp = 37.0;
        let hub = sim.hub_place().unwrap();
        step_into(&mut sim, &city, &ground, &forces, hub);
        let w0 = sim.inv.water;
        assert!(sim.fetch_water(&city), "{}", sim.subtitle_zh);
        assert_eq!(sim.inv.water, w0 + get().num("hub", "water_litres") as u32);
        assert!(!sim.fetch_water(&city), "one fill a week");
        sim.hour += 24.0 * (get().num("hub", "water_every_days") - 1.0);
        assert!(sim.next_water_day().is_some(), "not yet");
        sim.hour += 24.0;
        assert!(sim.next_water_day().is_none(), "a week on");
    }

    #[test]
    fn e_at_the_hub_desks_fills_the_cans_and_hands_out_the_parcel() {
        let (city, ground, forces) = world();
        let mut sim = on_day(&city, &ground, &forces, 9, 12.0);
        sim.body.temp = 37.0;
        sim.hour = (sim.hour / 24.0).floor() * 24.0 + get().num("hub", "open_from") + 0.1;
        let hub = sim.hub_place().unwrap();
        step_into(&mut sim, &city, &ground, &forces, hub);
        assert!(sim.hub_working());
        let desks = sim.market.desks.clone();
        let w0 = sim.inv.water;
        press(&mut sim, &city, &ground, &forces, desks[0]);
        assert_eq!(sim.inv.water, w0 + get().num("hub", "water_litres") as u32, "prompt {:?}, said {}", sim.prompt, sim.subtitle_zh);
        let f0 = sim.inv.food;
        press(&mut sim, &city, &ground, &forces, desks[1]);
        assert_eq!(sim.inv.food, f0 + get().num("hub", "aid_food_rations") as u32, "prompt {:?}, said {}", sim.prompt, sim.subtitle_zh);
    }

    #[test]
    fn detention_takes_your_cash_and_soldiers_take_your_valuables() {
        let mut purse_sim = {
            let (city, _) = crate::load_heihe().unwrap();
            WorldSim::new(&city)
        };
        purse_sim.purse.cash = 400.0;
        let took = purse_sim.take_cash(0.5);
        assert_eq!(took, 200.0);
        purse_sim.purse.carried = vec![0, 1];
        purse_sim.lose_purse_on_detention();
        assert_eq!(purse_sim.purse.cash, 0.0);
        assert!(purse_sim.purse.carried.is_empty());
        let n = purse_sim.purse.at_home.len();
        let gone = purse_sim.loot_home_belongings(0.34);
        assert!(gone >= 1 && purse_sim.purse.at_home.len() == n - gone);
        // The most valuable goes first.
        let e = get();
        let top = e.belongings.iter().map(|b| b.value_yuan).fold(0.0f32, f32::max);
        assert!(purse_sim.purse.at_home.iter().all(|&i| e.belongings[i as usize].value_yuan < top));
    }

    #[test]
    fn an_old_save_is_dealt_a_purse_when_it_loads() {
        let (city, ground, forces) = world();
        let sim = on_day(&city, &ground, &forces, 8, 9.0);
        let bytes = crate::save::to_bytes(&sim).unwrap();
        // Strip the purse and the market, as a save from before L4 has neither.
        let mut json = Vec::new();
        use std::io::Read;
        flate2::read::GzDecoder::new(&bytes[..]).read_to_end(&mut json).unwrap();
        let mut v: serde_json::Value = serde_json::from_slice(&json).unwrap();
        let w = v.get_mut("world").unwrap().as_object_mut().unwrap();
        w.remove("purse");
        w.remove("market");
        let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        use std::io::Write;
        gz.write_all(&serde_json::to_vec(&v).unwrap()).unwrap();
        let mut old = crate::save::from_bytes(&gz.finish().unwrap()).unwrap();
        assert!(!old.purse.dealt && !old.market.open);
        old.tick(&city, &ground, &forces, &SimInput::default(), 0.05);
        assert!(old.purse.dealt && old.purse.cash > 0.0);
        assert!(old.market.open, "the market is there on day 9");
    }

    #[test]
    fn the_stalls_stand_along_the_market_street_east_of_the_crossing() {
        let (city, ground, _) = world();
        let spots = stall_spots(&city, &ground, sellers().len());
        assert_eq!(spots.len(), sellers().len());
        let e = get();
        let street = city.roads.iter().filter(|r| r.name == e.text("market", "street")).collect::<Vec<_>>();
        let spots: Vec<P2> = spots.iter().map(|s| s.0).collect();
        for (k, p) in spots.iter().enumerate() {
            let off = street.iter().map(|r| crate::geom::dist_to_polyline(*p, &r.line)).fold(f32::MAX, f32::min);
            eprintln!("stall {k} at ({:.1}, {:.1}), {off:.1} m off the street's line", p.x, p.y);
            assert!(off < 12.0, "stall {k} is {off} m off the street");
        }
        for w in spots.windows(2) {
            assert!(w[1].x > w[0].x - 0.5, "east along the street");
            assert!(w[0].dist(w[1]) < e.num("market", "spacing_m") * 3.0);
        }
        // Out of sight of the checkpoint at the crossing: buying at a stall
        // in their sight would be walking round them.
        let o = crate::occupation::get();
        let sight = o.num("checkpoints", "watch_m") + 5.0;
        for (x, y) in o.pairs("checkpoints", "posts") {
            let at = P2::new(x, y);
            let nearest = spots.iter().map(|p| p.dist(at)).fold(f32::MAX, f32::min);
            assert!(nearest > sight, "a stall {nearest:.0} m from the checkpoint at {at:?}");
        }
    }

    #[test]
    fn every_number_in_the_table_says_where_it_comes_from() {
        let src = std::fs::read_to_string(crate::data_dir().join("money.json")).unwrap();
        assert!(!src.contains("DRAFT"), "a number still marked DRAFT");
        fn walk(v: &serde_json::Value, path: &str, n: &mut usize) {
            match v {
                serde_json::Value::Object(m) => {
                    for (k, x) in m {
                        if let Some(stem) = k.strip_suffix("_basis") {
                            let b = x.as_str().unwrap_or("");
                            assert!(["reported", "derived", "play"].contains(&b), "{path}/{k} = {b}");
                            assert!(m.contains_key(&format!("{stem}_src")), "{path}/{stem} has a basis but no source");
                            *n += 1;
                        }
                        walk(x, &format!("{path}/{k}"), n);
                    }
                }
                serde_json::Value::Array(a) => a.iter().for_each(|x| walk(x, path, n)),
                _ => {}
            }
        }
        let mut n = 0;
        walk(&get().root, "", &mut n);
        assert!(n > 50, "{n} sourced numbers");
    }

    #[test]
    fn the_table_reads_and_prices_run_on_two_tracks() {
        let e = get();
        assert!(!e.goods.is_empty() && !e.belongings.is_empty());
        let level = |track: &str, day: f32| e.curve("prices", track, day);
        // Packaged goods three to five times dearer in the first month, about
        // twice by month six; local produce near what it was.
        let peak = (0..30).map(|d| level("packaged", d as f32)).fold(0.0f32, f32::max);
        assert!((3.0..=5.0).contains(&peak), "packaged peak {peak}");
        let m6 = level("packaged", 180.0);
        assert!((1.6..=2.6).contains(&m6), "packaged at six months {m6}");
        assert!(level("local", 180.0) < 1.4, "local produce at six months");
        assert!(level("medicine", 90.0) >= 3.0, "medicine by month three");
        assert_eq!(e.curve("prices", "packaged", -5.0), level("packaged", 0.0));
    }
}
