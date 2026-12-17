//! The storeys over the shops, or all of them where there are no shops: the windows, the
//! stairs, the balconies, and what people have screwed to the wall outside.

use super::*;

/// What stands over what: the same on every floor.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Of {
    Window,
    /// The landings of the stairs, with the door to them at the foot.
    Stair,
    Balcony,
    /// A bay window.
    Oriel,
}

#[derive(Clone, Copy, Debug)]
struct Column {
    of: Of,
    s: (f32, f32),
    k: usize,
}

fn columns(st: &Style, len: f32) -> Vec<Column> {
    if st.flats() && len < 16.0 && len < st.longest * 0.55 {
        // The end of a block: bare, or one small window to a floor.
        let mid = len * 0.5;
        return if st.h(8200) < 0.6 && len > 3.0 { vec![Column { of: Of::Window, s: (mid - 0.48, mid + 0.48), k: 0 }] } else { Vec::new() };
    }
    let (count, first, step) = bays(len);
    let wide = match st.kind {
        Kind::TanTile => 0.36,
        Kind::YellowCrimson => 0.34,
        Kind::CentralClassical => 0.30,
        _ => 0.27,
    };
    let mut out = Vec::with_capacity(count);
    let mut k = 0;
    while k < count {
        let c = first + k as f32 * step;
        let (of, s, n) = match st.kind {
            _ if st.flats() && k % 4 == 3 => (Of::Stair, (c - 0.5, c + 0.5), 1),
            Kind::YellowCrimson if k % 4 == 1 && k + 1 < count => (Of::Balcony, (c - step * 0.46, c + step * 1.46), 2),
            Kind::TanTile if k % 4 == 1 => (Of::Balcony, (c - step * 0.45, c + step * 0.45), 1),
            Kind::SalmonYellow if k % 3 == 1 => (Of::Oriel, (c - step * 0.40, c + step * 0.40), 1),
            _ => (Of::Window, (c - step * wide, c + step * wide), 1),
        };
        out.push(Column { of, s, k });
        k += n;
    }
    out
}

/// What is in an opening of the wall.
#[derive(Clone, Copy, Debug)]
struct Opening {
    of: Of,
    hole: Hole,
    k: usize,
}

/// How a flat's windows are made: some have the old ones still.
fn glazing(st: &Style, low: bool, seed: i64) -> (Window, Rgb) {
    let pal = st.pal;
    let t = hash01(seed, 71);
    let white = pal.get("window_frame");
    let offices = matches!(st.b.function.as_str(), "Office" | "Public service") || st.kind == Kind::CentralClassical;
    if offices && hash01(st.b.id, 8400) < 0.75 {
        let c = if hash01(st.b.id, 8401) < 0.5 { pal.get("shutter").mix(pal.get("lamp_post"), 0.30) } else { white };
        return (Window::Office, c);
    }
    let old = if st.kind == Kind::LowBrick { 0.42 } else { 0.16 };
    if t < old {
        let paint = ["tile_cream", "foliage_spruce", "bench_wood", "plate_blue", "tile_white"][(hash01(st.b.id, 8402) * 4.99) as usize];
        return (Window::Wood, pal.get(paint).mix(pal.get("tile_cream"), 0.35));
    }
    let c = match hash01(seed, 72) {
        t if t < 0.80 => white.mix(pal.get("parapet"), 0.22 * hash01(seed, 73)),
        t if t < 0.91 => pal.get("roof_port_brown").mix(pal.get("shopfront"), 0.25),
        _ => pal.get("shutter").mix(pal.get("lamp_post"), 0.35),
    };
    (if low && hash01(seed, 74) < 0.6 { Window::Barred } else { Window::Flat }, c)
}

