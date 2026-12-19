//! Differential test of the helpers of `said.rs` (docs/lingua.md 13.2, step 3S2a). The module is
//! included by path because its helpers are private to the crate. The oracles of the step are
//! goldens now: `golden/overmind-said-*.txt` hold the booleans of the frame functions they replaced,
//! written before the claims, as one digest each.
#![allow(dead_code)]

#[path = "../src/said.rs"]
mod said;

use golden::check;
use know::claim::build::{deed, feels, incident, owes};
use know::claim::Claim;
use know::{Held, Minds};
use kernel::{GameTime, PersonId, PlaceId, Unit};
use said::{bears_on, belies, clashes, own_wrong, says};
use world::social::incident as code;
use world::{Evidence, Feeling, Stance, Who, Facet, Stuff, Moment, Site};

fn p(n: u32) -> PersonId {
    PersonId(n)
}

#[test]
fn commitment_roles_survive_the_record_token() {
    use lingua::mcl::{Node, Role};

    let debt = owes(p(13), p(9), 9);
    let unspecific = debt.patient(Who::Someone).thing(Stuff::None);
    let promise = deed("BreakPromise", p(13), Who::Person(p(7)), Stuff::None, PlaceId(3), 17);
    for (claim, role, expected) in [
        (debt, Role::Theme, Some(Node::Nu { n: 9, coins: true })),
        (unspecific, Role::Theme, None),
        (promise, Role::Topic, Some(Node::Nx { start: 0, len: 0 })),
    ] {
        let read = Claim::decode(&claim.encode()).expect("canonical claim token");
        assert_eq!(read.message(), claim.message());
        let nodes = &read.message().nodes;
        let Node::Ev { roles, .. } = &nodes[0] else { panic!("expected a commitment event") };
        let argument = roles.iter().find(|(r, _)| *r == role).map(|(_, id)| &nodes[id.0 as usize]);
        assert_eq!(argument, expected.as_ref());
    }
}

/// Claims of every verb with a spread of roles and modes, the builders of `past` and `web`,
/// beasts seen ruining and kills claimed on days around each other, and the two corners of
/// the round trip (a question about a filled role, `About(65536)`). Sorted by the view and
/// without repeats, the order the golden digests were written in.
fn claims() -> Vec<Claim> {
    let refs = [Who::Unknown, Who::Someone, Who::SomeBeast, Who::Kind(2), Who::Person(p(1)), Who::Person(p(3)), Who::Beast(1), Who::Beast(2), Who::Town];
    let places = [Site::Unknown, Site::Outside, Site::InTown, Site::Wild(5), Site::Near(PlaceId(1)), Site::At(PlaceId(2)), Site::At(PlaceId(4))];
    let times = [Moment::Unknown, Moment::LongAgo, Moment::Lately, Moment::About(30), Moment::Day(9), Moment::Day(10), Moment::Day(11), Moment::Day(61)];
    let things = [Stuff::None, Stuff::Item(1), Stuff::Coins(5), Stuff::Fields, Stuff::Help, Stuff::Feeling(2)];
    let modes = [Stance::Fact, Stance::Not, Stance::Maybe, Stance::Wants(Who::Person(p(2))), Stance::Asks(Facet::Agent), Stance::AsksIf];
    let mut out = Vec::new();
    for (i, v) in world::Gist::VERBS.into_iter().enumerate() {
        for k in 0..90usize {
            out.push(
                Claim::event(v)
                    .agent(refs[(i + k) % refs.len()])
                    .patient(refs[(i * 3 + k * 5 + 1) % refs.len()])
                    .thing(things[(i + k * 2) % things.len()])
                    .at(places[(i * 5 + k) % places.len()])
                    .on(times[(i + k * 3 + k / 5) % times.len()])
                    .mode(modes[k % modes.len()]),
            );
        }
    }
    // The beast and kill cases of `belies`: every mode and day, a beast and a person.
    for agent in [Who::Beast(1), Who::Beast(2), Who::Person(p(1)), Who::SomeBeast] {
        for day in [Moment::Day(9), Moment::Day(10), Moment::Day(11), Moment::Unknown] {
            for mode in modes {
                out.push(Claim::event("Ruin").agent(agent).thing(Stuff::Fields).at(Site::At(PlaceId(2))).on(day).mode(mode));
                out.push(Claim::event("Attack").agent(agent).patient(Who::Person(p(3))).on(day).mode(mode));
                for beast in [Who::Beast(1), Who::Beast(2)] {
                    out.push(Claim::event("Kill").agent(Who::Person(p(1))).patient(beast).on(day).mode(mode));
                }
            }
        }
    }
    // What `past` and `web` build, and the rival cases.
    for who in [1, 2] {
        for at in [4, 5] {
            for day in [10, 11] {
                for verb in ["Attack", "Kill", "Steal"] {
                    out.push(deed(verb, p(who), Who::Person(p(3)), Stuff::None, PlaceId(at), day));
                }
            }
        }
    }
    for feeling in Feeling::ALL {
        out.push(feels(p(1), feeling, p(3)));
        out.push(feels(p(1), feeling, p(3)).not());
        out.push(feels(p(2), feeling, p(3)));
    }
    out.push(owes(p(1), p(2), 5));
    for what in [code::FRIGHT, code::QUARREL, code::THEFT, code::BOAR] {
        for place in [PlaceId(4), PlaceId(5)] {
            for day in [10, 11] {
                out.push(incident(what, place, day));
                out.push(incident(what, place, day).not());
            }
        }
    }
    let attack = Claim::event("Attack").agent(Who::Person(p(1))).patient(Who::Person(p(3))).at(Site::At(PlaceId(4))).on(Moment::Day(10));
    out.push(attack.asks(Facet::Agent));
    out.push(attack.asks(Facet::Place));
    out.push(attack.agent(Who::Person(p(2))).asks(Facet::Agent));
    out.retain(|c| c.valid());
    out.sort_by(|a, b| a.gist().cmp(b.gist()));
    out.dedup_by(|a, b| a.gist() == b.gist());
    out
}

