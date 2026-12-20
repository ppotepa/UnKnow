//! Golden tests: each names a consequence the owner asked for.

use know::claim::Claim;
use crate::*;
use kernel::{GameTime, PersonId, PlaceId, Unit};
use talk::{read, Act, Move, Outcome, Talk, Tone, Weight};
use know::claim::build::{asks_feeling, deed, feels, incident};
use know::Held;
use world::{Evidence, Feeling, Namer, Who, Relation, Sheet, Skill, Temperament, Tension, Stuff};
mod reports;
mod records;
mod standing;
use standing::{town, trusted_by_all};
mod deals;
use deals::shop;

const NOW: GameTime = GameTime(12 * GameTime::HOUR);
const YOU: PersonId = PersonId(0);
const EDDA: PersonId = PersonId(1);
const TOM: PersonId = PersonId(2);

fn temper(warmth: u8, openness: u8) -> Temperament {
    let h = Unit::HALF;
    Temperament { openness: Unit::from_percent(openness), discipline: h, sociability: h, warmth: Unit::from_percent(warmth), neuroticism: h }
}

fn persona(warmth: u8) -> Persona {
    Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: temper(warmth, 50) }
}

fn society(n: usize) -> Society {
    let mut soc = Society::new((0..n).map(|_| persona(50)).collect());
    soc.stores = vec![PlaceId(0)];
    soc
}

fn calm(n: usize) -> Vec<Tension> {
    vec![Tension::ZERO; n]
}

fn tense(level: u8) -> Tension {
    let u = Unit::from_percent(level);
    Tension { anxiety: u, irritability: u, suspicion: u }
}

fn mv(act: Act, tone: Tone, topic: Option<Claim>) -> Move {
    Move { actor: YOU, target: EDDA, act, tone, topic }
}

fn theft(who: PersonId) -> Claim {
    deed("Steal", who, Who::Person(PersonId(3)), Stuff::Coins(4), PlaceId(1), 0)
}

fn saw(claim: &Claim) -> Held {
    Held { claim: claim.clone(), confidence: Unit::from_percent(95), evidence: Evidence::Witnessed, teller: None, via: None, hops: 0, acquired: NOW, worn: 0 }
}

/// The situation of `me` facing `m` with a given outcome.
fn facing(soc: &Society, me: PersonId, m: Move, outcome: Outcome, tension: &mut [Tension]) -> Situation {
    let moment = Moment { now: NOW, seed: 7, mood: Tension::ZERO, place: PlaceId(0), tension, near: &[], deal: None };
    soc.situation(me, m.clone(), read(&m, false, 0), Weight { power: 0, resistance: 0 }, outcome, &moment)
}

/// Decides and applies for `me`; returns the operations as carried out.
fn run(soc: &mut Society, me: PersonId, m: Move, outcome: Outcome, tension: &mut [Tension]) -> Vec<Done> {
    let s = facing(soc, me, m, outcome, tension);
    let ops = Rules.decide(&s);
    let mut book = soc.book(tension);
    apply(&ops, &s, &mut book, NOW)
}

fn ops_of(done: &[Done]) -> Vec<Op> {
    done.iter().map(|d| d.op.clone()).collect()
}

#[test]
fn mismatched_population_tables_leave_every_purse_unchanged() {
    let mut soc = society(3);
    soc.goods[EDDA.index()].coins = 2;
    let mut tension = calm(3);
    let situation = facing(&soc, EDDA, mv(Act::Give, Tone::Plain, None), Outcome::Yields, &mut tension);
    soc.goods.truncate(1);
    let before = soc.goods.clone();
    let mut book = soc.book(&mut tension);
    let done = apply(&[Op::Pay { from: EDDA, to: YOU, n: 1 }], &situation, &mut book, NOW);
    assert_eq!(done[0].note, Note::Dropped);
    assert!(soc.goods == before);
}

/// Short names for the tests' people, places as ids.
struct N;

