use super::*;
use kernel::rng::{draw_unit, stream};

fn temper(n: u8, w: u8) -> Temperament {
    let p = Unit::from_percent;
    Temperament { openness: p(50), discipline: p(50), sociability: p(50), warmth: p(w), neuroticism: p(n) }
}

fn ev(social: Social, cong: i32, agency: Agency) -> Appraisal {
    Appraisal {
        congruence: q(cong),
        surprise: q(30),
        control: Fx::ZERO,
        novelty: Fx::ZERO,
        certainty: q(80),
        agency,
        social,
        intensity: Unit::ONE,
        at: 0,
    }
}

const BOB: Agency = Agency::Other(PersonId(2));

fn friend() -> Relation {
    Relation {
        familiarity: Unit::from_percent(80),
        trust: q(80),
        liking: q(70),
        respect: q(50),
        resentment: Unit::ZERO,
        obligation: Fx::ZERO,
        reliability: q(60),
        ..Relation::stranger()
    }
}

fn resented() -> Relation {
    Relation { familiarity: Unit::from_percent(80), trust: q(-20), liking: q(-30), resentment: Unit::from_percent(80), ..Relation::stranger() }
}

#[test]
fn tension_round_trips() {
    for i in 0..1000u64 {
        let t = Tension {
            anxiety: draw_unit(7, stream::AFFECT, i, 0, 0),
            irritability: draw_unit(7, stream::AFFECT, i, 1, 0),
            suspicion: draw_unit(7, stream::AFFECT, i, 2, 0),
        };
        assert_eq!(Affect::from_tension(t).tension(), t);
    }
}

#[test]
fn broken_promise_and_gift() {
    let tp = temper(50, 50);
    let (d, r) = appraise(&ev(Social::BrokenPromise, -60, BOB), Some(&Relation::stranger()), &tp);
    assert!(d.channels[ix(Sadness)] > Fx::ZERO && d.channels[ix(Frustration)] > Fx::ZERO);
    let r = r.unwrap();
    assert!(r.trust < Fx::ZERO && r.reliability < Fx::ZERO);

    let mut rel = Relation::stranger();
    let (d, r) = appraise(&ev(Social::Gift, 60, BOB), Some(&rel), &tp);
    assert!(d.channels[ix(Gratitude)] > Fx::ZERO);
    rel.apply(&r.unwrap());
    assert!(rel.liking > Fx::ZERO && rel.liking < q(30), "one gift buys a little liking only");
}

#[test]
fn relation_and_temperament_change_the_delta() {
    let tp = temper(50, 50);
    let e = ev(Social::Insult, -60, BOB);
    let (a, ra) = appraise(&e, Some(&friend()), &tp);
    let (b, rb) = appraise(&e, Some(&resented()), &tp);
    assert!(b.channels[ix(Anger)] > a.channels[ix(Anger)]);
    assert!(a.channels[ix(Sadness)] > b.channels[ix(Sadness)]);
    assert_ne!(ra, rb);
    let (calm, _) = appraise(&e, Some(&friend()), &temper(10, 50));
    let (jumpy, _) = appraise(&e, Some(&friend()), &temper(90, 50));
    assert!(jumpy.channels[ix(Anger)] > calm.channels[ix(Anger)]);
    let g = ev(Social::Gift, 60, BOB);
    let (cold, rc) = appraise(&g, Some(&friend()), &temper(50, 10));
    let (warm, rw) = appraise(&g, Some(&friend()), &temper(50, 90));
    assert!(warm.channels[ix(Gratitude)] > cold.channels[ix(Gratitude)]);
    assert!(rw.unwrap().liking > rc.unwrap().liking);
}

#[test]
fn mixed_feelings() {
    let tp = temper(50, 50);
    let mut rel = friend();
    let mut af = Affect::from_tension(Tension::ZERO);
    let (d, r) = appraise(&ev(Social::Insult, -80, BOB), Some(&rel), &tp);
    af.apply(&d);
    rel.apply(&r.unwrap());
    assert!(rel.liking > Fx::ZERO, "still liked");
    assert!(af.ch(Anger) >= 40, "anger {}", af.ch(Anger));
}

