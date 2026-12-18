//! Deterministic checks on the same Heihe data and meshes used for play.
use super::*;

#[test]
fn winter_batches_keep_the_geometry_and_reduce_the_payload() {
    let (city, palette) = sim::load_heihe().unwrap();
    let winter = sim::look::Season::at(18.);
    let scene = sim::scene::build(&city, &palette.seasonal(&winter));
    let (mut before, mut after, mut triangles) = (0usize, 0usize, 0usize);
    let mut measure = |s: &Soup, town: bool| {
        let mesh = if town {
            patina::town(s)
        } else {
            patina::plain(s)
        };
        let indices = mesh.indices().unwrap();
        assert_eq!(mesh.count_vertices(), s.pos.len());
        assert_eq!(indices.len(), s.idx.len());
        assert!(indices.iter().eq(s.idx.iter().map(|&i| i as usize)));
        assert_eq!(mesh.contains_attribute(Mesh::ATTRIBUTE_UV_0), town);
        let corner = if town { 28 } else { 40 };
        assert_eq!(mesh.get_vertex_buffer_size(), corner * s.pos.len());
        before += 48 * s.pos.len() + 4 * s.idx.len();
        after += corner * mesh.count_vertices()
            + (if matches!(indices, Indices::U16(_)) {
                2
            } else {
                4
            }) * indices.len();
        triangles += s.triangles();
    };
    for tile in patina::tiles(&scene.ground).iter().chain(&patina::tiles(&scene.heaps)) {
        measure(tile, true);
    }
    for b in &scene.blocks {
        measure(&b.solid, true);
    }
    measure(&scene.buildings, true);
    for (s, cell, town) in [(&scene.props, 54., true), (&scene.lamp_glow, 120., false)] {
        let chunks = s.chunks(cell);
        assert_eq!(
            chunks.iter().map(Soup::triangles).sum::<usize>(),
            s.triangles()
        );
        for chunk in chunks {
            measure(&chunk, town);
        }
    }
    println!("winter triangles={triangles} vertex+index bytes before={before} after={after}");
    assert!(after < before);
}

#[test]
fn cutaway_matches_the_direct_test_across_motion_zoom_and_town_rebuilds() {
    let (city, palette) = sim::load_heihe().unwrap();
    let mut app = App::new();
    app.init_resource::<Assets<Mesh>>()
        .insert_resource(Cutaway {
            view: sim::cutaway::View::from_offset(EYE_OFFSET.to_array()),
            ghost: default(),
        })
        .add_systems(Update, cut_away);
    let player = app.world_mut().spawn(Player { at: city.spawn }).id();
    let camera = app
        .world_mut()
        .spawn(Eye {
            zoom: 1.,
            cam_pan: default(),
        })
        .id();
    let view = sim::cutaway::View::from_offset(EYE_OFFSET.to_array());
    let mut parts = Vec::new();
    let mut hits = 0;
    for hour in [18., 24. * 180.] {
        for e in parts.drain(..) {
            app.world_mut().despawn(e);
        }
        let season = sim::look::Season::at(hour);
        let scene = sim::scene::build(&city, &palette.seasonal(&season));
        let mut cache = TownCuts::default();
        for (block, b) in scene.blocks.iter().enumerate() {
            cache
                .blocks
                .push((sim::cutaway::Occluder::of_block(b, &view), false));
            cache.ghosts.push(b.ghost.clone());
            let id = app
                .world_mut()
                .spawn((
                    Cut {
                        block,
                        building_id: b.id,
                        hidden: false,
                        peeled: false,
                        ghost: None,
                        plan: None,
                    },
                    Visibility::Inherited,
                ))
                .id();
            parts.push(id);
        }
        app.insert_resource(cache);
        let towards = P2::new(EYE_OFFSET.x, -EYE_OFFSET.z).norm();
        for step in [0, 0, 1, 2, 9, 25, -17, 0] {
            let at = city.spawn.add(P2::new(step as f32 * 2., step as f32));
            for zoom in [1., 1., 2., 1.] {
                app.world_mut().get_mut::<Player>(player).unwrap().at = at;
                app.world_mut().get_mut::<Eye>(camera).unwrap().zoom = zoom;
                app.update();
                let cache = app.world().resource::<TownCuts>();
                for (i, (mask, _)) in cache.blocks.iter().enumerate() {
                    let hidden = mask.hides(at, &view, 2.5)
                        || (zoom > 1.5 && mask.hides(at.add(towards.mul(0.86)), &view, 2.5));
                    hits += usize::from(hidden);
                    // Either the building is drawn or its outline, never both.
                    let seen = |e| *app.world().get::<Visibility>(e).unwrap() != Visibility::Hidden;
                    let cut = app.world().get::<Cut>(parts[i]).unwrap();
                    assert_eq!(cut.hidden, hidden);
                    assert_eq!(seen(parts[i]), !hidden);
                    assert_eq!(cut.ghost.is_some_and(seen), hidden);
                }
            }
        }
    }
    assert!(hits > 0);
}

