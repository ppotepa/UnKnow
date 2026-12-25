//! Pins every line the town says before the answer moves onto MCL (lingua.md 13.6, step
//! 3S7p). The golden texts (`golden/town-pin-said-*.txt`) are what `town` said on `main`
//! when they were recorded; a step that moves one is wrong. Nothing here reads the clock,
//! a file (but the golden files and the compiled-in baseline) or the network, and nothing
//! is floating point: every draw is the game's own.
//!
//! Two texts (the third, `town-pin-said-kinds`, counted what the adapter took back; the adapter does not word a line any more, 6L5). `town-pin-said-run`: seeds 1 to 5, 10 days, the living world on and organic
//! speech, driven by a `Timeline` as the headless binary drives the town; every line said
//! is counted and digested per seed and per day, and the first 80 lines of the first seed
//! are written whole. `town-pin-said-corpus`: the 120 lines of
//! `docs/chat-english-baseline.tsv`, said by the player to the host of the inn in one fixed
//! scene, each with the whole of what was said back.
//!
//! The plan of a reply is read from the outbox (`Spoken.plan`); the plan of a self-started
//! line is read by a test-only call at the one place that says it (`motive.rs`,
//! `say_candidate`). A repair text, a hush and a "looking for me" line are replies whose
//! plan is a `Clarify` and are counted with the replies (the realizer's own `Clarify` and
//! the repair text are not told apart here: 3S7d does that with `Via::Text`).
use crate::handle::Stand;
use crate::speech::{resident_stands, Utter, Volume};
use crate::timeline::{advance, Timeline};
use crate::*;
use golden::check;
use kernel::{GameTime, Hash64, PersonId, Unit};
use lingua::speech_plan::SpeechPlan;
use overmind::{Persona, Society};
use sim::Sim;
use std::cell::RefCell;
use std::sync::OnceLock;
use world::{Params, PlaceKind, Sheet, Skill, Temperament};

const SEEDS: [u64; 5] = [1, 2, 3, 4, 5];
const DAYS: u32 = 10;
/// Lines of the first seed written whole.
const WHOLE: usize = 80;

thread_local! {
    static SELF_STARTED: RefCell<Vec<SpeechPlan>> = const { RefCell::new(Vec::new()) };
}

/// Called (in tests only) by `Motives::say_candidate` with the plan it is about to say.
pub(crate) fn self_started(plan: &SpeechPlan) {
    SELF_STARTED.with(|s| s.borrow_mut().push(plan.clone()));
}

fn persona() -> Persona {
    let h = Unit::HALF;
    Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } }
}

fn digest(text: &str) -> u64 {
    let mut h = Hash64::new();
    h.bytes(text.as_bytes());
    h.finish()
}

fn line(out: &mut String, text: String) {
    out.push_str(&text);
    out.push('\n');
}

/// What the five seeds said.
struct Said {
    run: String,
}

struct Town {
    sim: Sim,
    soc: Society,
    board: Board,
    life: Life,
}

/// The timeline of the binaries; each minute it also takes what the town said.
struct Clock<'a> {
    t: &'a mut Town,
    day: u32,
    seen: u64,
    lines: &'a mut Vec<String>,
}

impl Timeline for Clock<'_> {
    fn simulation(&mut self) -> &mut Sim {
        &mut self.t.sim
    }
    fn resolve(&mut self) {
        let mut timed = Vec::new();
        self.t.sim.drain_timed(&mut timed);
        for happening in timed {
            let mut cx = Ctx { sim: &mut self.t.sim, soc: &mut self.t.soc, board: &mut self.t.board };
            let _ = self.t.life.happening(&happening, None, &mut cx);
        }
    }
    fn minute(&mut self) {
        let mut cx = Ctx { sim: &mut self.t.sim, soc: &mut self.t.soc, board: &mut self.t.board };
        let _ = self.t.life.tick(&mut cx);
        self.take();
    }
    fn morning(&mut self) {
        let mut cx = Ctx { sim: &mut self.t.sim, soc: &mut self.t.soc, board: &mut self.t.board };
        let _ = self.t.life.morning(&mut cx);
    }
}