#[test]
fn recovery_is_monotone_and_complete() {
    let tp = temper(60, 40);
    let base = baseline(&tp);
    let mut af = Affect::from_tension(Tension::ZERO);
    for i in 0..CHANNELS {
        af.channels[i] = if i % 2 == 0 { Unit::ONE } else { Unit::ZERO };
    }
    af.valence = q(-90);
    let mut prev = af;
    for _ in 0..3000 {
        af.recover(60, &tp);
        #[allow(clippy::needless_range_loop)]
        for i in 0..CHANNELS {
            let (p, c, b) = (prev.channels[i].0 as i32, af.channels[i].0 as i32, base[i].0 as i32);
            assert!((c - b).abs() <= (p - b).abs(), "channel {i}");
            assert!((c - b) as i64 * (p - b) as i64 >= 0, "overshoot {i}");
        }
        assert!((af.valence - mood_baseline(&tp).0).abs() <= (prev.valence - mood_baseline(&tp).0).abs());
        prev = af;
    }
    let mut once = Affect::from_tension(Tension::ZERO);
    once.channels = [Unit::ONE; CHANNELS];
    once.recover(1_000_000, &tp);
    assert_eq!(once.channels, base);
    assert_eq!(af.channels, base);
    assert_eq!(once.valence, mood_baseline(&tp).0);
}

#[test]
fn gates_move_in_the_documented_direction() {
    let calm = Affect::from_tension(Tension::ZERO);
    assert_eq!(calm.expression(), Expression::Calm);
    let set = |c: Channel, p: u8| {
        let mut a = calm;
        a.channels[ix(c)] = Unit::from_percent(p);
        a
    };
    let angry = set(Anger, 80);
    assert_eq!(angry.expression(), Expression::Angry);
    assert_eq!(set(Fear, 80).expression(), Expression::Afraid);
    assert_eq!(set(Sadness, 80).expression(), Expression::Sad);
    assert_eq!(set(Joy, 80).expression(), Expression::Glad);
    assert_eq!(set(Shame, 80).expression(), Expression::Ashamed);
    assert_eq!(set(Interest, 80).expression(), Expression::Curious);
    assert_eq!(set(Anxiety, 80).expression(), Expression::Tense);
    assert!(angry.willing_to_talk() < calm.willing_to_talk());
    assert!(angry.interrupt_threshold() < calm.interrupt_threshold());
    assert!(set(Frustration, 80).patience() < calm.patience());
    let glad = set(Joy, 80);
    assert!(glad.willing_to_talk() > calm.willing_to_talk());
    let mut bored = calm;
    bored.channels[ix(Boredom)] = Unit::ONE;
    assert!(bored.patience() < calm.patience());
    for a in [calm, angry, glad, bored] {
        assert!(a.willing_to_talk() <= 100 && a.interrupt_threshold() <= 100 && a.patience() <= 100);
    }
}

#[test]
fn controlled_change_recovers() {
    let tp = temper(50, 50);
    let mut af = Affect::from_tension(Tension::ZERO);
    af.recover(100_000, &tp);
    let rest = af;
    let (d, _) = appraise(&ev(Social::Insult, -80, BOB), None, &tp);
    af.apply(&d);
    assert!(af.willing_to_talk() < rest.willing_to_talk());
    af.recover(100_000, &tp);
    assert_eq!(af, rest);
}

#[test]
fn encode_decode_and_digest() {
    let tp = temper(50, 50);
    let mut af = Affect::from_tension(Tension {
        anxiety: Unit(1234),
        irritability: Unit(40000),
        suspicion: Unit(7),
    });
    let (d, _) = appraise(&ev(Social::Threat, -70, BOB), None, &tp);
    af.apply(&d);
    let mut buf = Vec::new();
    af.encode(&mut buf);
    buf.push(99);
    let (back, n) = Affect::decode(&buf).unwrap();
    assert_eq!((back, n), (af, buf.len() - 1));
    assert!(Affect::decode(&buf[..10]).is_none());
    let (mut h1, mut h2) = (Hash64::new(), Hash64::new());
    af.digest(&mut h1);
    back.digest(&mut h2);
    assert_eq!(h1.finish(), h2.finish());
    let mut other = af;
    other.channels[0] = Unit(other.channels[0].0 ^ 1);
    let mut h3 = Hash64::new();
    other.digest(&mut h3);
    assert_ne!(h1.finish(), h3.finish());
    // Same inputs, same outputs.
    let e = ev(Social::Lie, -50, BOB);
    assert_eq!(appraise(&e, Some(&friend()), &tp), appraise(&e, Some(&friend()), &tp));
    let mut r = Relation::stranger();
    let mut h4 = Hash64::new();
    r.digest(&mut h4);
    r.apply(&appraise(&e, Some(&friend()), &tp).1.unwrap());
    let mut h5 = Hash64::new();
    r.digest(&mut h5);
    assert_ne!(h4.finish(), h5.finish());
}