/// The wall above the shops.
#[allow(clippy::too_many_arguments)]
pub(super) fn up(w: &mut Wall, st: &Style, wall: usize, span: (f32, f32), fronts: &[&Front], boards: &[(f32, f32)], bulges: &mut Vec<Bulge>, doors: &mut Vec<(P2, P2)>, ghost: &mut Soup) {
    let pal = st.pal;
    let cols = columns(st, w.len);
    let (_, first, step) = bays(w.len);
    let wseed = st.b.id.wrapping_add(wall as i64 * 191);
    for f in 0..st.floors {
        let base = st.ground + f as f32 * st.floor_h;
        let up = (base, base + st.floor_h);
        // On the street itself.
        let low = base < 0.1;
        let mut openings: Vec<Opening> = Vec::new();
        let mut holes: Vec<Hole> = Vec::new();
        if low {
            for v in fronts {
                shops::openings(v, st.floor_h - 0.1, &mut holes);
            }
        }
        for c in &cols {
            if low && fronts.iter().any(|v| v.from < c.s.1 + 0.15 && v.to > c.s.0 - 0.15) {
                continue;
            }
            let mut put = |of: Of, s: (f32, f32), h: (f32, f32), k: usize| openings.push(Opening { of, hole: Hole { s0: s.0, s1: s.1, h0: h.0, h1: h.1 }, k });
            let window = (base + if low { 1.0 } else { 0.95 }, up.1 - 0.55);
            match c.of {
                Of::Stair if low => put(Of::Stair, (c.s.0 - 0.22, c.s.1 + 0.22), (0.0, (st.floor_h - 0.45).min(2.2)), c.k),
                Of::Stair => put(Of::Stair, c.s, (base + 1.3, up.1 - 0.3), c.k),
                // Nothing hangs out over the pavement as low as a head, nor in front of
                // the board of a shop that has a name (seen from above and from the side).
                Of::Balcony | Of::Oriel if base < 2.8 || (base < 5.0 && boards.iter().any(|b| b.0 - 0.9 < c.s.1 && b.1 + 0.9 > c.s.0)) => {
                    let (n, wide) = if c.s.1 - c.s.0 > 4.0 { (2, 0.62) } else { (1, 0.72) };
                    let part = (c.s.1 - c.s.0) / n as f32;
                    for j in 0..n {
                        let mid = c.s.0 + part * (j as f32 + 0.5);
                        put(Of::Window, (mid - part * wide * 0.5, mid + part * wide * 0.5), window, c.k + j);
                    }
                }
                Of::Balcony | Of::Oriel => {
                    let seed = st.b.id.wrapping_add((f * 1009 + wall * 37 + c.k) as i64 * 379);
                    let open = c.of == Of::Balcony && hash01(seed, 700) < 0.13;
                    if open {
                        put(Of::Balcony, (c.s.0 + 0.35, c.s.1 - 0.35), (base + 0.10, up.1 - 0.45), c.k);
                    }
                    let last = f + 1 == st.floors;
                    balcony(w, st, c, up, open, last, st.h(5000 + (f * 1009 + wall * 37 + c.k) as u32) < 0.42, seed);
                    bulges.push(Bulge { wall: wall as u32, along: c.s, up, out: reach(c.of) });
                    shell(ghost, w, c.s, (base + 1.0, up.1 - 0.35));
                }
                Of::Window => put(Of::Window, c.s, window, c.k),
            }
        }
        holes.extend(openings.iter().map(|o| o.hole));
        Hole::tidy(&mut holes, 0.04, w.len - 0.04);

        // The wall round them, brick at the foot of the low ones.
        st.skin(w.soup);
        let foot = if st.kind == Kind::LowBrick { (st.top * 0.45).min(3.2) } else { 0.0 };
        if base < foot {
            let to = foot.min(up.1);
            w.soup.pen(Surface::Brick, 0.0, (st.grime + 0.1).min(1.0));
            w.pierced(span, (base, to), &holes, SKIN, st.band);
            st.skin(w.soup);
            w.pierced(span, (to, up.1), &holes, SKIN, st.wall);
        } else {
            w.pierced(span, up, &holes, SKIN, st.wall);
        }
        if low {
            for v in fronts {
                shops::room(w, st, v, st.b.id.wrapping_add(v.id * 7919));
            }
        }
        bands(w, st, span, &cols, up, f);

        for o in &openings {
            let seed = st.b.id.wrapping_add((f * 1009 + wall * 37 + o.k) as i64 * 379);
            let lit = st.h(5000 + (f * 1009 + wall * 37 + o.k) as u32) < 0.42;
            let (s, h) = ((o.hole.s0, o.hole.s1), (o.hole.h0, o.hole.h1));
            match o.of {
                Of::Stair if low => {
                    doors.push((w.a.add(w.dir.mul((s.0 + s.1) * 0.5)), w.out));
                    entrance(w, st, s, h.1, seed);
                }
                Of::Balcony => {
                    // The room behind an open one: a window and the door beside it.
                    w.window(s, h, PANE, pal.get("window_frame"), Window::Flat, lit, hash01(seed, 90));
                    w.soup.pen(st.of, 0.0, 0.4);
                    w.jamb(s, h, (PANE, SKIN), st.wall);
                }
                of => window(w, st, s, h, low, of == Of::Stair, lit, seed),
            }
            shell(ghost, w, s, h);
        }
    }

    // Pilasters from the shops to the cornice.
    if matches!(st.kind, Kind::CentralSalmon | Kind::CentralBaroque) && cols.len() > 1 && st.floors > 0 {
        let (lo, hi) = (st.ground + 0.07, st.top - 0.45);
        for k in 0..=cols.len() {
            let x = first - step * 0.5 + k as f32 * step;
            let (a, b) = ((x - 0.22).max(span.0), (x + 0.22).min(span.1));
            w.soup.pen(Surface::Plaster, 0.0, st.grime);
            w.solid((a, b), (lo, hi), (SKIN, 0.21), st.trim);
            w.soup.pen(Surface::Plaster, 1.0, st.grime);
            w.solid((a - 0.06, b + 0.06), (hi - 0.20, hi), (SKIN, 0.26), st.trim);
            w.solid((a - 0.05, b + 0.05), (lo, lo + 0.30), (SKIN, 0.25), st.trim);
        }
    }
    crest(w, st, span, &cols);
    hung(w, st, span, &cols, fronts, wseed);
}

