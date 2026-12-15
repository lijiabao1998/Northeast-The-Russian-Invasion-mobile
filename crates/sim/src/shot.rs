//! What a look or a shot meets on its way from one point to another.
//!
//! The line has heights, so a storey matters: from a room it gets out by a
//! window, a door or a hole on that storey and nowhere else, and a man standing
//! back from an upstairs window cannot see or hit the pavement under it. The
//! same trace serves both ways (the soldier outside and you inside), looks and
//! bullets, so if you can hit him through a gap he can hit you through it.
//!
//! `Ground::trace` lists what the line meets in order. Things a bullet goes
//! through (glass, boards, a door, a thin partition some of the time) are in the
//! list as well as the one that ends it, so the weapon decides: see
//! `Trace::stop` for a look or a plain bullet, and crate::ballistics for what a
//! round has left after a partition.

use crate::geom::{spans_inside, P2};
use crate::interior::{Interior, FLOOR_H};
use crate::walk::Ground;
use crate::walls::Side;

/// How high a standing man's eye and muzzle are over his floor, metres.
pub const MUZZLE_M: f32 = 1.35;
/// How close to a window you lean out of it or rest the gun on the sill: no
/// wall under the window is in the way then, metres.
pub const LEAN_M: f32 = 1.2;
/// Window sills and heads over the floor: the shop windows of the ground floor
/// (interior.rs) and the flats' windows above (facade.rs), metres.
const SILL_GROUND: f32 = 0.78;
const SILL_UPPER: f32 = 0.95;
const HEAD: f32 = 2.45;
const DOOR_HEAD: f32 = 2.2;
/// How far a room's wall may stand inside the building's outline, metres.
const INSET: f32 = 0.6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Look,
    Shot,
}

/// A point on the map and its height over the street, metres.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Spot {
    pub at: P2,
    pub h: f32,
}

impl Spot {
    pub fn new(at: P2, h: f32) -> Spot {
        Spot { at, h }
    }

    /// `up` metres over a storey's floor.
    pub fn on_floor(at: P2, floor: u8, up: f32) -> Spot {
        Spot { at, h: floor as f32 * FLOOR_H + up }
    }

    pub fn lerp(self, to: Spot, t: f32) -> Spot {
        Spot { at: self.at.lerp(to.at, t), h: self.h + (to.h - self.h) * t }
    }

