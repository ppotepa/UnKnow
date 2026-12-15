//! Pins every line the town says before the answer moves onto MCL (lingua.md 13.6, step
//! 3S7p). The golden texts (`golden/town-pin-said-*.txt`) are what `town` said on `main`
//! when they were recorded; a step that moves one is wrong. Nothing here reads the clock,
//! a file (but the golden files and the compiled-in baseline) or the network, and nothing
//! is floating point: every draw is the game's own.
//!
//! Three texts. `town-pin-said-run`: seeds 1 to 5, 10 days, the living world on and organic
//! speech, driven by a `Timeline` as the headless binary drives the town; every line said
//! is counted and digested per seed and per day, and the first 80 lines of the first seed
//! are written whole. `town-pin-said-corpus`: the 120 lines of
//! `docs/chat-english-baseline.tsv`, said by the player to the host of the inn in one fixed
//! scene, each with the whole of what was said back. `town-pin-said-kinds`: for a reply and
//! for a self-started line, and each (act, predicate), how many plans the adapter says
//! equal to the plan of the decision (`Adapter`), how many it says differently
//! (`Passed`) and how many give no plan at all (`NoPlan`): the table of 13.6 made permanent.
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
use lingua::english::adapt::{mcl_to_plan, reading_to_mcl};
use lingua::english::{Reading, SpeechPlan};
use overmind::{Persona, Society};
use sim::Sim;
use std::cell::RefCell;
use std::collections::BTreeMap;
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

/// How the adapter takes a plan: the plan of the decision turned into a message and back.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Via {
    Adapter,
    Passed,
    NoPlan,
}

fn via(plan: &SpeechPlan) -> Via {
    let (msg, _) = reading_to_mcl(&Reading { utt: plan.utt.clone(), confidence: 100, certainty: plan.certainty });
    match mcl_to_plan(&msg).0 {
        None => Via::NoPlan,
        Some(mut back) => {
            back.register = plan.register;
            if lingua::english::adapt::same_plan(&back, plan) {
                Via::Adapter
            } else {
                Via::Passed
            }
        }
    }
}

/// Counts of (Adapter, Passed, NoPlan) for each source and (act, predicate).
#[derive(Default)]
struct Kinds {
    table: BTreeMap<(&'static str, String), [u32; 3]>,
}

impl Kinds {
    fn note(&mut self, source: &'static str, plan: &SpeechPlan) {
        let pred = plan.utt.content.as_ref().map_or("-".to_string(), |c| format!("{:?}", c.pred));
        let key = (source, format!("{:?} {pred}", plan.utt.act));
        let v = via(plan);
        let slot = &mut self.table.entry(key).or_default()[v as usize];
        *slot += 1;
    }

    fn text(&self, others: u32, out: &mut String) {
        let mut sums: BTreeMap<&str, [u32; 3]> = BTreeMap::new();
        for ((source, _), n) in &self.table {
            let s = sums.entry(source).or_default();
            for i in 0..3 {
                s[i] += n[i];
            }
        }
        for (source, n) in &sums {
            line(out, format!("{source} lines {} adapter {} passed {} noplan {}", n.iter().sum::<u32>(), n[0], n[1], n[2]));
        }
        line(out, format!("unplanned lines (said by neither path) {others}"));
        for ((source, kind), n) in &self.table {
            line(out, format!("{source} {kind}: adapter {} passed {} noplan {}", n[0], n[1], n[2]));
        }
    }
}

/// What the five seeds said.
struct Said {
    run: String,
    kinds: String,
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
    kinds: &'a mut Kinds,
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
        for (spoken, _) in self.t.life.take_speech() {
            self.kinds.note("reply", &spoken.plan);
        }
        for plan in SELF_STARTED.with(|s| std::mem::take(&mut *s.borrow_mut())) {
            self.kinds.note("self", &plan);
        }
    }
}

fn run_seed(seed: u64, run: &mut String, kinds: &mut Kinds, whole: &mut Vec<String>) -> u32 {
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
        let mut clock = Clock { t: &mut t, day, seen, lines: &mut lines, kinds };
        let _ = advance(&mut clock, GameTime::DAY as u32);
        seen = clock.seen;
        let text = lines.join("\n");
        line(run, format!("seed {seed} day {day} lines {} digest {:016x}", lines.len(), digest(&text)));
        count += lines.len() as u32;
        all.push_str(&text);
        all.push('\n');
        if seed == SEEDS[0] {
            whole.extend(lines);
        }
    }
    line(run, format!("seed {seed} lines {count} digest {:016x}", digest(&all)));
    count
}

fn drive() -> Said {
    let mut run = String::new();
    let mut kinds = Kinds::default();
    let mut whole = Vec::new();
    let mut total = 0u32;
    for seed in SEEDS {
        total += run_seed(seed, &mut run, &mut kinds, &mut whole);
    }
    line(&mut run, format!("seeds {} days {DAYS} lines {total}", SEEDS.len()));
    line(&mut run, format!("the first {WHOLE} lines of seed {}:", SEEDS[0]));
    for l in whole.iter().take(WHOLE) {
        line(&mut run, format!("  {l}"));
    }
    let planned: u32 = kinds.table.values().flatten().sum();
    let mut text = String::new();
    kinds.text(total.saturating_sub(planned), &mut text);
    Said { run, kinds: text }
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
            if sim.bodies()[host.index()].inside == Some(inn) {
                break;
            }
            sim.advance(60);
        }
        assert_eq!(sim.bodies()[host.index()].inside, Some(inn), "the host reaches the inn");
        let tile = resident_stands(&sim)[host.index()].tile;
        life.set_visitors(vec![Stand { who: visitor, place: Some(inn), tile }], 50);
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

#[test]
fn said_run_is_pinned() {
    check("town-pin-said-run", &said().run);
}

#[test]
fn said_corpus_is_pinned() {
    check("town-pin-said-corpus", &corpus());
}

#[test]
fn said_kinds_are_pinned() {
    check("town-pin-said-kinds", &said().kinds);
}

#[test]
fn pins_run_twice_alike() {
    let again = drive();
    assert_eq!(again.run, said().run);
    assert_eq!(again.kinds, said().kinds);
    assert_eq!(corpus(), corpus());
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
    assert_eq!(text, "What do you mean, disagree?");
}

#[test]
fn a_favour_is_not_refused() {
    let (acts, text) = back_to("Could you do me a favour?");
    assert!(!acts.iter().any(|a| a == "Refuse"), "{acts:?} {text}");
    assert!(acts.iter().any(|a| a == "Clarify"), "{acts:?} {text}");
    assert!(text.ends_with("What is a favour?"), "{text}");
}

#[test]
fn a_class_only_word_never_commits_a_reply() {
    // Each line rests on a word the general table gives by class only (disagree, favour, stole, attack,
    // wander); none of them is met with an acceptance, a refusal, a promise or an asserted fact.
    for said in ["I disagree.", "Could you do me a favour?", "Bran stole the bread yesterday.", "I will wander to the mill.", "Please attack the baker."] {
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
    assert!(text.contains("sorry to hear that") && text.to_lowercase().ends_with("where is your axe?"), "{text}");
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