/// How far out of the outline the face of a balcony or a bay window is.
fn reach(of: Of) -> f32 {
    if of == Of::Oriel {
        0.55
    } else {
        1.02
    }
}

/// An opening as the see-through stand-in shows it.
fn shell(ghost: &mut Soup, w: &Wall, s: (f32, f32), h: (f32, f32)) {
    let c = [w.at(s.0, h.0, 0.05), w.at(s.1, h.0, 0.05), w.at(s.1, h.1, 0.05), w.at(s.0, h.1, 0.05)];
    ghost.quad(c, world_dir(w.out), Rgb { r: 1.0, g: 1.0, b: 1.0 });
}

/// The bands that run along a storey.
fn bands(w: &mut Wall, st: &Style, span: (f32, f32), cols: &[Column], up: (f32, f32), f: usize) {
    let pal = st.pal;
    let (base, sill) = (up.0, up.0 + 0.95);
    match st.kind {
        Kind::CentralSalmon => {
            w.soup.pen(Surface::Plaster, 0.0, st.grime);
            w.face(span, (base + 0.12, sill - 0.14), SKIN + 0.012, st.band);
        }
        Kind::CentralBaroque | Kind::CentralClassical if f > 0 => {
            w.soup.pen(Surface::Stone, 1.0, 0.5);
            w.solid(span, (base - 0.07, base + 0.08), (SKIN, SKIN + 0.09), st.trim);
        }
        // Cream tiles at every floor.
        Kind::TanTile => {
            w.soup.pen(Surface::Tile, 0.0, st.grime);
            w.face(span, (base - 0.10, base + 0.16), SKIN + 0.010, st.trim);
        }
        // Crimson under the windows between the balconies: the thing you remember.
        Kind::YellowCrimson if base > 0.1 => {
            w.soup.pen(Surface::Plaster, 0.0, st.grime);
            for c in cols.iter().filter(|c| c.of == Of::Window) {
                w.face((c.s.0 - 0.02, c.s.1 + 0.02), (base + 0.02, sill - 0.09), SKIN + 0.012, st.band);
            }
        }
        Kind::SalmonYellow if f > 0 => {
            w.soup.pen(Surface::Plaster, 0.0, st.grime);
            w.face(span, (base - 0.04, base + 0.10), SKIN + 0.010, st.trim);
        }
        Kind::LowBrick if f > 0 => {
            w.soup.pen(Surface::Concrete, 1.0, 0.6);
            w.solid(span, (base - 0.10, base + 0.04), (SKIN, SKIN + 0.05), st.trim.mix(pal.get("parapet"), 0.5));
        }
        _ => {}
    }
}

