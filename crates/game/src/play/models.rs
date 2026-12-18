//! The models from `tools/models/` on screen: their shapes, and their pictures.
//!
//! Each model comes with two pictures, its colours and a mask (where snow lies,
//! how open each place is, how worn or, on a car, where its paint is; on people,
//! which cloth takes a dye). They are mixed here into the one the weather, a fire
//! or a wardrobe calls for, so nothing needs a shader of its own: a vehicle under
//! snow, the same one in summer, the same one burnt out, one down jacket in five
//! colours. A picture is made the first time it is about, on another thread.

use std::collections::HashMap;

use bevy::{
    asset::RenderAssetUsages,
    image::{CompressedImageFormats, ImageSampler, ImageSamplerDescriptor, ImageType},
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension},
    tasks::{block_on, poll_once, AsyncComputeTaskPool, Task},
};
use sim::{arsenal::VehicleKind, model::Model, survival::BarricadeKind};

use super::blocks::Packing;

/// What a model has been through.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wear {
    Whole,
    Burnt,
    /// A car in this colour (sRGB).
    Painted([u8; 3]),
    /// Indoors and out alike: no snow. The coat and the trousers take these
    /// colours (sRGB), where the model has cloth to dye.
    Dyed([u8; 3], [u8; 3]),
}

/// A gun, or anything else with its own colours only.
pub const PLAIN: Wear = Wear::Dyed(NEUTRAL, NEUTRAL);
/// The grey that dyed cloth and paint have in their pictures (tools/models/surfaces.py).
const NEUTRAL: [u8; 3] = [0xa0; 3];
/// What stands at the kerb (sim::scene::Stand).
pub const CARS: [&str; 6] = ["sedan", "suv", "van", "trike", "covered", "bins"];
/// What there is only one or two of in the town (sim::scene::Landmark).
pub const LANDMARKS: [&str; 6] = ["topiary", "pushkin", "bag", "mother", "goods_arch", "hovercraft"];
/// What people put in the street, and what flies over it (tools/models/street.py).
pub const PROPS: [&str; 17] = [
    "sandbags", "gate", "barrel", "concrete", "trench", "dugout", "wire", "quad", "fpv", "lancet", "crate", "pack", "grenade", "stall", "loose_track", "road_wheel",
    "tyre",
];

/// What lies beside a vehicle that has lost a wheel.
pub fn wheel_of(kind: VehicleKind) -> &'static str {
    if sim::armour::shape(kind).wheels {
        "tyre"
    } else {
        "road_wheel"
    }
}

/// The model of a barricade, and how it is turned: a car lies across the street.
pub fn barricade(kind: BarricadeKind) -> (&'static str, Wear, f32) {
    let model = match kind {
        BarricadeKind::Sandbag => "sandbags",
        BarricadeKind::IronGate => "gate",
        BarricadeKind::FireBarrel => "barrel",
        BarricadeKind::DeadCar => return ("sedan", Wear::Burnt, std::f32::consts::FRAC_PI_2),
        BarricadeKind::Concrete => "concrete",
        BarricadeKind::Trench => "trench",
        BarricadeKind::TarpDugout => "dugout",
        BarricadeKind::BarbedWire => "wire",
    };
    (model, Wear::Whole, 0.0)
}

struct Skin {
    material: Handle<StandardMaterial>,
    asked: bool,
}

#[derive(Default)]
pub struct Kind {
    meshes: HashMap<String, Handle<Mesh>>,
    skins: HashMap<Wear, Skin>,
}

#[derive(Resource, Default)]
pub struct Models {
    kinds: HashMap<String, Kind>,
    /// The people's shapes, for the poses (`people`).
    pub bodies: HashMap<&'static str, Model>,
    snow: bool,
    jobs: Vec<(String, Wear, bool, Task<Option<Image>>)>,
    /// Wait for a picture rather than draw a plain vehicle meanwhile (--shots).
    wait: bool,
    packing: Packing,
}

/// How often a picture is halved. A phone shows a vehicle about 250 pixels long
/// and a man 60: half of what the desktop has will do.
const HALVED: u32 = if cfg!(target_os = "android") { 1 } else { 0 };
/// No smaller than this.
const SMALLEST: usize = 128;

