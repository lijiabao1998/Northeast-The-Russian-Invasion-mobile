//! The ground floor along a street: one shop after another between its piers, their
//! boards joined into a band over them, as on every street in the photographs.

use super::*;

/// The head of a room's front door (interior::Interior::append_exterior_portal frames it).
pub(super) const DOOR_HEAD: f32 = 2.30;
/// The shop windows of a room you can go into: their sill and head (crate::shot).
const ROOM_SILL: f32 = 0.78;
const ROOM_HEAD: f32 = 2.45;

/// What the shops trade in, as it is written over the door: in Chinese and, in this
/// town, in Russian under it. Kinds of shop, nobody's name.
pub const TRADES: [(&str, &str); 48] = [
    ("便利店", "продукты"),
    ("烟酒", "табак алкоголь"),
    ("药店", "аптека"),
    ("理发", "парикмахерская"),
    ("饺子馆", "пельмени"),
    ("烧烤", "шашлык"),
    ("早餐", "завтраки"),
    ("五金", "хозтовары"),
    ("皮草", "меха"),
    ("手机", "телефоны"),
    ("服装", "одежда"),
    ("鞋店", "обувь"),
    ("水果", "фрукты"),
    ("旅店", "гостиница"),
    ("俄货", "русские товары"),
    ("美甲", "маникюр"),
    ("足疗", "массаж"),
    ("眼镜", "оптика"),
    ("牙科", "стоматология"),
    ("茶叶", "чай"),
    ("面馆", "лапша"),
    ("麻辣烫", "малатан"),
    ("打印", "печать"),
    ("干洗", "химчистка"),
    ("窗帘", "шторы"),
    ("家电", "бытовая техника"),
    ("玩具", "игрушки"),
    ("箱包", "сумки"),
    ("蛋糕", "торты"),
    ("超市", "супермаркет"),
    ("熟食", "кулинария"),
    ("羽绒服", "пуховики"),
    ("渔具", "рыбалка"),
    ("照相", "фото"),
    ("书店", "книги"),
    ("钟表", "часы"),
    ("汽配", "автозапчасти"),
    ("花店", "цветы"),
    ("浴池", "баня"),
    ("饭店", "ресторан"),
    ("咖啡", "кофе"),
    ("童装", "детская одежда"),
    ("床品", "постельное бельё"),
    ("化妆品", "косметика"),
    ("翻译", "переводы"),
    ("换汇", "обмен"),
    ("保险", "страхование"),
    ("粮油", "крупы масло"),
];

/// The same trades written down a board that hangs out over the pavement.
pub const DOWN: u8 = 48;
/// The numbers of the blocks of flats, from this one for number 1.
pub const HOUSE: u8 = 96;
pub const HOUSES: u8 = 24;
/// What is written on boards that are nobody's shop, from this one on: along the river,
/// on the monuments. The last of them is written downwards.
pub const NOTICE: u8 = 120;
pub const NOTICES: [&str; 7] = ["望江亭", "镜泊湖", "中国边防", "禁止下江", "严禁越界", "跨江索道", "中国"];
/// A board with nothing on it.
pub const BLANK: u8 = 127;

/// The code of one of the NOTICES.
pub fn notice(words: &str) -> u8 {
    let k = NOTICES.iter().position(|w| *w == words);
    debug_assert!(k.is_some(), "{words} is on no sheet");
    k.map_or(BLANK, |k| NOTICE + k as u8)
}

/// Which ink a trade's letters have: white, gold or red. The board behind is a colour
/// it can be read on.
pub fn ink(trade: u8) -> u8 {
    [0, 1, 0, 0, 1, 2, 2, 0, 1, 0, 0, 2, 2, 1, 0, 0, 1, 0, 2, 1, 2, 0, 0, 0][trade as usize % 24]
}

fn board(pal: &Palette, trade: u8, h: f32) -> Rgb {
    let of = match ink(trade) {
        0 => ["plate_blue", "medallion_red", "awning_teal", "curtain_maroon", "shopfront", "plate_blue"],
        1 => ["medallion_red", "curtain_maroon", "shopfront", "curtain_green", "medallion_red", "bench_wood"],
        _ => ["tile_white", "trike_yellow", "central_cream", "tile_white", "bay_yellow", "tile_white"],
    };
    pal.get(of[(h * 5.99) as usize])
}

