//! The holes in the outside walls as seen from the street (sim::walls).
//!
//! A room's own mesh is drawn only while the cutaway shows it; from outside you
//! see the building's shell. So the holes that face the street, and the marks the
//! blasts left there, are drawn on the shell here: the dark of the hole, broken
//! brick round its edge, soot round a hole a blast made, boards over a boarded
//! one, and the bricks that fell into the street from a hole upstairs. A room's
//! marks are built again when its revision changes; while the cutaway shows the
//! room its own walls tell the truth, so the marks on the wall are hidden then
//! (the bricks in the street stay).

use bevy::prelude::*;
use sim::geom::{hash01, P2};
use sim::interior::Interior;
use sim::look::Rgb;
use sim::soup::Soup;
use sim::walls::{self, Beyond, Scar, Side};
use std::collections::HashMap;

use crate::play::PlayState;
use crate::Heihe;

#[derive(Default)]
struct Built {
    revision: u32,
    wall: Option<Entity>,
    street: Option<Entity>,
}

#[derive(Resource, Default)]
struct FacadeMarks {
    built: HashMap<usize, Built>,
    mat: Option<Handle<StandardMaterial>>,
}

pub fn install(app: &mut App) {
    app.init_resource::<FacadeMarks>().add_systems(Update, mark_facades.after(crate::play::step_play));
}

/// A scar on the outside of the building: on the front, or on a wall with the
/// street past it.
fn faces_street(beyond: Option<&walls::RoomBeyond>, s: &Scar) -> bool {
    s.side == Side::Front || (s.side != Side::Split && beyond.is_some_and(|b| b.at(s.side, s.cell) == Beyond::Street))
}

fn mark_facades(
    mut commands: Commands,
    play: Option<Res<PlayState>>,
    heihe: Res<Heihe>,
    mut marks: ResMut<FacadeMarks>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut vis: Query<&mut Visibility>,
) {
    let Some(play) = play else { return };
    let s = &play.sim;
    let mat = marks
        .mat
        .get_or_insert_with(|| materials.add(StandardMaterial { base_color: Color::WHITE, perceptual_roughness: 0.95, ..default() }))
        .clone();
    for (i, intr) in s.interiors.iter().enumerate() {
        let burnt = intr.floors.iter().any(|f| f.fire.charred());
        if !burnt && intr.scars.is_empty() && !marks.built.contains_key(&i) {
            continue;
        }
        let beyond = s.beyond.get(i);
        let has = burnt || intr.scars.iter().any(|sc| faces_street(beyond, sc));
        let fresh = marks.built.get(&i).is_some_and(|b| b.revision == intr.revision);
        if !has || !fresh {
            if let Some(old) = marks.built.remove(&i) {
                for e in [old.wall, old.street].into_iter().flatten() {
                    commands.entity(e).despawn();
                }
            }
        }
        if has && !fresh {
            let (wall, street) = build(intr, beyond, &heihe.city);
            let spawn = |commands: &mut Commands, meshes: &mut Assets<Mesh>, soup: &Soup| {
                (soup.triangles() > 0).then(|| {
                    commands
                        .spawn((Mesh3d(meshes.add(crate::to_mesh(soup))), MeshMaterial3d(mat.clone()), bevy::light::NotShadowCaster, Visibility::Inherited))
                        .id()
                })
            };
            let built = Built { revision: intr.revision, wall: spawn(&mut commands, &mut meshes, &wall), street: spawn(&mut commands, &mut meshes, &street) };
            marks.built.insert(i, built);
        }
        if let Some(b) = marks.built.get(&i) {
            if let Some(e) = b.wall {
                if let Ok(mut v) = vis.get_mut(e) {
                    let want = if s.cutaway_interior == Some(i) { Visibility::Hidden } else { Visibility::Inherited };
                    if *v != want {
                        *v = want;
                    }
                }
            }
        }
    }
}