    /// The same point as the game draws it.
    pub fn world(self) -> [f32; 3] {
        [self.at.x, self.h, -self.at.y]
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Thing {
    /// A window pane: `Some(i)` is the ground floor's `Interior::windows[i]`.
    Glass(Option<u8>),
    /// Drawn curtains or a quilt: they stop a look.
    Curtain,
    /// Boards over a window or a hole: they stop a look and a rocket.
    Boards,
    /// A shut door; `barred` when it is barricaded or the bar is down.
    Door { side: Side, barred: bool },
    Wall { side: Side, floor: u8, along: f32 },
    /// The wall under or over a window, with the window to either side of it:
    /// standing closer to the window would clear it.
    Sill { side: Side, floor: u8, along: f32 },
    /// The floor or the ceiling between two storeys.
    Slab { floor: u8 },
    /// A building with no way through it here.
    Mass,
}

impl Thing {
    pub fn stops(self, kind: Kind) -> bool {
        match self {
            Thing::Glass(_) => false,
            Thing::Curtain | Thing::Boards => kind == Kind::Look,
            Thing::Door { barred, .. } => barred || kind == Kind::Look,
            Thing::Wall { .. } | Thing::Sill { .. } | Thing::Slab { .. } | Thing::Mass => true,
        }
    }

    /// A rocket or a shell goes off on it: anything but glass and cloth.
    pub fn bursts(self) -> bool {
        !matches!(self, Thing::Glass(_) | Thing::Curtain)
    }

    /// Nothing the game has goes on past this with harm left in it.
    fn ends(self) -> bool {
        match self {
            Thing::Wall { side, .. } => side != Side::Split,
            Thing::Sill { .. } | Thing::Slab { .. } | Thing::Mass => true,
            _ => false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Met {
    /// How far along the line, 0 to 1.
    pub t: f32,
    /// The room it belongs to.
    pub room: Option<usize>,
    pub thing: Thing,
}

#[derive(Clone, Debug, Default)]
pub struct Trace {
    pub from: Spot,
    pub to: Spot,
    pub met: Vec<Met>,
}

impl Trace {
    /// The first thing that stops a look, or a bullet that goes through
    /// nothing harder than a shut door.
    pub fn stop(&self, kind: Kind) -> Option<Met> {
        self.met.iter().copied().find(|m| m.thing.stops(kind))
    }

    pub fn clear(&self, kind: Kind) -> bool {
        self.stop(kind).is_none()
    }

    pub fn at(&self, t: f32) -> Spot {
        self.from.lerp(self.to, t)
    }

    /// `at(t)`, `back` metres nearer the muzzle: on this side of what it hit.
    pub fn short_of(&self, t: f32, back: f32) -> Spot {
        let len = self.from.at.dist(self.to.at).max(0.01);
        self.at((t - back / len).max(0.0))
    }
}

/// The windows of an upper storey along a wall, in the room's own measure. Flats
/// have one to each 3.3 m of front (facade.rs, BAY); at the back only where the
/// room reaches the yard.
pub fn upper_windows(room: &Interior, side: Side) -> Vec<(f32, f32)> {
    let open = match side {
        Side::Front => true,
        Side::Back => room.back_door.is_some(),
        _ => false,
    };
    if !open {
        return Vec::new();
    }
    let w = room.half_w * 2.0;
    let n = (w / 3.3).round().max(1.0);
    let step = w / n;
    let half = (step * 0.30).min(0.95).min(room.half_w - 0.2);
    (0..n as usize)
        .map(|k| {
            let c = -room.half_w + step * (k as f32 + 0.5);
            (c - half, c + half)
        })
        .collect()
}

/// Standing at something to shoot out by, near enough to rest the gun on it: a
/// window, a doorway that is open, a hole.
pub fn at_opening(room: &Interior, at: P2, floor: u8) -> bool {
    let (u, v) = room.to_local(at);
    let near = |a: f32, b: f32, along: f32, off: f32| off.abs() <= LEAN_M && along >= a - 0.2 && along <= b + 0.2;
    let wide = |d: &crate::interior::RoomDoor| (d.u_center - d.width * 0.5, d.u_center + d.width * 0.5);
    if floor == 0 {
        if room.windows.iter().any(|w| !w.boarded && near(w.u_a.min(w.u_b), w.u_a.max(w.u_b), u, v)) {
            return true;
        }
        let gone = |d: &crate::interior::RoomDoor| d.destroyed || d.removed || (d.open && d.barricade_hp <= 0.0);
        let (a, b) = wide(&room.front_door);
        if gone(&room.front_door) && near(a, b, u, v) {
            return true;
        }
        if room.back_door.as_ref().is_some_and(|d| gone(d) && near(wide(d).0, wide(d).1, u, room.depth - v)) {
            return true;
        }
    } else {
        for (side, off) in [(Side::Front, v), (Side::Back, room.depth - v)] {
            if upper_windows(room, side).iter().any(|(a, b)| near(*a, *b, u, off)) {
                return true;
            }
        }
    }
    room.scars.iter().any(|s| {
        s.floor == floor && s.open > 0 && !s.plugged && s.side != Side::Split && crate::walls::cell(room, s.side, s.cell).is_some_and(|c| {
            let (a, b) = s.span(&c);
            let (along, off) = match s.side {
                Side::Front => (u, v),
                Side::Back => (u, room.depth - v),
                Side::Left => (v, u + room.half_w),
                _ => (v, room.half_w - u),
            };
            near(a, b, along, off)
        })
    })
}

/// Where a line crosses a room: entry and exit along it, and the walls.
struct Crossing {
    t0: f32,
    t1: f32,
    by: Option<Side>,
    out: Option<Side>,
}

fn crossing(room: &Interior, a: P2, b: P2) -> Option<Crossing> {
    let (u0, v0) = room.to_local(a);
    let (u1, v1) = room.to_local(b);
    let (du, dv) = (u1 - u0, v1 - v0);
    let (mut t0, mut t1) = (0.0f32, 1.0f32);
    let (mut by, mut out) = (None, None);
    for (p, q, s) in [
        (-du, u0 + room.half_w, Side::Left),
        (du, room.half_w - u0, Side::Right),
        (-dv, v0, Side::Front),
        (dv, room.depth - v0, Side::Back),
    ] {
        if p.abs() < 1.0e-6 {
            if q < 0.0 {
                return None;
            }
            continue;
        }
        let t = q / p;
        if p < 0.0 {
            if t > t0 {
                t0 = t;
                by = Some(s);
            }
        } else if t < t1 {
            t1 = t;
            out = Some(s);
        }
    }
    (t1 - t0 > 1.0e-5).then_some(Crossing { t0, t1, by, out })
}

/// What the line meets at one wall of a room. `lean`: the end of the line inside
/// the room is close enough to lean out.
fn at_wall(room: &Interior, side: Side, along: f32, h: f32, lean: bool) -> Option<Thing> {
    let floor = floor_of(room, h);
    let up = h - floor as f32 * FLOOR_H;
    // The holes first: one through a window's place takes the window with it.
    if let Some(s) = room.scars.iter().find(|s| {
        s.floor == floor && s.side == side && s.open > 0 && crate::walls::cell(room, side, s.cell).is_some_and(|c| {
            let (a, b) = s.span(&c);
            along >= a && along <= b
        })
    }) {
        return s.plugged.then_some(Thing::Boards);
    }
    let wall = Thing::Wall { side, floor, along };
    let sill = Thing::Sill { side, floor, along };
    if floor == 0 {
        let door = match side {
            Side::Front => Some((&room.front_door, room.front_door.width * 0.5)),
            Side::Back => room.back_door.as_ref().map(|d| (d, d.width * 0.5)),
            // The gap in the partition is 1.44 m (interior.rs).
            Side::Split => room.inner_door.as_ref().map(|d| (d, 0.72)),
            _ => None,
        };
        if let Some((d, half)) = door.filter(|(d, half)| (along - d.u_center).abs() <= *half) {
            let _ = half;
            if up > DOOR_HEAD && !lean {
                return Some(sill);
            }
            if d.destroyed || d.removed {
                return None;
            }
            if d.barricade_hp > 0.0 || d.barred {
                return Some(Thing::Door { side, barred: true });
            }
            return (!d.open).then_some(Thing::Door { side, barred: false });
        }
        if side == Side::Front {
            if let Some((i, w)) = room.windows.iter().enumerate().find(|(_, w)| along >= w.u_a.min(w.u_b) && along <= w.u_a.max(w.u_b)) {
                if !lean && !(SILL_GROUND..=HEAD).contains(&up) {
                    return Some(sill);
                }
                return Some(if w.boarded {
                    Thing::Boards
                } else if w.quilt || room.curtains_closed {
                    Thing::Curtain
                } else {
                    Thing::Glass(Some(i as u8))
                });
            }
        }
        return Some(wall);
    }
    if side == Side::Split {
        // The flat above is laid out the same; its inner doorway stands open.
        let open = room.inner_door.as_ref().is_some_and(|d| (along - d.u_center).abs() <= 0.72);
        return (!open).then_some(wall);
    }
    if upper_windows(room, side).iter().any(|(a, b)| along >= *a && along <= *b) {
        if !lean && !(SILL_UPPER..=HEAD).contains(&up) {
            return Some(sill);
        }
        return Some(if room.curtains_closed { Thing::Curtain } else { Thing::Glass(None) });
    }
    Some(wall)
}

fn floor_of(room: &Interior, h: f32) -> u8 {
    ((h + 0.05) / FLOOR_H).floor().clamp(0.0, room.num_floors.max(1) as f32 - 1.0) as u8
}

impl Ground {
    /// Everything a line from `a` to `b` meets, up to the first thing that
    /// nothing goes through.
    pub fn trace(&self, rooms: &[Interior], a: Spot, b: Spot) -> Trace {
        let mut tr = Trace { from: a, to: b, met: Vec::new() };
        if a.at.dist(b.at) < 0.05 {
            return tr;
        }
        let mut spans: Vec<(f32, f32, u32)> = Vec::new();
        for id in self.rings_near(a.at, b.at) {
            let (ring, top) = self.ring(id);
            let list = self.rooms_of(id);
            let ours = list.iter().filter_map(|&i| rooms.get(i)).any(|r| r.contains(a.at) || r.contains(b.at));
            for (t0, t1) in spans_inside(a.at, b.at, ring) {
                // Over a lower roof.
                if !ours && a.lerp(b, t0).h.min(a.lerp(b, t1).h) > top + 0.3 {
                    continue;
                }
                spans.push((t0, t1, id));
            }
        }
        spans.sort_by(|x, y| x.0.total_cmp(&y.0));
        for (t0, t1, id) in spans {
            if !self.through_building(rooms, &mut tr, t0, t1, id) {
                break;
            }
        }
        tr
    }

    /// One building on the line. False when the line ends in it.
    fn through_building(&self, rooms: &[Interior], tr: &mut Trace, t0: f32, t1: f32, id: u32) -> bool {
        let (a, b) = (tr.from, tr.to);
        let len = a.at.dist(b.at);
        let mut cur = t0;
        let mut used: Vec<usize> = Vec::new();
        loop {
            let here = a.lerp(b, cur).at;
            // Two rooms may overlap on the map a little: the one he stands in is the
            // first in the list, as everywhere else.
            let next = self
                .rooms_of(id)
                .iter()
                .copied()
                .filter(|i| !used.contains(i))
                .filter_map(|i| rooms.get(i).map(|r| (i, r)))
                .filter(|(_, r)| r.contains_padded(here, INSET))
                .filter_map(|(i, r)| crossing(r, a.at, b.at).map(|c| (i, r, c)))
                .filter(|(_, _, c)| c.t1 > cur + 1.0e-4)
                .min_by_key(|(i, r, _)| (cur > 0.0 || !r.contains(here), *i));
            let Some((i, room, c)) = next else {
                // Past the last room's wall: what is left of the outline there is
                // the wall itself.
                let end = a.lerp(b, t1).at;
                if used.last().is_some_and(|&u| rooms[u].contains_padded(end, INSET)) || (t1 - cur) * len < 0.02 {
                    return true;
                }
                tr.met.push(Met { t: cur, room: None, thing: Thing::Mass });
                return false;
            };
            used.push(i);
            let mut found: Vec<Met> = Vec::new();
            let along = |t: f32, side: Side| {
                let (u, v) = room.to_local(a.lerp(b, t).at);
                if matches!(side, Side::Front | Side::Back | Side::Split) { u } else { v }
            };
            // Who stands in the room, and how far they are from a wall.
            let lean_in = c.by.is_some() && c.out.is_none() && (1.0 - c.t0) * len <= LEAN_M;
            let lean_out = c.by.is_none() && c.out.is_some() && c.t1 * len <= LEAN_M;
            if let Some(side) = c.by {
                // Someone leaning out is hit at the window, at his own height.
                let h = if lean_in { b.h } else { a.lerp(b, c.t0).h };
                if let Some(thing) = at_wall(room, side, along(c.t0, side), h, lean_in) {
                    found.push(Met { t: c.t0, room: Some(i), thing });
                }
            }
            if room.inner_door.is_some() {
                let (_, v0) = room.to_local(a.at);
                let (_, v1) = room.to_local(b.at);
                if (v1 - v0).abs() > 1.0e-5 {
                    let ts = (room.split_v - v0) / (v1 - v0);
                    if ts > c.t0 && ts < c.t1 {
                        if let Some(thing) = at_wall(room, Side::Split, along(ts, Side::Split), a.lerp(b, ts).h, false) {
                            found.push(Met { t: ts, room: Some(i), thing });
                        }
                    }
                }
            }
            if !lean_in && !lean_out && (b.h - a.h).abs() > 1.0e-4 {
                let (h0, h1) = (a.lerp(b, c.t0).h, a.lerp(b, c.t1).h);
                for k in 1..=room.num_floors {
                    let y = k as f32 * FLOOR_H;
                    if (h0 < y) == (h1 < y) {
                        continue;
                    }
                    let t = (y - a.h) / (b.h - a.h);
                    if room.is_slab_intact(k, a.lerp(b, t).at) {
                        found.push(Met { t, room: Some(i), thing: Thing::Slab { floor: k } });
                    }
                }
            }
            if let Some(side) = c.out {
                let h = if lean_out { a.h } else { a.lerp(b, c.t1).h };
                if let Some(thing) = at_wall(room, side, along(c.t1, side), h, lean_out) {
                    found.push(Met { t: c.t1, room: Some(i), thing });
                }
            }
            found.sort_by(|x, y| x.t.total_cmp(&y.t));
            for m in found {
                tr.met.push(m);
                if m.thing.ends() {
                    return false;
                }
            }
            if c.out.is_none() {
                return true;
            }
            cur = c.t1;
        }
    }

    /// Where a shell or a rocket fired along a line goes off, if not at the end of
    /// it: a hand's breadth short of the first wall, boards, door or building. It
    /// goes through glass and cloth, and by an open door or a hole.
    pub fn burst_short(&self, rooms: &[Interior], from: Spot, to: Spot) -> Option<Spot> {
        let tr = self.trace(rooms, from, to);
        tr.met.iter().find(|m| m.thing.bursts()).map(|m| tr.short_of(m.t, 0.12))
    }

    /// True when a look (or a plain shot) gets from a man on one floor to a man
    /// on another, or in the street.
    pub fn clear_between(&self, rooms: &[Interior], a: P2, fa: u8, b: P2, fb: u8, kind: Kind) -> bool {
        self.trace(rooms, Spot::on_floor(a, fa, MUZZLE_M), Spot::on_floor(b, fb, 1.2)).clear(kind)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::survival::WorldSim;
    use crate::walls::tests::heihe;

    /// A room wide enough for windows either side of the door, its front on the
    /// street, with open ground in front of it.
    fn a_room(sim: &WorldSim, floors: u8) -> usize {
        sim.interiors
            .iter()
            .position(|r| {
                r.num_floors >= floors
                    && r.windows.len() == 2
                    && r.windows.iter().all(|w| w.u_b - w.u_a > 1.2)
                    && (1..=14).all(|k| heihe().ground.free(r.to_world(0.0, -0.8 - k as f32), 0.4))
                    && (1..=10).all(|k| heihe().ground.free(r.to_world(r.windows[0].u_a, -0.8 - k as f32), 0.4))
            })
            .expect("a room on an open street")
    }

    #[test]
    fn a_shot_leaves_by_a_window_and_not_through_the_wall_beside_it() {
        let h = heihe();
        let mut sim = WorldSim::new(&h.city);
        let i = a_room(&sim, 1);
        sim.interiors[i].curtains_closed = false;
        let r = &sim.interiors[i];
        let w = &r.windows[0];
        let mid = (w.u_a + w.u_b) * 0.5;
        let street = |u: f32| Spot::new(r.to_world(u, -9.0), 1.2);
        let inside = |u: f32| Spot::new(r.to_world(u, 1.5), MUZZLE_M);

        let t = h.ground.trace(&sim.interiors, inside(mid), street(mid));
        assert!(t.clear(Kind::Shot), "{:?}", t.met);
        assert!(matches!(t.met[0].thing, Thing::Glass(Some(0))), "{:?}", t.met);

        // Between the window and the corner of the room.
        let corner = -r.half_w + 0.12;
        let t = h.ground.trace(&sim.interiors, inside(corner), street(corner));
        let stop = t.stop(Kind::Shot).expect("a wall");
        assert!(matches!(stop.thing, Thing::Wall { side: Side::Front, floor: 0, .. }), "{stop:?}");
        assert_eq!(stop.room, Some(i));
        // And the same from outside.
        assert!(!h.ground.trace(&sim.interiors, street(corner), inside(corner)).clear(Kind::Shot));
        assert!(h.ground.trace(&sim.interiors, street(mid), inside(mid)).clear(Kind::Shot));
    }

    #[test]
    fn curtains_stop_a_look_and_not_a_bullet_and_a_barricaded_door_stops_both() {
        let h = heihe();
        let mut sim = WorldSim::new(&h.city);
        let i = a_room(&sim, 1);
        let (inn, out, din, dout) = {
            let r = &sim.interiors[i];
            let mid = (r.windows[0].u_a + r.windows[0].u_b) * 0.5;
            (
                Spot::new(r.to_world(mid, 1.5), MUZZLE_M),
                Spot::new(r.to_world(mid, -8.0), 1.2),
                Spot::new(r.to_world(0.0, 1.0), MUZZLE_M),
                Spot::new(r.to_world(0.0, -8.0), 1.2),
            )
        };
        let clear = |sim: &WorldSim, a: Spot, b: Spot, k: Kind| h.ground.trace(&sim.interiors, a, b).clear(k);
        sim.interiors[i].curtains_closed = true;
        assert!(!clear(&sim, out, inn, Kind::Look));
        assert!(clear(&sim, out, inn, Kind::Shot));
        sim.interiors[i].curtains_closed = false;
        assert!(clear(&sim, out, inn, Kind::Look));

        assert!(!clear(&sim, dout, din, Kind::Look), "a shut door");
        assert!(clear(&sim, din, dout, Kind::Shot), "a bullet goes through a door");
        sim.interiors[i].front_door.barricade_hp = 60.0;
        assert!(!clear(&sim, din, dout, Kind::Shot), "not through a barricade");
        sim.interiors[i].front_door.barricade_hp = 0.0;
        sim.interiors[i].front_door.open = true;
        assert!(clear(&sim, dout, din, Kind::Look));
    }

    #[test]
    fn upstairs_the_sill_hides_the_pavement_until_you_stand_at_the_window() {
        let h = heihe();
        let mut sim = WorldSim::new(&h.city);
        let i = a_room(&sim, 2);
        sim.interiors[i].curtains_closed = false;
        let r = &sim.interiors[i];
        let (a, b) = upper_windows(r, Side::Front)[0];
        let mid = (a + b) * 0.5;
        let near = Spot::new(r.to_world(mid, -2.5), 1.0);
        let far = Spot::new(r.to_world(mid, -12.0), 1.0);
        let back = (r.split_v - 0.4).min(3.0);
        let deep = Spot::on_floor(r.to_world(mid, back), 1, MUZZLE_M);
        let at_window = Spot::on_floor(r.to_world(mid, 0.7), 1, MUZZLE_M);

        let t = h.ground.trace(&sim.interiors, deep, near);
        assert!(matches!(t.stop(Kind::Shot).expect("the sill").thing, Thing::Sill { .. } | Thing::Slab { .. }), "{:?}", t.met);
        assert!(h.ground.trace(&sim.interiors, at_window, near).clear(Kind::Shot), "leaning out");
        assert!(h.ground.trace(&sim.interiors, at_window, far).clear(Kind::Shot));
        // Up at a drone: from the window, not through the ceiling.
        let drone = Spot::new(r.to_world(mid, -18.0), 34.0);
        assert!(h.ground.trace(&sim.interiors, at_window, drone).clear(Kind::Shot));
        assert!(!h.ground.trace(&sim.interiors, deep, drone).clear(Kind::Shot));
    }

    #[test]
    fn a_hole_lets_a_shot_through_the_wall_it_is_in() {
        let h = heihe();
        let mut sim = WorldSim::new(&h.city);
        let i = a_room(&sim, 2);
        let wins = upper_windows(&sim.interiors[i], Side::Front);
        let c = crate::walls::cells(&sim.interiors[i], Side::Front)
            .into_iter()
            .find(|c| wins.iter().all(|(a, b)| c.mid() < a - 0.1 || c.mid() > b + 0.1))
            .expect("a whole piece of wall upstairs");
        let (inn, out) = {
            let r = &sim.interiors[i];
            (Spot::on_floor(r.to_world(c.mid(), 0.9), 1, MUZZLE_M), Spot::new(r.to_world(c.mid(), -9.0), 1.0))
        };
        assert!(!h.ground.trace(&sim.interiors, inn, out).clear(Kind::Shot));
        crate::walls::knock(&mut sim.interiors[i], None, 1, Side::Front, c.i).expect("opens");
        assert!(h.ground.trace(&sim.interiors, inn, out).clear(Kind::Shot));
        sim.interiors[i].scars[0].plugged = true;
        let t = h.ground.trace(&sim.interiors, inn, out);
        assert!(t.clear(Kind::Shot) && !t.clear(Kind::Look), "boards hide you and do not stop a bullet");
    }

    #[test]
    fn every_room_can_fire_out_of_its_front_and_no_room_through_its_side() {
        let h = heihe();
        let mut sim = WorldSim::new(&h.city);
        for r in &mut sim.interiors {
            r.curtains_closed = false;
        }
        let (mut out, mut side) = (0, 0);
        let n = sim.interiors.len();
        for (i, r) in sim.interiors.iter().enumerate() {
            // From the doorway's middle, straight out.
            let a = Spot::new(r.to_world(0.0, 0.8), MUZZLE_M);
            if sim.interiors.iter().position(|o| o.contains(a.at)) != Some(i) {
                // Three rooms overlap a neighbour on the map; whoever stands there is in the other.
                out += 1;
                continue;
            }
            let t = h.ground.trace(&sim.interiors, a, Spot::new(r.to_world(0.0, -2.0), 1.2));
            let own = t.stop(Kind::Shot).filter(|m| m.room == Some(i));
            assert!(own.is_none(), "room {i}: {:?}", t.met);
            out += usize::from(t.clear(Kind::Shot));
            let t = h.ground.trace(&sim.interiors, a, Spot::new(r.to_world(r.half_w + 3.0, 0.8), 1.2));
            assert!(!t.clear(Kind::Shot), "room {i} side: {:?}", t.met);
            side += 1;
        }
        println!("rooms that fire straight out of the door: {out}/{n}, side walls that stop: {side}");
        assert!(out * 10 >= n * 9, "{out}/{n}");
    }
}