/// One shop's stretch of the wall.
struct Plot<'a> {
    s: (f32, f32),
    front: Option<&'a Front>,
    seed: i64,
}

/// The heights of a shop front: its glass ends at `head`, its board runs from `low` to
/// `high`.
struct Levels {
    head: f32,
    low: f32,
    high: f32,
}

/// The ground floor of a wall with shops along it.
pub(super) fn along(w: &mut Wall, st: &Style, wall: usize, span: (f32, f32), fronts: &[&Front], boards: &[(f32, f32)]) {
    let pal = st.pal;
    let ground = st.ground;
    let lv = if ground >= 3.7 {
        Levels { head: 2.72, low: 2.98, high: ground - 0.15 }
    } else {
        // A single low storey: the board sits straight on the door's head.
        let head = (ground - 0.62).clamp(1.9, 2.72);
        Levels { head, low: head + 0.10, high: ground - 0.06 }
    };

    // The rooms where they are, shops in the gaps between them.
    let end = 0.30;
    let mut plots: Vec<Plot> = Vec::new();
    let mut from = end;
    let mut key = 0i64;
    let fill = |a: f32, b: f32, plots: &mut Vec<Plot>, key: &mut i64| {
        if b - a < 1.9 {
            return;
        }
        let n = ((b - a) / 3.5).round().max(1.0);
        let step = (b - a) / n;
        for k in 0..n as u32 {
            *key += 1;
            plots.push(Plot { s: (a + step * k as f32, a + step * (k + 1) as f32), front: None, seed: st.b.id.wrapping_add((wall as i64 * 37 + *key) * 373) });
        }
    };
    let mut order: Vec<&Front> = fronts.to_vec();
    order.sort_by(|a, b| a.from.total_cmp(&b.from));
    for f in order {
        if f.to - f.from.max(from) < 0.8 {
            continue;
        }
        fill(from, f.from, &mut plots, &mut key);
        plots.push(Plot { s: (f.from.max(from), f.to), front: Some(f), seed: st.b.id.wrapping_add(f.id * 7919) });
        from = f.to;
    }
    fill(from, w.len - end, &mut plots, &mut key);

    // The face of the wall, and what is in each opening.
    let mut holes: Vec<Hole> = Vec::new();
    for p in &plots {
        match p.front {
            Some(f) => openings(f, ground - 0.1, &mut holes),
            None => holes.push(Hole { s0: p.s.0 + 0.22, s1: p.s.1 - 0.22, h0: 0.0, h1: lv.head }),
        }
    }
    Hole::tidy(&mut holes, 0.05, w.len - 0.05);
    st.skin(w.soup);
    w.pierced(span, (0.0, ground), &holes, SKIN, st.wall);

    for p in &plots {
        match p.front {
            Some(f) => room(w, st, f, p.seed),
            None => shop(w, st, p, &lv),
        }
        if p.front.is_none_or(|f| f.shop) {
            fascia(w, st, p, &lv, boards);
        }
    }

    // The ledge the upper storeys stand on, snow along it.
    w.soup.pen(Surface::Concrete, 1.0, 0.5);
    let ledge = if st.central() { 0.22 } else { 0.18 };
    w.solid((span.0, span.1), (ground - 0.11, ground + 0.07), (SKIN, ledge), st.trim);

    // On the piers: the number of the house, a meter box, a notice or two.
    for (k, pair) in plots.windows(2).enumerate() {
        let s = pair[0].s.1;
        if pair[0].front.is_some() || pair[1].front.is_some() {
            continue;
        }
        let seed = pair[0].seed.wrapping_mul(31);
        let t = hash01(seed, 301);
        if k == 0 {
            plate(w, st, s, 1.95, seed);
        } else if t < 0.16 {
            w.soup.pen(Surface::Steel, 0.8, 0.35);
            w.solid((s - 0.15, s + 0.15), (1.25, 1.72), (SKIN, SKIN + 0.12), pal.get("shutter").mix(pal.get("lamp_post"), 0.35));
        } else if t < 0.42 {
            notices(w, st, s, seed);
        }
        if hash01(seed, 302) < 0.40 {
            st.skin(w.soup);
            w.stain(st, (s - 0.20, s + 0.20), (0.1, 2.6), SKIN + 0.004, st.wall, 0.85);
        }
    }
}

