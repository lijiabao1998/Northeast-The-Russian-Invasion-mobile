//! Shop boards. Heihe's are a line of Chinese over a line of Russian, in
//! white or gold on blue, red, green or purple. The names come from the map;
//! the lettering is set here with Noto Sans.

use bevy::{
    asset::RenderAssetUsages,
    mesh::Indices,
    prelude::*,
    render::render_resource::{Extent3d, PrimitiveTopology, TextureDimension, TextureFormat},
};
use sim::scene::Board;

// Low enough that a board is never squeezed to less than half its texture on screen: with no
// mip levels, anything finer turns into sparkle.
const PX_PER_METRE: f32 = 40.0;

/// A shop board on screen, so --bench can switch them off.
#[derive(Component)]
pub struct BoardMark;

struct Fonts {
    han: fontdue::Font,
    latin: fontdue::Font,
}

fn fonts() -> Option<Fonts> {
    let dir = sim::data_dir().parent()?.join("assets/fonts");
    let han = std::fs::read(dir.join("NotoSansSC-VF.ttf")).ok()?;
    let latin = std::fs::read(dir.join("NotoSans-Regular.ttf")).ok()?;
    Some(Fonts {
        han: fontdue::Font::from_bytes(han, fontdue::FontSettings::default()).ok()?,
        latin: fontdue::Font::from_bytes(latin, fontdue::FontSettings::default()).ok()?,
    })
}

/// One line of text, drawn into `canvas` centred on `centre_x`, baseline at `base_y`.
fn draw_line(canvas: &mut [u8], w: usize, h: usize, fonts: &Fonts, text: &str, px: f32, centre_x: f32, base_y: f32, ink: [u8; 3]) {
    let pick = |c: char| if fonts.latin.lookup_glyph_index(c) != 0 { &fonts.latin } else { &fonts.han };
    let mut total = 0.0;
    for c in text.chars() {
        total += pick(c).metrics(c, px).advance_width;
    }
    // Too long for the board: set it smaller rather than cut it off.
    let px = if total > w as f32 - 12.0 { px * (w as f32 - 12.0) / total } else { px };
    let mut pen = centre_x - text.chars().map(|c| pick(c).metrics(c, px).advance_width).sum::<f32>() * 0.5;
    for c in text.chars() {
        let (m, bitmap) = pick(c).rasterize(c, px);
        let x0 = (pen + m.xmin as f32).round() as i32;
        let y0 = (base_y - m.ymin as f32 - m.height as f32).round() as i32;
        for gy in 0..m.height {
            for gx in 0..m.width {
                let (x, y) = (x0 + gx as i32, y0 + gy as i32);
                if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 {
                    continue;
                }
                let a = bitmap[gy * m.width + gx];
                let i = (y as usize * w + x as usize) * 4;
                if a > canvas[i + 3] {
                    canvas[i] = ink[0];
                    canvas[i + 1] = ink[1];
                    canvas[i + 2] = ink[2];
                    canvas[i + 3] = a;
                }
            }
        }
        pen += m.advance_width;
    }
}

/// The words on all the other shops' boards, in one picture: how much of each pixel is
/// letter. town.wesl (`word`) knows where each stands in it.
pub struct Sheet {
    pub size: (u32, u32),
    pub levels: u32,
    pub data: Vec<u8>,
}

const SHEET: (usize, usize) = (1840, 2624);

/// A line of them, as high as `rect` (left, top, width, height) and spread along it.
/// Written boards have thick letters and the font's are thin: each is drawn `thick`
/// pixels out to every side.
fn set_line(page: &mut [u8], fonts: &Fonts, text: &str, rect: [f32; 4], thick: i32) {
    let pick = |c: char| if fonts.latin.lookup_glyph_index(c) != 0 { &fonts.latin } else { &fonts.han };
    let [left, top, wide, high] = rect;
    let grown = 2.0 * thick as f32;
    // How high the letters stand and how far they reach, at a size of 100.
    let at = |px: f32| {
        text.chars().fold((0.0f32, 0.0f32, 0.0f32), |(low, up, long), c| {
            let m = pick(c).metrics(c, px);
            (low.min(m.ymin as f32), up.max(m.ymin as f32 + m.height as f32), long + m.advance_width)
        })
    };
    let (low, up, long) = at(100.0);
    if long <= 0.0 || up <= low {
        return;
    }
    let px = (100.0 * (high - grown) / (up - low)).min(100.0 * (wide - grown) / long);
    let (low, up, long) = at(px);
    let count = text.chars().count() as f32;
    let gap = if count > 1.0 { ((wide * 0.94 - long) / (count - 1.0)).clamp(0.0, px * 0.55) } else { 0.0 };
    let base = top + high * 0.5 + (up + low) * 0.5;
    let mut pen = left + (wide - long - gap * (count - 1.0)) * 0.5;
    for c in text.chars() {
        let (m, shape) = pick(c).rasterize(c, px);
        let (x0, y0) = ((pen + m.xmin as f32).round() as i32, (base - m.ymin as f32 - m.height as f32).round() as i32);
        for (k, &on) in shape.iter().enumerate().filter(|(_, on)| **on > 0) {
            let (x, y) = (x0 + (k % m.width) as i32, y0 + (k / m.width) as i32);
            for dy in -thick..=thick {
                for dx in -thick..=thick {
                    let (x, y) = (x + dx, y + dy);
                    if dx * dx + dy * dy <= thick * thick + 1 && x >= 0 && y >= 0 && (x as usize) < SHEET.0 && (y as usize) < SHEET.1 {
                        let i = y as usize * SHEET.0 + x as usize;
                        page[i] = page[i].max(on);
                    }
                }
            }
        }
        pen += m.advance_width + gap;
    }
}