impl Clock<'_> {
    /// The lines said this minute, in order, and the plans of those that had one.
    fn take(&mut self) {
        let chat = self.t.life.chat();
        let (total, _) = chat.totals();
        let new = (total - self.seen) as usize;
        let said = chat.emissions();
        assert!(new <= said.len(), "a minute holds fewer lines than the log keeps");
        for e in &said[said.len() - new..] {
            self.lines.push(format!("d{} t{} p{} -> {:?} {:?} {}", self.day, e.at.0, e.speaker.0, e.target, e.volume, e.surface));
        }
        self.seen = total;
        // the replies and the self-started plans are taken so that they do not pile up
        let _ = self.t.life.take_speech();
        SELF_STARTED.with(|s| s.borrow_mut().clear());
    }
}

/// One seed: its `run` lines, its line count and (first seed only) its lines written whole.
fn run_seed(seed: u64) -> (String, u32, Vec<String>) {
    let mut run = String::new();
    let mut whole = Vec::new();
    let world = genesis::generate(&Params { seed, ..Params::default() });
    let board = Board::on_square(&world);
    let sim = Sim::new(world);
    let mut soc = Society::from_world(sim.world(), persona(), sim.now());
    let mut life = Life::new(&sim, &mut soc);
    life.record_choices(false);
    life.set_living(&sim);
    life.set_speech_mode(organic::SpeechMode::Organic);
    let mut t = Town { sim, soc, board, life };
    {
        let mut cx = Ctx { sim: &mut t.sim, soc: &mut t.soc, board: &mut t.board };
        let _ = t.life.morning(&mut cx);
    }
    SELF_STARTED.with(|s| s.borrow_mut().clear());
    let mut all = String::new();
    let mut count = 0u32;
    let mut seen = t.life.chat().totals().0;
    for day in 1..=DAYS {
        let mut lines = Vec::new();
        let mut clock = Clock { t: &mut t, day, seen, lines: &mut lines };
        let _ = advance(&mut clock, GameTime::DAY as u32);
        seen = clock.seen;
        let text = lines.join("\n");
        line(&mut run, format!("seed {seed} day {day} lines {} digest {:016x}", lines.len(), digest(&text)));
        count += lines.len() as u32;
        all.push_str(&text);
        all.push('\n');
        if seed == SEEDS[0] {
            whole.extend(lines);
        }
    }
    line(&mut run, format!("seed {seed} lines {count} digest {:016x}", digest(&all)));
    (run, count, whole)
}

fn drive() -> Said {
    let mut run = String::new();
    let mut whole = Vec::new();
    let mut total = 0u32;
    // Each seed runs on its own worker thread; SELF_STARTED is thread-local, so each has its own.
    for (piece, count, lines) in golden::par(SEEDS.to_vec(), run_seed) {
        run.push_str(&piece);
        total += count;
        whole.extend(lines);
    }
    line(&mut run, format!("seeds {} days {DAYS} lines {total}", SEEDS.len()));
    line(&mut run, format!("the first {WHOLE} lines of seed {}:", SEEDS[0]));
    for l in whole.iter().take(WHOLE) {
        line(&mut run, format!("  {l}"));
    }
    Said { run }
}

fn said() -> &'static Said {
    static SAID: OnceLock<Said> = OnceLock::new();
    SAID.get_or_init(drive)
}

/// One fixed scene: the player at the inn with its host, in organic mode, in a town of seed 7.
struct Scene {
    sim: Sim,
    soc: Society,
    board: Board,
    life: Life,
    host: PersonId,
    visitor: PersonId,
}