/// One window: the glass, its sill with the snow on it, what it has run down the wall.
#[allow(clippy::too_many_arguments)]
fn window(w: &mut Wall, st: &Style, s: (f32, f32), h: (f32, f32), low: bool, stairs: bool, lit: bool, seed: i64) {
    let pal = st.pal;
    let t = |k: u32| hash01(seed, k);
    let (kind, frame) = if stairs { (Window::Stair, pal.get("window_frame").mix(pal.get("parapet"), 0.3)) } else { glazing(st, low, seed) };
    w.window(s, h, PANE, frame, kind, lit && (!stairs || t(91) < 0.5), t(90));
    w.soup.pen(st.of, 0.0, (st.grime + 0.15).min(1.0));
    w.jamb(s, h, (PANE, SKIN), st.wall);
    let ledge = st.trim.mix(pal.get("parapet"), 0.25);
    w.soup.pen(Surface::Concrete, 1.0, 0.55);
    let out = SKIN + if st.central() { 0.10 } else { 0.07 };
    w.face((s.0 - 0.06, s.1 + 0.06), (h.0 - 0.07, h.0), out, ledge);
    w.top((s.0 - 0.06, s.1 + 0.06), h.0, (PANE, out), ledge);

    match st.kind {
        Kind::CentralBaroque | Kind::CentralClassical if !stairs => {
            // A moulding round it, and an arch over it with its keystone.
            w.soup.pen(Surface::Plaster, 1.0, st.grime);
            for x in [(s.0 - 0.15, s.0), (s.1, s.1 + 0.15)] {
                w.face(x, h, SKIN + 0.035, st.trim);
            }
            let (mid, half) = ((s.0 + s.1) * 0.5, (s.1 - s.0) * 0.5 + 0.15);
            if st.h(8410) < 0.6 {
                let arch: Vec<(f32, f32)> = (0..=6)
                    .map(|k| {
                        let a = k as f32 / 6.0 * std::f32::consts::PI;
                        (mid + half * a.cos(), h.1 + 0.40 * a.sin())
                    })
                    .collect();
                w.shape(&arch, SKIN + 0.035, st.trim);
                w.solid((mid - 0.09, mid + 0.09), (h.1 + 0.02, h.1 + 0.46), (SKIN, SKIN + 0.10), st.trim);
            } else {
                w.solid((mid - half - 0.08, mid + half + 0.08), (h.1 + 0.02, h.1 + 0.20), (SKIN, SKIN + 0.13), st.trim);
            }
        }
        Kind::CentralSalmon if !stairs => {
            w.soup.pen(Surface::Plaster, 0.0, st.grime);
            w.face((s.0 - 0.10, s.1 + 0.10), (h.1, h.1 + 0.14), SKIN + 0.02, st.trim);
        }
        _ => {}
    }
    // Rain off the end of the sill, and rust off whatever is bolted on.
    if t(92) < 0.46 {
        st.skin(w.soup);
        let crimson = st.kind == Kind::YellowCrimson && h.0 > 1.1;
        let salmon = st.kind == Kind::CentralSalmon;
        let (c, p) = if crimson || salmon { (st.band, SKIN + 0.016) } else { (st.wall, SKIN + 0.004) };
        let x = if t(93) < 0.5 { s.0 } else { s.1 };
        let deep = if crimson || salmon { 0.72 } else { 0.5 + 0.5 * t(94) };
        w.stain(st, (x - 0.16, x + 0.16), (h.0 - 0.07 - deep, h.0 - 0.07), p, c, 0.7 + 0.3 * t(95));
    }
    let wide = s.1 - s.0;
    let cooler = if low { 0.0 } else if st.flats() { 0.15 } else { 0.20 };
    if !stairs && wide > 1.2 && t(96) < cooler {
        let x = if t(97) < 0.5 { s.0 + 0.45 } else { s.1 - 0.45 };
        w.cooler(st, x, h.0 - 0.72, SKIN, seed);
    } else if !stairs && st.flats() && !low && t(98) < 0.10 {
        rack(w, st, s, h, seed);
    }
}

/// Iron arms outside a window with something hung on them to air.
fn rack(w: &mut Wall, st: &Style, s: (f32, f32), h: (f32, f32), seed: i64) {
    let pal = st.pal;
    let iron = pal.get("rail_iron");
    let out = SKIN + 0.46;
    w.soup.plain();
    for x in [s.0 + 0.05, s.1 - 0.05] {
        w.solid((x - 0.012, x + 0.012), (h.0 + 0.10, h.0 + 0.13), (SKIN, out), iron);
    }
    w.face((s.0, s.1), (h.0 + 0.105, h.0 + 0.13), out, iron);
    let cloth = ["curtain_maroon", "tile_cream", "plate_blue", "trike_red", "tile_white", "awning_teal"];
    let mut x = s.0 + 0.10;
    for k in 0..3 {
        let wide = 0.30 + 0.45 * hash01(seed, 710 + k);
        if x + wide > s.1 - 0.05 {
            break;
        }
        let c = pal.get(cloth[(hash01(seed, 720 + k) * 5.99) as usize]);
        let long = 0.45 + 0.50 * hash01(seed, 730 + k);
        w.face((x, x + wide), (h.0 + 0.115 - long, h.0 + 0.115), out + 0.008, c);
        x += wide + 0.07;
    }
}

