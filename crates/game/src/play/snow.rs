//! A small visual layer on top of the existing authoritative track history.
//! No RNG draws, clocks, entity ids or input mutations reach the simulation.
use bevy::{camera::visibility::NoFrustumCulling, light::NotShadowCaster, prelude::*};
use sim::{
    geom::P2,
    look::Rgb,
    soup::{world, Soup},
};
use std::{
    collections::{HashMap, VecDeque},
    f32::consts::TAU,
};

type Cell = (i32, i32);
/// Squares of eight metres.
fn cell(p: P2) -> Cell {
    ((p.x * 0.125).floor() as i32, (p.y * 0.125).floor() as i32)
}
/// The open ground, under everything that is laid on it.
const FIELD: f32 = -0.06;
#[derive(Resource, Default)]
pub(crate) struct Surface {
    cells: HashMap<Cell, Vec<u32>>,
    triangles: Vec<([P2; 3], [f32; 3])>,
    broad: Vec<u32>,
}
impl Surface {
    // Sample precisely the same layered street, river and forecourt triangles
    // drawn by the GPU. Rebuilt with the town, never on a movement tick.
    pub fn bake(s: &Soup) -> Self {
        let mut map = Self::default();
        for tri in s.idx.chunks_exact(3) {
            let points = [tri[0], tri[1], tri[2]].map(|i| s.pos[i as usize]);
            let p = points.map(|v| P2::new(v[0], -v[2]));
            let heights = points.map(|v| v[1]);
            // Roofs of nothing one can stand on, and the field itself.
            if heights.iter().any(|&h| h > 0.55) || heights.iter().all(|&h| h < FIELD + 0.002) {
                continue;
            }
            let id = map.triangles.len() as u32;
            map.triangles.push((p, heights));
            let cells = p.map(cell);
            let (x, y) = (cells.map(|c| c.0), cells.map(|c| c.1));
            let (x0, x1) = (*x.iter().min().unwrap(), *x.iter().max().unwrap());
            let (y0, y1) = (*y.iter().min().unwrap(), *y.iter().max().unwrap());
            if (x1 - x0 + 1) * (y1 - y0 + 1) > 512 {
                map.broad.push(id);
                continue;
            }
            for i in x0..=x1 {
                for j in y0..=y1 {
                    map.cells.entry((i, j)).or_default().push(id);
                }
            }
        }
        map
    }
    pub fn at(&self, p: P2) -> f32 {
        let mut h = FIELD;
        for &index in self
            .cells
            .get(&cell(p))
            .into_iter()
            .flatten()
            .chain(&self.broad)
        {
            let ([o, b, c], v) = self.triangles[index as usize];
            let (x, y, d) = (b.sub(o), c.sub(o), p.sub(o));
            let det = x.cross(y);
            if det.abs() < 0.000001 {
                continue;
            }
            let (u, w) = (d.cross(y) / det, x.cross(d) / det);
            if u >= -0.00001 && w >= -0.00001 && u + w <= 1.00001 {
                h = h.max(v[0] + u * (v[1] - v[0]) + w * (v[2] - v[0]));
            }
        }
        h
    }
}

/// How high a walker's feet are. A kerb or the edge of a bank of snow is taken in a
/// stride, not at a jump.
#[derive(Clone, Copy, Default)]
pub(crate) struct Stride(Option<(P2, f32, f64)>);
impl Stride {
    /// Over ground this high at `p`, at `t` on the town's clock.
    pub fn on(&mut self, p: P2, ground: f32, t: f64) -> f32 {
        let y = match self.0 {
            Some((q, y, was)) if q.dist(p) < 1.5 && (0.0..0.4).contains(&(t - was)) => {
                let y = ground + (y - ground) * (-12.0 * (t - was) as f32).exp();
                if (y - ground).abs() < 0.0008 { ground } else { y }
            }
            // Just come, or put down somewhere else.
            _ => ground,
        };
        self.0 = Some((p, y, t));
        y
    }
    /// Standing on it, nothing more to come.
    pub fn down(&self, ground: f32) -> bool {
        self.0.is_some_and(|(_, y, _)| y == ground)
    }
}

/// A square of the ground, as high at every point as the highest of it close by:
/// what is laid over that does not dip under a ploughed bank.
pub(crate) struct Patch {
    from: P2,
    n: usize,
    high: Vec<f32>,
}
impl Patch {
    const STEP: f32 = 0.2;

