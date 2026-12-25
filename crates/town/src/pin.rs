//! Pins the present behaviour of `town` before it moves onto MCL (lingua.md
//! 13.4, step 3S4p). The golden texts (`golden/town-pin-*.txt`) are what
//! `town` did on `main` when they were recorded; a step that moves one is
//! wrong. Nothing here reads the clock, a file (but the golden files) or the
//! network, and nothing is floating point: every draw is the game's own.
//!
//! Three texts: the run of 3 seeds over 8 days, driven by a `Timeline` as the
//! binaries drive the town (a day's digests, and the first day whole); the
//! scenes, scripted through the crate-private calls (a request, a dispute, the
//! reasons of a route, the group telling, the weighing of 30 frames, the
//! questions of 20 vague frames, and the spelling of every intent and act);
//! and the decision records of the run (the first 40 whole, the rest by digest).
use know::fx::GistForms;
use crate::report::{Act, Answer};
use crate::timeline::{advance, Timeline};
use crate::*;
use golden::check;
use kernel::{GameTime, Hash64, PersonId, PlaceId, Unit};
use overmind::{Persona, Society};
use sim::Sim;
use std::collections::BTreeMap;
use world::items::Item;
use world::social::{asks_feeling, deed, feels, incident, Feeling};
use know::fx::Belief;
use world::{beast, Evidence, Gist, Stance, Namer, Params, Who, Facet, Sheet, Skill, Temperament, Stuff, Moment, Site};

const SEEDS: [u64; 3] = [1, 2, 3];
const DAYS: u32 = 8;
const PEOPLE: usize = 16;
const SIZE: u16 = 44;

/// The town of a seed: 44 tiles to a side and 16 people, with the group
/// telling on and the decision records on, and the speech of the old mode.
struct Town {
    sim: Sim,
    soc: Society,
    board: Board,
    life: Life,
}

macro_rules! cx {
    ($t:ident) => {
        Ctx { sim: &mut $t.sim, soc: &mut $t.soc, board: &mut $t.board }
    };
}

fn persona() -> Persona {
    let h = Unit::HALF;
    Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } }
}

fn town(seed: u64) -> Town {
    let world = genesis::generate(&Params { seed, size: SIZE, people: PEOPLE as u16, ..Params::default() });
    let board = Board::on_square(&world);
    let sim = Sim::new(world);
    let mut soc = Society::from_world(sim.world(), persona(), sim.now());
    let mut life = Life::new(&sim, &mut soc);
    life.enable_group_conversations();
    life.record_choices(true);
    life.set_speech_mode(organic::SpeechMode::Old);
    Town { sim, soc, board, life }
}

/// The timeline of the binaries: each minute the town ticks, each happening is
/// written as the simulation drains it, and the morning is at six.
struct Clock<'a> {
    t: &'a mut Town,
    reports: Vec<Report>,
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
            let step = self.t.life.happening(&happening, None, &mut cx);
            self.reports.extend(step.reports);
        }
    }
    fn minute(&mut self) {
        let mut cx = Ctx { sim: &mut self.t.sim, soc: &mut self.t.soc, board: &mut self.t.board };
        let reports = self.t.life.tick(&mut cx);
        self.reports.extend(reports);
    }
    fn morning(&mut self) {
        let mut cx = Ctx { sim: &mut self.t.sim, soc: &mut self.t.soc, board: &mut self.t.board };
        let reports = self.t.life.morning(&mut cx);
        self.reports.extend(reports);
    }
}

/// Runs the town on for `seconds` through the timeline; gives the reports of the span.
fn advance_secs(t: &mut Town, seconds: u32) -> Vec<Report> {
    let mut clock = Clock { t, reports: Vec::new() };
    let _ = advance(&mut clock, seconds);
    clock.reports
}

fn morning(t: &mut Town) -> Vec<Report> {
    let mut cx = cx!(t);
    t.life.morning(&mut cx)
}

fn line(out: &mut String, text: String) {
    out.push_str(&text);
    out.push('\n');
}

/// A Hash64 of a text: any change to it fails the golden.
fn digest(text: &str) -> u64 {
    let mut h = Hash64::new();
    h.bytes(text.as_bytes());
    h.finish()
}

/// The name of a report's kind: the word its `What` begins with.
fn kind_of(what: &What) -> String {
    format!("{what:?}").split(|c: char| !c.is_alphanumeric()).next().unwrap_or("").to_string()
}

