//! The frame's rule of contradiction run on the message (packet 3S1b): `contradicts_as_frame`
//! against `Frame::contradicts`, and `round_trips` against the two corners of loss 3.

use super::frame_conv::{from_frame, to_frame};
use super::frame_rules::{contradicts_as_frame, round_trips};
use crate::{Frame, Mode, Ref, Role as FRole, Thing as FThing, Verb, When, Where};
use kernel::{PersonId, PlaceId};

fn base(v: Verb) -> Frame {
    let mut f = Frame::new(v);
    if v.takes(FRole::Agent) {
        f = f.agent(Ref::Beast(0));
    }
    if v.takes(FRole::Patient) {
        f = f.patient(Ref::Person(PersonId(12)));
    }
    if v.takes(FRole::Thing) {
        f = f.thing(FThing::Coins(5));
    }
    if v.takes(FRole::Place) {
        f = f.at(Where::At(PlaceId(4)));
    }
    if v.takes(FRole::Time) {
        f = f.on(When::Day(61));
    }
    f
}

const REFS: [Ref; 12] = [
    Ref::Unknown,
    Ref::Unspecified,
    Ref::Someone,
    Ref::SomeBeast,
    Ref::Kind(0),
    Ref::Kind(15),
    Ref::Kind(200),
    Ref::Person(PersonId(0)),
    Ref::Person(PersonId(12)),
    Ref::Beast(0),
    Ref::Beast(3),
    Ref::Town,
];
const PLACES: [Where; 7] =
    [Where::Unknown, Where::Wild(7), Where::Outside, Where::InTown, Where::Near(PlaceId(4)), Where::At(PlaceId(4)), Where::At(PlaceId(5))];
const TIMES: [When; 7] = [When::Unknown, When::LongAgo, When::Lately, When::About(60), When::About(61), When::Day(61), When::Day(62)];
const THINGS: [FThing; 6] = [FThing::None, FThing::Item(1), FThing::Item(30), FThing::Coins(5), FThing::Coins(6), FThing::Feeling(3)];

fn modes() -> [Mode; 6] {
    [Mode::Fact, Mode::Not, Mode::Maybe, Mode::Wants(Ref::Person(PersonId(3))), Mode::Asks(FRole::Agent), Mode::AsksIf]
}

/// Every verb's frames: one role at a time over a full and an empty frame, in every mode, and
/// the pairs of agent and patient (the kill rule needs both).
fn frames(v: Verb) -> Vec<Frame> {
    let mut out = Vec::new();
    for start in [base(v), Frame::new(v)] {
        for r in REFS {
            if v.takes(FRole::Agent) {
                out.push(start.agent(r));
                if v.takes(FRole::Patient) {
                    for q in REFS {
                        out.push(start.agent(r).patient(q));
                    }
                }
            }
            if v.takes(FRole::Patient) {
                out.push(start.patient(r));
            }
        }
        for w in PLACES {
            out.push(start.at(w));
        }
        for t in TIMES {
            out.push(start.on(t));
        }
        for t in THINGS {
            out.push(start.thing(t));
        }
    }
    let mut more = Vec::new();
    for f in &out {
        for m in modes() {
            more.push(f.mode(m));
        }
        for role in FRole::ALL {
            more.push(f.mode(Mode::Asks(role)));
        }
    }
    out.extend(more);
    out.retain(|f| f.valid());
    out.sort();
    out.dedup();
    out
}

#[test]
fn contradicts_as_frame_is_the_frames_rule_on_the_message() {
    let (mut pairs, mut yes) = (0usize, 0usize);
    for v in Verb::ALL {
        let all = frames(v);
        let msgs: Vec<_> = all.iter().map(from_frame).collect();
        // The frames that assert meet every frame; the others meet the asserting ones.
        let asserting: Vec<usize> = (0..all.len()).filter(|&i| all[i].asserts()).collect();
        for i in 0..all.len() {
            let targets: Vec<usize> = if all[i].asserts() { (0..all.len()).collect() } else { asserting.clone() };
            for j in targets {
                let want = all[i].contradicts(&all[j]);
                let got = contradicts_as_frame(&msgs[i], &msgs[j]);
                pairs += 1;
                assert_eq!(got, want, "{v:?}: {:?} against {:?}\n  {}\n  {}", all[i], all[j], msgs[i].spell(), msgs[j].spell());
                if want {
                    yes += 1;
                }
            }
        }
    }
    println!("contradicts_as_frame compared {pairs} pairs, {yes} contradict");
    assert!(yes > 1000);
}

