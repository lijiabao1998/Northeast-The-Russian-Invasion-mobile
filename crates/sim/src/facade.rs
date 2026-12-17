//! Buildings, drawn from their footprints. Each kind in `look::Kind` is one
//! of the kinds of building the photographs of Heihe show.
//!
//! The camera never turns, so of every building only the walls that face it (east and
//! south) are ever seen. Those have a face standing `SKIN` out of the outline with real
//! openings in it: the glass lies back in them between sills and jambs, and shop
//! fronts, balconies, pipes, cables and air conditioners hang on it. The other walls
//! are one plain piece each, there for the shadow they throw.
//!
//! Where a room you can go into stands behind a wall, its door and its windows are
//! drawn where crate::shot lets you look and shoot through them.

pub mod breach;
mod parts;
mod roofs;
mod shops;
mod storeys;

use crate::city::Building;
use crate::geom::{hash01, P2};
use crate::interior::{Interior, InteriorKind};
use crate::look::{Dress, Kind, Palette, Rgb};
use crate::soup::{world, world_dir, Soup};
use crate::surface::{Surface, Window};

pub use parts::seen;
pub use shops::{ink, notice, BLANK, DOWN, HOUSE, HOUSES, NOTICE, NOTICES, TRADES};
use parts::Hole;
pub(crate) use parts::Wall;

/// How far the face of a wall that is seen stands out of the building's outline.
pub const SKIN: f32 = 0.12;
/// Where the glass lies, from the outline.
const PANE: f32 = 0.02;
/// How far things may hang into the street at the height of a man.
const LOW: f32 = 0.34;
/// The grey plinth a block of flats stands on: how high it is, and how far out its face.
const PLINTH: (f32, f32) = (0.46, SKIN + 0.03);
/// How far down the walls go: into the ground, whatever is laid before them.
const FOOT: f32 = -0.08;

const GROUND_SHOP: f32 = 3.9;
const BAY: f32 = 3.3;

/// What one building turns into.
#[derive(Default)]
pub struct Built {
    /// All of it: walls, windows, what hangs on them, roof.
    pub solid: Soup,
    /// Its walls, windows and roof in the fewest pieces: what is drawn, see-through,
    /// in its place while it hides you.
    pub ghost: Soup,
    /// The corner crown's triangles in the world, exactly as drawn (they are in `solid`
    /// too). It stands above the roof, so the cut-away tests sight lines against them.
    pub crown: Vec<[[f32; 3]; 3]>,
    /// Balconies and bay windows: where its face is further out than SKIN.
    pub bulges: Vec<Bulge>,
    /// Where one comes out of it at the level of the street, and which way: its stairs,
    /// and the rooms one can go into.
    pub doors: Vec<(P2, P2)>,
    /// The walls with shops in them, from corner to corner, what is before them to the
    /// right.
    pub shops: Vec<(P2, P2)>,
}

/// Part of a wall that stands out of it.
#[derive(Clone, Copy, Debug)]
pub struct Bulge {
    /// The wall: the edge of the outline from this corner.
    pub wall: u32,
    /// Along it, from its first corner, and up it, metres.
    pub along: (f32, f32),
    pub up: (f32, f32),
    /// How far out of the outline its face is.
    pub out: f32,
}

/// How far out of the outline the face of a building is between two places on one of its
/// walls: the skin of the wall, or the balcony that stands before it there.
pub fn proud(ring: &[P2], bulges: &[Bulge], from: P2, to: P2, up: (f32, f32)) -> f32 {
    let mut out = SKIN;
    for b in bulges {
        let i = b.wall as usize;
        if i >= ring.len() || b.up.0 >= up.1 || b.up.1 <= up.0 {
            continue;
        }
        let (a, c) = (ring[i], ring[(i + 1) % ring.len()]);
        let dir = c.sub(a).norm();
        let (p, q) = (from.sub(a), to.sub(a));
        if p.dot(dir.right()).abs() > 0.8 || q.dot(dir.right()).abs() > 0.8 {
            continue;
        }
        let (s, t) = (p.dot(dir), q.dot(dir));
        if s.min(t) < b.along.1 && s.max(t) > b.along.0 {
            out = out.max(b.out);
        }
    }
    out
}