impl Namer for N {
    fn person(&self, p: PersonId) -> String {
        ["you", "edda", "tom", "ada", "bram"].get(p.index()).map_or("?".to_string(), |s| s.to_string())
    }
    fn place(&self, p: PlaceId) -> String {
        format!("p{}", p.0)
    }
    fn kind(&self, k: u8) -> String {
        world::kind_word(k).to_string()
    }
    fn beast(&self, b: u8) -> String {
        world::beast::word(b).to_string()
    }
    fn item(&self, i: u8) -> String {
        format!("item{i}")
    }
    fn feeling(&self, f: u8) -> String {
        Feeling::from_code(f).word().to_string()
    }
}

#[test]
fn a_friend_and_a_stranger_get_different_operations() {
    let greet = mv(Act::Greet, Tone::Warm, None);
    let mut friendly = society(3);
    friendly.minds.adjust(EDDA, YOU, 60, 50, 40);
    let mut strange = society(3);
    strange.town.add_claim(&theft(YOU), 60);
    let a = ops_of(&run(&mut friendly, EDDA, greet.clone(), Outcome::Yields, &mut calm(3)));
    let b = ops_of(&run(&mut strange, EDDA, greet, Outcome::Yields, &mut calm(3)));
    assert_ne!(a, b);
    assert!(a.contains(&Op::Say { act: Act::Greet, tone: Tone::Warm, topic: None }), "{a:?}");
}

#[test]
fn a_lie_against_what_the_listener_saw_is_refuted() {
    let mut soc = society(4);
    soc.minds.learn_held(EDDA, saw(&theft(TOM)));
    let lie = theft(PersonId(3));
    let done = run(&mut soc, EDDA, mv(Act::Tell, Tone::Plain, Some(lie.clone())), Outcome::Yields, &mut calm(4));
    let ops = ops_of(&done);
    assert!(ops.iter().any(|o| matches!(o, Op::Say { act: Act::Deny, .. })), "{ops:?}");
    assert!(soc.minds.relation(EDDA, YOU).trust < 0);
    assert!(soc.minds.held(EDDA, &lie).is_none());
    let lied = deed("Lie", YOU, Who::Person(EDDA), Stuff::None, PlaceId(1), 0);
    assert_eq!(soc.minds.held(EDDA, &lied).unwrap().evidence, Evidence::Own);
    // The speaker hears the truth back.
    assert!(soc.minds.held(YOU, &theft(TOM)).is_some());
}

#[test]
fn praise_warms_a_warm_person_more_than_a_cold_one() {
    let liking = |warmth: u8| {
        let mut soc = society(3);
        soc.people[EDDA.index()] = persona(warmth);
        soc.minds.adjust(EDDA, YOU, 30, 0, 0);
        run(&mut soc, EDDA, mv(Act::Praise, Tone::Warm, None), Outcome::Yields, &mut calm(3));
        soc.minds.relation(EDDA, YOU).liking
    };
    assert!(liking(90) > liking(10));
    assert!(liking(10) > 0);
}

#[test]
fn pressure_hardens_a_tense_person() {
    let press = |level: u8| {
        let mut soc = society(3);
        soc.minds.adjust(EDDA, YOU, 30, 0, 0);
        let mut t = calm(3);
        t[EDDA.index()] = tense(level);
        let ops = ops_of(&run(&mut soc, EDDA, mv(Act::Insist, Tone::Firm, None), Outcome::Holds, &mut t));
        (ops.contains(&Op::End), soc.minds.relation(EDDA, YOU).trust, t[EDDA.index()].irritability)
    };
    let (ends, trust, irritated) = press(60);
    assert!(ends && trust < 0);
    let (calm_ends, calm_trust, calm_irritated) = press(10);
    assert!(!calm_ends && calm_trust == 0);
    assert!(irritated > tense(60).irritability && calm_irritated > tense(10).irritability);
}

