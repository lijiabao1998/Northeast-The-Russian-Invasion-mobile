// What the town is made of: plaster, brick, asphalt, paving, roofing felt, snow, and
// its windows.
//
// Each face says in the two numbers of its UV what it is made of, how worn it is,
// which way it was laid and how much snow lies on it (sim::surface::Pen). The
// pictures are assets/surfaces, made by tools/surfaces/make.py and loaded by
// crates/game/src/surface.rs. Where a picture goes follows from where the face stands
// in the world, in metres, so a brick is a brick on every wall and nothing has to be
// unwrapped. The vertex colour stays what the palette says: the pictures only vary it,
// and the mean of each is one.

import bevy_pbr::render::{
    forward_io::{FragmentOutput, VertexOutput},
    mesh_view_bindings::{globals, lights},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};

struct Table {
    /// Fresh snow on roofs and sills, linear. w: how far any may lie (0 without snow).
    snow: vec4<f32>,
    /// Fresh snow on the ground. w: how hard the panes are frozen over.
    field: vec4<f32>,
    /// Snow that has been driven and walked on.
    packed: vec4<f32>,
    /// What a wall's colour is multiplied by where rain and the street have dirtied it.
    dirt: vec4<f32>,
    /// What shows where road paint has worn through.
    road: vec4<f32>,
    /// A pane by day, the street in it.
    glass: vec4<f32>,
    /// What a lit room sends out, in candelas a square metre. w: whether there is power.
    lamp: vec4<f32>,
    /// What hangs at the windows.
    cloth: array<vec4<f32>, 6>,
    /// The river: its own water, where the sky is not in it; its face under cloud; young
    /// ice; and what froze last, between the floes.
    river: array<vec4<f32>, 4>,
    /// x: look each picture up in two places, so it is not seen to repeat. y: use the
    /// pictures at all. z: how wet the streets are.
    how: vec4<f32>,
    /// How many pixels across the pictures are (x) and the noise (y); one over the sheet
    /// of letters, across and down (zw). On some cards asking a picture for its size takes
    /// as long as looking something up in it.
    sizes: vec4<f32>,
    /// For each surface: one over its width in metres, how steep its relief gets, and
    /// the step it can be moved by and still fit itself (a brick along, two courses up).
    layers: array<vec4<f32>, 16>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> table: Table;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var colours: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var pictures: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var reliefs: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(104) var noise: texture_2d<f32>;
/// The words on the shops' boards (crates/game/src/boards.rs, `sheet`).
@group(constants::MATERIAL_BIND_GROUP) @binding(105) var letters: texture_2d<f32>;

// How far the fractions in the UV keep from the whole numbers (sim::surface, ROOM).
const ROOM: f32 = 0.15;

// sim::surface::Surface, in its order.
const FELT: i32 = 6;
const STEEL: i32 = 7;
const ASPHALT: i32 = 8;
const SNOW: i32 = 12;
const PACKED: i32 = 13;
const GRASS: i32 = 14;
const PAINT: i32 = 16;
const GLASS: i32 = 17;
const LIT: i32 = 18;
const SIGN: i32 = 19;
const WATER: i32 = 20;
const FLOES: i32 = 21;

// sim::surface::Window, in its order.
const WOOD: i32 = 1;
const BALCONY: i32 = 2;
const STAIR: i32 = 3;
const SHOP: i32 = 4;
const DOOR: i32 = 5;
const OFFICE: i32 = 6;
const BARRED: i32 = 7;

/// The way the winter wind blows, over the ground.
const WIND: vec2<f32> = vec2<f32>(0.82, 0.57);

/// How much brighter the sky is on the side where the sun stands: for which way a face
/// looks, and for the relief in it.
const BRIGHT_SIDE: vec2<f32> = vec2<f32>(0.10, 0.90);

struct Texel {
    colour: vec3<f32>,
    /// How far the normal leans along the picture and down it.
    lean: vec2<f32>,
    height: f32,
    rough: f32,
}

fn pick(layer: i32, at: vec2<f32>, px: f32) -> Texel {
    let how = table.layers[layer];
    let st = at * how.x;
    let level = log2(max(px * how.x * table.sizes.x, 1.0e-6));
    let c = textureSampleLevel(colours, pictures, st, layer - 1, level).rgb;
    let r = textureSampleLevel(reliefs, pictures, st, layer - 1, level);
    return Texel(c * 2.0, (r.xy * 2.0 - 1.0) * how.y, r.z, r.w);
}

/// Somewhere else in the picture, by whole bricks, so that the courses still meet.
fn moved(k: f32, unit: vec2<f32>) -> vec2<f32> {
    return round(vec2<f32>(k * 7.31, k * 11.93) / unit) * unit;
}

fn face(layer: i32, at: vec2<f32>, px: f32) -> Texel {
    if table.how.y < 0.5 {
        return Texel(vec3<f32>(1.0), vec2<f32>(0.0), 0.5, 0.88);
    }
    if table.how.x < 0.5 {
        return pick(layer, at, px);
    }
    // Seen whole, a wall or a street would show the picture over and over. So it is
    // taken from another place in the picture every few metres, the change running
    // along wandering lines.
    let unit = table.layers[layer].zw;
    let k = textureSampleLevel(noise, pictures, at / 33.0, 3.0).r * 6.0;
    let t = smoothstep(0.34, 0.66, fract(k));
    if t <= 0.0 {
        return pick(layer, at + moved(floor(k), unit), px);
    }
    if t >= 1.0 {
        return pick(layer, at + moved(floor(k) + 1.0, unit), px);
    }
    let a = pick(layer, at + moved(floor(k), unit), px);
    let b = pick(layer, at + moved(floor(k) + 1.0, unit), px);
    return Texel(mix(a.colour, b.colour, t), mix(a.lean, b.lean, t), mix(a.height, b.height, t), mix(a.rough, b.rough, t));
}

/// Four kinds of noise: blotches, patches, grain, and streaks running down.
fn weather(at: vec2<f32>, metres: vec2<f32>, px: f32) -> vec4<f32> {
    if table.how.y < 0.5 {
        return vec4<f32>(0.5);
    }
    let level = log2(max(px / metres.x * table.sizes.y, 1.0e-6));
    return textureSampleLevel(noise, pictures, at / metres, level);
}

/// How much of a pixel `px` wide is covered by a bar `half` to either side, `d` from it.
fn bar(d: f32, half: f32, px: f32) -> f32 {
    return clamp((half - d) / px + 0.5, 0.0, 1.0) - clamp((-half - d) / px + 0.5, 0.0, 1.0);
}

/// How much of it lies inside `edge` metres of either end of a length.
fn rim(x: f32, long: f32, edge: f32, px: f32) -> f32 {
    return 1.0 - clamp((x - edge) / px + 0.5, 0.0, 1.0) * clamp((long - edge - x) / px + 0.5, 0.0, 1.0);
}

fn chance(seed: f32, k: f32) -> f32 {
    return fract(sin(seed * 917.31 + k * 78.233) * 43758.5453);
}

/// What a place is made of as it is seen.
struct Matter {
    colour: vec3<f32>,
    lean: vec2<f32>,
    rough: f32,
}

/// How the water leans in waves of one size. The wind lays snow in the same long crests,
/// so the picture of those will do.
fn waves(at: vec2<f32>, metres: f32, px: f32) -> vec2<f32> {
    let level = log2(max(px / metres * table.sizes.x, 1.0e-6));
    return textureSampleLevel(reliefs, pictures, at / metres, SNOW - 1, level).xy * 2.0 - 1.0;
}

/// The river with its ice gone. `sky`: how a clear one looks in it; `at`: metres across
/// the stream and along it; `eye`: which way the eye is, in the same two.
fn stream(sky: vec3<f32>, at: vec2<f32>, eye: vec2<f32>, px: f32) -> Matter {
    if table.how.y < 0.5 {
        return Matter(sky, vec2<f32>(0.0), 0.4);
    }
    // The stream carries the big waves down; the wind drives small ones across them, and
    // more in some places than in others.
    let now = globals.time;
    let long = waves(at * vec2<f32>(1.0, 0.42) + now * vec2<f32>(0.05, 0.16), 41.0, px);
    let big = waves(at * vec2<f32>(1.0, 0.55) + now * vec2<f32>(0.03, 0.24), 15.0, px);
    let small = waves(at.yx * vec2<f32>(1.0, 0.7) + now * vec2<f32>(0.30, 0.17), 6.1, px).yx;
    let gusts = weather(at * vec2<f32>(1.0, 0.45) + now * vec2<f32>(0.20, 0.35), vec2<f32>(61.0), px);
    let rain = table.how.z;
    let blown = max(0.35 + 0.65 * smoothstep(0.30, 0.75, 0.75 * gusts.r + 0.25 * gusts.g), 0.8 * rain);
    let lean = (0.80 * long + 0.60 * big + 0.42 * small) * blown;
    // A face turned to the eye shows the water itself, one turned away the bright sky low
    // down over the far bank.
    let shows = 0.80 - 0.74 * dot(lean, eye);
    let over = mix(sky, table.river[1].rgb, 0.85 * rain);
    let colour = mix(table.river[0].rgb, over, clamp(shows, 0.0, 1.0)) * (0.88 + 0.24 * gusts.r) + over * 0.9 * smoothstep(0.96, 1.30, shows);
    return Matter(colour, 0.18 * lean, 0.16 + 0.26 * smoothstep(0.02, 0.22, px) + 0.15 * rain);
}

/// The river as it freezes: floes jammed together with their edges ground up, here and
/// there one that is only new ice, and what froze between them last.
fn jam(floe: vec3<f32>, at: vec2<f32>, px: f32, wide: vec4<f32>, close: vec4<f32>) -> Matter {
    let size = vec2<f32>(4.4, 6.2);
    let bent = vec2<f32>(wide.r, weather(at + 23.0, vec2<f32>(47.0), px).r) - 0.5;
    let q = (at + 7.0 * bent + 0.5 * (close.r - 0.5)) / size;
    var first = vec4<f32>(0.0, 0.0, 1.0e3, 0.0);
    var second = first;
    for (var j = -1; j < 2; j += 1) {
        for (var i = -1; i < 2; i += 1) {
            let cell = floor(q) + vec2<f32>(f32(i), f32(j));
            let seed = dot(cell, vec2<f32>(0.0731, 0.1197));
            let off = (cell + 0.5 + 0.84 * (vec2<f32>(chance(seed, 1.0), chance(seed, 2.0)) - 0.5) - q) * size;
            let found = vec4<f32>(off, dot(off, off), seed);
            if found.z < first.z {
                second = first;
                first = found;
            } else if found.z < second.z {
                second = found;
            }
        }
    }
    // How far it is to the middle of the gap.
    let edge = 0.5 * (second.z - first.z) / max(distance(second.xy, first.xy), 1.0e-3);
    let open = 0.05 + 0.50 * smoothstep(0.42, 0.80, 0.6 * wide.g + 0.4 * close.g);
    let on = smoothstep(open - max(px, 0.04), open + max(px, 0.04), edge);
    let t = face(SNOW, at, px);
    let young = step(chance(first.w, 3.0), 0.24);
    let ridge = smoothstep(open + 0.55, open + 0.06, edge + 0.35 * (close.b - 0.5));
    let old = floe * t.colour * (0.84 + 0.30 * chance(first.w, 4.0)) * (1.0 + 0.40 * ridge) * (0.86 + 0.28 * close.g);
    let top = mix(old, table.river[2].rgb * (0.92 + 0.16 * wide.b), young);
    return Matter(
        mix(table.river[3].rgb * (0.90 + 0.20 * close.r), top, on),
        t.lean * on * (1.0 - 0.8 * young),
        mix(0.30, mix(t.rough, 0.38, young), on),
    );
}

struct Pane {
    colour: vec3<f32>,
    /// What it sends out itself, in candelas a square metre.
    glow: vec3<f32>,
    rough: f32,
    /// How much of it is glass, not frame.
    glass: f32,
}

/// Where a ray from inside a box leaves it, along one axis.
fn leaves(at: f32, way: f32, low: f32, high: f32) -> f32 {
    return select(select(1.0e6, (low - at) / way, way < -1.0e-5), (high - at) / way, way > 1.0e-5);
}

/// What is for sale, `at` counted in boxes and bags: each another colour, and here and
/// there a gap. From afar only what they come to together.
fn goods(at: vec2<f32>, seed: f32, fine: f32) -> vec3<f32> {
    let c = chance(dot(floor(at), vec2<f32>(0.37, 1.93)) + seed, 6.0);
    let k = i32(c * 6.99);
    var one = vec3<f32>(0.46, 0.07, 0.05);
    one = select(one, vec3<f32>(0.07, 0.17, 0.42), k == 1);
    one = select(one, vec3<f32>(0.62, 0.44, 0.10), k == 2);
    one = select(one, vec3<f32>(0.62, 0.60, 0.56), k == 3);
    one = select(one, vec3<f32>(0.09, 0.30, 0.14), k == 4);
    one = select(one, vec3<f32>(0.36, 0.23, 0.13), k == 5);
    one = select(one, vec3<f32>(0.05, 0.05, 0.05), k == 6);
    one *= 0.75 + 0.5 * fract(c * 53.0);
    let part = fract(at);
    let seam = step(0.08, part.x) * step(part.x, 0.95);
    return mix(vec3<f32>(0.30, 0.25, 0.20), one * (0.35 + 0.65 * seam), fine);
}

/// What the eye meets in a shop before the floor: how far off, which way it faces, its
/// colour, and how bright it is for the lamps in it.
struct Stock {
    reach: f32,
    facing: vec3<f32>,
    stuff: vec3<f32>,
    bright: f32,
}

/// Rows of shelves, or glass counters, or the tables and stools of an eating house.
fn stocked(seed: f32, x: f32, y: f32, way: vec3<f32>, floor_y: f32, before: f32, px: f32) -> Stock {
    var found = Stock(before, vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(0.0), 1.0);
    let sort = chance(seed, 24.0);
    let slide = 9.0 * chance(seed, 25.0);
    let fine = smoothstep(0.09, 0.035, px);
    let fall = min(way.y, -1.0e-4);
    if sort < 0.74 {
        let shelves = sort < 0.48;
        let tall = select(0.92, 1.32, shelves);
        let thick = select(0.60, 0.50, shelves);
        let unit = select(3.6, 2.5, shelves);
        let turn = unit + 0.85;
        for (var k = 0; k < 2; k += 1) {
            let near = select(1.55, 1.05, shelves) + f32(k) * select(2.3, 1.7, shelves);
            let t0 = near / max(way.z, 1.0e-3);
            let face = y + way.y * t0;
            let above = face > floor_y + tall;
            let t = select(t0, (floor_y + tall - y) / fall, above);
            let u = fract((x + way.x * t + slide + f32(k) * 1.3) / turn) * turn;
            if face < floor_y || t <= 0.0 || t >= before || way.z * t > near + thick || u > unit {
                continue;
            }
            found.reach = t;
            found.facing = select(vec3<f32>(0.0, 0.0, -1.0), vec3<f32>(0.0, 1.0, 0.0), above);
            let up = y + way.y * t - floor_y;
            if shelves && above {
                found.stuff = goods(vec2<f32>(u / 0.23, way.z * t / 0.19), seed + f32(k), fine);
            } else if shelves {
                // Four boards, what stands on them, and the price strip along each.
                let level = up / (tall / 4.0);
                let board = smoothstep(0.80, 0.86, fract(level)) * fine;
                found.stuff = mix(goods(vec2<f32>(u / 0.13, level), seed + f32(k), fine), vec3<f32>(0.62, 0.60, 0.55), board);
            } else {
                // A lit case of glass on a painted foot.
                let case_ = above || up > 0.48;
                let small = goods(vec2<f32>(u / 0.16, select(up, way.z * t, above) / 0.15), seed + f32(k), fine);
                let foot = table.cloth[i32(chance(seed, 26.0) * 5.99)].rgb * 0.8;
                found.stuff = select(foot, mix(vec3<f32>(0.62, 0.64, 0.62), small, 0.50), case_);
                found.bright = select(1.0, 1.9, case_);
            }
            return found;
        }
        return found;
    }
    // Tables in rows: their tops, then the stools drawn up to them.
    let grid = vec2<f32>(1.75, 1.65);
    let origin = vec2<f32>(slide, 0.35);
    let t = (floor_y + 0.76 - y) / fall;
    let p = (vec2<f32>(x + way.x * t, way.z * t) + origin) / grid;
    let at = (fract(p) - 0.5) * grid;
    if t > 0.0 && t < before && way.z * t > 0.3 && abs(at.x) < 0.56 && abs(at.y) < 0.36 {
        let nth = chance(dot(floor(p), vec2<f32>(0.37, 1.93)) + seed, 27.0);
        let cloth = select(vec3<f32>(0.34, 0.19, 0.09), vec3<f32>(0.62, 0.60, 0.56), chance(seed, 28.0) < 0.5);
        // A plate or two, and the pot of chopsticks.
        let plate = step(length(at - vec2<f32>(0.5 * nth - 0.25, 0.08)), 0.12) * step(nth, 0.7);
        let pot = step(length(at - vec2<f32>(0.40, -0.18)), 0.05);
        found.reach = t;
        found.stuff = mix(mix(cloth, vec3<f32>(0.72, 0.72, 0.70), plate * fine), vec3<f32>(0.40, 0.07, 0.05), pot * fine);
        return found;
    }
    let low = (floor_y + 0.46 - y) / fall;
    let q = (vec2<f32>(x + way.x * low, way.z * low) + origin) / grid;
    let seat = abs((fract(q) - 0.5) * grid) - vec2<f32>(0.28, 0.60);
    if low > 0.0 && low < before && way.z * low > 0.3 && length(seat) < 0.17 {
        found.reach = low;
        found.stuff = table.cloth[i32(chance(seed, 29.0) * 5.99)].rgb;
    }
    return found;
}

/// A window: its frame, its panes, what hangs behind them and the room behind that.
/// `x`, `y`: metres from its lower left corner; `way`: the way the eye looks, along it,
/// up it and in; `noise`: the noise of the wall, `street`: of the street in the glass.
fn window(kind: i32, lit: bool, seed: f32, frame: vec3<f32>, x: f32, y: f32, wide: f32, high: f32, way: vec3<f32>, px: f32, close: vec4<f32>, street: f32) -> Pane {
    let power = select(0.0, table.lamp.w, lit);
    let shop = kind == SHOP || kind == DOOR;

    // The frame. Everything is as wide as it is, whatever the window's size.
    var sash = 0.74;
    var edge = 0.055;
    var post = 0.032;
    var top = 0.0;
    switch kind {
        case WOOD: { sash = 0.58; edge = 0.07; post = 0.042; top = 0.44; }
        case BALCONY: { sash = 0.66; edge = 0.05; }
        case STAIR: { sash = 0.46; edge = 0.05; post = 0.022; }
        case SHOP: { sash = 1.35; edge = 0.06; post = 0.028; top = 0.48; }
        case DOOR: { sash = 0.95; edge = 0.07; post = 0.055; }
        case OFFICE: { sash = 0.9; edge = 0.045; post = 0.026; }
        default: { top = 0.42; }
    }
    let count = max(round((wide - edge) / sash), 1.0);
    let cell = wide / count;
    let nth = clamp(floor(x / cell), 0.0, count - 1.0);
    let aside = abs(x - clamp(round(x / cell), 1.0, count - 1.0) * cell);
    var cover = 1.0 - (1.0 - rim(x, wide, edge, px)) * (1.0 - rim(y, high, edge, px));
    if count > 1.5 {
        cover = max(cover, bar(aside, post, px));
    }
    var split = 1.0e3;
    if top > 0.0 && high > 1.15 {
        split = high - top;
        cover = max(cover, bar(abs(y - split), post * 1.1, px));
    } else if kind == OFFICE {
        split = high * 0.32;
        cover = max(cover, bar(abs(y - split), post, px));
    } else if kind == STAIR {
        let rows = max(round(high / 0.52), 1.0);
        let row = high / rows;
        split = clamp(round(y / row), 1.0, max(rows - 1.0, 1.0)) * row;
        cover = max(cover, select(0.0, bar(abs(y - split), post, px), rows > 1.5));
    } else if kind == DOOR {
        split = 0.62;
        cover = max(cover, max(bar(abs(y - split), 0.07, px), rim(y, high, 0.16, px)));
    }
    var wood = frame;
    // The sash that opens has an edge of its own, seen from close by.
    if px < 0.018 && kind != STAIR && kind != SHOP {
        let seam = min(abs(aside - post - 0.012), min(abs(y - edge - 0.012), abs(high - edge - 0.012 - y)));
        wood *= 1.0 - 0.28 * bar(seam, 0.005, px) * smoothstep(0.018, 0.009, px);
    }
    if kind == WOOD {
        wood = mix(wood, wood * vec3<f32>(0.55, 0.47, 0.40), smoothstep(0.50, 0.72, close.b * 0.6 + close.g * 0.5));
    }
    // Iron bars before it, or a lattice across a shop that is shut.
    if kind == BARRED {
        let step = 0.125;
        let upright = bar(abs(x - round(x / step) * step), 0.008, px);
        let level = bar(abs(y - clamp(round(y / 0.5), 0.0, 8.0) * 0.5), 0.014, px);
        let iron = max(upright, level);
        wood = mix(wood, vec3<f32>(0.045, 0.043, 0.042), select(1.0, iron, cover > 0.0));
        cover = max(cover, iron);
    }
    if cover > 0.995 {
        return Pane(wood, vec3<f32>(0.0), 0.55, 0.0);
    }

    // The room: floor, ceiling, back and the side the eye looks along.
    var floor_y = -0.92;
    var deep = 3.4 + 1.6 * chance(seed, 1.0);
    if shop { floor_y = select(-0.45, -0.02, kind == DOOR); deep = 5.5 + 2.0 * chance(seed, 1.0); }
    if kind == BALCONY { floor_y = -1.02; deep = 1.25; }
    if kind == STAIR { floor_y = -1.15; deep = 2.6; }
    let left = -0.25 - 1.3 * chance(seed, 2.0);
    let right = wide + 0.25 + 1.3 * chance(seed, 3.0);
    let ceiling = high + 0.35;
    let to_side = leaves(x, way.x, left, right);
    let to_level = leaves(y, way.y, floor_y, ceiling);
    let to_back = deep / max(way.z, 1.0e-3);
    var reach = min(to_side, min(to_level, to_back));
    var lamp_at = vec3<f32>((left + right) * 0.5, ceiling - 0.25, deep * 0.5);
    var bright = 1.0;
    let paper = i32(chance(seed, 4.0) * 3.99);
    var stuff = vec3<f32>(0.62, 0.57, 0.47);
    stuff = select(stuff, vec3<f32>(0.55, 0.60, 0.58), paper == 1);
    stuff = select(stuff, vec3<f32>(0.66, 0.62, 0.57), paper == 2);
    stuff = select(stuff, vec3<f32>(0.60, 0.50, 0.44), paper == 3);
    var facing = vec3<f32>(0.0, 0.0, -1.0);
    var hit = vec3<f32>(x, y, 0.0) + way * reach;
    if reach == to_level {
        facing = vec3<f32>(0.0, -sign(way.y), 0.0);
        stuff = mix(vec3<f32>(0.30, 0.17, 0.09), vec3<f32>(0.46, 0.43, 0.39), step(0.55, chance(seed, 5.0)));
        // Boards, or tiles.
        let joint = min(abs(fract(hit.x / 0.6) - 0.5), abs(fract(hit.z / 0.6) - 0.5));
        stuff *= 1.0 - 0.22 * smoothstep(0.47, 0.49, 0.5 - joint + 0.0) * smoothstep(0.05, 0.02, px);
    } else if reach == to_side {
        facing = vec3<f32>(-sign(way.x), 0.0, 0.0);
        // A wardrobe or a cupboard against it; in a shop its shelves.
        if shop {
            let row = fract((hit.y - floor_y) / 0.42);
            let item = chance(floor(hit.z / 0.16) * 0.37 + floor((hit.y - floor_y) / 0.42) * 1.93 + seed, 6.0);
            let goods = mix(vec3<f32>(0.42, 0.12, 0.10), mix(vec3<f32>(0.14, 0.26, 0.40), vec3<f32>(0.60, 0.50, 0.22), step(0.5, fract(item * 7.0))), step(0.35, item));
            stuff = mix(goods, vec3<f32>(0.50, 0.48, 0.45), max(step(0.86, row), step(0.8, fract(item * 13.0)) * 0.7));
        } else if hit.z > deep * 0.30 && hit.z < deep * 0.30 + 1.3 && hit.y < 1.15 && kind != STAIR && kind != BALCONY {
            stuff = mix(vec3<f32>(0.24, 0.13, 0.07), vec3<f32>(0.42, 0.34, 0.25), chance(seed, 7.0));
        }
    } else if kind == BALCONY {
        // The room's own window and the door out of it.
        let in_door = step(abs(hit.x - wide * 0.72), 0.42) * step(hit.y, 1.05);
        let in_pane = step(abs(hit.x - wide * 0.30), wide * 0.22) * step(0.0, hit.y) * step(hit.y, 1.2);
        stuff = mix(stuff, vec3<f32>(0.10, 0.10, 0.11), max(in_door, in_pane) * 0.8);
    }
    if kind == SHOP {
        let stock = stocked(seed, x, y, way, floor_y, reach, px);
        if stock.reach < reach {
            reach = stock.reach;
            hit = vec3<f32>(x, y, 0.0) + way * reach;
            facing = stock.facing;
            stuff = stock.stuff;
            bright = stock.bright;
        }
        // Tubes all along the ceiling.
        lamp_at.x = round(hit.x / 2.8) * 2.8;
        lamp_at.z = clamp(round(hit.z / 2.4) * 2.4, 1.2, deep);
    } else if kind != STAIR && kind != DOOR {
        // Something stands on the floor by the window: a table, a bed.
        let mid = mix(left + 0.7, right - 0.7, chance(seed, 8.0));
        let half = vec3<f32>(0.5 + 0.5 * chance(seed, 9.0), 0.5, select(0.42, 0.2, kind == BALCONY));
        let centre = vec3<f32>(mid, floor_y + 0.26 + 0.2 * chance(seed, 10.0), select(1.25, 0.8, kind == BALCONY));
        let rate = 1.0 / select(way, vec3<f32>(1.0e-5), abs(way) < vec3<f32>(1.0e-5));
        let near = (centre - half * sign(rate) - vec3<f32>(x, y, 0.0)) * rate;
        let far = (centre + half * sign(rate) - vec3<f32>(x, y, 0.0)) * rate;
        let enter = max(near.x, max(near.y, near.z));
        if enter > 0.0 && enter < min(far.x, min(far.y, far.z)) && enter < reach {
            reach = enter;
            hit = vec3<f32>(x, y, 0.0) + way * reach;
            facing = -sign(way) * step(vec3<f32>(enter), near);
            stuff = mix(table.cloth[i32(chance(seed, 11.0) * 5.99)].rgb, vec3<f32>(0.28, 0.17, 0.10), step(0.5, chance(seed, 12.0)));
        }
    }
    // Its lamp, and what daylight comes in by the window.
    let off = lamp_at - hit;
    let far2 = dot(off, off);
    let lamp = (0.25 + max(dot(facing, off), 0.0) / sqrt(max(far2, 1.0e-3))) * 3.4 / (1.1 + far2);
    let day = 0.17 / (1.0 + 0.75 * hit.z * hit.z) * (0.55 + 0.45 * max(facing.y, 0.0));
    // The light differs from flat to flat: an old bulb, a new tube, a lamp in a corner.
    let white = chance(seed, 13.0);
    let grey = vec3<f32>(dot(table.lamp.rgb, vec3<f32>(0.2126, 0.7152, 0.0722)));
    var shine = mix(table.lamp.rgb, grey * vec3<f32>(0.96, 1.0, 1.08), select(0.75 * step(0.62, white), 0.55 + 0.4 * white, shop));
    shine *= select(0.45 + 1.0 * chance(seed, 14.0), 1.7, shop) * power;
    var colour = stuff * day;
    var glow = stuff * lamp * shine * 1.9 * bright;

    // What hangs at it, a hand's breadth in.
    let into = 0.10 / max(way.z, 0.2);
    let cx = x + way.x * into;
    let cy = y + way.y * into;
    if !shop && kind != STAIR {
        let style = chance(seed, 15.0);
        let fine = smoothstep(0.07, 0.02, px);
        let fold = 1.0 + fine * (0.20 * sin(cx * 41.0 + 1.7 * sin(cy * 1.1 + seed * 40.0)) + 0.09 * sin(cx * 97.0 + seed * 9.0));
        if kind == OFFICE {
            // A blind let down part of the way.
            let down = high * chance(seed, 16.0);
            let slat = 0.86 + 0.14 * fine * sin(cy * 130.0);
            let on = 0.94 * step(high - down, cy);
            colour = mix(colour, vec3<f32>(0.33, 0.33, 0.31) * slat, on);
            glow = mix(glow, shine * 0.22 * slat, on);
        } else {
            if style < 0.62 {
                // Net right across.
                let net = 0.34 + 0.26 * chance(seed, 17.0);
                colour = mix(colour, vec3<f32>(0.36, 0.36, 0.35) * fold, net);
                glow = mix(glow, shine * 0.52 * fold, net);
            }
            if style > 0.22 {
                // Drapes drawn back to either side, or not.
                let shut = step(0.80, chance(seed, 18.0));
                let w0 = wide * mix(0.06 + 0.22 * chance(seed, 19.0), 0.52, shut);
                let w1 = wide * mix(0.06 + 0.22 * chance(seed, 20.0), 0.52, shut);
                let on = max(clamp((w0 - cx) / px + 0.5, 0.0, 1.0), clamp((cx - wide + w1) / px + 0.5, 0.0, 1.0));
                let cloth = table.cloth[i32(chance(seed, 21.0) * 5.99)].rgb;
                colour = mix(colour, cloth * 0.50 * fold, on);
                glow = mix(glow, shine * (0.10 + 0.75 * cloth) * 0.62 * fold, on);
            }
        }
    } else if shop && chance(seed, 15.0) < 0.5 {
        // Paper stuck on the glass.
        let bx = wide * (0.15 + 0.55 * chance(seed, 16.0));
        let on = clamp((0.24 - abs(x - bx)) / px + 0.5, 0.0, 1.0) * clamp((0.17 - abs(y - high * 0.45)) / px + 0.5, 0.0, 1.0);
        let print = table.cloth[i32(chance(seed, 17.0) * 5.99)].rgb * (0.75 + 0.25 * smoothstep(0.3, 0.6, fract(y * 17.0)));
        colour = mix(colour, print * 0.6, on);
        glow = mix(glow, shine * print * 0.5, on);
    }

    // The frame throws its shadow in; the head of the wall shades the top.
    let near_frame = min(min(aside - post, min(x, wide - x) - edge), min(abs(y - split) - post, min(y, high - y) - edge));
    let shade = (1.0 - 0.30 * exp(-max(near_frame, 0.0) / 0.035)) * (1.0 - 0.35 * exp(-max(high - edge - y, 0.0) / 0.10));
    colour *= shade;
    // The street in the glass, each pane hung a little differently.
    let tilt = 0.72 + 0.56 * chance(nth * 0.173 + seed + step(split, y) * 0.31, 22.0);
    colour += table.glass.rgb * tilt * (0.45 + 0.75 * street);

    // Ice flowers grow up from the bottom corners of each pane, less where it is warm.
    if table.field.w > 0.0 && kind != SHOP {
        let px0 = min(x - nth * cell, (nth + 1.0) * cell - x) / cell;
        let py0 = select(y, y - split, y > split && split < 100.0);
        let cold = table.field.w * select(0.95, 0.5, lit) * (0.35 + 0.9 * chance(seed + nth * 0.07, 23.0));
        let grown = cold * (1.15 - py0 / 0.55 - 0.55 * px0) + 0.55 * (close.g - 0.5) + 0.75 * (close.b - 0.5);
        let ice = smoothstep(0.22, 0.75, grown);
        colour = mix(colour, vec3<f32>(0.50, 0.54, 0.58), ice * 0.8);
        glow = mix(glow, shine * 0.42, ice * 0.8);
    }
    let clear = 1.0 - cover;
    return Pane(mix(colour, wood, cover), glow * clear, mix(0.13, 0.55, cover), clear);
}

/// Where a word stands in the sheet, and how large it is there, in its pixels: the
/// trades across, four to a row; the trades written downwards, sixteen to a row; the
/// numbers of the blocks of flats, the notices along the river (sim::facade::TRADES, DOWN,
/// HOUSE, NOTICES).
fn word(code: i32) -> vec4<f32> {
    if code < 48 {
        return vec4<f32>(f32(code % 4) * 460.0, f32(code / 4) * 100.0, 460.0, 100.0);
    }
    if code < 96 {
        let k = code - 48;
        return vec4<f32>(f32(k % 16) * 115.0, 2000.0 + f32(k / 16) * 205.0, 115.0, 205.0);
    }
    if code == 126 {
        // 中国, down the face of a boundary stone.
        return vec4<f32>(920.0, 1900.0, 56.0, 100.0);
    }
    let k = code - 96;
    return vec4<f32>(f32(k % 4) * 460.0, 1200.0 + f32(k / 4) * 100.0, 460.0, 100.0);
}

/// A shop's board `wide` by `high` metres: `x` and `y` run from its lower left corner.
/// `code`: which words; `how`: their ink, whether it is lit, and how it is made
/// (sim::soup::Soup::sign).
fn placard(code: i32, how: i32, board: vec3<f32>, x: f32, y: f32, wide: f32, high: f32, px: f32, close: vec4<f32>) -> Pane {
    let lit = select(0.0, table.lamp.w, (how & 4) != 0);
    let style = how >> 3u;
    let ink = select(select(vec3<f32>(0.80, 0.80, 0.77), vec3<f32>(0.66, 0.43, 0.10), (how & 3) == 1), vec3<f32>(0.42, 0.022, 0.018), (how & 3) == 2);
    var face = board;
    var bright = 9.0;
    let rim_d = min(min(x, wide - x), min(y, high - y));
    if style == 0 {
        // A printed sheet: lighter towards the middle, pictures of the goods at the ends
        // of a long one.
        face *= 0.86 + 0.28 * smoothstep(0.0, 0.5 * high, rim_d);
        let end = min(x, wide - x);
        if wide > 5.2 * high && code < 96 {
            let goods = fract(sin(floor(x / 0.16) * 12.9898 + floor(y / 0.14) * 78.233 + f32(code)) * 43758.5453);
            let shown = mix(face * 1.5 + 0.05, vec3<f32>(0.46, 0.30, 0.16) * (0.4 + goods), 0.55);
            face = mix(face, shown, clamp((0.95 * high - end) / px + 0.5, 0.0, 1.0) * clamp((rim_d - 0.05) / px + 0.5, 0.0, 1.0));
        }
    } else if style == 1 {
        face = mix(face, vec3<f32>(0.34, 0.33, 0.31), clamp((0.045 - rim_d) / px + 0.5, 0.0, 1.0));
    }
    face *= 0.90 + 0.20 * close.r;
    var colour = face;
    var glow = face * bright;

    if code < 127 {
        let cell = word(code);
        let ratio = cell.z / cell.w;
        let tall = min(high * 0.88, (wide - 0.16) / ratio);
        // A long board has its letters set further apart.
        let stretch = clamp((wide - 0.5) / (tall * ratio), 1.0, 1.22);
        let size = vec2<f32>(tall * ratio * stretch, tall);
        let level = log2(max(px * cell.w / tall, 1.0e-6)) - 0.35;
        let edge = exp2(max(level, 0.0)) * 0.5;
        let q = (vec2<f32>(x - 0.5 * wide, 0.5 * high - y) / size + 0.5) * cell.zw;
        if style == 2 {
            // Letters that stand off the board throw a shadow on it.
            let s = q - vec2<f32>(0.022, 0.030) / tall * cell.w;
            if all(s > vec2<f32>(0.0)) && all(s < cell.zw) {
                let dark = textureSampleLevel(letters, pictures, (cell.xy + clamp(s, vec2<f32>(edge), cell.zw - edge)) * table.sizes.zw, max(level, 1.0)).r;
                colour *= 1.0 - 0.55 * dark;
            }
        }
        if all(q > vec2<f32>(0.0)) && all(q < cell.zw) {
            let on = textureSampleLevel(letters, pictures, (cell.xy + clamp(q, vec2<f32>(edge), cell.zw - edge)) * table.sizes.zw, level).r;
            colour = mix(colour, ink, on);
            glow = mix(glow, ink * 34.0, on);
        }
    }
    if style == 3 {
        // Small lamps all round, every third one another colour.
        let along = select(x, y, min(x, wide - x) < min(y, high - y));
        let nth = round(along / 0.09);
        let off = length(vec2<f32>(along - nth * 0.09, rim_d - 0.045));
        let bulb = clamp((0.017 - off) / px + 0.5, 0.0, 1.0);
        let tint = select(vec3<f32>(1.0, 0.10, 0.05), select(vec3<f32>(0.95, 0.62, 0.10), vec3<f32>(0.10, 0.85, 0.25), fract(nth / 3.0) > 0.5), fract(nth / 3.0) > 0.2);
        colour = mix(colour, tint * 0.5 + 0.2, bulb);
        glow = mix(glow, tint * 160.0, bulb);
    }
    return Pane(colour, glow * lit, 0.45, 1.0);
}

/// What a face is made of, worn, dirtied, rained on and snowed over. `bare`: its colour
/// (the river comes with more); `part`: how worn it is and how much snow would lie on it;
/// `roof`: nought where there is a roof over it; `pull`: how far the weather is drawn out
/// along it.
fn weathered(bare: Matter, layer: i32, part: vec2<f32>, roof: f32, p: vec3<f32>, n: vec3<f32>, at: vec2<f32>, level: vec2<f32>, pull: vec2<f32>, across: vec3<f32>, down: vec3<f32>, px: f32, wide: vec4<f32>, close: vec4<f32>) -> Matter {
    let worn = part.x;
    let river = layer == WATER || layer == FLOES;
    let ground = (layer >= ASPHALT && layer <= GRASS) || layer == PAINT || river;
    let thaw = select(0.0, 1.0, table.snow.w > 0.0 && table.snow.w < 0.9);

    // Snow stays in joints and hollows first and goes from the rest in patches: large
    // ones, with smaller ones along their edges and smaller ones yet along theirs.
    let lies = part.y * table.snow.w * smoothstep(0.16, 0.52, n.y) * 1.05;
    // Not simply above nothing: what is kept free of it comes out a hair above.
    let snowy = lies > 0.004;
    var patches = select(vec4<f32>(0.95, 0.60, 0.24, 0.05), vec4<f32>(0.66, 0.92, 0.30, 0.08), ground);
    if thaw > 0.0 && ground {
        // Whole lawns are bare already, and others white yet.
        patches = vec4<f32>(1.10, 0.62, 0.24, 0.06);
    }
    let holds = 0.5 + dot(patches, vec4<f32>(wide.rg, close.gb) - 0.5);
    // On the ground the worn part is what has been walked and driven on. It is a thin
    // dirty film and runs out slowly; fresh snow has an edge.
    let trod = select(0.0, smoothstep(0.26, 0.74, worn + 0.40 * (close.g - 0.5) + 0.34 * (wide.g - 0.5)), ground);
    let soft = mix(select(0.13, 0.09, ground), 0.24, max(trod, select(0.0, 0.8, layer == PACKED)));
    // Deep enough to hide whatever is under it, hollow or not.
    let buried = snowy && trod <= 0.0 && lies - mix(0.96, 0.09, clamp(holds - 0.11, 0.0, 1.0)) >= soft;

    var colour = bare.colour;
    var lean = bare.lean;
    var rough = bare.rough;
    var height = 0.5;
    if !buried {
        if layer > 0 && !river {
            let t = face(select(layer, ASPHALT, layer == PAINT), at, px);
            if layer == PAINT {
                // Tyres take the paint off in patches, the high stones first.
                let left = 0.40 * close.b + 0.35 * close.g + 0.25 * wide.g + 0.25 * (0.5 - t.height);
                let keep = smoothstep(worn * 0.85 - 0.06, worn * 0.85 + 0.10, left);
                colour = mix(table.road.rgb * t.colour, colour * (0.75 + 0.25 * t.colour), keep);
                rough = mix(t.rough, 0.62, keep);
            } else {
                colour *= t.colour;
                rough = t.rough;
            }
            lean = t.lean;
            height = t.height;
            colour *= 1.0 + select(0.14, 0.20, ground) * (wide.r - 0.5) + 0.07 * (wide.g - 0.5);
        }
        if !ground && layer > 0 {
            if layer == STEEL {
                let rust = worn * smoothstep(0.62, 0.86, 0.5 * close.g + 0.3 * wide.b + 0.2 * close.b + 0.15 * (0.5 - height));
                colour = mix(colour, vec3<f32>(0.155, 0.062, 0.030) * (0.7 + 0.6 * close.b), rust * 0.85);
                rough = mix(rough, 0.92, rust);
            }
            // Rain washes dirt down a wall in streaks, in some places more than in others;
            // the street splashes its foot.
            let upright = 1.0 - smoothstep(0.30, 0.62, abs(n.y));
            let streaks = weather(level, vec2<f32>(7.1, 31.0), px).a;
            let washed = worn * (0.30 + 0.70 * smoothstep(0.35, 0.80, wide.g)) * smoothstep(0.66 - 0.36 * worn, 1.05, 0.62 * streaks + 0.24 * wide.r + 0.14 * close.g);
            let splashed = 0.60 * smoothstep(0.85, 0.0, p.y + 0.55 * (close.g - 0.5) + 0.25 * (close.b - 0.5));
            let soil = upright * (1.0 - (1.0 - 0.85 * washed) * (1.0 - splashed)) + (1.0 - upright) * worn * 0.5 * close.g;
            colour = mix(colour, colour * table.dirt.rgb, soil);
            rough = mix(rough, 0.95, soil * 0.6);
        }
        // Where the snow is going the streets stand in its water, rain or not. None of it gets
        // in under a roof (sim::soup::Soup::roofed).
        let open = step(0.5, roof);
        let wet = max(table.how.z, 0.55 * thaw) * open;
        if ground && !river && wet > 0.0 {
            // Stone darkens, and water stands on it where the ground is low. Grass drinks it.
            let drinks = layer == GRASS;
            let low = 0.72 * wide.g + 0.28 * close.r + 0.08 * (0.55 - height);
            let pool = select(wet * smoothstep(0.80, 0.87, low), 0.0, drinks);
            colour *= 1.0 - select(0.38, 0.24, drinks) * wet - 0.32 * pool;
            rough = mix(rough, 0.45, 0.5 * wet);
            rough = mix(rough, 0.09, pool);
            lean *= 1.0 - 0.92 * pool;
        } else if !ground && layer > 0 && table.how.z > 0.0 {
            // Roofs and ledges are wet through as well.
            let hit = table.how.z * open * smoothstep(0.25, 0.60, n.y);
            colour *= 1.0 - 0.32 * hit;
            rough = mix(rough, 0.45, 0.5 * hit);
        }
    }
    if !snowy {
        return Matter(colour, lean, rough);
    }

    let edge = mix(0.96, 0.09, clamp(holds + 0.22 * (0.5 - height), 0.0, 1.0));
    let t = select(clamp((lies - edge) / (2.0 * soft) + 0.5, 0.0, 1.0), 1.0, buried);
    // What is left under wheels and feet is too thin to hide the ground.
    let cover = t * t * (3.0 - 2.0 * t) * mix(1.0, 0.60 + 0.40 * smoothstep(0.62, 0.96, lies), trod);
    // Damp just outside the snow. And its dust is on everything.
    let damp = smoothstep(edge - 0.30, edge - 0.02, lies) * (1.0 - cover);
    colour *= 1.0 - 0.26 * damp;
    rough = mix(rough, 0.62, damp * 0.6);
    colour = mix(colour, table.packed.rgb, select(0.0, (0.05 + 0.10 * close.g) * table.snow.w * (1.0 - thaw), ground));
    if cover <= 0.0 {
        return Matter(colour, lean, rough);
    }

    var s = Matter(vec3<f32>(0.0), vec2<f32>(0.0), 0.0);
    if trod < 1.0 {
        let t = face(SNOW, at, px);
        s.colour += (1.0 - trod) * t.colour * select(table.snow.rgb, table.field.rgb, ground) * (0.95 + 0.06 * wide.g + 0.04 * wide.r);
        s.lean += (1.0 - trod) * t.lean;
        s.rough += (1.0 - trod) * t.rough;
        if table.how.x > 0.5 {
            // The wind has laid it in low waves, all the same way.
            let w = vec2<f32>(dot(p.xz, WIND), dot(p.xz, vec2<f32>(-WIND.y, WIND.x)));
            let h0 = weather(w * vec2<f32>(0.30, 1.0), vec2<f32>(39.0), px).rg;
            let h1 = weather((w + vec2<f32>(1.2, 0.0)) * vec2<f32>(0.30, 1.0), vec2<f32>(39.0), px).rg;
            let h2 = weather((w + vec2<f32>(0.0, 0.5)) * vec2<f32>(0.30, 1.0), vec2<f32>(39.0), px).rg;
            let rise = vec2<f32>(dot(h1 - h0, vec2<f32>(1.4, 1.0)) / 1.2, dot(h2 - h0, vec2<f32>(1.4, 1.0)) / 0.5) * select(0.035, 0.060, ground);
            let slope = vec3<f32>(WIND.x * rise.x - WIND.y * rise.y, 0.0, WIND.y * rise.x + WIND.x * rise.y);
            s.lean -= (1.0 - trod) * vec2<f32>(dot(slope, across), dot(slope, down));
        }
    }
    if trod > 0.0 {
        // The more feet and wheels, the darker.
        let t = face(PACKED, at, px);
        s.colour += trod * t.colour * table.packed.rgb * (1.0 - 0.24 * smoothstep(0.62, 1.0, worn)) * (1.0 - 0.30 * thaw);
        s.lean += trod * t.lean;
        s.rough += trod * mix(t.rough, 0.38, 0.7 * thaw);
    }
    colour = mix(colour, s.colour, cover);
    lean = mix(lean, s.lean, cover);
    rough = mix(rough, s.rough, cover);
    if t < 1.0 && table.how.y > 0.5 && pull.x > 0.0 {
        // Its edge stands a little above what it lies on.
        let step = 0.05;
        let a = weather(level + vec2<f32>(step, 0.0), vec2<f32>(5.3), px);
        let b = weather(level + vec2<f32>(0.0, step), vec2<f32>(5.3), px);
        let c = weather(level + vec2<f32>(step, 0.0), vec2<f32>(47.0), px);
        let d = weather(level + vec2<f32>(0.0, step), vec2<f32>(47.0), px);
        let rise = vec2<f32>(
            dot(patches, vec4<f32>(c.rg, a.gb) - vec4<f32>(wide.rg, close.gb)),
            dot(patches, vec4<f32>(d.rg, b.gb) - vec4<f32>(wide.rg, close.gb)),
        ) * pull / step;
        let up = 0.87 * rise * 6.0 * t * (1.0 - t) / (2.0 * soft) * 0.034;
        let lip = (across * up.x + down * up.y) / max(1.0, length(up) * 1.1);
        lean -= vec2<f32>(dot(lip, across), dot(lip, down));
    }
    return Matter(colour, lean, rough);
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);