/// What the facade has to know of the rooms behind it and the boards on it.
#[derive(Clone, Debug, Default)]
pub struct Known {
    pub fronts: Vec<Front>,
    /// Boards with a name from the map: (wall, from, to), metres along it.
    pub boards: Vec<(usize, f32, f32)>,
}

/// The street side of a room you can go into, on the wall it faces the street with.
/// Everything is in metres along that wall from its first corner.
#[derive(Clone, Debug)]
pub struct Front {
    pub wall: usize,
    pub from: f32,
    pub to: f32,
    pub door: (f32, f32),
    pub windows: Vec<(f32, f32)>,
    /// A shop or somewhere people live.
    pub shop: bool,
    /// How far inside the outline its door hangs.
    pub inset: f32,
    /// Only a back door: the wall round it is whatever it was.
    pub back: bool,
    pub id: i64,
}

impl Front {
    /// The fronts of `room` on the outline `ring` of its building: its street side, and
    /// the back door if it has one.
    pub fn of(ring: &[P2], room: &Interior) -> Vec<Front> {
        let shop = !matches!(room.kind, InteriorKind::PlayerHome | InteriorKind::NeighbourHome | InteriorKind::Residential | InteriorKind::BasementShelter);
        let place = |at: P2, outward: P2| -> Option<(usize, f32, f32, f32)> {
            let mut best: Option<(f32, usize, f32, f32, f32)> = None;
            for i in 0..ring.len() {
                let (a, c) = (ring[i], ring[(i + 1) % ring.len()]);
                let len = a.dist(c);
                if len < 0.3 {
                    continue;
                }
                let dir = c.sub(a).norm();
                if dir.right().dot(outward) < 0.95 {
                    continue;
                }
                let s = at.sub(a).dot(dir);
                // Out of the outline is positive.
                let off = at.sub(a).dot(dir.right());
                if s < -0.2 || s > len + 0.2 || !(-1.3..=0.3).contains(&off) {
                    continue;
                }
                if best.is_none_or(|b| off.abs() < b.0) {
                    best = Some((off.abs(), i, s, dir.dot(room.u).signum(), off));
                }
            }
            best.map(|(_, i, s, way, off)| (i, s, way, -off))
        };
        let mut out = Vec::new();
        if let Some((wall, s, way, inset)) = place(room.origin, room.v.mul(-1.0)) {
            let len = ring[wall].dist(ring[(wall + 1) % ring.len()]);
            let span = |a: f32, b: f32| (s + (way * a).min(way * b), s + (way * a).max(way * b));
            let half = room.front_door.width * 0.5;
            let mut windows: Vec<(f32, f32)> = room.windows.iter().map(|w| span(w.u_a, w.u_b)).filter(|w| w.0 > 0.1 && w.1 < len - 0.1).collect();
            windows.sort_by(|a, b| a.0.total_cmp(&b.0));
            let (from, to) = span(-room.half_w, room.half_w);
            out.push(Front {
                wall,
                from: from.max(0.0),
                to: to.min(len),
                door: span(room.front_door.u_center - half, room.front_door.u_center + half),
                windows,
                shop,
                inset: inset.max(0.0),
                back: false,
                id: room.id as i64,
            });
        }
        if let Some(d) = &room.back_door {
            if let Some((wall, s, _, inset)) = place(room.to_world(d.u_center, room.depth), room.v) {
                let half = d.width * 0.5;
                out.push(Front { wall, from: s - half - 0.3, to: s + half + 0.3, door: (s - half, s + half), windows: Vec::new(), shop: false, inset: inset.max(0.0), back: true, id: room.id as i64 });
            }
        }
        out
    }
}

/// Width and height of a crown's drum, by kind; None for kinds that carry no crown.
pub fn crown_drum(kind: Kind) -> Option<(f32, f32)> {
    match kind {
        Kind::CentralBaroque => Some((2.3 * 1.7, 1.6)),
        Kind::CentralSalmon => Some((2.3 * 1.6, 2.4)),
        _ => None,
    }
}