    pub fn over(s: &Surface, mid: P2, half: f32) -> Self {
        let n = (half * 2.0 / Self::STEP).ceil() as usize + 1;
        let from = mid.sub(P2::new(half, half));
        let mut high = vec![0.0f32; n * n];
        let (low, top) = (cell(from), cell(mid.add(P2::new(half, half))));
        let mut near = s.broad.clone();
        for i in low.0..=top.0 {
            for j in low.1..=top.1 {
                near.extend(s.cells.get(&(i, j)).into_iter().flatten());
            }
        }
        near.sort_unstable();
        near.dedup();
        let node = |v: f32| (v / Self::STEP).clamp(0.0, (n - 1) as f32);
        for id in near {
            let (p, v) = s.triangles[id as usize];
            let [o, b, c] = p;
            let (x, y) = (b.sub(o), c.sub(o));
            let det = x.cross(y);
            if v.iter().all(|&h| h <= 0.0) || det.abs() < 1.0e-6 {
                continue;
            }
            let (xs, ys) = (p.map(|q| q.x - from.x), p.map(|q| q.y - from.y));
            let span = |v: [f32; 3]| {
                let (lo, hi) = (v[0].min(v[1]).min(v[2]), v[0].max(v[1]).max(v[2]));
                node(lo).floor() as usize..=node(hi).ceil() as usize
            };
            for j in span(ys) {
                for i in span(xs) {
                    let at = from.add(P2::new(i as f32, j as f32).mul(Self::STEP));
                    // The nearest of the triangle, if that is near enough: a crest
                    // narrower than the grid is not to fall between its lines.
                    let d = at.sub(o);
                    let (u, w) = ((d.cross(y) / det).max(0.0), (x.cross(d) / det).max(0.0));
                    let all = (u + w).max(1.0);
                    let (u, w) = (u / all, w / all);
                    if o.add(x.mul(u)).add(y.mul(w)).dist(at) < 0.75 * Self::STEP {
                        let h = &mut high[j * n + i];
                        *h = h.max(v[0] + u * (v[1] - v[0]) + w * (v[2] - v[0]));
                    }
                }
            }
        }
        // Two steps each way, along the rows and then across them.
        for one in [1, n] {
            let was = high.clone();
            for k in 0..n * n {
                let along = k / one % n;
                for d in 1..=2 {
                    if along >= d {
                        high[k] = high[k].max(was[k - d * one]);
                    }
                    if along + d < n {
                        high[k] = high[k].max(was[k + d * one]);
                    }
                }
            }
        }
        Self { from, n, high }
    }

    pub fn at(&self, p: P2) -> f32 {
        let d = p.sub(self.from);
        let k = |v: f32| ((v / Self::STEP).round().max(0.0) as usize).min(self.n - 1);
        self.high[k(d.y) * self.n + k(d.x)]
    }
}

/// How high the street is under what stays where it is, looked up once.
#[derive(Default)]
pub(crate) struct Lie {
    heights: HashMap<Cell, f32>,
    /// What each shell threw out, laid over the ground about it.
    pub spoil: HashMap<u32, Handle<Mesh>>,
}
impl Lie {
    pub fn at(&mut self, s: &Surface, p: P2) -> f32 {
        *self.heights.entry(((p.x * 20.0).round() as i32, (p.y * 20.0).round() as i32)).or_insert_with(|| s.at(p))
    }
    /// The highest of the ground about a place: what lies flat there clears the
    /// bank at the roadside.
    pub fn over(&mut self, s: &Surface, p: P2, r: f32) -> f32 {
        (0..8).map(|k| P2::new((k as f32 * TAU / 8.0).cos(), (k as f32 * TAU / 8.0).sin())).fold(self.at(s, p), |h, d| {
            h.max(self.at(s, p.add(d.mul(r)))).max(self.at(s, p.add(d.mul(r * 0.5))))
        })
    }
    /// The town has been drawn again, or there has been a lot of it.
    pub fn tidy(&mut self, changed: bool) {
        if changed || self.heights.len() > 8192 {
            self.heights.clear();
        }
        if changed {
            self.spoil.clear();
        }
    }
}

#[derive(Clone, Copy)]
struct Step {
    at: P2,
    y: f32,
    dir: P2,
    time: f64,
    power: f32,
}
#[derive(Default)]
pub(super) struct Trail {
    last: Option<(u8, P2, f64)>,
    steps: VecDeque<Step>,
    breath: Option<(f64, Vec3, Vec3)>,
    cycle: f32,
}

pub(super) struct Sample {
    pub id: u8,
    pub at: P2,
    pub t: f64,
    pub dir: P2,
    pub speed: f32,
    pub mouth: Vec3,
    pub outdoors: bool,
    pub alive: bool,
    pub winter: bool,
    pub contact: Option<P2>,
    pub on_ground: bool,
}
fn w(p: P2, h: f32) -> Vec3 {
    Vec3::from_array(world(p, h))
}

