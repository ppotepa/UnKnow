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
// What the two files above read and build: claims, as the game's own.
#[allow(dead_code)]
#[path = "../../app-game/src/reads.rs"]
mod reads;
#[allow(dead_code)]
#[path = "../../app-game/src/claims.rs"]
mod claims;
#[cfg(test)]
mod requests;
#[cfg(test)]
mod stage;

mod verify;
mod run_record;
mod chat_script;
mod player_script;
mod metrics;
mod setting;
mod speechlog;
mod predictlog;
mod pairs;
mod save;
mod probe;
mod person_reward;
mod trainlog;
mod weights;
mod leader_run;
mod bands;
mod dialogs;
mod integration;
#[cfg(test)] mod lines_pin;

use std::io::{BufWriter, Write};
use chronicle::Kind;
use journal::{Journal, LogFile};
use kernel::{GameTime, PersonId, Unit};
use overmind::{Persona, Society};
use sim::{Happening, Sim};
use town::{Board, Ctx, Life, Report};
use world::{Params, Sheet, Skill, Temperament};

/// `WHO:DAY` of `--plant-rumour` and `--plant-false`.
fn plant_arg(word: &str, flag: &str) -> std::io::Result<(u32, u32)> {
    let bad = || std::io::Error::other(format!("{flag} needs WHO:DAY, a person number and a day from 1"));
    let (who, day) = word.split_once(':').ok_or_else(bad)?;
    let (who, day) = (who.parse::<u32>().map_err(|_| bad())?, day.parse::<u32>().map_err(|_| bad())?);
    if day == 0 { return Err(bad()); }
    Ok((who, day))
}

/// Gives a person one belief, as hearsay (a rumour: an incident of code 1 at the first place, on the day) or as told
/// with high confidence (false: the person after them feels contempt for the one after that, which no deed bears out).
/// The belief `--plant-rumour` (a rumour) or `--plant-false` (a false belief) gives person `who` on `day`.
fn planted_claim(who: u32, rumour: bool, day: u32, n: u32) -> know::claim::Claim {
    use know::claim::build::{feels, incident};
    if rumour {
        incident(1, kernel::PlaceId(0), day)
    } else {
        feels(kernel::PersonId((who + 1) % n), world::Feeling::Contempt, kernel::PersonId((who + 2) % n))
    }
}

fn plant(town: &mut Town, who: u32, rumour: bool, day: u32) {
    let n = town.sim.world().people.len() as u32;
    if n == 0 { return; }
    let now = town.sim.now();
    let held = if rumour {
        know::Held::own(planted_claim(who, true, day, n), world::Evidence::Hearsay, Unit::from_percent(50), now)
    } else {
        know::Held::own(planted_claim(who, false, day, n), world::Evidence::Told, Unit::from_percent(90), now)
    };
    town.soc.minds.learn_held(kernel::PersonId(who % n), held);
}

/// How many people hold the planted belief (read-only; a line of the day under `--plant-rumour` and `--plant-false`).
fn planted_holders(town: &Town, who: u32, rumour: bool, planted_day: u32) -> usize {
    let n = town.sim.world().people.len() as u32;
    if n == 0 { return 0; }
    let claim = planted_claim(who, rumour, planted_day, n);
    (0..n).filter(|&p| town.soc.minds.held(kernel::PersonId(p), &claim).is_some()).count()
}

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
    /// Conversations (quiet or heated) each person took part in, by person number.
    by_person: Vec<u32>,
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
    /// Per-tick wall-clock samples, only with `--timing`; never read by the simulation.
    timing: Option<Timing>,
    /// Legacy lines collected for `--speech-metrics`; read-only, never in the hash.
    metrics: Option<metrics::Collector>,
    /// How many ledger entries the journal has already written as transfer lines.
    ledger_seen: usize,
    /// `--events PATH`: one row for each happening the simulation resolved (day, second, kind and
    /// participants); read-only, never in the hash, and with no hash in any row.
    events: Option<BufWriter<std::fs::File>>,
    /// `--state`: the town's true state beside the one a reader of the board holds; read-only, never in the hash.
    state: Option<StateWatch>,
    /// `--person-reward`: the reward of each person a day (packet 7S2); read-only, never in the hash.
    person: Option<person_reward::Watch>,
    /// `--leader`: the leader in the run (packet 6S11); changes the town when on.
    leader: Option<leader_run::Run>,
    /// `--train-log`: the decision vectors with their reward, for the trainer (packet 7S4); read-only.
    train: Option<trainlog::Log>,
}

/// What `--state` keeps: the picture of one reader of the board, how many ledger entries were
/// counted before today, and the last line written.
#[derive(Default)]
pub struct StateWatch {
    picture: overmind::picture::Picture,
    ledger_from: usize,
    pub last: Option<String>,
    /// `--collective`: the town's own account, fed by the same reports (packet 6S4).
    collective: Option<overmind::collective::Collective>,
    /// The town's reward of the last morning (packet 7S3), as one line.
    pub reward: Option<String>,
    /// The town's total of the last morning, 0 to 100.
    pub total: Option<u8>,
}

/// Wall-clock samples of one kind of step, in microseconds. At most `Samples::CAP` are kept:
/// when the buffer is full every second sample is dropped and the stride doubles. The count,
/// the total and the maximum are exact whatever was dropped.
#[derive(Default)]
struct Samples {
    kept: Vec<u64>,
    stride: u64,
    seen: u64,
    total_us: u64,
    max_us: u64,
}

impl Samples {
    const CAP: usize = 200_000;

    fn push(&mut self, us: u64) {
        if self.stride == 0 { self.stride = 1; }
        if self.seen.is_multiple_of(self.stride) {
            if self.kept.len() == Self::CAP {
                let mut i = 0;
                self.kept.retain(|_| { i += 1; i % 2 == 1 });
                self.stride *= 2;
            }
            if self.seen.is_multiple_of(self.stride) { self.kept.push(us); }
        }
        self.seen += 1;
        self.total_us += us;
        self.max_us = self.max_us.max(us);
    }

    /// The line `timing unit=.. n=.. p50_us=.. p95_us=.. p99_us=.. max_us=.. total_ms=..`.
    fn line(&self, unit: &str) -> String {
        let mut sorted = self.kept.clone();
        sorted.sort_unstable();
        format!(
            "timing unit={unit} n={} p50_us={} p95_us={} p99_us={} max_us={} total_ms={}",
            self.seen, percentile(&sorted, 50), percentile(&sorted, 95), percentile(&sorted, 99), self.max_us, self.total_us / 1000
        )
    }
}

/// The nearest-rank percentile of an ascending slice (`p` in 1 to 100); 0 when empty.
fn percentile(sorted: &[u64], p: u64) -> u64 {
    if sorted.is_empty() { return 0; }
    let rank = (p * sorted.len() as u64).div_ceil(100).clamp(1, sorted.len() as u64);
    sorted[rank as usize - 1]
}

/// The clock of `--timing`. A game-minute sample runs from the end of the previous tick (or the
/// start of an advance) to the end of this minute's life tick: the simulation's advance to the
/// minute, the happenings it resolved, and the town's tick. The morning is timed apart.
struct Timing {
    mark: std::time::Instant,
    minutes: Samples,
    mornings: Samples,
}