/// Where the outward line from `at` leaves the building's footprint (the
/// shell's face), as a distance along `out`.
fn shell_face(ring: &[P2], at: P2, out: P2) -> Option<f32> {
    let a = at.sub(out.mul(0.6));
    let b = at.add(out.mul(2.5));
    let mut best: Option<f32> = None;
    for k in 0..ring.len() {
        let (p, q) = (ring[k], ring[(k + 1) % ring.len()]);
        let r = b.sub(a);
        let sv = q.sub(p);
        let den = r.x * sv.y - r.y * sv.x;
        if den.abs() < 1e-6 {
            continue;
        }
        let ap = p.sub(a);
        let t = (ap.x * sv.y - ap.y * sv.x) / den;
        let u = (ap.x * r.y - ap.y * r.x) / den;
        if (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u) {
            let d = t * r.len() - 0.6;
            if best.is_none_or(|b| d.abs() < b.abs()) {
                best = Some(d);
            }
        }
    }
    best
}

/// How far the facade's window frames stand out of the wall (sim::facade).
const FRAMES_OUT: f32 = 0.13;

/// The street-facing window of this flat, just outside the building shell.
pub fn fire_front(intr: &Interior, city: &sim::city::City) -> P2 {
    let at = intr.to_world(intr.half_w * 0.43, 0.0);
    let out = walls::outward(intr, Side::Front);
    let off = city.buildings.iter().find(|b| b.id == intr.building_id)
        .and_then(|b| shell_face(&b.footprint, at, out)).unwrap_or(0.2);
    at.add(out.mul(off + FRAMES_OUT + 0.12))
}

