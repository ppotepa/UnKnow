//! Runs the world with no window and prints what happened, for soak tests and
//! for checking that two runs agree. The town's social life runs as in the
//! game: people talk and pass on news, weigh what they learn, form intents and
//! carry them out, and the board is written and read each morning. With
//! `--log PATH` it also writes the chronicle of the run, as the game does.
//!
//! Options: `--seed N`, `--size N` (32 to 128; a small town of 40 to 48 has a
//! wild and its trouble), `--people N`, `--days N`, `--log PATH`.

#[allow(dead_code)]
#[path = "../../app-game/src/journal.rs"]
mod journal;
#[allow(dead_code)]
#[path = "../../app-game/src/scribe.rs"]
mod scribe;
#[cfg(test)]
mod stage;

use chronicle::Kind;
use journal::{Journal, LogFile};
use kernel::{GameTime, Hash64, PersonId, Unit};
use overmind::{Persona, Society};
use sim::{Happening, Sim};
use town::{Board, Ctx, Life, Report};
use world::{Params, Sheet, Skill, Temperament};

fn percent(value: Unit) -> u32 {
    value.0 as u32 * 100 / 65535
}

/// The slot after the townsfolk that the game gives the player: here a
/// plain person who never acts.
fn nobody() -> Persona {
    let h = Unit::HALF;
    Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } }
}

/// What one day held, for the table.
#[derive(Default)]
struct Tally {
    talks: u32,
    quarrels: u32,
    incidents: u32,
    tellings: u32,
    attacks: u32,
}

/// A town running with no window: the simulation, its people's minds, the
/// board, the town's social life, and the chronicle when one is kept.
pub struct Town {
    pub sim: Sim,
    pub soc: Society,
    pub board: Board,
    pub life: Life,
    pub journal: Journal,
    file: Option<LogFile>,
}

impl Town {
    /// A town of these parameters at 06:00 of the first day, its first morning
    /// done. `journal` keeps the chronicle, or nothing when it is off.
    pub fn new(params: &Params, mut journal: Journal, file: Option<LogFile>) -> Town {
        let world = genesis::generate(params);
        let board = Board::on_square(&world);
        let sim = Sim::new(world);
        let mut soc = Society::from_world(sim.world(), nobody(), sim.now());
        let life = Life::new(&sim, &mut soc);
        journal.begin(sim.world(), sim.now());
        let mut town = Town { sim, soc, board, life, journal, file };
        let mut tally = Tally::default();
        town.drained(&mut tally);
        town.morning();
        town
    }

    /// Writes the town and each person as the simulation holds them.
    fn snapshot(&mut self) {
        self.journal.at = self.sim.now();
        self.journal.snap = self.journal.push(Kind::Snap, None, &Journal::town_line(&self.sim), &[]);
        for i in 0..self.sim.bodies().len() as u32 {
            let line = self.journal.body_line(&self.sim, PersonId(i));
            let who = PersonId(i);
            let text = format!("{line} health:{} beliefs:{}", self.soc.health[i as usize], self.soc.minds.beliefs(who).len());
            self.journal.push(Kind::Snap, None, &text, &[]);
        }
    }

    /// The snapshot and the town's morning.
    fn morning(&mut self) {
        self.snapshot();
        let mut cx = Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
        let reports = self.life.morning(&mut cx);
        self.write(&reports);
    }

    fn write(&mut self, reports: &[Report]) {
        if self.journal.on && !reports.is_empty() {
            self.journal.at = self.sim.now();
            let trouble = self.sim.trouble().is_some();
            self.journal.write_reports(reports, trouble);
        }
    }

    /// Writes the happenings drained, each at its own time, and lets the town
    /// take up each one.
    fn drained(&mut self, tally: &mut Tally) {
        let mut timed = Vec::new();
        self.sim.drain_timed(&mut timed);
        for t in timed {
            self.journal.at = t.at;
            let event = self.journal.happening(&t.what, self.sim.world(), None);
            let mut cx = Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
            let step = self.life.happening(&t, event, &mut cx);
            self.journal.at = t.at;
            if self.journal.on && !step.reports.is_empty() {
                let trouble = self.sim.trouble().is_some();
                self.journal.write_reports(&step.reports, trouble);
            }
            match t.what {
                Happening::Talk { heated: false, .. } => tally.talks += 1,
                Happening::Talk { heated: true, .. } => tally.quarrels += 1,
                Happening::News { .. } => tally.tellings += 1,
                Happening::Incident { .. } => tally.incidents += 1,
                Happening::Attacked { .. } => tally.attacks += 1,
                _ => {}
            }
        }
    }