/// The blue enamel plate with the number of the house.
pub(super) fn plate(w: &mut Wall, st: &Style, s: f32, h: f32, seed: i64) {
    let pal = st.pal;
    w.soup.plain();
    let blue = pal.get("plate_blue").mix(pal.get("lamp_post"), 0.25 * hash01(seed, 311));
    w.face((s - 0.17, s + 0.17), (h - 0.11, h + 0.11), SKIN + 0.012, blue);
    let white = pal.get("tile_white");
    w.face((s - 0.11, s - 0.03), (h - 0.055, h + 0.055), SKIN + 0.018, white);
    w.face((s + 0.02, s + 0.11), (h - 0.055, h + 0.055), SKIN + 0.018, white);
}

/// Papers pasted one over another.
pub(super) fn notices(w: &mut Wall, st: &Style, s: f32, seed: i64) {
    let pal = st.pal;
    w.soup.plain();
    for k in 0..2 + (hash01(seed, 320) * 2.9) as u32 {
        let c = pal.get(["tile_cream", "tile_white", "medallion_red", "trike_yellow", "tile_white"][(hash01(seed, 330 + k) * 4.99) as usize]).mix(pal.get("parapet"), 0.25);
        let (x, y) = (s - 0.16 + 0.26 * hash01(seed, 340 + k), 1.12 + 0.62 * hash01(seed, 350 + k));
        let (a, b) = (0.10 + 0.05 * hash01(seed, 360 + k), 0.14 + 0.07 * hash01(seed, 370 + k));
        w.face((x - a, x + a), (y - b, y + b), SKIN + 0.006 + 0.003 * k as f32, c);
    }
}

/// The frames of a shop's glass: dark, bronze or white.
fn frames(st: &Style, seed: i64) -> Rgb {
    let pal = st.pal;
    match hash01(seed, 401) {
        t if t < 0.52 => pal.get("shopfront"),
        t if t < 0.72 => pal.get("roof_port_brown").mix(pal.get("shopfront"), 0.45),
        t if t < 0.88 => pal.get("shutter").mix(pal.get("lamp_post"), 0.4),
        _ => pal.get("window_frame"),
    }
}