impl Models {
    pub fn load(meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>, wait: bool, packing: Packing) -> Models {
        let mut out = Models { wait, packing, snow: true, ..default() };
        for kind in VehicleKind::ALL {
            out.add(kind.key(), meshes);
            out.paint(kind.key(), Wear::Whole, materials);
            out.paint(kind.key(), Wear::Burnt, materials);
        }
        for name in CARS {
            out.add(name, meshes);
        }
        for name in PROPS.into_iter().chain(LANDMARKS) {
            out.add(name, meshes);
            out.paint(name, Wear::Whole, materials);
        }
        for name in ["sedan", "road_wheel", "tyre"] {
            out.paint(name, Wear::Burnt, materials);
        }
        for name in super::people::HELD {
            out.add(name, meshes);
            out.paint(name, PLAIN, materials);
            out.ask(name, PLAIN);
        }
        for name in super::people::BODIES {
            match Model::load(name) {
                Ok(m) => _ = out.bodies.insert(name, m),
                Err(e) => error!("no model: {e}"),
            }
        }
        out
    }

    fn add(&mut self, name: &str, meshes: &mut Assets<Mesh>) {
        match Model::load(name) {
            Ok(m) => {
                let shapes = m.groups.iter().map(|g| (g.name.clone(), meshes.add(mesh(g)))).collect();
                self.kinds.entry(name.to_owned()).or_default().meshes = shapes;
            }
            Err(e) => error!("no model: {e}"),
        }
    }

    /// Set up a skin. Its picture comes with `ask`.
    pub fn paint(&mut self, name: &str, wear: Wear, materials: &mut Assets<StandardMaterial>) -> Handle<StandardMaterial> {
        let (colour, rough) = match wear {
            Wear::Whole => (Color::srgb(0.40, 0.42, 0.36), 0.82),
            Wear::Burnt => (Color::srgb(0.14, 0.13, 0.12), 0.82),
            Wear::Painted([r, g, b]) => (Color::srgb_u8(r / 4 * 3, g / 4 * 3, b / 4 * 3), 0.42),
            Wear::Dyed([r, g, b], _) => (Color::srgb_u8(r / 2, g / 2, b / 2), 0.90),
        };
        let skins = &mut self.kinds.entry(name.to_owned()).or_default().skins;
        let skin = skins.entry(wear).or_insert_with(|| Skin {
            material: materials.add(StandardMaterial {
                base_color: colour,
                perceptual_roughness: rough,
                // Lacquer takes a little of the sky; everything else is dull.
                reflectance: if matches!(wear, Wear::Painted(_)) { 0.5 } else { 0.28 },
                ..default()
            }),
            asked: false,
        });
        skin.material.clone()
    }

    /// A vehicle's hull, turret and skin.
    pub fn vehicle(&self, kind: VehicleKind, wear: Wear) -> Option<(&Handle<Mesh>, &Handle<Mesh>, &Handle<StandardMaterial>)> {
        let k = kind.key();
        Some((self.mesh(k, "hull")?, self.mesh(k, "turret")?, self.skin(k, wear)?))
    }

    /// Something in one piece, as it stands in the street.
    pub fn prop(&self, name: &str, wear: Wear) -> Option<(Handle<Mesh>, Handle<StandardMaterial>)> {
        Some((self.mesh(name, "body")?.clone(), self.skin(name, wear)?.clone()))
    }

    /// Whether snow lies.
    pub fn winter(&self) -> bool {
        self.snow
    }

    pub fn mesh(&self, name: &str, group: &str) -> Option<&Handle<Mesh>> {
        self.kinds.get(name)?.meshes.get(group)
    }

    pub fn skin(&self, name: &str, wear: Wear) -> Option<&Handle<StandardMaterial>> {
        Some(&self.kinds.get(name)?.skins.get(&wear)?.material)
    }

    pub fn ask(&mut self, name: &str, wear: Wear) {
        let snow = self.snow;
        let Some(skin) = self.kinds.get_mut(name).and_then(|k| k.skins.get_mut(&wear)) else { return };
        if std::mem::replace(&mut skin.asked, true) {
            return;
        }
        let (file, how) = (name.to_owned(), self.packing);
        let task = AsyncComputeTaskPool::get().spawn(async move { picture(&file, wear, snow, how) });
        self.jobs.push((name.to_owned(), wear, snow, task));
    }
}

