//! Golden tests: each names a consequence the owner asked for.

use know::claim::Claim;
use crate::*;
use kernel::{GameTime, PersonId, PlaceId, Unit};
use talk::{read, Act, Move, Outcome, Talk, Tone, Weight};
use know::claim::build::{asks_feeling, deed, feels, incident};
use know::Held;
use world::{Evidence, Feeling, Namer, Who, Relation, Sheet, Skill, Temperament, Tension, Stuff};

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
    let s = soc.situation(EDDA, offer.clone(), read(&offer, false, 0), Weight { power: 0, resistance: 0 }, outcome, &moment);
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

/// Runs a bargain through the public talk entry point.
fn exchange_deal(soc: &mut Society, deal: Deal) -> Exchange {
    let mut t = calm(soc.people.len());
    let mut moment = Moment { now: NOW, seed: 7, mood: Tension::ZERO, place: PlaceId(0), tension: &mut t, near: &[], deal: Some(deal) };
    soc.exchange(&mut Rules, &mut Talk::new(), mv(Act::Offer, Tone::Plain, None), &mut moment).unwrap()
}

#[test]
fn public_exchange_rejects_a_buyer_who_cannot_pay() {
    let mut soc = society(3);
    soc.goods[EDDA.index()].add(Item::Bread, 1);
    let before_seller = soc.goods[EDDA.index()];
    let deal = Deal { seller: EDDA, buyer: YOU, item: Item::Bread, count: 1, coins: 20 };
    let ex = exchange_deal(&mut soc, deal);
    assert_eq!(ex.reply().map(|r| r.0), Some(Act::Refuse));
    assert_eq!(soc.goods[EDDA.index()], before_seller);
    assert_eq!(soc.goods[YOU.index()], Holdings::default());
    assert!(ex.done.iter().filter(|d| matches!(d.op, Op::Give { .. } | Op::Pay { .. })).all(|d| d.note == Note::Dropped));
}

#[test]
fn public_exchange_rejects_missing_stock_without_transfer() {
    let mut soc = society(3);
    soc.goods[YOU.index()].coins = 50;
    let deal = Deal { seller: EDDA, buyer: YOU, item: Item::Bread, count: 1, coins: 20 };
    let ex = exchange_deal(&mut soc, deal);
    assert_eq!(ex.reply().map(|r| r.0), Some(Act::Refuse));
    assert_eq!(soc.goods[YOU.index()].coins, 50);
    assert_eq!(soc.goods[EDDA.index()].coins, 0);
    assert_eq!(soc.goods[YOU.index()].count(Item::Bread), 0);
    assert_eq!(soc.goods[EDDA.index()].count(Item::Bread), 0);
}

#[test]
fn public_exchange_rejects_an_invalid_or_full_destination() {
    let mut full = society(3);
    full.goods[EDDA.index()].add(Item::Bread, 1);
    full.goods[YOU.index()].coins = 50;
    full.goods[YOU.index()].counts[Item::Bread as usize] = u16::MAX;
    let before = full.goods.clone();
    let deal = Deal { seller: EDDA, buyer: YOU, item: Item::Bread, count: 1, coins: 20 };
    let ex = exchange_deal(&mut full, deal);
    assert_eq!(ex.reply().map(|r| r.0), Some(Act::Refuse));
    assert_eq!(full.goods, before);

    let mut invalid = society(3);
    invalid.goods[EDDA.index()].add(Item::Bread, 1);
    invalid.goods[YOU.index()].coins = 50;
    let before = invalid.goods.clone();
    let deal = Deal { seller: EDDA, buyer: PersonId(99), item: Item::Bread, count: 1, coins: 20 };
    let ex = exchange_deal(&mut invalid, deal);
    assert_eq!(ex.reply().map(|r| r.0), Some(Act::Refuse));
    assert_eq!(invalid.goods, before);
}