    /// One game minute: the simulation, what it reported, the people's
    /// intents, and the morning when it comes.
    fn minute(&mut self, tally: &mut Tally) {
        self.sim.advance(GameTime::MINUTE as u32);
        self.drained(tally);
        let mut cx = Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
        let reports = self.life.tick(&mut cx);
        self.write(&reports);
        let now = self.sim.now();
        if now.day() > self.board.day && now.hour() >= 6 {
            self.morning();
        }
        if let Some(f) = self.file.as_mut() {
            f.keep(&self.journal, now);
        }
    }

    /// Advances by whole game minutes.
    fn advance(&mut self, seconds: u32, tally: &mut Tally) {
        for _ in 0..seconds / GameTime::MINUTE as u32 {
            self.minute(tally);
        }
    }

    /// A hash of the whole state: the simulation, the minds and goods, the town's life.
    pub fn hash(&self) -> u64 {
        let mut h = Hash64::new();
        h.u64(self.sim.hash()).u64(self.soc.hash()).u64(self.life.hash());
        for n in &self.board.notes {
            h.bytes(n.text.as_bytes());
        }
        h.finish()
    }

    /// Runs whole days from where it stands, without printing.
    pub fn run_days(&mut self, days: u32) {
        let mut tally = Tally::default();
        self.advance(days * GameTime::DAY as u32, &mut tally);
    }

    /// The end line and the rest of the file.
    fn end(&mut self) {
        self.journal.at = self.sim.now();
        let hash = self.hash();
        self.journal.end(hash);
        if let Some(f) = self.file.as_mut() {
            f.finish(&self.journal);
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
            "--size" => params.size = value.clamp(32, 128) as u16,
            "--people" => params.people = value.clamp(1, 200) as u16,
            "--days" => days = value.clamp(1, 10_000) as u32,
            "--log" => log_path = pair.get(1).cloned(),
            _ => {}
        }
    }

    let file = log_path.as_deref().and_then(LogFile::create);
    let journal = if file.is_some() { Journal::on(&format!("days:{days} headless ")) } else { Journal::off() };
    let mut town = Town::new(&params, journal, file);
    let world = town.sim.world();
    println!("world {} seed {} hash {:016x}", world.name, params.seed, world.hash());
    println!("places {} people {}", world.places.len(), world.people.len());
    match town.sim.trouble() {
        Some(t) => println!("trouble {:?} lair ({}, {}) since day {} severity {}", t.kind, t.lair.x, t.lair.y, t.since, t.severity),
        None => println!("no trouble"),
    }
    println!("day  anxiety irritab suspicion  level  talks quarrels incidents tellings attacks  out-noon out-19:30");
    for day in 1..=days {
        let mut tally = Tally::default();
        // The run starts at 06:00, so six hours in is noon.
        town.advance(6 * 3600, &mut tally);
        let outdoors = town.sim.bodies().iter().filter(|b| b.inside.is_none()).count();
        // Seven and a half hours later it is 19:30, when people are out for the evening.
        town.advance(27_000, &mut tally);
        let evening = town.sim.bodies().iter().filter(|b| b.inside.is_none()).count();
        town.advance(18 * 3600 - 27_000, &mut tally);
        let m = town.sim.mood();
        let Tally { talks, quarrels, incidents, tellings, attacks } = tally;
        println!(
            "{day:>3}  {:>6}% {:>6}% {:>8}% {:>4}%  {talks:>5} {quarrels:>8} {incidents:>9} {tellings:>8} {attacks:>7}  {outdoors:>8} {evening:>9}",
            percent(m.anxiety),
            percent(m.irritability),
            percent(m.suspicion),
            percent(m.level())
        );
        println!("     stores {} strain {}% trouble {}", town.sim.stores(), percent(town.sim.strain().level()), town.sim.trouble().is_some());
    }
    println!("groups {} world mood level {}%", town.sim.groups().len(), percent(town.sim.world_mood().level()));
    println!("state hash {:016x}", town.hash());
    town.end();
}
