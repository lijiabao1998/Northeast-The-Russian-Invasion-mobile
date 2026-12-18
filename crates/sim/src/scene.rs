//! Everything in Heihe that is not a building: snow, the frozen river and its
//! embankment, streets and pavements, lamps, pollarded trees, parked cars, the
//! landmarks (central, riverside, skyline), and where each shop board hangs.

use crate::city::{Bank, City};
use crate::facade::{self, Known};
use crate::geom::{hash01, nearest_on_segment, point_in_ring, P2};
use crate::look::{dress, Palette, Rgb, River};
use crate::soup::{world, world_dir, Soup};
use crate::surface::{Pen, Surface};
use std::collections::HashMap;

mod central;
mod fittings;
mod frost;
mod plan;
mod riverside;
mod skyline;
mod street;
mod strolls;
pub mod trees;
mod yards;
pub use frost::mound;
pub use plan::plan;

pub struct Board {
    pub centre: [f32; 3],
    /// Unit vector along the board, left to right as you face it.
    pub right: [f32; 3],
    pub normal: [f32; 3],
    pub width: f32,
    pub height: f32,
    pub zh: String,
    pub ru: String,
    pub back: Rgb,
    pub ink: Rgb,
}

/// One building on the Chinese bank, kept apart so it can be cut away when it hides you.
pub struct Block {
    pub id: i64,
    pub footprint: Vec<P2>,
    pub height: f32,
    /// All of it.
    pub solid: Soup,
    /// What stands in for it, see-through, while it is cut away (facade::Built::ghost).
    pub ghost: Soup,
    /// Its corner crown's triangles in the world, as drawn (facade::Built::crown).
    pub crown: Vec<[[f32; 3]; 3]>,
    /// Where its walls stand further out than facade::SKIN: balconies.
    pub bulges: Vec<facade::Bulge>,
    /// Where one comes out of it, and which way (facade::Built::doors).
    pub doors: Vec<(P2, P2)>,
}

#[derive(Default)]
pub struct Scene {
    pub ground: Soup,
    /// The far bank, all in one: it is across the ice and never in the way.
    pub buildings: Soup,
    pub blocks: Vec<Block>,
    /// What the walls of each building leave room for: with it any of them can be drawn
    /// again (facade::build), with holes in it (facade::breach).
    pub known: HashMap<i64, Known>,
    pub props: Soup,
    /// Snow shovelled off the road and swept up round the trees.
    pub heaps: Soup,
    /// The glowing heads of the street lamps (drawn unlit, bright after dark).
    pub lamp_glow: Soup,
    pub lamp_heads: Vec<[f32; 3]>,
    /// Each post's lit heads as one light: between them, and how many heads it stands
    /// for. Placed at one head instead, the pool under the other lost up to 40%.
    pub lamp_posts: Vec<([f32; 3], usize)>,
    pub boards: Vec<Board>,
    pub stands: Vec<Stand>,
    pub landmarks: Vec<Landmark>,
    pub trees: Vec<trees::Tree>,
    /// What they look like at this time of the year.
    pub tree_shapes: Vec<Soup>,
}

/// A model standing at the kerb (tools/models/civil.py): a parked car, a motor
/// tricycle, a pair of bins.
#[derive(Clone, Copy, Debug)]
pub struct Stand {
    pub model: &'static str,
    pub at: P2,
    /// The way its nose points.
    pub dir: P2,
    pub paint: Rgb,
    /// Left alone since the snow came: it lies on it.
    pub snowed: bool,
}

/// A model there is only one or two of in the town (tools/models/landmarks.py).
#[derive(Clone, Copy, Debug)]
pub struct Landmark {
    pub model: &'static str,
    pub at: P2,
    /// How high its foot is. The figures begin on top of their plinths.
    pub up: f32,
    /// The way it looks.
    pub dir: P2,
}

fn along(line: &[P2], every: f32, mut each: impl FnMut(P2, P2)) {
    let mut carry = every * 0.5;
    for w in line.windows(2) {
        let len = w[0].dist(w[1]);
        let dir = w[1].sub(w[0]).norm();
        let mut s = carry;
        while s < len {
            each(w[0].add(dir.mul(s)), dir);
            s += every;
        }
        carry = s - len;
    }
}

fn offset(line: &[P2], by: f32) -> Vec<P2> {
    // Positive `by` is to the right of travel.
    let mut out = Vec::with_capacity(line.len());
    for i in 0..line.len() {
        let (before, after) = crate::soup::bend(line, i);
        let dir = before.add(after).norm();
        out.push(line[i].add(dir.right().mul(by)));
    }
    out
}

pub fn build(city: &City, pal: &Palette) -> Scene {
    let mut scene = Scene::default();
    scene.boards = boards(city, pal, &mut scene.props);

    let known = known(city, &scene.boards);
    let nothing = Known::default();
    let (mut doors, mut shops) = (Vec::new(), Vec::new());
    for b in &city.buildings {
        let built = facade::build(b, dress(b, city), pal, known.get(&b.id).unwrap_or(&nothing));
        if b.bank == Bank::China {
            doors.extend(&built.doors);
            shops.extend(built.shops);
            scene.blocks.push(Block { id: b.id, footprint: b.footprint.clone(), height: b.height, solid: built.solid, ghost: built.ghost, crown: built.crown, bulges: built.bulges, doors: built.doors });
        } else {
            scene.buildings.append(&built.solid);
        }
    }

    scene.known = known;

    lamps(city, pal, &mut scene);
    scene.trees = trees::stand(city);
    scene.tree_shapes = trees::shapes(pal);
    poles_and_wires(city, pal, &mut scene.props);
    cars(city, pal, &mut scene.stands);
    trikes(city, pal, &mut scene.stands);
    bins(city, pal, &mut scene.stands);
    central::street(city, pal, &mut scene);
    central::goods_arches(city, pal, &mut scene);
    central::mother(city, pal, &mut scene);
    riverside::front(city, pal, &mut scene);
    skyline::wheel(city, pal, &mut scene);
    skyline::tower(pal, &mut scene);
    skyline::ropeway(city, pal, &mut scene);
    skyline::far_bank(city, pal, &mut scene);
    ground(city, pal, &doors, &shops, &mut scene);
    scene
}

