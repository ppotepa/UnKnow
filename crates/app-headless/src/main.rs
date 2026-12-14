//! Runs the world with no window and prints what happened, for soak tests and
//! for checking that two runs agree. The town's social life runs as in the
//! game: people talk and pass on news, weigh what they learn, form intents and
//! carry them out, and the board is written and read each morning. With
//! `--log PATH` it also writes the chronicle of the run, as the game does.
//!
//! Options: `--seed N`, `--size N` (32 to 128; a small town of 40 to 48 has a
//! wild and its trouble), `--people N`, `--days N`, `--log PATH`, `--record PATH`,
//! `--record-run PATH`, and `--group-conversations`. Use `--retain-log` to
//! benchmark retaining written lines in memory. `--help` prints these options.

#[allow(dead_code)]
#[path = "../../app-game/src/journal.rs"]
mod journal;
#[allow(dead_code)]
#[path = "../../app-game/src/scribe.rs"]
mod scribe;
#[cfg(test)]
mod requests;
#[cfg(test)]
mod stage;

mod verify;
mod run_record;

use std::io::{BufWriter, Write};
use chronicle::Kind;
use journal::{Journal, LogFile};
use kernel::{GameTime, PersonId, Unit};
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

fn ensure_record_modes(legacy: Option<&str>, run: Option<&str>) -> std::io::Result<()> {
    if legacy.is_some() && run.is_some() {
        Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, "--record and --record-run are mutually exclusive"))
    } else {
        Ok(())
    }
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
    choices: Option<BufWriter<std::fs::File>>,
    run_choices: Option<run_record::RunWriter>,
    capture_choices: bool,
    captured_choices: Vec<String>,
}

#[derive(Default)]
struct RunSetup {
    days: u32,
    capture_choices: bool,
    group_conversations: bool,
}

impl Town {
    /// A town of these parameters at 06:00 of the first day, its first morning
    /// done. `journal` keeps the chronicle, or nothing when it is off.
    pub fn new(params: &Params, journal: Journal, file: Option<LogFile>) -> Town {
        Self::start(params, journal, file, None, None, RunSetup::default()).expect("start town")
    }

    fn start(params: &Params, mut journal: Journal, file: Option<LogFile>, choices: Option<BufWriter<std::fs::File>>, run_file: Option<std::fs::File>, setup: RunSetup) -> std::io::Result<Town> {
        let RunSetup { days, capture_choices, group_conversations } = setup;
        let world = genesis::generate(params);
        let run_choices = run_file.map(|file| run_record::RunWriter::new(file, params, days, world.hash(), group_conversations)).transpose()?;
        let board = Board::on_square(&world);
        let sim = Sim::new(world);
        let mut soc = Society::from_world(sim.world(), nobody(), sim.now());
        let mut life = Life::new(&sim, &mut soc);
        if group_conversations { life.enable_group_conversations(); }
        life.record_choices(choices.is_some() || run_choices.is_some() || capture_choices);
        journal.begin(sim.world(), sim.now());
        let mut town = Town { sim, soc, board, life, journal, file, choices, run_choices, capture_choices, captured_choices: Vec::new() };
        let mut tally = Tally::default();
        town.drained(&mut tally);
        town.morning();
        Ok(town)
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
            let event = self.journal.timed_happening(&t, &self.sim, None);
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

    /// Retain the sub-minute remainder. Output is outside the town clock.
    fn advance(&mut self, mut seconds: u32, tally: &mut Tally) -> std::io::Result<()> {
        while seconds != 0 {
            let span = if self.file.is_some() || self.choices.is_some() || self.run_choices.is_some() || self.capture_choices { seconds.min(GameTime::MINUTE as u32) } else { seconds };
            town::advance(&mut Driver { town: self, tally }, span);
            if let Some(file) = &mut self.file {
                file.batch(&mut self.journal)?;
            }
            let produced = if self.choices.is_some() || self.run_choices.is_some() || self.capture_choices { self.life.take_records() } else { Vec::new() };
            if let Some(out) = &mut self.choices { for line in &produced { writeln!(out, "{line}")?; } }
            if let Some(out) = &mut self.run_choices { for line in &produced { out.row(line)?; } }
            if self.capture_choices { self.captured_choices.extend(produced); }
            seconds -= span;
        }
        Ok(())
    }

    /// A hash of the whole state: the simulation, the minds and goods, the town's life.
    pub fn hash(&self) -> u64 {
        town::domain_hash(&self.sim, &self.soc, &self.life, &self.board)
    }

    /// Runs whole days from where it stands, without printing.
    pub fn run_days(&mut self, days: u32) {
        let mut tally = Tally::default();
        self.advance(days * GameTime::DAY as u32, &mut tally).expect("run without a file");
    }

    /// The end line and the rest of the file.
    fn end(&mut self) -> std::io::Result<Option<run_record::Receipt>> {
        if let Some(out) = &mut self.choices { out.flush()?; }
        self.journal.at = self.sim.now();
        let hash = self.hash();
        self.journal.end(hash);
        if let Some(f) = self.file.as_mut() {
            f.finish(&mut self.journal)?;
        }
        self.run_choices.take().map(|out| out.finish(hash)).transpose()
    }

    fn take_captured_choices(&mut self) -> Vec<String> { std::mem::take(&mut self.captured_choices) }
}

struct Driver<'a> {
    town: &'a mut Town,
    tally: &'a mut Tally,
}