/// The booleans of a test as one digest, so that a golden holds a whole oracle in one line.
fn bits_digest(bits: &[bool]) -> u64 {
    let mut h = kernel::Hash64::new();
    for b in bits {
        h.u8(u8::from(*b));
    }
    h.finish()
}

#[test]
fn the_set_is_big_and_holds_the_cases() {
    let set = claims();
    assert!(set.len() >= 200, "only {} claims", set.len());
    assert!(set.iter().any(|c| c.gist().verb == "Ruin" && c.gist().mode == Stance::Fact && matches!(c.gist().agent, Who::Beast(_))));
    assert!(set.iter().any(|c| c.gist().verb == "Kill" && matches!(c.gist().patient, Who::Beast(_))));
}

#[test]
fn says_is_the_golden_over_the_set() {
    let set = claims();
    let mut yes = 0usize;
    let mut bits = Vec::new();
    for (i, h) in set.iter().enumerate() {
        for a in &set {
            let want = says(h, a);
            bits.push(want);
            yes += usize::from(want && set[i] != *a);
        }
    }
    assert!(yes > 0, "no covering pair in the set");
    check("overmind-said-says", &format!("set {} pairs {} yes {yes} {:016x}\n", set.len(), bits.len(), bits_digest(&bits)));
}

#[test]
fn belies_is_the_golden_over_the_set() {
    let set = claims();
    let mut yes = 0usize;
    let mut bits = Vec::new();
    for s in &set {
        for c in &set {
            let want = belies(s, c);
            bits.push(want);
            yes += usize::from(want);
        }
    }
    assert!(yes > 0, "no belying pair in the set");
    check("overmind-said-belies", &format!("set {} pairs {} yes {yes} {:016x}\n", set.len(), bits.len(), bits_digest(&bits)));
}

#[test]
fn belies_on_the_cases_of_a_beast_ruining_around_a_kill() {
    let kill = |day| Claim::event("Kill").agent(Who::Person(p(1))).patient(Who::Beast(1)).on(Moment::Day(day));
    let ruin = |agent, day, mode| Claim::event("Ruin").agent(agent).thing(Stuff::Fields).at(Site::At(PlaceId(2))).on(Moment::Day(day)).mode(mode);
    // A ruin before the kill day does not show it false; on and after it does.
    assert!(!belies(&ruin(Who::Beast(1), 9, Stance::Fact), &kill(10)));
    assert!(belies(&ruin(Who::Beast(1), 10, Stance::Fact), &kill(10)));
    assert!(belies(&ruin(Who::Beast(1), 11, Stance::Fact), &kill(10)));
    // Another beast, a person, and every mode but a fact do not.
    assert!(!belies(&ruin(Who::Beast(2), 11, Stance::Fact), &kill(10)));
    assert!(!belies(&ruin(Who::Person(p(1)), 11, Stance::Fact), &kill(10)));
    for mode in [Stance::Not, Stance::Maybe, Stance::Wants(Who::Person(p(2))), Stance::Asks(Facet::Agent), Stance::AsksIf] {
        let (s, k) = (ruin(Who::Beast(1), 11, mode), kill(10));
        assert!(!belies(&s, &k), "{mode:?}");
    }
}

#[test]
fn clashes_is_the_golden_over_the_set() {
    let set = claims();
    let mut yes = 0usize;
    let mut bits = Vec::new();
    for f in &set {
        for g in &set {
            let want = clashes(f, g);
            bits.push(want);
            yes += usize::from(want);
        }
    }
    assert!(yes > 0, "no contradicting pair in the set");
    check("overmind-said-clashes", &format!("set {} pairs {} yes {yes} {:016x}\n", set.len(), bits.len(), bits_digest(&bits)));
}