/// Everything that is walked and driven on, and the snow lying on it.
fn ground(city: &City, pal: &Palette, doors: &[(P2, P2)], shops: &[(P2, P2)], scene: &mut Scene) {
    let Scene { ground: g, heaps, props, stands, trees, .. } = scene;
    let net = street::Network::new(&city.roads);
    let edges = net.kerbs();
    let walls = street::Walls::new(city);
    let zebras = street::zebras(&city.roads, &net);
    yards::field(g, pal);
    river(city, pal, g);
    yards::shopfronts(g, &net, &walls, city, shops, pal);
    yards::behind(&mut yards::Lot { g, heaps, props, stands, trees }, &net, &walls, city, doors, pal);
    street::carriageways(g, &net, &zebras, &city.roads, pal);
    street::pavements(g, &net, &edges, &walls, city, pal);
    strolls::promenades(g, &net, &walls, city, pal);
    street::cleared(g, heaps, &net, &edges, &zebras, city, pal);
    square(city, pal, g);
    trees::banks(trees, &net, &walls, pal, heaps);
}

/// What the walls of each building have to leave room for: the doors and windows of the
/// rooms behind them, and the boards that hang on them.
pub fn known(city: &City, boards: &[Board]) -> HashMap<i64, Known> {
    let outline: HashMap<i64, &[P2]> = city.buildings.iter().map(|b| (b.id, b.footprint.as_slice())).collect();
    let mut out: HashMap<i64, Known> = HashMap::new();
    for room in crate::interior::build_interiors(city) {
        if let Some(ring) = outline.get(&room.building_id) {
            out.entry(room.building_id).or_default().fronts.extend(facade::Front::of(ring, &room));
        }
    }
    for board in boards {
        let (at, normal) = (P2::new(board.centre[0], -board.centre[2]), P2::new(board.normal[0], -board.normal[2]));
        for b in city.buildings.iter().filter(|b| b.bank == Bank::China && b.centroid.dist(at) < 140.0) {
            let n = b.footprint.len();
            for i in 0..n {
                let (a, c) = (b.footprint[i], b.footprint[(i + 1) % n]);
                let dir = c.sub(a).norm();
                let (s, off) = (at.sub(a).dot(dir), at.sub(a).dot(dir.right()));
                if dir.right().dot(normal) > 0.98 && (0.1..0.5).contains(&off) && s > -board.width * 0.5 && s < a.dist(c) + board.width * 0.5 {
                    out.entry(b.id).or_default().boards.push((i, s - board.width * 0.5, s + board.width * 0.5));
                }
            }
        }
    }
    out
}

fn oct_prism(soup: &mut Soup, at: P2, h0: f32, h1: f32, r0: f32, r1: f32, colour: Rgb) {
    let slope = (r0 - r1) / (h1 - h0).max(0.01);
    for i in 0..8 {
        let a0 = i as f32 * std::f32::consts::TAU / 8.0;
        let a1 = (i + 1) as f32 * std::f32::consts::TAU / 8.0;
        let d0 = P2::new(a0.cos(), a0.sin());
        let d1 = P2::new(a1.cos(), a1.sin());
        let mid = P2::new(((a0 + a1) * 0.5).cos(), ((a0 + a1) * 0.5).sin());
        let l = (1.0 + slope * slope).sqrt();
        let n = [mid.x / l, slope / l, -mid.y / l];
        soup.quad(
            [world(at.add(d0.mul(r0)), h0), world(at.add(d1.mul(r0)), h0), world(at.add(d1.mul(r1)), h1), world(at.add(d0.mul(r1)), h1)],
            n,
            colour,
        );
    }
}

fn building_near(city: &City, p: P2, margin: f32) -> bool {
    for b in city.buildings.iter().filter(|b| b.bank == Bank::China) {
        if b.centroid.dist(p) > 85.0 {
            continue;
        }
        if point_in_ring(p, &b.footprint) {
            return true;
        }
        let n = b.footprint.len();
        for i in 0..n {
            if p.dist(nearest_on_segment(p, b.footprint[i], b.footprint[(i + 1) % n])) < margin {
                return true;
            }
        }
    }
    false
}

/// `p`, or if the map has it in a house, `by` metres in front of the nearest wall.
fn before_house(city: &City, p: P2, by: f32) -> P2 {
    let Some(b) = city.buildings.iter().find(|b| b.bank == Bank::China && b.centroid.dist(p) < 85.0 && point_in_ring(p, &b.footprint)) else { return p };
    let n = b.footprint.len();
    let sides = (0..n).map(|i| (b.footprint[i], b.footprint[(i + 1) % n]));
    let foot = |s: &(P2, P2)| nearest_on_segment(p, s.0, s.1);
    sides.min_by(|x, y| p.dist(foot(x)).total_cmp(&p.dist(foot(y)))).map_or(p, |s| foot(&s).add(s.1.sub(s.0).norm().right().mul(by)))
}

fn smooth_river_out(bank: &[P2]) -> P2 {
    if bank.len() < 2 {
        return P2::new(0.40, 0.92).norm();
    }
    let d = bank[bank.len() - 1].sub(bank[0]).norm();
    let n = P2::new(-d.y, d.x);
    if n.y > 0.0 { n } else { n.mul(-1.0) }
}

fn decimate_bank(bank: &[P2], step: usize) -> Vec<P2> {
    if bank.len() <= 2 {
        return bank.to_vec();
    }
    let mut out = Vec::with_capacity(bank.len() / step + 2);
    for (i, &p) in bank.iter().enumerate() {
        if i == 0 || i + 1 == bank.len() || i % step == 0 {
            out.push(p);
        }
    }
    out
}

/// The brick walk through the park by the river.
fn park_walk(city: &City) -> Vec<P2> {
    decimate_bank(&offset(&city.bank, 22.0), 6)
}

const PARK_WALK_W: f32 = 4.2;

/// Where the paths on the map begin and end.
fn path_ends(city: &City) -> impl Iterator<Item = P2> + '_ {
    city.roads.iter().filter(|r| r.pedestrian() && r.line.len() > 1).flat_map(|r| [r.line[0], r.line[r.line.len() - 1]])
}

/// The same in the stretches there are of it: where a path on the map runs beside it there
/// is only that one, and the walk turns into it. With each stretch, at which of its ends it
/// simply stops.
fn park_walks(city: &City) -> Vec<(Vec<P2>, [bool; 2])> {
    let line = yards::stations(&park_walk(city), |_| 5.0);
    let paths = || city.roads.iter().filter(|r| r.pedestrian()).flat_map(|r| r.line.windows(2));
    let path = |p: P2| paths().map(|w| crate::geom::nearest_on_segment(p, w[0], w[1])).min_by(|a, b| a.dist(p).total_cmp(&b.dist(p)));
    // Where the path itself begins or ends there, right at its end.
    let joint = |p: P2| path_ends(city).find(|e| e.dist(p) < 12.0).or_else(|| path(p));
    let beside: Vec<bool> = line.iter().map(|&p| path(p).is_some_and(|q| q.dist(p) < 7.5)).collect();
    let mut out = Vec::new();
    let mut from = 0;
    for part in beside.chunk_by(|a, b| a == b) {
        let to = from + part.len();
        if !part[0] && part.len() > 4 {
            let mut walk = line[from..to].to_vec();
            walk.splice(0..0, (from > 0).then(|| joint(line[from.saturating_sub(2)])).flatten());
            walk.extend((to < line.len()).then(|| joint(line[(to + 1).min(line.len() - 1)])).flatten());
            out.push((walk, [from == 0, to == line.len()]));
        }
        from = to;
    }
    out
}