#[test]
fn public_exchange_moves_goods_and_money_once() {
    let mut soc = society(3);
    soc.goods[EDDA.index()].add(Item::Bread, 2);
    soc.goods[YOU.index()].coins = 50;
    let deal = Deal { seller: EDDA, buyer: YOU, item: Item::Bread, count: 1, coins: 20 };
    let ex = exchange_deal(&mut soc, deal);
    assert_eq!(ex.reply().map(|r| r.0), Some(Act::Accept));
    assert_eq!((soc.goods[EDDA.index()].count(Item::Bread), soc.goods[EDDA.index()].coins), (1, 20));
    assert_eq!((soc.goods[YOU.index()].count(Item::Bread), soc.goods[YOU.index()].coins), (1, 30));
}

#[test]
fn a_deal_cannot_be_interleaved_with_another_payment_or_duplicated() {
    let deal = Deal { seller: EDDA, buyer: YOU, item: Item::Bread, count: 1, coins: 20 };
    let run = |ops: &[Op]| {
        let mut soc = society(3);
        soc.goods[EDDA.index()].add(Item::Bread, 1);
        soc.goods[YOU.index()].coins = 50;
        let offer = Move { actor: EDDA, target: YOU, act: Act::Offer, tone: Tone::Plain, topic: None };
        let mut tension = calm(3);
        let mut s = facing(&soc, YOU, offer, Outcome::Yields, &mut tension);
        s.deal = Some(deal);
        let done = apply(ops, &s, &mut soc.book(&mut tension), NOW);
        (soc, done)
    };
    let transaction = Op::Give { from: EDDA, to: YOU, item: Item::Bread, n: 1 };
    let payment = Op::Pay { from: YOU, to: EDDA, n: 20 };
    let theft = Op::Pay { from: YOU, to: TOM, n: 50 };
    let accept = Op::Say { act: Act::Accept, tone: Tone::Plain, topic: None };

    let (soc, done) = run(&[transaction.clone(), theft, payment.clone(), accept.clone()]);
    assert_eq!(soc.goods[YOU.index()].coins, 50);
    assert_eq!(soc.goods[TOM.index()].coins, 0);
    assert_eq!(soc.goods[YOU.index()].count(Item::Bread), 0);
    assert_eq!(soc.goods[EDDA.index()].count(Item::Bread), 1);
    assert!(done.iter().filter(|d| matches!(d.op, Op::Give { .. } | Op::Pay { .. })).all(|d| d.note == Note::Dropped));
    assert!(done.iter().any(|d| d.op == Op::Say { act: Act::Refuse, tone: Tone::Plain, topic: None }));

    let (soc, done) = run(&[transaction.clone(), transaction, payment, accept]);
    assert_eq!(soc.goods[YOU.index()].coins, 50);
    assert_eq!(soc.goods[YOU.index()].count(Item::Bread), 0);
    assert_eq!(soc.goods[EDDA.index()].count(Item::Bread), 1);
    assert!(done.iter().filter(|d| matches!(d.op, Op::Give { .. } | Op::Pay { .. })).all(|d| d.note == Note::Dropped));
}

#[test]
fn ordinary_transfers_to_a_full_destination_leave_both_sides_unchanged() {
    let mut soc = society(3);
    soc.goods[YOU.index()].add(Item::Hide, 1);
    soc.goods[EDDA.index()].add(Item::Hide, u16::MAX);
    soc.goods[YOU.index()].coins = 1;
    soc.goods[EDDA.index()].coins = u32::MAX;
    let before = soc.goods.clone();
    let mut tension = calm(3);
    let mut moment = Moment { now: NOW, seed: 1, mood: Tension::ZERO, place: PlaceId(0), tension: &mut tension, near: &[], deal: None };
    let done = soc.alone(YOU, &[
        Op::Give { from: YOU, to: EDDA, item: Item::Hide, n: 1 },
        Op::Pay { from: YOU, to: EDDA, n: 1 },
    ], &mut moment);
    assert!(done.iter().all(|d| d.note == Note::Dropped));
    assert!(soc.goods == before);
}

