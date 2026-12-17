//! The walls of the town as the war has left them (sim::facade::breach).
//!
//! The town is drawn once. When something has happened to a wall that faces the street,
//! or to the windows in it, the building it belongs to is drawn again with that in it, on
//! another thread, and takes the place of the old one when it is ready. The soot hangs on
//! the building, so it goes with it while it is cut away, and the broken edges of the holes
//! alone are there instead; the bricks that fell into the street lie there whatever is
//! drawn behind them. The room's own mesh (sim::interior) shows the same holes from within.

use bevy::{
    light::NotShadowCaster,
    prelude::*,
    tasks::{block_on, poll_once, AsyncComputeTaskPool, Task},
};
use sim::facade::{self, breach, breach::Breach, breach::By, breach::Over, breach::Pane, Known, SKIN};
use sim::geom::{hash01, P2};
use sim::interior::Interior;
use sim::look::Palette;
use sim::soup::{linear, Soup};
use sim::walls::{self, Beyond, Scar, Side};
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};

use crate::play::{snow::Surface, PlayState};
use crate::{patina, Cut, Heihe, Mats, SeasonShown};

/// What is needed to draw a building again, and where its windows are: from the scene it
/// was drawn in. Put in anew with the town when the season turns.
#[derive(Resource, Default)]
pub struct Fronts {
    known: HashMap<i64, Known>,
    /// Of the buildings with rooms one can enter.
    panes: HashMap<i64, Vec<Pane>>,
}

impl Fronts {
    pub fn of(scene: &sim::scene::Scene) -> Fronts {
        let entered = |id: &i64| scene.known.get(id).is_some_and(|k| !k.fronts.is_empty());
        let panes = scene.blocks.iter().filter(|b| entered(&b.id)).map(|b| (b.id, breach::panes(&b.solid, &b.footprint))).collect();
        Fronts { known: scene.known.clone(), panes }
    }

    fn panes(&self, building: i64) -> &[Pane] {
        self.panes.get(&building).map_or(&[], Vec::as_slice)
    }
}

/// What there is to show of one room.
#[derive(Default)]
struct Room {
    /// See `stamp`.
    stamp: u64,
    building: i64,
    breaches: Vec<Breach>,
    /// The bricks in the street before it, and their dust.
    rubble: Vec<Entity>,
}

/// A building that is drawn with something in its walls.
struct Shown {
    breaches: Vec<Breach>,
    soot: Option<Entity>,
    rims: Option<Entity>,
    /// When it was put there (seconds of play).
    at: f32,
}

/// The edges of the holes in a building, seen while it is cut away.
#[derive(Component)]
struct Rims(Entity);

/// A building on its way: what it is now, the soot on it, the edges of its holes.
struct Job {
    building: i64,
    breaches: Vec<Breach>,
    work: Task<(Mesh, Option<Mesh>, Option<Mesh>)>,
}

#[derive(Resource, Default)]
struct FacadeMarks {
    rooms: HashMap<usize, Room>,
    shown: HashMap<i64, Shown>,
    /// The buildings to look at again.
    changed: Vec<i64>,
    jobs: Vec<Job>,
    plain: Handle<StandardMaterial>,
    soot: Handle<StandardMaterial>,
}

pub fn install(app: &mut App) {
    app.init_resource::<FacadeMarks>().init_resource::<Fronts>().add_systems(Update, (mark_facades.after(crate::play::step_play), show_rims.after(crate::cut_away)));
}

/// The broken edges of its holes stand where a house was that hides you: else nobody would
/// know from which of its walls there is a way through.
fn show_rims(cuts: Query<&Cut>, mut rims: Query<(&Rims, &mut Visibility)>) {
    for (of, mut visibility) in &mut rims {
        let pale = cuts.get(of.0).is_ok_and(|c| c.hidden && !c.peeled);
        visibility.set_if_neq(if pale { Visibility::Inherited } else { Visibility::Hidden });
    }
}

/// A scar on the outside of the building: on the front, or on a wall with the street past
/// it, and one the camera ever sees.
fn faces_street(intr: &Interior, beyond: Option<&walls::RoomBeyond>, s: &Scar) -> bool {
    let outside = s.side == Side::Front || (s.side != Side::Split && beyond.is_some_and(|b| b.at(s.side, s.cell) == Beyond::Street));
    outside && facade::seen(walls::outward(intr, s.side))
}