/// The Heilongjiang, and what runs along it: the promenade and the walk through the park.
fn river(city: &City, pal: &Palette, g: &mut Soup) {
    if city.bank.len() < 2 {
        return;
    }
    let snow = pal.get("snow_ground");
    let sheet = pal.get("river_ice");
    // The river's face: frosted ice in winter, water once it is open.
    let base_ice = pal.get_or("river_surface", sheet.mix(snow, 0.22));
    let river_out = smooth_river_out(&city.bank);
    let ice = match pal.river {
        // With the wind's snow on it.
        River::Frozen => Pen::new(Surface::Packed, 0.62, 0.0),
        River::Floes => Pen::new(Surface::Floes, 0.0, 0.0),
        River::Open => Pen::new(Surface::Water, 0.0, 0.0),
    }
    .along(river_out);
    g.pen = ice;
    // Over to the other bank: how far out, how deep it looks, how much snow lies there.
    // Open water is a darker blue in the middle; of new ice only that along the shores has
    // lain long enough to have any snow.
    let across: &[(f32, f32, f32)] = match pal.river {
        River::Frozen => &[(0.0, 0.0, 0.62), (780.0, 0.0, 0.62)],
        River::Floes => &[(0.0, 0.0, 0.95), (9.0, 0.0, 0.74), (18.0, 0.0, 0.46), (30.0, 0.0, 0.0), (692.0, 0.0, 0.0), (712.0, 0.0, 0.6), (780.0, 0.0, 0.95)],
        River::Open => &[(0.0, 0.0, 0.0), (60.0, 0.35, 0.0), (210.0, 0.80, 0.0), (540.0, 0.80, 0.0), (690.0, 0.35, 0.0), (780.0, 0.0, 0.0)],
    };
    let looks = |&(_, deep, snow): &(f32, f32, f32)| {
        let colour = if pal.river == River::Open { base_ice.mix(sheet, deep) } else { base_ice };
        (crate::soup::linear(colour), Pen { snow, ..ice }.uv())
    };
    for w in city.bank.windows(2) {
        for (near, far) in across.iter().zip(&across[1..]) {
            let mut ring = [w[0].add(river_out.mul(near.0)), w[1].add(river_out.mul(near.0)), w[1].add(river_out.mul(far.0)), w[0].add(river_out.mul(far.0))];
            let nearer = [ring[0], ring[1]];
            if crate::geom::signed_area(&ring) < 0.0 {
                ring.reverse();
            }
            if crate::geom::signed_area(&ring) > 0.5 {
                let from = g.pos.len();
                g.flat(&ring, -0.03, base_ice);
                for k in from..g.pos.len() {
                    let p = P2::new(g.pos[k][0], -g.pos[k][2]);
                    (g.col[k], g.uv[k]) = looks(if nearer.iter().any(|q| q.dist(p) < 0.01) { near } else { far });
                }
            }
        }
    }
    let smooth = decimate_bank(&city.bank, 12);
    if pal.river == River::Frozen {
        on_the_ice(city, pal, g, ice, base_ice, &smooth, river_out);
    }

    // The promenade on this bank: slabs, a darker course along each edge, swept down
    // its middle. The brick walk through the park, and the far bank's embankment.
    let stone = pal.get("granite_paving");
    let dir = city.bank[city.bank.len() - 1].sub(city.bank[0]).norm();
    g.pen = Pen::new(Surface::Slabs, 0.8, 0.5).along(dir);
    let quay = offset(&city.bank, 5.0);
    // The foot of the wall, on the river's side of it.
    g.ribbon(&offset(&city.bank, 0.2), 0.8, 0.0165, pal.get("embankment").mix(stone, 0.3));
    g.laid(&quay, &[(-4.5, 0.95, 0.2), (-2.4, 0.5, 0.95), (0.6, 0.42, 1.0), (4.5, 0.95, 0.25)], 0.02, stone);
    for x in [-3.6f32, 3.6] {
        g.pen = Pen::new(Surface::Slabs, 0.85, 0.4).along(dir);
        g.ribbon(&offset(&city.bank, 5.0 + x), 0.6, 0.0235, pal.get("granite_dark").mix(stone, 0.25));
    }
    g.pen = Pen::new(Surface::Pavers, 0.8, 0.5).along(dir);
    let half = PARK_WALK_W * 0.5;
    let (paved, way) = (pal.get("promenade_paving_red"), g.pen);
    for (walk, stops) in park_walks(city) {
        let ends = [(walk[0], stops[0]), (walk[walk.len() - 1], stops[1])];
        yards::strip(g, &walk, &[-half, -half * 0.4, half * 0.4, half], 0.024, |p, x| {
            let (snow, wear) = if x.abs() < half * 0.5 { (0.82, 0.9) } else { (0.97, 0.2) };
            // Nobody goes on past where it stops: there it lies under the snow.
            let open = ends.iter().filter(|e| e.1).map(|e| p.dist(e.0) / 16.0).fold(1.0, f32::min);
            (Pen { snow: 1.0 - (1.0 - snow) * open, wear: wear * open, ..way }, paved)
        });
    }
    // A round place where a path on the map ends at it.
    let line = park_walk(city);
    for at in path_ends(city).filter(|&p| dist_to_poly_local(p, &line) < 7.5) {
        let round = |r: f32| (0..28).map(|k| std::f32::consts::TAU * k as f32 / 28.0).map(|a| at.add(P2::new(a.cos(), a.sin()).mul(r))).collect::<Vec<_>>();
        g.pen = Pen { snow: 0.9, wear: 0.5, ..way };
        g.flat(&round(PARK_WALK_W * 0.74), 0.0712, pal.get("granite_dark").mix(stone, 0.25));
        g.flat(&round(PARK_WALK_W * 0.74 - 0.28), 0.0718, paved);
    }
    let far_shore: Vec<P2> = smooth.iter().map(|p| p.add(river_out.mul(725.0))).collect();
    g.pen(Surface::Concrete, 0.6, 0.5);
    g.ribbon(&far_shore, 6.5, 0.15, pal.get("embankment"));
}