#[test]
fn ordinary_gifts_still_apply_outside_a_deal() {
    let mut soc = society(3);
    soc.goods[YOU.index()].add(Item::Hide, 1);
    let mut tension = calm(3);
    let mut moment = Moment { now: NOW, seed: 1, mood: Tension::ZERO, place: PlaceId(0), tension: &mut tension, near: &[], deal: None };
    let done = soc.alone(YOU, &[Op::Give { from: YOU, to: EDDA, item: Item::Hide, n: 1 }], &mut moment);
    assert_eq!(done[0].note, Note::Done);
    assert_eq!(soc.goods[YOU.index()].count(Item::Hide), 0);
    assert_eq!(soc.goods[EDDA.index()].count(Item::Hide), 1);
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

#[test]
fn the_past_lies_before_today() {
    let today = GameTime(60 * GameTime::DAY + 6 * GameTime::HOUR);
    let mut minds = know::Minds::new(12);
    let deeds = past(&roots(12), &mut minds, 3, today);
    assert!(!deeds.is_empty());
    assert!(deeds.iter().all(|d| d.day() < 60 && d.day() >= 15), "{deeds:?}");
}

fn town(seed: u64) -> Society {
    let world = genesis::generate(&world::Params { seed, size: 44, people: 16, ..world::Params::default() });
    Society::from_world(&world, persona(50), GameTime(40 * GameTime::DAY + 12 * GameTime::HOUR))
}

fn tally(items: Vec<String>) -> Vec<(String, usize)> {
    let mut v: Vec<(String, usize)> = Vec::new();
    for t in items {
        match v.iter_mut().find(|(k, _)| *k == t) {
            Some(e) => e.1 += 1,
            None => v.push((t, 1)),
        }
    }
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    v
}

#[test]
fn the_top_standing_is_not_one_trade_and_the_office_is_not_the_top() {
    let (mut tops, mut apart) = (Vec::new(), 0);
    for seed in 1..=30 {
        let soc = town(seed);
        let top = soc.ranked()[0];
        tops.push(soc.trades[top.index()].clone());
        apart += (soc.office().unwrap() != top) as usize;
    }
    let counts = tally(tops);
    eprintln!("top trades {counts:?}, office not on top {apart} of 30");
    assert!(counts.len() >= 5, "{counts:?}");
    assert!(counts.iter().all(|(_, n)| *n * 10 <= 30 * 4), "{counts:?}");
    assert!(apart * 4 >= 30, "{apart}");
}

#[test]
fn the_same_seed_gives_the_same_ranking() {
    for seed in [1, 9, 22] {
        assert_eq!(town(seed).ranked(), town(seed).ranked());
        assert!(town(seed).ranked().iter().all(|&p| town(seed).standing_of(p) <= 100));
    }
    assert_ne!(town(1).ranked(), town(2).ranked());
}

#[test]
fn a_lie_found_out_lowers_the_liars_standing() {
    let mut soc = town(4);
    let liar = soc.ranked()[0];
    let seen = incident(1, PlaceId(0), 5);
    let lie = incident(2, PlaceId(0), 5);
    let before = soc.standing_of(liar);
    for i in 0..soc.people.len() as u32 {
        let p = PersonId(i);
        if p != liar {
            soc.minds.learn_held(p, saw(&seen));
            soc.minds.tell_held(liar, p, &lie, NOW);
        }
    }
    let after = soc.standing_of(liar);
    assert!(after < before, "{before} {after}");
}

/// Five people; everyone trusts `idol` (or nobody does).
fn trusted_by_all(idol: Option<PersonId>) -> Society {
    let mut soc = society(5);
    for i in 0..5u32 {
        for j in 0..5u32 {
            if i != j {
                let t = if Some(PersonId(j)) == idol { 60 } else { 0 };
                soc.minds.adjust(PersonId(i), PersonId(j), if j == 3 { 0 } else { 40 }, 0, t);
            }
        }
    }
    soc.minds.adjust(PersonId(4), PersonId(3), 0, 0, 20);
    soc
}

#[test]
fn a_vouch_raises_trust_in_the_stranger_by_the_vouchers_standing() {
    let said = deed("Give", PersonId(3), Who::Person(TOM), Stuff::Item(7), PlaceId(1), 0);
    let after = |idol| {
        let mut soc = trusted_by_all(idol);
        soc.minds.adjust(EDDA, YOU, 0, 0, 20);
        let m = mv(Act::Vouch, Tone::Plain, Some(said.clone()));
        run(&mut soc, EDDA, m, Outcome::Yields, &mut calm(5));
        soc.minds.relation(EDDA, PersonId(3)).trust
    };
    let (high, low) = (after(Some(YOU)), after(Some(TOM)));
    assert!(high > low && low > 0, "{high} {low}");
}

#[test]
fn a_high_standing_teller_is_believed_more() {
    let claim = theft(TOM);
    let believed = |idol| {
        let mut soc = trusted_by_all(idol);
        run(&mut soc, EDDA, mv(Act::Tell, Tone::Plain, Some(claim.clone())), Outcome::Yields, &mut calm(5));
        soc.minds.held(EDDA, &claim).unwrap().confidence
    };
    assert!(believed(Some(YOU)) > believed(Some(TOM)));
}

#[test]
fn a_high_standing_teller_is_repeated_more() {
    let claim = theft(TOM);
    let said = |idol| {
        let mut soc = trusted_by_all(idol);
        run(&mut soc, EDDA, mv(Act::Tell, Tone::Plain, Some(claim.clone())), Outcome::Yields, &mut calm(5));
        soc.town.strength_of(&claim)
    };
    assert!(said(Some(YOU)) > said(Some(TOM)));
}

#[test]
fn the_tension_of_the_high_weighs_more_in_the_towns_mood() {
    let soc = trusted_by_all(Some(YOU));
    let mut t = calm(5);
    t[0] = tense(80);
    let high = soc.mood(&t).level();
    t[0] = Tension::ZERO;
    t[3] = tense(80);
    assert!(high > soc.mood(&t).level());
}

#[test]
fn a_deed_the_town_comes_to_know_moves_trust() {
    let mut soc = trusted_by_all(None);
    run(&mut soc, EDDA, mv(Act::Tell, Tone::Plain, Some(theft(TOM))), Outcome::Yields, &mut calm(5));
    assert!(soc.minds.relation(EDDA, TOM).trust < 0);
}

#[test]
fn the_spelling_holds_what_rules_reads_and_nothing_else() {
    let soc = trusted_by_all(Some(YOU));
    let m = mv(Act::Tell, Tone::Plain, Some(theft(TOM)));
    let mut tension = calm(5);
    let s = facing(&soc, EDDA, m, Outcome::Yields, &mut tension);
    let line = s.spell(&N);
    assert!(!line.contains('\n') && line.starts_with("SIT edda "), "{line}");
    assert!(line.contains("standing(you):") && line.contains("move:tell") && line.contains("topic:steal(agent:tom patient:ada thing:4-coins place:at(p1) time:d0)"), "{line}");
    // Fields Rules does not read leave the readable policy fields alone.
    let mut same = s.clone();
    same.sheet = Sheet::new([9; 7], [Skill::Grit, Skill::Lore, Skill::Guile]);
    same.view = 33;
    same.weight = Weight { power: 5, resistance: 9 };
    same.toward.familiarity = 3;
    assert_eq!(same.spell(&N), line);
    // Each field it does read changes it.
    type Edit = Box<dyn Fn(&mut Situation)>;
    let edits: Vec<Edit> = vec![
        Box::new(|s| s.me = TOM),
        Box::new(|s| s.temperament.warmth = Unit::from_percent(5)),
        Box::new(|s| s.tension.suspicion = Unit::from_percent(77)),
        Box::new(|s| s.toward.trust = -9),
        Box::new(|s| s.met = !s.met),
        Box::new(|s| s.mv.act = Act::Ask),
        Box::new(|s| s.mv.topic = None),
        Box::new(|s| s.reading.honest = !s.reading.honest),
        Box::new(|s| s.outcome = Outcome::Hardens),
        Box::new(|s| s.about = None),
        Box::new(|s| s.bears.push(saw(&theft(YOU)).into())),
        Box::new(|s| s.mood = tense(70)),
        Box::new(|s| s.earshot.push(TOM)),
        Box::new(|s| s.overheard = !s.overheard),
        Box::new(|s| s.heard = None),
        Box::new(|s| s.place = PlaceId(9)),
        Box::new(|s| s.today += 1),
        Box::new(|s| s.deal = Some(Deal { seller: YOU, buyer: EDDA, item: world::items::Item::Bread, count: 1, coins: 2 })),
        Box::new(|s| s.stock = 7),
        Box::new(|s| s.wants = !s.wants),
        Box::new(|s| s.purse += 1),
        Box::new(|s| s.rank = 3),
    ];
    for (i, edit) in edits.iter().enumerate() {
        let mut t = s.clone();
        edit(&mut t);
        assert_ne!(t.spell(&N), line, "edit {i}");
    }
}

#[test]
fn versioned_policy_records_keep_tone_levers_ids_and_phase() {
    let soc = society(3);
    let plain_move = mv(Act::Ask, Tone::Plain, Some(theft(TOM)));
    let warm_move = mv(Act::Ask, Tone::Warm, Some(theft(TOM)));
    let plain = facing(&soc, EDDA, plain_move, Outcome::Yields, &mut calm(3));
    let warm = facing(&soc, EDDA, warm_move, Outcome::Yields, &mut calm(3));
    let plain_ops = Rules.decide(&plain);
    let warm_ops = Rules.decide(&warm);
    let p = record_phase(&plain, &N, &plain_ops, RecordPhase::Decide);
    let w = record_phase(&warm, &N, &warm_ops, RecordPhase::Decide);
    assert_ne!(p, w);
    assert!(p.contains("P2|phase=decide|me=1|actor=0|target=1"));
    assert!(p.contains("tone:plain levers:"));
    assert!(w.contains("tone:warm levers:"));
    let (decoded, phase, recorded_ops) = decode_record_phase(&p).unwrap();
    assert_eq!(decoded, plain);
    assert_eq!(phase, RecordPhase::Decide);
    assert_eq!(recorded_ops, plain_ops);
    assert_eq!(replay_record_phase(&p), Some(plain_ops));
    let (decoded_warm, _, _) = decode_record_phase(&w).unwrap();
    assert_eq!(decoded_warm, warm);
    assert_eq!(replay_record_phase(&w), Some(warm_ops));

    let mut speaker = plain.clone();
    speaker.me = speaker.mv.actor;
    let react_a_ops = Rules.react(&speaker, Some(Act::Tell));
    let react_b_ops = Rules.react(&speaker, Some(Act::Refuse));
    let react_a = record_phase(&speaker, &N, &react_a_ops, RecordPhase::React(Some(Act::Tell)));
    let react_b = record_phase(&speaker, &N, &react_b_ops, RecordPhase::React(Some(Act::Refuse)));
    assert_ne!(react_a, react_b);
    assert!(react_a.contains("P2|phase=react:"));
    assert_eq!(replay_record_phase(&react_a), Some(react_a_ops));
    assert_eq!(replay_record_phase(&react_b), Some(react_b_ops));
    assert!(decode_record_phase(&p.replace("P2|", "P3|" )).is_none());
    assert!(decode_record_phase(&format!("{p}{p}")).is_none());
    let raw = p.lines().find(|line| line.starts_with("P2|")).unwrap();
    let bad_warmth = raw.replace(&format!("|warmth={}|", plain.temperament.warmth.0), &format!("|warmth={}|", plain.temperament.warmth.0.wrapping_add(1)));
    assert!(decode_record_phase(&bad_warmth).is_none());
    assert!(decode_record_phase(&raw.replace("|ops=", "|unknown=0|ops=")).is_none());
    assert!(decode_record_phase(&raw.replace("|me=1|", "|me=01|")).is_none());
    assert!(decode_record_phase(&raw.replace(&format!("|rank={}|", plain.rank), "|rank=255|")).is_none());
    assert!(decode_record_phase(&raw.replace("|levers=", "|levers=99," )).is_none());
    assert!(decode_record_phase(&raw.replace("|sheet=5,5,5,5,5,5,5;", "|sheet=99,5,5,5,5,5,5;" )).is_none());
    let toward = plain.toward;
    assert!(decode_record_phase(&raw.replace(&format!("|toward={},{},{}|", toward.familiarity, toward.liking, toward.trust), "|toward=101,0,0|")).is_none());
    assert!(decode_record_phase(&raw.replace("|actor=0|target=1|", "|actor=1|target=1|")).is_none());
    assert!(decode_record_phase(&raw.replace("|ops=", "|ops=99")).is_none());
}

#[test]
fn every_operation_and_enum_tag_roundtrips_losslessly() {
    let soc = society(3);
    let move_ = mv(Act::Ask, Tone::Warm, Some(theft(TOM)));
    let s = facing(&soc, EDDA, move_, Outcome::Yields, &mut calm(3));
    let c = theft(TOM);
    let mut ops = vec![
        Op::say(Act::Vouch, Tone::Sly, Some(&c)),
        Op::tell(EDDA, YOU, &c.clone()),
        Op::believe(EDDA, &c.clone(), -30),
        Op::Relate { from: EDDA, to: YOU, bond: Bond::Trust, by: 20 },
        Op::Tense { who: EDDA, strand: Strand::Suspicion, by: -15 },
        Op::rumour(&c.clone(), 12),
        Op::remember(EDDA, &c.clone()),
        Op::End,
        Op::Give { from: EDDA, to: YOU, item: Item::Bread, n: 1 },
        Op::Pay { from: YOU, to: EDDA, n: 4 },
        Op::Use { who: EDDA, item: Item::Draught },
        Op::Practise { who: EDDA, skill: Skill::Charm },
        Op::Wound { who: EDDA, by: 40 },
        Op::Take { who: EDDA, item: Item::Meat, n: 4 },
        Op::Store { from: EDDA, item: Item::Hide, n: 2, at: PlaceId(0) },
    ];
    for bond in [Bond::Familiarity, Bond::Liking, Bond::Trust] {
        ops.push(Op::Relate { from: EDDA, to: YOU, bond, by: 1 });
    }
    for strand in [Strand::Anxiety, Strand::Irritability, Strand::Suspicion] {
        ops.push(Op::Tense { who: EDDA, strand, by: 1 });
    }
    for item in Item::ALL { ops.push(Op::Use { who: EDDA, item }); }
    for skill in Skill::ALL { ops.push(Op::Practise { who: EDDA, skill }); }
    let line = record_phase(&s, &N, &ops, RecordPhase::Decide);
    let (_, _, decoded) = decode_record_phase(&line).unwrap();
    assert_eq!(decoded, ops);

    for (i, act) in Act::ALL.into_iter().enumerate() { assert_eq!(act as usize, i); }
    for (i, item) in Item::ALL.into_iter().enumerate() { assert_eq!(item as usize, i); }
    for (i, skill) in Skill::ALL.into_iter().enumerate() { assert_eq!(skill as usize, i); }
    for (i, evidence) in [Evidence::Hearsay, Evidence::Told, Evidence::Witnessed, Evidence::Own].into_iter().enumerate() { assert_eq!(evidence as usize, i); }
    for (i, tone) in [Tone::Plain, Tone::Warm, Tone::Firm, Tone::Sly].into_iter().enumerate() { assert_eq!(tone as usize, i); }
    for (i, outcome) in [Outcome::Yields, Outcome::Partly, Outcome::Holds, Outcome::Hardens].into_iter().enumerate() { assert_eq!(outcome as usize, i); }
    for (i, bond) in [Bond::Familiarity, Bond::Liking, Bond::Trust].into_iter().enumerate() { assert_eq!(bond as usize, i); }
    for (i, strand) in [Strand::Anxiety, Strand::Irritability, Strand::Suspicion].into_iter().enumerate() { assert_eq!(strand as usize, i); }
    for act in Act::ALL {
        for tone in [Tone::Plain, Tone::Warm, Tone::Firm, Tone::Sly] {
            let mut input = s.clone();
            input.mv.act = act;
            input.mv.tone = tone;
            input.reading = read(&input.mv, false, 0);
            let encoded = record_phase(&input, &N, &[], RecordPhase::Decide);
            assert_eq!(decode_record_phase(&encoded).unwrap().0, input, "act={act:?} tone={tone:?}");
        }
    }
    for outcome in [Outcome::Yields, Outcome::Partly, Outcome::Holds, Outcome::Hardens] {
        let mut input = s.clone();
        input.outcome = outcome;
        let encoded = record_phase(&input, &N, &[], RecordPhase::Decide);
        assert_eq!(decode_record_phase(&encoded).unwrap().0, input);
    }
    for evidence in [Evidence::Hearsay, Evidence::Told, Evidence::Witnessed, Evidence::Own] {
        let mut input = s.clone();
        let mut belief = saw(&c);
        belief.evidence = evidence;
        input.bears.push(belief.into());
        let encoded = record_phase(&input, &N, &[], RecordPhase::Decide);
        assert_eq!(decode_record_phase(&encoded).unwrap().0, input);
    }
}

#[test]
fn a_record_is_the_situation_then_the_operations() {
    let soc = trusted_by_all(Some(YOU));
    let mut tension = calm(5);
    let s = facing(&soc, EDDA, mv(Act::Tell, Tone::Warm, Some(theft(TOM))), Outcome::Yields, &mut tension);
    let ops = Rules.decide(&s);
    let text = record(&s, &ops, &N);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines[0], s.spell(&N));
    assert_eq!(lines.len(), ops.len() + 1);
    assert!(lines[1..].iter().zip(&ops).all(|(l, o)| *l == format!("  {}", o.spell(&N))));
    eprintln!("{text}");
}