fn shop(w: &mut Wall, st: &Style, p: &Plot, lv: &Levels) {
    let pal = st.pal;
    let seed = p.seed;
    let h = |k: u32| hash01(seed, k);
    let s = (p.s.0 + 0.22, p.s.1 - 0.22);
    let head = lv.head;
    let lit = h(200) < 0.7;
    let shut = h(410) < if st.kind == Kind::LowBrick { 0.34 } else { 0.15 };
    w.soup.pen(st.of, 0.0, (st.grime + 0.2).min(1.0));
    w.jamb(s, (0.0, head), (PANE, SKIN), st.wall);

    // The box its shutter rolls into, or the beam over the glass.
    let iron = pal.get("shutter").mix(pal.get("lamp_post"), 0.25 + 0.4 * h(411));
    w.soup.pen(Surface::Steel, 0.9, 0.35);
    w.solid((s.0 - 0.06, s.1 + 0.06), (head, lv.low + 0.01), (SKIN, 0.215), iron);

    if shut {
        let c = match h(412) {
            t if t < 0.45 => pal.get("shutter"),
            t if t < 0.70 => pal.get("shutter").mix(pal.get("roof_metal_blue"), 0.55),
            t if t < 0.86 => pal.get("shutter").mix(pal.get("awning_teal"), 0.5),
            _ => pal.get("parapet").mix(pal.get("roof_port_brown"), 0.3),
        };
        w.soup.pen(Surface::Steel, 0.0, 0.35 + 0.6 * h(413));
        // Its slats run across.
        w.soup.pen.turn = 64;
        w.face(s, (0.07, head), PANE + 0.02, c);
        w.soup.plain();
        w.solid(s, (0.0, 0.09), (PANE, PANE + 0.06), iron.mix(pal.get("asphalt"), 0.4));
        let mid = (s.0 + s.1) * 0.5;
        w.face((mid - 0.08, mid + 0.08), (0.55, 0.62), PANE + 0.035, pal.get("rail_iron"));
        if h(414) < 0.6 {
            let x = s.0 + 0.4 + h(415) * (s.1 - s.0 - 0.8);
            w.face((x - 0.16, x + 0.16), (1.15, 1.60), PANE + 0.03, pal.get("tile_white"));
            w.face((x - 0.11, x + 0.11), (1.40, 1.47), PANE + 0.035, pal.get("medallion_red"));
        }
        step(w, st, (s.0, s.1), seed, false);
        return;
    }

    let frame = frames(st, seed);
    let half = (0.46 + 0.36 * h(420)).min((s.1 - s.0) * 0.36);
    let at = match h(421) {
        t if t < 0.42 => (s.0 + s.1) * 0.5,
        t if t < 0.71 => s.0 + half + 0.04,
        _ => s.1 - half - 0.04,
    };
    let d = (at - half, at + half);
    // Under the glass a low wall, tiled or in granite.
    let riser = 0.30 + 0.25 * h(422);
    let low = match h(423) {
        t if t < 0.4 => pal.get("granite_dark"),
        t if t < 0.7 => st.trim,
        t if t < 0.85 => pal.get("baroque_red").mix(pal.get("roof_port_brown"), 0.4),
        _ => pal.get("shopfront"),
    };
    for (k, side) in [(s.0, d.0), (d.1, s.1)].into_iter().enumerate() {
        if side.1 - side.0 < 0.12 {
            continue;
        }
        w.soup.pen(Surface::Stone, 0.5, 0.5);
        w.solid(side, (0.0, riser), (PANE, SKIN - 0.01), low);
        w.window(side, (riser, head), PANE, frame, Window::Shop, lit, (seed as f32 * 0.37 + k as f32 * 0.31 + h(424)).rem_euclid(1.0));
    }
    let quilted = st.winter && h(425) < 0.55;
    if quilted {
        curtain(w, st, d, head, seed);
        w.window(d, (2.10, head), PANE, frame, Window::Stair, lit, h(426));
    } else {
        w.window(d, (0.0, head), PANE, frame, Window::Door, lit, h(426));
    }
    if h(427) < 0.5 {
        // New Year couplets either side of the door, last year's, and the line over it.
        w.soup.plain();
        let red = pal.get("medallion_red").mix(pal.get("tile_cream"), 0.35 * h(428));
        for x in [d.0 - 0.07, d.1 + 0.07] {
            let on = if x < s.0 || x > s.1 { SKIN } else { PANE };
            w.face((x - 0.065, x + 0.065), (0.62, 2.02), on + 0.008, red);
        }
        w.face((d.0 + 0.05, d.1 - 0.05), (2.12, 2.26), PANE + 0.06, red);
    }
    step(w, st, (d.0 - 0.28, d.1 + 0.28), seed, matches!(st.kind, Kind::TanTile | Kind::LowBrick) && h(429) < 0.6);

    // What stands outside: cartons, crates of cabbage, a board on legs.
    if h(430) < 0.30 {
        let free = if d.0 - s.0 > s.1 - d.1 { (s.0 - 0.1, d.0 - 0.3) } else { (d.1 + 0.3, s.1 + 0.1) };
        if free.1 - free.0 > 0.5 {
            let mut x = free.0;
            for k in 0..3 {
                let (wide, tall) = (0.34 + 0.18 * h(440 + k), 0.22 + 0.30 * h(450 + k));
                if x + wide > free.1 {
                    break;
                }
                let c = pal.get(["bench_wood", "tile_tan", "plate_blue", "trike_red", "tile_tan"][(h(460 + k) * 4.99) as usize]);
                w.soup.pen(if k % 2 == 0 { Surface::Wood } else { Surface::Plain }, 0.7, 0.3);
                w.solid((x, x + wide), (0.0, tall), (SKIN, LOW + 0.08), c);
                x += wide + 0.05;
            }
        }
    }
    if h(470) < 0.24 {
        awning(w, st, s, lv, seed);
    }
}

