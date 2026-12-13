//! Runs the world with no window and prints what happened, for soak tests and
//! for checking that two runs agree.

use sim::{Happening, Sim};
use world::Params;

fn percent(value: kernel::Unit) -> u32 {
    value.0 as u32 * 100 / 65535
}

fn main() {
    let mut params = Params::default();
    let mut days = 7u32;
    let args: Vec<String> = std::env::args().skip(1).collect();
    for pair in args.chunks(2) {
        let value = pair.get(1).and_then(|v| v.parse::<u64>().ok()).unwrap_or(0);
        match pair[0].as_str() {
            "--seed" => params.seed = value,
            "--size" => params.size = value.clamp(64, 128) as u16,
            "--people" => params.people = value.clamp(1, 200) as u16,
            "--days" => days = value.clamp(1, 10_000) as u32,
            _ => {}
        }
    }

    let world = genesis::generate(&params);
    println!("world {} seed {} hash {:016x}", world.name, params.seed, world.hash());
    println!("places {} people {}", world.places.len(), world.people.len());
    let mut sim = Sim::new(world);
    let mut happenings = Vec::new();
    println!("day  anxiety irritab suspicion  talks quarrels startles incidents outdoors-at-noon");
    for day in 1..=days {
        // The run starts at 06:00, so six hours in is noon.
        sim.advance(6 * 3600);
        let outdoors = sim.bodies().iter().filter(|b| b.inside.is_none()).count();
        sim.advance(18 * 3600);
        sim.drain(&mut happenings);
        let (mut talks, mut quarrels, mut startles, mut incidents) = (0, 0, 0, 0);
        for h in happenings.drain(..) {
            match h {
                Happening::Talk { heated: false, .. } => talks += 1,
                Happening::Talk { heated: true, .. } => quarrels += 1,
                Happening::Startle { .. } => startles += 1,
                Happening::Incident { .. } => incidents += 1,
            }
        }
        let m = sim.mood();
        println!(
            "{day:>3}  {:>6}% {:>6}% {:>8}%  {talks:>5} {quarrels:>8} {startles:>8} {incidents:>9} {outdoors:>8}",
            percent(m.anxiety),
            percent(m.irritability),
            percent(m.suspicion)
        );
    }
    println!("state hash {:016x}", sim.hash());
}