/// Everything about a room that can show from the street, as one number; 0 for a room
/// nothing has happened to.
fn stamp(intr: &Interior, rooms_known: usize) -> u64 {
    let out = intr.windows.iter().any(|w| w.broken || w.boarded);
    let burnt = |f: &sim::interior::FloorState| f.fire.charred();
    if intr.scars.is_empty() && !out && !intr.front_door.destroyed && !intr.floors.iter().any(burnt) {
        return 0;
    }
    let mut h = DefaultHasher::new();
    (intr.building_id, rooms_known, intr.front_door.destroyed).hash(&mut h);
    for f in &intr.floors {
        burnt(f).hash(&mut h);
    }
    for w in &intr.windows {
        (w.broken, w.boarded, w.film).hash(&mut h);
    }
    for s in &intr.scars {
        (s.floor, s.side.index(), s.cell, s.open, s.plugged, s.dug, chips(s)).hash(&mut h);
    }
    h.finish() | 1
}

/// How many marks what hit a wall without going through has left on it.
fn chips(s: &Scar) -> u8 {
    if s.open == 0 {
        (s.dmg / 12.0).clamp(1.0, 9.0) as u8
    } else {
        0
    }
}

fn middle(x: breach::Span) -> f32 {
    (x.0 + x.1) * 0.5
}

/// The windows to the street of a room on one of its floors, as they are drawn. (The
/// storeys of a house are not all as high as those of its rooms.)
fn windows_of<'a>(intr: &Interior, floor: usize, ring: &[P2], panes: &'a [Pane]) -> Vec<&'a Pane> {
    let ends = [-intr.half_w, intr.half_w].map(|u| intr.to_world(u, 0.0));
    let Some((wall, s)) = breach::place(ring, ends[0], ends[1], walls::outward(intr, Side::Front)) else { return Vec::new() };
    let want = walls::storey_base(floor as u8) + 1.6;
    let off = |p: &Pane| (middle(p.h) - want).abs();
    let within = |more: f32| -> Vec<&'a Pane> {
        let mut near: Vec<&Pane> = panes.iter().filter(|p| p.wall == wall && middle(p.s) > s.0 - more && middle(p.s) < s.1 + more && off(p) < 1.9).collect();
        if let Some(storey) = near.iter().min_by(|a, b| off(a).total_cmp(&off(b))).map(|p| middle(p.h)) {
            near.retain(|p| (middle(p.h) - storey).abs() < 0.5);
        }
        near
    };
    let mut out = within(0.1);
    if out.is_empty() {
        // None of its own: the next one along.
        out = within(2.5);
        out.sort_by(|a, b| (middle(a.s) - middle(s)).abs().total_cmp(&(middle(b.s) - middle(s)).abs()));
        out.truncate(1);
    }
    // First the one the fire is at.
    let hearth = intr.to_world(intr.half_w * 0.43, 0.0).sub(ring[wall]).dot(ring[(wall + 1) % ring.len()].sub(ring[wall]).norm());
    out.sort_by(|a, b| (middle(a.s) - hearth).abs().total_cmp(&(middle(b.s) - hearth).abs()));
    out
}

/// Where a fire on this floor of a flat comes out into the street: the sills of its
/// windows, just outside, the nearest to the fire first.
pub fn fire_fronts(intr: &Interior, floor: usize, city: &sim::city::City, fronts: &Fronts) -> Vec<Vec3> {
    let ring = city.buildings.iter().find(|b| b.id == intr.building_id).map_or(&[][..], |b| b.footprint.as_slice());
    let out = walls::outward(intr, Side::Front);
    let panes = if ring.len() < 3 { Vec::new() } else { windows_of(intr, floor, ring, fronts.panes(intr.building_id)) };
    if panes.is_empty() {
        let at = intr.to_world(intr.half_w * 0.43, 0.0).add(out.mul(SKIN + 0.13));
        return vec![Vec3::new(at.x, walls::storey_base(floor as u8) + 0.64, -at.y)];
    }
    panes
        .into_iter()
        .map(|p| {
            let (a, b) = (ring[p.wall], ring[(p.wall + 1) % ring.len()]);
            let dir = b.sub(a).norm();
            let at = a.add(dir.mul(middle(p.s))).add(dir.right().mul(p.p.max(SKIN) + 0.13));
            Vec3::new(at.x, p.h.0 + 0.02, -at.y)
        })
        .collect()
}

