//! How soon the street follows when the view is turned:
//! `cargo run --release -p setting --example turn -- SEED THREADS [OUT_DIR]`.
//!
//! Turns the view as a hand does, 120 degrees a second for two seconds, on the square at 9:00, 1440 by 1000, and says how
//! often the picture changed, how long the longest wait was, and how long the full picture took after the hand stopped.
#[path = "../../scenery/examples/shot/png.rs"]
mod png;

use setting::{Floor, Moment, Season, Setting, Spot};
use solid::{Styling, Val, Weather};
use std::time::{Duration, Instant};
use world::{Params, PlaceKind};

const STYLE: &str = include_str!("../../app-game/src/world-style.json");
const SIZE: (usize, usize) = (1440, 1000);

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let number = |n: usize, or: u64| args.get(n).and_then(|a| a.parse().ok()).unwrap_or(or);
    let world = genesis::generate(&Params { seed: number(0, 1), ..Params::default() });
    let mut s = Setting::new(&world, Styling::read(&Val::parse(STYLE)?)?);
    s.size(SIZE.0, SIZE.1, number(1, 12) as usize);
    let p = world.places.iter().find(|p| p.kind == PlaceKind::Square).ok_or("no square")?;
    let (x, y) = (p.corner.x + p.width / 2, p.corner.y + p.height / 2 + 1);
    let eye = Spot { floor: Floor::Out, x: x * 256 + 128, y: y * 256 + 128 };
    let moment = Moment { hour: 9.0, weather: Weather::Clear, season: Season::Summer, day: 1 };
    let shot = |s: &mut Setting, name: &str| -> Result<(), String> {
        let Some(dir) = args.get(2) else { return Ok(()) };
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        let frame = s.draw(None, 1.0).to_vec();
        std::fs::write(format!("{dir}/{name}.png"), png::png(&frame, SIZE.0, SIZE.1)).map_err(|e| e.to_string())
    };
    let whole = |s: &mut Setting| {
        let t = Instant::now();
        while s.wait_until_ready(eye, &moment, 60_000) < 1.0 {}
        s.draw(None, 1.0);
        t.elapsed().as_secs_f64() * 1000.0
    };
    println!("the first picture: {:.0} ms", whole(&mut s));
    shot(&mut s, "north")?;
    for time in ["first", "second"] {
        let (from, mut changed, mut longest, mut last) = (Instant::now(), 0, 0.0_f64, Instant::now());
        let (mut shown, mut turn, mut frames, mut slow, mut wait) = (s.see(Spot { x: eye.x + 512, ..eye }, 0), 0.0, 0, 0.0_f64, 0.0);
        while from.elapsed() < Duration::from_secs(2) {
            let frame = Instant::now();
            turn = from.elapsed().as_secs_f64() * 120.0;
            s.face(turn, true);
            s.watch(eye, &moment);
            s.work(0.0);
            s.draw(None, 1.0);
            let now = s.see(Spot { x: eye.x + 512, ..eye }, 0);
            if now != shown {
                if changed == 0 {
                    (wait, last) = (last.elapsed().as_secs_f64() * 1000.0, Instant::now());
                }
                (changed, longest, shown) = (changed + 1, longest.max(last.elapsed().as_secs_f64() * 1000.0), now);
                last = Instant::now();
            }
            (frames, slow) = (frames + 1, slow.max(frame.elapsed().as_secs_f64() * 1000.0));
            std::thread::sleep(Duration::from_millis(16).saturating_sub(frame.elapsed()));
        }
        println!("the {time} two seconds of turning: {changed} pictures, the first after {wait:.0} ms, then {longest:.0} ms apart at the most; {frames} frames, the slowest {slow:.0} ms");
        let t = s.street_times();
        println!("  its world {:.0} ms, maps {:.0} ms, all pictures {:.0} ms; {} triangles", t.build, t.maps, t.still, t.triangles);
        shot(&mut s, "turning")?;
        s.face(turn, false);
        println!("the full picture after it: {:.0} ms", whole(&mut s));
    }
    shot(&mut s, "stopped")
}
