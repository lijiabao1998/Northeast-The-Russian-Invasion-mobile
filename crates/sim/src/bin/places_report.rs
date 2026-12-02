//! Lists the places you can go into: each interior's name, kind, door, floors,
//! and which neighbourhood (for the search waves) it is in, plus the
//! checkpoints. For picking where things happen in the town.
//!
//! cargo run --release -p sim --bin places_report

use sim::survival::WorldSim;

fn main() {
    let (city, _) = sim::load_heihe().expect("Heihe data");
    let sim = WorldSim::new(&city);
    let o = sim::occupation::get();
    println!("| # | name | kind | door x | door z | floors | neighbourhood |");
    println!("|---|---|---|---|---|---|---|");
    for i in &sim.interiors {
        let d = i.front_door.at;
        println!(
            "| {} | {} | {:?} | {:.0} | {:.0} | {} | {} |",
            i.id,
            i.name,
            i.kind,
            d.x,
            d.y,
            i.num_floors,
            o.district_of(d.x)
        );
    }
    println!();
    for (k, (x, z)) in o.pairs("checkpoints", "posts").iter().enumerate() {
        println!("checkpoint {k}: {x:.0}, {z:.0}");
    }
}
