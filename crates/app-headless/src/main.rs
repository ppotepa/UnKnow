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
    match sim.trouble() {
        Some(t) => println!("trouble {:?} lair ({}, {}) since day {} severity {}", t.kind, t.lair.x, t.lair.y, t.since, t.severity),
        None => println!("no trouble"),
    }
    println!("day  anxiety irritab suspicion  level  talks quarrels incidents tellings  out-noon out-19:30");
    for day in 1..=days {
        // The run starts at 06:00, so six hours in is noon.
        sim.advance(6 * 3600);
        let outdoors = sim.bodies().iter().filter(|b| b.inside.is_none()).count();
        // Seven and a half hours later it is 19:30, when people are out for the evening.
        sim.advance(27_000);
        let evening = sim.bodies().iter().filter(|b| b.inside.is_none()).count();
        sim.advance(18 * 3600 - 27_000);
        sim.drain(&mut happenings);
        let (mut talks, mut quarrels, mut incidents, mut tellings) = (0, 0, 0, 0);
        for h in happenings.drain(..) {
            match h {
                Happening::Talk { heated: false, .. } => talks += 1,
                Happening::Talk { heated: true, .. } => quarrels += 1,
                Happening::News { .. } => tellings += 1,
                Happening::Incident { .. } => incidents += 1,
                _ => {}
            }
        }
        let m = sim.mood();
        println!(
            "{day:>3}  {:>6}% {:>6}% {:>8}% {:>4}%  {talks:>5} {quarrels:>8} {incidents:>9} {tellings:>8}  {outdoors:>8} {evening:>9}",
            percent(m.anxiety),
            percent(m.irritability),
            percent(m.suspicion),
            percent(m.level())
        );
        println!("     stores {} strain {}% trouble {}", sim.stores(), percent(sim.strain().level()), sim.trouble().is_some());
    }
    println!("groups {} world mood level {}%", sim.groups().len(), percent(sim.world_mood().level()));
    println!("state hash {:016x}", sim.hash());
}
