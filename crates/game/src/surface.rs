//! What the town is drawn with: one material for every wall, street, roof and snow
//! bank, and the pictures it lays on them (assets/surfaces, assets/shaders/town.wesl).
//!
//! Which surface a face has, how worn it is and how much snow lies on it are in the
//! mesh (sim::surface::Pen, drawn by sim::scene and sim::facade). Here the pictures
//! are read, turned into what the graphics card wants (their relief into slopes, every
//! size down to one pixel, blocks of four by four) and handed to the shader. That runs
//! on other threads; until it is done the town is drawn in its plain colours.

use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor},
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::{AsBindGroup, Extent3d, ShaderType, TextureDimension, TextureFormat, TextureViewDescriptor, TextureViewDimension},
    shader::ShaderRef,
    tasks::{block_on, poll_once, AsyncComputeTaskPool, Task},
};
use sim::{
    look::{Palette, Season, SnowCover},
    surface::Surface,
};

use crate::{
    boards,
    play::{blocks::Packing, models},
};

pub type TownMaterial = ExtendedMaterial<StandardMaterial, Surfaces>;

/// The numbers the shader needs (`Table` in town.wesl, which says what each is).
#[derive(Clone, Debug, Default, Reflect, ShaderType)]
pub struct Table {
    snow: Vec4,
    field: Vec4,
    packed: Vec4,
    dirt: Vec4,
    road: Vec4,
    glass: Vec4,
    lamp: Vec4,
    cloth: [Vec4; 6],
    river: [Vec4; 4],
    how: Vec4,
    sizes: Vec4,
    layers: [Vec4; 16],
}

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct Surfaces {
    #[uniform(100)]
    pub table: Table,
    #[texture(101, dimension = "2d_array")]
    #[sampler(102)]
    colours: Handle<Image>,
    #[texture(103, dimension = "2d_array")]
    reliefs: Handle<Image>,
    #[texture(104)]
    noise: Handle<Image>,
    #[texture(105)]
    letters: Handle<Image>,
}

impl MaterialExtension for Surfaces {
    fn fragment_shader() -> ShaderRef {
        "shaders/town.wesl".into()
    }
}

/// A phone's screen shows a metre of street in half the pixels, and its memory is
/// shared with everything else: half the size each way.
const HALVED: u32 = if cfg!(target_os = "android") { 1 } else { 0 };

/// One surface's picture and relief, every size of both one after the other.
struct Layer {
    colour: Vec<u8>,
    relief: Vec<u8>,
    size: usize,
    /// The steepest the relief gets: what a full byte of slope stands for.
    steep: f32,
}

/// The pictures on their way in.
#[derive(Resource, Default)]
pub struct Coming {
    layers: Vec<Task<Option<Layer>>>,
    noise: Option<Task<Option<(usize, Vec<u8>)>>>,
    done: Vec<Option<Layer>>,
    noise_done: Option<(usize, Vec<u8>)>,
    letters: Option<Task<Option<boards::Sheet>>>,
    packing: Packing,
    /// Who is waiting for the pictures, and who for the letters.
    material: Option<Handle<TownMaterial>>,
    blank: Option<Handle<TownMaterial>>,
    began: Option<std::time::Instant>,
}

/// Whether the pictures are used. Off draws the town in its plain colours
/// (NORTHEAST_SURFACES=off, to see what they add); "one" looks each up in one place
/// instead of two, as a phone does.
fn wanted() -> (f32, f32) {
    match std::env::var("NORTHEAST_SURFACES").ok().map(|v| v.trim().to_lowercase()).as_deref() {
        Some("off") => (0.0, 0.0),
        Some("one") => (0.0, 1.0),
        Some("two") => (1.0, 1.0),
        _ if cfg!(target_os = "android") => (0.0, 1.0),
        _ => (1.0, 1.0),
    }
}

fn linear(c: sim::look::Rgb) -> Vec3 {
    let c = Color::srgb(c.r, c.g, c.b).to_linear();
    Vec3::new(c.red, c.green, c.blue)
}

