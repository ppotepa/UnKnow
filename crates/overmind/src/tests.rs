//! Golden tests: each names a consequence the owner asked for.

use crate::*;
use kernel::{GameTime, PersonId, PlaceId, Unit};
use talk::{read, Act, Move, Outcome, Talk, Tone, Weight};
use world::{Belief, Claim, DeedKind, Evidence, Feeling, Relation, Sheet, Skill, Temperament, Tension};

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
    Society::new((0..n).map(|_| persona(50)).collect())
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
    Claim::Did { who, what: DeedKind::Theft, to: Some(PersonId(3)), place: PlaceId(1), day: 0 }
}

fn saw(claim: Claim) -> Belief {
    Belief { claim, confidence: Unit::from_percent(95), evidence: Evidence::Witnessed, teller: None, via: None, hops: 0, acquired: NOW }
}

/// The situation of `me` facing `m` with a given outcome.
fn facing(soc: &Society, me: PersonId, m: Move, outcome: Outcome, tension: &mut [Tension]) -> Situation {
    let moment = Moment { now: NOW, seed: 7, mood: Tension::ZERO, place: PlaceId(0), tension, near: &[], deal: None };
    soc.situation(me, m, read(&m, false, 0), Weight { power: 0, resistance: 0 }, outcome, &moment)
}

/// Decides and applies for `me`; returns the operations as carried out.
fn run(soc: &mut Society, me: PersonId, m: Move, outcome: Outcome, tension: &mut [Tension]) -> Vec<Done> {
    let s = facing(soc, me, m, outcome, tension);
    let ops = Rules.decide(&s);
    let mut book = soc.book(tension);
    apply(&ops, &s, &mut book, NOW)
}

fn ops_of(done: &[Done]) -> Vec<Op> {
    done.iter().map(|d| d.op).collect()
}

fn name(p: PersonId) -> String {
    ["you", "edda", "tom", "ada", "bram"].get(p.index()).map_or("?".to_string(), |s| s.to_string())
}

#[test]
fn a_friend_and_a_stranger_get_different_operations() {
    let greet = mv(Act::Greet, Tone::Warm, None);
    let mut friendly = society(3);
    friendly.minds.adjust(EDDA, YOU, 60, 50, 40);
    let mut strange = society(3);
    strange.town.add(theft(YOU), 60);
    let a = ops_of(&run(&mut friendly, EDDA, greet, Outcome::Yields, &mut calm(3)));
    let b = ops_of(&run(&mut strange, EDDA, greet, Outcome::Yields, &mut calm(3)));
    assert_ne!(a, b);
    assert!(a.contains(&Op::Say { act: Act::Greet, tone: Tone::Warm, topic: None }), "{a:?}");
}

#[test]
fn a_lie_against_what_the_listener_saw_is_refuted() {
    let mut soc = society(4);
    soc.minds.learn(EDDA, saw(theft(TOM)));
    let lie = theft(PersonId(3));
    let done = run(&mut soc, EDDA, mv(Act::Tell, Tone::Plain, Some(lie)), Outcome::Yields, &mut calm(4));
    let ops = ops_of(&done);
    assert!(ops.iter().any(|o| matches!(o, Op::Say { act: Act::Deny, .. })), "{ops:?}");
    assert!(soc.minds.relation(EDDA, YOU).trust < 0);
    assert!(soc.minds.holds(EDDA, &lie).is_none());
    let lied = Claim::Did { who: YOU, what: DeedKind::Lie, to: Some(EDDA), place: PlaceId(1), day: 0 };
    assert_eq!(soc.minds.holds(EDDA, &lied).unwrap().evidence, Evidence::Own);
    // The speaker hears the truth back.
    assert!(soc.minds.holds(YOU, &theft(TOM)).is_some());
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
    soc.minds.learn(YOU, saw(claim));
    let near = [(PersonId(3), 0)];
    let mut t = calm(4);
    let mut m = Moment { now: NOW, seed: 1, mood: Tension::ZERO, place: PlaceId(0), tension: &mut t, near: &near, deal: None };
    let ex = soc.exchange(&mut Rules, &mut Talk::new(), mv(Act::Tell, Tone::Plain, Some(claim)), &mut m).unwrap();
    assert_eq!(ex.heard.len(), 1);
    assert!(soc.minds.holds(PersonId(3), &claim).is_some());

    let mut soc = society(4);
    let mut m = Moment { now: NOW, seed: 1, mood: Tension::ZERO, place: PlaceId(0), tension: &mut t, near: &near, deal: None };
    soc.exchange(&mut Rules, &mut Talk::new(), mv(Act::Praise, Tone::Warm, None), &mut m).unwrap();
    let fond = Claim::Feels { who: YOU, feeling: Feeling::Liking, toward: EDDA };
    assert_eq!(soc.minds.holds(PersonId(3), &fond).unwrap().evidence, Evidence::Witnessed);
}

#[test]
fn a_told_claim_strengthens_the_rumour() {
    let mut soc = society(4);
    let claim = theft(TOM);
    soc.minds.learn(YOU, saw(claim));
    let before = soc.town.strength(&claim);
    run(&mut soc, EDDA, mv(Act::Gossip, Tone::Plain, Some(claim)), Outcome::Yields, &mut calm(4));
    assert!(soc.town.strength(&claim) > before);
    assert!(soc.minds.holds(EDDA, &claim).is_some());
}

