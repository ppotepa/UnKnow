//! Pictures of the insides of a town: one building of each kind of place, every camera of every level, by day and by
//! night. `rooms SEED OUT_DIR [PLACE] [open]`: with a place only that building; `open`: all doors, chests and hatches.
#[path = "rooms/png.rs"]
mod png;

use setting::{Floor, Moment, Part, Season, Setting, Spot};
use std::collections::BTreeSet;
use std::time::Instant;
use world::built::Cell;

const SIZE: (usize, usize) = (640, 400);

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [seed, out, more @ ..] = args.as_slice() else { return Err("rooms SEED OUT_DIR [PLACE] [open]".into()) };
    let seed: u64 = seed.parse().map_err(|e| format!("{seed}: {e}"))?;
    let only: Option<u16> = more.first().and_then(|p| p.parse().ok());
    let open = more.iter().any(|m| m == "open");
    std::fs::create_dir_all(out).map_err(|e| e.to_string())?;
    let world = genesis::generate(&genesis::prototype_params(seed));
    let mut kinds = BTreeSet::new();
    let mut times = Vec::new();
    for b in &world.built {
        let place = &world.places[b.place.index()];
        let kind = format!("{:?}", place.kind).to_lowercase();
        if only.map_or(!kinds.insert(kind.clone()), |p| usize::from(p) != b.place.index()) {
            continue;
        }
        let mut setting = Setting::new(&world, solid::looks::start());
        setting.size(SIZE.0, SIZE.1, 1);
        if open {
            for l in &b.levels {
                let (place, level) = (b.place, l.nr);
                (0..l.openings.len()).for_each(|opening| setting.part(Part::Door { place, level, opening }, 1.0, true));
                (0..l.fixtures.len()).for_each(|fixture| setting.part(Part::Fixture { place, level, fixture }, 1.0, true));
            }
        }
        for level in &b.levels {
            let from = Instant::now();
            let cameras = setting.cameras(b.place, level.nr);
            let made = from.elapsed().as_secs_f64() * 1000.0;
            println!("{kind} (place {}) level {}: {} cameras in {made:.0} ms", b.place.index(), level.nr, cameras.len());
            for hour in [14.0, 22.0] {
                let moment = Moment { hour, weather: solid::Weather::Clear, season: Season::Summer, day: 1 };
                for (n, c) in cameras.iter().enumerate() {
                    let (x, y) = Cell::new((c.zone.x0 + c.zone.x1) / 2, (c.zone.y0 + c.zone.y1) / 2).middle();
                    setting.watch(Spot { floor: Floor::In { place: b.place, level: level.nr }, x, y }, &moment);
                    let from = Instant::now();
                    while setting.work(1000.0) < 1.0 {}
                    let still = from.elapsed().as_secs_f64() * 1000.0;
                    let from = Instant::now();
                    let picture = setting.draw(None, 2.0);
                    let live = from.elapsed().as_secs_f64() * 1000.0;
                    let purpose = format!("{:?}", level.rooms[c.room].purpose).to_lowercase();
                    let name = format!("{kind}_l{}_{n}_{purpose}_{hour}.png", level.nr);
                    let file = std::path::Path::new(out).join(&name);
                    std::fs::write(file, png::png(picture, SIZE.0, SIZE.1)).map_err(|e| e.to_string())?;
                    println!("  {name}: still {still:.0} ms, live {live:.0} ms");
                    times.push((n > 0, still));
                }
            }
        }
    }
    for (more, what) in [(false, "with the world and its light"), (true, "of a further camera")] {
        let mut t: Vec<f64> = times.iter().filter(|t| t.0 == more).map(|t| t.1).collect();
        t.sort_by(f64::total_cmp);
        if let (Some(a), Some(z)) = (t.first(), t.last()) {
            println!("still picture {what}: {} pictures, {a:.0} to {z:.0} ms, middle {:.0} ms", t.len(), t[t.len() / 2]);
        }
    }
    Ok(())
}