// ----- reports for the chronicle -----

fn alone_with(soc: &mut Society, who: PersonId, ops: &[Op]) -> Vec<Done> {
    let mut t = calm(3);
    let mut m = Moment { now: NOW, seed: 1, mood: Tension::ZERO, place: PlaceId(0), tension: &mut t, near: &[], deal: None };
    soc.alone(who, ops, &mut m)
}

fn moved(d: &Done) -> Option<(i32, i32)> {
    d.change.map(|c| (c.before, c.after))
}

#[test]
fn a_bond_a_strand_a_belief_and_a_rumour_report_before_and_after() {
    let mut soc = society(3);
    let claim = theft(TOM);
    soc.minds.learn_held(YOU, Held { confidence: Unit::from_percent(50), ..saw(&claim) });
    let done = alone_with(
        &mut soc,
        YOU,
        &[
            Op::Relate { from: YOU, to: EDDA, bond: Bond::Trust, by: 6 },
            Op::Relate { from: YOU, to: EDDA, bond: Bond::Trust, by: 90 },
            Op::Tense { who: YOU, strand: Strand::Anxiety, by: 10 },
            Op::believe(YOU, &claim, 20),
            Op::rumour(&claim, 5),
        ],
    );
    assert_eq!(moved(&done[0]), Some((0, 6)));
    assert_eq!((done[1].note, moved(&done[1])), (Note::Clamped, Some((6, 26))));
    assert_eq!(moved(&done[2]), Some((0, 10)));
    assert_eq!(moved(&done[3]), Some((50, 70)));
    assert_eq!(moved(&done[4]), Some((0, 5)));
}