#[test]
fn a_stranger_is_met_with_the_towns_view() {
    let mut soc = society(4);
    soc.town.add(theft(YOU), 80);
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
        Op::Tell { from: EDDA, to: YOU, claim: theft(TOM) },
        Op::Believe { who: EDDA, claim: theft(TOM), by: 5 },
        Op::Remember { who: TOM, claim: theft(TOM) },
        Op::Relate { from: EDDA, to: PersonId(99), bond: Bond::Trust, by: 5 },
    ];
    ops.extend([Op::End; MAX_OPS]);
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
    assert_eq!(op.spell(&name), "REL edda you trust +6");
    let say = Op::Say { act: Act::TakeLeave, tone: Tone::Warm, topic: Some(theft(TOM)) };
    assert_eq!(say.spell(&name), "SAY take-leave warm did(tom theft ada p1 d0)");
    assert_eq!(Op::Tense { who: TOM, strand: Strand::Anxiety, by: -3 }.spell(&name), "TENSE tom anxiety -3");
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
        let question = Move { actor: PersonId(12), target: PersonId(asked), act: Act::Ask, tone: Tone::Plain, topic: Some(Claim::Feels { who: PersonId(asked), feeling: Feeling::Liking, toward: PersonId(0) }) };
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

use world::items::Item;

/// Edda keeps two coats; the buyer holds 50 coins.
fn shop() -> Society {
    let mut soc = society(3);
    soc.goods[EDDA.index()].add(Item::Coat, 2);
    soc.goods[YOU.index()].coins = 50;
    soc.trades[EDDA.index()] = "tailor".to_string();
    soc
}

/// The buyer offers `coins` for one coat; Edda decides with the given outcome.
fn buy(soc: &mut Society, coins: u32, outcome: Outcome) -> Vec<Done> {
    let deal = Deal { seller: EDDA, buyer: YOU, item: Item::Coat, count: 1, coins };
    let offer = mv(Act::Offer, Tone::Plain, None);
    let mut t = calm(3);
    let moment = Moment { now: NOW, seed: 7, mood: Tension::ZERO, place: PlaceId(0), tension: &mut t, near: &[], deal: Some(deal) };
    let s = soc.situation(EDDA, offer, read(&offer, false, 0), Weight { power: 0, resistance: 0 }, outcome, &moment);
    let ops = Rules.decide(&s);
    apply(&ops, &s, &mut soc.book(&mut t), NOW)
}

#[test]
fn a_purchase_moves_the_coins_and_the_item_the_same_way_twice() {
    let price = ask(Item::Coat, 1, 2, Relation::STRANGER, Tension::ZERO).unwrap();
    let run_once = || {
        let mut soc = shop();
        let done = buy(&mut soc, price, Outcome::Holds);
        (soc.hash(), ops_of(&done), soc.goods[YOU.index()], soc.goods[EDDA.index()])
    };
    let (hash, ops, mine, hers) = run_once();
    assert!(ops.contains(&Op::Give { from: EDDA, to: YOU, item: Item::Coat, n: 1 }), "{ops:?}");
    assert_eq!((mine.count(Item::Coat), mine.coins), (1, 50 - price));
    assert_eq!((hers.count(Item::Coat), hers.coins), (1, price));
    assert_eq!(run_once().0, hash);
}

#[test]
fn a_distrusted_buyer_is_refused() {
    let mut soc = shop();
    soc.minds.adjust(EDDA, YOU, 40, -30, -60);
    let ops = ops_of(&buy(&mut soc, 50, Outcome::Yields));
    assert!(ops.contains(&Op::Say { act: Act::Refuse, tone: Tone::Firm, topic: None }), "{ops:?}");
    assert_eq!(soc.goods[YOU.index()].coins, 50);
    assert_eq!(soc.goods[EDDA.index()].count(Item::Coat), 2);
}

#[test]
fn a_friend_gets_a_price_a_stranger_does_not() {
    let friend = Relation { familiarity: 60, liking: 50, trust: 40 };
    let theirs = ask(Item::Coat, 1, 2, friend, Tension::ZERO).unwrap();
    let mut strange = shop();
    buy(&mut strange, theirs, Outcome::Holds);
    assert_eq!(strange.goods[YOU.index()].count(Item::Coat), 0);
    let mut close = shop();
    close.minds.adjust(EDDA, YOU, 60, 50, 40);
    buy(&mut close, theirs, Outcome::Holds);
    assert_eq!(close.goods[YOU.index()].count(Item::Coat), 1);
    // A good contest moves even a stranger part of the way.
    let mut haggled = shop();
    buy(&mut haggled, theirs, Outcome::Yields);
    assert_eq!(haggled.goods[YOU.index()].count(Item::Coat), 1);
}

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
    assert_eq!(Op::Use { who: YOU, item: Item::Draught }.spell(&name), "USE you draught");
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

#[test]
fn the_past_lies_before_today() {
    let today = GameTime(60 * GameTime::DAY + 6 * GameTime::HOUR);
    let mut minds = know::Minds::new(12);
    let deeds = past(&roots(12), &mut minds, 3, today);
    assert!(!deeds.is_empty());
    assert!(deeds.iter().all(|d| d.day < 60 && d.day >= 15), "{deeds:?}");
}
