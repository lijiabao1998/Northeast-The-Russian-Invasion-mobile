//! Smoke, fire and shell bursts: flip books (tools/models/puffs.py) on cards that
//! face you, all of one kind in one mesh. A picture says how light and how thick
//! it is there; what it is, soot, snow or brick dust, is a colour laid over it.

use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::NoFrustumCulling,
    image::{CompressedImageFormats, ImageSampler, ImageSamplerDescriptor, ImageType},
    light::NotShadowCaster,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use sim::geom::hash01;

/// Colours in linear light.
pub const SOOT: [f32; 3] = [0.030, 0.030, 0.033];
pub const GREY: [f32; 3] = [0.26, 0.27, 0.29];
pub const WHITE: [f32; 3] = [0.80, 0.83, 0.87];
pub const EARTH: [f32; 3] = [0.21, 0.165, 0.130];
pub const BRICK: [f32; 3] = [0.38, 0.22, 0.16];
pub const BLOOD: [f32; 3] = [0.17, 0.012, 0.010];
/// The air over the town drifts this way, metres a second.
const WIND: Vec3 = Vec3::new(0.62, 0.0, -0.34);
/// Where the ground under the shell is in the picture of a burst (FOOT in puffs.py).
const BLAST_FOOT: f32 = -0.40;
/// Never more cards than this: the farthest go first.
const MOST: usize = 420;

#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Book {
    /// A puff in each row, from when it is made till it has gone.
    Smoke,
    /// A shell on frozen ground, once through. It is seen from above like the
    /// street, so its card stands where its skirt of smoke comes to, not over the hole.
    Blast,
    /// A fire, round and round.
    Flame,
}

impl Book {
    pub const ALL: [Book; 3] = [Book::Smoke, Book::Blast, Book::Flame];

    fn file(self) -> &'static str {
        match self {
            Book::Smoke => "smoke.jpg",
            Book::Blast => "blast.jpg",
            Book::Flame => "flame.jpg",
        }
    }

    /// Frames across and down.
    fn grid(self) -> (usize, usize) {
        match self {
            Book::Smoke => (8, 4),
            Book::Blast => (6, 5),
            Book::Flame => (4, 4),
        }
    }
}

/// A breath of smoke, a burst: it plays through once and is gone.
#[derive(Component, Clone, Copy)]
pub struct Puff {
    pub book: Book,
    pub at: Vec3,
    pub vel: Vec3,
    /// Half the height of its card, at first and at last, metres.
    pub size: (f32, f32),
    pub tint: [f32; 3],
    pub thick: f32,
    /// Seconds. Below nought it has yet to begin.
    pub age: f32,
    pub life: f32,
    pub seed: u32,
}

impl Puff {
    pub fn smoke(at: Vec3, size: (f32, f32), life: f32, tint: [f32; 3]) -> Puff {
        Puff { book: Book::Smoke, at, vel: Vec3::ZERO, size, tint, thick: 0.9, age: 0.0, life, seed: 0 }
    }
}

struct Card {
    book: Book,
    at: Vec3,
    half: f32,
    /// How far up the picture `at` is.
    foot: f32,
    /// The frame, or between which two.
    cell: f32,
    tint: [f32; 4],
    flip: bool,
}

/// This frame's cards. Whatever burns or smokes asks for its own every frame.
#[derive(Resource, Default)]
pub struct Puffs {
    cards: Vec<Card>,
    clock: f32,
}