/// How one building is put together.
pub(crate) struct Style<'a> {
    b: &'a Building,
    kind: Kind,
    pal: &'a Palette,
    /// What its walls are made of.
    of: Surface,
    wall: Rgb,
    trim: Rgb,
    band: Rgb,
    /// How dirty they have got.
    grime: f32,
    /// How high the shops' floor is; 0 without shops.
    ground: f32,
    floor_h: f32,
    floors: usize,
    top: f32,
    parapet: f32,
    /// The length of its longest wall.
    longest: f32,
    /// The corners of its walls, where it has a pitched roof on them.
    pitched: Option<[P2; 4]>,
    /// Whether there is snow: the cotton curtains are up then.
    winter: bool,
}

impl<'a> Style<'a> {
    fn new(b: &'a Building, dress: Dress, pal: &'a Palette) -> Style<'a> {
        let top = b.height;
        let ground = if dress.shops { GROUND_SHOP.min(top) } else { 0.0 };
        let floors = (((top - ground) / b.floor_h).round() as i32).max(if ground > 0.0 { 0 } else { 1 }) as usize;
        let (of, wall, trim, band) = match dress.kind {
            Kind::CentralSalmon => (Surface::Plaster, "central_salmon", "central_pilaster", "central_cream"),
            Kind::CentralBaroque => (Surface::Plaster, "baroque_red", "baroque_white", "baroque_white"),
            Kind::CentralClassical => (Surface::Stone, "classical_grey", "baroque_white", "tile_white"),
            Kind::YellowCrimson => (Surface::Plaster, "resi_yellow", "resi_cream", "resi_crimson"),
            Kind::TanTile => (Surface::Tile, "tile_tan", "tile_cream", "tile_cream"),
            Kind::SalmonYellow => (Surface::Plaster, "salmon_block", "tile_cream", "bay_yellow"),
            Kind::LowBrick => (Surface::Tile, "tile_white", "tile_white", "brick_red"),
            Kind::FarBank if hash01(b.id, 3) < 0.55 => (Surface::Brick, "far_bank_brick", "far_bank_white", "far_bank_brick"),
            Kind::FarBank => (Surface::Plaster, "far_bank_white", "far_bank_white", "far_bank_white"),
        };
        let ring = &b.footprint;
        let longest = (0..ring.len()).map(|i| ring[i].dist(ring[(i + 1) % ring.len()])).fold(0.0, f32::max);
        let pitched = roofs::pitched(b, dress.kind).then(|| roofs::four(ring)).flatten();
        // No two blocks were painted from the same tin, or in the same year.
        let aged = |c: Rgb, k: u32| c.mix(pal.get("parapet"), 0.16 * hash01(b.id, k)).mix(pal.get("asphalt"), 0.07 * hash01(b.id, k + 1));
        Style {
            b,
            kind: dress.kind,
            pal,
            of,
            wall: aged(pal.get(wall), 8100),
            trim: aged(pal.get(trim), 8110),
            band: aged(pal.get(band), 8120),
            grime: 0.18 + 0.55 * hash01(b.id, 8130),
            ground,
            floor_h: if floors > 0 { (top - ground) / floors as f32 } else { b.floor_h },
            floors,
            top,
            parapet: if dress.kind == Kind::FarBank || pitched.is_some() { 0.0 } else { crate::cutaway::PARAPET },
            longest,
            pitched,
            winter: !pal.get("snow").is_none(),
        }
    }

    fn h(&self, salt: u32) -> f32 {
        hash01(self.b.id, salt)
    }

    /// What its walls are drawn with.
    fn skin(&self, soup: &mut Soup) {
        soup.pen(self.of, 0.0, self.grime);
    }

    /// Of the kinds that stand on Central Street.
    fn central(&self) -> bool {
        matches!(self.kind, Kind::CentralSalmon | Kind::CentralBaroque | Kind::CentralClassical)
    }

    /// Blocks of flats.
    fn flats(&self) -> bool {
        matches!(self.kind, Kind::YellowCrimson | Kind::TanTile | Kind::SalmonYellow)
    }
}

