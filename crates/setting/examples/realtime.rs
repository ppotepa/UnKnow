//! What a picture costs step by step when nothing of it is kept, as after a change of the camera:
//! `cargo run --release -p setting --example realtime -- SEED [THREADS] [W H] [parts|edges|one|shots DIR [HOUR] [LINES]]`.
//!
//! A room of the tavern through its first set camera, the street round the tavern's door from a person's height (30 m
//! and 15 m of the town round) and from above, each with some people, in the game's style and in variations of it; the
//! best of three runs, in milliseconds. `parts`: the game's style with one part of it off. `one`: the game's style
//! alone. `edges`: with and without `fineEdges`, at 540 and 885 lines. `shots`: no times; the pictures as PNG files in
//! DIR, at HOUR (12) and with so many LINES (540). `RT_OWN` in the environment adds numbers to the style's own ones.
#[path = "rooms/png.rs"]
mod png;

use art::people::{Action, Person};
use faces::folk::{Crowd, Known, Shown};
use faces::Stance;
use setting::{Floor, Setting, Spot};
use solid::{Camera, Moment, Show, Styles, Styling, Val, View, ViewKind, World};
use std::sync::{Arc, Mutex};
use std::time::Instant;

const STYLE: &str = include_str!("../../app-game/src/world-style.json");
const RUNS: usize = 3;

static TOLD: Mutex<Option<(Instant, Vec<(String, f64)>)>> = Mutex::new(None);

fn tell(name: &'static str) {
    if let Ok(Some((last, steps))) = TOLD.lock().as_deref_mut() {
        let now = Instant::now();
        let ms = (now - *last).as_secs_f64() * 1000.0;
        match steps.iter_mut().find(|s| s.0 == name) {
            Some(s) => s.1 += ms,
            None => steps.push((name.to_string(), ms)),
        }
        *last = Instant::now();
    }
}
/// Runs `f`; the steps it told, and the whole of it.
fn timed(f: impl FnOnce()) -> (Vec<(String, f64)>, f64) {
    let began = Instant::now();
    *TOLD.lock().unwrap() = Some((began, Vec::new()));
    f();
    let all = began.elapsed().as_secs_f64() * 1000.0;
    (TOLD.lock().unwrap().take().map_or(Vec::new(), |t| t.1), all)
}

/// The game's style with some of its text changed.
fn styles(changes: &[(&str, &str)], view: ViewKind) -> Result<Styles, String> {
    let mut text = STYLE.to_string();
    for (from, to) in changes {
        if !text.contains(from) {
            return Err(format!("the style has no {from}"));
        }
        text = text.replace(from, to);
    }
    let mut styling = Styling::read(&Val::parse(&text)?)?;
    Ok(Styles::of(&mut styling, view))
}

struct Scene {
    name: &'static str,
    world: Arc<World>,
    view: ViewKind,
    inside: bool,
    hour: f64,
    /// Two cameras a step of a moving camera apart.
    cameras: [Camera; 2],
    folk: Arc<World>,
}

fn row(name: &str, cells: &[f64]) {
    println!("  {name:<34}{}", cells.iter().map(|c| format!("{c:>10.1}")).collect::<String>());
}