/// The quilt that hangs in every doorway through the winter.
fn curtain(w: &mut Wall, st: &Style, d: (f32, f32), head: f32, seed: i64) {
    let pal = st.pal;
    let c = match hash01(seed, 480) {
        t if t < 0.50 => pal.get("curtain_green"),
        t if t < 0.80 => pal.get("curtain_maroon"),
        _ => pal.get("plate_blue").mix(pal.get("shopfront"), 0.55),
    };
    let top = head.min(2.12);
    let front = PANE + 0.075;
    w.soup.plain();
    w.face((d.0, d.1), (0.0, top), PANE, pal.get("shopfront"));
    let mid = (d.0 + d.1) * 0.5;
    let stitch = c.mix(pal.get("asphalt"), 0.45);
    for (a, b) in [(d.0 + 0.03, mid - 0.008), (mid + 0.008, d.1 - 0.03)] {
        w.solid((a, b), (0.06, top - 0.04), (PANE, front), c);
        // Quilted in squares; a strip of clear plastic to look through.
        for k in 1..3 {
            let x = a + (b - a) * k as f32 / 3.0;
            w.face((x - 0.008, x + 0.008), (0.10, top - 0.08), front + 0.003, stitch);
        }
        for k in 1..6 {
            let y = 0.06 + (top - 0.1) * k as f32 / 6.0;
            w.face((a, b), (y - 0.008, y + 0.008), front + 0.003, stitch);
        }
        w.face((a + (b - a) * 0.30, a + (b - a) * 0.70), (1.42, 1.66), front + 0.005, pal.get("glass_day").mix(pal.get("shopfront"), 0.35));
    }
}

/// Granite steps, with a rail either side where they are steep.
fn step(w: &mut Wall, st: &Style, s: (f32, f32), seed: i64, rails: bool) {
    let pal = st.pal;
    w.soup.pen(Surface::Slabs, 0.45, 0.4);
    w.solid(s, (0.0, 0.14), (0.0, 0.50), pal.get("granite_paving"));
    if hash01(seed, 490) < 0.5 {
        w.solid((s.0 + 0.08, s.1 - 0.08), (0.14, 0.24), (0.0, 0.26), pal.get("granite_dark"));
    }
    if rails {
        let iron = pal.get("shutter").mix(pal.get("lamp_post"), 0.5);
        w.soup.plain();
        for x in [s.0 + 0.04, s.1 - 0.04] {
            let (foot, knee) = (w.at(x, 0.14, 0.46), w.at(x, 0.94, 0.46));
            let (back, top) = (w.at(x, 0.14, SKIN), w.at(x, 1.04, SKIN));
            w.soup.beam(foot, knee, 0.042, iron);
            w.soup.beam(knee, top, 0.042, iron);
            w.soup.beam(back, top, 0.042, iron);
        }
    }
}

