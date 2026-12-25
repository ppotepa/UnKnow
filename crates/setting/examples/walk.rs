//! How long the game's thread waits for the picture: `cargo run --release -p setting --example walk -- SEED [W H THREADS] [all] [marks]`.
//!
//! A walk through a generated town at 60 frames a second and four tiles a second, from 17:00 to 19:00: along a street,
//! across the square, to the forest's edge, into a tavern, up its stairs, down to its cellar and out again, with ten
//! people round the watcher. Every frame calls what the game calls. It prints for each call the longest time and the
//! 99th percentile on the calling thread, how many frames showed an undrawn piece or another camera, and the memory.
//! `all` tells of every row of such frames and of every world that the painter's thread builds. `marks`: the watcher and
//! four of the others are not lost from sight (`Setting::mark`).
use setting::{Floor, Lies, Lying, Moment, Part, Season, Setting, Spot};
use solid::{yard, Kit, Styling, Take, Val, Weather, World as Solids};
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::hash::Hash;
use std::sync::Arc;
use std::time::{Duration, Instant};
use world::built::{Building, Cell};
use world::things::Kind;
use world::{Params, PlaceKind, Pos, Tile, World};

const STYLE: &str = include_str!("../../app-game/src/world-style.json");
const FRAME: Duration = Duration::from_micros(16_667);
/// Units of the map in a frame: four tiles a second.
const PACE: f64 = 4.0 * 256.0 / 60.0;
/// The frames of the whole walk.
const LONG: usize = 3600;
/// The dark scene of a door or of stairs, in frames.
const SCENE: usize = 18;

/// A part of the walk: where the watcher is in each frame. The next one begins behind a door or on another level.
struct Leg {
    name: &'static str,
    frames: Vec<Spot>,
}

/// The shortest way between two places of a net.
fn way<T: Copy + Eq + Hash>(from: T, to: impl Fn(T) -> bool, next: impl Fn(T) -> Vec<T>) -> Option<Vec<T>> {
    let mut before = HashMap::from([(from, from)]);
    let mut open = VecDeque::from([from]);
    while let Some(p) = open.pop_front() {
        if to(p) {
            let mut out = vec![p];
            while let Some(b) = out.last().map(|p| before[p]).filter(|b| Some(b) != out.last()) {
                out.push(b);
            }
            out.reverse();
            return Some(out);
        }
        for q in next(p) {
            before.entry(q).or_insert_with(|| {
                open.push_back(q);
                p
            });
        }
    }
    None
}
fn streets(world: &World, from: Pos, to: impl Fn(Pos) -> bool) -> Option<Vec<Pos>> {
    let next = |p: Pos| [(1, 0), (-1, 0), (0, 1), (0, -1)].map(|(x, y)| Pos::new(p.x + x, p.y + y)).into_iter().filter(|q| world.map.walkable(*q) && world.map.get(*q) != Tile::Door).collect();
    way(from, to, next)
}
/// The places of each frame along corners of a way.
fn paced(floor: Floor, corners: &[(i32, i32)]) -> Vec<Spot> {
    let mut out = Vec::new();
    let mut over = 0.0;
    for w in corners.windows(2) {
        let (a, b) = ((f64::from(w[0].0), f64::from(w[0].1)), (f64::from(w[1].0), f64::from(w[1].1)));
        let long = (b.0 - a.0).hypot(b.1 - a.1);
        while over < long {
            let s = over / long;
            out.push(Spot { floor, x: (a.0 + (b.0 - a.0) * s) as i32, y: (a.1 + (b.1 - a.1) * s) as i32 });
            over += PACE;
        }
        over -= long;
    }
    out
}
fn outside(name: &'static str, way: &[Pos]) -> Leg {
    let corners: Vec<_> = way.iter().map(|p| (p.x * 256 + 128, p.y * 256 + 128)).collect();
    Leg { name, frames: paced(Floor::Out, &corners) }
}
/// On a level from a cell to another, by way of the middle of each room.
fn within(b: &Building, tile_cm: i32, name: &'static str, nr: i8, from: Cell, to: Cell) -> Leg {
    let floor = Floor::In { place: b.place, level: nr };
    let mut cells = vec![from];
    if let Some(level) = b.level(nr) {
        let lattice = level.lattice(tile_cm);
        let on = |c: Cell| lattice.around(c).collect::<Vec<_>>();
        for room in level.rooms.iter().take(4) {
            let mid = Cell::new((room.cells.x0 + room.cells.x1) / 2, (room.cells.y0 + room.cells.y1) / 2);
            let near = |c: Cell| (c.x - mid.x).abs().max((c.y - mid.y).abs()) <= 2;
            let here = cells[cells.len() - 1];
            cells.extend(way(here, near, on).into_iter().flatten().skip(1));
        }
        let here = cells[cells.len() - 1];
        cells.extend(way(here, |c| c == to, on).into_iter().flatten().skip(1));
    }
    let mut frames = paced(floor, &cells.iter().map(|c| c.middle()).collect::<Vec<_>>());
    if frames.is_empty() {
        let (x, y) = from.middle();
        frames = vec![Spot { floor, x, y }; 60];
    }
    Leg { name, frames }
}