/// What there is to see on a sheet that lies from bank to bank: where the wind has swept it,
/// where it has cracked, its drifts, and the tracks of the hovercraft.
fn on_the_ice(city: &City, pal: &Palette, g: &mut Soup, ice: Pen, base_ice: Rgb, smooth: &[P2], river_out: P2) {
    g.pen = ice;
    // What the wind has driven up along both shores, thinning out over the ice.
    let river_snow = pal.get_or("river_snow", pal.get("snow_ground"));
    for (idx, (dist_out, width)) in [(12.0f32, 24.0f32), (710.0, 28.0)].into_iter().enumerate() {
        let apron: Vec<P2> = smooth.iter().map(|p| p.add(river_out.mul(dist_out))).collect();
        let half = width * 0.5;
        g.laid(&apron, &[(-half, 0.62, 0.0), (-half * 0.4, 0.96, 0.1), (half * 0.4, 0.96, 0.1), (half, 0.62, 0.0)], -0.021 + idx as f32 * 0.0005, river_snow.mix(base_ice, 0.55));
    }
    // Swept bare in the middle, where it blows hardest.
    let mid_channel: Vec<P2> = smooth.iter().map(|p| p.add(river_out.mul(225.0))).collect();
    g.laid(&mid_channel, &[(-78.0, 0.62, 0.0), (-34.0, 0.34, 0.0), (34.0, 0.34, 0.0), (78.0, 0.62, 0.0)], -0.025, base_ice);
    // Cracks right along the sheet, where the ice has pressed and opened.
    let crack_col = pal.get("river_ice_dark").mix(base_ice, 0.35);
    g.pen = Pen { snow: 0.12, ..ice };
    for (ci, (base_off, amp, w)) in [(48.0f32, 14.0f32, 0.36f32), (162.0, 22.0, 0.5), (335.0, 18.0, 0.4)].into_iter().enumerate() {
        let crack: Vec<P2> = city
            .bank
            .iter()
            .step_by(3)
            .enumerate()
            .map(|(i, p)| {
                let stray = (i as f32 * 0.21 + ci as f32 * 1.9).sin() * amp + 3.2 * (hash01(i as i64, 8300 + ci as u32) - 0.5);
                p.add(river_out.mul(base_off + stray))
            })
            .collect();
        g.ribbon(&crack, w, -0.018 + ci as f32 * 0.0004, crack_col);
        // And the side cracks running off it.
        for (i, p) in crack.iter().enumerate().skip(1).step_by(3) {
            let t = |salt: u32| hash01(i as i64 * 7 + ci as i64, salt);
            let dir = river_out.mul(if t(8310) < 0.5 { 1.0 } else { -1.0 }).add(river_out.right().mul(1.6 * (t(8311) - 0.5)));
            let (a, b) = (p.add(dir.mul(5.0 + 6.0 * t(8312))), p.add(dir.mul(13.0 + 14.0 * t(8313))).add(river_out.right().mul(5.0 * (t(8314) - 0.5))));
            g.ribbon(&[*p, a, b], w * 0.5, -0.0165 + ci as f32 * 0.0004, crack_col);
        }
    }
    // Long drifts the wind has laid over it, all the same way: tails that begin and
    // end in nothing.
    g.pen = Pen { snow: 1.0, ..ice };
    let (west, east) = (city.bank[0], city.bank[city.bank.len() - 1]);
    let drifts = (west.dist(east) / 26.0) as i64;
    let wind = P2::new(0.82, -0.57);
    for k in 0..drifts {
        let t = |salt: u32| hash01(k, salt);
        let shore = city.bank[((k as f32 + t(8320)) / drifts as f32 * (city.bank.len() - 1) as f32) as usize];
        let at = shore.add(river_out.mul(26.0 + 640.0 * t(8321) * t(8322)));
        let way = wind.add(wind.right().mul(0.34 * (t(8323) - 0.5))).norm();
        let (long, wide) = (9.0 + 26.0 * t(8324), 0.9 + 1.9 * t(8325));
        let n = 6;
        let base = g.pos.len() as u32;
        for i in 0..=n {
            let s = i as f32 / n as f32;
            let body = (s * (1.0 - s) * 4.0).powf(0.6) * (1.25 - 0.5 * s);
            let mid = at.add(way.mul(long * (s - 0.5))).add(way.right().mul(1.1 * (hash01(k * 16 + i as i64, 8326) - 0.5)));
            for (x, lies) in [(-1.0f32, 0.62f32), (-0.35, 0.62 + 0.38 * body), (0.35, 0.62 + 0.38 * body), (1.0, 0.62)] {
                g.pos.push(world(mid.add(way.right().mul(x * wide * (0.25 + 0.75 * body))), -0.016 + (k % 8) as f32 * 0.0004));
                g.nor.push([0.0, 1.0, 0.0]);
                g.col.push(crate::soup::linear(base_ice));
                g.uv.push(Pen { snow: lies, ..g.pen }.uv());
            }
        }
        for i in 0..n {
            for j in 0..3 {
                let a = base + i * 4 + j;
                g.idx.extend_from_slice(&[a, a + 1, a + 4, a + 1, a + 5, a + 4]);
            }
        }
    }

    // Where the hovercraft run out from the slipway.
    let along_bank = P2::new(-river_out.y, river_out.x);
    let slipway_start = P2::new(-95.0, 82.0);
    let ice_trail = [
        slipway_start,
        slipway_start.add(river_out.mul(55.0)).add(along_bank.mul(12.0)),
        slipway_start.add(river_out.mul(160.0)).add(along_bank.mul(45.0)),
        slipway_start.add(river_out.mul(340.0)).add(along_bank.mul(70.0)),
        slipway_start.add(river_out.mul(560.0)).add(along_bank.mul(30.0)),
        slipway_start.add(river_out.mul(710.0)).add(along_bank.mul(-10.0)),
    ];
    g.pen = Pen { snow: 0.4, wear: 1.0, ..ice };
    for side in [-1.4f32, 1.4] {
        g.laid(&offset(&ice_trail, side), &[(-0.7, 0.62, 0.3), (-0.25, 0.30, 1.0), (0.25, 0.30, 1.0), (0.7, 0.62, 0.3)], -0.010, pal.get("river_ice_dark").mix(river_snow, 0.3));
    }
}

/// How far Mother Square reaches from the sculpture, and how far towards the river.
const PLAZA: (f32, f32) = (26.5, 16.0);

/// An eight-sided ring round `at`, flatter on its north side, where the embankment is.
fn plaza(at: P2, (r, north): (f32, f32)) -> Vec<P2> {
    (0..8)
        .map(|k| {
            let a = (k as f32 + 0.5) * std::f32::consts::TAU / 8.0;
            at.add(P2::new(a.cos() * r, a.sin() * if a.sin() > 0.0 { north } else { r }))
        })
        .collect()
}