/// What to draw in the walls of its building for this room.
fn breaches_of(intr: &Interior, beyond: Option<&walls::RoomBeyond>, ring: &[P2], panes: &[Pane]) -> Vec<Breach> {
    let mut out = Vec::new();
    let front = walls::outward(intr, Side::Front);
    let seed = intr.id as i64 * 7919;
    if facade::seen(front) {
        for (f, _) in intr.floors.iter().enumerate().filter(|(_, f)| f.fire.charred()) {
            for p in windows_of(intr, f, ring, panes) {
                out.push(Breach { wall: p.wall, s: p.s, h: p.h, by: By::Fire, over: Over::Nothing, seed: seed + f as i64 });
            }
        }
        if intr.front_door.destroyed {
            let d = &intr.front_door;
            let ends = [-0.5, 0.5].map(|k| intr.to_world(d.u_center + d.width * k, 0.0));
            if let Some((wall, s)) = breach::place(ring, ends[0], ends[1], front) {
                let burnt = intr.floors.first().is_some_and(|f| f.fire.charred());
                out.push(Breach { wall, s, h: (0.0, 2.0), by: By::Door(burnt), over: Over::Nothing, seed });
            }
        }
    }
    for (k, w) in intr.windows.iter().enumerate().filter(|(_, w)| (w.broken || w.boarded) && facade::seen(w.out)) {
        let Some((wall, s)) = breach::place(ring, w.a, w.b, w.out) else { continue };
        let over = match (w.boarded, w.film) {
            (true, _) => Over::Planks,
            (_, true) => Over::Sheet,
            _ => Over::Nothing,
        };
        let by = if w.broken { By::Glass } else { By::Cover };
        out.push(Breach { wall, s, h: (0.4, 3.0), by, over, seed: seed + 64 + k as i64 });
    }
    for s in intr.scars.iter().filter(|s| faces_street(intr, beyond, s)) {
        let Some(c) = walls::cell(intr, s.side, s.cell) else { continue };
        let (e0, e1) = walls::cell_ends(intr, &c);
        let base = walls::storey_base(s.floor);
        let seed = seed + 1024 + i64::from(s.floor) * 4096 + i64::from(s.side.index()) * 512 + i64::from(s.cell);
        let put = |from: P2, to: P2, h: breach::Span, by: By, over: Over| {
            breach::place(ring, from, to, walls::outward(intr, s.side)).map(|(wall, s)| Breach { wall, s, h, by, over, seed })
        };
        if s.open == 0 {
            out.extend(put(e0, e1, (base + 0.4, base + 2.2), By::Chips(chips(s)), Over::Nothing));
            continue;
        }
        let on = |x: f32| e0.lerp(e1, ((x - c.lo) / (c.hi - c.lo).max(0.01)).clamp(0.0, 1.0));
        let (a, b) = s.span(&c);
        let over = if s.plugged { Over::Planks } else { Over::Nothing };
        let by = if s.dug { By::Hand } else { By::Blast };
        out.extend(put(on(a), on(b), (base + 0.1, base + 0.1 + s.height()), by, over));
    }
    out
}