fn mark(out: &mut String, label: &str, t: &Town) {
    line(out, format!("{label} domain {:016x} life {:016x}", domain_hash(&t.sim, &t.soc, &t.life, &t.board), t.life.hash()));
}

/// Up to this many reports are written whole; a longer list is given by its
/// count and a digest of its whole text.
const WHOLE_REPORTS: usize = 12;

fn reports_text(out: &mut String, label: &str, reports: &[Report]) {
    if reports.len() > WHOLE_REPORTS {
        line(out, format!("{label} reports {} digest {:016x}", reports.len(), digest(&format!("{reports:?}"))));
        return;
    }
    line(out, format!("{label} reports {}", reports.len()));
    for r in reports {
        line(out, format!("  {r:?}"));
    }
}

/// The codes of the names the spelling uses: the same as the overmind pin's.
struct Spell;

impl Namer for Spell {
    fn person(&self, p: PersonId) -> String {
        format!("person{}", p.0)
    }
    fn place(&self, p: PlaceId) -> String {
        format!("place{}", p.0)
    }
    fn kind(&self, k: u8) -> String {
        format!("kind{k}")
    }
    fn beast(&self, b: u8) -> String {
        format!("beast{b}")
    }
    fn item(&self, i: u8) -> String {
        format!("item{i}")
    }
    fn feeling(&self, f: u8) -> String {
        format!("feeling{f}")
    }
}

/// What a deed of this verb takes, as the game's own past draws it.
fn thing_for(verb: &'static str, n: u32) -> Stuff {
    match verb {
        "Steal" => Stuff::Coins(2 + n as u16),
        "Give" => Stuff::Item(Item::Bread as u8),
        _ => Stuff::None,
    }
}

fn seen(claim: Gist, now: GameTime) -> Belief {
    Belief { claim, confidence: Unit::ONE, evidence: Evidence::Witnessed, teller: None, via: None, hops: 0, acquired: now, worn: 0 }
}

/// The text of the whole run: per day the digests and counts; the first day of the first seed whole.
fn run_texts(run: &mut String, records: &mut Vec<String>) {
    for seed in SEEDS {
        let mut t = town(seed);
        line(run, format!("seed {seed} people {PEOPLE} size {SIZE} at {}", t.sim.now().0));
        for day in 1..=DAYS {
            let reports = advance_secs(&mut t, GameTime::DAY as u32);
            let mut kinds: BTreeMap<String, usize> = BTreeMap::new();
            for r in &reports {
                *kinds.entry(kind_of(&r.what)).or_insert(0) += 1;
            }
            let kinds: Vec<String> = kinds.iter().map(|(k, n)| format!("{k}:{n}")).collect();
            let plans: String = (0..PEOPLE as u32).map(|i| format!("{:?}", t.life.plans(PersonId(i)))).collect::<Vec<_>>().join("\n");
            line(
                run,
                format!(
                    "seed {seed} day {day} now {} domain {:016x} life {:016x} reports {} [{}] reports# {:016x} notes {} notes# {:016x} requests# {:016x} plans# {:016x}",
                    t.sim.now().0,
                    domain_hash(&t.sim, &t.soc, &t.life, &t.board),
                    t.life.hash(),
                    reports.len(),
                    kinds.join(" "),
                    digest(&format!("{reports:?}")),
                    t.board.notes.len(),
                    digest(&format!("{:?}", t.board.notes)),
                    digest(&format!("{:?}", t.life.requests())),
                    digest(&plans),
                ),
            );
            if seed == SEEDS[0] && day == 1 {
                for r in &reports {
                    line(run, format!("  {r:?}"));
                }
            }
            records.extend(t.life.take_records());
        }
    }
}

fn records_text(records: &[String], out: &mut String) {
    line(out, format!("records {} digest {:016x}", records.len(), digest(&records.join("\n"))));
    for r in records.iter().take(40) {
        line(out, r.clone());
    }
    if records.len() > 40 {
        line(out, format!("records 41..{} digest {:016x}", records.len(), digest(&records[40..].join("\n"))));
    }
}