fn measure(scene: &Scene, set: &Styles, [w, h]: [usize; 2], threads: usize, rough: bool) -> Vec<(String, f64)> {
    let mut best: Vec<(String, f64)> = Vec::new();
    let mut put = |name: String, ms: f64| match best.iter_mut().find(|s| s.0 == name) {
        Some(s) => s.1 = s.1.min(ms),
        None => best.push((name, ms)),
    };
    let mut screen = Vec::new();
    for _ in 0..RUNS {
        let mut v = View::new(w, h);
        v.few = Some(3);
        v.watch = Some(tell);
        v.threads(threads).styled(set, rough);
        let moment = Moment { hour: scene.hour, ..Moment::default() };
        let (_, light) = timed(|| {
            v.set_world(Arc::clone(&scene.world), &moment, &Show { inside: scene.inside, ..Show::default() });
        });
        put("LIGHT (once a world and hour)".into(), light);
        v.look(&scene.cameras[0]).draw(None);
        // the second picture is the usual one: the camera has moved a step
        let (steps, all) = timed(|| {
            v.look(&scene.cameras[1]).draw(None);
        });
        for (name, ms) in steps {
            put(format!("  {name}"), ms);
        }
        put("STILL (a frame of a moving camera)".into(), all);
        v.draw_live(Some(Arc::clone(&scene.folk)), 0.0);
        let (steps, all) = timed(|| {
            v.draw_live(Some(Arc::clone(&scene.folk)), 0.1);
        });
        for (name, ms) in steps {
            put(format!("  live:{name}"), ms);
        }
        put("LIVE (people, a frame)".into(), all);
        v.compose_into(&mut screen);
        let (_, all) = timed(|| v.compose_into(&mut screen));
        put("COMPOSE".into(), all);
    }
    best
}

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let number = |n: usize, or: usize| args.get(n).and_then(|a| a.parse().ok()).unwrap_or(or);
    let (seed, threads, size) = (number(0, 1) as u64, number(1, 12), [number(2, 1152), number(3, 702)]);
    let world = genesis::generate(&genesis::prototype_params(seed));
    let mut setting = Setting::new(&world, Styling::read(&Val::parse(STYLE)?)?);
    let people: Vec<Known> = (0..10).map(|n| Known::new(&Person::from_seed(seed + n), n + 1)).collect();
    let folk = |at: [f64; 3], way: [f64; 2], many: usize| {
        let shown: Vec<Shown> = (0..many)
            .map(|n| {
                let k = n as f64;
                let place = [at[0] + way[0] * (1.0 + 0.9 * (k / 2.0).floor()) + way[1] * (k % 2.0 - 0.5) * 1.4, at[1], at[2] + way[1] * (1.0 + 0.9 * (k / 2.0).floor()) - way[0] * (k % 2.0 - 0.5) * 1.4];
                Shown { id: n as u32, who: &people[n], stance: Stance::at(0, if n % 2 == 0 { Action::Idle } else { Action::Walk }), at: place, turn: 40.0 * k, passed: 0.3 * k, clock: 0.2 * k, hauls: false, with: None, on: None }
            })
            .collect();
        Arc::clone(&Crowd::new().folk(&shown, usize::MAX).world)
    };
    let mut scenes = Vec::new();
    // the largest room of the tavern through its first camera, and the same camera a hand's breadth further
    let tavern = world.places.iter().find(|p| p.kind == world::PlaceKind::Tavern).ok_or("no tavern")?.id;
    let solids = setting.level_world(tavern, 0).ok_or("the tavern has no ground floor")?;
    let set = setting.cameras(tavern, 0).into_iter().next().ok_or("no camera")?;
    let moved = |c: &Camera| Camera { at: [c.at[0] + 0.05, c.at[1], c.at[2] + 0.03], eye: c.eye.map(|e| [e[0] + 0.05, e[1], e[2] + 0.03]), ..c.clone() };
    let z = set.zone;
    let (mx, my) = world::built::Cell::new((z.x0 + z.x1) / 2, (z.y0 + z.y1) / 2).middle();
    let mid = setting.metres(Spot { floor: Floor::In { place: tavern, level: 0 }, x: mx, y: my });
    println!("the tavern's ground floor: {} triangles, {} lamps", solids.nt(), solids.lamps.len());
    scenes.push(Scene { name: "a room of the tavern, its set camera", world: Arc::new(solids), view: ViewKind::Room, inside: true, hour: 14.0, cameras: [set.camera.clone(), moved(&set.camera)], folk: folk([mid[0] - 1.5, mid[1], mid[2] - 1.0], [1.0, 0.0], 6) });
    // the street before the tavern's door from a person's height
    let door = world.places[tavern.index()].entry;
    let unit = world::built::UNIT;
    let them = Spot { floor: Floor::Out, x: door.x * unit + unit / 2, y: (door.y + 1) * unit + unit / 2 };
    let b = setting.metres(them);
    for (round, name) in [(30.0, "the street 30 m round, a person's eyes"), (15.0, "the street 15 m round, a person's eyes")] {
        let solids = setting.street_world(them, round, 14.0, setting::Season::Summer);
        println!("{name}: {} triangles, {} lamps", solids.nt(), solids.lamps.len());
        let eye = Camera { at: [b[0], b[1] + 1.4, b[2]], eye: Some([b[0] + 3.0, b[1] + 1.6, b[2] + 4.0]), fov: 55.0, ..Camera::default() };
        scenes.push(Scene { name, world: Arc::new(solids), view: ViewKind::Above, inside: false, hour: 14.0, cameras: [eye.clone(), moved(&eye)], folk: folk([b[0] - 1.0, b[1], b[2] - 1.0], [0.7, 0.7], 10) });
    }
    // the same world from above, as the street is drawn now: 45 degrees down, no perspective, 18 m across
    let solids = Arc::clone(&scenes[1].world);
    let above = Camera { at: [b[0], 0.0, b[2]], span: 18.0, ..Camera::default() };
    scenes.push(Scene { name: "the street 30 m round, from above", world: solids, view: ViewKind::Above, inside: false, hour: 14.0, cameras: [above.clone(), moved(&above)], folk: folk([b[0] - 1.0, b[1], b[2] - 1.0], [0.7, 0.7], 10) });

    if let (Some("shots"), Some(dir)) = (args.get(4).map(String::as_str), args.get(5)) {
        let (hour, lines) = (number(6, 12) as f64, number(7, 540));
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        // more numbers of the style, as the file writes them: `RT_OWN='"fineEdges":0'`
        let more = std::env::var("RT_OWN").map(|m| format!(",{m}")).unwrap_or_default();
        let own = format!("\"own\":{{\"lines\":{lines}{more}}}");
        for (n, scene) in scenes.iter().enumerate() {
            let set = styles(&[("\"own\":{\"lines\":540}", &own)], scene.view)?;
            let mut v = View::new(size[0], size[1]);
            v.few = Some(3);
            v.threads(threads).styled(&set, false);
            let moment = Moment { hour: if scene.inside { scene.hour } else { hour }, ..Moment::default() };
            v.set_world(Arc::clone(&scene.world), &moment, &Show { inside: scene.inside, ..Show::default() });
            v.look(&scene.cameras[0]).draw(None);
            v.draw_live(Some(Arc::clone(&scene.folk)), 0.0);
            let name: String = scene.name.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
            let file = format!("{dir}/{n}-{name}.png");
            std::fs::write(&file, png::png(&v.compose(), size[0], size[1])).map_err(|e| e.to_string())?;
            println!("{file}");
        }
        return Ok(());
    }
    type Changes = &'static [(&'static str, &'static str)];
    const OWN: &str = "\"own\":{\"lines\":540}";
    let variants: Vec<(&str, Changes, bool)> = if args.get(4).is_some_and(|a| a == "parts") {
        vec![
            ("the game's: old, 540 lines", &[], false),
            ("hard shadows (blur 0)", &[(OWN, "\"own\":{\"lines\":540,\"blur\":0}")], false),
            ("no dark corners (corners 0)", &[(OWN, "\"own\":{\"lines\":540,\"corners\":0}")], false),
            ("no texture", &[(OWN, "\"own\":{\"lines\":540,\"texture\":0}")], false),
            ("no bloom, vignette, noise", &[(OWN, "\"own\":{\"lines\":540,\"bloom\":0,\"vignette\":0,\"noise\":0}")], false),
            ("rough: no shadows of lamps, small map of the sun", &[], true),
        ]
    } else if args.get(4).is_some_and(|a| a == "edges") {
        vec![
            ("the game's: old, 540 lines", &[], false),
            ("every finer point painted (fineEdges 0)", &[(OWN, "\"own\":{\"lines\":540,\"fineEdges\":0}")], false),
            ("old, 885 lines", &[(OWN, "\"own\":{\"lines\":885}")], false),
            ("old, 885 lines, every finer point painted", &[(OWN, "\"own\":{\"lines\":885,\"fineEdges\":0}")], false),
        ]
    } else if args.get(4).is_some_and(|a| a == "one") {
        vec![("the game's: old, 540 lines", &[], false)]
    } else {
        vec![
            ("the game's: old, 540 lines", &[], false),
            ("old, 360 lines", &[(OWN, "\"own\":{\"lines\":360}")], false),
            ("old, 240 lines (the look's own)", &[(OWN, "\"own\":{\"lines\":240}")], false),
            ("old, 540 lines, no palette", &[("\"use\":\"scene\"", "\"use\":\"none\"")], false),
            ("plain look, 540 lines", &[("\"profile\":\"old\"", "\"profile\":\"plain\"")], false),
            ("pixels look, 360 lines", &[("\"profile\":\"old\"", "\"profile\":\"pixels\""), (OWN, "\"own\":{\"lines\":360}")], false),
        ]
    };
    println!("\n{} by {}, {threads} threads, best of {RUNS} (ms)", size[0], size[1]);
    for scene in &scenes {
        println!("\n== {}", scene.name);
        let mut table: Vec<(String, Vec<f64>)> = Vec::new();
        for (n, (_, changes, rough)) in variants.iter().enumerate() {
            let set = styles(changes, scene.view)?;
            for (step, ms) in measure(scene, &set, size, threads, *rough) {
                match table.iter_mut().find(|r| r.0 == step) {
                    Some(r) => {
                        r.1.resize(n, f64::NAN);
                        r.1.push(ms);
                    }
                    None => {
                        let mut cells = vec![f64::NAN; n];
                        cells.push(ms);
                        table.push((step, cells));
                    }
                }
            }
        }
        println!("  {:<34}{}", "", (1..=variants.len()).map(|n| format!("{:>10}", format!("[{n}]"))).collect::<String>());
        for (step, mut cells) in table {
            cells.resize(variants.len(), f64::NAN);
            row(&step, &cells);
        }
    }
    println!();
    for (n, (name, ..)) in variants.iter().enumerate() {
        println!("[{}] {name}", n + 1);
    }
    Ok(())
}