fn mesh(g: &sim::model::Group) -> Mesh {
    shape(g.pos.clone(), g.nor.clone(), g.uv.clone(), g.idx.clone())
}

pub fn shape(pos: Vec<[f32; 3]>, nor: Vec<[f32; 3]>, uv: Vec<[f32; 2]>, idx: Vec<u16>) -> Mesh {
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, nor)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
        .with_inserted_indices(Indices::U16(idx))
}

/// Something at the kerb, as drawn.
#[derive(Component)]
pub struct Parked {
    at: sim::geom::P2,
    floor: f32,
    model: &'static str,
    wear: Wear,
    snow: Option<Entity>,
    /// When it burnt.
    burnt: Option<f64>,
}

/// Put out everything that stands at the kerb and the landmarks, their snow on them.
/// `also` marks the entities for the next time the town is drawn.
pub fn park(
    commands: &mut Commands,
    scene: &sim::scene::Scene,
    surface: &super::snow::Surface,
    models: &mut Models,
    materials: &mut Assets<StandardMaterial>,
    winter: bool,
    also: impl Bundle + Copy,
) {
    let turned = |dir: sim::geom::P2| Quat::from_rotation_y(dir.x.atan2(-dir.y));
    for l in &scene.landmarks {
        models.ask(l.model, Wear::Whole);
        let Some((body, skin)) = models.prop(l.model, Wear::Whole) else { continue };
        let at = Transform::from_xyz(l.at.x, l.up, -l.at.y).with_rotation(turned(l.dir));
        commands.spawn((Mesh3d(body), MeshMaterial3d(skin.clone()), at, also));
        if let Some(snow) = models.mesh(l.model, "snow").filter(|_| winter) {
            commands.spawn((Mesh3d(snow.clone()), MeshMaterial3d(skin), at, also));
        }
    }
    for s in &scene.stands {
        let wear = Wear::Painted([s.paint.r, s.paint.g, s.paint.b].map(|v| (v * 255.0 + 0.5) as u8));
        let skin = models.paint(s.model, wear, materials);
        models.paint(s.model, Wear::Burnt, materials);
        models.ask(s.model, wear);
        let Some(body) = models.mesh(s.model, "body").cloned() else { continue };
        // On its wheels in the street, whatever snow is ploughed up between them.
        let floor = [(0.72, 1.25), (-0.72, 1.25), (0.72, -1.25), (-0.72, -1.25)]
            .map(|(x, z)| surface.at(s.at.add(s.dir.right().mul(x)).add(s.dir.mul(z))))
            .into_iter()
            .fold(f32::MAX, f32::min)
            .max(0.0);
        let at = Transform::from_xyz(s.at.x, floor, -s.at.y).with_rotation(turned(s.dir));
        let lies = models.mesh(s.model, "snow").filter(|_| winter && s.snowed).cloned();
        let snow = lies.map(|m| commands.spawn((Mesh3d(m), MeshMaterial3d(skin.clone()), at, also)).id());
        commands.spawn((Mesh3d(body), MeshMaterial3d(skin), at, Parked { at: s.at, floor, model: s.model, wear, snow, burnt: None }, also));
    }
}

/// A shell that lands by a car burns it out.
pub fn scorch(
    mut commands: Commands,
    mut models: ResMut<Models>,
    play: Option<Res<super::PlayState>>,
    mut parked: ParamSet<(Query<(), Added<Parked>>, Query<(&mut Parked, &mut MeshMaterial3d<StandardMaterial>, &mut Transform)>)>,
    mut seen: Local<(Option<u32>, f64)>,
) {
    let Some(play) = play else { return };
    let (craters, now) = (&play.sim.craters, play.sim.sim_time);
    let newest = craters.last().map(|c| c.id);
    // Nothing has come down, the cars are the same ones, and so is the game.
    if newest == seen.0 && parked.p0().is_empty() && now >= seen.1 && now - seen.1 < 2.0 {
        return;
    }
    *seen = (newest, now);
    for (mut p, mut skin, mut tf) in &mut parked.p1() {
        let hit = craters.iter().any(|c| c.at.dist(p.at) < c.radius + 1.4);
        let was = p.burnt.is_some_and(|t| now >= t);
        if (hit || was) == p.burnt.is_some() {
            continue;
        }
        p.burnt = hit.then_some(now);
        let wear = if hit { Wear::Burnt } else { p.wear };
        models.ask(p.model, wear);
        if let Some(s) = models.skin(p.model, wear) {
            skin.0 = s.clone();
        }
        // Its tyres are gone.
        tf.translation.y = p.floor - if hit { 0.09 } else { 0.0 };
        if let Some(snow) = p.snow {
            commands.entity(snow).insert(if hit { Visibility::Hidden } else { Visibility::Inherited });
        }
    }
}

