//! What the game draws for Heihe, counted: meshes, triangles, lights and boards.
//! For reading frame times against (northeast --bench).
//!
//! cargo run -p sim --bin scene_report [day]
//!
//! With a day (counted from 17 January), the town as drawn in that day's season.

fn main() {
    let (city, pal) = match sim::load_heihe() {
        Ok(found) => found,
        Err(why) => {
            eprintln!("Heihe would not load: {why}");
            std::process::exit(1);
        }
    };
    let pal = match std::env::args().nth(1).and_then(|d| d.parse::<f32>().ok()) {
        Some(day) => {
            let season = sim::look::Season::at(24.0 * day + 12.0);
            println!("{} ({:?})", sim::clock::label(24.0 * day + 12.0), season);
            pal.seasonal(&season)
        }
        None => pal,
    };
    let scene = sim::scene::build(&city, &pal);
    let tris = |s: &sim::soup::Soup| s.triangles();
    let (mut solid, mut corners, mut ghost, mut glass, mut lit, mut crowns, mut bulges) = (0, 0, 0, 0, 0, 0, 0);
    let mut by: std::collections::BTreeMap<u8, usize> = std::collections::BTreeMap::new();
    for b in &scene.blocks {
        solid += tris(&b.solid);
        corners += b.solid.pos.len();
        ghost += tris(&b.ghost);
        let (dark, bright) = b.solid.windows();
        glass += dark;
        lit += bright;
        crowns += usize::from(!b.crown.is_empty());
        bulges += b.bulges.len();
        for t in b.solid.idx.chunks_exact(3) {
            *by.entry(sim::surface::Pen::read(b.solid.uv[t[0] as usize]).0).or_default() += 1;
        }
    }
    println!("Chinese bank: {} buildings drawn one by one, one mesh each, {crowns} crowns, {bulges} balconies", scene.blocks.len());
    println!("  triangles {solid} ({corners} corners), of them dark windows {glass}, lit windows {lit}; see-through stand-ins {ghost}");
    println!("  by surface (sim::surface::Surface, in its order): {by:?}");
    println!("far bank: buildings {}", tris(&scene.buildings));
    println!(
        "ground {}, props {} ({} chunks @ 120 m), lamp heads {} ({} chunks)",
        tris(&scene.ground),
        tris(&scene.props),
        scene.props.chunks(120.0).len(),
        tris(&scene.lamp_glow),
        scene.lamp_glow.chunks(120.0).len(),
    );
    println!(
        "street lamps: {} heads on {} posts (point lights: one per post by default, one per head with NORTHEAST_LAMPS=heads)",
        scene.lamp_heads.len(),
        scene.lamp_posts.len()
    );
    let trees: usize = scene.trees.iter().map(|t| scene.tree_shapes[t.shape].triangles()).sum();
    let each: Vec<usize> = scene.tree_shapes.iter().map(|s| s.triangles()).collect();
    println!("trees: {}, of {} shapes ({each:?} triangles), {trees} triangles if all are drawn", scene.trees.len(), each.len());
    println!("shop boards (one mesh, material and texture each): {}", scene.boards.len());
    let total = solid + tris(&scene.buildings) + tris(&scene.ground) + tris(&scene.props) + tris(&scene.lamp_glow) + 2 * scene.boards.len();
    println!("triangles in all: {total}");
}