// ---- the running town (packet E1) ----

use crate::{apply, Moment, Op, Persona, Society};
use kernel::{GameTime, PlaceId};
use talk::{read, Act, Move, Outcome, Tone, Weight};
use world::items::Item;
use world::{Sheet, Skill};

fn society(n: usize) -> Society {
    let p = Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: temper(50, 50) };
    let mut s = Society::new(vec![p; n]);
    s.enable_affect();
    s
}

const A: PersonId = PersonId(0);
const B: PersonId = PersonId(1);
const C: PersonId = PersonId(2);

#[test]
fn assemble_and_split_lose_nothing_and_store_nothing_twice() {
    let tp = temper(40, 60);
    let mut f = Feelings::rest(&tp);
    f.set(Fear, Unit(777));
    f.set(Anger, Unit(4242));
    f.set(Anxiety, Unit(9)); // held by sim tension: ignored here
    let t = Tension { anxiety: Unit(100), irritability: Unit(200), suspicion: Unit(300) };
    let a = Affect::assemble(t, &f);
    assert_eq!(a.feelings(), f);
    assert_eq!(a.tension_axes(), t);
    assert_eq!(a.channels[ix(Frustration)], t.irritability);
    assert_eq!(a.channels[ix(Anger)], Unit(4242));
    assert_eq!(f.get(Anxiety), Unit::ZERO);
    // The old tension is a view: the larger of Frustration and Anger.
    assert_eq!(a.tension().irritability, Unit(4242));
    assert_eq!(Affect::assemble(t, &Feelings::rest(&tp)).tension().anxiety, t.anxiety);
}

#[test]
fn store_round_trips_and_digests() {
    let mut soc = society(3);
    let t = soc.feel_social(B, Social::BrokenPromise, Some(A), Unit::from_percent(60), Tension::ZERO);
    assert!(t.irritability > Unit::ZERO);
    let store = soc.affect.clone().unwrap();
    let mut buf = Vec::new();
    store.encode(&mut buf);
    assert_eq!(AffectStore::decode(&buf), Some(store.clone()));
    assert!(AffectStore::decode(&buf[..buf.len() - 1]).is_none());
    let (mut h1, mut h2) = (Hash64::new(), Hash64::new());
    store.hash_into(&mut h1);
    AffectStore::decode(&buf).unwrap().hash_into(&mut h2);
    assert_eq!(h1.finish(), h2.finish());
    let off = Society::new(vec![soc.people[0]; 3]);
    assert_ne!(off.hash(), soc.hash(), "the digest holds the affect state only when it is on");
    let mut off2 = Society::new(vec![soc.people[0]; 3]);
    assert_eq!(off.hash(), off2.hash());
    off2.enable_affect();
    assert_ne!(off.hash(), off2.hash());
}