/// Drawing a town takes a second or two. The one on the screen stands until the next is
/// ready, and then all of it goes at once; after a save is loaded no frame shows the old.
#[test]
fn the_old_town_stands_until_the_next_season_is_drawn() {
    use sim::look::Season;
    let (city, palette) = sim::load_heihe().unwrap();
    let ground = Ground::new(&city);
    let mut app = App::new();
    app.add_plugins(TaskPoolPlugin::default())
        .init_resource::<Assets<Mesh>>()
        .init_resource::<Assets<StandardMaterial>>()
        .init_resource::<Assets<surface::TownMaterial>>()
        .insert_resource(Heihe { city, palette, ground })
        .insert_resource(play::Interactive { play: true, hud: true })
        .insert_resource(TownMaterials {
            town: default(),
            matte: default(),
            leafy: default(),
            glass: default(),
            window_glow: default(),
            lamp_glow: default(),
        })
        .add_systems(Update, season_town);
    let models = app.world_mut().resource_scope(|w, mut meshes: Mut<Assets<Mesh>>| {
        play::models::Models::load(&mut meshes, &mut w.resource_mut::<Assets<StandardMaterial>>(), false, default())
    });
    // The last patches of snow go on 5 April.
    let (patchy, bare, july) = (1891.9, 1892.1, 4311.0);
    assert_ne!(Season::at(patchy), Season::at(bare));
    app.insert_resource(models)
        .insert_resource(SeasonShown(Season::at(patchy)))
        .insert_resource(Clock { hour: patchy, speed: 1.0, running: false, blackout: false, fog: 0.0, overcast: 0.0, flashlight_on: false });
    let old = app.world_mut().spawn(TownMesh).id();
    let stands = |app: &App, e: Entity| app.world().get_entity(e).is_ok();
    let shown = |app: &App| app.world().resource::<SeasonShown>().0;
    app.update();
    app.world_mut().resource_mut::<Clock>().hour = bare;
    let began = std::time::Instant::now();
    let mut frames = 0;
    loop {
        app.update();
        // The old town and the old season, or the new town and the new season.
        assert_eq!(stands(&app, old), shown(&app) == Season::at(patchy));
        if !stands(&app, old) {
            break;
        }
        frames += 1;
        assert!(began.elapsed().as_secs() < 300, "never drawn");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert!(frames > 5, "the game stood still while the town was drawn");
    assert_eq!(shown(&app), Season::at(bare));
    let pieces = |app: &mut App| app.world_mut().query_filtered::<(), With<TownMesh>>().iter(app.world()).count();
    let spring = pieces(&mut app);
    assert!(spring > 1000, "{spring} pieces");

    app.world_mut().resource_mut::<Clock>().hour = july;
    app.update();
    assert_eq!(shown(&app), Season::at(july));
    let summer = pieces(&mut app);
    println!("{frames} frames went by; {spring} pieces in April, {summer} in July");
    assert!(summer > 1000 && summer < 2 * spring, "{summer} pieces");
}

#[test]
fn the_hud_shows_the_year_it_is() {
    assert_eq!(clock_line(16.0, 1.0, "中央街"), "2031年1月17日  第1天  黑河\n16:00  中央街    北 ↗");
    assert_eq!(clock_line(24.0 * 349.0 + 8.5, 4.0, "中央街"), "2032年1月1日  第350天  黑河\n08:30  [4x加速]  中央街    北 ↗");
}