fn smooth(v: f32, a: f32, b: f32) -> f32 {
    let t = ((v - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

fn with(c: [f32; 3], a: f32) -> [f32; 4] {
    [c[0], c[1], c[2], a]
}

/// To the right on the screen, and toward the eye, both along the ground.
fn facing() -> (Vec3, Vec3) {
    let e = Vec3::from_array(sim::cutaway::EYE_OFFSET);
    let near = Vec3::new(e.x, 0.0, e.z).normalize();
    (Vec3::Y.cross(near), near)
}

/// A card stands upright and is seen from above: this much taller makes up for it.
fn taller() -> f32 {
    let e = Vec3::from_array(sim::cutaway::EYE_OFFSET);
    e.length() / Vec2::new(e.x, e.z).length()
}

impl Puffs {
    /// A fire, `size` metres high or so, its foot at `at`.
    pub fn fire(&mut self, at: Vec3, size: f32, id: u32) {
        let (right, near) = facing();
        let t = self.clock * 12.0 + (id % 97) as f32 * 3.7;
        for (j, (x, s)) in [(0.02, 0.62), (-0.30, 0.44), (0.31, 0.40)].into_iter().enumerate() {
            let j = j as f32;
            self.cards.push(Card {
                book: Book::Flame,
                at: at + right * (x * size) + near * (0.06 * j),
                half: size * s,
                foot: 0.02,
                cell: (t * (1.0 + 0.07 * j) + j * 5.3) % 16.0,
                tint: [1.0; 4],
                flip: (id + j as u32) % 2 == 1,
            });
        }
    }

    /// Smoke going up from something that burns, `high` metres before it has thinned away.
    pub fn column(&mut self, at: Vec3, size: f32, high: f32, tint: [f32; 3], id: u32) {
        const N: i64 = 12;
        let life = 2.2 + high * 0.32;
        for j in 0..N {
            let key = i64::from(id) * 31 + j;
            let p = (self.clock / life + (j as f32 + 0.7 * hash01(key, 71)) / N as f32).fract();
            let sway = Vec3::new(hash01(key, 72) - 0.5, 0.0, hash01(key, 73) - 0.5) * size * 0.8;
            self.cards.push(Card {
                book: Book::Smoke,
                at: at + sway * (0.3 + p) + WIND * (life * p * (0.25 + 0.75 * p)) + Vec3::Y * (high * p.powf(0.82)),
                half: size * (0.42 + 1.30 * p),
                foot: 0.5,
                cell: (j % 4) as f32 * 8.0 + 6.6 * p,
                tint: with(mix(tint, GREY, 0.35 * p), 0.88 * smooth(p, 0.0, 0.08) * (1.0 - smooth(p, 0.55, 1.0))),
                flip: hash01(key, 74) > 0.5,
            });
        }
    }

    /// A bank of smoke lying in the street, `left` seconds before it has gone.
    pub fn cloud(&mut self, at: Vec3, radius: f32, left: f32, dark: bool, id: u32) {
        let n = (radius * 2.0).clamp(6.0, 14.0) as i64;
        for j in 0..n {
            let key = i64::from(id) * 37 + j;
            let p = (self.clock / 7.0 + j as f32 * 0.618).fract();
            let (a, r) = (j as f32 * 2.4 + id as f32, ((j as f32 + 0.5) / n as f32).sqrt() * radius * 0.70);
            self.cards.push(Card {
                book: Book::Smoke,
                at: at + Vec3::new(a.cos() * r, (0.22 * radius).min(0.9) + 0.55 * p, a.sin() * r) + WIND * (p - 0.5) * 1.6,
                half: radius * 0.46 * (0.85 + 0.3 * p),
                foot: 0.42,
                cell: (j % 4) as f32 * 8.0 + 0.8 + 3.6 * p,
                tint: with(if dark { mix(SOOT, GREY, 0.2) } else { WHITE }, (std::f32::consts::PI * p).sin().sqrt() * (left / 3.0).clamp(0.0, 1.0) * 0.92),
                flip: hash01(key, 75) > 0.5,
            });
        }
    }
}

/// A shell, a grenade, a magazine going up, in so many seconds from now.
pub fn boom(commands: &mut Commands, at: Vec3, radius: f32, street: bool, seed: u32, wait: f32) {
    // A thirty-millimetre shell bursts knee-high, a tank's goes up over the lamps.
    let half = (radius * radius * 0.105).clamp(0.9, 10.0);
    let size = if street { half } else { half * 0.6 };
    let tint = if street { EARTH } else { BRICK };
    let foot = if street { at.with_y(at.y.min(0.3)) } else { at - Vec3::Y * size * 0.5 };
    commands.spawn(Puff { book: Book::Blast, at: foot, vel: WIND * 0.3, size: (size, size * 1.12), tint, thick: 1.0, age: -wait, life: 2.4, seed });
    // What hangs about afterwards.
    for j in 0..5u32 {
        let key = i64::from(seed) * 13 + i64::from(j);
        let off = Vec3::new(hash01(key, 76) - 0.5, 0.15 + 0.5 * hash01(key, 77), hash01(key, 78) - 0.5) * size * 1.3;
        commands.spawn(Puff {
            vel: WIND * 0.8 + Vec3::Y * 0.35,
            thick: 0.50,
            age: -wait - 1.1 - 0.25 * j as f32,
            seed: key as u32,
            ..Puff::smoke(foot + off, (size * 0.55, size * 1.1), 5.5 + 2.0 * hash01(key, 79), mix(tint, GREY, 0.5))
        });
    }
}

/// The mesh all the cards of a book are in.
pub fn setup(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut images: ResMut<Assets<Image>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    for book in Book::ALL {
        let Some((picture, heat)) = pictures(book) else { continue };
        let material = materials.add(StandardMaterial {
            base_color: if book == Book::Flame { Color::BLACK } else { Color::WHITE },
            base_color_texture: Some(images.add(picture)),
            emissive: if book == Book::Smoke { LinearRgba::BLACK } else { LinearRgba::rgb(GLOW, GLOW, GLOW) },
            emissive_texture: heat.map(|h| images.add(h)),
            alpha_mode: AlphaMode::Blend,
            perceptual_roughness: 1.0,
            reflectance: 0.0,
            cull_mode: None,
            depth_bias: 40.0,
            ..default()
        });
        let mesh = meshes.add(Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default()));
        commands.spawn((Mesh3d(mesh), MeshMaterial3d(material), Transform::default(), Visibility::Hidden, NoFrustumCulling, NotShadowCaster, book));
    }
}

pub fn draw(
    mut commands: Commands,
    time: Res<Time>,
    play: Option<Res<super::PlayState>>,
    mut puffs: ResMut<Puffs>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut flying: Query<(Entity, &mut Puff)>,
    mut sheets: Query<(&Book, &Mesh3d, &mut Visibility)>,
) {
    let dt = if play.is_some_and(|p| p.paused) { 0.0 } else { time.delta_secs().min(0.1) };
    let mut cards = std::mem::take(&mut puffs.cards);
    puffs.clock += dt;
    let (_, near) = facing();
    let eye = Vec3::from_array(sim::cutaway::EYE_OFFSET).normalize();
    // How much lower on the screen a metre nearer to you is, as a picture counts it.
    let down = eye.y;
    for (e, mut p) in &mut flying {
        p.age += dt;
        if p.age < 0.0 {
            continue;
        }
        let t = p.age / p.life;
        if t >= 1.0 {
            commands.entity(e).despawn();
            continue;
        }
        // It starts fast and the air stops it.
        let mut at = p.at + p.vel * ((1.0 - (-1.6 * p.age).exp()) / 1.6);
        let half = p.size.0 + (p.size.1 - p.size.0) * (1.0 - (1.0 - t).powi(2));
        let (cell, foot, fade) = match p.book {
            // The frames are closer together at first (blast in puffs.py).
            Book::Blast => {
                let skirt = 0.10 + 0.74 * (1.0 - (-3.2 * p.age).exp());
                at += near * (skirt * half);
                (29.0 * ((p.age - 0.02).max(0.0) / 2.35).powf(1.0 / 1.55), 0.5 * (1.0 + BLAST_FOOT - skirt * down), 1.0)
            }
            Book::Smoke => ((p.seed % 4) as f32 * 8.0 + 7.0 * t, 0.5, smooth(t, 0.0, 0.06)),
            Book::Flame => (p.age * 12.0 % 16.0, 0.02, 1.0 - t),
        };
        cards.push(Card {
            book: p.book,
            at,
            half,
            foot,
            cell,
            tint: with(p.tint, p.thick * fade),
            flip: p.seed / 4 % 2 == 1,
        });
    }
    let far = |c: &Card| c.at.dot(near) + 0.02 * c.at.dot(eye);
    cards.sort_by(|a, b| far(a).total_cmp(&far(b)));
    if cards.len() > MOST {
        cards.drain(..cards.len() - MOST);
    }
    for (book, mesh, mut vis) in &mut sheets {
        let any = cards.iter().any(|c| c.book == *book);
        vis.set_if_neq(if any { Visibility::Inherited } else { Visibility::Hidden });
        if any {
            if let Some(mut m) = meshes.get_mut(&mesh.0) {
                *m = lay(*book, &cards);
            }
        }
    }
    cards.clear();
    puffs.cards = cards;
}

/// The cards of one book as one mesh, the farthest first.
fn lay(book: Book, cards: &[Card]) -> Mesh {
    let (right, _) = facing();
    let up = Vec3::Y * taller();
    let (cols, rows) = book.grid();
    let mut pos: Vec<[f32; 3]> = Vec::new();
    let mut uv: Vec<[f32; 2]> = Vec::new();
    let mut col: Vec<[f32; 4]> = Vec::new();
    let mut idx: Vec<u16> = Vec::new();
    for c in cards.iter().filter(|c| c.book == book) {
        let i = c.cell.max(0.0) as usize;
        let f = c.cell.max(0.0).fract();
        let last = match book {
            Book::Smoke => i / cols * cols + cols - 1,
            Book::Blast | Book::Flame => cols * rows - 1,
        };
        let next = if i < last { i + 1 } else if book == Book::Flame { 0 } else { last };
        // One frame fades out under the next one fading in.
        for (cell, weight) in [(i.min(last), 1.0 - f * f), (next, f)] {
            let a = c.tint[3] * weight;
            if a < 0.004 {
                continue;
            }
            let n = pos.len() as u16;
            let (x, y) = ((cell % cols) as f32, (cell / cols) as f32);
            for (u, v) in [(0.0f32, 0.0f32), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)] {
                pos.push((c.at + right * (c.half * (2.0 * u - 1.0)) + up * (c.half * 2.0 * (v - c.foot))).to_array());
                let u = if c.flip { 1.0 - u } else { u };
                uv.push([(x + u) / cols as f32, (y + 1.0 - v) / rows as f32]);
                col.push([c.tint[0], c.tint[1], c.tint[2], a]);
            }
            idx.extend([n, n + 1, n + 2, n, n + 2, n + 3]);
        }
    }
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; pos.len()])
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, col)
        .with_inserted_indices(Indices::U16(idx))
}