#[test]
fn the_new_relation_parts_are_stored_and_saved() {
    let mut soc = society(3);
    soc.affect.as_mut().unwrap().set_clock(GameTime(600 * 60));
    let mut t = Tension::ZERO;
    t = soc.feel_social(B, Social::Attack, Some(A), Unit::from_percent(80), t);
    soc.feel_social(B, Social::Insult, Some(A), Unit::from_percent(60), t);
    soc.feel_social(C, Social::Provision, Some(A), Unit::from_percent(60), Tension::ZERO);
    let v = soc.relation_view(B, A).unwrap();
    assert!(v.fear > Unit::ZERO && v.hostility > Unit::ZERO, "fear {} hostility {}", v.fear.0, v.hostility.0);
    assert_eq!((v.shared, v.last_met), (2, 600), "two events, dated at the game minute");
    assert!(soc.relation_view(C, A).unwrap().dependency > Unit::ZERO);
    assert_eq!(soc.relation_view(A, B).unwrap().shared, 0, "the other way is untouched");
    assert!(soc.stirred(B), "a fearful person is stirred, so the hour's recovery reaches the relation");
    // A save and a load keep every part, the clock and the digest.
    let store = soc.affect.clone().unwrap();
    let mut buf = Vec::new();
    store.encode(&mut buf);
    let back = AffectStore::decode(&buf).unwrap();
    assert_eq!(back, store);
    assert_eq!(back.view(&soc.minds, B, A), v);
    let (mut h1, mut h2) = (Hash64::new(), Hash64::new());
    store.hash_into(&mut h1);
    back.hash_into(&mut h2);
    assert_eq!(h1.finish(), h2.finish());
    // An older save (version 1: no marker, 22-byte records) loads with the new parts at rest.
    let mut old = Vec::new();
    old.extend_from_slice(&(store.feelings.len() as u32).to_le_bytes());
    for f in &store.feelings {
        f.encode(&mut old);
    }
    old.extend_from_slice(&1u32.to_le_bytes());
    for k in [B.0, A.0] {
        old.extend_from_slice(&k.to_le_bytes());
    }
    let x = store.extra(B, A);
    old.extend_from_slice(&x.respect.0.to_le_bytes());
    old.extend_from_slice(&x.resentment.0.to_le_bytes());
    old.extend_from_slice(&x.obligation.0.to_le_bytes());
    old.extend_from_slice(&x.reliability.0.to_le_bytes());
    let loaded = AffectStore::decode(&old).unwrap();
    let lv = loaded.view(&soc.minds, B, A);
    assert_eq!((lv.fear, lv.hostility, lv.dependency, lv.shared, lv.last_met), (Unit::ZERO, Unit::ZERO, Unit::ZERO, 0, 0));
    assert_eq!(lv.resentment, v.resentment);
    // Fear fades within hours, hostility lingers, the meeting and the count stay.
    soc.recover_feelings(B, 24 * 60);
    let after = soc.relation_view(B, A).unwrap();
    assert!(after.fear.0 < v.fear.0 / 20 && after.hostility.0 > v.hostility.0 / 2);
    assert_eq!((after.shared, after.last_met), (2, 600));
}

#[test]
fn broken_promise_hurts_the_one_it_is_done_to_only() {
    let mut soc = society(3);
    let rest = soc.affect.as_ref().unwrap().feelings.clone();
    let before = soc.relation_view(B, A).unwrap();
    let t = soc.feel_social(B, Social::BrokenPromise, Some(A), Unit::from_percent(60), Tension::ZERO);
    let after = soc.relation_view(B, A).unwrap();
    assert!(after.trust < before.trust && after.reliability < before.reliability && after.resentment > before.resentment);
    assert!(soc.minds.relation(B, A).trust < 0, "the town's relation is the one that moved");
    assert_eq!(soc.affect.as_ref().unwrap().extra(B, A).reliability, after.reliability);
    assert!(soc.affect_of(B, t).unwrap().percent(Sadness) > 0 && t.irritability > Unit::ZERO);
    assert_eq!(soc.affect.as_ref().unwrap().feelings[A.index()], rest[A.index()], "the breaker is untouched");
    assert_eq!(soc.affect.as_ref().unwrap().feelings[C.index()], rest[C.index()]);
    assert_eq!(soc.relation_view(A, B).unwrap(), affect_stranger(&soc, A, B));
}

fn affect_stranger(soc: &Society, a: PersonId, b: PersonId) -> Relation {
    assemble_relation(soc.minds.relation(a, b), &soc.affect.as_ref().unwrap().extra(a, b))
}

