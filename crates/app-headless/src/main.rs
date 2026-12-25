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
mod run_options;
mod run_setup;
mod sample_rng;
mod spot;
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
mod chatlab;
mod integration;
mod planting;
mod samples;
mod help;
mod runner;
mod talk_report;
#[cfg(test)] mod lines_pin;

use town::item_words::ThingWords;
use std::io::{BufWriter, Write};
use chronicle::Kind;
use journal::{Journal, LogFile};
use kernel::{GameTime, PersonId, Unit};
use overmind::{Persona, Society};
use sim::{Happening, Sim};
use town::{Board, Ctx, Life, Report};
use world::{Params, Sheet, Skill, Temperament};
#[cfg(test)]
use run_options::{affect_flag, affect_model_flag, minds_config, scenario_flag, without_flag};
use samples::{Samples, Timing};
#[cfg(test)]
use samples::percentile;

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


#[derive(Default)]
struct RunSetup {
    days: u32,
    capture_choices: bool,
    group_conversations: bool,
    minds: Option<town::minds::Config>,
    /// Everyone has a middle character and middle neuroticism (`--middle`, `Town::new_middle`).
    middle: bool,
    /// Days the town will live before it is met (`live_unseen`): the calendar starts so much earlier.
    lived: u32,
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
        let setup = RunSetup { middle: true, ..RunSetup::default() };
        Self::start(params, journal, None, None, None, setup).expect("start town")
    }

    fn start(params: &Params, journal: Journal, file: Option<LogFile>, choices: Option<BufWriter<std::fs::File>>, run_file: Option<std::fs::File>, setup: RunSetup) -> std::io::Result<Town> {
        Self::start_edited(params, journal, file, choices, run_file, setup, None)
    }

    /// As `start`, with an edit of the generated world before the simulation is built from it (the dialogue lab's trait overrides).
    fn start_edited(params: &Params, mut journal: Journal, file: Option<LogFile>, choices: Option<BufWriter<std::fs::File>>, run_file: Option<std::fs::File>, setup: RunSetup, edit: Option<&dyn Fn(&mut world::World)>) -> std::io::Result<Town> {
        let RunSetup { days, capture_choices, group_conversations, minds, middle, lived } = setup;
        #[allow(unused_mut)]
        let mut world = genesis::try_generate(params).map_err(|e| std::io::Error::other(e.to_string()))?;
        if let Some(e) = edit { e(&mut world); }
        if middle {
            for p in &mut world.people {
                p.character = world::Character::MID;
                p.temperament.neuroticism = kernel::Unit::HALF;
            }
        }
        let run_choices = run_file.map(|file| run_record::RunWriter::new(file, params, days, world.hash(), group_conversations)).transpose()?;
        let board = Board::on_square(&world);
        let sim = Sim::starting(world, sim::day_before(lived));
        let mut soc = Society::from_world(sim.world(), nobody(), sim.now());
        let language = lingua::english::port::English::without_settings();
        let mut life = Life::with_language(&sim, &mut soc, Box::new(language));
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

    /// A copy of the town as it stands; refused for a town that writes a file (journal, choices, events, ...), and for
    /// one with a watcher or a council this copy does not carry.
    pub fn fork(&self) -> Result<Town, String> {
        let writes = self.journal.on || self.file.is_some() || self.choices.is_some() || self.run_choices.is_some() || self.events.is_some() || self.train.is_some();
        if writes {
            return Err("a town that writes a file is not copied".into());
        }
        if self.timing.is_some() || self.metrics.is_some() || self.state.is_some() || self.person.is_some() {
            return Err("a town that is watched is not copied".into());
        }
        let leader = match &self.leader {
            None => None,
            // A change of leader on a counted morning needs the count, and a council is not carried.
            Some(run) if run.change_on.is_some() || run.council.is_some() => return Err("a town with a leader change or a council is not copied".into()),
            Some(run) => {
                let mut copy = leader_run::Run::new(run.chain.clone(), run.kind, None);
                copy.chain = run.chain.clone();
                copy.changed_to = run.changed_to;
                copy.last = run.last.clone();
                Some(copy)
            }
        };
        // A journal that keeps nothing still knows the names of the people.
        let mut journal = Journal::off();
        journal.begin(self.sim.world(), self.sim.now());
        journal.at = self.journal.at;
        Ok(Town { sim: self.sim.clone(), soc: self.soc.clone(), board: self.board.clone(), life: self.life.clone(), journal, file: None, choices: None, run_choices: None, capture_choices: self.capture_choices, captured_choices: self.captured_choices.clone(), timing: None, metrics: None, ledger_seen: self.ledger_seen, events: None, state: None, person: None, leader, train: None })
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
                town::ledger::Entry::Moved { id, qty, from, to, delivered } => {
                    let kind = delivered.or_else(|| l.things.get(*id).map(|t| t.kind))
                        .map_or("goods".to_string(), |k| format!("{k:?}").to_lowercase());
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
            // the residents' talk knows who leads from the first line, not only after the first morning
            self.life.show_tasks(&chain);
            self.leader = Some(leader_run::Run::new(chain, kind, change_on));
        }
    }

    fn leader_morning(&mut self) {
        let Some(mut run) = self.leader.take() else { return };
        let day = self.sim.now().day() as u32;
        // The leader's morning is measured from the real time, not from midnight of its day.
        run.chain.set_morning(self.sim.now());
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
        let bonds = metrics::Bonds::of(self);
        self.metrics.as_mut().expect("just set").bonds = Some(bonds);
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

    /// The town lives `days` with no line worded, and the next day is day 1 (decision 433), as the game starts.
    pub(crate) fn live_unseen(&mut self, days: u32, tally: &mut Tally) -> std::io::Result<()> {
        self.life.set_mute(true);
        self.advance(days * GameTime::DAY as u32, tally)?;
        self.life.set_mute(false);
        self.sim.count_from_today();
        Ok(())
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
    Some(living.hunger_count(town.sim.world()))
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

fn main() -> std::io::Result<()> {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|s| s == "dialogs") {
        return dialogs::main(args.split_off(1));
    }
    if args.first().is_some_and(|s| s == "talk-report") {
        return talk_report::main(args.split_off(1));
    }
    if args.first().is_some_and(|s| s == "chat") {
        return chatlab::main(args.split_off(1));
    }
    if args.as_slice() == ["--help"] {
        help::print();
        return Ok(());
    }
    if args.first().is_some_and(|s| s == "--verify-record" || s == "--verify-run") {
        return match args.as_slice() {
            [flag, path] if flag == "--verify-record" => verify::verify(path),
            [flag, path] if flag == "--verify-run" => verify::verify_run(path),
            _ => Err(std::io::Error::other("expected one verifier flag and a file path")),
        };
    }
    runner::run(run_options::Options::parse(args)?)
}


#[cfg(test)]
mod affect_tests;

#[cfg(test)]
mod hungry_tests;