/// A request goes up, is backed, is taken up, answered, done, and found out to be false.
fn request_scene(out: &mut String, seed: u64) {
    line(out, format!("-- request seed {seed}"));
    let mut t = town(seed);
    let reports = morning(&mut t);
    reports_text(out, "morning", &reports);
    for _ in 0..12 {
        if !t.life.requests().is_empty() {
            break;
        }
        let reports = advance_secs(&mut t, 30 * 60);
        reports_text(out, "span", &reports);
    }
    let Some((id, want, author, reward)) = t.life.requests().first().map(|r| (r.id, r.want.clone(), r.author, r.reward())) else {
        line(out, "no request".to_string());
        return;
    };
    mark(out, "posted", &t);
    // A second wish for the same thing backs the request.
    let backer = if author == PersonId(1) { PersonId(2) } else { PersonId(1) };
    t.life.post_request(backer, want, 3, 0, &mut cx!(t));
    let reports = t.life.take();
    reports_text(out, "back", &reports);
    mark(out, "backed", &t);
    let liar = PersonId(t.sim.bodies().len() as u32);
    let asked = t.life.answer(author, liar, id, reward + 4, &cx!(t));
    line(out, format!("answer {asked:?}"));
    let (answer, paid) = t.life.take_up(liar, author, id, reward, Cause::None, &mut cx!(t));
    line(out, format!("take_up {answer:?} {paid}"));
    let reports = t.life.take();
    reports_text(out, "take_up", &reports);
    mark(out, "taken", &t);
    // The author believes a kill that did not happen, and pays on it.
    let day = t.sim.now().day() as u32;
    let claim = Gist::new("Kill").agent(Who::Person(liar)).patient(Who::Beast(beast::BOAR)).on(Moment::Day(day));
    let now = t.sim.now();
    t.soc.minds.learn(author, Belief { claim, confidence: Unit::from_percent(70), evidence: Evidence::Told, teller: Some(liar), via: None, hops: 1, acquired: now, worn: 0 });
    let settled = t.life.settle(&mut cx!(t));
    reports_text(out, "settle", &settled);
    mark(out, "settled", &t);
    let next = advance_secs(&mut t, 24 * 60 * 60);
    reports_text(out, "next day", &next);
    line(out, format!("request {:?}", t.life.request(id)));
    mark(out, "found out", &t);
}

/// Open a dispute, read it with and without submission, with a reason to stay away or none.
fn dispute_scene(out: &mut String, seed: u64) {
    for other in [false, true] {
        line(out, format!("-- dispute seed {seed} other {other}"));
        let mut t = town(seed);
        let worker = t.sim.world().people.iter().find(|p| p.work != p.home && t.soc.goods[p.id.index()].count(Item::Bread) > 0).map_or(PersonId(0), |p| p.id);
        let witness = PersonId((worker.0 + 1) % PEOPLE as u32);
        let Some(case) = t.life.open_dispute(worker, witness, PersonId(PEOPLE as u32), Cause::Snap, &mut cx!(t)) else {
            line(out, "no dispute".to_string());
            continue;
        };
        line(out, format!("dispute {case:?}"));
        mark(out, "opened", &t);
        let first = case.read(&mut t.life, true, Cause::Snap, &mut cx!(t));
        line(out, format!("read submit true {first}"));
        if other {
            let now = t.sim.now();
            let frame = deed("Attack", PersonId(12), Who::Person(worker), Stuff::None, case.work, 60);
            t.soc.minds.learn(worker, seen(frame, now));
            t.life.stay_away(worker, case.work, 63, 1, frame, &mut cx!(t));
        }
        let plain = case.read(&mut t.life, false, Cause::Snap, &mut cx!(t));
        let submitted = case.read(&mut t.life, true, Cause::Snap, &mut cx!(t));
        line(out, format!("read plain {plain} submit {submitted}"));
        line(out, format!("persuaded {} avoids {}", case.persuaded(&t.sim, &t.soc.minds), t.sim.avoids(worker, case.work)));
        let reports = t.life.take();
        reports_text(out, "read", &reports);
        mark(out, "read", &t);
    }
}

/// A reason to stay away is kept or withdrawn by a change to what the one asked holds: a
/// belief that covers it, one that contradicts it, or none (it was never held).
fn reasons_scene(out: &mut String, seed: u64) {
    for case in 0..3u8 {
        line(out, format!("-- reasons seed {seed} case {case}"));
        let mut t = town(seed);
        let worker = PersonId(0);
        let place = PlaceId(0);
        let now = t.sim.now();
        let claim = deed("Attack", PersonId(12), Who::Person(worker), Stuff::None, place, 60);
        t.life.stay_away(worker, place, 63, 1, claim, &mut cx!(t));
        match case {
            0 => {
                t.soc.minds.learn(worker, seen(claim, now));
            }
            1 => {
                t.soc.minds.learn(worker, seen(claim.mode(Stance::Not), now));
            }
            _ => {}
        }
        t.life.review(&mut cx!(t));
        let reports = t.life.take();
        reports_text(out, "review", &reports);
        mark(out, "review", &t);
        line(out, format!("held {}", t.soc.minds.holds(worker, &claim).is_some()));
    }
}