/// Bays along a wall of this length: (count, first centre, spacing).
fn bays(len: f32) -> (usize, f32, f32) {
    let usable = len - 1.2;
    if usable < BAY * 0.8 {
        return (0, 0.0, 0.0);
    }
    let n = (usable / BAY).floor().max(1.0) as usize;
    let step = usable / n as f32;
    (n, 0.6 + step * 0.5, step)
}

pub fn build(b: &Building, dress: Dress, pal: &Palette, known: &Known) -> Built {
    let mut out = Built::default();
    let st = Style::new(b, dress, pal);
    let ring = &b.footprint;
    let n = ring.len();
    let (top, parapet) = (st.top, st.parapet);

    for i in 0..n {
        let (a, c) = (ring[i], ring[(i + 1) % n]);
        let len = a.dist(c);
        if len < 0.3 {
            continue;
        }
        let dir = c.sub(a).norm();
        let outw = dir.right();
        let face = [world(a, 0.0), world(c, 0.0), world(c, top + parapet), world(a, top + parapet)];
        out.ghost.quad(face, world_dir(outw), st.wall);
        st.skin(&mut out.solid);
        if !seen(outw) || dress.kind == Kind::FarBank {
            out.solid.quad(face, world_dir(outw), st.wall);
            if dress.kind == Kind::FarBank && seen(outw) {
                storeys::far(&mut Wall { a, c, dir, out: outw, len, soup: &mut out.solid }, &st, i);
            }
            continue;
        }

        let fronts: Vec<&Front> = known.fronts.iter().filter(|f| f.wall == i).collect();
        let boards: Vec<(f32, f32)> = known.boards.iter().filter(|w| w.0 == i).map(|w| (w.1, w.2)).collect();
        out.doors.extend(fronts.iter().map(|f| (a.add(dir.mul((f.door.0 + f.door.1) * 0.5)), outw)));
        let mut w = Wall { a, c, dir, out: outw, len, soup: &mut out.solid };
        // The outline itself, behind the face: only doorways go through it.
        let mut doors: Vec<Hole> = fronts.iter().map(|f| Hole { s0: f.door.0, s1: f.door.1, h0: 0.0, h1: shops::DOOR_HEAD }).collect();
        Hole::tidy(&mut doors, 0.0, len);
        w.pierced((0.0, len), (0.0, top + parapet), &doors, 0.0, st.wall);

        // Where two faces that are seen meet, they go on to the corner between them.
        let neighbour = |j: usize, far: bool| -> Option<f32> {
            let (p, q) = (ring[j], ring[(j + 1) % n]);
            let other = q.sub(p).norm();
            if p.dist(q) < 0.3 || !seen(other.right()) {
                return None;
            }
            let (before, after) = if far { (dir, other) } else { (other, dir) };
            let turn = before.cross(after).atan2(before.dot(after));
            (turn > 0.01).then(|| (SKIN * (turn * 0.5).tan()).min(0.4))
        };
        let (near, far) = (neighbour((i + n - 1) % n, false), neighbour((i + 1) % n, true));
        let (s0, s1) = (-near.unwrap_or(0.0), len + far.unwrap_or(0.0));
        for (s, joined, forward) in [(0.0, near.is_some(), false), (len, far.is_some(), true)] {
            let d = if forward { dir } else { dir.mul(-1.0) };
            if !joined && seen(d) {
                st.skin(w.soup);
                w.side(s, (0.0, top + parapet), (0.0, SKIN), forward, st.wall);
            }
        }
        let span = (s0, s1);
        if st.ground > 0.0 {
            shops::along(&mut w, &st, i, span, &fronts, &boards);
            out.shops.push((a, c));
        }
        storeys::up(&mut w, &st, i, span, &fronts, &boards, &mut out.bulges, &mut out.doors, &mut out.ghost);
    }
    // Down to the ground, which lies a little lower than the floors.
    for soup in [&mut out.solid, &mut out.ghost] {
        for p in soup.pos.iter_mut().filter(|p| p[1] == 0.0) {
            p[1] = FOOT;
        }
    }

    roofs::over(&mut out, &st, ring);

    // A crown on one corner: the red cone of the salmon blocks, the green dome of the red ones.
    // The drum is turned with the wall and the facets of the cone face the walls, so neither
    // stands out past the facade more than an eave does.
    let place = crown_drum(dress.kind).filter(|_| dress.crown).and_then(|(w, h)| crown_at(ring, w * 0.5).map(|at| (at, w, h)));
    if let Some(((centre, yaw), w, h)) = place {
        let drum = 2.3;
        let mut c = Soup::default();
        c.pen(Surface::Plaster, 0.0, 0.4);
        match dress.kind {
            Kind::CentralBaroque => {
                c.boxed(centre, top, [w, h, w], yaw, st.trim);
                c.pen(Surface::Steel, 0.35, 0.5);
                c.cone_turned(centre, top + h, drum * 1.05, 2.6, 12, yaw + std::f32::consts::PI / 12.0, pal.get("dome_green"));
                c.cone_turned(centre, top + h + 2.0, 0.25, 1.6, 6, yaw + std::f32::consts::PI / 6.0, pal.get("dome_green"));
            }
            _ => {
                c.boxed(centre, top, [w, h, w], yaw, st.band);
                c.pen(Surface::Steel, 0.35, 0.5);
                c.cone_turned(centre, top + h, drum * 1.05, 5.2, 8, yaw + std::f32::consts::PI / 8.0, pal.get("spire_red"));
            }
        }
        out.crown = c.triangle_list();
        out.solid.append(&c);
        out.ghost.append(&c);
    }
    out
}