/// The hottest fire in its picture is this bright.
const GLOW: f32 = 9.0;

/// How fire looks at a heat from 0 to 1, in linear light, against GLOW.
fn fire(h: f32) -> [f32; 3] {
    const RAMP: [(f32, [f32; 3]); 6] = [
        (0.00, [0.0, 0.0, 0.0]),
        (0.16, [0.020, 0.002, 0.0]),
        (0.38, [0.16, 0.026, 0.002]),
        (0.62, [0.44, 0.135, 0.018]),
        (0.82, [0.80, 0.40, 0.085]),
        (1.00, [1.0, 0.78, 0.36]),
    ];
    let i = RAMP.partition_point(|r| r.0 < h).clamp(1, RAMP.len() - 1);
    let (a, b) = (RAMP[i - 1], RAMP[i]);
    mix(a.1, b.1, ((h - a.0) / (b.0 - a.0)).clamp(0.0, 1.0))
}

/// A book's picture, grey and as thick as it is, and its glow at half the size.
fn pictures(book: Book) -> Option<(Image, Option<Image>)> {
    let path = sim::model::path(book.file());
    let bytes = std::fs::read(&path).map_err(|e| warn!("{}: {e}", path.display())).ok()?;
    let img = Image::from_buffer(&bytes, ImageType::Extension("jpg"), CompressedImageFormats::NONE, true, ImageSampler::Default, RenderAssetUsages::MAIN_WORLD)
        .map_err(|e| warn!("{}: {e}", path.display()))
        .ok()?;
    let (w, h) = (img.width() as usize, img.height() as usize);
    let (cols, rows) = book.grid();
    let mut data = img.data?;
    if data.len() != w * h * 4 || !w.is_multiple_of(cols * 16) || w / cols != h / rows {
        warn!("{} is {w} by {h}", path.display());
        return None;
    }
    let half = halved(w, &data);
    let glow = (book != Book::Smoke).then(|| {
        let to = |v: f32| (Color::linear_rgb(v, v, v).to_srgba().red * 255.0 + 0.5) as u8;
        // It is laid on as thick as the smoke is.
        let lit = half.chunks_exact(4).flat_map(|p| {
            let hot = f32::from(p[2]) / f32::from(p[1]).max(24.0);
            let c = fire(hot.min(1.0));
            [to(c[0]), to(c[1]), to(c[2]), 255]
        });
        image(w / 2, h / 2, lit.collect())
    });
    let (mut w, mut h) = (w, h);
    if cfg!(target_os = "android") {
        data = half;
        (w, h) = (w / 2, h / 2);
    }
    for p in data.chunks_exact_mut(4) {
        let (light, thick) = (p[0], p[1]);
        // JPEG leaves a little dust in the empty places.
        p.copy_from_slice(&[light, light, light, thick.saturating_sub(5)]);
    }
    Some((image(w, h, data), glow))
}

