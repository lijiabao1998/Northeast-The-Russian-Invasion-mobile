//! How large a frame is, and how long it takes to make and to read, in a quiet
//! street and in the 18:10 fight. `cargo run --release -p net --example frame_size`
use net::wire;
use sim::forces::Forces;
use sim::survival::{hm, SimInput, TickOutput, WorldSim};
use sim::walk::Ground;
use std::time::Instant;

fn main() {
    let (city, _) = sim::load_heihe().expect("Heihe data");
    let forces = Forces::from_json(&std::fs::read_to_string(sim::data_dir().join("russia/forces.json")).unwrap()).unwrap();
    let mut sim = WorldSim::new(&city);
    let ground = Ground::new_with_interiors(&city, &sim.interiors);
    sim.add_mate("甲", &ground);
    let still = SimInput { clock_running: true, ..Default::default() };
    for (label, hour, secs) in [("16:00 quiet", None, 60.0f32), ("18:10 fight", Some(hm(18, 10)), 240.0)] {
        if let Some(h) = hour {
            sim.hour = h;
            sim.alert_stage = 2;
        }
        let mut fx = TickOutput::default();
        for i in 0..(secs * 30.0) as usize {
            let o = sim.tick(&city, &ground, &forces, &still, 1.0 / 30.0);
            if i + 3 >= (secs * 30.0) as usize {
                fx.tracers.extend(o.tracers);
                fx.explosions.extend(o.explosions);
            }
        }
        let roster = vec![(0u8, "房主".to_string()), (1, "甲".to_string())];
        let mut make = 0.0;
        let mut read = 0.0;
        let mut bytes = (0, 0);
        for _ in 0..20 {
            let t = Instant::now();
            let rooms = std::mem::take(&mut sim.interiors);
            let tracks = std::mem::take(&mut sim.tracks);
            let json = wire::json(&wire::SharedOut { tick: 1, tracks: false, paused: false, speed: 1.0, roster: &roster, fx: &fx, world: &sim });
            sim.interiors = rooms;
            sim.tracks = tracks;
            let gz = wire::gz(&json);
            make += t.elapsed().as_secs_f64();
            let body = wire::frame_body(&gz, &TickOutput::default());
            let t = Instant::now();
            let (shared, _) = wire::split_frame(&body).unwrap();
            read += t.elapsed().as_secs_f64();
            assert_eq!(shared.world.hour, sim.hour);
            bytes = (json.len(), gz.len());
        }
        println!(
            "{label}: squads {} tracks {} json {:.1} KB gz {:.1} KB ({:.0} KB/s at 20/s), make {:.2} ms, read {:.2} ms",
            sim.squads.len(),
            sim.tracks.len(),
            bytes.0 as f64 / 1024.0,
            bytes.1 as f64 / 1024.0,
            bytes.1 as f64 / 1024.0 * 20.0,
            make / 20.0 * 1000.0,
            read / 20.0 * 1000.0
        );
        let mut top: Vec<(String, usize)> = match serde_json::to_value(&sim).unwrap() {
            serde_json::Value::Object(m) => m.into_iter().filter(|(k, _)| k != "interiors").map(|(k, v)| (k, v.to_string().len())).collect(),
            _ => vec![],
        };
        top.sort_by_key(|t| std::cmp::Reverse(t.1));
        println!("  largest: {}", top.iter().take(8).map(|(k, n)| format!("{k} {:.1} KB", *n as f64 / 1024.0)).collect::<Vec<_>>().join(", "));
    }
}