impl Scene {
    fn new() -> Scene {
        let world = genesis::generate(&Params { seed: 7, size: 44, people: 16, ..Params::default() });
        let board = Board::on_square(&world);
        let jobs: Vec<kernel::PlaceId> = world.people.iter().map(|p| p.work).collect();
        let inn = world.places.iter().find(|p| p.kind == PlaceKind::Tavern).expect("an inn").id;
        let host = crate::living::seller_of(&world, &jobs, inn).expect("a host");
        let visitor = PersonId(world.people.len() as u32);
        let mut sim = Sim::new(world);
        let mut soc = Society::from_world(sim.world(), persona(), sim.now());
        let mut life = Life::new(&sim, &mut soc);
        life.set_living(&sim);
        life.one_purse(&mut soc);
        life.set_speech_mode(organic::SpeechMode::Organic);
        for _ in 0..(24 * 60) {
            if sim.bodies()[host.index()].inside() == Some(inn) {
                break;
            }
            sim.advance(60);
        }
        assert_eq!(sim.bodies()[host.index()].inside(), Some(inn), "the host reaches the inn");
        let at = resident_stands(&sim)[host.index()];
        life.set_visitors(vec![Stand { who: visitor, ..at }], 50);
        Scene { sim, soc, board, life, host, visitor }
    }

    /// Says a line to the host and lets 40 game seconds pass; what was said back.
    fn ask(&mut self, text: &str) -> Vec<(String, String)> {
        let id = self.life.chat.fresh_id();
        let from = self.life.chat().visitors()[0];
        let u = Utter { id, speaker: self.visitor, from, text: text.to_string(), volume: Volume::Say, to: Some(self.host) };
        {
            let mut cx = Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
            let _ = self.life.say(u, &mut cx);
        }
        let mut back = Vec::new();
        for _ in 0..40 {
            self.sim.advance(1);
            let mut cx = Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
            self.life.tick(&mut cx);
            for (s, _) in self.life.take_speech() {
                back.push((format!("{:?}", s.plan.utt.act), s.utter.text));
            }
        }
        back
    }
}

/// The 120 lines of the baseline: (set, line, what the game said when the baseline was written).
fn baseline() -> Vec<(&'static str, &'static str, &'static str)> {
    include_str!("../../../docs/chat-english-baseline.tsv")
        .lines()
        .skip(1)
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let c: Vec<&str> = l.split('\t').collect();
            (c[0], c[1], c.last().copied().unwrap_or(""))
        })
        .collect()
}

fn corpus() -> String {
    let rows = baseline();
    let mut scene = Scene::new();
    let mut out = String::new();
    line(&mut out, format!("lines {}", rows.len()));
    let mut moved = 0;
    for (i, (set, said, then)) in rows.iter().enumerate() {
        let back = scene.ask(said);
        let now = if back.is_empty() { "(silence)".to_string() } else { back.iter().map(|(_, t)| t.as_str()).collect::<Vec<_>>().join(" / ") };
        if now != *then {
            moved += 1;
            println!("baseline differs: {set} {said:?}: then {then:?}, now {now:?}");
        }
        let acts: Vec<String> = back.iter().map(|(a, _)| a.clone()).collect();
        line(&mut out, format!("{i:03} {set} {said:?} -> [{}] {now}", acts.join(" ")));
    }
    println!("{moved} of {} replies differ from the baseline tsv", rows.len());
    out
}

mod slow {
    use super::*;

    #[test]
    fn said_run_is_pinned() {
        check("town-pin-said-run", &said().run);
    }

    #[test]
    fn pins_run_twice_alike() {
        // The three jobs are independent; SELF_STARTED is thread-local and each job runs on its own thread.
        let out = golden::par(vec![0, 1, 2], |i| if i == 0 { drive().run } else { corpus() });
        assert_eq!(out[0], said().run);
        assert_eq!(out[1], out[2]);
    }
}