#[test]
fn goods_coins_and_health_report_before_and_after() {
    let mut soc = shop();
    soc.health[YOU.index()] = 80;
    let done = alone_with(
        &mut soc,
        YOU,
        &[
            Op::Pay { from: YOU, to: EDDA, n: 8 },
            Op::Take { who: YOU, item: Item::Meat, n: 3 },
            Op::Store { from: YOU, item: Item::Meat, n: 2, at: PlaceId(0) },
            Op::Wound { who: YOU, by: 12 },
            Op::Give { from: YOU, to: EDDA, item: Item::Meat, n: 1 },
            Op::Pay { from: YOU, to: EDDA, n: 999 },
        ],
    );
    assert_eq!(moved(&done[0]), Some((50, 42)));
    assert_eq!(moved(&done[1]), Some((0, 3)));
    assert_eq!(moved(&done[2]), Some((3, 1)));
    assert_eq!(moved(&done[3]), Some((80, 68)));
    assert_eq!(moved(&done[4]), Some((1, 0)));
    assert_eq!((done[5].note, done[5].change), (Note::Dropped, None));
}

#[test]
fn a_telling_reports_what_it_changed() {
    let mut soc = society(3);
    let claim = theft(TOM);
    soc.minds.learn_held(YOU, saw(&claim));
    let done = alone_with(&mut soc, YOU, &[Op::tell(YOU, EDDA, &claim), Op::tell(YOU, EDDA, &claim)]);
    let first = done[0].told.clone().expect("a telling reports");
    assert_eq!((first.heard, first.new_belief), (know::Heard::New, true));
    assert_eq!(done[1].told.clone().map(|t| (t.heard, t.new_belief)), Some((know::Heard::Known, false)));
}