#[allow(clippy::too_many_arguments)]
fn mark_facades(
    mut commands: Commands,
    time: Res<Time>,
    play: Option<Res<PlayState>>,
    (heihe, fronts): (Res<Heihe>, Res<Fronts>),
    (season, surface, mats): (Option<Res<SeasonShown>>, Option<Res<Surface>>, Option<Res<Mats>>),
    mut marks: ResMut<FacadeMarks>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut blocks: Query<(Entity, &Cut, &mut Mesh3d)>,
) {
    let (Some(play), Some(season), Some(mats)) = (play, season, mats) else { return };
    let marks = &mut *marks;
    if marks.plain == Handle::default() {
        marks.plain = materials.add(StandardMaterial { base_color: Color::WHITE, perceptual_roughness: 0.95, ..default() });
        marks.soot = materials.add(StandardMaterial { base_color: Color::WHITE, perceptual_roughness: 1.0, reflectance: 0.15, alpha_mode: AlphaMode::Blend, ..default() });
    }
    if fronts.is_changed() {
        // Another town: everything is to be done again, on its walls and its ground.
        for e in marks.rooms.drain().flat_map(|(_, r)| r.rubble).chain(marks.shown.drain().filter_map(|(_, s)| s.rims)) {
            commands.entity(e).despawn();
        }
        marks.jobs.clear();
        marks.changed.clear();
    }

    let s = &play.sim;
    for (i, intr) in s.interiors.iter().enumerate() {
        let now = stamp(intr, s.beyond.len());
        if now == marks.rooms.get(&i).map_or(0, |r| r.stamp) {
            continue;
        }
        let old = marks.rooms.remove(&i).unwrap_or_default();
        for e in old.rubble {
            commands.entity(e).despawn();
        }
        for id in [old.building, intr.building_id] {
            if id != 0 && !marks.changed.contains(&id) {
                marks.changed.push(id);
            }
        }
        if now == 0 {
            continue;
        }
        let Some(ring) = heihe.city.buildings.iter().find(|b| b.id == intr.building_id).map(|b| &b.footprint) else { continue };
        let breaches = breaches_of(intr, s.beyond.get(i), ring, fronts.panes(intr.building_id));
        let (bricks, dust) = rubble(&breaches, ring, &heihe.palette, |p| surface.as_deref().map_or(0.0, |g| g.at(p).max(0.0)));
        let mut lying = Vec::new();
        for (soup, mat) in [(bricks, &marks.plain), (dust, &marks.soot)] {
            if soup.triangles() > 0 {
                lying.push(commands.spawn((Mesh3d(meshes.add(patina::plain(&soup))), MeshMaterial3d(mat.clone()), NotShadowCaster, Visibility::Inherited)).id());
            }
        }
        marks.rooms.insert(i, Room { stamp: now, building: intr.building_id, breaches, rubble: lying });
    }

    // Two at a time, and not again at once for a few more chips.
    let mut later = Vec::new();
    for id in std::mem::take(&mut marks.changed) {
        let mut rooms: Vec<(&usize, &Room)> = marks.rooms.iter().filter(|(_, r)| r.building == id).collect();
        rooms.sort_by_key(|(i, _)| **i);
        let want: Vec<Breach> = rooms.into_iter().flat_map(|(_, r)| r.breaches.iter().copied()).collect();
        let busy = marks.jobs.len() > 1 || marks.jobs.iter().any(|j| j.building == id);
        let shown = marks.shown.get(&id);
        if want == shown.map_or(&[][..], |s| s.breaches.as_slice()) && !busy {
            continue;
        }
        let big = |b: &&Breach| !matches!(b.by, By::Chips(_));
        let soon = shown.is_some_and(|s| time.elapsed_secs() - s.at < 0.6 && s.breaches.iter().filter(big).eq(want.iter().filter(big)));
        let Some(building) = heihe.city.buildings.iter().find(|b| b.id == id).filter(|_| !busy && !soon) else {
            later.push(id);
            continue;
        };
        let (building, dress) = (building.clone(), sim::look::dress(building, &heihe.city));
        let (known, palette, season) = (fronts.known.get(&id).cloned().unwrap_or_default(), heihe.palette.clone(), season.0);
        let breaches = want.clone();
        let work = AsyncComputeTaskPool::get().spawn(async move {
            let palette = palette.seasonal(&season);
            let mut built = facade::build(&building, dress, &palette, &known);
            let breach::Marks { soot, rims } = breach::cut(&mut built, &building.footprint, &want, &known, &palette);
            (patina::town(&built.solid), (soot.triangles() > 0).then(|| patina::plain(&soot)), (rims.triangles() > 0).then(|| patina::town(&rims)))
        });
        marks.jobs.push(Job { building: id, breaches, work });
    }
    marks.changed = later;

    let mut k = 0;
    while k < marks.jobs.len() {
        let Some((wall, soot, rims)) = block_on(poll_once(&mut marks.jobs[k].work)) else {
            k += 1;
            continue;
        };
        let Job { building, breaches, .. } = marks.jobs.swap_remove(k);
        let Some((entity, _, mut mesh)) = blocks.iter_mut().find(|(_, c, _)| c.building_id == building) else { continue };
        mesh.0 = meshes.add(wall);
        for e in marks.shown.remove(&building).into_iter().flat_map(|s| [s.soot, s.rims]).flatten() {
            commands.entity(e).despawn();
        }
        let soot = soot.map(|m| commands.spawn((Mesh3d(meshes.add(m)), MeshMaterial3d(marks.soot.clone()), NotShadowCaster, ChildOf(entity))).id());
        let rims = rims.map(|m| commands.spawn((Rims(entity), Mesh3d(meshes.add(m)), MeshMaterial3d(mats.town.clone()), NotShadowCaster, Visibility::Hidden)).id());
        marks.shown.insert(building, Shown { breaches, soot, rims, at: time.elapsed_secs() });
    }
}