#[test]
fn the_family_reply_agrees_with_the_hosts_kinship_record() {
    let mut scene = Scene::new();
    let bio = scene.sim.world().bio(scene.host).expect("the host has a biography");
    assert!(bio.kin.iter().any(|&(_, kind)| kind == world::Kin::Spouse));
    assert!(bio.kin.iter().all(|&(_, kind)| kind != world::Kin::Child));
    scene.soc.minds.adjust(scene.host, scene.visitor, 30, 0, 0);
    let spouse = bio.kin.iter().find(|&&(_, kind)| kind == world::Kin::Spouse).expect("a spouse").0;
    let said = if scene.sim.world().people[spouse.index()].sex == world::Sex::Man { "I have a husband." } else { "I have a wife." };
    let response = scene.ask("Do you have a family?");
    assert!(response.iter().any(|(_, words)| words == said), "{response:?}");
}

#[test]
fn said_corpus_is_pinned() {
    check("town-pin-said-corpus", &corpus());
}

/// What a fresh scene says back to one line: the acts and the whole text.
pub(crate) fn back_to(said: &str) -> (Vec<String>, String) {
    let back = Scene::new().ask(said);
    (back.iter().map(|(a, _)| a.clone()).collect(), back.iter().map(|(_, t)| t.as_str()).collect::<Vec<_>>().join(" / "))
}

#[test]
fn i_disagree_is_not_accepted() {
    let (acts, text) = back_to("I disagree.");
    assert!(!acts.iter().any(|a| a == "Accept"), "{acts:?} {text}");
    assert_eq!(acts, ["Clarify"], "{text}");
    assert_eq!(text, "What do you mean?");
}

#[test]
fn a_favour_is_not_refused() {
    let (acts, text) = back_to("Could you do me a favour?");
    assert!(!acts.iter().any(|a| a == "Refuse"), "{acts:?} {text}");
    assert!(acts.iter().any(|a| a.starts_with("AskWh")), "{acts:?} {text}");
    assert_eq!(text, "What do you need?");
}

#[test]
fn a_class_only_word_never_commits_a_reply() {
    // Each line rests on a word the general table gives by class only (disagree, favour, stole, attack,
    // wander); none of them is met with an acceptance, a refusal, a promise or an asserted fact.
    let (acts, text) = back_to("Bran stole the bread yesterday.");
    assert_eq!(acts, ["Assert"], "{text}");
    assert_eq!(text, "I don't know Bran.");
    for said in ["I disagree.", "Could you do me a favour?", "I will wander to the mill.", "Please attack the baker."] {
        let (acts, text) = back_to(said);
        for a in &acts {
            assert!(!matches!(a.as_str(), "Accept" | "Refuse" | "Promise" | "Assert" | "Offer"), "{said:?} -> {acts:?} {text}");
        }
    }
}

#[test]
fn a_loss_is_met_with_sympathy() {
    let (acts, text) = back_to("I lost my axe in the forest.");
    assert!(!acts.iter().any(|a| a == "Accept"), "{acts:?} {text}");
    assert!(text.contains("sorry to hear that"), "{text}");
    // The place not said, it is asked.
    let (acts, text) = back_to("I lost my axe.");
    assert!(!acts.iter().any(|a| a == "Accept"), "{acts:?} {text}");
    assert!(text.contains("sorry to hear that") && { let t = text.to_lowercase(); t.ends_with("where is your axe?") || t.ends_with("where your axe is?") }, "{text}");
}

#[test]
fn a_liking_is_met_with_agreement() {
    let (acts, text) = back_to("I like this place.");
    assert!(!acts.iter().any(|a| a == "Accept"), "{acts:?} {text}");
    assert!(text.contains("glad"), "{text}");
}

/// A statement of the player's about themselves is acknowledged, never accepted like a request.
#[test]
fn a_statement_is_never_accepted_like_a_request() {
    let mut seen = 0;
    for (set, said, _) in baseline() {
        if !matches!(set, "self") || said.starts_with("You") {
            continue;
        }
        let (acts, text) = back_to(said);
        seen += 1;
        assert!(!acts.iter().any(|a| a == "Accept"), "{said}: {acts:?} {text}");
    }
    assert!(seen >= 10);
}