impl town::Timeline for Driver<'_> {
    fn simulation(&mut self) -> &mut Sim { &mut self.town.sim }
    fn resolve(&mut self) { self.town.drained(self.tally); }
    fn minute(&mut self) {
        let t = &mut self.town;
        let reports = t.life.tick(&mut Ctx { sim: &mut t.sim, soc: &mut t.soc, board: &mut t.board });
        t.write(&reports);
    }
    fn morning(&mut self) { self.town.morning(); }
}

fn main() -> std::io::Result<()> {
    let mut params = Params::default();
    let mut days = 7u32;
    let mut log_path: Option<String> = None;
    let mut record_path: Option<String> = None;
    let mut record_run_path: Option<String> = None;
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if args.as_slice() == ["--help"] {
        println!("uknown-headless [OPTIONS]\n\
  --seed N                  World seed\n\
  --size N                  World size (32 to 128)\n\
  --people N                Town population (1 to 200)\n\
  --days N                  Days to simulate (1 to 10000)\n\
  --log PATH                Write the chronicle\n\
  --record PATH             Write legacy choice records\n\
  --record-run PATH         Write a strict replayable run record\n\
  --group-conversations     Enable opt-in group conversations\n\
  --retain-log              Retain written log lines in memory\n\
  --verify-record PATH      Verify a decision record or run\n\
  --verify-run PATH         Strictly verify and replay a run record\n\
  --help                    Show this help");
        return Ok(());
    }
    if args.first().is_some_and(|s| s == "--verify-record" || s == "--verify-run") {
        return match args.as_slice() {
            [flag, path] if flag == "--verify-record" => verify::verify(path),
            [flag, path] if flag == "--verify-run" => verify::verify_run(path),
            _ => Err(std::io::Error::other("expected one verifier flag and a file path")),
        };
    }
    let retain = args.iter().any(|a| a == "--retain-log");
    args.retain(|a| a != "--retain-log");
    let group_conversations = args.iter().any(|a| a == "--group-conversations");
    args.retain(|a| a != "--group-conversations");
    for pair in args.chunks(2) {
        let value = pair.get(1).and_then(|v| v.parse::<u64>().ok()).unwrap_or(0);
        match pair[0].as_str() {
            "--seed" => params.seed = value,
            "--size" => params.size = value.clamp(32, 128) as u16,
            "--people" => params.people = value.clamp(1, 200) as u16,
            "--days" => days = value.clamp(1, 10_000) as u32,
            "--log" | "--record" | "--record-run" if pair.len() != 2 => return Err(std::io::Error::other("missing output path")),
            "--log" => log_path = pair.get(1).cloned(),
            "--record" => record_path = pair.get(1).cloned(),
            "--record-run" => record_run_path = pair.get(1).cloned(),
            _ => {}
        }
    }

    ensure_record_modes(record_path.as_deref(), record_run_path.as_deref())?;
    let decision_path = record_path.as_deref().or(record_run_path.as_deref());
    journal::separate_outputs(log_path.as_deref(), decision_path)?;
    if let Some(record) = decision_path {
        if std::path::Path::new(record).try_exists()? {
            return Err(std::io::Error::new(std::io::ErrorKind::AlreadyExists, "use a new decision output file"));
        }
    }
    let mut file = log_path.as_deref().map(LogFile::create).transpose()?;
    // Each export owns its file. Refuse to mix separate runs or overwrite an alias of the log.
    let choices = record_path.map(std::fs::File::create_new).transpose()?.map(BufWriter::new);
    let run_choices = record_run_path.map(std::fs::File::create_new).transpose()?;
    if let Some(output) = &mut file { output.retain = retain; }
    let journal = if file.is_some() { Journal::on(&format!("days:{days} headless ")) } else { Journal::off() };
    let setup = RunSetup { days, capture_choices: false, group_conversations };
    let mut town = Town::start(&params, journal, file, choices, run_choices, setup)?;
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
        town.advance(6 * 3600, &mut tally)?;
        let outdoors = town.sim.bodies().iter().filter(|b| b.inside.is_none()).count();
        // Seven and a half hours later it is 19:30, when people are out for the evening.
        town.advance(27_000, &mut tally)?;
        let evening = town.sim.bodies().iter().filter(|b| b.inside.is_none()).count();
        town.advance(18 * 3600 - 27_000, &mut tally)?;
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
    if let Some(receipt) = town.end()? { println!("{}", receipt.recorded_line()); }
    println!("state hash {:016x}", town.hash());
    Ok(())
}