/// The colours that come from the palette rather than from the mesh. `palette` is the
/// winter one, with everything in it; what there is of it is up to the season.
fn colours(table: &mut Table, palette: &Palette, season: &Season) {
    let of = |name: &str| linear(palette.get(name));
    // How hard it has frozen: how far the ice flowers climb up the panes.
    let frost = match season.snow {
        SnowCover::Deep => 1.0,
        SnowCover::Patchy => 0.25,
        SnowCover::None => 0.0,
    };
    table.snow = of("snow").extend(season.snow.lies());
    table.field = of("snow_ground").extend(frost);
    table.packed = of("snow_dirty").extend(1.0);
    // Soot, dust and rain on render: browner and darker than what is under it.
    table.dirt = Vec4::new(0.47, 0.42, 0.36, 1.0);
    table.road = linear(palette.seasonal(season).get("asphalt")).extend(1.0);
    table.glass = (of("glass_day") * 0.55).extend(1.0);
    for (cloth, name) in table.cloth.iter_mut().zip(["curtain_green", "curtain_maroon", "tile_cream", "awning_teal", "central_cream", "classical_grey"]) {
        *cloth = of(name).extend(1.0);
    }
    for (c, name) in table.river.iter_mut().zip(["river_water_body", "river_water_overcast", "river_young_ice", "river_floe_gaps"]) {
        *c = of(name).extend(1.0);
    }
}

/// What a lit room behind its curtains sends out: a few tens of candelas a square metre.
/// The last is whether there is power (town.wesl).
const ROOM_LIGHT: Vec4 = Vec4::new(22.0, 14.5, 6.6, 1.0);

/// The town's one material, at first without its pictures.
pub fn setup(palette: &Palette, season: &Season, wait: bool, packing: Packing, materials: &mut Assets<TownMaterial>, images: &mut Assets<Image>) -> (Handle<TownMaterial>, Coming) {
    let (two, use_them) = wanted();
    let mut table = Table { lamp: ROOM_LIGHT, how: Vec4::new(two, 0.0, 0.0, 0.0), sizes: Vec4::ONE, layers: [Vec4::new(1.0, 0.0, 1.0, 1.0); 16], ..default() };
    colours(&mut table, palette, season);
    for s in Surface::PICTURED {
        table.layers[s as usize] = Vec4::new(1.0 / s.metres(), 0.0, s.unit()[0], s.unit()[1]);
    }
    let layers = Surface::PICTURED.len();
    // Nothing to look at yet: middle grey, which leaves the palette's colours alone.
    let grey = array(1, layers, 1, TextureFormat::Rgba8UnormSrgb, [188, 188, 188, 255].repeat(layers));
    let flat = array(1, layers, 1, TextureFormat::Rgba8Unorm, [128, 128, 128, 225].repeat(layers));
    let even = picture(1, 1, TextureFormat::Rgba8Unorm, vec![128; 4]);
    let blank = picture(1, 1, TextureFormat::R8Unorm, vec![0]);
    let handle = materials.add(ExtendedMaterial {
        base: StandardMaterial { perceptual_roughness: 0.9, reflectance: 0.2, ..default() },
        extension: Surfaces { table, colours: images.add(grey), reliefs: images.add(flat), noise: images.add(even), letters: images.add(blank) },
    });
    let pool = AsyncComputeTaskPool::get();
    let mut coming = Coming { letters: Some(pool.spawn(async move { boards::sheet() })), blank: Some(handle.clone()), packing, began: Some(std::time::Instant::now()), ..default() };
    if use_them > 0.0 {
        coming.layers = Surface::PICTURED.iter().map(|&s| pool.spawn(async move { layer(s, packing) })).collect();
        coming.noise = Some(pool.spawn(async move { weather() }));
        coming.done = Surface::PICTURED.iter().map(|_| None).collect();
        coming.material = Some(handle.clone());
    }
    if wait {
        for (i, job) in coming.layers.drain(..).enumerate() {
            coming.done[i] = block_on(job);
        }
        coming.noise_done = coming.noise.take().and_then(block_on);
        if let Some(sheet) = coming.letters.take().and_then(block_on) {
            letter(&handle, sheet, materials, images);
        }
        coming.blank = None;
    }
    (handle, coming)
}