/// Mother Square: an eight-sided plaza in two kinds of granite round the sculpture.
fn square(city: &City, pal: &Palette, g: &mut Soup) {
    let (light, dark) = (pal.get("granite_paving"), pal.get("granite_dark"));
    for l in city.landmarks.iter().filter(|l| l.kind == "sculpture") {
        let ring = |r: f32, north: f32| plaza(l.at, (r, north));
        g.pen = Pen::new(Surface::Slabs, 0.62, 0.6);
        g.flat(&plaza(l.at, PLAZA), 0.050, light);
        // Courses of dark stone round it, and one out to each corner.
        g.pen = Pen::new(Surface::Slabs, 0.5, 0.8);
        g.flat(&ring(15.5, 10.5), 0.054, dark);
        for (r, north) in [(25.9f32, 15.5f32), (20.8, 13.2)] {
            let round = ring(r, north);
            for k in 0..8 {
                let (a, b) = (round[k], round[(k + 1) % 8]);
                g.pen = Pen::new(Surface::Slabs, 0.6, 0.6).along(b.sub(a).norm());
                g.ribbon(&[a, b], 0.6, 0.0525 + k as f32 * 0.0001, dark);
            }
        }
        for (a, b) in ring(15.0, 10.2).into_iter().zip(ring(26.0, 15.7)) {
            g.pen = Pen::new(Surface::Slabs, 0.6, 0.6).along(b.sub(a).norm());
            g.ribbon(&[a, b], 0.45, 0.0535, dark);
        }
        g.pen = Pen::new(Surface::Slabs, 0.4, 1.0);
        let inner = [P2::new(-7.0, -7.0), P2::new(7.0, -7.0), P2::new(7.0, 7.0), P2::new(-7.0, 7.0)].map(|d| l.at.add(d));
        g.flat(&inner, 0.058, light.mix(dark, 0.5));
    }
}

fn nearest_road_dir(city: &City, p: P2) -> (P2, f32) {
    let mut best = f32::MAX;
    let mut dir = P2::new(1.0, 0.0);
    for road in &city.roads {
        for w in road.line.windows(2) {
            let d = p.dist(nearest_on_segment(p, w[0], w[1]));
            if d < best {
                best = d;
                dir = w[1].sub(w[0]).norm();
            }
        }
    }
    (dir, best)
}

fn lamps(city: &City, pal: &Palette, scene: &mut Scene) {
    let post = pal.get("lamp_post");
    for (i, at) in city.lamps.iter().enumerate() {
        let at = &before_house(city, *at, 0.6);
        let (dir, _) = nearest_road_dir(city, *at);
        let yaw = dir.y.atan2(dir.x);
        scene.props.boxed(*at, 0.0, [0.40, 0.078, 0.40], yaw, post);
        oct_prism(&mut scene.props, *at, 0.05, 0.95, 0.125, 0.115, post);
        oct_prism(&mut scene.props, *at, 0.95, 7.55, 0.085, 0.052, post);
        oct_prism(&mut scene.props, *at, 7.40, 7.75, 0.080, 0.070, post);
        // The little door to its wiring, toward the pavement.
        scene.props.boxed(at.add(dir.mul(0.115)), 0.42, [0.02, 0.36, 0.14], yaw + std::f32::consts::FRAC_PI_2, post.mix(Rgb { r: 1.0, g: 1.0, b: 1.0 }, 0.12));
        // Two arms over the road and the pavement, as on the real streets.
        let mut lit = Vec::new();
        for side in [-1.0f32, 1.0] {
            let out = |along: f32, up: f32| world(at.add(dir.right().mul(side * along)), up);
            for ((a, za), (b, zb)) in [((0.0, 7.60), (0.35, 7.88)), ((0.35, 7.88), (0.85, 8.05)), ((0.85, 8.05), (1.48, 8.10))] {
                scene.props.beam(out(a, za), out(b, zb), 0.062, post);
            }
            let head = at.add(dir.right().mul(side * 1.8));
            scene.props.boxed(head, 8.00, [0.30, 0.10, 0.74], yaw, post);
            scene.props.boxed(head, 8.10, [0.18, 0.05, 0.50], yaw, post);
            scene.lamp_glow.boxed(head, 7.93, [0.24, 0.07, 0.58], yaw, pal.get("lamp_sodium"));
            if side > 0.0 || i % 2 == 0 {
                scene.lamp_heads.push(world(head, 7.7));
                lit.push(head);
            }
        }
        let mid = P2::new(lit.iter().map(|p| p.x).sum::<f32>() / lit.len() as f32, lit.iter().map(|p| p.y).sum::<f32>() / lit.len() as f32);
        scene.lamp_posts.push((world(mid, 7.7), lit.len()));
    }
}

fn poles_and_wires(city: &City, pal: &Palette, props: &mut Soup) {
    let concrete = pal.get("pole_concrete");
    let black = pal.get("car_black");
    let yellow = pal.get("road_line_yellow");
    let arm_col = pal.get("lamp_post");
    let ins_col = pal.get("tile_white");
    let wire_col = pal.get("wire_dark");
    for road in city.roads.iter().filter(|r| !r.pedestrian() && r.width >= 8.5) {
        let line = offset(&road.line, -(road.width * 0.5 + 1.1));
        let mut prev: Option<(P2, P2)> = None;
        along(&line, 42.0, |p, dir| {
            // Where another road runs through, it stands on this side of it or the other.
            let clear = (0..=12).flat_map(|m| [m as f32, -(m as f32)]).map(|m| p.add(dir.mul(m))).find(|&p| !city.in_traffic(p, 0.4));
            let Some(p) = clear.filter(|&p| !building_near(city, p, 2.2)) else {
                prev = None;
                return;
            };
            let yaw = dir.y.atan2(dir.x);
            let across = dir.right();
            oct_prism(props, p, 0.0, 9.0, 0.160, 0.096, concrete);
            for b in 0..4 {
                let c = if b % 2 == 0 { black } else { yellow };
                oct_prism(props, p, 0.2 + b as f32 * 0.35, 0.54 + b as f32 * 0.35, 0.172 - b as f32 * 0.002, 0.170 - b as f32 * 0.002, c);
            }
            props.boxed(p, 8.35, [0.08, 0.09, 1.6], yaw, arm_col);
            for s in [-1.0f32, 1.0] {
                props.beam(world(p.add(across.mul(s * 0.62)), 8.36), world(p.add(across.mul(s * 0.09)), 7.86), 0.035, arm_col);
            }
            for off in [-0.6, 0.0, 0.6] {
                let at = p.add(across.mul(off));
                let foot = if off == 0.0 { 9.0 } else { 8.44 };
                oct_prism(props, at, foot, foot + 0.05, 0.020, 0.052, ins_col);
                oct_prism(props, at, foot + 0.05, foot + 0.09, 0.052, 0.030, ins_col);
                oct_prism(props, at, foot + 0.09, foot + 0.15, 0.042, 0.018, ins_col);
            }
            if let Some((q, q_across)) = prev {
                let mid = p.lerp(q, 0.5);
                if p.dist(q) < 55.0 && !building_near(city, mid, 1.8) {
                    for s in [-0.55f32, 0.55] {
                        let a2 = q.add(q_across.mul(s));
                        let b2 = p.add(across.mul(s));
                        for seg in 0..4 {
                            let t0 = seg as f32 * 0.25;
                            let t1 = (seg + 1) as f32 * 0.25;
                            let sag0 = 0.45 * 4.0 * t0 * (1.0 - t0);
                            let sag1 = 0.45 * 4.0 * t1 * (1.0 - t1);
                            props.beam(world(a2.lerp(b2, t0), 8.56 - sag0), world(a2.lerp(b2, t1), 8.56 - sag1), 0.035, wire_col);
                        }
                    }
                }
            }
            prev = Some((p, across));
        });
    }
}