fn pair(a: &Frame, b: &Frame) -> (bool, bool) {
    (a.contradicts(b), contradicts_as_frame(&from_frame(a), &from_frame(b)))
}

#[test]
fn the_named_cases() {
    let p = |n| Ref::Person(PersonId(n));
    let at = |n| Where::At(PlaceId(n));
    // Two exact places for one Dwell on one day: the broader rule of the message would say so, the frame does not.
    let a = Frame::new(Verb::Dwell).agent(p(1)).at(at(1)).on(When::Day(5));
    let b = Frame::new(Verb::Dwell).agent(p(1)).at(at(2)).on(When::Day(5));
    assert_eq!(pair(&a, &b), (false, false));
    let c = b.on(When::Day(6));
    assert_eq!(pair(&a, &c), (false, false));
    // Two killers of one victim; one killer twice; two victims.
    let k = |agent, victim| Frame::new(Verb::Kill).agent(agent).patient(victim);
    assert_eq!(pair(&k(p(1), p(9)), &k(p(2), p(9))), (true, true));
    assert_eq!(pair(&k(p(1), p(9)), &k(p(1), p(9))), (false, false));
    assert_eq!(pair(&k(p(1), p(9)), &k(p(2), p(8))), (false, false));
    assert_eq!(pair(&k(Ref::Beast(0), p(9)), &k(p(2), p(9))), (true, true));
    assert_eq!(pair(&k(Ref::Someone, p(9)), &k(p(2), p(9))), (false, false));
    // A fact against a denial that covers it, and one that does not.
    let fact = Frame::new(Verb::Attack).agent(Ref::Beast(0)).patient(p(12)).at(at(4));
    let broad = Frame::new(Verb::Attack).agent(Ref::SomeBeast).patient(p(12)).mode(Mode::Not);
    let narrow = fact.at(at(7)).mode(Mode::Not);
    let other = Frame::new(Verb::Attack).agent(Ref::Beast(1)).patient(p(12)).mode(Mode::Not);
    assert_eq!(pair(&fact, &broad), (true, true));
    assert_eq!(pair(&broad, &fact), (true, true));
    assert_eq!(pair(&fact, &narrow), (false, false));
    assert_eq!(pair(&fact, &other), (false, false));
    // Each mode against a fact it would otherwise deny.
    for m in [Mode::Maybe, Mode::Wants(p(3)), Mode::Asks(FRole::Place), Mode::AsksIf] {
        let weak = broad.mode(m);
        assert_eq!(pair(&fact, &weak), (false, false), "{m:?}");
        assert_eq!(pair(&weak, &fact), (false, false), "{m:?}");
    }
    // A message that is not a frame's contradicts nothing.
    let odd = super::Message::parse("mcl1 Greet sp:speaker ad:addressee c:Sure s:None | n0 En unknown").unwrap();
    assert!(!contradicts_as_frame(&odd, &from_frame(&fact)));
    assert!(!contradicts_as_frame(&odd, &odd));
}

#[test]
fn round_trips_fails_only_for_the_two_corners() {
    let (mut kept, mut lost) = (0usize, 0usize);
    let mut all: Vec<Frame> = Verb::ALL.into_iter().flat_map(frames).collect();
    for v in Verb::ALL {
        for t in [65_535u32, 65_536, 70_000] {
            if v.takes(FRole::Time) {
                all.push(base(v).on(When::About(t)));
            }
        }
    }
    for f in &all {
        let filled = |r: FRole| !f.is_absent(r);
        let question = matches!(f.mode, Mode::Asks(r) if filled(r));
        let big = matches!(f.time, When::About(d) if d > 65_535);
        assert_eq!(round_trips(f), !(question || big), "{f:?}");
        if round_trips(f) {
            kept += 1;
            assert_eq!(to_frame(&from_frame(f)), Ok(*f));
        } else {
            lost += 1;
        }
    }
    println!("round_trips: {kept} kept, {lost} lost");
    assert!(kept > 1000 && lost > 100);
    assert!(!round_trips(&base(Verb::Attack).mode(Mode::Asks(FRole::Agent))));
    assert!(!round_trips(&Frame::new(Verb::Attack).agent(Ref::Someone).on(When::About(65_536))));
    assert!(round_trips(&Frame::new(Verb::Attack).agent(Ref::Someone).on(When::About(65_535))));
}