/// Ask for the pictures of whatever is in the street, and hang up the ones that
/// are done. Snow coming or going asks for them all again.
pub fn supply(
    mut models: ResMut<Models>,
    play: Option<Res<super::PlayState>>,
    clock: Res<crate::Clock>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let Some(play) = play else { return };
    let snow = sim::look::Season::at(clock.hour).snow != sim::look::SnowCover::None;
    if snow != models.snow {
        models.snow = snow;
        for (wear, skin) in models.kinds.values_mut().flat_map(|k| &mut k.skins) {
            skin.asked &= matches!(wear, Wear::Dyed(..));
        }
        for (name, wear) in models.kinds.iter().flat_map(|(n, k)| k.skins.keys().map(move |w| (n.clone(), *w))).collect::<Vec<_>>() {
            if matches!(wear, Wear::Painted(_)) || LANDMARKS.contains(&name.as_str()) {
                models.ask(&name, wear);
            }
        }
    }
    for t in &play.sim.tanks {
        models.ask(t.kind.key(), Wear::Whole);
    }
    for w in &play.sim.wrecks {
        if w.ending == sim::armour::Ending::Left {
            models.ask(w.kind.key(), Wear::Whole);
        } else {
            models.ask(w.kind.key(), Wear::Burnt);
            models.ask(wheel_of(w.kind), Wear::Burnt);
        }
    }
    for b in &play.sim.barricades {
        let (model, wear, _) = barricade(b.kind);
        models.ask(model, wear);
    }
    let s = &play.sim;
    for (about, model) in [
        (s.drone.active, "quad"),
        (s.fpv.is_some() || s.friendly_fpv.is_some(), "fpv"),
        (s.lancet.is_some(), "lancet"),
        (s.caches.iter().any(|c| !c.collected), "crate"),
        (s.drops.iter().any(|d| !d.taken), "pack"),
        (!s.grenades.is_empty(), "grenade"),
        (s.market_trading(), "stall"),
        (s.tanks.iter().any(|t| t.hurt.track), "loose_track"),
        (s.tanks.iter().any(|t| t.hurt.track), "tyre"),
    ] {
        if about {
            models.ask(model, Wear::Whole);
        }
    }
    let (wait, snow) = (models.wait, models.snow);
    let mut i = 0;
    while i < models.jobs.len() {
        let done = if wait { Some(block_on(&mut models.jobs[i].3)) } else { block_on(poll_once(&mut models.jobs[i].3)) };
        let Some(image) = done else {
            i += 1;
            continue;
        };
        let (name, wear, was_snow, _) = models.jobs.swap_remove(i);
        // The weather turned while it was being made.
        if was_snow != snow && !matches!(wear, Wear::Dyed(..)) {
            continue;
        }
        if let (Some(image), Some(skin)) = (image, models.skin(&name, wear)) {
            if let Some(mut m) = materials.get_mut(skin) {
                m.base_color = Color::WHITE;
                m.base_color_texture = Some(images.add(image));
            }
        }
    }
}

/// A square picture out of assets/models (or beside it), as red, green, blue and one more
/// byte a pixel.
pub(crate) fn jpeg(file: &str) -> Option<(usize, Vec<u8>)> {
    let p = sim::model::path(file);
    let bytes = std::fs::read(&p).map_err(|e| warn!("{}: {e}", p.display())).ok()?;
    let img = Image::from_buffer(&bytes, ImageType::Extension("jpg"), CompressedImageFormats::NONE, true, ImageSampler::Default, RenderAssetUsages::MAIN_WORLD)
        .map_err(|e| warn!("{}: {e}", p.display()))
        .ok()?;
    let size = img.width() as usize;
    let data = img.data?;
    (data.len() == size * size * 4 && size.is_multiple_of(64)).then_some((size, data))
}