/// A balcony of one floor: its slab, its apron, and the glass it was closed in with, or
/// its rail if it never was.
#[allow(clippy::too_many_arguments)]
fn balcony(w: &mut Wall, st: &Style, c: &Column, up: (f32, f32), open: bool, last: bool, lit: bool, seed: i64) {
    let pal = st.pal;
    let t = |k: u32| hash01(seed, k);
    let (s, out) = (c.s, reach(c.of));
    let oriel = c.of == Of::Oriel;
    let (base, top) = up;
    let sill = base + if oriel { 0.85 } else { 1.0 };
    let head = top - if oriel { 0.48 } else { 0.30 };
    let slab = st.trim.mix(pal.get("parapet"), 0.4);
    let ledge = (s.0 - 0.04, s.1 + 0.04);
    if !oriel {
        w.soup.pen(Surface::Concrete, if open { 0.8 } else { 1.0 }, 0.75);
        w.face(ledge, (base - 0.11, base + 0.03), out + 0.04, slab);
        w.end(ledge, (base - 0.11, base + 0.03), (0.0, out + 0.04), slab);
        w.top(ledge, base + 0.03, (if open { SKIN } else { out }, out + 0.04), slab);
    }
    if open {
        rail(w, st, s, base, out, seed);
    } else {
        // Most are the block's own colour. Some have been clad over since.
        let (of, apron) = match t(740) {
            _ if oriel => (Surface::Plaster, st.band),
            v if v < 0.07 => (Surface::Steel, pal.get("shutter").mix(pal.get("roof_metal_blue"), 0.6)),
            v if v < 0.14 => (Surface::Tile, pal.get("tile_white")),
            _ if st.kind == Kind::TanTile => (Surface::Tile, st.trim),
            _ => (Surface::Plaster, st.band),
        };
        let wear = (st.grime + 0.1).min(1.0);
        w.soup.pen(of, 0.0, wear);
        w.face(s, (base + 0.03, sill), out, apron);
        w.end(s, (base + 0.03, sill), (0.0, out), apron);
        if t(741) < 0.35 {
            let x = s.0 + 0.3 + t(742) * (s.1 - s.0 - 0.6);
            w.stain(st, (x - 0.2, x + 0.2), (base + 0.05, sill - 0.02), out + 0.004, apron, 0.9);
        }
        w.soup.pen(Surface::Concrete, 1.0, 0.4);
        let ledge = (s.0 - 0.02, s.1 + 0.02);
        w.face(ledge, (sill, sill + 0.05), out + 0.06, slab);
        w.top(ledge, sill + 0.05, (out, out + 0.06), slab);
        let frame = match t(743) {
            v if v < 0.80 => pal.get("window_frame").mix(pal.get("parapet"), 0.25 * t(744)),
            v if v < 0.90 => pal.get("roof_port_brown").mix(pal.get("shopfront"), 0.2),
            _ => pal.get("shutter").mix(pal.get("lamp_post"), 0.3),
        };
        let kind = if oriel { Window::Flat } else { Window::Balcony };
        w.window(s, (sill + 0.05, head), out, frame, kind, lit, t(90));
        w.end_window(s, (sill + 0.05, head), (SKIN, out), frame, if oriel { Window::Stair } else { Window::Balcony }, lit, t(90));
        w.soup.pen(of, 0.0, wear);
        let to = if oriel { top } else { top - 0.11 };
        w.face(s, (head, to), out, if oriel { st.band } else { frame });
        w.end(s, (head, to), (0.0, out), if oriel { st.band } else { frame });
        if !oriel && t(745) < 0.16 {
            w.cooler(st, if t(746) < 0.5 { s.0 + 0.5 } else { s.1 - 0.5 }, base + 0.18, out, seed);
        }
    }
    if last {
        let roof = (s.0 - 0.10, s.1 + 0.10);
        w.soup.pen(Surface::Concrete, 1.0, 0.75);
        w.solid(roof, (top - 0.11, top + 0.04), (0.0, out + 0.14), slab);
    }
}

/// An open balcony's rail and what stands behind it and hangs over it.
fn rail(w: &mut Wall, st: &Style, s: (f32, f32), base: f32, out: f32, seed: i64) {
    let pal = st.pal;
    let t = |k: u32| hash01(seed, k);
    let iron = pal.get("rail_iron").mix(pal.get("brick_red"), 0.35 * t(750));
    let (foot, top) = (base + 0.10, base + 1.04);
    w.soup.pen(Surface::Plain, 0.7, 0.0);
    w.solid((s.0, s.1), (top, top + 0.045), (out - 0.05, out), iron);
    w.top((s.1 - 0.05, s.1), top + 0.045, (SKIN, out), iron);
    w.top((s.0, s.0 + 0.05), top + 0.045, (SKIN, out), iron);
    w.soup.plain();
    w.face((s.0, s.1), (foot, foot + 0.035), out - 0.02, iron);
    let n = ((s.1 - s.0) / 0.24).round().max(2.0) as u32;
    for k in 0..=n {
        let x = s.0 + (s.1 - s.0) * k as f32 / n as f32;
        w.face((x - 0.012, x + 0.012), (foot, top), out - 0.02, iron);
    }
    let end = if w.far_end() { s.1 } else { s.0 };
    for k in 1..4 {
        let p = SKIN + (out - SKIN) * k as f32 / 4.0;
        let far = w.far_end();
        w.side(end, (foot, top), (p - 0.012, p + 0.012), far, iron);
    }
    // Boxes of leeks and cabbages, a quilt over the rail.
    let mut x = s.0 + 0.15;
    for k in 0..3 {
        let wide = 0.35 + 0.35 * t(760 + k);
        if x + wide > s.1 - 0.1 || t(770 + k) < 0.25 {
            continue;
        }
        w.soup.pen(Surface::Plain, 0.9, 0.0);
        let c = pal.get(["tile_tan", "bench_wood", "curtain_green", "plate_blue"][(t(780 + k) * 3.99) as usize]);
        w.solid((x, x + wide), (base + 0.03, base + 0.35 + 0.35 * t(790 + k)), (SKIN + 0.2, out - 0.12), c);
        x += wide + 0.2;
    }
    if t(755) < 0.5 {
        let c = pal.get(["curtain_maroon", "trike_red", "tile_cream", "plate_blue"][(t(756) * 3.99) as usize]);
        let a = s.0 + 0.2 + t(757) * (s.1 - s.0 - 1.7).max(0.0);
        w.soup.plain();
        w.solid((a, a + 1.2), (base + 0.35, top + 0.06), (out, out + 0.035), c);
        w.face((a + 0.12, a + 1.08), (base + 0.45, top - 0.04), out + 0.040, c.mix(pal.get("tile_cream"), 0.45));
    }
}