#[test]
fn a_gift_in_apply_warms_the_receiver_and_those_in_earshot_a_little() {
    let mut soc = society(3);
    soc.goods[A.index()].add(Item::Bread, 2);
    let mv = Move { actor: A, target: B, act: Act::Give, tone: Tone::Warm, topic: None };
    let mut tension = vec![Tension::ZERO; 3];
    let moment = Moment { now: GameTime(1000), seed: 3, mood: Tension::ZERO, place: PlaceId(0), tension: &mut tension, near: &[], deal: None };
    let mut s = soc.situation(A, mv.clone(), read(&mv, false, 1), Weight { power: 0, resistance: 0 }, Outcome::Yields, &moment);
    s.earshot = vec![C];
    let rest = soc.affect.as_ref().unwrap().feelings.clone();
    let ops = [Op::Give { from: A, to: B, item: Item::Bread, n: 1 }];
    let done = apply(&ops, &s, &mut soc.book(&mut tension), GameTime(1000));
    assert!(done[0].changed());
    let f = &soc.affect.as_ref().unwrap().feelings;
    let g = |i: usize| f[i].get(Gratitude).0;
    assert!(g(B.index()) > rest[B.index()].get(Gratitude).0 + 1000, "the receiver is grateful");
    assert_eq!(g(A.index()), rest[A.index()].get(Gratitude).0, "the giver feels nothing new");
    assert!(f[C.index()].get(Pride) > rest[C.index()].get(Pride), "a witness admires");
    assert!(g(C.index()) > rest[C.index()].get(Gratitude).0 && g(C.index()) < g(B.index()), "a witness feels less than the receiver");
    assert!(soc.relation_view(B, A).unwrap().obligation > Fx::ZERO);
    assert!(soc.minds.relation(B, A).liking > 0);
}

#[test]
fn insult_and_wound_in_a_talk_are_felt_and_off_changes_nothing() {
    for on in [false, true] {
        let mut soc = society(3);
        if !on {
            soc.affect = None;
        }
        let mv = Move { actor: A, target: B, act: Act::Insult, tone: Tone::Firm, topic: None };
        let mut tension = vec![Tension::ZERO; 3];
        let before = tension.clone();
        let m = Moment { now: GameTime(1000), seed: 3, mood: Tension::ZERO, place: PlaceId(0), tension: &mut tension, near: &[], deal: None };
        let reading = read(&mv, false, 0);
        soc.feel_move_for_test(&mv, &reading, m);
        if on {
            assert!(tension[B.index()].irritability > Unit::ZERO && soc.affect.as_ref().unwrap().feelings[B.index()].get(Anger) > Unit::ZERO);
        } else {
            assert_eq!(tension, before);
        }
    }
}

#[test]
fn recovery_returns_every_channel_toward_rest_over_a_day() {
    let tp = temper(50, 50);
    let mut f = Feelings::rest(&tp);
    for c in OWN {
        f.set(c, Unit::ONE);
    }
    f.valence = q(-90);
    let rest = Feelings::rest(&tp);
    let mut prev = f;
    for _ in 0..24 {
        f.recover(60, &tp);
        for k in 0..FEELINGS {
            assert!((f.channels[k].0 as i32 - rest.channels[k].0 as i32).abs() <= (prev.channels[k].0 as i32 - rest.channels[k].0 as i32).abs());
        }
        prev = f;
    }
    assert!(f.get(Fear).0 < 100, "fear is gone in a day: {}", f.get(Fear).0);
    assert!(f.get(Joy).0 < Unit::ONE.0 / 2, "joy is back near rest: {}", f.get(Joy).0);
    assert!(f.valence > q(-90));
    let mut soc = society(2);
    soc.set_feelings(A, f);
    assert!(soc.stirred(A) && !soc.stirred(B));
    soc.recover_feelings(A, 1_000_000);
    assert!(!soc.stirred(A));
}

#[test]
fn the_gates_read_assembled_state() {
    let mut soc = society(2);
    let calm = soc.willing_to_talk(A, Tension::ZERO).unwrap();
    let mut f = Feelings::rest(&soc.people[0].temperament);
    f.set(Fear, Unit::ONE);
    f.set(Sadness, Unit::ONE);
    f.valence = -Fx::ONE;
    soc.set_feelings(A, f);
    assert!(soc.willing_to_talk(A, Tension::ZERO).unwrap() + 20 < calm);
    assert!(soc.willing_to_talk(B, Tension::ZERO).unwrap() == calm);
    soc.affect = None;
    assert_eq!(soc.willing_to_talk(A, Tension::ZERO), None);
}