// A radial opacity falloff in one translucent mesh for all feet and vapour.
pub(super) fn spot(g: &mut Soup, centre: Vec3, x: Vec3, z: Vec3, color: [f32; 4]) {
    let start = g.pos.len() as u32;
    for k in 0..=10 {
        let (s, c) = (TAU * k as f32 / 10.).sin_cos();
        let p = if k == 0 {
            centre
        } else {
            centre + x * c + z * s
        };
        g.pos.push(p.to_array());
        g.nor.push(Vec3::Y.to_array());
        g.uv.push([0., 0.]);
        let mut shade = color;
        if k != 0 {
            shade[3] = 0.;
            g.idx
                .extend_from_slice(&[start, start + k, start + 1 + k % 10]);
        }
        g.col.push(shade);
    }
}

const LIFE: f32 = 18.;
impl Trail {
    pub fn covers(&self, p: P2, t: f64) -> bool {
        self.steps
            .iter()
            .any(|s| (s.time - t).abs() < 0.66 && p.dist(s.at) < 1.08)
    }
    pub fn draw(&mut self, batch: &mut Soup, floor: &Surface, s: Sample) {
        let (at, t) = (s.at, s.t);
        let mut dt = 0.;
        if let Some((id, p, then)) = self.last {
            let gap = (t - then) as f32;
            if id != s.id || !(0.0..=0.5).contains(&gap) || p.dist(at) > gap * 12. + 0.12 {
                *self = Self::default();
            } else {
                dt = gap;
            }
        }
        self.last = Some((s.id, at, t));
        let (side, fwd) = (w(s.dir.right(), 0.), w(s.dir, 0.));
        if s.outdoors && s.alive && s.on_ground {
            spot(
                batch,
                w(at, floor.at(at) + 0.015),
                side * 0.4,
                fwd * 0.53,
                [0.018, 0.03, 0.055, 0.57],
            );
        }
        if !s.winter {
            self.steps.clear();
            self.breath = None;
            return;
        }
        if s.outdoors && s.alive {
            if let Some(p) = s.contact.filter(|_| dt > 0.) {
                if self.steps.len() == 40 {
                    self.steps.pop_front();
                }
                self.steps.push_back(Step {
                    at: p,
                    dir: s.dir,
                    time: t,
                    y: floor.at(p) + 0.013,
                    power: (s.speed / 5.6).clamp(0.22, 1.),
                });
            }
            self.cycle += dt * (0.35 + 0.084 * s.speed.min(6.));
            if self.cycle >= 1. {
                self.cycle = self.cycle.fract();
                self.breath = Some((t, s.mouth, fwd));
            }
        } else {
            self.breath = None;
        }
        let right = Vec3::new(0.707, 0., -0.707);
        if let Some((start, origin, d)) = self.breath {
            let a = (t - start) as f32 / 0.94;
            if (0.0..1.).contains(&a) {
                for k in 0..3 {
                    let u = a - k as f32 * 0.066;
                    if u <= 0. {
                        continue;
                    }
                    let r = 0.088 + 0.27 * u;
                    let p = origin
                        + d * (0.064 + 0.52 * u)
                        + Vec3::Y * (u * 0.32)
                        + right * (u * u * 0.27);
                    spot(
                        batch,
                        p,
                        right * r,
                        Vec3::Y * r,
                        [0.84, 0.92, 0.99, 0.36 * (1. - u).powi(2)],
                    );
                }
            }
        }
        while self.steps.front().is_some_and(|p| (t - p.time) as f32 > LIFE) {
            self.steps.pop_front();
        }
        for mark in &self.steps {
            let age = (t - mark.time) as f32;
            let x = w(mark.dir.right(), 0.);
            let z = w(mark.dir, 0.);
            let p = w(mark.at, mark.y);
            let alpha = 0.78 * (1. - age / LIFE);
            // The compressed forefoot and heel darken separately.
            for (along, len) in [(0.09, 0.138), (-0.054, 0.076)] {
                spot(
                    batch,
                    p + z * along,
                    x * 0.118,
                    z * len,
                    [0.055, 0.094, 0.146, alpha],
                );
            }
            if age < 0.39 {
                let u = age / 0.39;
                for sign in [-1., 1.] {
                    let r = (0.087 + u * 0.22) * mark.power;
                    let c = p
                        + (x * (0.064 * sign + 0.23 * sign * u) - z * (0.31 * u)
                            + Vec3::Y * (0.62 * u * (1. - u)))
                            * mark.power;
                    spot(
                        batch,
                        c,
                        right * r,
                        Vec3::Y * r,
                        [0.73, 0.86, 1., 0.46 * (1. - u)],
                    );
                }
            }
        }
    }
}