pub fn sheet() -> Option<Sheet> {
    use sim::facade::{DOWN, HOUSE, HOUSES, NOTICES, TRADES};
    let fonts = fonts()?;
    let mut page = vec![0u8; SHEET.0 * SHEET.1];
    for (i, (zh, ru)) in TRADES.iter().enumerate() {
        let (x, y) = ((i % 4) as f32 * 460.0, (i / 4) as f32 * 100.0);
        let ru = ru.to_uppercase();
        if i % 2 == 0 {
            // Chinese over Russian.
            set_line(&mut page, &fonts, zh, [x + 40.0, y + 5.0, 380.0, 60.0], 2);
            set_line(&mut page, &fonts, &ru, [x + 20.0, y + 71.0, 420.0, 23.0], 1);
        } else {
            // Beside it.
            set_line(&mut page, &fonts, zh, [x + 8.0, y + 12.0, 220.0, 76.0], 2);
            set_line(&mut page, &fonts, &ru, [x + 240.0, y + 32.0, 212.0, 36.0], 1);
        }
        let (k, n) = (i + usize::from(DOWN) - 48, zh.chars().count() as f32);
        let (x, y) = ((k % 16) as f32 * 115.0, 2000.0 + (k / 16) as f32 * 205.0);
        for (j, c) in zh.chars().enumerate() {
            let each = (197.0 / n).min(98.0);
            set_line(&mut page, &fonts, &c.to_string(), [x + 8.0, y + 102.5 + each * (j as f32 - 0.5 * n) + 0.05 * each, 99.0, each * 0.90], 2);
        }
    }
    // The numbers of the houses and the notices, one after another.
    let (down, across) = NOTICES.split_last()?;
    let houses = (1..=HOUSES).map(|n| format!("{n}号楼"));
    for (k, words) in houses.chain(across.iter().map(|w| w.to_string())).enumerate() {
        let k = usize::from(HOUSE) - 96 + k;
        set_line(&mut page, &fonts, &words, [(k % 4) as f32 * 460.0 + 20.0, 1200.0 + (k / 4) as f32 * 100.0 + 10.0, 420.0, 80.0], 2);
    }
    for (j, c) in down.chars().enumerate() {
        set_line(&mut page, &fonts, &c.to_string(), [924.0, 1904.0 + 47.0 * j as f32, 48.0, 45.0], 1);
    }
    let (mut data, mut now, mut levels) = (page.clone(), SHEET, 1);
    while now.0 > 1 || now.1 > 1 {
        let next = ((now.0 / 2).max(1), (now.1 / 2).max(1));
        let mut half = Vec::with_capacity(next.0 * next.1);
        for y in 0..next.1 {
            for x in 0..next.0 {
                let at = |dx: usize, dy: usize| u32::from(page[(y * 2 + dy).min(now.1 - 1) * now.0 + (x * 2 + dx).min(now.0 - 1)]);
                half.push(((at(0, 0) + at(1, 0) + at(0, 1) + at(1, 1) + 2) / 4) as u8);
            }
        }
        data.extend_from_slice(&half);
        (page, now, levels) = (half, next, levels + 1);
    }
    Some(Sheet { size: (SHEET.0 as u32, SHEET.1 as u32), levels, data })
}