/// The door at the foot of the stairs, its canopy and its lamp.
fn entrance(w: &mut Wall, st: &Style, s: (f32, f32), head: f32, seed: i64) {
    let pal = st.pal;
    let t = |k: u32| hash01(seed, k);
    let steel = match t(800) {
        v if v < 0.35 => pal.get("curtain_green").mix(pal.get("shutter"), 0.25),
        v if v < 0.65 => pal.get("roof_port_brown").mix(pal.get("curtain_maroon"), 0.4),
        v if v < 0.85 => pal.get("lamp_post").mix(pal.get("shutter"), 0.35),
        _ => pal.get("plate_blue").mix(pal.get("lamp_post"), 0.55),
    };
    w.soup.pen(st.of, 0.0, (st.grime + 0.2).min(1.0));
    w.jamb(s, (0.0, head), (0.0, SKIN), st.wall);
    w.soup.pen(Surface::Steel, 0.0, 0.35 + 0.4 * t(801));
    w.soup.pen.turn = 0;
    let mid = (s.0 + s.1) * 0.5 + 0.12;
    w.face(s, (0.0, head), 0.01, steel.mix(pal.get("asphalt"), 0.4));
    for (a, b) in [(s.0 + 0.05, mid - 0.01), (mid + 0.01, s.1 - 0.05)] {
        w.soup.pen(Surface::Plain, 0.0, 0.0);
        w.solid((a, b), (0.05, head - 0.06), (0.01, 0.05), steel);
        let inset = steel.mix(pal.get("asphalt"), 0.28);
        w.face((a + 0.09, b - 0.09), (0.16, 0.84), 0.056, inset);
        w.window((a + 0.12, b - 0.12), (1.22, head - 0.24), 0.056, steel, Window::Barred, t(802) < 0.6, t(803));
    }
    w.face((mid + 0.03, mid + 0.07), (0.92, 1.12), 0.07, pal.get("shutter"));
    // The box you ring at.
    w.solid((s.1 + 0.10, s.1 + 0.26), (1.30, 1.58), (SKIN, SKIN + 0.04), pal.get("shutter").mix(pal.get("lamp_post"), 0.3));
    shops::canopy(w, st, (s.0 - 0.40, s.1 + 0.40), (head + 0.22).min(st.floor_h - 0.16), seed);
    shops::plate(w, st, s.0 - 0.34, 1.95, seed);
    shops::notices(w, st, s.1 + 0.62, seed);
    if t(804) < 0.5 {
        let red = pal.get("medallion_red").mix(pal.get("tile_cream"), 0.4 * t(805));
        w.soup.plain();
        for x in [s.0 - 0.10, s.1 + 0.03] {
            w.face((x, x + 0.07), (0.55, 1.95), SKIN + 0.006, red);
        }
    }
    w.soup.pen(Surface::Slabs, 0.5, 0.5);
    w.solid((s.0 - 0.35, s.1 + 0.35), (0.0, 0.13), (0.0, 0.78), pal.get("granite_paving"));
}