#[derive(Resource)]
pub(super) struct Batch(pub Handle<Mesh>);

#[derive(Component)]
pub(super) struct Marks;
pub(super) fn setup(
    mut commands: Commands,
    meshes: Res<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    // There is nothing to draw in the menu and on many indoor frames.
    // Reserve the id without ever uploading a zero-vertex mesh.
    let handle = meshes.reserve_handle();
    let material = mats.add(StandardMaterial {
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        ..default()
    });
    commands.spawn((
        Marks,
        Visibility::Hidden,
        Mesh3d(handle.clone()),
        MeshMaterial3d(material),
        NoFrustumCulling,
        NotShadowCaster,
    ));
    commands.insert_resource(Batch(handle));
}

// The simulation also keeps sparse, persistent evidence of past traffic.
pub(super) fn boot() -> Soup {
    let mut s = Soup::default();
    for (z, r) in [(0.084, 0.1), (-0.064, 0.052)] {
        let ring: Vec<_> = (0..8)
            .map(|i| {
                let (sn, cs) = (i as f32 * TAU / 8.).sin_cos();
                P2::new(cs * 0.071, sn * r - z)
            })
            .collect();
        s.flat(
            &ring,
            0.,
            Rgb {
                r: 0.51,
                g: 0.59,
                b: 0.68,
            },
        );
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stacked_streets_use_the_upper_surface_on_either_side_of_a_cell() {
        let mut g = Soup::default();
        let c = Rgb {
            r: 1.,
            g: 1.,
            b: 1.,
        };
        g.ribbon(&[P2::new(-40., 0.), P2::new(40., 0.)], 6., 0.046, c);
        g.ribbon(&[P2::new(16., -5.), P2::new(16., 5.)], 4., 0.105, c);
        let s = Surface::bake(&g);
        for x in [-16., -0.01, 1., 18.1] {
            assert!((s.at(P2::new(x, 0.)) - 0.046).abs() < 0.001);
        }
        for x in [15.5, 16., 16.5] {
            assert!((s.at(P2::new(x, 0.)) - 0.105).abs() < 0.001);
        }
        assert_eq!(s.at(P2::new(16., 20.)), -0.06);
    }
    #[test]
    fn feet_come_down_to_the_street_on_any_day() {
        for start in [0.0, super::super::motion::FOUR_YEARS] {
            let mut feet = Stride::default();
            assert_eq!(feet.on(P2::default(), 0.3, start), 0.3);
            let step = |i: u32| (P2::new(i as f32 * 0.05, 0.), start + i as f64 / 60.);
            let heights: Vec<f32> = (1..=60).map(|i| feet.on(step(i).0, 0., step(i).1)).collect();
            assert!(heights[0] > 0.2 && heights[8] < 0.1, "off the bank in a stride: {heights:?}");
            assert_eq!(heights[59], 0.0);
        }
    }
    #[test]
    fn bounded_and_reset_on_new_seat_indoors_pause_warp_or_thaw() {
        let s = Surface::default();
        let mut v = Trail::default();
        let sample = |t: f64| Sample {
            id: 0,
            at: P2::default(),
            dir: P2::new(1., 0.),
            t,
            mouth: Vec3::Y,
            speed: 3.,
            outdoors: true,
            alive: true,
            winter: true,
            contact: Some(P2::default()),
            on_ground: true,
        };
        let draw = |v: &mut Trail, sample| v.draw(&mut Soup::default(), &s, sample);
        for i in 0..90 {
            draw(&mut v, sample(i as f64 * 0.1));
        }
        assert_eq!(v.steps.len(), 40);
        draw(
            &mut v,
            Sample {
                id: 1,
                ..sample(9.)
            },
        );
        assert!(v.steps.is_empty());
        draw(&mut v, sample(10.));
        draw(&mut v, sample(10.1));
        draw(&mut v, sample(10.1));
        draw(
            &mut v,
            Sample {
                outdoors: false,
                ..sample(10.2)
            },
        );
        assert_eq!(v.steps.len(), 1);
        assert!(v.breath.is_none());
        draw(
            &mut v,
            Sample {
                at: P2::new(102., 20.),
                ..sample(10.3)
            },
        );
        assert!(v.steps.is_empty());
        draw(
            &mut v,
            Sample {
                winter: false,
                ..sample(10.4)
            },
        );
        assert!(v.steps.is_empty());
    }
}