#[cfg(test)]
thread_local! {
    /// Set by `Town::new_middle`: the town's people all have a middle character and middle neuroticism.
    static MIDDLE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

#[derive(Default)]
struct RunSetup {
    days: u32,
    capture_choices: bool,
    group_conversations: bool,
    minds: Option<town::minds::Config>,
}

impl Town {
    /// A town of these parameters at 06:00 of the first day, its first morning
    /// done. `journal` keeps the chronicle, or nothing when it is off.
    pub fn new(params: &Params, journal: Journal, file: Option<LogFile>) -> Town {
        Self::start(params, journal, file, None, None, RunSetup::default()).expect("start town")
    }

    /// A test town whose people all have a middle character and middle neuroticism, so that a
    /// scenario does not depend on the draw of the traits.
    #[cfg(test)]
    pub fn new_middle(params: &Params, journal: Journal) -> Town {
        MIDDLE.with(|m| m.set(true));
        let town = Town::new(params, journal, None);
        MIDDLE.with(|m| m.set(false));
        town
    }

    fn start(params: &Params, journal: Journal, file: Option<LogFile>, choices: Option<BufWriter<std::fs::File>>, run_file: Option<std::fs::File>, setup: RunSetup) -> std::io::Result<Town> {
        Self::start_edited(params, journal, file, choices, run_file, setup, None)
    }

    /// As `start`, with an edit of the generated world before the simulation is built from it (the dialogue lab's trait overrides).
    fn start_edited(params: &Params, mut journal: Journal, file: Option<LogFile>, choices: Option<BufWriter<std::fs::File>>, run_file: Option<std::fs::File>, setup: RunSetup, edit: Option<&dyn Fn(&mut world::World)>) -> std::io::Result<Town> {
        let RunSetup { days, capture_choices, group_conversations, minds } = setup;
        #[allow(unused_mut)]
        let mut world = genesis::generate(params);
        if let Some(e) = edit { e(&mut world); }
        #[cfg(test)]
        if MIDDLE.with(|m| m.get()) {
            for p in &mut world.people {
                p.character = world::Character::MID;
                p.temperament.neuroticism = kernel::Unit::HALF;
            }
        }
        let run_choices = run_file.map(|file| run_record::RunWriter::new(file, params, days, world.hash(), group_conversations)).transpose()?;
        let board = Board::on_square(&world);
        let sim = Sim::new(world);
        let mut soc = Society::from_world(sim.world(), nobody(), sim.now());
        let mut life = Life::new(&sim, &mut soc);
        if group_conversations { life.enable_group_conversations(); }
        if let Some(cfg) = minds { life.set_minds(town::minds::Minds::try_new(cfg, params.seed, sim.world().people.len()).map_err(std::io::Error::other)?); }
        life.record_choices(choices.is_some() || run_choices.is_some() || capture_choices);
        journal.begin(sim.world(), sim.now());
        let mut town = Town { sim, soc, board, life, journal, file, choices, run_choices, capture_choices, captured_choices: Vec::new(), timing: None, metrics: None, ledger_seen: 0, events: None, state: None, person: None, leader: None, train: None };
        let mut tally = Tally::default();
        town.drained(&mut tally);
        town.morning();
        Ok(town)
    }

    /// A town started from the Missing Flour fixture (`--fixture flour`): its own world, at noon
    /// of the second day. It takes the same options as a generated town: the minds (`--will`),
    /// the journal and its file, and the decision records.
    pub fn from_flour(f: town::fixtures::Flour, seed: u64, mut journal: Journal, file: Option<LogFile>, minds: Option<town::minds::Config>, choices: Option<BufWriter<std::fs::File>>, capture: bool) -> Town {
        let town::fixtures::Flour { sim, soc, board, mut life, .. } = f;
        if let Some(cfg) = minds { life.set_minds(town::minds::Minds::new(cfg, seed, sim.world().people.len())); }
        life.record_choices(choices.is_some() || capture);
        journal.begin(sim.world(), sim.now());
        let ledger_seen = life.living().map_or(0, |l| l.ledger.entries().len());
        Town { sim, soc, board, life, journal, file, choices, run_choices: None, capture_choices: capture, captured_choices: Vec::new(), timing: None, metrics: None, ledger_seen, events: None, state: None, person: None, leader: None, train: None }
    }

    /// Writes one journal line for each transfer of goods or coins the ledger holds since the last call.
    fn write_transfers(&mut self) {
        let Some(l) = self.life.living() else { return };
        let entries = l.ledger.entries();
        if self.ledger_seen >= entries.len() { return; }
        self.journal.at = self.sim.now();
        let from = self.ledger_seen;
        self.ledger_seen = entries.len();
        if !self.journal.on { return; }
        let acct = |j: &Journal, a: town::ledger::Account| match a { town::ledger::Account::Person(p) => j.name(p), other => format!("{other:?}").to_lowercase() };
        let owner = |j: &Journal, o: world::things::Owner| match o { world::things::Owner::Person(p) => j.name(p), other => format!("{other:?}").to_lowercase() };
        let mut lines = Vec::new();
        let mut last_pay: Option<(String, String, u32)> = None;
        for e in &entries[from..] {
            match e {
                town::ledger::Entry::Pay { from, to, coins, .. } => last_pay = Some((acct(&self.journal, *from), acct(&self.journal, *to), *coins)),
                town::ledger::Entry::Moved { id, qty, from, to } => {
                    let kind = l.things.get(*id).map_or("goods".to_string(), |t| format!("{:?}", t.kind).to_lowercase());
                    let price = match last_pay.take() { Some((_, _, c)) => c, None => 0 };
                    lines.push(format!("TRADE {} {} {kind} qty:{qty} price:{price}", owner(&self.journal, *from), owner(&self.journal, *to)));
                }
                _ => {}
            }
        }
        for text in lines { self.journal.push(Kind::Op, None, &text, &[]); }
    }

    /// Turns the living world on (`--living on`); call it right after `start`.
    pub fn enable_living(&mut self) {
        self.life.set_living(&self.sim);
    }

    /// Takes resources away at day 0 (`--without`); call it right after `enable_living`.
    pub fn set_without(&mut self, list: &[town::living::Without]) {
        self.life.set_without(list);
    }

    /// Turns organic speech on (`--speech organic`); call it right after `start`.
    pub fn enable_organic_speech(&mut self) {
        self.life.set_speech_mode(town::organic::SpeechMode::Organic);
    }

    /// Turns the learned expectations on (`--culture on`); call it right after `start`.
    pub fn enable_culture(&mut self) {
        self.life.set_culture(&self.sim);
    }

    /// Turns the memory model on (`--memory on`, packet 5S8): recalls are counted and a heavy or often
    /// recalled belief outlives its source as a rumour. Call it right after `start`.
    pub fn enable_memory(&mut self) {
        self.soc.minds.enable_lore();
    }

    /// Turns the affect model on (`--affect on`); call it right after `start`.
    pub fn enable_affect(&mut self) {
        self.life.set_affect(true, &mut self.soc);
    }

    /// Writes the town and each person as the simulation holds them.
    fn snapshot(&mut self) {
        self.journal.at = self.sim.now();
        self.journal.snap = self.journal.push(Kind::Snap, None, &Journal::town_line(&self.sim), &[]);
        for i in 0..self.sim.bodies().len() as u32 {
            let line = self.journal.body_line(&self.sim, PersonId(i));
            let who = PersonId(i);
            let text = format!("{line} health:{} beliefs:{}", self.soc.health[i as usize], self.soc.minds.held_of(who).len());
            self.journal.push(Kind::Snap, None, &text, &[]);
        }
    }

    /// The snapshot and the town's morning.
    fn morning(&mut self) {
        let started = self.timing.as_ref().map(|_| std::time::Instant::now());
        self.train_collect();
        self.snapshot();
        let mut cx = Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
        let reports = self.life.morning(&mut cx);
        self.write(&reports);
        self.state_line();
        self.person_reward_line();
        self.train_write();
        self.leader_morning();
        if let (Some(t), Some(started)) = (&mut self.timing, started) {
            let now = std::time::Instant::now();
            t.mornings.push((now - started).as_micros() as u64);
            t.mark = now;
        }
    }

    /// Turns the leader on (`--leader calm|neurotic`, packet 6S11); call it right after `enable_living`.
    pub fn enable_leader(&mut self, kind: leader_run::Kind, change_on: Option<u32>) {
        if let Some(chain) = town::chain::Chain::new(&self.soc, kind.character()) {
            self.leader = Some(leader_run::Run::new(chain, kind, change_on));
        }
    }

    fn leader_morning(&mut self) {
        let Some(mut run) = self.leader.take() else { return };
        let day = self.sim.now().day() as u32;
        let line = run.morning(self, day);
        if self.journal.on {
            self.journal.at = self.sim.now();
            self.journal.push(Kind::Snap, None, &line, &[]);
        }
        self.leader = Some(run);
    }

    /// Turns the state line on (`--state`); call it right after `start`.
    pub fn enable_state(&mut self) {
        self.state = Some(StateWatch::default());
    }

    /// The true state of the town beside what a reader of the board holds, as one chronicle line
    /// and the last line for the run's output. Reads only; changes nothing the town decides.
    fn state_line(&mut self) {
        let Some(watch) = self.state.as_mut() else { return };
        let day = self.sim.now().day() as u32;
        town::picture::read_board(&mut watch.picture, &self.board, day);
        let truth = town::picture::true_state(&self.sim, &self.soc, &self.life, watch.ledger_from);
        watch.ledger_from = self.life.living().map_or(0, |l| l.ledger.entries().len());
        let believed = watch.picture.believed(day);
        let text = overmind::picture::line(day, &truth, &believed);
        let town_reward = overmind::reward::reward(day, &truth, &believed);
        let reward = overmind::reward::line(&town_reward);
        if self.journal.on {
            self.journal.at = self.sim.now();
            self.journal.push(Kind::Snap, None, &text, &[]);
            self.journal.push(Kind::Snap, None, &reward, &[]);
        }
        let mut last = text;
        if let Some(c) = watch.collective.as_mut() {
            c.day(day, &watch.picture);
            let more = c.line(day, &truth);
            if self.journal.on {
                self.journal.push(Kind::Snap, None, &more, &[]);
            }
            last = format!("{last}\n{more}");
        }
        watch.total = Some(town_reward.total);
        watch.reward = Some(reward);
        watch.last = Some(last);
    }

    /// Turns the town's own account on (`--collective`, packet 6S4); it needs the state watch and starts it.
    pub fn enable_collective(&mut self) {
        self.state.get_or_insert_with(StateWatch::default).collective = Some(overmind::collective::Collective::new());
    }

    /// Turns the speech measures on (`--speech-metrics`); call it right after `start`.
    pub fn enable_metrics(&mut self) {
        self.metrics = Some(if self.life.speech_mode() == town::organic::SpeechMode::Organic {
            metrics::Collector::organic_from(self.sim.now(), self.life.chat())
        } else {
            metrics::Collector::from(self.sim.now())
        });
    }

    /// Turns the per-tick timing on (`--timing`); call it right after `start`.
    pub fn enable_timing(&mut self) {
        self.timing = Some(Timing { mark: std::time::Instant::now(), minutes: Samples::default(), mornings: Samples::default() });
    }

    fn write(&mut self, reports: &[Report]) {
        self.tally_person(reports);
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
            if let Some(out) = &mut self.events { writeln!(out, "E {} {} {:?}", t.at.day(), t.at.0, t.what).expect("write the events file"); }
            let event = self.journal.timed_happening(&t, &self.sim, None);
            let mut cx = Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
            let step = self.life.happening(&t, event, &mut cx);
            if let Some(m) = &mut self.metrics { m.happening(t.at, &t.what, cx.sim); }
            self.journal.at = t.at;
            self.tally_person(&step.reports);
            if self.journal.on && !step.reports.is_empty() {
                let trouble = self.sim.trouble().is_some();
                self.journal.write_reports(&step.reports, trouble);
            }
            if let Happening::Talk { a, b, .. } = t.what {
                let need = a.index().max(b.index()) + 1;
                if tally.by_person.len() < need { tally.by_person.resize(need, 0); }
                tally.by_person[a.index()] += 1;
                tally.by_person[b.index()] += 1;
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
            if let Some(t) = &mut self.timing { t.mark = std::time::Instant::now(); }
            let organic_metrics = self.metrics.as_ref().is_some_and(|m| m.organic);
            let span = if self.file.is_some() || self.events.is_some() || self.choices.is_some() || self.run_choices.is_some() || self.capture_choices || organic_metrics { seconds.min(GameTime::MINUTE as u32) } else { seconds };
            town::advance(&mut Driver { town: self, tally }, span);
            if let Some(m) = &mut self.metrics {
                m.emissions(self.life.chat(), self.sim.world().people.len() as u32);
            }
            self.write_transfers();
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

    /// Runs `seconds` from where it stands, without printing (tests of the speech log).
    #[cfg(test)]
    pub fn run_days_seconds(&mut self, seconds: u32) {
        let mut tally = Tally::default();
        self.advance(seconds, &mut tally).expect("run without a file");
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

    fn finish_events(&mut self) -> std::io::Result<()> {
        if let Some(out) = &mut self.events { out.flush()?; }
        Ok(())
    }

    fn take_captured_choices(&mut self) -> Vec<String> { std::mem::take(&mut self.captured_choices) }
}

/// The hungry of the living world (packet 2S9): people whose hunger is `town::living::HUNGRY` (60) or
/// more at this moment, which after a morning is their state at the end of that living day, and
/// the town's population. `None` when the living world is off. Read-only: nothing enters the hash.
fn hungry_count(town: &Town) -> Option<(usize, usize)> {
    let living = town.life.living()?;
    let people = &town.sim.world().people;
    let hungry = people.iter().filter(|p| living.hunger(p.id) >= town::living::HUNGRY).count();
    Some((hungry, people.len()))
}

/// Advances like `Town::advance`, but in steps of a minute while a speech log is open, writing
/// what is new after each, so the town's bounded record never drops a line. A split inside a
/// minute cannot change the state (see `town::advance`).
fn advance_logged(town: &mut Town, mut seconds: u32, tally: &mut Tally, logs: &mut [speechlog::SpeechLog]) -> std::io::Result<()> {
    if logs.is_empty() { return town.advance(seconds, tally); }
    while seconds != 0 {
        let span = seconds.min(GameTime::MINUTE as u32);
        town.advance(span, tally)?;
        for log in logs.iter_mut() { log.append(town)?; }
        seconds -= span;
    }
    Ok(())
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
        if let Some(timing) = &mut t.timing {
            let now = std::time::Instant::now();
            timing.minutes.push((now - timing.mark).as_micros() as u64);
            timing.mark = now;
        }
    }
    fn morning(&mut self) { self.town.morning(); }
}

/// Removes `flag word` from the arguments and returns the word.
fn take_word(args: &mut Vec<String>, flag: &str) -> std::io::Result<Option<String>> {
    let Some(at) = args.iter().position(|a| a == flag) else { return Ok(None) };
    if at + 1 >= args.len() {
        return Err(std::io::Error::other(format!("missing value for {flag}")));
    }
    let word = args.remove(at + 1);
    args.remove(at);
    Ok(Some(word))
}

/// The resources `--without` takes away (comma separated); none when absent.
fn without_flag(word: Option<&str>) -> std::io::Result<Vec<town::living::Without>> {
    let Some(word) = word else { return Ok(Vec::new()) };
    word.split(',')
        .map(|w| town::living::Without::parse(w).ok_or_else(|| std::io::Error::other(format!("unknown --without {w:?}; use axe, spade, food or wood, comma separated"))))
        .collect()
}

/// The scenario `--scenario` asks for; the ordinary town when absent.
fn scenario_flag(word: Option<&str>) -> std::io::Result<world::Scenario> {
    match word {
        None | Some("town") => Ok(world::Scenario::Town),
        Some("road") => Ok(world::Scenario::Road),
        Some("towns") => Ok(world::Scenario::Towns),
        Some(other) => Err(std::io::Error::other(format!("unknown --scenario {other}; use town, road or towns"))),
    }
}

/// `on` or `off` (off when absent) for a switch with a word.
fn on_off(word: Option<&str>, flag: &str) -> std::io::Result<bool> {
    match word {
        None | Some("off") => Ok(false),
        Some("on") => Ok(true),
        Some(other) => Err(std::io::Error::other(format!("unknown {flag} {other}; use off or on"))),
    }
}

/// Whether `--affect` asks for the affect model; off when absent.
fn affect_flag(word: Option<&str>) -> std::io::Result<bool> {
    match word {
        None | Some("off") => Ok(false),
        Some("on") => Ok(true),
        Some(other) => Err(std::io::Error::other(format!("unknown --affect {other}; use off or on"))),
    }
}

/// Whether `--affect` asks for the affect model; on when absent (2S1), `--affect off` turns it off.
fn affect_model_flag(word: Option<&str>) -> std::io::Result<bool> {
    match word {
        None => Ok(true),
        Some(w) => affect_flag(Some(w)),
    }
}

/// The minds the options ask for; `None` when the rules alone choose and nothing learns.
fn minds_config(will: Option<&str>, learn: Option<&str>) -> std::io::Result<Option<town::minds::Config>> {
    use town::minds::{Config, Mode};
    let mode = match will {
        None | Some("rules") => Mode::Rules,
        Some("net") => Mode::Net,
        Some("compare") => Mode::Compare,
        Some(other) => return Err(std::io::Error::other(format!("unknown --will {other}; use rules, net or compare"))),
    };
    let bandit = match learn {
        None | Some("off") => false,
        Some("bandit") => true,
        Some(other) => return Err(std::io::Error::other(format!("unknown --learn {other}; use off or bandit"))),
    };
    if mode == Mode::Rules {
        return Ok(None);
    }
    Ok(Some(Config::with(mode, bandit)))
}


fn main() -> std::io::Result<()> {
    let mut params = Params::default();
    let mut days = 7u32;
    let mut log_path: Option<String> = None;
    let mut record_path: Option<String> = None;
    let mut record_run_path: Option<String> = None;
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|s| s == "dialogs") {
        return dialogs::main(args.split_off(1));
    }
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
  --will rules|net|compare  Who chooses intents (default rules)\n\
  --learn off|bandit        Whether the minds learn from outcomes (default off)\n\
  --affect off|on           The affect model: appraisal, recovery, effects on talk (default on)\n\
  --scenario town|road|towns The world to generate; towns is two towns with a road between; road is The Road to Somewhere and turns --living on (default town)\n\
  --speech old|organic      Which speech system runs: the old talk paths, or one perceived emission path (default old; recorded in saves)\n\
  --culture off|on          Learned social expectations of each person, slowly moved by what they live (default off; recorded in saves)\n\
  --probe                   With --scenario road and --days D: matched probes of the expectations; --swap-starts swaps the two localities' start values\n\
  --living off|on           Real things, mutable terrain and a ledger with daily work and meals (default off)\n\
  --without LIST            Paired control: remove axe, spade, food and/or wood at day 0 (comma separated; needs a living run)\n\
  --script FILE             Run a chat script with a visitor in the town (turns --living on): HH:MM say|whisper|call [to NAME] TEXT, HH:MM goto PLACE; +N HH:MM is N days after the first day; times must not go back\n\
  --player-script all       A scripted player does every operation each day (turns --living on) and the totals are checked against the ledger each day; exits 1 on a difference\n\
  --save-at DAY:HH:MM PATH  Save the run at that game time (day 0 is the first day, from 06:00) and stop\n\
  --resume PATH             Resume a save (options come from it); --days N runs on to the end of day N\n\
  --predict-log PATH        Write every resolved prediction (pred ...) and a summary per day (pred-day ...), with the Brier term scored before the update; read-only, no hash change\n\
  --lingua-choose           A small integer model chooses among the composer's gated variants of a line (8L1); off by default, off changes nothing\n\
  --pairs PATH              Write the training pairs of each day (composer lines with their reading, typed lines with their reading and repair); read-only, no hash change\n\
  --speech-log PATH         Write the organic speech records (emit and heard lines) at the end of each day; check them with trace speech PATH\n\
  --fixture flour|flour-no-player|flour-far|flour-far-no-player  Start from the Missing Flour fixture (six people, the inn at noon of day 2) instead of a generated town; use with --speech organic\n\
  --speech-metrics          Print measures of speech at the end: lines per resident per day, exact repeats, distinct share, no-motive share, chat answers (per-mille)\n\
  --state                   Each morning: the town's true state beside the one a reader of the board holds, and the gap (a line on the run and in the chronicle; read-only)\n\
  --profile NAME            A bundle of options, each of which an option given by hand beats: dev (default here: nothing added), full (the complete game, without attention: no player), dev-talk, dev-economy, dev-leader, dev-mind, dev-fast; see docs/profiles.md\n\
  --nested off|on           Belief about belief (5S9): chains noted from tellings, used when asking whom (default off; moves the hash)\n\
  --attention off|on        Levels of cognitive detail (7S1) around the middle of the map, as there is no player (default off; moves the hash)\n\
  --memory off|on           Recall counts, emotional weight, and heavy beliefs kept as rumours after their source (packet 5S8; default off)\n\
  --leader off|calm|neurotic  Each morning the villagers report to a leader who posts tasks, hires and pays wages (packet 6S11; off by default)\n\
  --chain off|on            The leader's chain of 6S8 (reports, tasks, hires, answers, deliveries): on is --leader neurotic unless --leader is given (default off)\n\
  --council N               A council of N people (2 to 9) in place of one leader (packet 8S1; turns the chain on): its members hear different reports, sit every 3 days, and vote the tax and the decrees by majority; its chair has the median character\n\
  --plant-rumour WHO:DAY    On that day (1 is the first) the person WHO is given one rumour, an incident at the square held as hearsay (E-05)\n\
  --plant-false WHO:DAY     On that day the person WHO is given a false belief held as told: that the next person feels contempt for the one after (E-06)\n\
  --newcomer N|TRADE        Before day 1 person N (or the first of that trade) becomes a newcomer: trade newcomer, no relation, belief or memory of them held by others, none of theirs of others (E-14; use with --integration newcomer)\n\
  --remove-person N|TRADE   Person N (or the first person of that trade, e.g. baker) leaves the town at the start: no work, meals or talk of their own, and the leader's chain stops asking them (E-08; needs --living on)\n\
  --no-talk                 Residents do not speak of their own accord, nobody meets and no tidings come from afar (E-09)\n\
  --integration WHO         Each day print the integration of person WHO (a number, or newcomer: the first person with that trade) beside the median villager: trusted_by, known_by, talks (E-14; read-only)\n\
  --memory-cap N            Limit each person to N held beliefs (E-10): at the end of each day the weakest by confidence, then the oldest, are dropped\n\
  --leader-change DAY       On that day the office holder changes, to a leader of the other kind (needs --leader)\n\
  --train-log PATH          With --will net or compare: each weighing's 138 inputs and its day's reward, for mind-train (packet 7S4; read-only)\n\
  --weights FILE            With --will net or compare: the trained readout weights from mind-train (packet 7S8); refused when made for another seed; off by default\n\
  --person-reward           Each morning: the reward of each person for the day before, in thousandths (a line in the chronicle, the first five on the run; read-only)\n\
  --timing                  Print wall-clock latency per game-minute tick and per morning (microseconds)\n\
  --events PATH             Write one row for each happening (PATH) and each line said and heard (PATH.said), with no hash, for scripts/same_run.ps1
  --retain-log              Retain written log lines in memory\n\
  --verify-record PATH      Verify a decision record or run\n\
  --verify-run PATH         Strictly verify and replay a run record\n\
  dialogs ...               The dialogue lab: dialogs --suite FILE [--profile P] [--out DIR] | --compare A B | --sample N --seed S\n\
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
    // `--profile NAME` (default dev: the measuring tool keeps its own defaults) puts the profile's options in
    // front of the others; an option given by hand wins.
    args = town::profile::expand(&args, "dev", town::profile::Binary::Headless).map_err(std::io::Error::other)?;
    let retain = args.iter().any(|a| a == "--retain-log");
    args.retain(|a| a != "--retain-log");
    let state_on = args.iter().any(|a| a == "--state");
    args.retain(|a| a != "--state");
    let train_log_path = take_word(&mut args, "--train-log")?;
    let weights_path = take_word(&mut args, "--weights")?;
    let person_on = args.iter().any(|a| a == "--person-reward");
    args.retain(|a| a != "--person-reward");
    let mut leader_word = take_word(&mut args, "--leader")?;
    let chain_on = on_off(take_word(&mut args, "--chain")?.as_deref(), "--chain")?;
    let council_n = take_word(&mut args, "--council")?
        .map(|w| w.parse::<usize>().ok().filter(|n| (2..=9).contains(n)).ok_or_else(|| std::io::Error::other("--council needs a number of members from 2 to 9")))
        .transpose()?;
    // The chain is the leader's: `--chain on` and `--council N` make one with the neurotic leader unless `--leader` says otherwise.
    if (chain_on || council_n.is_some()) && leader_word.is_none() {
        leader_word = Some("neurotic".to_string());
    }
    let plant_rumour = take_word(&mut args, "--plant-rumour")?.map(|w| plant_arg(&w, "--plant-rumour")).transpose()?;
    let plant_false = take_word(&mut args, "--plant-false")?.map(|w| plant_arg(&w, "--plant-false")).transpose()?;
    let remove_person = take_word(&mut args, "--remove-person")?;
    let newcomer = take_word(&mut args, "--newcomer")?;
    let no_talk = args.iter().any(|a| a == "--no-talk");
    args.retain(|a| a != "--no-talk");
    let memory_cap = take_word(&mut args, "--memory-cap")?
        .map(|w| w.parse::<usize>().ok().filter(|&n| n > 0).ok_or_else(|| std::io::Error::other("--memory-cap needs a number of beliefs, 1 or more")))
        .transpose()?;
    let integration_word = take_word(&mut args, "--integration")?;
    let leader_kind = leader_run::parse_kind(leader_word.as_deref()).map_err(std::io::Error::other)?;
    let leader_change = take_word(&mut args, "--leader-change")?.map(|w| w.parse::<u32>().map_err(|_| std::io::Error::other("--leader-change needs a day number"))).transpose()?;
    let memory_word = take_word(&mut args, "--memory")?;
    let memory_on = match memory_word.as_deref() { None | Some("off") => false, Some("on") => true, Some(o) => return Err(std::io::Error::other(format!("unknown --memory {o}; use off or on"))) };
    let nested_on = on_off(take_word(&mut args, "--nested")?.as_deref(), "--nested")?;
    let attention_on = on_off(take_word(&mut args, "--attention")?.as_deref(), "--attention")?;
    let organic = match take_word(&mut args, "--organic")? {
        None => town::features::Organic::default(),
        Some(list) => town::features::Organic::parse(&list).map_err(std::io::Error::other)?,
    };
    let collective_on = args.iter().any(|a| a == "--collective");
    args.retain(|a| a != "--collective");
    let timing = args.iter().any(|a| a == "--timing");
    args.retain(|a| a != "--timing");
    let lingua_choose = args.iter().any(|a| a == "--lingua-choose");
    args.retain(|a| a != "--lingua-choose");
    lingua::english::choose::set_on(lingua_choose);
    let speech_metrics = args.iter().any(|a| a == "--speech-metrics");
    args.retain(|a| a != "--speech-metrics");
    let group_conversations = args.iter().any(|a| a == "--group-conversations");
    args.retain(|a| a != "--group-conversations");
    let (will, learn) = (take_word(&mut args, "--will")?, take_word(&mut args, "--learn")?);
    let minds = minds_config(will.as_deref(), learn.as_deref())?;
    let affect = affect_model_flag(take_word(&mut args, "--affect")?.as_deref())?;
    let scenario = scenario_flag(take_word(&mut args, "--scenario")?.as_deref())?;
    let culture = affect_flag(take_word(&mut args, "--culture")?.as_deref()).map_err(|_| std::io::Error::other("unknown --culture; use off or on"))?;
    let probing = args.iter().any(|a| a == "--probe");
    args.retain(|a| a != "--probe");
    let swap = args.iter().any(|a| a == "--swap-starts");
    args.retain(|a| a != "--swap-starts");
    let script = take_word(&mut args, "--script")?;
    let player_script = match take_word(&mut args, "--player-script")?.as_deref() {
        None => false,
        Some("all") => true,
        Some(_) => return Err(std::io::Error::other("unknown --player-script; use all")),
    };
    let resume = take_word(&mut args, "--resume")?;
    let save_at = match args.iter().position(|a| a == "--save-at") {
        None => None,
        Some(at) if at + 2 < args.len() => {
            let path = args.remove(at + 2);
            let when = args.remove(at + 1);
            args.remove(at);
            Some((save::parse_at(&when).map_err(std::io::Error::other)?, path))
        }
        Some(_) => return Err(std::io::Error::other("--save-at needs DAY:HH:MM and a path")),
    };
    let without = without_flag(take_word(&mut args, "--without")?.as_deref())?;
    let speech = match take_word(&mut args, "--speech")?.as_deref() {
        None => town::organic::SpeechMode::Old,
        Some(w) => town::organic::SpeechMode::parse(w).ok_or_else(|| std::io::Error::other("unknown --speech; use old or organic"))?,
    };
    let speech_log_path = take_word(&mut args, "--speech-log")?;
    let predict_log_path = take_word(&mut args, "--predict-log")?;
    let pairs_path = take_word(&mut args, "--pairs")?;
    let events_path = take_word(&mut args, "--events")?;
    let fixture_word = take_word(&mut args, "--fixture")?;
    let fixture = match fixture_word.as_deref() {
        None => None,
        Some(w @ ("flour" | "flour-no-player" | "flour-far" | "flour-far-no-player")) => Some((w == "flour" || w == "flour-far", w.starts_with("flour-far"))),
        Some(_) => return Err(std::io::Error::other("unknown --fixture; use flour, flour-no-player, flour-far or flour-far-no-player")),
    };
    let living = affect_flag(take_word(&mut args, "--living")?.as_deref())? || scenario == world::Scenario::Road || script.is_some() || player_script;
    params.scenario = scenario;
    let opts = save::Options {
        will: will.clone().unwrap_or_else(|| "rules".into()),
        learn: learn.clone().unwrap_or_else(|| "off".into()),
        affect,
        living,
        group: group_conversations,
        culture,
        visitor: script.is_some(),
        speech: speech == town::organic::SpeechMode::Organic,
    };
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
    let minds = match weights_path.as_deref() {
        None => minds,
        Some(path) => {
            let Some(cfg) = minds else { return Err(std::io::Error::other("--weights needs --will net or --will compare")) };
            if record_run_path.is_some() {
                return Err(std::io::Error::other("--weights cannot be combined with --record-run"));
            }
            Some(weights::with_weights(cfg, path, params.seed)?)
        }
    };

    if probing {
        if scenario != world::Scenario::Road {
            return Err(std::io::Error::other("--probe needs --scenario road"));
        }
        probe::run(probe::Setup { seed: params.seed, days, culture, swap, size: params.size, people: params.people });
        return Ok(());
    }
    if let Some(path) = resume {
        return save::cli_resume(&path, days);
    }
    if !without.is_empty() && !living {
        return Err(std::io::Error::other("--without needs a living run (--living on, --scenario road or --script)"));
    }
    if let Some((at, path)) = save_at {
        return save::cli_save(&params, &opts, &without, script.as_deref(), fixture_word.as_deref(), at, &path);
    }
    ensure_record_modes(record_path.as_deref(), record_run_path.as_deref())?;
    let decision_path = record_path.as_deref().or(record_run_path.as_deref());
    journal::separate_outputs(log_path.as_deref(), decision_path)?;
    if let Some(record) = decision_path {
        if std::path::Path::new(record).try_exists()? {
            return Err(std::io::Error::new(std::io::ErrorKind::AlreadyExists, "use a new decision output file"));
        }
    }
    // A run with options is written as a TOWN-RUN-6 record, which carries them and the day digests.
    if let Some(path) = record_run_path.as_deref().filter(|_| minds.is_some() || affect || living || culture || speech == town::organic::SpeechMode::Organic || scenario != world::Scenario::Town || !without.is_empty()) {
        return verify::record_options_run(&params, &opts, &without, script.as_deref(), days, path);
    }
    let mut file = log_path.as_deref().map(LogFile::create).transpose()?;
    // Each export owns its file. Refuse to mix separate runs or overwrite an alias of the log.
    let choices = record_path.map(std::fs::File::create_new).transpose()?.map(BufWriter::new);
    let run_choices = record_run_path.map(std::fs::File::create_new).transpose()?;
    if let Some(output) = &mut file { output.retain = retain; }
    let journal = if file.is_some() { Journal::on(&format!("days:{days} headless ")) } else { Journal::off() };
    let setup = RunSetup { days, capture_choices: false, group_conversations, minds };
    let mut town = match fixture {
        Some((with_player, far)) => Town::from_flour(town::fixtures::flour_with(with_player, params.seed, far), params.seed, journal, file, minds, choices, false),
        None => Town::start(&params, journal, file, choices, run_choices, setup)?,
    };
    if affect { town.enable_affect(); }
    // The fixture carries its own living world, history included.
    if living && fixture.is_none() { town.enable_living(); town.set_without(&without); }
    if culture { town.enable_culture(); }
    if speech == town::organic::SpeechMode::Organic { town.enable_organic_speech(); }
    if state_on { town.enable_state(); }
    if collective_on { town.enable_collective(); }
    if memory_on { town.enable_memory(); }
    if nested_on { town.life.set_nested(true); }
    town.life.set_organic(organic);
    // No player here: the levels of detail centre on the middle of the map.
    if attention_on { town.life.set_attention(Some(world::Pos { x: i32::from(params.size) / 2, y: i32::from(params.size) / 2 }), town::attention::Config::DEFAULT); }
    if person_on { town.enable_person_reward(); }
    if let Some(path) = train_log_path.as_deref() { town.enable_train_log(path, params.seed)?; }
    if let Some(k) = leader_kind {
        town.enable_leader(k, leader_change);
        if let (Some(n), Some(run)) = (council_n, town.leader.as_mut()) {
            run.council = leader_run::CouncilRun::new(&town.soc, town.sim.world(), n);
            // The chain acts with the council's chair: the median character.
            if let Some(c) = &run.council {
                run.chain.lead.leader.character = c.council.chair.character;
            }
        }
    }
    if let Some(word) = newcomer {
        // a person number, or a trade: the first person with it becomes a newcomer: a stranger to the town, the town strangers to them
        let who = match word.parse::<u32>() {
            Ok(n) => n,
            Err(_) => town.sim.world().people.iter().position(|p| p.trade == word).map(|i| i as u32)
                .ok_or_else(|| std::io::Error::other(format!("--newcomer {word}: no person has that trade")))?,
        };
        if who as usize >= town.sim.world().people.len() {
            return Err(std::io::Error::other("--newcomer names a person who is not in the town"));
        }
        let was = town.sim.world().people[who as usize].trade.clone();
        town.sim.set_trade(kernel::PersonId(who), "newcomer");
        town.soc.minds.forget_person(kernel::PersonId(who));
        println!("newcomer: person {who} (was {was})");
    }
    if let Some(word) = remove_person {
        // a person number, or a trade ("baker": the first person with that trade)
        let who = match word.parse::<u32>() {
            Ok(n) => n,
            Err(_) => town.sim.world().people.iter().position(|p| p.trade == word).map(|i| i as u32)
                .ok_or_else(|| std::io::Error::other(format!("--remove-person {word}: no person has that trade")))?,
        };
        if who as usize >= town.sim.world().people.len() {
            return Err(std::io::Error::other("--remove-person names a person who is not in the town"));
        }
        println!("removed person {who} (trade {})", town.sim.world().people[who as usize].trade);
        let who = kernel::PersonId(who);
        town.life.remove_person(who);
        if let Some(run) = town.leader.as_mut() { run.chain.remove(who); }
    }
    if no_talk {
        town.life.set_mute(true);
        town.sim.set_contact(false);
        town.sim.set_tidings(false);
    }
    let integration_who = integration_word.as_deref().and_then(|w| {
        let who = integration::choose(w, &town.sim.world().people);
        if who.is_none() { eprintln!("--integration {w}: nobody in this town matches; nobody is measured"); }
        who
    });
    if timing { town.enable_timing(); }
    if speech_metrics { town.enable_metrics(); }
    if player_script {
        return if player_script::run(&mut town, days) { Ok(()) } else { std::process::exit(1) };
    }
    if let Some(path) = script {
        if speech_metrics {
            return metrics::run_script(&mut town, &path);
        }
        return chat_script::run(&mut town, &path);
    }
    let mut speech_logs: Vec<speechlog::SpeechLog> = Vec::new();
    if let Some(path) = speech_log_path.as_deref() { speech_logs.push(speechlog::SpeechLog::create(path)?); }
    if let Some(path) = events_path.as_deref() {
        town.events = Some(BufWriter::new(std::fs::File::create_new(path)?));
        speech_logs.push(speechlog::SpeechLog::create(&format!("{path}.said"))?);
    }
    let mut predict_log = predict_log_path.as_deref().map(predictlog::PredictLog::create).transpose()?;
    let mut pairs_log = pairs_path.as_deref().map(|p| pairs::PairsLog::create(p, params.seed, days)).transpose()?;
    let world = town.sim.world();
    println!("world {} seed {} hash {:016x}", world.name, params.seed, world.hash());
    println!("places {} people {}", world.places.len(), world.people.len());
    match town.sim.trouble() {
        Some(t) => println!("trouble {:?} lair ({}, {}) since day {} severity {}", t.kind, t.lair.x, t.lair.y, t.since, t.severity),
        None => println!("no trouble"),
    }
    println!("day  anxiety irritab suspicion  level  talks quarrels incidents tellings attacks  out-noon out-19:30");
    let (mut talks_sum, mut quarrels_sum, mut mood_sum) = (0u32, 0u32, 0u32);
    for day in 1..=days {
        let mut tally = Tally::default();
        for (planted, rumour) in [(plant_rumour, true), (plant_false, false)] {
            if let Some((who, _)) = planted.filter(|p| p.1 == day) {
                plant(&mut town, who, rumour, day);
                println!("     planted {} in person {who}", if rumour { "a rumour" } else { "a false belief" });
            }
        }
        // The run starts at 06:00, so six hours in is noon.
        advance_logged(&mut town, 6 * 3600, &mut tally, &mut speech_logs)?;
        let outdoors = town.sim.bodies().iter().filter(|b| b.inside.is_none()).count();
        // Seven and a half hours later it is 19:30, when people are out for the evening.
        advance_logged(&mut town, 27_000, &mut tally, &mut speech_logs)?;
        let evening = town.sim.bodies().iter().filter(|b| b.inside.is_none()).count();
        advance_logged(&mut town, 18 * 3600 - 27_000, &mut tally, &mut speech_logs)?;
        if let Some(n) = memory_cap { town.soc.minds.cap_held(n); }
        for (planted, rumour) in [(plant_rumour, true), (plant_false, false)] {
            if let Some((who, from)) = planted.filter(|p| p.1 <= day) {
                println!("     planted-held {} day {day} holders {}", if rumour { "rumour" } else { "false" }, planted_holders(&town, who, rumour, from));
            }
        }
        if let Some(who) = integration_who {
            println!("{}", integration::line(&town.soc.minds, town.sim.world().people.len(), who, day, &tally.by_person));
        }
        if let Some(log) = &mut predict_log { log.append(&town, day)?; }
        if let Some(log) = &mut pairs_log { log.append(day)?; }
        let m = town.sim.mood();
        let Tally { talks, quarrels, incidents, tellings, attacks, .. } = tally;
        (talks_sum, quarrels_sum, mood_sum) = (talks_sum + talks, quarrels_sum + quarrels, mood_sum + percent(m.level()));
        println!(
            "{day:>3}  {:>6}% {:>6}% {:>8}% {:>4}%  {talks:>5} {quarrels:>8} {incidents:>9} {tellings:>8} {attacks:>7}  {outdoors:>8} {evening:>9}",
            percent(m.anxiety),
            percent(m.irritability),
            percent(m.suspicion),
            percent(m.level())
        );
        println!("     stores {} strain {}% trouble {}", town.sim.stores(), percent(town.sim.strain().level()), town.sim.trouble().is_some());
        if let Some((hungry, people)) = hungry_count(&town) { println!("     hungry {hungry} of {people}"); }
        if let Some(line) = town.state.as_ref().and_then(|s| s.last.as_deref()) { println!("     {line}"); }
        if let Some(line) = town.state.as_ref().and_then(|s| s.reward.as_deref()) { println!("     {line}"); }
        if let Some(line) = town.person.as_ref().and_then(|w| w.last.as_deref()) { println!("     {line}"); }
        if let Some(line) = town.leader.as_ref().and_then(|r| r.last.as_deref()) { println!("     {line}"); }
        if std::env::var_os("UKNOWN_FOOD_TRACE").is_some() {
            if let Some(l) = town.life.living() { println!("     food {}", l.trace(town.sim.world())); }
        }
    }
    for log in speech_logs { log.finish()?; }
    town.finish_events()?;
    if let Some(log) = predict_log { log.finish()?; }
    if let Some(n) = town.finish_train_log()? { println!("train log: {n} weighings"); }
    if let Some(log) = pairs_log { log.finish()?; }
    if lingua_choose { let (calls, changed, fell) = lingua::english::choose::stats(); eprintln!("lingua-choose calls {calls} changed {changed} fell-back {fell}"); }
    println!("groups {} world mood level {}%", town.sim.groups().len(), percent(town.sim.world_mood().level()));
    if let Some(receipt) = town.end()? { println!("{}", receipt.recorded_line()); }
    if let Some(l) = town.life.living() {
        let b = l.ledger.balance(&l.things);
        let flows: Vec<String> = b.kinds.iter().filter(|k| k.1 != 0 || k.2 != 0).map(|(k, i, o, n)| format!("{} +{i} -{o} ={n}", k.name())).collect();
        if days == bands::DAYS {
            let loaves = b.kinds.iter().find(|k| k.0.name() == "loaf").map(|k| k.2 as u32);
            println!("{}", bands::report(talks_sum, quarrels_sum, mood_sum, loaves));
        }
        println!("living: terrain rev {} coins {} of {} declared; {}", l.terrain.rev(), b.coins_total, b.coins_declared, flows.join(", "));
        for pr in town.life.projects().list() {
            println!("living: project {} {:?} by {} done {}/{} pledges {} state {:?}", pr.id.0, pr.kind, pr.proposer.0, pr.done, pr.plan.len(), pr.pledges.len(), pr.state);
        }
        if std::env::var_os("UKNOWN_FOOD_TRACE").is_some() { println!("living: pays into host / out of host / other (count, coins) {:?}", l.pay_summary(town.sim.world())); }
        println!("living: reconcile {}", match l.reconcile() { Ok(()) => "ok".to_string(), Err(e) => e });
    }
    if let Some(r) = &town.leader { println!("{}", r.summary(&town)); println!("{}", r.orders()); }
    if leader_word.is_some() { println!("trades {}", leader_run::trades(&town)); }
    if memory_on {
        let folk = town.sim.world().people.len();
        let without: usize = (0..folk as u32).map(|i| town.soc.minds.rumours_without_source(kernel::PersonId(i)).len()).sum();
        println!("memory: {} rumours kept after their source, {} held now without one", town.soc.minds.rumours_made(), without);
    }
    println!("state hash {:016x}", town.hash());
    if let Some(m) = town.life.minds() {
        // Read-only: what the network's decision heads counted; never in the hash.
        let t = m.head_tally();
        let heads: Vec<String> = town::minds::HeadName::ALL.iter().map(|h| format!("{}={}", h.name(), t.differs[*h as usize])).collect();
        println!("minds decisions {} net-vs-rules {} differs-without {}", t.decisions, t.net_vs_rules, heads.join(" "));
    }
    if std::env::var_os("UKNOWN_COMPOSER_STATS").is_some() { for (k, n) in lingua::english::composer_stats() { println!("composer {n}\t{k}"); } println!("composer old-realizer calls {}", lingua::english::old_realizer_calls()); }
    if speech_metrics { metrics::report(&town, None); }
    if let Some(t) = &town.timing {
        println!("{}", t.minutes.line("game_minute"));
        println!("{}", t.mornings.line("morning"));
    }
    Ok(())
}

#[cfg(test)]
mod affect_tests {
    use super::*;

    #[test]
    fn nearest_rank_percentiles() {
        assert_eq!(percentile(&[], 50), 0);
        assert_eq!(percentile(&[7], 50), 7);
        assert_eq!(percentile(&[7], 99), 7);
        let ten: Vec<u64> = (1..=10).collect();
        assert_eq!((percentile(&ten, 50), percentile(&ten, 95), percentile(&ten, 99), percentile(&ten, 100)), (5, 10, 10, 10));
        let hundred: Vec<u64> = (1..=100).collect();
        assert_eq!((percentile(&hundred, 50), percentile(&hundred, 95), percentile(&hundred, 99)), (50, 95, 99));
        assert_eq!(percentile(&[1, 2], 50), 1);
    }

    #[test]
    fn samples_stay_bounded_and_keep_exact_totals() {
        let mut s = Samples::default();
        for i in 0..(Samples::CAP as u64 * 2 + 10) { s.push(i % 1000); }
        assert!(s.kept.len() <= Samples::CAP);
        assert_eq!(s.seen, Samples::CAP as u64 * 2 + 10);
        assert_eq!(s.max_us, 999);
        assert!(s.line("x").starts_with("timing unit=x n=400010 "));
    }

    #[test]
    fn timing_does_not_change_the_state_hash() {
        let hash = |timed: bool| {
            let mut town = Town::new(&Params { seed: 2, ..Params::default() }, Journal::off(), None);
            if timed { town.enable_timing(); }
            town.run_days(3);
            if timed {
                let t = town.timing.as_ref().unwrap();
                assert_eq!(t.minutes.seen, 3 * 1440);
                assert_eq!(t.mornings.seen, 3);
            }
            town.hash()
        };
        assert_eq!(hash(false), hash(true));
    }

    fn run(seed: u64, affect: bool) -> u64 {
        let params = Params { seed, ..Params::default() };
        let mut town = Town::new(&params, Journal::off(), None);
        if affect {
            town.enable_affect();
        }
        town.run_days(3);
        town.hash()
    }

    #[test]
    fn the_option_reads_off_and_on_and_nothing_else() {
        assert!(!affect_flag(None).unwrap() && !affect_flag(Some("off")).unwrap());
        assert!(affect_flag(Some("on")).unwrap());
        assert!(affect_flag(Some("maybe")).is_err());
        // 2S1: the model itself is on unless turned off.
        assert!(affect_model_flag(None).unwrap() && affect_model_flag(Some("on")).unwrap() && !affect_model_flag(Some("off")).unwrap());
    }

    /// The state hashes the headless run printed for seeds 1 to 3 over three days before the
    /// affect model existed, re-recorded by 4L1a (2026-12-15) and 4L1h3 (2026-12-16) when a claim's bytes came to be
    /// the message's: the runs were shown equal by `scripts/same_run.ps1`, only the hashes moved. Re-recorded again by
    /// fix-traits-needs (2026-12-16): 5S5 puts the eleven traits in the world hash and into weighing, so the run itself
    /// differs (not only the hash), as its state note says. Seed 1 re-pinned again by 5S6 (2026-12-16): neuroticism moves a few scores.
    /// Re-pinned 2026-12-17 (4S4, 6L1, 6L4, 6L5, 6L8): the own lines, the profiles' slips and the composer move the chat.
    #[test]
    fn affect_off_keeps_the_state_hash_and_on_is_deterministic() {
        let pins = [(1, 0x26a94787f3858bf2u64), (2, 0x90571390c5ef7020), (3, 0x669233362683f0e1)];
        // every seed is run before any is compared, so one failing run shows all the new values
        let got: Vec<String> = pins.iter().map(|&(seed, _)| format!("({seed}, {:#018x})", run(seed, false))).collect();
        assert_eq!(got, pins.iter().map(|&(seed, g)| format!("({seed}, {g:#018x})")).collect::<Vec<_>>());
        for (seed, golden) in pins {
            let on = run(seed, true);
            assert_eq!(on, run(seed, true), "seed {seed}");
            assert_ne!(on, golden, "seed {seed}: the feelings are in the digest");
        }
    }

    #[test]
    fn the_scenario_option_reads_town_and_road_and_nothing_else() {
        assert_eq!(scenario_flag(None).unwrap(), world::Scenario::Town);
        assert_eq!(scenario_flag(Some("town")).unwrap(), world::Scenario::Town);
        assert_eq!(scenario_flag(Some("road")).unwrap(), world::Scenario::Road);
        assert_eq!(scenario_flag(Some("towns")).unwrap(), world::Scenario::Towns);
        assert!(scenario_flag(Some("sea")).is_err());
    }

    #[test]
    fn two_towns_run_for_days_living_and_are_deterministic() {
        let run = |seed| {
            let params = Params { seed, scenario: world::Scenario::Towns, ..Params::default() };
            let mut town = Town::new(&params, Journal::off(), None);
            town.enable_living();
            town.run_days(3);
            assert_eq!(town.life.living().expect("living is on").reconcile(), Ok(()));
            town.hash()
        };
        assert_eq!(run(1), run(1));
        assert_ne!(run(1), run(2));
    }

    #[test]
    fn the_road_scenario_runs_with_the_living_world_and_is_deterministic() {
        let run = |seed| {
            let params = Params { seed, scenario: world::Scenario::Road, ..Params::default() };
            let mut town = Town::new(&params, Journal::off(), None);
            town.enable_living();
            town.run_days(3);
            assert_eq!(town.life.living().expect("living is on").reconcile(), Ok(()));
            town.hash()
        };
        assert_eq!(run(1), run(1));
        assert_ne!(run(1), run(2));
    }

    fn road(seed: u64, without: &[town::living::Without], days: u32) -> (bool, Result<(), String>) {
        let params = Params { seed, scenario: world::Scenario::Road, ..Params::default() };
        let mut town = Town::new(&params, Journal::off(), None);
        town.enable_living();
        town.set_without(without);
        town.run_days(days);
        let done = town.life.projects().list().iter().any(|p| p.state == town::project::State::Done);
        (done, town.life.living().expect("living is on").reconcile())
    }

    #[test]
    fn the_paired_control_never_builds_the_road_the_unmodified_run_builds() {
        use town::living::Without;
        for seed in 1..=4 {
            let (base, ok) = road(seed, &[], 30);
            assert!(base && ok.is_ok(), "seed {seed}: the unmodified run must build the road");
            for w in [Without::Axe, Without::Spade] {
                let (done, ok) = road(seed, &[w], 30);
                assert!(!done, "seed {seed} without {}: no phantom road", w.name());
                assert_eq!(ok, Ok(()), "seed {seed} without {}", w.name());
            }
        }
    }

    #[test]
    fn the_without_option_reads_a_comma_list_and_nothing_else() {
        use town::living::Without;
        assert_eq!(without_flag(None).unwrap(), vec![]);
        assert_eq!(without_flag(Some("axe,spade")).unwrap(), vec![Without::Axe, Without::Spade]);
        assert!(without_flag(Some("axe,sword")).is_err());
    }

    fn flour_town(seed: u64, far: bool, minds: Option<town::minds::Config>, journal: Journal) -> Town {
        Town::from_flour(town::fixtures::flour_with(false, seed, far), seed, journal, None, minds, None, true)
    }

    #[test]
    fn the_flour_fixture_takes_the_seed_and_each_seed_is_deterministic() {
        let run = |seed| { let mut t = flour_town(seed, false, None, Journal::off()); t.run_days(1); t.hash() };
        assert_eq!(run(201), run(201));
        let all: Vec<u64> = (201..=204).map(run).collect();
        for a in 0..all.len() { for b in a + 1..all.len() { assert_ne!(all[a], all[b], "seeds {} and {}", 201 + a, 201 + b); } }
    }

    #[test]
    fn the_flour_fixture_attaches_minds_when_asked() {
        let net = Some(minds_config(Some("net"), None).unwrap().expect("net is a mind config"));
        let mut t = flour_town(201, false, net, Journal::off());
        t.run_days(1);
        assert!(!t.take_captured_choices().is_empty() || !t.life.take_records().is_empty(), "a decision record exists");
        let mut rules = flour_town(201, false, None, Journal::off());
        rules.run_days(1);
        assert_ne!(t.hash(), rules.hash(), "--will net takes effect");
    }

    #[test]
    fn the_flour_journal_has_run_and_transfer_lines() {
        let mut t = flour_town(201, false, None, Journal::on("fixture "));
        t.ledger_seen = 0;
        t.run_days(1);
        let lines = t.journal.lines_from(0).to_vec();
        assert!(lines.iter().any(|l| l.contains(" RUN ") || l.contains("RUN")), "a RUN line");
        assert!(lines.iter().any(|l| l.contains("TRADE") && l.contains("flour") && l.contains("qty:6") && l.contains("price:12")), "a transfer line: {lines:?}");
    }

    #[test]
    fn the_far_farmer_does_not_hear_the_keeper() {
        let near = town::fixtures::flour_with(false, 201, false);
        let far = town::fixtures::flour_with(false, 201, true);
        let place = |f: &town::fixtures::Flour| town::speech::resident_stands(&f.sim)[town::fixtures::FARMER.index()].place;
        assert_eq!(place(&near), Some(near.at.inn));
        assert_ne!(place(&far), Some(far.at.inn));
        let at = |f: &town::fixtures::Flour, w: kernel::PersonId| town::speech::resident_stands(&f.sim)[w.index()].tile;
        let (k, p) = (at(&far, town::fixtures::KEEPER), at(&far, town::fixtures::FARMER));
        assert!((k.x - p.x).abs().max((k.y - p.y).abs()) > 12, "the farmer is far from the keeper: {k:?} {p:?}");
    }
}

#[cfg(test)]
mod hungry_tests {
    use super::*;

    /// Packet 2S9: the `hungry` line counts the people at hunger `town::living::HUNGRY` or more, and
    /// prints nothing when the living world is off.
    #[test]
    fn the_hungry_count_is_none_without_the_living_world_and_counts_the_hungry_with_it() {
        let params = Params { seed: 1, size: 64, people: 30, ..Params::default() };
        let mut off = Town::new(&params, Journal::off(), None);
        off.run_days(1);
        assert_eq!(hungry_count(&off), None);
        let mut on = Town::new(&params, Journal::off(), None);
        on.enable_living();
        on.run_days(3);
        let (hungry, people) = hungry_count(&on).expect("the living world is on");
        assert_eq!(people, 30);
        let living = on.life.living().expect("living");
        let direct = on.sim.world().people.iter().filter(|p| living.hunger(p.id) >= town::living::HUNGRY).count();
        assert_eq!(hungry, direct);
        assert!(hungry <= people);
    }
}