/// The whole walk and the building it goes into.
fn walk(world: &World) -> Result<(Vec<Leg>, &Building), String> {
    let whole = |b: &&Building| b.level(1).is_some() && b.level(-1).is_some();
    let tavern = |b: &&Building| world.places[b.place.index()].kind == PlaceKind::Tavern;
    let b = world.built.iter().filter(whole).find(tavern).or_else(|| world.built.iter().find(whole)).ok_or("no house with stairs and a cellar")?;
    let square = world.places.iter().find(|p| p.kind == PlaceKind::Square).ok_or("no square")?;
    let square = Pos::new(square.corner.x + square.width / 2, square.corner.y + square.height / 2);
    let near = |a: Pos, b: Pos| (a.x - b.x).abs().max((a.y - b.y).abs());
    let middle = streets(world, b.step, |p| near(p, square) <= 2).and_then(|w| w.last().copied()).ok_or("no way to the square")?;
    let homes = world.places.iter().filter(|p| p.kind == PlaceKind::Home).filter_map(|p| streets(world, p.entry, |q| q == middle));
    let street = homes.min_by_key(|w| w.len().abs_diff(40)).ok_or("no home")?;
    let trees = |p: Pos| (-3..=3).flat_map(|y| (-3..=3).map(move |x| (x, y))).filter(|(x, y)| world.map.get(Pos::new(p.x + x, p.y + y)) == Tile::Tree).count();
    let wood = streets(world, middle, |p| trees(p) >= 12).ok_or("no forest")?;
    let back = streets(world, wood[wood.len() - 1], |p| p == b.step).ok_or("no way to the door")?;
    let mut legs = vec![outside("a street to the square", &street), outside("to the forest's edge", &wood), outside("to the tavern", &back)];
    let tile_cm = i32::from(world.params.tile_cm);
    let (up, above, _) = b.link_toward(0, 1).ok_or("no stairs up")?;
    let (down, below, _) = b.link_toward(0, -1).ok_or("no stairs down")?;
    legs.push(within(b, tile_cm, "its ground floor", 0, b.door, up));
    legs.push(within(b, tile_cm, "upstairs", above.0, above.1, above.1));
    legs.push(within(b, tile_cm, "to the cellar's stairs", 0, up, down));
    legs.push(within(b, tile_cm, "the cellar", below.0, below.1, below.1));
    legs.push(within(b, tile_cm, "to the door", 0, down, b.door));
    // out again: the way that is as long as what is left of the time
    let left = LONG.saturating_sub(legs.iter().map(|l| l.frames.len()).sum()) * 4 / 60;
    let homes = world.places.iter().filter_map(|p| streets(world, b.step, |q| q == p.entry));
    legs.push(outside("out again", &homes.min_by_key(|w| w.len().abs_diff(left)).ok_or("no way from the door")?));
    Ok((legs, b))
}