/// The top of the wall: cornice, dentils, gables, or a plain course of concrete.
fn crest(w: &mut Wall, st: &Style, span: (f32, f32), cols: &[Column]) {
    let top = st.top;
    if st.parapet > 0.0 {
        st.skin(w.soup);
        w.face(span, (top, top + st.parapet), SKIN, if st.central() { st.trim } else { st.wall });
    }
    if st.central() && st.floors > 0 {
        w.soup.pen(Surface::Plaster, 1.0, st.grime);
        w.solid(span, (top - 0.42, top - 0.24), (SKIN, 0.22), st.trim);
        w.solid(span, (top - 0.10, top + 0.12), (SKIN, 0.36), st.trim);
        if st.kind != Kind::CentralSalmon {
            let n = ((span.1 - span.0) / 0.62).floor().max(1.0) as u32;
            let gap = (span.1 - span.0) / n as f32;
            for k in 0..n {
                let x = span.0 + gap * (k as f32 + 0.5);
                w.face((x - 0.10, x + 0.10), (top - 0.24, top - 0.10), 0.29, st.trim);
            }
            // Blocks of stone up either end of it.
            let (mut h, mut k) = (st.ground + 0.30, 0);
            while h < top - 0.8 {
                let wide = if k % 2 == 0 { 0.62 } else { 0.40 };
                w.face((span.0, span.0 + wide), (h, h + 0.36), SKIN + 0.02, st.trim);
                w.face((span.1 - wide, span.1), (h, h + 0.36), SKIN + 0.02, st.trim);
                h += 0.42;
                k += 1;
            }
        }
        // Gables standing on the cornice of the long salmon blocks.
        if st.kind == Kind::CentralSalmon && cols.len() >= 4 {
            let (_, first, step) = bays(w.len);
            for c in cols.iter().skip(2).step_by(5) {
                let x = first + c.k as f32 * step;
                let (half, foot, tip) = (step * 0.9, top + st.parapet + 0.05, top + st.parapet + 1.75);
                w.soup.pen(Surface::Plaster, 1.0, st.grime);
                w.shape(&[(x - half, foot), (x + half, foot), (x, tip)], SKIN + 0.10, st.trim);
                w.shape(&[(x - half * 0.62, foot + 0.12), (x + half * 0.62, foot + 0.12), (x, tip - 0.46)], SKIN + 0.115, st.band);
                // The two slopes of its top, snow on them.
                for side in [-1.0f32, 1.0] {
                    let (a, b) = ((x + side * half, foot), (x, tip));
                    let p = (SKIN + 0.14, SKIN - 0.24);
                    let corners = [w.at(a.0, a.1, p.0), w.at(b.0, b.1, p.0), w.at(b.0, b.1, p.1), w.at(a.0, a.1, p.1)];
                    let l = (half * half + (tip - foot) * (tip - foot)).sqrt();
                    let d = world_dir(w.dir.mul(side));
                    let n = [d[0] * (tip - foot) / l, half / l, d[2] * (tip - foot) / l];
                    let corners = if side < 0.0 { corners } else { [corners[3], corners[2], corners[1], corners[0]] };
                    w.soup.quad(corners, n, st.trim);
                }
            }
        }
    } else if st.parapet > 0.0 {
        w.soup.pen(Surface::Concrete, 1.0, (st.grime + 0.2).min(1.0));
        w.solid(span, (top - 0.12, top + 0.05), (SKIN, SKIN + 0.08), st.trim.mix(st.pal.get("parapet"), 0.4));
    }
}