/// Put the words on the shops' boards.
fn letter(handle: &Handle<TownMaterial>, sheet: boards::Sheet, materials: &mut Assets<TownMaterial>, images: &mut Assets<Image>) {
    let mut image = Image::new_uninit(
        Extent3d { width: sheet.size.0, height: sheet.size.1, depth_or_array_layers: 1 },
        TextureDimension::D2,
        TextureFormat::R8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.texture_descriptor.mip_level_count = sheet.levels;
    image.data = Some(sheet.data);
    image.sampler = sampler();
    let image = images.add(image);
    if let Some(mut m) = materials.get_mut(handle) {
        m.extension.letters = image;
        m.extension.table.sizes.z = 1.0 / sheet.size.0 as f32;
        m.extension.table.sizes.w = 1.0 / sheet.size.1 as f32;
    }
}

/// Put the pictures up once the last of them is ready.
pub fn arrive(coming: Option<ResMut<Coming>>, mut materials: ResMut<Assets<TownMaterial>>, mut images: ResMut<Assets<Image>>) {
    let Some(mut coming) = coming.filter(|c| c.material.is_some() || c.blank.is_some()) else { return };
    let coming = &mut *coming;
    if coming.letters.as_ref().is_some_and(|t| t.is_finished()) {
        let sheet = coming.letters.take().and_then(|mut job| block_on(poll_once(&mut job)).flatten());
        match (coming.blank.take(), sheet) {
            (Some(h), Some(sheet)) => letter(&h, sheet, &mut materials, &mut images),
            _ => warn!("no fonts found: the shops' boards will be blank"),
        }
    }
    if coming.material.is_none() {
        return;
    }
    if coming.layers.iter().all(|t| t.is_finished()) && coming.noise.as_ref().is_none_or(|t| t.is_finished()) {
        for (i, mut job) in coming.layers.drain(..).enumerate() {
            coming.done[i] = block_on(poll_once(&mut job)).flatten();
        }
        if let Some(mut job) = coming.noise.take() {
            coming.noise_done = block_on(poll_once(&mut job)).flatten();
        }
    } else {
        return;
    }
    let Some(mut material) = coming.material.take().and_then(|h| materials.get_mut(&h)) else { return };
    let done: Vec<Layer> = coming.done.drain(..).flatten().collect();
    let Some((across, noise)) = coming.noise_done.take() else {
        warn!("the town keeps its plain colours: no picture of the weather");
        return;
    };
    let size = done.first().map_or(0, |l| l.size);
    if done.len() != Surface::PICTURED.len() || done.iter().any(|l| l.size != size) {
        warn!("the town keeps its plain colours: {} of {} pictures", done.len(), Surface::PICTURED.len());
        return;
    }
    let levels = size.ilog2() + 1;
    let (mut colour, mut relief) = (Vec::new(), Vec::new());
    for (l, s) in done.iter().zip(Surface::PICTURED) {
        colour.extend_from_slice(&l.colour);
        relief.extend_from_slice(&l.relief);
        material.extension.table.layers[s as usize].y = l.steep;
    }
    let bytes = colour.len() + relief.len() + noise.len();
    material.extension.colours = images.add(array(size, done.len(), levels, coming.packing.format(), colour));
    material.extension.reliefs = images.add(array(size, done.len(), levels, TextureFormat::Rgba8Unorm, relief));
    material.extension.noise = images.add(picture(across, across.ilog2() + 1, TextureFormat::Rgba8Unorm, noise));
    material.extension.table.sizes.x = size as f32;
    material.extension.table.sizes.y = across as f32;
    material.extension.table.how.y = 1.0;
    info!("the town's surfaces: {} of {size} px, {:.1} MB, in {:?}", done.len(), bytes as f32 / 1.0e6, coming.began.take().map(|t| t.elapsed()).unwrap_or_default());
}

/// New colours when the season turns.
pub fn season(material: &mut TownMaterial, palette: &Palette, season: &Season) {
    colours(&mut material.extension.table, palette, season);
}

/// What the weather and the power station have to do with it: whether there is light in
/// the windows, how wet the streets are, and whether there is any fog to work out.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Weather {
    pub power: bool,
    pub wet: f32,
    pub fog: bool,
}

pub fn weather_now(material: &TownMaterial) -> Weather {
    let t = &material.extension.table;
    Weather { power: t.lamp.w > 0.5, wet: t.how.z, fog: material.base.fog_enabled }
}

pub fn set_weather(material: &mut TownMaterial, w: Weather) {
    let t = &mut material.extension.table;
    t.lamp.w = if w.power { 1.0 } else { 0.0 };
    t.how.z = w.wet;
    material.base.fog_enabled = w.fog;
}