/// A telling in public: the group takes a turn, a bystander joins, a turn is private.
fn group_scene(out: &mut String, seed: u64) {
    line(out, format!("-- group seed {seed}"));
    let mut t = town(seed);
    let (speaker, target, witness, bystander) = (PersonId(0), PersonId(1), PersonId(2), PersonId(3));
    let place = PlaceId(0);
    let now = t.sim.now();
    let precise = deed("Kill", speaker, Who::Beast(beast::BOAR), Stuff::None, place, now.day() as u32);
    let vague = precise.patient(Who::SomeBeast);
    t.soc.minds.learn(speaker, seen(vague, now));
    t.soc.minds.learn(witness, seen(precise, now));
    let began = t.life.begin_public_telling(speaker, target, &Claim::from_gist(&vague), Cause::Snap, &mut cx!(t));
    line(out, format!("begin_public_telling {began} pending {}", t.life.group_pending(0)));
    let reports = t.life.take();
    reports_text(out, "begin", &reports);
    mark(out, "begin", &t);
    let joined = [t.life.join_group(0, bystander, Cause::None), t.life.join_group(0, witness, Cause::None)];
    line(out, format!("joined {joined:?}"));
    if let Some(group) = t.life.conversations.active.first_mut() {
        group.next_turn = now;
    }
    let ticked = t.life.tick_groups(&mut cx!(t));
    line(out, format!("tick_groups {ticked}"));
    let reports = t.life.take();
    reports_text(out, "turns", &reports);
    mark(out, "turns", &t);
    let private = ::talk::Move { actor: speaker, target, act: ::talk::Act::Tell, tone: ::talk::Tone::Plain, topic: Some(know::claim::Claim::from_gist(&vague)) };
    let private_turn = t.life.group_turn(0, private, true, &mut cx!(t));
    let public = ::talk::Move { actor: witness, target: speaker, act: ::talk::Act::Confirm, tone: ::talk::Tone::Warm, topic: Some(know::claim::Claim::from_gist(&vague)) };
    let public_turn = t.life.group_turn(0, public, false, &mut cx!(t));
    line(out, format!("private turn {private_turn} public turn {public_turn}"));
    let reports = t.life.take();
    reports_text(out, "private", &reports);
    mark(out, "private", &t);
}

/// Thirty frames weighed by four people: the 20 verbs as they are told, and ten others.
fn weigh_scene(out: &mut String, seed: u64) {
    line(out, format!("-- weigh seed {seed}"));
    let mut t = town(seed);
    let places = [PlaceId(0), PlaceId(1), PlaceId(2)];
    let mut frames: Vec<Gist> = world::Gist::VERBS
        .iter()
        .enumerate()
        .map(|(i, &v)| Gist::new(v).agent(Who::Person(PersonId(1))).patient(Who::Person(PersonId(2))).thing(thing_for(v, i as u32)).at(Site::At(places[i % 3])).on(Moment::Day(60)))
        .collect();
    frames.push(Gist::new("Attack").agent(Who::Person(PersonId(1))).patient(Who::Person(PersonId(2))).mode(Stance::Not).at(Site::At(places[0])).on(Moment::Day(60)));
    frames.push(Gist::new("Kill").agent(Who::Person(PersonId(1))).patient(Who::Beast(beast::BOAR)).mode(Stance::Maybe).at(Site::At(places[1])).on(Moment::About(60)));
    frames.push(Gist::new("Give").agent(Who::Person(PersonId(3))).patient(Who::Person(PersonId(0))).thing(Stuff::Item(Item::Bread as u8)).mode(Stance::Wants(Who::Person(PersonId(0)))));
    frames.push(Gist::new("Steal").agent(Who::Someone).mode(Stance::Asks(Facet::Agent)).at(Site::At(places[0])));
    frames.push(Gist::new("Lie").agent(Who::Person(PersonId(2))).patient(Who::Person(PersonId(0))).mode(Stance::AsksIf));
    frames.push(deed("Attack", PersonId(3), Who::Person(PersonId(4)), Stuff::None, places[2], 60));
    frames.push(feels(PersonId(1), Feeling::Fear, PersonId(2)));
    frames.push(asks_feeling(PersonId(1), PersonId(2)));
    frames.push(incident(incident::THEFT, places[0], 60));
    frames.push(Gist::new("Need").agent(Who::Person(PersonId(3))).thing(Stuff::Item(Item::Bread as u8)).at(Site::At(places[2])).on(Moment::Day(60)));
    line(out, format!("frames {}", frames.len()));
    for (i, f) in frames.iter().enumerate() {
        let who = PersonId((i % 4) as u32);
        t.life.weigh(who, &Claim::from_gist(f), &mut cx!(t));
        let reports = t.life.take();
        line(out, format!("weigh {i} p{} {f:?}", who.0));
        reports_text(out, "  made", &reports);
    }
    mark(out, "weighed", &t);
    for r in t.life.take_records() {
        line(out, format!("record {r}"));
    }
}