/// A striped canvas on its frame, let down over the window.
fn awning(w: &mut Wall, st: &Style, s: (f32, f32), lv: &Levels, seed: i64) {
    let pal = st.pal;
    let one = pal.get(["awning_teal", "medallion_red", "roof_metal_blue", "curtain_green"][(hash01(seed, 500) * 3.99) as usize]);
    let two = pal.get("tile_cream").mix(one, if hash01(seed, 501) < 0.5 { 0.0 } else { 0.85 });
    let (high, low, reach) = (lv.low - 0.02, lv.low - 0.46, 0.92);
    let n = ((s.1 - s.0) / 0.36).round().max(1.0) as u32;
    let step = (s.1 - s.0) / n as f32;
    for k in 0..n {
        let c = if k % 2 == 0 { one } else { two };
        let x = (s.0 + step * k as f32, s.0 + step * (k + 1) as f32);
        w.soup.pen(Surface::Plain, 0.75, 0.0);
        w.slope(x, (high, 0.215), (low, reach), c);
        w.soup.plain();
        w.face(x, (low - 0.16, low), reach, c.mix(pal.get("asphalt"), 0.12));
    }
    // The open end of it.
    let far = w.far_end();
    let x = if far { s.1 } else { s.0 };
    let t = [w.at(x, high, 0.215), w.at(x, low, reach), w.at(x, low, 0.215)];
    let n = world_dir(if far { w.dir } else { w.dir.mul(-1.0) });
    // Wound so that it faces out of the end.
    let (u, v) = ([0, 1, 2].map(|i| t[1][i] - t[0][i]), [0, 1, 2].map(|i| t[2][i] - t[0][i]));
    let outward = (u[1] * v[2] - u[2] * v[1]) * n[0] + (u[2] * v[0] - u[0] * v[2]) * n[1] + (u[0] * v[1] - u[1] * v[0]) * n[2] > 0.0;
    w.soup.tri(if outward { t } else { [t[0], t[2], t[1]] }, n, one.mix(pal.get("asphalt"), 0.25));
}

/// The board over a shop, from pier to pier.
fn fascia(w: &mut Wall, st: &Style, p: &Plot, lv: &Levels, boards: &[(f32, f32)]) {
    let pal = st.pal;
    let h = |k: u32| hash01(p.seed, k);
    if lv.high - lv.low < 0.25 {
        return;
    }
    let trade = (h(600) * (TRADES.len() as f32 - 0.01)) as u8;
    let c = board(pal, trade, h(601)).mix(pal.get("parapet"), 0.18 * h(602));
    let s = (p.s.0 + 0.015, p.s.1 - 0.015);
    let lit = h(603) < 0.62;
    let style = (h(604) * 3.99) as u8;
    // Where the map names a shop its own board hangs in front of this one.
    let named = boards.iter().any(|b| b.0 < s.1 && b.1 > s.0);
    let front = 0.19;
    w.sign(s, (lv.low, lv.high), front, c, if named { BLANK } else { trade }, ink(trade), lit && !named, style);
    w.soup.pen(Surface::Plain, 1.0, 0.0);
    w.end(s, (lv.low, lv.high), (SKIN, front), c.mix(pal.get("asphalt"), 0.3));
    w.top(s, lv.high, (SKIN, front), c);
    // Now and then a second one hangs out over the pavement, to be read from along the
    // street.
    if h(610) < 0.22 && st.floors > 0 && p.front.is_none() && !named {
        let x = p.s.1;
        let (low, high) = (st.ground + 0.40, st.ground + 0.40 + 1.18);
        let (near, reach) = (SKIN + 0.10, SKIN + 0.10 + 0.66);
        w.soup.plain();
        let iron = pal.get("rail_iron");
        for y in [low + 0.14, high - 0.14] {
            w.solid((x - 0.02, x + 0.02), (y - 0.02, y + 0.02), (SKIN, near), iron);
        }
        w.soup.pen(Surface::Plain, 0.9, 0.0);
        let thick = (x - 0.06, x + 0.06);
        w.top(thick, high, (near, reach), c);
        w.sign(thick, (low, high), reach, c, BLANK, 0, lit, 0);
        w.end_sign(thick, (low, high), (near, reach), c, trade + DOWN, ink(trade), lit, style);
    }
}

/// The openings of a room's street side, up to `limit`.
pub(super) fn openings(f: &Front, limit: f32, holes: &mut Vec<Hole>) {
    holes.push(Hole { s0: f.door.0, s1: f.door.1, h0: 0.0, h1: DOOR_HEAD.min(limit) });
    holes.extend(f.windows.iter().map(|v| Hole { s0: v.0, s1: v.1, h0: ROOM_SILL, h1: ROOM_HEAD.min(limit) }));
}

/// How far out of the outline the second door of a room hangs: behind the first there is
/// a lobby against the cold.
pub(super) fn leaf(f: &Front) -> f32 {
    -f.inset - 0.34
}