fn sampler() -> ImageSampler {
    ImageSampler::Descriptor(ImageSamplerDescriptor { address_mode_u: ImageAddressMode::Repeat, address_mode_v: ImageAddressMode::Repeat, ..ImageSamplerDescriptor::linear() })
}

fn picture(size: usize, levels: u32, format: TextureFormat, data: Vec<u8>) -> Image {
    array_or_not(size, 1, levels, format, data)
}

fn array(size: usize, layers: usize, levels: u32, format: TextureFormat, data: Vec<u8>) -> Image {
    let mut image = array_or_not(size, layers, levels, format, data);
    image.texture_view_descriptor = Some(TextureViewDescriptor { dimension: Some(TextureViewDimension::D2Array), ..default() });
    image
}

fn array_or_not(size: usize, layers: usize, levels: u32, format: TextureFormat, data: Vec<u8>) -> Image {
    let mut image = Image::new_uninit(
        Extent3d { width: size as u32, height: size as u32, depth_or_array_layers: layers as u32 },
        TextureDimension::D2,
        format,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.texture_descriptor.mip_level_count = levels;
    image.data = Some(data);
    image.sampler = sampler();
    image
}

/// A quarter of the picture, each pixel the middle of four.
fn halve(size: usize, from: &[[f32; 4]]) -> Vec<[f32; 4]> {
    let half = size / 2;
    let mut out = Vec::with_capacity(half * half);
    for y in 0..half {
        for x in 0..half {
            let k = y * 2 * size + x * 2;
            let (a, b, c, d) = (from[k], from[k + 1], from[k + size], from[k + size + 1]);
            out.push(std::array::from_fn(|i| (a[i] + b[i] + c[i] + d[i]) * 0.25));
        }
    }
    out
}

fn byte(v: f32) -> u8 {
    (v * 255.0 + 0.5).clamp(0.0, 255.0) as u8
}

fn open(file: &str) -> Option<(usize, Vec<u8>)> {
    models::jpeg(&format!("../surfaces/{file}"))
}

fn layer(s: Surface, packing: Packing) -> Option<Layer> {
    let name = s.name();
    let (size, colour) = open(&format!("{name}.jpg"))?;
    let (rsize, relief) = open(&format!("{name}.relief.jpg"))?;
    if rsize != size {
        warn!("{name}: the picture is {size} px and its relief {rsize}");
        return None;
    }
    // The middle of four is taken in light, not in the bytes that stand for it, so the
    // picture is as bright from far off as it is close by.
    let light: Vec<f32> = (0..256).map(|v| Color::srgb_u8(v as u8, 0, 0).to_linear().red).collect();
    let mut c: Vec<[f32; 4]> = colour.chunks_exact(4).map(|p| [light[p[0] as usize], light[p[1] as usize], light[p[2] as usize], 1.0]).collect();

    // Its relief as slopes: how far it falls along the picture and down it.
    let h: Vec<f32> = relief.chunks_exact(4).map(|p| f32::from(p[1]) / 255.0).collect();
    let rise = s.depth() / (8.0 * s.metres() / size as f32);
    let at = |x: usize, y: usize| h[(y % size) * size + x % size];
    let mut slopes = Vec::with_capacity(size * size);
    for y in 0..size {
        for x in 0..size {
            let (l, r, u, d) = (x + size - 1, x + 1, y + size - 1, y + 1);
            let dx = (at(r, u) + 2.0 * at(r, y) + at(r, d)) - (at(l, u) + 2.0 * at(l, y) + at(l, d));
            let dy = (at(l, d) + 2.0 * at(x, d) + at(r, d)) - (at(l, u) + 2.0 * at(x, u) + at(r, u));
            slopes.push([-dx * rise, -dy * rise]);
        }
    }
    let mut steeps: Vec<f32> = slopes.iter().step_by(7).map(|s| s[0].abs().max(s[1].abs())).collect();
    steeps.sort_by(f32::total_cmp);
    let steep = steeps[(steeps.len() - 1) * 995 / 1000].clamp(0.02, 2.0);
    let mut r: Vec<[f32; 4]> = slopes
        .iter()
        .zip(relief.chunks_exact(4))
        .zip(&h)
        .map(|((s, p), h)| [(s[0] / steep).clamp(-1.0, 1.0) * 0.5 + 0.5, (s[1] / steep).clamp(-1.0, 1.0) * 0.5 + 0.5, *h, f32::from(p[0]) / 255.0])
        .collect();

    let mut size = size;
    for _ in 0..HALVED {
        (c, r) = (halve(size, &c), halve(size, &r));
        size /= 2;
    }
    let mut out = Layer { colour: Vec::new(), relief: Vec::new(), size, steep };
    let mut now = size;
    loop {
        let shown: Vec<u8> = c
            .iter()
            .flat_map(|p| {
                let s = Color::linear_rgb(p[0], p[1], p[2]).to_srgba();
                [byte(s.red), byte(s.green), byte(s.blue), 255]
            })
            .collect();
        out.colour.extend(packing.pack(now, &shown));
        out.relief.extend(r.iter().flat_map(|p| p.map(byte)));
        if now == 1 {
            return Some(out);
        }
        (c, r) = (halve(now, &c), halve(now, &r));
        now /= 2;
    }
}

/// The noise everything is weathered with: three kinds in one picture, and the streaks
/// in another.
fn weather() -> Option<(usize, Vec<u8>)> {
    let (mut size, three) = open("weather.jpg")?;
    let (other, runs) = open("runs.jpg")?;
    if other != size {
        return None;
    }
    let mut p: Vec<[f32; 4]> = three.chunks_exact(4).zip(runs.chunks_exact(4)).map(|(a, b)| [a[0], a[1], a[2], b[0]].map(|v| f32::from(v) / 255.0)).collect();
    // It is only ever looked at from a little way off.
    p = halve(size, &p);
    size /= 2;
    let mut data = Vec::new();
    let mut now = size;
    loop {
        data.extend(p.iter().flat_map(|p| p.map(byte)));
        if now == 1 {
            return Some((size, data));
        }
        p = halve(now, &p);
        now /= 2;
    }
}

pub fn install(app: &mut App) {
    app.add_plugins(MaterialPlugin::<TownMaterial>::default()).add_systems(Update, arrive);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every surface has its picture and its relief, and laying them on changes neither
    /// how bright nor what colour the town is: the mean of each is one.
    /// The card reads these numbers by where they stand, whatever they are called.
    #[test]
    fn the_shader_reads_the_table_that_is_written() {
        let shader = include_str!("../../../assets/shaders/town.wesl");
        let table = shader.split("struct Table {").nth(1).and_then(|s| s.split('}').next()).unwrap();
        let read: Vec<(&str, &str)> = table
            .lines()
            .map(str::trim)
            .filter(|l| !l.starts_with("//"))
            .filter_map(|l| l.trim_end_matches(',').split_once(": "))
            .collect();
        let bevy::reflect::TypeInfo::Struct(written) = <Table as bevy::reflect::Typed>::type_info() else { panic!() };
        assert_eq!(read.len(), written.field_len());
        for ((name, kind), field) in read.iter().zip(written.iter()) {
            assert_eq!(*name, field.name());
            let long = kind.strip_prefix("array<vec4<f32>, ").and_then(|k| k.strip_suffix('>')).map(|n| n.parse().unwrap());
            let has = field.type_info().and_then(|t| t.as_array().ok()).map(|a| a.capacity());
            assert_eq!(long, has, "{name}: {kind}");
        }
    }

    #[test]
    fn every_surface_has_a_picture_that_leaves_its_colour_alone() {
        for s in Surface::PICTURED {
            let l = layer(s, Packing::Plain).unwrap_or_else(|| panic!("{} has no picture", s.name()));
            assert_eq!(l.size, 1024 >> HALVED, "{}", s.name());
            let last = &l.colour[l.colour.len() - 4..];
            let mean = Color::srgb_u8(last[0], last[1], last[2]).to_linear();
            for v in [mean.red, mean.green, mean.blue] {
                assert!((v * 2.0 - 1.0).abs() < 0.03, "{}: {mean:?}", s.name());
            }
            assert!(l.steep > 0.0 && l.steep <= 2.0, "{}: {}", s.name(), l.steep);
            let levels = (l.size.ilog2() + 1) as usize;
            let pixels: usize = (0..levels).map(|k| (l.size >> k) * (l.size >> k)).sum();
            assert_eq!((l.colour.len(), l.relief.len()), (pixels * 4, pixels * 4));
        }
        let (size, data) = weather().expect("no picture of the weather");
        assert!(data.len() > size * size * 4);
    }
}
