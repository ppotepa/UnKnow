//! How long each step of a picture takes: `cargo run --release -p solid --example speed -- [THREADS ...]`.
//!
//! The yard from above and in a room, at three sizes of the screen, in the first styling and in the look "As it is", and
//! a piece of street of 256 by 256 points; the best of five runs, in milliseconds, once for each number of threads named
//! (1 when none is). The view tells the steps as they end (`View::watch`), the clock is here.
use solid::looks::{start, Look};
use solid::{yard, Camera, Kit, Moment, Renderer, Show, Styles, Take, View, ViewKind, World};
use std::sync::{Arc, Mutex};
use std::time::Instant;

const RUNS: usize = 5;

/// The steps told since `begin`, each with its milliseconds, in the order they first came.
static TOLD: Mutex<Option<(Instant, Steps)>> = Mutex::new(None);
type Steps = Vec<(String, f64)>;

fn put(steps: &mut Steps, name: &str, ms: f64, join: fn(f64, f64) -> f64) {
    match steps.iter_mut().find(|s| s.0 == name) {
        Some(s) => s.1 = join(s.1, ms),
        None => steps.push((name.to_string(), ms)),
    }
}
fn tell(name: &'static str) {
    if let Ok(Some((last, steps))) = TOLD.lock().as_deref_mut() {
        let now = Instant::now();
        put(steps, name, (now - *last).as_secs_f64() * 1000.0, |a, b| a + b);
        *last = Instant::now();
    }
}
/// Runs `f` and gives the steps it told, with the whole of it under `name`; the rest of the time falls to the last step.
fn timed(name: &str, f: impl FnOnce()) -> Steps {
    let began = Instant::now();
    if let Ok(mut told) = TOLD.lock() {
        *told = Some((began, Steps::new()));
    }
    f();
    let all = began.elapsed().as_secs_f64() * 1000.0;
    let mut steps = TOLD.lock().ok().and_then(|mut t| t.take()).map_or(Steps::new(), |t| t.1);
    steps.push((name.to_string(), all));
    steps
}

fn walkers(places: &[[f64; 2]]) -> Arc<World> {
    let (mut k, mut w) = (Kit::new(), World::new());
    yard::walker(&mut k);
    for (n, &[x, z]) in places.iter().enumerate() {
        w.take(&k.mesh, &Take { at: [x, 0.0, z], turn: 40.0 * n as f64, thing: n as i32, ..Take::default() });
    }
    Arc::new(w)
}

fn styles(look: Option<&'static Look>, view: ViewKind) -> Styles {
    let mut styling = start();
    if let Some(look) = look {
        for id in Renderer::ALL {
            let one = styling.of_mut(id);
            (one.profile, one.from, one.own) = (look, None, Vec::new());
        }
    }
    Styles::of(&mut styling, view)
}

/// The best time of each step over some runs.
fn measure(world: &Arc<World>, view: ViewKind, look: Option<&'static Look>, [w, h]: [usize; 2], threads: usize) -> Steps {
    let camera = match view {
        ViewKind::Above => Camera { at: [0.5, 0.6, 0.0], yaw: 25.0, span: 9.0, ..Camera::default() },
        ViewKind::Room => Camera { eye: Some([1.2, 1.5, 2.6]), at: [-1.5, 1.2, -2.0], fov: 62.0, ..Camera::default() },
    };
    let set = styles(look, view);
    let one = walkers(&[[-0.4, 1.1]]);
    let ten = walkers(&std::array::from_fn::<_, 10, _>(|n| [-2.2 + 0.65 * (n % 5) as f64, 1.0 - 0.9 * (n / 5) as f64]));
    let (mut best, mut screen) = (Steps::new(), Vec::new());
    for _ in 0..RUNS {
        let mut v = View::new(w, h);
        v.watch = Some(tell);
        v.threads(threads).styled(&set, false).look(&camera);
        let moment = Moment { hour: 21.0, ..Moment::default() };
        let mut all = timed("LIGHT", || {
            v.set_world(Arc::clone(world), &moment, &Show { inside: view == ViewKind::Room, ..Show::default() });
        });
        all.extend(timed("PICTURE", || {
            v.draw(Some(Arc::clone(&ten)));
        }));
        // the second moment is the usual one: it takes away what the first one drew
        v.draw_live(Some(Arc::clone(&one)), 0.0);
        all.extend(timed("ONE WALKS", || {
            v.draw_live(Some(Arc::clone(&one)), 0.1);
        }));
        v.draw_live(Some(Arc::clone(&ten)), 0.2);
        let steps = timed("TEN WALK", || {
            v.draw_live(Some(Arc::clone(&ten)), 0.3);
        });
        all.extend(steps.into_iter().map(|(name, ms)| (name.replace("  ", "  ten, "), ms)));
        v.compose_into(&mut screen);
        all.extend(timed("COMPOSE", || {
            v.compose_into(&mut screen);
        }));
        for (name, ms) in all {
            put(&mut best, &name, ms, f64::min);
        }
    }
    best
}

fn main() {
    let mut threads: Vec<usize> = std::env::args().skip(1).filter_map(|a| a.parse().ok()).collect();
    if threads.is_empty() {
        threads.push(1);
    }
    let world = Arc::new(yard::world());
    let looks = [("first styling", None), ("as it is", Look::named("plain"))];
    for n in threads {
        for (view, name) in [(ViewKind::Above, "from above"), (ViewKind::Room, "in a room")] {
            for (look, set) in looks {
                let mut sizes = vec![[320, 200], [640, 400], [1152, 918]];
                if view == ViewKind::Above {
                    sizes.insert(0, [256, 256]);
                }
                let all: Vec<Steps> = sizes.iter().map(|&size| measure(&world, view, set, size, n)).collect();
                println!("\n{name}, {look}, {n} threads (ms){}", sizes.iter().map(|[w, h]| format!("{:>12}", format!("{w}x{h}"))).collect::<String>());
                for (step, _) in all.last().into_iter().flatten() {
                    let row = all.iter().map(|s| s.iter().find(|s| s.0 == *step).map_or("            -".into(), |s| format!("{:12.2}", s.1)));
                    println!("  {step:<38}{}", row.collect::<String>());
                }
            }
        }
    }
}