fn cars(city: &City, pal: &Palette, stands: &mut Vec<Stand>) {
    let paints = ["car_white", "car_white", "car_silver", "car_white", "car_black", "car_silver"];
    for (i, at) in city.cars.iter().enumerate() {
        if building_near(city, *at, 0.0) {
            continue;
        }
        let id = i as i64;
        let (dir, d) = nearest_road_dir(city, *at);
        // Most are left the way the traffic runs on their side of the road.
        let right = nearest_road_dir(city, at.add(dir.right().mul(0.4))).1 > d;
        let dir = if right == (hash01(id, 12) < 0.9) { dir } else { dir.mul(-1.0) };
        let kind = hash01(id, 9);
        let (model, paint) = if kind < 0.16 {
            ("covered", pal.get("camo_cover"))
        } else {
            let paint = pal.get(paints[(hash01(id, 3) * paints.len() as f32) as usize % paints.len()]);
            (if kind < 0.50 { "sedan" } else if kind < 0.76 { "suv" } else { "van" }, paint)
        };
        stands.push(Stand { model, at: *at, dir, paint, snowed: kind < 0.16 || hash01(id, 4) < 0.55 });
    }
}

/// The wheeled bins, out by a lamp post here and there.
fn bins(city: &City, pal: &Palette, stands: &mut Vec<Stand>) {
    for (i, lamp) in city.lamps.iter().enumerate() {
        let id = i as i64;
        if hash01(id, 83) > 0.24 {
            continue;
        }
        let (dir, d) = nearest_road_dir(city, *lamp);
        let out = if nearest_road_dir(city, lamp.add(dir.right().mul(0.4))).1 > d { dir.right() } else { dir.right().mul(-1.0) };
        let at = lamp.add(dir.mul(1.3)).add(out.mul(0.5));
        if city.in_traffic(at, 0.3) || building_near(city, at, 0.7) || stands.iter().any(|s| s.at.dist(at) < 3.2) || city.trees.iter().any(|(t, _)| t.dist(at) < 1.2) {
            continue;
        }
        // Their fronts to the pavement, not one quite straight.
        let turn = (hash01(id, 84) - 0.5) * 0.5;
        let dir = P2::new(out.x * turn.cos() - out.y * turn.sin(), out.x * turn.sin() + out.y * turn.cos());
        stands.push(Stand { model: "bins", at, dir, paint: pal.get("car_silver"), snowed: hash01(id, 85) < 0.6 });
    }
}

fn trikes(city: &City, pal: &Palette, stands: &mut Vec<Stand>) {
    let paints = [pal.get("trike_red"), pal.get("trike_yellow"), pal.get("trike_teal")];
    let mut placed: Vec<P2> = Vec::new();
    let mut place_trike = |at: P2, dir: P2, idx: usize| {
        if placed.len() >= 92 {
            return;
        }
        if city.in_traffic(at, 0.6)
            || building_near(city, at, 1.3)
            || city.cars.iter().any(|c| c.dist(at) < 4.5)
            || placed.iter().any(|p| p.dist(at) < 6.0)
        {
            return;
        }
        placed.push(at);
        let snowed = hash01(idx as i64, 41 + placed.len() as u32) < 0.5;
        stands.push(Stand { model: "trike", at, dir, paint: paints[idx % paints.len()], snowed });
    };
    for (i, road) in city.roads.iter().filter(|r| !r.pedestrian() && r.width >= 8.5).enumerate() {
        for side in [-1.0f32, 1.0] {
            let edge = offset(&road.line, side * (road.width * 0.5 + 1.85));
            let mut k = 0usize;
            along(&edge, 28.0, |p, dir| {
                k += 1;
                if hash01((i * 500 + k) as i64, if side > 0.0 { 31 } else { 37 }) < 0.32 {
                    place_trike(p, dir, i + k);
                }
            });
        }
    }
    for (i, sign) in city.signs.iter().filter(|s| s.shop).enumerate() {
        if hash01(i as i64, 71) < 0.45 {
            let (dir, _) = nearest_road_dir(city, sign.at);
            place_trike(sign.at.add(dir.right().mul(2.4)), dir, i);
        }
    }
}

fn nearest_bank_dir(bank: &[P2], p: P2) -> P2 {
    let mut best = f32::MAX;
    let mut dir = P2::new(1.0, 0.0);
    for w in bank.windows(2) {
        let d = p.dist(nearest_on_segment(p, w[0], w[1]));
        if d < best {
            best = d;
            dir = w[1].sub(w[0]).norm();
        }
    }
    dir
}

fn clear_park_spot(city: &City, approx: P2) -> P2 {
    let river_out = smooth_river_out(&city.bank);
    let mother = city
        .landmarks
        .iter()
        .find(|l| l.kind == "sculpture")
        .map(|l| l.at)
        .unwrap_or(P2::new(0.0, 0.0));
    for step in 0..8 {
        let cand = approx.add(river_out.mul(step as f32 * 5.0));
        if !building_near(city, cand, 3.6) && cand.dist(mother) > 29.0 {
            return cand;
        }
    }
    approx
}

fn dist_to_poly_local(p: P2, line: &[P2]) -> f32 {
    let mut best = f32::MAX;
    for w in line.windows(2) {
        best = best.min(p.dist(nearest_on_segment(p, w[0], w[1])));
    }
    best
}

