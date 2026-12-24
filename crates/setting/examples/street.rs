//! Pictures of the street of a generated town, with the time of each step:
//! `cargo run --release -p setting --example street -- SEED OUT_DIR`.
//!
//! The square, a row of houses, the edge with a field and trees, and the water if there is any; each at 9:00, 17:00 and
//! 22:00 in summer and once in winter, 1152 by 918.
#[path = "../../scenery/examples/shot/png.rs"]
mod png;

use setting::{Floor, Moment, Season, Setting, Spot};
use solid::{Styling, Val, Weather};
use std::time::Instant;
use world::{Params, PlaceKind, Pos, Tile, World};

const SIZE: (usize, usize) = (1152, 918);
const STYLE: &str = include_str!("../../app-game/src/world-style.json");

/// The places to look at, by name: a tile each.
fn views(world: &World) -> Vec<(&'static str, Pos)> {
    let of = |kind: PlaceKind| world.places.iter().find(|p| p.kind == kind);
    let mut out = Vec::new();
    if let Some(p) = of(PlaceKind::Square) {
        out.push(("square", Pos::new(p.corner.x + p.width / 2, p.corner.y + p.height / 2 + 1)));
    }
    // the home with the most buildings round it
    let near = |at: Pos| world.places.iter().filter(|q| q.indoor && (q.entry.x - at.x).abs() <= 9 && (q.entry.y - at.y).abs() <= 5).count();
    if let Some(p) = world.places.iter().filter(|p| p.kind == PlaceKind::Home).max_by_key(|p| near(p.entry)) {
        out.push(("houses", p.entry));
    }
    if let Some(p) = of(PlaceKind::Farm) {
        out.push(("edge", p.entry));
    }
    let size = world.map.size();
    let bridge = (0..size * size).map(|i| Pos::new(i % size, i / size)).find(|&p| world.map.get(p) == Tile::Bridge);
    out.extend(bridge.map(|p| ("water", p)));
    out
}

fn run(seed: u64, folder: &str) -> Result<(), String> {
    let world = genesis::generate(&Params { seed, ..Params::default() });
    let styling = Styling::read(&Val::parse(STYLE)?)?;
    let mut setting = Setting::new(&world, styling);
    setting.size(SIZE.0, SIZE.1, 1);
    std::fs::create_dir_all(folder).map_err(|e| format!("{folder}: {e}"))?;
    let moments = [("09", 9.0, Season::Summer), ("17", 17.0, Season::Summer), ("22", 22.0, Season::Summer), ("winter", 12.0, Season::Winter)];
    for (name, tile) in views(&world) {
        for (label, hour, season) in moments {
            let eye = Spot { floor: Floor::Out, x: tile.x * 256 + 128, y: tile.y * 256 + 128 };
            let moment = Moment { hour, weather: Weather::named("clear").ok_or("no clear weather")?, season, day: 1 };
            let t = Instant::now();
            setting.watch(eye, &moment);
            while setting.work(1000.0) < 1.0 {}
            let whole = t.elapsed().as_secs_f64() * 1000.0;
            let frame = setting.draw(None, 1.0).to_vec();
            let t = setting.street_times();
            let path = format!("{folder}/{name}-{label}.png");
            std::fs::write(&path, png::png(&frame, SIZE.0, SIZE.1)).map_err(|e| format!("{path}: {e}"))?;
            println!(
                "{name} {label}: {} triangles; solids and world {:.0} ms, maps {:.0} ms, still {:.0} ms, whole {whole:.0} ms; live {:.1} ms, compose and cut {:.1} ms",
                t.triangles, t.build, t.maps, t.still, t.live, t.compose
            );
        }
    }
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let done = match args.as_slice() {
        [seed, folder] => seed.parse().map_err(|_| format!("no seed: {seed}")).and_then(|s| run(s, folder)),
        _ => Err("usage: street SEED OUT_DIR".to_string()),
    };
    if let Err(e) = done {
        eprintln!("{e}");
        std::process::exit(2);
    }
}