/// The street side of a room you can go into: its windows and its doorway. The door
/// itself is the game's: it opens, and can be broken in.
pub(super) fn room(w: &mut Wall, st: &Style, f: &Front, seed: i64) {
    let pal = st.pal;
    let h = |k: u32| hash01(seed, k);
    let lit = h(200) < if f.shop { 0.7 } else { 0.42 };
    let back = leaf(f);
    let wall = st.wall.mix(pal.get("asphalt"), 0.25);
    w.soup.pen(Surface::Concrete, 0.0, 0.5);
    w.jamb(f.door, (0.0, DOOR_HEAD), (back, SKIN), wall);
    w.top(f.door, 0.004, (back, 0.02), pal.get("granite_dark").mix(pal.get("asphalt"), 0.4));
    if f.shop {
        w.window(f.door, (0.0, DOOR_HEAD), back, frames(st, seed), Window::Door, lit, h(426));
    } else {
        w.soup.pen(Surface::Wood, 0.0, 0.3);
        w.face(f.door, (0.0, DOOR_HEAD), back, pal.get("bench_wood").mix(pal.get("asphalt"), 0.45));
    }
    if f.back {
        return;
    }
    let sill = if f.shop { pal.get("granite_dark") } else { st.trim };
    let frame = if f.shop { frames(st, seed) } else { pal.get("window_frame") };
    let kind = match f.shop {
        true => Window::Shop,
        false if h(431) < 0.6 => Window::Barred,
        false => Window::Flat,
    };
    for (k, v) in f.windows.iter().enumerate() {
        let up = (ROOM_SILL, ROOM_HEAD);
        w.soup.pen(st.of, 0.0, (st.grime + 0.2).min(1.0));
        w.jamb(*v, up, (PANE, SKIN), st.wall);
        w.window(*v, up, PANE, frame, kind, lit, (h(432) + k as f32 * 0.37).fract());
        w.soup.pen(Surface::Stone, 1.0, 0.5);
        w.solid((v.0 - 0.05, v.1 + 0.05), (ROOM_SILL - 0.08, ROOM_SILL), (PANE, SKIN + 0.07), sill);
    }
    let step_at = (f.door.0 - 0.30, f.door.1 + 0.30);
    if f.shop {
        w.soup.pen(Surface::Steel, 0.9, 0.35);
        let iron = pal.get("shutter").mix(pal.get("lamp_post"), 0.25 + 0.4 * h(411));
        w.solid((f.from + 0.20, f.to - 0.20), (2.72, 2.98_f32.min(st.ground)), (SKIN, 0.215), iron);
    } else {
        canopy(w, st, (f.door.0 - 0.45, f.door.1 + 0.45), 2.60, seed);
        plate(w, st, f.door.1 + 0.62, 1.95, seed);
        notices(w, st, f.door.0 - 0.60, seed);
    }
    w.soup.pen(Surface::Slabs, 0.45, 0.4);
    w.solid(step_at, (0.0, 0.07), (0.0, 0.62), pal.get("granite_paving"));
}

/// A slab over a door, snow on it, and a lamp under it.
pub(super) fn canopy(w: &mut Wall, st: &Style, s: (f32, f32), h: f32, seed: i64) {
    let pal = st.pal;
    let reach = 0.95 + 0.25 * hash01(seed, 510);
    let c = pal.get("parapet").mix(st.trim, 0.5);
    w.soup.pen(Surface::Concrete, 1.0, 0.7);
    w.solid(s, (h, h + 0.13), (SKIN, reach), c);
    // Painted along its edge.
    w.soup.pen(Surface::Plaster, 0.0, 0.8);
    w.face(s, (h + 0.01, h + 0.12), reach + 0.006, st.band.mix(pal.get("parapet"), 0.35));
    if hash01(seed, 511) < 0.65 {
        let x = (s.0 + s.1) * 0.5;
        w.sign((x - 0.11, x + 0.11), (h - 0.20, h - 0.04), SKIN + 0.12, pal.get("glass_lit"), BLANK, 0, hash01(seed, 512) < 0.7, 0);
        w.soup.plain();
        w.top((x - 0.13, x + 0.13), h - 0.035, (SKIN, SKIN + 0.14), pal.get("rail_iron"));
    }
}
