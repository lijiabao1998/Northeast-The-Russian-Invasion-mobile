//! The town's shapes as the graphics card gets them.
use bevy::{
    asset::RenderAssetUsages,
    mesh::{AttributeQuantization, MeshAttributeCompressionFlags, MeshCompressionArgs},
    prelude::*,
};
use sim::soup::Soup;

// Keep the full vertex precision. Small batches can address all their
// vertices with 16 bits. Textured surfaces supply their projected UVs once.
fn town_indices(s: &Soup) -> bevy::mesh::Indices {
    use bevy::mesh::Indices;
    if s.pos.len() <= usize::from(u16::MAX) + 1 {
        Indices::U16(s.idx.iter().map(|&i| i as u16).collect())
    } else {
        Indices::U32(s.idx.clone())
    }
}

fn town_mesh(s: &Soup, colours: Vec<[f32; 4]>) -> Mesh {
    Mesh::new(bevy::mesh::PrimitiveTopology::TriangleList, bevy::asset::RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, s.pos.clone())
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, s.nor.clone())
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
        .with_inserted_indices(town_indices(s))
}

pub fn plain(s: &Soup) -> Mesh {
    town_mesh(s, s.col.clone())
}

/// Anything drawn with the town's material (`surface`): where a corner is, which way its
/// face looks, what it is made of and its colour, in 28 bytes instead of 48. Nobody asks
/// for it back, so the graphics card has the only copy.
pub fn town(s: &Soup) -> Mesh {
    let mut mesh = Mesh::new(bevy::mesh::PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, s.pos.clone())
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, s.nor.clone())
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, s.uv.clone())
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, s.col.clone())
        .with_inserted_indices(town_indices(s));
    if s.pos.is_empty() {
        return mesh;
    }
    let smaller = MeshCompressionArgs {
        compress_indices: false,
        quantize_attributes: vec![(Mesh::ATTRIBUTE_COLOR.id, AttributeQuantization::Unorm16)].into(),
        compress_attributes: MeshAttributeCompressionFlags::COMPRESS_NORMAL | MeshAttributeCompressionFlags::COMPRESS_UV0,
    };
    if let Err(why) = mesh.compress_mesh(&smaller) {
        warn!("a piece of the town stays as it was: {why:?}");
    }
    mesh
}

/// What is drawn instead of a building that hides you: its outline, pale enough to read
/// through one behind the other whatever the season.
pub fn pale(s: &Soup) -> Mesh {
    Mesh::new(bevy::mesh::PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, s.pos.clone())
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, s.nor.clone())
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[0.59, 0.70, 0.83, 0.55]; s.pos.len()])
        .with_inserted_indices(town_indices(s))
}