/// A quarter of the picture, each pixel the middle of four.
fn halve(size: usize, from: &[u8]) -> Vec<u8> {
    let half = size / 2;
    let mut out = Vec::with_capacity(half * half * 4);
    for y in 0..half {
        for x in 0..half {
            let k = (y * 2 * size + x * 2) * 4;
            for c in 0..4 {
                let a = |i: usize| u16::from(from[i]);
                out.push(((a(k + c) + a(k + 4 + c) + a(k + size * 4 + c) + a(k + size * 4 + 4 + c) + 2) / 4) as u8);
            }
        }
    }
    out
}

fn picture(name: &str, wear: Wear, snow: bool, how: Packing) -> Option<Image> {
    let (mut size, mut colour) = jpeg(&format!("{name}.jpg"))?;
    let (mut msize, mut mask) = jpeg(&format!("{name}.mask.jpg"))?;
    // Soot hides the small print.
    let largest = (size >> (HALVED + u32::from(wear == Wear::Burnt))).max(SMALLEST);
    while size > largest {
        colour = halve(size, &colour);
        size /= 2;
    }
    while msize > size {
        mask = halve(msize, &mask);
        msize /= 2;
    }
    let step = size / msize;
    let dye = Dye::new(wear);
    let car = CARS.contains(&name);
    for y in 0..size {
        for x in 0..size {
            let k = (y * size + x) * 4;
            // The mask is the smaller picture; blend between its pixels.
            let (fx, fy) = ((x as f32 + 0.5) / step as f32 - 0.5, (y as f32 + 0.5) / step as f32 - 0.5);
            let (x0, y0) = (fx.floor().max(0.0), fy.floor().max(0.0));
            let (tx, ty) = ((fx - x0).clamp(0.0, 1.0), (fy - y0).clamp(0.0, 1.0));
            let (x0, y0) = (x0 as usize, y0 as usize);
            let (x1, y1) = ((x0 + 1).min(msize - 1), (y0 + 1).min(msize - 1));
            let m = |c: usize| {
                let a = |x: usize, y: usize| f32::from(mask[(y * msize + x) * 4 + c]);
                ((a(x0, y0) * (1.0 - tx) + a(x1, y0) * tx) * (1.0 - ty) + (a(x0, y1) * (1.0 - tx) + a(x1, y1) * tx) * ty) / 255.0
            };
            if let (Wear::Dyed(..), Some(dye)) = (wear, &dye) {
                let (coat, trousers) = (m(0), m(1));
                for i in 0..3 {
                    colour[k + i] = dye.mix(colour[k + i], i, coat, trousers);
                }
                colour[k + 3] = 255;
                continue;
            }
            let (lies, open, third) = (m(0), m(1), m(2));
            // A car has paint where this is over a half, and how far over tells its
            // patches apart; on anything else it is all of it how worn the place is.
            let (paint, worn) = if car { ((third / 0.42).min(1.0), if third > 0.42 { (third - 0.5) * 2.0 } else { 0.5 }) } else { (0.0, third) };
            let mut c = [0.0f32; 3];
            for (i, v) in c.iter_mut().enumerate() {
                let own = dye.as_ref().map_or(colour[k + i], |d| d.mix(colour[k + i], i, paint, 0.0));
                *v = f32::from(own) / 255.0;
            }
            if wear == Wear::Burnt {
                c = burnt(c, lies, open, worn, if car { paint } else { 1.0 });
            }
            if snow {
                // A wreck has burnt its snow off; a little has come down since.
                let s = lies * if wear == Wear::Burnt { 0.30 } else { 1.0 };
                let white = [0.86, 0.90, 0.95];
                for i in 0..3 {
                    c[i] += (white[i] * (0.72 + 0.28 * open) - c[i]) * s;
                }
            }
            for i in 0..3 {
                colour[k + i] = (c[i] * 255.0 + 0.5).clamp(0.0, 255.0) as u8;
            }
            colour[k + 3] = 255;
        }
    }
    // Every smaller one from the last, each packed for the card.
    let mut data = how.pack(size, &colour);
    let (mut s, mut levels) = (size, 1);
    while s > 1 {
        colour = halve(s, &colour);
        s /= 2;
        data.extend(how.pack(s, &colour));
        levels += 1;
    }
    let mut image = Image::new_uninit(
        Extent3d { width: size as u32, height: size as u32, depth_or_array_layers: 1 },
        TextureDimension::D2,
        how.format(),
        RenderAssetUsages::RENDER_WORLD,
    );
    image.texture_descriptor.mip_level_count = levels;
    image.data = Some(data);
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor { anisotropy_clamp: 4, ..ImageSamplerDescriptor::linear() });
    Some(image)
}