fn halved(w: usize, from: &[u8]) -> Vec<u8> {
    let row = w * 4;
    let mut out = Vec::with_capacity(from.len() / 4);
    for pair in from.chunks_exact(row * 2) {
        for x in 0..w / 2 {
            for c in 0..4 {
                let k = x * 8 + c;
                let sum: u16 = [k, k + 4, k + row, k + row + 4].iter().map(|&i| u16::from(pair[i])).sum();
                out.push(((sum + 2) / 4) as u8);
            }
        }
    }
    out
}

/// With enough smaller ones for a fire at the far end of the street.
fn image(w: usize, h: usize, mut data: Vec<u8>) -> Image {
    let (mut s, mut at, mut levels) = (w, 0, 1);
    while levels < 4 {
        let next = halved(s, &data[at..]);
        at = data.len();
        data.extend_from_slice(&next);
        s /= 2;
        levels += 1;
    }
    let mut image = Image::new_uninit(
        Extent3d { width: w as u32, height: h as u32, depth_or_array_layers: 1 },
        TextureDimension::D2,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.texture_descriptor.mip_level_count = levels;
    image.data = Some(data);
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor::linear());
    image
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_book_has_its_pictures() {
        for book in Book::ALL {
            let (picture, heat) = pictures(book).unwrap_or_else(|| panic!("{book:?}"));
            let thick: Vec<u8> = picture.data.as_ref().unwrap().chunks_exact(4).take((picture.width() * picture.height()) as usize).map(|p| p[3]).collect();
            assert!(thick.iter().any(|&a| a > 200), "{book:?} has something in it");
            assert_eq!(heat.is_some(), book != Book::Smoke);
            // A frame keeps clear of its neighbours, or they would show at its edges.
            let (w, size) = (picture.width() as usize, picture.width() as usize / book.grid().0);
            for (i, a) in thick.iter().enumerate() {
                let (x, y) = (i % w % size, i / w % size);
                assert!(x > 0 && y > 0 && x < size - 1 && y < size - 1 || *a < 24, "{book:?} runs over at {},{}", i % w, i / w);
            }
        }
    }

    #[test]
    fn a_fire_and_its_smoke_stand_where_they_burn() {
        let mut p = Puffs::default();
        let at = Vec3::new(40.0, 1.2, -30.0);
        p.fire(at, 1.4, 3);
        p.column(at, 1.0, 8.0, SOOT, 3);
        p.cloud(at, 6.0, 20.0, false, 9);
        for book in [Book::Smoke, Book::Flame] {
            let m = lay(book, &p.cards);
            let pos = m.attribute(Mesh::ATTRIBUTE_POSITION).and_then(|a| a.as_float3()).unwrap();
            assert!(!pos.is_empty());
            for v in pos {
                let v = Vec3::from_array(*v);
                assert!(v.is_finite() && v.distance(at) < 18.0, "{v} is a long way from {at}");
            }
            let col = m.attribute(Mesh::ATTRIBUTE_COLOR).unwrap();
            assert_eq!(col.len(), pos.len());
        }
        assert!(p.cards.iter().all(|c| c.cell < 32.0 && (0.0..=1.0).contains(&c.tint[3])));
    }

    #[test]
    fn fire_goes_from_red_to_nearly_white() {
        assert_eq!(fire(0.0), [0.0; 3]);
        let mut last = [0.0; 3];
        for i in 1..=50 {
            let c = fire(i as f32 / 50.0);
            assert!(c[0] >= c[1] && c[1] >= c[2], "{c:?}");
            assert!((0..3).all(|k| c[k] >= last[k] && c[k] <= 1.0));
            last = c;
        }
    }
}