/// Pipes, cables and patches: what has been done to the wall since it was built.
fn hung(w: &mut Wall, st: &Style, span: (f32, f32), cols: &[Column], fronts: &[&Front], seed: i64) {
    let pal = st.pal;
    let len = w.len;
    if len < 4.0 || st.top < 3.0 {
        return;
    }
    let t = |k: u32| hash01(seed, k);
    let shops = st.ground > 0.0;
    // The stretches of wall between what stands on it.
    let mut gaps: Vec<(f32, f32)> = Vec::new();
    let mut from = 0.12;
    for c in cols {
        gaps.push((from, c.s.0));
        from = c.s.1;
    }
    gaps.push((from, len - 0.12));
    if !st.central() {
        gaps.retain(|g| g.1 - g.0 > 0.44);
        let wanted = if len < 9.0 { 1 } else { 1 + (len / 17.0) as usize };
        let mut last = f32::MIN;
        for k in 0..wanted {
            let want = if wanted == 1 { if t(900) < 0.5 { 0.3 } else { len - 0.3 } } else { 0.3 + (len - 0.6) * k as f32 / (wanted - 1) as f32 };
            let clear = |s: f32| st.ground > 0.0 || fronts.iter().all(|f| s < f.from - 0.1 || s > f.to + 0.1);
            let best = gaps.iter().map(|g| want.clamp(g.0 + 0.2, g.1 - 0.2)).filter(|s| clear(*s)).min_by(|a, b| (a - want).abs().total_cmp(&(b - want).abs()));
            if let Some(s) = best.filter(|s| s - last > 3.0) {
                let foot = if shops { st.ground + 0.07 } else { 0.0 };
                w.downpipe(st, s, (foot, st.top), SKIN, seed.wrapping_add(k as i64));
                last = s;
            }
        }
    }
    // Telephone, cable, broadband, each on clips of its own.
    if len > 7.0 && t(910) < if st.central() { 0.25 } else { 0.72 } {
        let h = if shops { st.ground + 0.24 } else { 2.78 };
        w.cable(st, (0.2, len - 0.2), h, SKIN, seed);
        if t(911) < 0.5 {
            w.cable(st, (0.2, len - 0.2), h + 0.10, SKIN, seed.wrapping_add(7));
        }
    }
    if !shops && st.flats() && len > 10.0 {
        // Gas along the first floor, and up to every kitchen.
        let yellow = pal.get("road_line_yellow");
        let h = st.floor_h - 0.30;
        w.soup.pen(Surface::Plain, 0.8, 0.0);
        w.solid((0.35, len - 0.35), (h, h + 0.045), (SKIN + 0.03, SKIN + 0.075), yellow);
        for g in gaps.iter().skip(1).step_by(2) {
            let x = g.0 + 0.16;
            w.face((x - 0.02, x + 0.02), (h, st.top - st.floor_h * 0.55), SKIN + 0.05, yellow);
        }
    }
    if !shops {
        // Numbers painted out, render gone, and the grey plinth it all stands on.
        w.soup.pen(Surface::Concrete, 0.6, 0.9);
        let mut s = span.0;
        let mut stops: Vec<(f32, f32)> = fronts.iter().map(|f| (f.door.0 - 0.32, f.door.1 + 0.32)).collect();
        stops.extend(cols.iter().filter(|c| c.of == Of::Stair).map(|c| (c.s.0 - 0.22, c.s.1 + 0.22)));
        stops.sort_by(|a, b| a.0.total_cmp(&b.0));
        for stop in stops.into_iter().chain([(span.1, span.1)]) {
            if stop.0 > s {
                w.solid((s, stop.0), (0.0, PLINTH.0), (SKIN, PLINTH.1), pal.get("parapet").mix(pal.get("asphalt"), 0.35));
            }
            s = s.max(stop.1);
        }
        for (k, g) in gaps.iter().enumerate() {
            let k = k as i64;
            let room = g.1 - g.0;
            if fronts.iter().any(|f| f.from < g.1 && f.to > g.0) {
                continue;
            }
            if room > 0.9 && hash01(seed, 920 + k as u32) < 0.5 {
                let wide = (room * 0.6).min(0.5 + 0.7 * hash01(seed, 940 + k as u32));
                let x = g.0 + 0.1 + (room - wide - 0.2).max(0.0) * hash01(seed, 960 + k as u32);
                let y = 0.75 + 0.7 * hash01(seed, 980 + k as u32);
                w.touched_up(st, (x, x + wide), (y, y + 0.28 + 0.30 * hash01(seed, 1000 + k as u32)), SKIN + 0.003, seed + k);
            }
            if room > 1.2 && st.of == Surface::Plaster && hash01(seed, 1020 + k as u32) < 0.22 {
                let x = g.0 + room * (0.3 + 0.4 * hash01(seed, 1040 + k as u32));
                w.bare_brick(st, x, 0.62, 0.26 + 0.24 * hash01(seed, 1060 + k as u32), SKIN + 0.006, seed + k);
            }
        }
    }
    if cols.len() < 2 && st.flats() && len > 6.0 {
        // The bare end of a block: rain down it from the coping, and its number.
        st.skin(w.soup);
        for k in 0..3 {
            let x = 0.8 + (len - 1.6) * hash01(seed, 1100 + k);
            let deep = st.top * (0.25 + 0.4 * hash01(seed, 1110 + k));
            w.stain(st, (x - 0.5, x + 0.5), (st.top - deep, st.top - 0.12), SKIN + 0.004, st.wall, 0.95);
        }
        let h = st.top - st.floor_h * 0.75;
        let x = len * 0.5 + if cols.is_empty() { 0.0 } else { 1.9 };
        if x + 0.8 < len {
            let n = (st.h(8420) * (f32::from(HOUSES) - 0.01)) as u8;
            w.sign((x - 0.78, x + 0.78), (h - 0.36, h + 0.36), SKIN + 0.03, pal.get("plate_blue").mix(pal.get("parapet"), 0.2), HOUSE + n, 0, false, 1);
        }
    }
}

/// The far bank: its windows, from across the river.
pub(super) fn far(w: &mut Wall, st: &Style, wall: usize) {
    let (count, first, step) = bays(w.len);
    let pal = st.pal;
    for f in 0..st.floors {
        let base = f as f32 * st.floor_h;
        for k in 0..count {
            let c = first + k as f32 * step;
            let key = (f * 1009 + wall * 37 + k) as u32;
            let half = step * 0.25;
            w.window((c - half, c + half), (base + 0.95, base + st.floor_h - 0.5), 0.03, pal.get("window_frame"), Window::Flat, st.h(5000 + key) < 0.36, st.h(5600 + key));
        }
    }
}
