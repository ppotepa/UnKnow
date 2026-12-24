//! How soon a change shows: `cargo run --release -p setting --example change -- SEED [W H THREADS] [OUT_DIR]`.
//!
//! In a street that is wholly drawn a thing is put down beside the watcher, a front door is moved for the first time, a
//! tree is felled, a field tile is dug up and the notice board is put up. For each it prints the time from the call to
//! the picture that shows it, at 60 frames a second. With a folder the pictures after each, the watcher under a tree and
//! behind a house, and the steps of a door's dark scene are written there.
#[path = "rooms/png.rs"]
mod png;

use setting::{Door, Floor, Lies, Lying, Moment, Part, Season, Setting, Spot};
use solid::{yard, Kit, Styling, Take, Val, Weather, World as Solids};
use std::sync::Arc;
use std::time::{Duration, Instant};
use world::things::Kind;
use world::{Params, PlaceKind, Pos, Tile, World};

const STYLE: &str = include_str!("../../app-game/src/world-style.json");
const FRAME: Duration = Duration::from_micros(16_667);

/// A game that watches from one spot.
struct Game {
    setting: Setting,
    eye: Spot,
    moment: Moment,
    size: [usize; 2],
    out: Option<String>,
    one: Kit,
}
impl Game {
    fn frame(&mut self) -> Vec<u8> {
        self.setting.watch(self.eye, &self.moment);
        self.setting.work(2.0);
        let mut folk = Solids::new();
        folk.take(&self.one.mesh, &Take { at: self.setting.metres(self.eye), thing: 1, ..Take::default() });
        self.setting.draw(Some(Arc::new(folk)), 1.0).to_vec()
    }
    fn go(&mut self, eye: Spot) {
        self.eye = eye;
        self.setting.watch(eye, &self.moment);
        while self.setting.work(1000.0) < 1.0 {}
        // all that is wanted beside it, too
        for _ in 0..120 {
            self.frame();
            std::thread::sleep(FRAME);
        }
    }
    /// The time from a change to the first picture that differs.
    fn time(&mut self, name: &str, change: impl FnOnce(&mut Setting)) {
        let before = self.frame();
        let from = Instant::now();
        change(&mut self.setting);
        let said = from.elapsed().as_secs_f64() * 1000.0;
        loop {
            let now = self.frame();
            if now != before {
                break;
            }
            if from.elapsed().as_secs() > 5 {
                println!("{name}: no change in five seconds");
                return;
            }
            std::thread::sleep(Duration::from_millis(4));
        }
        println!("{name}: seen after {:.0} ms (the call itself {said:.1} ms)", from.elapsed().as_secs_f64() * 1000.0);
        for _ in 0..60 {
            self.frame();
            std::thread::sleep(FRAME);
        }
        self.keep(name);
    }
    fn keep(&mut self, name: &str) {
        if let Some(out) = self.out.clone() {
            let picture = self.frame();
            write(&out, name, &picture, self.size);
        }
    }
}
fn write(out: &str, name: &str, picture: &[u8], [w, h]: [usize; 2]) {
    let file = format!("{out}/{}.png", name.replace(' ', "-"));
    if let Err(e) = std::fs::write(&file, png::png(picture, w, h)) {
        eprintln!("{file}: {e}");
    }
}
fn spot(p: Pos) -> Spot {
    Spot { floor: Floor::Out, x: p.x * 256 + 128, y: p.y * 256 + 128 }
}
/// The tile of a kind nearest to a place with a way beside it, and that way.
fn nearest(world: &World, to: Pos, kind: Tile) -> Option<(Pos, Pos)> {
    let n = world.map.size();
    let all = (6..n - 6).flat_map(|y| (6..n - 6).map(move |x| Pos::new(x, y))).filter(|p| world.map.get(*p) == kind);
    let beside = |p: Pos| [(0, -1), (1, 0), (-1, 0), (0, 1)].map(|(x, y)| Pos::new(p.x + x, p.y + y)).into_iter().find(|q| world.map.walkable(*q));
    all.filter_map(|p| Some((p, beside(p)?))).min_by_key(|(p, _)| (p.x - to.x).abs() + (p.y - to.y).abs())
}

fn run(seed: u64, [w, h, threads]: [usize; 3], out: Option<String>) -> Result<(), String> {
    let mut world = genesis::generate(&Params { seed, ..Params::default() });
    let square = world.places.iter().find(|p| p.kind == PlaceKind::Square).ok_or("no square")?.clone();
    let middle = Pos::new(square.corner.x + square.width / 2, square.corner.y + square.height / 2);
    let mut setting = Setting::new(&world, Styling::read(&Val::parse(STYLE)?)?);
    setting.size(w, h, threads);
    setting.mark(&[1]);
    let mut one = Kit::new();
    yard::walker(&mut one);
    let moment = Moment { hour: 15.0, weather: Weather::Clear, season: Season::Summer, day: 1 };
    let mut game = Game { setting, eye: spot(middle), moment, size: [w, h], out, one };
    game.go(spot(middle));
    game.keep("square");
    game.time("a thing put down", |s| s.lay(&[Lying { id: 5, kind: Kind::Barrel, count: 1, lies: Lies::Tile(Pos::new(middle.x + 1, middle.y + 1)) }]));
    game.time("the notice board", |s| s.board(Some(Pos::new(middle.x - 2, middle.y))));
    let b = world.built.iter().find(|b| world.places[b.place.index()].kind == PlaceKind::Tavern).ok_or("no tavern")?.clone();
    game.go(spot(b.step));
    game.keep("tavern");
    let opening = b.level(0).and_then(|l| l.openings.iter().position(|o| o.cells.holds(b.door.x, b.door.y))).ok_or("no door")?;
    game.time("a door moved for the first time", |s| s.part(Part::Door { place: b.place, level: 0, opening }, 0.6, true));
    for (name, kind) in [("a tree felled", Tile::Tree), ("a crop taken", Tile::Field)] {
        let Some((at, beside)) = nearest(&world, middle, kind) else { continue };
        game.go(spot(beside));
        game.keep(&format!("before {name}"));
        world.map.set(at, Tile::Grass);
        let mut same = false;
        game.time(name, |s| same = s.change(&world));
        assert!(same, "the houses are the same");
    }
    let behind = Pos::new(world.places[b.place.index()].corner.x + 2, world.places[b.place.index()].corner.y - 1);
    game.go(spot(behind));
    game.keep("behind the tavern");
    let from = Instant::now();
    let mut door = game.setting.door_of(b.place, opening).ok_or("no front door")?;
    for step in 0..=4 {
        let picture = door.picture(f64::from(step) / 4.0).to_vec();
        if let Some(out) = &game.out {
            write(out, &format!("door {step}"), &picture, Door::SIZE);
        }
    }
    println!("five steps of a door's scene: {:.0} ms", from.elapsed().as_secs_f64() * 1000.0);
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let numbers: Vec<usize> = args.iter().filter_map(|a| a.parse().ok()).collect();
    let out = args.iter().find(|a| a.parse::<usize>().is_err()).cloned();
    let done = match numbers[..] {
        [seed] => run(seed as u64, [1152, 918, 6], out),
        [seed, w, h, threads] => run(seed as u64, [w, h, threads], out),
        _ => Err("usage: change SEED [W H THREADS] [OUT_DIR]".into()),
    };
    if let Err(e) = done {
        eprintln!("{e}");
        std::process::exit(2);
    }
}