/// The times of each call in milliseconds, in the street and indoors.
#[derive(Default)]
struct Clock(BTreeMap<(&'static str, bool), Vec<f64>>);
impl Clock {
    fn time<T>(&mut self, name: &'static str, indoors: bool, f: impl FnOnce() -> T) -> T {
        let from = Instant::now();
        let out = f();
        self.0.entry((name, indoors)).or_default().push(from.elapsed().as_secs_f64() * 1000.0);
        out
    }
}
/// Frames that showed what they should not, and the longest row of them.
#[derive(Default)]
struct Row {
    all: usize,
    now: usize,
    longest: usize,
}
impl Row {
    fn say(&mut self, wrong: bool) {
        self.now = if wrong { self.now + 1 } else { 0 };
        self.all += usize::from(wrong);
        self.longest = self.longest.max(self.now);
    }
}

fn run(seed: u64, [w, h, threads]: [usize; 3], tell: bool, marks: bool) -> Result<(), String> {
    let world = genesis::generate(&Params { seed, ..Params::default() });
    let (legs, b) = walk(&world)?;
    let all: usize = legs.iter().map(|l| l.frames.len()).sum();
    println!("seed {seed}, {w} by {h}, {threads} threads: {all} frames, {:.0} s", all as f64 / 60.0);
    let from = Instant::now();
    let mut setting = Setting::new(&world, Styling::read(&Val::parse(STYLE)?)?);
    setting.size(w, h, threads);
    println!("Setting::new and size: {:.1} ms", from.elapsed().as_secs_f64() * 1000.0);
    let mut one = Kit::new();
    yard::walker(&mut one);
    let door = b.level(0).and_then(|l| l.openings.iter().position(|o| o.cells.holds(b.door.x, b.door.y))).unwrap_or(0);
    let door = Part::Door { place: b.place, level: 0, opening: door };
    let things: Vec<Lying> = (0..8).map(|n| Lying { id: n, kind: Kind::Basket, count: 1, lies: Lies::Tile(Pos::new(b.step.x + n as i32 - 4, b.step.y + 2)) }).collect();
    let (mut clock, mut gaps, mut old, mut memory, mut n) = (Clock::default(), Row::default(), Row::default(), [0; 2], 0);
    let mut next = Instant::now();
    let moment = |n: usize| Moment { hour: 17.0 + 2.0 * n as f64 / all as f64, weather: Weather::Clear, season: Season::Summer, day: 1 };
    setting.lay(&things);
    let (mut last, mut built): (Option<Spot>, _) = (None, setting.street_times());
    for leg in &legs {
        let (first, indoors) = (leg.frames[0], leg.frames[0].floor != Floor::Out);
        // the dark scene: the game goes on, the picture is not shown
        let (began, mut ready) = (Instant::now(), None);
        let slow = gaps.all;
        clock.time("prepare", indoors, || setting.prepare(first, &moment(n)));
        let scene = if last.is_none_or(|l| l.floor != first.floor) { SCENE } else { 0 };
        for _ in 0..scene {
            if let Some(eye) = last {
                clock.time("watch", indoors, || setting.watch(eye, &moment(n)));
            }
            clock.time("work", indoors, || setting.work(2.0));
            next += FRAME;
            std::thread::sleep(next.saturating_duration_since(Instant::now()));
        }
        for &eye in &leg.frames {
            let at = moment(n);
            if marks {
                clock.time("mark", indoors, || setting.mark(&[0, 1, 2, 3, 4]));
            }
            clock.time("watch", indoors, || setting.watch(eye, &at));
            clock.time("lay", indoors, || setting.lay(&things));
            let far = (f64::from(eye.x - b.step.x * 256 - 128)).hypot(f64::from(eye.y - b.step.y * 256 - 128)) / 256.0;
            clock.time("part", indoors, || setting.part(door, (2.5 - far).clamp(0.0, 1.0), true));
            let done = clock.time("work", indoors, || setting.work(2.0));
            let (mut folk, [x, y, z], t) = (Solids::new(), setting.metres(eye), n as f64 / 60.0);
            // in the street round the watcher, indoors where the plan has people stand
            let stands: Vec<Cell> = match eye.floor {
                Floor::In { level, .. } => b.level(level).map_or(Vec::new(), |l| l.stations.iter().map(|s| s.stand).collect()),
                Floor::Out => Vec::new(),
            };
            folk.take(&one.mesh, &Take { at: [x, y, z], turn: t * 40.0, thing: 0, ..Take::default() });
            for k in 1..10_i32 {
                let (a, r) = (f64::from(k) * 0.63 + t * 0.2, 1.0 + 0.6 * f64::from(k));
                let at = match stands.get(k as usize * 7 % stands.len().max(1)) {
                    Some(c) => setting.metres(Spot { floor: eye.floor, x: c.middle().0, y: c.middle().1 }),
                    None => [x + r * a.cos(), y, z + r * a.sin()],
                };
                folk.take(&one.mesh, &Take { at, turn: a * 57.3, thing: k, ..Take::default() });
            }
            let folk = Arc::new(folk);
            clock.time("draw", indoors, || setting.draw(Some(folk), t).len());
            let took = clock.0[&("draw", indoors)].last().copied().unwrap_or(0.0);
            if tell && !indoors && took > 8.0 {
                let now = setting.street_times();
                println!("  frame {n}: draw {took:.1} ms, what moves {:.1}, put together {:.1}", now.live, now.compose);
            }
            clock.time("see and pick", indoors, || (setting.see(eye, 170), setting.pick(w as f64 / 2.0, h as f64 / 2.0)));
            if done >= 1.0 && ready.is_none() {
                ready = Some(began.elapsed().as_secs_f64() * 1000.0);
            }
            let (many, before, now) = (setting.gaps(), gaps.now, setting.street_times());
            gaps.say(many > 0);
            if tell && (many > 0) != (before > 0) {
                println!("  frame {n}: {many} undrawn after a row of {before}");
            }
            if tell && (now.build, now.maps) != (built.build, built.maps) {
                println!("  frame {n}: {now:?}");
            }
            built = now;
            old.say(setting.ready() < 1.0);
            if n % 30 == 0 {
                memory = std::array::from_fn(|k| setting.bytes()[k].max(memory[k]));
            }
            (n, last) = (n + 1, Some(eye));
            next += FRAME;
            let now = Instant::now();
            // a frame that is late does not hurry the next ones
            next = next.max(now);
            std::thread::sleep(next - now);
        }
        println!("{}: {} frames, whole after {:.0} ms, {} frames with something undrawn", leg.name, leg.frames.len(), ready.unwrap_or(f64::NAN), gaps.all - slow);
    }
    println!("call, where: longest, 99th percentile, middle (ms)");
    for ((name, indoors), mut t) in clock.0 {
        t.sort_by(f64::total_cmp);
        let of = |much: f64| t[((t.len() - 1) as f64 * much) as usize];
        println!("  {name}, {}: {:.2}, {:.2}, {:.2}; {} over 8 ms of {}", if indoors { "indoors" } else { "street" }, of(1.0), of(0.99), of(0.5), t.iter().filter(|t| **t > 8.0).count(), t.len());
    }
    println!("frames with an undrawn piece or another camera: {}, longest {:.0} ms", gaps.all, gaps.longest as f64 * 16.7);
    println!("frames in the light before: {}, longest {:.0} ms", old.all, old.longest as f64 * 16.7);
    println!("memory: street {} MB, insides {} MB; {:?}", memory[0] >> 20, memory[1] >> 20, setting.street_times());
    Ok(())
}

fn main() {
    let [tell, marks] = ["all", "marks"].map(|word| std::env::args().any(|a| a == word));
    let args: Vec<usize> = std::env::args().skip(1).filter_map(|a| a.parse().ok()).collect();
    let done = match args[..] {
        [seed] => run(seed as u64, [1152, 918, 12], tell, marks),
        [seed, w, h, threads] => run(seed as u64, [w, h, threads], tell, marks),
        _ => Err("usage: walk SEED [W H THREADS] [all] [marks]".into()),
    };
    if let Err(e) = done {
        eprintln!("{e}");
        std::process::exit(2);
    }
}