/// Cloth is drawn in one grey and takes its colour here, in linear light.
struct Dye {
    light: [f32; 256],
    coat: [f32; 3],
    trousers: [f32; 3],
}

impl Dye {
    fn new(wear: Wear) -> Option<Dye> {
        let (coat, trousers) = match wear {
            Wear::Dyed(coat, trousers) => (coat, trousers),
            Wear::Painted(c) => (c, NEUTRAL),
            Wear::Whole | Wear::Burnt => return None,
        };
        let light = std::array::from_fn(|i| Color::srgb_u8(i as u8, 0, 0).to_linear().red);
        let times = |c: [u8; 3]| std::array::from_fn(|i| light[c[i] as usize] / light[NEUTRAL[i] as usize]);
        Some(Dye { light, coat: times(coat), trousers: times(trousers) })
    }

    fn mix(&self, was: u8, channel: usize, coat: f32, trousers: f32) -> u8 {
        let k = 1.0 + (self.coat[channel] - 1.0) * coat + (self.trousers[channel] - 1.0) * trousers;
        let v = (self.light[was as usize] * k.max(0.0)).min(1.0);
        // Back from light to the picture's scale.
        self.light.partition_point(|&l| l < v).min(255) as u8
    }
}

/// Steel after a fire. The paint is gone: what it stood on has rusted, the same
/// red-brown all over, pale with ash where it lies flat, black with soot in the
/// hollows and in broad smears. `lies` is how flat and open a place is, `worn`
/// wanders slowly over the model, `steel` tells painted steel from glass and rubber.
fn burnt(c: [f32; 3], lies: f32, open: f32, worn: f32, steel: f32) -> [f32; 3] {
    let grey = (c[0] + c[1] + c[2]) / 3.0;
    let smooth = |v: f32, a: f32, b: f32| {
        let t = ((v - a) / (b - a)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    let rust = [0.385, 0.285, 0.225];
    let ash = [0.500, 0.478, 0.455];
    let soot = [0.165, 0.152, 0.146];
    let pale = (0.20 + 0.55 * lies) * smooth(worn, 0.62, 0.22) * open;
    let smear = 0.80 * smooth(worn, 0.46, 0.86) + 0.24 * (1.0 - open);
    // What was black stays black: rubber and the mouths of things, and on a car all
    // that was not painted steel, its empty windows first.
    let black = 0.24 + 0.76 * smooth(grey, 0.10, 0.24).min(steel);
    std::array::from_fn(|i| {
        let v = rust[i] + (ash[i] - rust[i]) * pale;
        let v = v + (soot[i] - v) * smear.min(1.0);
        // The shapes of the old picture stay, faintly: seams, bolts, chipped edges.
        (v + (grey.min(0.6) - 0.30) * 0.22) * (0.34 + 0.66 * open) * black
    })
}

#[cfg(test)]
mod tests {
    use super::super::{puffs, skin};
    use super::*;

    /// That two queries of one system get in each other's way comes out only when
    /// the game starts, so start these.
    #[test]
    fn no_system_is_in_its_own_way() {
        let mut world = World::new();
        IntoSystem::into_system(supply).initialize(&mut world);
        IntoSystem::into_system(scorch).initialize(&mut world);
        IntoSystem::into_system(puffs::draw).initialize(&mut world);
        IntoSystem::into_system(skin::setup).initialize(&mut world);
        IntoSystem::into_system(skin::apply).initialize(&mut world);
    }
}