/// Where a corner crown's drum stands and how it is turned: on the corner
/// `crown_corner` picks, turned with the wall that arrives there, and moved in along
/// the corner's bisector from 2.6 m until all four corners of a drum `half` metres
/// from centre to side are inside the outline. None when nothing within 6 m fits.
pub fn crown_at(ring: &[P2], half: f32) -> Option<(P2, f32)> {
    let (corner, inward, along) = crown_corner(ring)?;
    let yaw = along.y.atan2(along.x);
    let (ax, ay) = (P2::new(yaw.cos(), yaw.sin()), P2::new(-yaw.sin(), yaw.cos()));
    let mut d = 2.6;
    while d <= 6.0 {
        let c = corner.add(inward.mul(d));
        let fits = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
            .iter()
            .all(|&(u, v)| crate::geom::point_in_ring(c.add(ax.mul(u * half)).add(ay.mul(v * half)), ring));
        if fits {
            return Some((c, yaw));
        }
        d += 0.05;
    }
    None
}

/// The corner a tower goes on: a real convex corner (turning at least 45
/// degrees) with long walls either side, the way into the building from it, and
/// the direction of the wall that arrives at it. None when the outline has no such corner.
pub fn crown_corner(ring: &[P2]) -> Option<(P2, P2, P2)> {
    let n = ring.len();
    if n < 3 {
        return None;
    }
    let mut best: Option<(f32, P2, P2, P2)> = None;
    for i in 0..n {
        let (prev, here, next) = (ring[(i + n - 1) % n], ring[i], ring[(i + 1) % n]);
        let (din, dout) = (here.sub(prev).norm(), next.sub(here).norm());
        // Counter-clockwise ring: a left turn is a convex corner.
        let turn = din.cross(dout).atan2(din.dot(dout)).to_degrees();
        if turn < 45.0 {
            continue;
        }
        let score = here.dist(prev).min(here.dist(next)).min(20.0);
        // The building is on the left of each wall; halfway between the two is inward.
        let inward = din.right().mul(-1.0).add(dout.right().mul(-1.0)).norm();
        // The tower stands 2.6 m in from the corner; on a narrow wing that can be outside.
        if !crate::geom::point_in_ring(here.add(inward.mul(2.6)), ring) {
            continue;
        }
        if best.map_or(true, |(s, _, _, _)| score > s) {
            best = Some((score, here, inward, din));
        }
    }
    best.map(|(_, c, d, w)| (c, d, w))
}