#[test]
fn an_overhearer_gains_a_belief_about_what_was_said() {
    let mut soc = society(4);
    let claim = theft(TOM);
    soc.minds.learn_held(YOU, saw(&claim));
    let near = [(PersonId(3), 0)];
    let mut t = calm(4);
    let mut m = Moment { now: NOW, seed: 1, mood: Tension::ZERO, place: PlaceId(0), tension: &mut t, near: &near, deal: None };
    let ex = soc.exchange(&mut Rules, &mut Talk::new(), mv(Act::Tell, Tone::Plain, Some(claim.clone())), &mut m).unwrap();
    assert_eq!(ex.heard.len(), 1);
    assert!(soc.minds.held(PersonId(3), &claim).is_some());

    let mut soc = society(4);
    let mut m = Moment { now: NOW, seed: 1, mood: Tension::ZERO, place: PlaceId(0), tension: &mut t, near: &near, deal: None };
    soc.exchange(&mut Rules, &mut Talk::new(), mv(Act::Praise, Tone::Warm, None), &mut m).unwrap();
    let fond = feels(YOU, Feeling::Liking, EDDA);
    assert_eq!(soc.minds.held(PersonId(3), &fond).unwrap().evidence, Evidence::Witnessed);
}

#[test]
fn a_told_claim_strengthens_the_rumour() {
    let mut soc = society(4);
    let claim = theft(TOM);
    soc.minds.learn_held(YOU, saw(&claim));
    let before = soc.town.strength_of(&claim);
    run(&mut soc, EDDA, mv(Act::Gossip, Tone::Plain, Some(claim.clone())), Outcome::Yields, &mut calm(4));
    assert!(soc.town.strength_of(&claim) > before);
    assert!(soc.minds.held(EDDA, &claim).is_some());
}

#[test]
fn a_stranger_is_met_with_the_towns_view() {
    let mut soc = society(4);
    soc.town.add_claim(&theft(YOU), 80);
    assert!(soc.town.view(YOU) < 0);
    let done = run(&mut soc, EDDA, mv(Act::Greet, Tone::Plain, None), Outcome::Yields, &mut calm(4));
    assert!(ops_of(&done).iter().any(|o| matches!(o, Op::Relate { bond: Bond::Trust, by, .. } if *by < 0)));
    assert!(soc.minds.relation(EDDA, YOU).trust < 0);
    // A closed mind takes the town's word more than an open one.
    let closed = impression(-40, &temper(50, 0));
    let open = impression(-40, &temper(50, 100));
    assert!(closed.trust < open.trust);
}

#[test]
fn a_policy_can_be_wrong_but_not_illegal() {
    let mut soc = society(3);
    let mut t = calm(3);
    let s = facing(&soc, EDDA, mv(Act::Greet, Tone::Plain, None), Outcome::Yields, &mut t);
    let mut ops = vec![
        Op::Relate { from: EDDA, to: YOU, bond: Bond::Liking, by: 100 },
        Op::Relate { from: TOM, to: YOU, bond: Bond::Liking, by: 5 },
        Op::Tense { who: TOM, strand: Strand::Anxiety, by: 5 },
        Op::tell(EDDA, YOU, &theft(TOM)),
        Op::believe(EDDA, &theft(TOM), 5),
        Op::remember(TOM, &theft(TOM)),
        Op::Relate { from: EDDA, to: PersonId(99), bond: Bond::Trust, by: 5 },
    ];
    ops.extend(std::iter::repeat_n(Op::End, MAX_OPS));
    let mut book = soc.book(&mut t);
    let done = apply(&ops, &s, &mut book, NOW);
    let notes: Vec<Note> = done.iter().map(|d| d.note).collect();
    assert_eq!(notes[0], Note::Clamped);
    assert!(notes[1..7].iter().all(|n| *n == Note::Dropped), "{notes:?}");
    assert_eq!(*notes.last().unwrap(), Note::Dropped);
    assert_eq!(soc.minds.relation(EDDA, YOU).liking, 20);
    assert_eq!(t[TOM.index()], Tension::ZERO);
}

#[test]
fn operations_spell_in_one_line() {
    let op = Op::Relate { from: EDDA, to: YOU, bond: Bond::Trust, by: 6 };
    assert_eq!(op.spell(&N), "REL edda you trust +6");
    let say = Op::say(Act::TakeLeave, Tone::Warm, Some(&theft(TOM)));
    assert_eq!(say.spell(&N), "SAY take-leave warm steal(agent:tom patient:ada thing:4-coins place:at(p1) time:d0)");
    assert_eq!(Op::Tense { who: TOM, strand: Strand::Anxiety, by: -3 }.spell(&N), "TENSE tom anxiety -3");
}