fn boards(city: &City, pal: &Palette, props: &mut Soup) -> Vec<Board> {
    let mut out = Vec::new();
    let mut hung: Vec<(P2, f32, String, String, P2)> = Vec::new();
    for (i, sign) in city.signs.iter().enumerate() {
        if sign.text.is_empty() && sign.text_ru.is_empty() {
            continue;
        }
        // The wall this board belongs on: the nearest one.
        let mut best = 14.0;
        let mut place: Option<(P2, P2)> = None;
        for b in city.buildings.iter().filter(|b| b.bank == Bank::China) {
            if b.centroid.dist(sign.at) > 140.0 {
                continue;
            }
            let n = b.footprint.len();
            for k in 0..n {
                let (a, c) = (b.footprint[k], b.footprint[(k + 1) % n]);
                let q = nearest_on_segment(sign.at, a, c);
                let d = q.dist(sign.at);
                if d < best && a.dist(c) > 3.0 {
                    best = d;
                    place = Some((q, c.sub(a).norm()));
                }
            }
        }
        let (back, ink) = pal.boards[(sign.palette + i) % pal.boards.len().max(1)];
        let letters = sign.text.chars().count().max(sign.text_ru.chars().count() / 2) as f32;
        let width = (letters * 0.95 + 1.0).clamp(3.2, 9.0);
        let height = if sign.text.is_empty() || sign.text_ru.is_empty() { 0.9 } else { 1.25 };
        let on_wall = place.is_some();
        let (centre, dir, outw) = match place {
            Some((q, dir)) => (q.add(dir.right().mul(0.24)), dir, dir.right()),
            None => {
                // No wall near: a board on two posts by the road.
                let (dir, _) = nearest_road_dir(city, sign.at);
                for end in [-1.0f32, 1.0] {
                    props.boxed(sign.at.add(dir.mul(end * width * 0.45)), 0.0, [0.12, 3.0, 0.12], 0.0, pal.get("lamp_post"));
                }
                (sign.at, dir, dir.right())
            }
        };
        // Two boards never share a stretch of wall. The same shop listed twice is hung once;
        // a neighbour is slid along the wall until it is clear.
        let half = width * 0.5;
        let mut centre = centre;
        let mut twice = false;
        for _ in 0..6 {
            let mut clash: Option<(P2, f32)> = None;
            for (at, other_half, zh, ru, facing) in &hung {
                // Only boards facing the same way can be in each other's way.
                if facing.dot(outw) > 0.9 && centre.dist(*at) < half + other_half + 0.3 {
                    if *zh == sign.text && *ru == sign.text_ru {
                        twice = true;
                    }
                    clash = Some((*at, *other_half));
                    break;
                }
            }
            let Some((at, other_half)) = clash else { break };
            if twice {
                break;
            }
            let side = if centre.sub(at).dot(dir) >= 0.0 { 1.0 } else { -1.0 };
            centre = at.add(dir.mul(side * (half + other_half + 0.35)));
        }
        // Still in someone's way after all that sliding: the wall is full, leave it off.
        let crowded = hung.iter().any(|(at, other_half, _, _, facing)| facing.dot(outw) > 0.9 && centre.dist(*at) < half + other_half);
        if twice || crowded {
            continue;
        }
        hung.push((centre, half, sign.text.clone(), sign.text_ru.clone(), outw));
        let up = if on_wall { 3.55 } else { 3.42 };
        // The board itself, a little proud of the wall. The text goes on a second quad in front.
        let a = centre.sub(dir.mul(width * 0.5));
        let c = centre.add(dir.mul(width * 0.5));
        props.quad(
            [world(a, up - height * 0.5), world(c, up - height * 0.5), world(c, up + height * 0.5), world(a, up + height * 0.5)],
            world_dir(outw),
            back,
        );
        // Facing the board from the street, the wall's direction runs left to right.
        out.push(Board {
            centre: world(centre.add(outw.mul(0.03)), up),
            right: world_dir(dir),
            normal: world_dir(outw),
            width,
            height,
            zh: sign.text.clone(),
            ru: sign.text_ru.clone(),
            back,
            ink,
        });
    }
    out
}

#[cfg(test)]
mod season_tests {
    use super::*;
    use crate::look::{Foliage, Season, SnowCover};

    fn all_colours(scene: &Scene) -> Vec<[f32; 4]> {
        let mut v = Vec::new();
        for s in [&scene.ground, &scene.buildings, &scene.props, &scene.lamp_glow] {
            v.extend_from_slice(&s.col);
        }
        for b in &scene.blocks {
            v.extend_from_slice(&b.solid.col);
        }
        for s in &scene.tree_shapes {
            v.extend_from_slice(&s.col);
        }
        v
    }

    fn tris(scene: &Scene) -> usize {
        scene.ground.triangles() + scene.props.triangles() + scene.buildings.triangles() + scene.blocks.iter().map(|b| b.solid.triangles()).sum::<usize>()
    }

    #[test]
    fn the_seasons_follow_the_calendar() {
        // Days from 17 January.
        let at = |day: f32| Season::at(24.0 * day + 12.0);
        assert_eq!(at(0.0), Season::WINTER);
        let july = at(170.0);
        assert_eq!((july.snow, july.river_open, july.foliage), (SnowCover::None, true, Foliage::Summer));
        assert_eq!(at(110.0).foliage, Foliage::Bare, "7 May: not yet in leaf");
        assert_eq!(at(120.0).foliage, Foliage::Spring, "17 May: the first leaves");
        assert_eq!(at(235.0).foliage, Foliage::LateSummer, "9 September: still in leaf");
        assert_eq!(at(265.0).foliage, Foliage::Autumn, "9 October: turned");
        assert_eq!(at(285.0).foliage, Foliage::Fallen, "29 October: down");
        assert!(at(96.0).thin_ice && !at(96.0).river_open, "23 April: the last thin ice");
        assert!(at(312.0).thin_ice, "25 November: a week after freeze-up");
        assert!(at(330.0).snow == SnowCover::Deep && !at(330.0).river_open && !at(330.0).thin_ice, "mid-December");
        // The town changes its look a handful of times a year, not every day.
        let mut changes = 0;
        let mut last = at(0.0);
        for d in 1..365 {
            let s = at(d as f32);
            if s != last {
                changes += 1;
            }
            last = s;
        }
        assert!((6..=14).contains(&changes), "{changes} changes of look in a year");
    }

    #[test]
    fn the_table_has_every_season_colour() {
        let (_, pal) = crate::load_heihe().unwrap();
        for name in crate::look::SEASON_COLOURS {
            assert!(pal.sources.contains_key(name), "{name} is not in data/heihe/look.json");
            assert!(!pal.sources[name].is_empty(), "{name} names no photograph");
        }
    }