    let made = floor(in.uv);
    let part = clamp((in.uv - made - ROOM) / (1.0 - 2.0 * ROOM), vec2<f32>(0.0), vec2<f32>(1.0));
    // How fast the two run across the screen. Taken from the numbers as they come: their
    // whole parts are the same all over a face, but not for the pixels round it.
    let part_dx = dpdx(in.uv) / (1.0 - 2.0 * ROOM);
    let part_dy = dpdy(in.uv) / (1.0 - 2.0 * ROOM);
    let layer = i32(made.x);
    let worn = part.x;
    let river = layer == WATER || layer == FLOES;
    let ground = (layer >= ASPHALT && layer <= GRASS) || layer == PAINT || river;
    let pane = layer == GLASS || layer == LIT;
    let measured = pane || layer == SIGN;

    let p = in.world_position.xyz;
    let n = normalize(in.world_normal);
    let dx = dpdx(p);
    let dy = dpdy(p);
    // How many metres of the face a pixel covers. The camera is orthographic, so it is
    // the same all over the face.
    let px = sqrt(max(length(cross(dx, dy)), 1.0e-9));

    // Which way the picture lies. The ground is laid along its street; a wall has its
    // courses level; a roof has its ribs running down the slope.
    var across: vec3<f32>;
    var down: vec3<f32>;
    let turned = made.y * (3.14159265 / 128.0);
    var level: vec2<f32>;
    if n.y > select(0.985, 0.30, ground) || n.y < -0.985 {
        across = vec3<f32>(cos(turned), 0.0, sin(turned));
        down = vec3<f32>(-sin(turned), 0.0, cos(turned));
        level = vec2<f32>(dot(p, across), dot(p, down));
    } else {
        across = normalize(vec3<f32>(n.z, 0.0, -n.x));
        down = -cross(n, across);
        level = vec2<f32>(dot(p, across), dot(p, down));
        if made.y > 0.5 && !measured {
            // Laid on its side: the slats of a shutter.
            let a = across;
            across = a * cos(turned) + down * sin(turned);
            down = down * cos(turned) - a * sin(turned);
        }
    }
    var at = vec2<f32>(dot(p, across), dot(p, down));
    if layer == 0 && n.y > 0.10 {
        // Round things have no picture of their own, only snow on them. It is laid on from
        // above: axes taken from the face would turn with it, and the snow with them.
        across = normalize(vec3<f32>(1.0, 0.0, 0.0) - n * n.x);
        down = normalize(vec3<f32>(0.0, 0.0, 1.0) - n * n.z);
        level = p.xz;
        at = level;
    }