fn build(intr: &Interior, beyond: Option<&walls::RoomBeyond>, city: &sim::city::City) -> (Soup, Soup) {
    let mut wall = Soup::default();
    let mut street = Soup::default();
    let ring = city.buildings.iter().find(|b| b.id == intr.building_id).map(|b| b.footprint.as_slice()).unwrap_or(&[]);
    let dark = Rgb { r: 0.035, g: 0.035, b: 0.04 };
    let soot = Rgb { r: 0.15, g: 0.14, b: 0.13 };
    let pock = Rgb { r: 0.27, g: 0.24, b: 0.21 };
    let board = Rgb { r: 0.48, g: 0.35, b: 0.22 };
    let bricks = [Rgb { r: 0.56, g: 0.33, b: 0.25 }, Rgb { r: 0.50, g: 0.29, b: 0.22 }, Rgb { r: 0.64, g: 0.60, b: 0.55 }];
    // Soot climbs above this flat's window. Leave neighbouring bays alone.
    for (f, floor) in intr.floors.iter().enumerate().filter(|(_, f)| f.fire.charred()) {
        let p = fire_front(intr, city);
        let y = walls::storey_base(f as u8) + 0.63;
        let yaw = intr.u.y.atan2(intr.u.x);
        let width = (intr.half_w * 0.86).min(2.5);
        for k in 0..9 {
            let h = hash01(intr.id as i64, 100 + k) * 0.88 + 1.62;
            let at = p.add(intr.u.mul((k as f32 - 4.0) * width / 8.0)).add(intr.v.mul(0.06));
            wall.boxed(at, y - 0.13, [width / 8.0, h, 0.02], yaw, soot);
        }
        wall.boxed(p, y, [width, 1.42, 0.04], yaw, dark);
        if floor.fire == sim::fire::Fire::Burnt {
            wall.boxed(p, y - 0.07, [width + 0.14, 0.09, 0.22], yaw, pock);
        }
    }
    for (k, s) in intr.scars.iter().enumerate().filter(|(_, s)| faces_street(beyond, s)) {
        let Some(c) = walls::cell(intr, s.side, s.cell) else { continue };
        let out = walls::outward(intr, s.side);
        let along = P2::new(-out.y, out.x);
        let yaw = along.y.atan2(along.x);
        let (e0, e1) = walls::cell_ends(intr, &c);
        let mid = e0.lerp(e1, 0.5);
        let face = if ring.len() >= 3 { shell_face(ring, mid, out).unwrap_or(0.2) } else { 0.2 };
        // In front of the facade's window frames (sim::facade puts them 0.12 m
        // out): a hole where a window is drawn takes the window with it.
        let on_face = |p: P2, off: f32| p.add(out.mul(face + FRAMES_OUT + off));
        let base = walls::storey_base(s.floor);
        let seed = intr.id as i64 * 7919 + k as i64 * 104_729;
        let r = |n: u32| hash01(seed, n);
        let to_span = |x: f32| e0.lerp(e1, ((x - c.lo) / (c.hi - c.lo).max(0.01)).clamp(0.0, 1.0));
        if s.open == 0 {
            // Pock marks: a round's or a blast's that did not go through.
            let n = ((s.dmg / 12.0) as u32).clamp(1, 9);
            for j in 0..n {
                let p = e0.lerp(e1, 0.1 + 0.8 * r(j * 2 + 1));
                let y = base + 0.4 + r(j * 2 + 2) * 1.8;
                let size = 0.07 + 0.06 * r(j + 40);
                wall.boxed(on_face(p, 0.012), y, [size, size, 0.02], yaw, pock);
            }
            continue;
        }
        let (a, b) = s.span(&c);
        let (pa, pb) = (to_span(a), to_span(b));
        let w = pa.dist(pb);
        let centre = pa.lerp(pb, 0.5);
        let h = s.height();
        let y0 = base + 0.1;
        if !s.dug {
            // Soot round a blast hole.
            wall.boxed(on_face(centre, 0.008), y0 - 0.15, [w * 1.6 + 0.3, h * 1.35 + 0.3, 0.012], yaw, soot);
        }
        wall.boxed(on_face(centre, 0.02), y0, [w, h, 0.025], yaw, dark);
        // Broken brick round the edge, sticking out of the face.
        let mut j = 0u32;
        for (edge, sign) in [(pa, 1.0f32), (pb, -1.0)] {
            let mut y = y0 + 0.02;
            while y < y0 + h {
                let stick = 0.04 + r(200 + j) * 0.13;
                let at = edge.add(along.mul(sign * stick * 0.5));
                wall.boxed(on_face(at, 0.03 + r(300 + j) * 0.03), y, [stick, 0.065, 0.06], yaw, bricks[(j % 3) as usize]);
                y += 0.075 + r(400 + j) * 0.05;
                j += 1;
            }
        }
        let mut x = 0.0;
        while x < w {
            let len = (0.08 + r(500 + j) * 0.18).min(w - x);
            let at = pa.add(along.mul(-1.0).mul(0.0)).lerp(pb, (x + len * 0.5) / w.max(0.01));
            let drop = r(600 + j) * 0.12;
            wall.boxed(on_face(at, 0.03), y0 + h - drop, [len, 0.065 + drop, 0.06], yaw, bricks[(j % 3) as usize]);
            x += len + 0.01;
            j += 1;
        }
        if s.plugged {
            let mut y = y0 + 0.05;
            while y < y0 + h {
                wall.boxed(on_face(centre, 0.07), y, [w + 0.16, 0.15, 0.03], yaw, board);
                y += 0.21;
            }
        }
        // Brick in the street: from a hole upstairs, or blown out of the ground floor.
        if !s.dug || s.floor > 0 {
            let n = if s.floor > 0 { 14 } else { 7 };
            for q in 0..n {
                let spread = r(700 + q) * (1.0 + s.floor as f32 * 0.8);
                let side = (r(800 + q) - 0.5) * (w + 0.8);
                let at = on_face(centre.add(along.mul(side)), 0.15 + spread);
                let shape = if q % 3 == 0 { [0.24, 0.053, 0.115] } else { [0.13, 0.06, 0.11] };
                street.boxed(at, 0.0, shape, yaw + r(900 + q) * 3.1, bricks[(q % 3) as usize]);
            }
        }
    }
    (wall, street)
}