    #[test]
    fn winter_is_the_town_as_drawn_and_summer_has_no_snow() {
        let (city, pal) = crate::load_heihe().unwrap();
        let base = build(&city, &pal);
        let winter = build(&city, &pal.seasonal(&Season::WINTER));
        assert_eq!(tris(&base), tris(&winter), "the winter palette draws the same town");
        assert_eq!(all_colours(&base), all_colours(&winter));

        let near = |c: &[f32; 4], rgb: Rgb| {
            let l = crate::soup::linear(rgb);
            (c[0] - l[0]).abs() + (c[1] - l[1]).abs() + (c[2] - l[2]).abs() < 0.01
        };
        let snow = pal.get("snow");
        let summer = build(&city, &pal.seasonal(&Season { snow: SnowCover::None, river_open: true, thin_ice: false, foliage: Foliage::Summer }));
        let cols = all_colours(&summer);
        assert!(cols.iter().all(|c| c.iter().all(|v| v.is_finite())), "nothing drawn in no colour");
        assert!(!cols.iter().any(|c| near(c, snow)), "no snow lies anywhere in July");
        // What Palette::get gives for a name that is not in the table.
        let missing = pal.get("no such colour");
        assert!(!cols.iter().chain(&all_colours(&winter)).any(|c| near(c, missing)), "something is drawn in a colour the table does not have");
        for (name, what) in [
            ("grass_summer", "the ground is grass"),
            ("river_water_clear", "the river is water"),
            ("foliage_summer", "the trees are in leaf"),
            ("roof_metal_red", "the roofs are roofs"),
            ("asphalt_summer_sun", "the roads are dry asphalt"),
        ] {
            assert!(cols.iter().any(|c| near(c, pal.get(name))), "{what} ({name})");
        }
        assert!(!cols.iter().any(|c| near(c, pal.get("river_ice").mix(snow, 0.35))), "no ice is shoved up on the bank");

        // The last days of April: no snow, the ice still there, thin.
        let thaw = build(&city, &pal.seasonal(&Season { snow: SnowCover::None, river_open: false, thin_ice: true, foliage: Foliage::Bare }));
        let cols = all_colours(&thaw);
        assert!(cols.iter().all(|c| c.iter().all(|v| v.is_finite())));
        assert!(cols.iter().any(|c| near(c, pal.get("river_floes"))), "floes on the river");
        assert!(cols.iter().any(|c| near(c, pal.get("verge_dormant_spring"))), "dead verges");
        assert!(!cols.iter().any(|c| near(c, pal.get("foliage_summer"))), "no leaves");
    }
    /// Two things lying at the same height fight for the pixels: which of them is seen
    /// changes from one to the next, and shimmers as the picture moves.
    #[test]
    fn no_two_things_on_the_ground_lie_at_the_same_height() {
        /// The places looked at are this far apart.
        const STEP: f32 = 0.6;
        /// Closer than this the depth of the picture cannot tell them apart out here.
        const GAP: f32 = 0.00025;
        let (city, pal) = crate::load_heihe().unwrap();
        let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
        for p in city.buildings.iter().filter(|b| b.bank == Bank::China).flat_map(|b| &b.footprint) {
            lo = [lo[0].min(p.x - 10.0), lo[1].min(-p.y - 10.0)];
            hi = [hi[0].max(p.x + 10.0), hi[1].max(-p.y + 10.0)];
        }
        let size = [0, 1].map(|k| ((hi[k] - lo[k]) / STEP) as usize);
        for hour in [13.0, 24.0 * 180.0] {
            let scene = build(&city, &pal.seasonal(&Season::at(hour)));
            let soups = [&scene.ground, &scene.heaps, &scene.props];
            // The two highest at every place: how high, whose, and which triangle.
            let mut top = vec![[(f32::MIN, 0u32, 0u32); 2]; size[0] * size[1]];
            for (whose, soup) in soups.iter().enumerate() {
                for t in soup.idx.chunks_exact(3) {
                    let q = [0, 1, 2].map(|k| soup.pos[t[k] as usize]);
                    let (x, z) = (q.map(|p| (p[0] - lo[0]) / STEP), q.map(|p| (p[2] - lo[1]) / STEP));
                    let area = (x[1] - x[0]) * (z[2] - z[0]) - (x[2] - x[0]) * (z[1] - z[0]);
                    if area.abs() < 1.0e-5 || soup.nor[t[0] as usize][1] < 0.5 || q.iter().all(|p| p[1] > 0.5) {
                        continue;
                    }
                    let span = |v: [f32; 3], n: usize| {
                        let (a, b) = (v.iter().copied().fold(f32::MAX, f32::min), v.iter().copied().fold(f32::MIN, f32::max));
                        a.max(0.0).ceil() as usize..((b + 1.0).max(0.0).floor() as usize).min(n)
                    };
                    for j in span(z, size[1]) {
                        for i in span(x, size[0]) {
                            let (px, pz) = (i as f32 - x[0], j as f32 - z[0]);
                            let u = (px * (z[2] - z[0]) - (x[2] - x[0]) * pz) / area;
                            let v = ((x[1] - x[0]) * pz - px * (z[1] - z[0])) / area;
                            if u < 0.0 || v < 0.0 || u + v > 1.0 {
                                continue;
                            }
                            let up = q[0][1] + u * (q[1][1] - q[0][1]) + v * (q[2][1] - q[0][1]);
                            let best = &mut top[j * size[0] + i];
                            if up > best[0].0 {
                                best[1] = best[0];
                                best[0] = (up, whose as u32, t[0]);
                            } else if up > best[1].0 {
                                best[1] = (up, whose as u32, t[0]);
                            }
                        }
                    }
                }
            }
            let mut fights: Vec<(P2, String)> = Vec::new();
            for (k, [a, b]) in top.iter().enumerate().filter(|(_, [a, b])| b.0 > f32::MIN && a.0 - b.0 < GAP) {
                let look = |s: &(f32, u32, u32)| (soups[s.1 as usize].col[s.2 as usize], soups[s.1 as usize].uv[s.2 as usize]);
                let ((c, m), (d, n)) = (look(a), look(b));
                // It does not matter which of two pieces of the same thing is seen.
                let same = (0..3).all(|i| (c[i] - d[i]).abs() < 0.012) && (0..2).all(|i| (m[i] - n[i]).abs() < 0.06);
                if !same {
                    let at = P2::new((k % size[0]) as f32 * STEP + lo[0], -((k / size[0]) as f32 * STEP + lo[1]));
                    fights.push((at, format!("{a:?} {c:?} {m:?} and {b:?} {d:?} {n:?}")));
                }
            }
            println!("{} of {} places where two fight", fights.len(), top.len());
            let step = (fights.len() / 12).max(1);
            // Left are the insides of sharp bends, where a strip folds over itself, and the
            // edges where a slope runs into something flat.
            assert!(fights.len() < 300, "hour {hour}: {} places, such as {:#?}", fights.len(), fights.iter().step_by(step).collect::<Vec<_>>());
        }
    }
}