#[test]
fn an_exchange_reports_the_move_and_who_overheard() {
    let mut soc = society(4);
    let claim = theft(TOM);
    soc.minds.learn_held(YOU, saw(&claim));
    let near = [(PersonId(3), 0)];
    let mut t = calm(4);
    let mut m = Moment { now: NOW, seed: 1, mood: Tension::ZERO, place: PlaceId(0), tension: &mut t, near: &near, deal: None };
    let said = mv(Act::Tell, Tone::Plain, Some(claim));
    let ex = soc.exchange(&mut Rules, &mut Talk::new(), said.clone(), &mut m).unwrap();
    assert_eq!(ex.mv, said);
    assert_eq!(ex.earshot, vec![PersonId(3)]);
    assert_eq!(ex.heard.iter().map(|(p, _)| *p).collect::<Vec<_>>(), ex.earshot);
    assert_eq!(ex.log.len(), 1 + ex.heard.len() + 1);
    assert!(ex.done.iter().any(|d| d.change.is_some() || d.told.is_some()));
}

#[test]
fn an_overhearer_at_the_edge_of_earshot_takes_away_less() {
    let claim = theft(TOM);
    let (mut heard, mut less) = (0, 0);
    for seed in 0..60 {
        let mut soc = society(6);
        for p in [4, 5] {
            soc.people[p].sheet.attributes[world::Attribute::Senses as usize] = 3;
        }
        soc.minds.learn_held(YOU, saw(&claim));
        let near = [(PersonId(4), 1), (PersonId(5), 4)];
        let mut t = calm(6);
        let mut m = Moment { now: NOW, seed, mood: Tension::ZERO, place: PlaceId(0), tension: &mut t, near: &near, deal: None };
        let ex = soc.exchange(&mut Rules, &mut Talk::new(), mv(Act::Tell, Tone::Plain, Some(claim.clone())), &mut m).unwrap();
        assert_eq!(soc.minds.held(PersonId(4), &claim).map(|b| b.claim.clone()), Some(claim.clone()), "near and clear: the whole of it");
        if ex.earshot.contains(&PersonId(5)) {
            heard += 1;
            let took: Claim = soc.minds.held_of(PersonId(5)).iter().map(|b| b.claim.clone()).find(|c| claim.covers(c)).expect("something taken away");
            if took != claim {
                less += 1;
            }
        }
    }
    assert!(heard > 3 && less > 0 && less < heard + 1, "{heard} {less}");
}