/// Split only the short pieces. Putting the river, the fields
/// and long avenues in the local buckets would make their bounds span town.
/// Each short triangle retains its exact positions, normals and colours;
/// shared vertices are copied only at tile boundaries.
pub fn tiles(s: &Soup) -> Vec<Soup> {
    use std::collections::BTreeMap;
    let mut buckets = BTreeMap::<(i32, i32), Soup>::new();
    let mut last = vec![None; s.pos.len()];
    let cell = |p: [f32; 3]| ((p[0] / 96.).floor() as i32, (p[2] / 96.).floor() as i32);
    for tri in s.idx.chunks_exact(3) {
        let a = s.pos[tri[0] as usize];
        let b = s.pos[tri[1] as usize];
        let c = s.pos[tri[2] as usize];
        let wide = [0, 2]
            .iter()
            .any(|&i| a[i].max(b[i]).max(c[i]) - a[i].min(b[i]).min(c[i]) > 24.);
        let key = if wide { (i32::MIN, i32::MIN) } else { cell(a) };
        let g = buckets.entry(key).or_default();
        for &index in tri {
            let i = index as usize;
            let id = match last[i] {
                Some((k, id)) if k == key => id,
                _ => {
                    let id = g.pos.len() as u32;
                    g.pos.push(s.pos[i]);
                    g.nor.push(s.nor[i]);
                    g.col.push(s.col[i]);
                    g.uv.push(s.uv[i]);
                    last[i] = Some((key, id));
                    id
                }
            };
            g.idx.push(id);
        }
    }
    buckets.into_values().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn town_index_boundary_keeps_the_high_bit() {
        let mut s = Soup::default();
        for count in [65536usize, 65537] {
            s.pos.resize(count, [0.; 3]);
            s.idx = vec![0, 42, (count - 1) as u32];
            let indices = town_indices(&s);
            assert_eq!(matches!(indices, bevy::mesh::Indices::U16(_)), count == 65536);
            assert_eq!(indices.iter().collect::<Vec<_>>(), vec![0, 42, count - 1]);
        }
    }

    #[test]
    fn local_tiles_retain_each_street_triangle_and_reuse_vertices() {
        use sim::{geom::P2, look::Rgb};
        let mut s = Soup::default();
        let color = Rgb {
            r: 0.37,
            g: 0.46,
            b: 0.61,
        };
        for x in [-10., 5., 95., 206.] {
            s.ribbon(
                &[P2::new(x, 1.), P2::new(x + 3., 1.), P2::new(x + 6., 1.)],
                1.,
                0.04,
                color,
            );
        }
        s.ribbon(&[P2::new(-200., 4.), P2::new(300., 4.)], 5., 0., color);
        let parts = tiles(&s);
        assert!(parts.len() >= 5);
        assert!(parts.iter().map(|p| p.pos.len()).sum::<usize>() < s.idx.len());
        let mut actual: Vec<_> = parts.iter().flat_map(Soup::triangle_list).collect();
        let mut expected = s.triangle_list();
        for v in [&mut actual, &mut expected] {
            v.sort_by_key(|t| t.map(|p| p.map(f32::to_bits)));
        }
        assert_eq!(actual, expected);
    }

    /// A corner takes 28 bytes, and what it was made of can still be read from them.
    #[test]
    fn a_smaller_corner_keeps_its_surface() {
        use sim::{geom::P2, look::Rgb, soup::world, surface::{Pen, Surface, Window}};
        let mut s = Soup::default();
        let grey = Rgb { r: 0.5, g: 0.5, b: 0.5 };
        s.pen(Surface::Wood, 1.0, 1.0).boxed(P2::new(3.0, 4.0), 0.0, [2.0, 3.0, 1.0], 0.4, grey);
        s.pen(Surface::Plaster, 0.0, 0.3).boxed(P2::new(0.0, 0.0), 0.0, [2.0, 3.0, 1.0], 0.4, grey);
        let pane = [world(P2::new(0.0, 0.0), 0.0), world(P2::new(1.0, 0.0), 0.0), world(P2::new(1.0, 0.0), 1.0), world(P2::new(0.0, 0.0), 1.0)];
        s.window(pane, [0.0, 0.0, 1.0], grey, Window::Barred, true, 0.5, [0.0, 1.0, 0.0, 1.0]);
        s.sign(pane, [0.0, 0.0, 1.0], grey, sim::facade::BLANK, 2, true, 3);
        let mesh = town(&s);
        assert_eq!(mesh.get_vertex_buffer_size(), 28 * s.pos.len());
        let range = mesh.final_uv_ranges[0].unwrap();
        let Some(bevy::mesh::VertexAttributeValues::Unorm16x2(uv)) = mesh.attribute(Mesh::ATTRIBUTE_UV_0) else { panic!("the UVs were not made smaller") };
        for (a, b) in s.uv.iter().zip(uv) {
            let back = [0, 1].map(|k| range.min[k] + f32::from(b[k]) / 65535.0 * (range.max[k] - range.min[k]));
            let (was, is) = (Pen::read(*a), Pen::read(back));
            assert_eq!((was.0, was.2), (is.0, is.2));
            assert!((was.1 - is.1).abs() < 0.004 && (was.3 - is.3).abs() < 0.004);
        }
        let Some(bevy::mesh::VertexAttributeValues::Unorm16x4(col)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR) else { panic!("the colours were not made smaller") };
        let last = col.last().unwrap()[3];
        assert_eq!((f32::from(last) / 65535.0 * 32.0) as i32, 2 + 4 + 8 * 3);
    }
}