pub fn spawn(
    commands: &mut Commands,
    boards: &[Board],
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    images: &mut Assets<Image>,
) {
    let Some(fonts) = fonts() else {
        warn!("no fonts found: shop boards will be blank");
        return;
    };
    for board in boards {
        let w = (board.width * PX_PER_METRE) as usize;
        let h = (board.height * PX_PER_METRE) as usize;
        let mut canvas = vec![0u8; w * h * 4];
        let ink = [(board.ink.r * 255.0) as u8, (board.ink.g * 255.0) as u8, (board.ink.b * 255.0) as u8];
        // Transparent pixels carry the ink colour too, so edges do not fringe dark.
        for px in canvas.chunks_mut(4) {
            px[0] = ink[0];
            px[1] = ink[1];
            px[2] = ink[2];
        }
        let hf = h as f32;
        match (board.zh.is_empty(), board.ru.is_empty()) {
            (false, false) => {
                draw_line(&mut canvas, w, h, &fonts, &board.zh, hf * 0.52, w as f32 * 0.5, hf * 0.56, ink);
                draw_line(&mut canvas, w, h, &fonts, &board.ru.to_uppercase(), hf * 0.26, w as f32 * 0.5, hf * 0.9, ink);
            }
            (false, true) => draw_line(&mut canvas, w, h, &fonts, &board.zh, hf * 0.7, w as f32 * 0.5, hf * 0.78, ink),
            (true, false) => draw_line(&mut canvas, w, h, &fonts, &board.ru.to_uppercase(), hf * 0.5, w as f32 * 0.5, hf * 0.7, ink),
            _ => continue,
        }
        // Smaller copies of the board for when it is far away. Without them the
        // strokes of the letters break up into sparkle.
        let mut data = canvas.clone();
        let (mut lw, mut lh, mut level, mut levels) = (w, h, canvas, 1u32);
        while lw > 1 || lh > 1 {
            let (nw, nh) = ((lw / 2).max(1), (lh / 2).max(1));
            let mut next = vec![0u8; nw * nh * 4];
            for y in 0..nh {
                for x in 0..nw {
                    let mut alpha = 0u32;
                    for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                        let (sx, sy) = ((x * 2 + dx).min(lw - 1), (y * 2 + dy).min(lh - 1));
                        alpha += level[(sy * lw + sx) * 4 + 3] as u32;
                    }
                    let o = (y * nw + x) * 4;
                    next[o] = ink[0];
                    next[o + 1] = ink[1];
                    next[o + 2] = ink[2];
                    next[o + 3] = (alpha / 4) as u8;
                }
            }
            data.extend_from_slice(&next);
            level = next;
            lw = nw;
            lh = nh;
            levels += 1;
        }
        let mut image = Image::new(
            Extent3d { width: w as u32, height: h as u32, depth_or_array_layers: 1 },
            TextureDimension::D2,
            vec![0u8; w * h * 4],
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::RENDER_WORLD,
        );
        image.texture_descriptor.mip_level_count = levels;
        image.data = Some(data);
        image.sampler = bevy::image::ImageSampler::Descriptor(bevy::image::ImageSamplerDescriptor {
            mag_filter: bevy::image::ImageFilterMode::Linear,
            min_filter: bevy::image::ImageFilterMode::Linear,
            mipmap_filter: bevy::image::ImageFilterMode::Linear,
            ..default()
        });
        let texture = images.add(image);
        let c = Vec3::from(board.centre) + Vec3::from(board.normal) * 0.02;
        let r = Vec3::from(board.right) * (board.width * 0.5);
        let u = Vec3::Y * (board.height * 0.5);
        let n: [f32; 3] = board.normal;
        let mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vec![(c - r - u).to_array(), (c + r - u).to_array(), (c + r + u).to_array(), (c - r + u).to_array()])
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![n, n, n, n])
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]])
            .with_inserted_indices(Indices::U32(vec![0, 1, 2, 0, 2, 3]));
        commands.spawn((
            BoardMark,
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color_texture: Some(texture.clone()),
                // A lightbox: the letters carry their own light, day and night.
                emissive_texture: Some(texture),
                emissive: LinearRgba::new(30.0, 30.0, 30.0, 1.0),
                emissive_exposure_weight: 1.0,
                alpha_mode: AlphaMode::Blend,
                perceptual_roughness: 0.6,
                ..default()
            })),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every word is in its place in the sheet and none runs over into the next.
    #[test]
    fn the_sheet_has_every_word_in_its_place() {
        use sim::facade::{DOWN, HOUSE, NOTICE, NOTICES};
        let sheet = sheet().expect("no fonts");
        let (w, h) = (sheet.size.0 as usize, sheet.size.1 as usize);
        let full: usize = (0..sheet.levels).map(|k| (w >> k).max(1) * (h >> k).max(1)).sum();
        assert_eq!(sheet.data.len(), full);
        if let Ok(to) = std::env::var("NORTHEAST_LETTERS") {
            let rgb = sheet.data[..w * h].iter().flat_map(|v| [*v; 3]).collect::<Vec<u8>>();
            let mut out = format!("P6 {w} {h} 255\n").into_bytes();
            out.extend(rgb);
            std::fs::write(to, out).unwrap();
        }
        let place = |code: u8| match usize::from(code) {
            c @ 0..48 => (c % 4 * 460, c / 4 * 100, 460, 100),
            c @ 48..96 => ((c - 48) % 16 * 115, 2000 + (c - 48) / 16 * 205, 115, 205),
            126 => (920, 1900, 56, 100),
            c => ((c - 96) % 4 * 460, 1200 + (c - 96) / 4 * 100, 460, 100),
        };
        for code in (0..48).chain(DOWN..DOWN + 48).chain(HOUSE..NOTICE + NOTICES.len() as u8) {
            let (x0, y0, wide, high) = place(code);
            let (mut on, mut rim) = (0usize, 0usize);
            for y in y0..y0 + high {
                for x in x0..x0 + wide {
                    if sheet.data[y * w + x] > 128 {
                        on += 1;
                        rim += usize::from(x < x0 + 2 || x >= x0 + wide - 2 || y < y0 + 2 || y >= y0 + high - 2);
                    }
                }
            }
            let part = on as f32 / (wide * high) as f32;
            assert!((0.03..0.6).contains(&part), "word {code}: {part} of its place is letter");
            assert_eq!(rim, 0, "word {code} runs out of its place");
        }
    }
}