fn roots(n: usize) -> Vec<Roots> {
    (0..n).map(|i| Roots { home: PlaceId((i / 3) as u32), work: PlaceId(10 + (i % 4) as u32) }).collect()
}

fn generated(seed: u64) -> Society {
    let mut soc = Society::new((0..13).map(|i| persona(20 + i as u8 * 5)).collect());
    past(&roots(12), &mut soc.minds, seed, NOW);
    soc.town = Town::gather(&soc.minds, 13);
    soc
}

#[test]
fn the_past_repeats_by_seed_and_holds_rumours() {
    assert_eq!(generated(3).hash(), generated(3).hash());
    assert_ne!(generated(3).hash(), generated(4).hash());
    assert!(!generated(3).town.rumours().is_empty());
}

#[test]
fn two_people_asked_about_a_third_answer_differently() {
    let soc = generated(5);
    let mut answers = Vec::new();
    for asked in 1..13u32 {
        let question = Move { actor: PersonId(12), target: PersonId(asked), act: Act::Ask, tone: Tone::Plain, topic: Some(asks_feeling(PersonId(asked), PersonId(0))) };
        let s = facing(&soc, PersonId(asked), question, Outcome::Yields, &mut calm(13));
        let said: Vec<Op> = Rules.decide(&s).into_iter().filter(|o| matches!(o, Op::Say { .. })).collect();
        answers.push(said);
    }
    answers.sort_by_key(|a| format!("{a:?}"));
    answers.dedup();
    assert!(answers.len() >= 2, "{answers:?}");
}

#[test]
fn a_talk_never_passes_six_exchanges() {
    let mut soc = society(3);
    let mut t = calm(3);
    let mut talk = Talk::new();
    let mut held = 0;
    for _ in 0..10 {
        let mut m = Moment { now: NOW, seed: 2, mood: Tension::ZERO, place: PlaceId(0), tension: &mut t, near: &[], deal: None };
        if soc.exchange(&mut Rules, &mut talk, mv(Act::Praise, Tone::Warm, None), &mut m).is_some() {
            held += 1;
        }
    }
    assert!(held <= 6 && talk.over());
}

use world::items::{Holdings, Item};

#[test]
fn a_draught_lowers_tension_and_is_used_up() {
    let mut soc = shop();
    soc.goods[YOU.index()].add(Item::Draught, 1);
    let mut t = calm(3);
    t[YOU.index()] = tense(50);
    let mut m = Moment { now: NOW, seed: 7, mood: Tension::ZERO, place: PlaceId(0), tension: &mut t, near: &[], deal: None };
    let done = soc.alone(YOU, &[Op::Use { who: YOU, item: Item::Draught }], &mut m);
    assert_eq!(done[0].note, Note::Done);
    assert!(t[YOU.index()].level() < tense(50).level());
    assert_eq!(soc.goods[YOU.index()].count(Item::Draught), 0);
    assert_eq!(Op::Use { who: YOU, item: Item::Draught }.spell(&N), "USE you draught");
}

#[test]
fn a_move_that_works_trains_the_speaker() {
    let mut soc = society(3);
    soc.minds.adjust(EDDA, YOU, 80, 60, 60);
    let mut t = calm(3);
    let before = soc.people[YOU.index()].sheet.practice;
    for k in 0..6u64 {
        let mut m = Moment { now: GameTime(NOW.0 + k * 100), seed: 2, mood: Tension::ZERO, place: PlaceId(0), tension: &mut t, near: &[], deal: None };
        let ex = soc.exchange(&mut Rules, &mut Talk::new(), mv(Act::Praise, Tone::Warm, None), &mut m).unwrap();
        assert!(ex.own.iter().all(|d| d.note != Note::Dropped));
    }
    assert_ne!(soc.people[YOU.index()].sheet.practice, before);
}

// ----- reports for the chronicle -----