#[test]
fn the_rival_cases_clash() {
    let deed_of = |who: u32, at: u32| deed("Attack", p(who), Who::Person(p(3)), Stuff::None, PlaceId(at), 10);
    let kill = |who: u32| deed("Kill", p(who), Who::Beast(1), Stuff::None, PlaceId(4), 10);
    let fright = incident(code::FRIGHT, PlaceId(4), 10);
    let quarrel = incident(code::QUARREL, PlaceId(4), 10);
    let cases: [(&str, Claim, Claim, bool); 10] = [
        ("two killers of one beast", kill(1), kill(2), true),
        ("two doers of one attack on one day", deed_of(1, 4), deed_of(2, 4), true),
        ("two places of one deed", deed_of(1, 4), deed_of(1, 5), true),
        ("the same deed twice", deed_of(1, 4), deed_of(1, 4), false),
        ("a pleasant and an unpleasant feeling", feels(p(1), Feeling::Liking, p(3)), feels(p(1), Feeling::Fear, p(3)), true),
        ("two pleasant feelings", feels(p(1), Feeling::Liking, p(3)), feels(p(1), Feeling::Trust, p(3)), false),
        ("two incidents at one place on one day", fright.clone(), quarrel, true),
        ("two incidents at two places", fright.clone(), incident(code::QUARREL, PlaceId(5), 10), false),
        ("a fright twice", fright.clone(), fright.clone(), false),
        ("a deed and its denial", deed_of(1, 4), deed_of(1, 4).not(), true),
    ];
    for (what, a, b, want) in cases {
        assert_eq!(clashes(&a, &b), want, "{what}");
        assert_eq!(clashes(&b, &a), want, "{what}, reversed");
    }
}

#[test]
fn own_wrong_is_the_golden_over_the_set() {
    let set = claims();
    let mut yes = 0usize;
    let mut bits = Vec::new();
    for c in &set {
        for who in 0..5 {
            let want = own_wrong(p(who), c);
            bits.push(want);
            yes += usize::from(want);
        }
    }
    assert!(yes > 0, "no wrong deed of a known doer in the set");
    check("overmind-said-own-wrong", &format!("pairs {} yes {yes} {:016x}\n", bits.len(), bits_digest(&bits)));
}

fn belief(claim: Claim, confidence: u32) -> Held {
    Held { claim, confidence: Unit::from_percent((confidence / 10) as u8), evidence: Evidence::Told, teller: None, via: None, hops: 1, acquired: GameTime::default(), worn: 0 }
}

#[test]
fn bears_on_is_the_golden_filter_for_each_belief_of_a_minds_set() {
    let set = claims();
    let mut minds = Minds::new(4);
    minds.set_kinds(&[0, 1, 2, 2]);
    // Each person holds a spread of the set.
    for (i, c) in set.iter().enumerate() {
        if c.gist().mode == Stance::Fact {
            minds.learn_held(p((i % 4) as u32), belief(c.clone(), 400 + (i as u32 % 500)));
        }
    }
    let (mut yes, mut no) = (0usize, 0usize);
    let mut bits = Vec::new();
    for who in 0..4 {
        for b in minds.held_of(p(who)).to_vec() {
            for t in set.iter().step_by(3) {
                for about in [None, Some(p(1)), Some(p(3))] {
                    let want = bears_on(&minds, &b.claim, t, about);
                    bits.push(want);
                    if want {
                        yes += 1;
                    } else {
                        no += 1;
                    }
                }
            }
        }
    }
    assert!(yes > 0 && no > 0, "the filter must both pass and refuse: {yes} {no}");
    check("overmind-said-bears", &format!("queries {} yes {yes} no {no} {:016x}\n", bits.len(), bits_digest(&bits)));
}

#[test]
fn the_corners_of_the_round_trip_answer_as_the_golden() {
    let attack = Claim::event("Attack").agent(Who::Person(p(1))).patient(Who::Person(p(3))).at(Site::At(PlaceId(4))).on(Moment::Day(10));
    let question = attack.asks(Facet::Agent);
    let corners = [question, Claim::event("Feel").agent(Who::Person(p(1))).patient(Who::Person(p(3))).thing(Stuff::Feeling(2)), attack];
    let mut text = String::new();
    for (i, c) in corners.iter().enumerate() {
        for (j, d) in corners.iter().enumerate() {
            text.push_str(&format!("{i} {j} {} {} {}\n", says(c, d), clashes(c, d), belies(c, d)));
        }
    }
    check("overmind-said-corners", &text);
}