/// What lies in the street under the holes: bricks, whole and broken, and their dust (to
/// be laid over the ground: its alpha says how thick). `ground`: how high that is.
fn rubble(breaches: &[Breach], ring: &[P2], pal: &Palette, ground: impl Fn(P2) -> f32) -> (Soup, Soup) {
    let (mut bricks, mut dust) = (Soup::default(), Soup::default());
    let (red, grey) = (pal.get("brick_red"), pal.get("parapet"));
    for b in breaches.iter().filter(|b| matches!(b.by, By::Blast | By::Hand)) {
        let floor = (b.h.0 / sim::interior::FLOOR_H).floor().max(0.0);
        if b.by == By::Hand && floor == 0.0 {
            // Whoever dug it carried them in.
            continue;
        }
        let (a, c) = (ring[b.wall], ring[(b.wall + 1) % ring.len()]);
        let dir = c.sub(a).norm();
        let out = dir.right();
        let on = |s: f32, off: f32| a.add(dir.mul(s)).add(out.mul(off));
        let (mid, wide) = (middle(b.s), b.s.1 - b.s.0);
        let r = |n: u32| hash01(b.seed, 700 + n);
        let reach = 0.9 + 0.55 * floor;
        let n = (10.0 + wide * (b.h.1 - b.h.0) * 12.0) as u32;
        for q in 0..n {
            let r = |k: u32| r(q * 8 + k);
            // Most of it right under the hole.
            let off = 0.18 + reach * 1.5 * r(0) * r(1);
            let at = on(mid + (r(2) - 0.5) * (wide + 0.5 + off), SKIN + off);
            let size = match r(3) {
                t if t < 0.30 => [0.24, 0.053, 0.115],
                t if t < 0.75 => [0.10 + 0.06 * r(4), 0.055, 0.10],
                _ => [0.05 + 0.03 * r(4), 0.035, 0.05],
            };
            let c = red.mix(grey, 0.10 + 0.55 * r(5) * r(5));
            let up = if off < 0.6 && r(6) > 0.55 { 0.045 } else { 0.0 };
            bricks.boxed(at, ground(at) + up, size, r(7) * 6.3, c);
        }
        let c = linear(red.mix(grey, 0.62));
        const N: usize = 18;
        let spot = |ring: usize, k: usize| {
            let way = (k % N) as f32 / N as f32 * std::f32::consts::TAU;
            let far = [0.0, 0.55, 1.0][ring] * (0.75 + 0.5 * r(600 + (k % N) as u32));
            let off = (0.35 * reach + far * reach * 1.15 * way.sin()).max(0.0);
            on(mid + far * (wide * 0.5 + 0.55 * reach) * way.cos(), SKIN + off)
        };
        for k in 0..N {
            for (inner, thick) in [(0, (0.75, 0.50)), (1, (0.50, 0.0))] {
                let q = [(spot(inner, k), thick.0), (spot(inner + 1, k), thick.1), (spot(inner + 1, k + 1), thick.1), (spot(inner, k + 1), thick.0)];
                let base = dust.pos.len() as u32;
                for (p, alpha) in q {
                    dust.pos.push([p.x, ground(p) + 0.014, -p.y]);
                    dust.nor.push([0.0, 1.0, 0.0]);
                    dust.col.push([c[0], c[1], c[2], alpha]);
                    dust.uv.push([0.0, 0.0]);
                }
                for t in [[0usize, 1, 2], [0, 2, 3]] {
                    let [x, y, z] = t.map(|i| q[i].0);
                    let area = y.sub(x).cross(z.sub(x));
                    if area.abs() > 1.0e-6 {
                        // Facing up: counter-clockwise on the map.
                        let order = if area > 0.0 { t } else { [t[0], t[2], t[1]] };
                        dust.idx.extend(order.map(|i| base + i as u32));
                    }
                }
            }
        }
    }
    (bricks, dust)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn heihe() -> (sim::city::City, Palette) {
        sim::load_heihe().unwrap()
    }

    /// Every flat the camera can see the front of has a window to burn at on each of its
    /// floors, near the height the rules have that floor at.
    #[test]
    fn a_fire_comes_out_of_a_window() {
        let (city, pal) = heihe();
        let scene = sim::scene::build(&city, &pal);
        let fronts = Fronts::of(&scene);
        let rooms = sim::interior::build_interiors(&city);
        let (mut floors, mut own) = (0, 0);
        for intr in rooms.iter().filter(|r| facade::seen(walls::outward(r, Side::Front))) {
            let ring = &city.buildings.iter().find(|b| b.id == intr.building_id).unwrap().footprint;
            for f in 0..intr.floors.len() {
                floors += 1;
                let windows = windows_of(intr, f, ring, fronts.panes(intr.building_id));
                own += usize::from(!windows.is_empty());
                let at = fire_fronts(intr, f, &city, &fronts);
                assert!(!at.is_empty());
                // A house's storeys may be lower than its rooms', and an open balcony is
                // open from its floor up.
                let base = walls::storey_base(f as u8);
                for p in &at {
                    assert!(p.y > base - 1.5 && p.y < base + 3.2, "a fire on floor {f} of {} at {p:?}", intr.floors.len());
                    let away = P2::new(p.x, -p.z).dist(intr.to_world(0.0, 0.0));
                    assert!(away < intr.half_w + 5.0, "a fire {away} m from its flat");
                }
            }
        }
        assert!(floors > 100 && own * 10 > floors * 9, "{own} of {floors} floors have a window");
    }

    /// Nothing is redrawn for a room nothing has happened to, and a hole, a fire and a
    /// boarded window each change what is drawn.
    #[test]
    fn what_shows_from_the_street() {
        let (city, pal) = heihe();
        let scene = sim::scene::build(&city, &pal);
        let fronts = Fronts::of(&scene);
        let mut rooms = sim::interior::build_interiors(&city);
        let i = rooms.iter().position(|r| facade::seen(walls::outward(r, Side::Front)) && !r.windows.is_empty() && r.floors.len() > 1).unwrap();
        let intr = &mut rooms[i];
        let ring = city.buildings.iter().find(|b| b.id == intr.building_id).unwrap().footprint.clone();
        assert_eq!(stamp(intr, 0), 0);
        let mut seen = vec![0];
        let mut look = |intr: &Interior, n: usize| {
            let now = stamp(intr, 0);
            assert!(!seen.contains(&now));
            seen.push(now);
            let list = breaches_of(intr, None, &ring, fronts.panes(intr.building_id));
            assert_eq!(list.len(), n, "{list:?}");
            list
        };
        intr.windows[0].boarded = true;
        assert_eq!(look(intr, 1)[0].over, Over::Planks);
        intr.windows[0].broken = true;
        intr.windows[0].boarded = false;
        assert_eq!(look(intr, 1)[0].by, By::Glass);
        intr.scars.push(Scar { floor: 1, side: Side::Front, cell: 1, dmg: 30.0, open: 0, through: false, plugged: false, dug: false });
        assert_eq!(look(intr, 2)[1].by, By::Chips(2));
        intr.scars[0].open = 2;
        let list = look(intr, 2);
        assert_eq!(list[1].by, By::Blast);
        let (bricks, dust) = rubble(&list, &ring, &pal, |_| 0.05);
        assert!(bricks.triangles() > 100 && dust.triangles() > 20);
        for t in dust.idx.chunks_exact(3) {
            let [a, b, c] = [0, 1, 2].map(|k| dust.pos[t[k] as usize]);
            assert!((b[2] - a[2]) * (c[0] - a[0]) - (b[0] - a[0]) * (c[2] - a[2]) > 0.0, "dust that faces down");
        }
    }
}