    // Wheels draw everything out along the road, and on the river the wind does.
    var pull = vec2<f32>(1.0);
    if layer == ASPHALT || layer == PAINT {
        pull = vec2<f32>(0.34, 1.0);
        level *= pull;
    } else if layer == PACKED {
        pull = vec2<f32>(0.0);
        level = vec2<f32>(dot(p.xz, WIND) * 0.13, dot(p.xz, vec2<f32>(-WIND.y, WIND.x)) * 0.8);
    }
    let wide = weather(level, vec2<f32>(47.0), px);
    let close = weather(level, vec2<f32>(5.3), px);

    // Every kind of face ends in the one reckoning of light at the foot of this: windows and
    // wall lie side by side on the screen, and a card that works on a few pixels at once
    // would go through each kind's own.
    if measured {
        // How far it runs along and up, from how fast its two numbers change.
        let ds = vec2<f32>(part_dx.x, part_dy.x);
        let dt = vec2<f32>(part_dx.y, part_dy.y);
        let along = dot(vec2<f32>(dot(dx, across), dot(dy, across)), ds) / max(dot(ds, ds), 1.0e-12);
        let high = abs(dot(vec2<f32>(dx.y, dy.y), dt)) / max(dot(dt, dt), 1.0e-12);
        let wide_m = abs(along);
        var shown: Pane;
        if layer == SIGN {
            shown = placard(i32(made.y), i32(in.color.a * 32.0), pbr_input.material.base_color.rgb, part.x * wide_m, part.y * high, wide_m, high, px, close);
        } else {
            let eye = -normalize(pbr_input.V);
            let way = vec3<f32>(dot(eye, across) * sign(along), eye.y, max(-dot(eye, n), 0.0));
            // Where the street it shows lies.
            let back = reflect(eye, n);
            let seen = p + back * (p.y / max(-back.y, 0.05));
            let street = textureSampleLevel(noise, pictures, seen.xz / 31.0, 2.0);
            shown = window(i32(made.y), layer == LIT, in.color.a, pbr_input.material.base_color.rgb, part.x * wide_m, part.y * high, wide_m, high, way, px, close, 0.5 * street.r + 0.5 * street.g);
            pbr_input.material.reflectance = vec3<f32>(mix(0.35, 0.5, shown.glass));
        }
        pbr_input.material.base_color = vec4<f32>(shown.colour, 1.0);
        pbr_input.material.emissive = vec4<f32>(shown.glow, 1.0);
        pbr_input.material.perceptual_roughness = shown.rough;
    } else {
        var made_of = Matter(pbr_input.material.base_color.rgb, vec2<f32>(0.0), pbr_input.material.perceptual_roughness);
        if river {
            let eye = vec2<f32>(dot(pbr_input.V, across), dot(pbr_input.V, down));
            if layer == WATER {
                made_of = stream(made_of.colour, at, eye, px);
            } else {
                made_of = jam(made_of.colour, at, px, wide, close);
            }
        }
        made_of = weathered(made_of, layer, part, in.color.a, p, n, at, level, pull, across, down, px, wide, close);
        pbr_input.material.base_color = vec4<f32>(made_of.colour, 1.0);
        pbr_input.material.perceptual_roughness = clamp(made_of.rough, 0.09, 1.0);
        // Ice and wet stone take the light of a lamp; plaster and dry asphalt do not.
        pbr_input.material.reflectance = vec3<f32>(mix(0.5, 0.2, smoothstep(0.25, 0.60, made_of.rough)));
        let tip = across * made_of.lean.x + down * made_of.lean.y;
        pbr_input.N = normalize(n + tip);
        // Less of the sky reaches the foot of a wall. And the sky is not as bright all round:
        // without that nothing has any relief in the shade, where most of a street lies in winter.
        let sun = lights.directional_lights[0].direction_to_light.xz;
        let side = sun / max(length(sun), 1.0e-3);
        let faced = clamp(1.0 + BRIGHT_SIDE.x * dot(n.xz, side) + BRIGHT_SIDE.y * dot(tip.xz, side), 0.55, 1.45);
        let upright = 1.0 - smoothstep(0.30, 0.62, abs(n.y));
        pbr_input.diffuse_occlusion *= mix(1.0, 0.80 + 0.20 * smoothstep(0.0, 4.0, p.y), upright) * faced;
    }

    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
