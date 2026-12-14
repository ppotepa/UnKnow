//! Runs the world with no window and prints what happened, for soak tests and
//! for checking that two runs agree. With `--log PATH` it also writes the
//! chronicle of what it simulates, as the game does.

#[allow(dead_code)]
#[path = "../../app-game/src/journal.rs"]
mod journal;

use chronicle::Kind;
use journal::{Journal, LogFile};
use kernel::{GameTime, PersonId};
use sim::{Happening, Sim};
use world::Params;

fn percent(value: kernel::Unit) -> u32 {
    value.0 as u32 * 100 / 65535
}

/// The chronicle of a headless run and the file it goes to.
struct Chronicler {
    journal: Journal,
    file: LogFile,
}

impl Chronicler {
    /// Writes the town and each person as the simulation holds them.
    fn snapshot(&mut self, sim: &Sim) {
        self.journal.at = sim.now();
        self.journal.snap = self.journal.push(Kind::Snap, None, &Journal::town_line(sim), &[]);
        for i in 0..sim.bodies().len() as u32 {
            let line = self.journal.body_line(sim, PersonId(i));
            self.journal.push(Kind::Snap, None, &line, &[]);
        }
    }

    /// Writes the happenings drained, each at its own time; a calm talk is left out.
    fn drained(&mut self, sim: &mut Sim, day: &mut Vec<Happening>) {
        let mut timed = Vec::new();
        sim.drain_timed(&mut timed);
        for t in timed {
            self.journal.at = t.at;
            self.journal.happening(&t.what, sim.world(), None);
            day.push(t.what);
        }
        self.file.keep(&self.journal, sim.now());
    }
}

/// Advances the world by `seconds`, a game minute at a time when a chronicle
/// is kept, writing what happened and a snapshot each morning at six.
fn advance(sim: &mut Sim, seconds: u32, log: &mut Option<Chronicler>, day: &mut Vec<Happening>) {
    let Some(c) = log.as_mut() else {
        sim.advance(seconds);
        return;
    };
    let mut left = seconds;
    while left > 0 {
        let step = left.min(GameTime::MINUTE as u32);
        sim.advance(step);
        left -= step;
        c.drained(sim, day);
        let now = sim.now();
        if now.second_of_day() == 6 * GameTime::HOUR {
            c.snapshot(sim);
        }
    }
}

fn main() {
    let mut params = Params::default();
    let mut days = 7u32;
    let mut log_path: Option<String> = None;
    let args: Vec<String> = std::env::args().skip(1).collect();
    for pair in args.chunks(2) {
        let value = pair.get(1).and_then(|v| v.parse::<u64>().ok()).unwrap_or(0);
        match pair[0].as_str() {
            "--seed" => params.seed = value,
            "--size" => params.size = value.clamp(64, 128) as u16,
            "--people" => params.people = value.clamp(1, 200) as u16,
            "--days" => days = value.clamp(1, 10_000) as u32,
            "--log" => log_path = pair.get(1).cloned(),
            _ => {}
        }
    }

    let world = genesis::generate(&params);
    println!("world {} seed {} hash {:016x}", world.name, params.seed, world.hash());
    println!("places {} people {}", world.places.len(), world.people.len());
    let mut sim = Sim::new(world);
    let mut log = log_path.as_deref().and_then(LogFile::create).map(|file| {
        let mut journal = Journal::on(&format!("days:{days} headless "));
        journal.begin(sim.world(), sim.now());
        Chronicler { journal, file }
    });
    let mut happenings = Vec::new();
    if let Some(c) = log.as_mut() {
        c.drained(&mut sim, &mut happenings);
        c.snapshot(&sim);
    }
    match sim.trouble() {
        Some(t) => println!("trouble {:?} lair ({}, {}) since day {} severity {}", t.kind, t.lair.x, t.lair.y, t.since, t.severity),
        None => println!("no trouble"),
    }
    println!("day  anxiety irritab suspicion  level  talks quarrels incidents tellings  out-noon out-19:30");
    for day in 1..=days {
        // The run starts at 06:00, so six hours in is noon.
        advance(&mut sim, 6 * 3600, &mut log, &mut happenings);
        let outdoors = sim.bodies().iter().filter(|b| b.inside.is_none()).count();
        // Seven and a half hours later it is 19:30, when people are out for the evening.
        advance(&mut sim, 27_000, &mut log, &mut happenings);
        let evening = sim.bodies().iter().filter(|b| b.inside.is_none()).count();
        advance(&mut sim, 18 * 3600 - 27_000, &mut log, &mut happenings);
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
    if let Some(c) = log.as_mut() {
        c.journal.at = sim.now();
        c.journal.end(sim.hash());
        c.file.finish(&c.journal);
    }
}