/// The question about twenty vague frames.
fn question_scene(out: &mut String) {
    line(out, "-- questions".to_string());
    let refs = [Who::Someone, Who::SomeBeast, Who::Unknown, Who::Unspecified];
    for (i, &v) in world::Gist::VERBS.iter().enumerate() {
        let place = if i % 2 == 0 { Site::Unknown } else { Site::At(PlaceId(i as u32)) };
        let f = Gist::new(v).agent(refs[i % 4]).patient(refs[(i + 1) % 4]).thing(thing_for(v, i as u32)).at(place).on(Moment::Unknown);
        line(out, format!("question {i} {f:?} -> {:?}", crate::intent::question(&f)));
    }
}

/// Every intent and every act, spelt with the same names.
fn spell_scene(out: &mut String) {
    line(out, "-- spelling".to_string());
    let n = Spell;
    let (who, of, to) = (PersonId(1), PersonId(2), PersonId(3));
    let claim = Claim::from_gist(&deed("Attack", who, Who::Person(of), Stuff::None, PlaceId(0), 60));
    let intents = [
        Intent::Tell { to, claim: claim.clone() },
        Intent::Warn { claim: claim.clone() },
        Intent::Avoid { place: PlaceId(3), until: 64 },
        Intent::Ask { of, claim: claim.clone() },
        Intent::Post { claim: claim.clone() },
        Intent::Request { want: claim.clone(), reward: 8 },
        Intent::Offer { to, thing: Stuff::Coins(3) },
        Intent::Nothing,
    ];
    for i in &intents {
        line(out, format!("intent {}", i.spell(&n)));
    }
    let acts = [
        Act::Seek { who, to },
        Act::Go { who, to: PlaceId(3) },
        Act::Avoid { who, place: PlaceId(3), until: 64 },
        Act::Review { who, place: PlaceId(3), still: true },
        Act::Review { who, place: PlaceId(3), still: false },
        Act::Asked { who, of, got: Some(claim.clone()) },
        Act::Asked { who, of, got: None },
        Act::Offered { who, to, thing: Stuff::Help },
        Act::GaveUp { who, what: "warn" },
        Act::Back { who, author: of, request: 1, coins: 5, total: 12 },
        Act::TakeUp { who, with: of, request: 1, ask: 16 },
        Act::Accept { who, with: of, request: 1, reward: 14 },
        Act::Done { request: 1, by: who, known: of },
        Act::FoundOut { who, liar: of, request: 1 },
    ];
    for a in &acts {
        line(out, format!("act {}", a.spell(&n)));
    }
    for answer in [Answer::Agree, Answer::Counter, Answer::Decline, Answer::Paid, Answer::Lied, Answer::Void] {
        line(out, format!("answer {}", answer.word()));
    }
}

fn scenes_text(out: &mut String) {
    for seed in SEEDS {
        request_scene(out, seed);
        dispute_scene(out, seed);
        reasons_scene(out, seed);
        group_scene(out, seed);
        weigh_scene(out, seed);
    }
    question_scene(out);
    spell_scene(out);
}

mod slow {
    use super::*;

    #[test]
    fn present_behaviour_is_pinned() {
        let mut run = String::new();
        let mut records = Vec::new();
        run_texts(&mut run, &mut records);
        check("town-pin-run", &run);
        let mut scenes = String::new();
        scenes_text(&mut scenes);
        check("town-pin-scenes", &scenes);
        let mut recorded = String::new();
        records_text(&records, &mut recorded);
        check("town-pin-records", &recorded);
    }
}
