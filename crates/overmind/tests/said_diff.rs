//! Differential test of the helpers of `said.rs` against the frame functions they replace
//! (docs/lingua.md 13.2, step 3S2a). The module is included by path because its helpers are
//! private to the crate.
#![allow(dead_code)]

#[path = "../src/said.rs"]
mod said;

use know::fx::FrameForms;
use kernel::{GameTime, PersonId, PlaceId, Unit};
use know::claim::Claim;
use know::{contradicts, Minds};
use said::{bears_on, belies, clashes, own_wrong, says};
use overmind::claim_of;
use golden::check;
use world::social::{self, incident};
use know::fx::Belief;
use world::{About, Evidence, Feeling, Frame, Mode, Ref, Role, Thing, Verb, When, Where};

fn p(n: u32) -> PersonId {
    PersonId(n)
}

/// Frames of every verb with a spread of roles and modes, the builders of `past` and `web`,
/// beasts seen ruining and kills claimed on days around each other, and the two corners of
/// the round trip (a question about a filled role, `About(65536)`).
fn frames() -> Vec<Frame> {
    let refs = [Ref::Unknown, Ref::Someone, Ref::SomeBeast, Ref::Kind(2), Ref::Person(p(1)), Ref::Person(p(3)), Ref::Beast(1), Ref::Beast(2), Ref::Town];
    let places = [Where::Unknown, Where::Outside, Where::InTown, Where::Wild(5), Where::Near(PlaceId(1)), Where::At(PlaceId(2)), Where::At(PlaceId(4))];
    let times = [When::Unknown, When::LongAgo, When::Lately, When::About(30), When::Day(9), When::Day(10), When::Day(11), When::Day(61)];
    let things = [Thing::None, Thing::Item(1), Thing::Coins(5), Thing::Fields, Thing::Help, Thing::Feeling(2)];
    let modes = [Mode::Fact, Mode::Not, Mode::Maybe, Mode::Wants(Ref::Person(p(2))), Mode::Asks(Role::Agent), Mode::AsksIf];
    let mut out = Vec::new();
    for (i, v) in Verb::ALL.into_iter().enumerate() {
        for k in 0..90usize {
            let f = Frame::new(v)
                .agent(refs[(i + k) % refs.len()])
                .patient(refs[(i * 3 + k * 5 + 1) % refs.len()])
                .thing(things[(i + k * 2) % things.len()])
                .at(places[(i * 5 + k) % places.len()])
                .on(times[(i + k * 3 + k / 5) % times.len()])
                .mode(modes[k % modes.len()]);
            out.push(f);
        }
    }
    // The beast and kill cases of `belies`: every mode and day, a beast and a person.
    for agent in [Ref::Beast(1), Ref::Beast(2), Ref::Person(p(1)), Ref::SomeBeast] {
        for day in [When::Day(9), When::Day(10), When::Day(11), When::Unknown] {
            for mode in modes {
                out.push(Frame::new(Verb::Ruin).agent(agent).thing(Thing::Fields).at(Where::At(PlaceId(2))).on(day).mode(mode));
                out.push(Frame::new(Verb::Attack).agent(agent).patient(Ref::Person(p(3))).on(day).mode(mode));
                for beast in [Ref::Beast(1), Ref::Beast(2)] {
                    out.push(Frame::new(Verb::Kill).agent(Ref::Person(p(1))).patient(beast).on(day).mode(mode));
                }
            }
        }
    }
    // What `past` and `web` build, and the rival cases.
    for who in [1, 2] {
        for at in [4, 5] {
            for day in [10, 11] {
                for verb in [Verb::Attack, Verb::Kill, Verb::Steal] {
                    out.push(social::deed(verb, p(who), Ref::Person(p(3)), Thing::None, PlaceId(at), day));
                }
            }
        }
    }
    for feeling in Feeling::ALL {
        out.push(social::feels(p(1), feeling, p(3)));
        out.push(social::feels(p(1), feeling, p(3)).mode(Mode::Not));
        out.push(social::feels(p(2), feeling, p(3)));
    }
    out.push(social::owes(p(1), p(2), 5));
    for code in [incident::FRIGHT, incident::QUARREL, incident::THEFT, incident::BOAR] {
        for place in [PlaceId(4), PlaceId(5)] {
            for day in [10, 11] {
                out.push(social::incident(code, place, day));
                out.push(social::incident(code, place, day).mode(Mode::Not));
            }
        }
    }
    let attack = Frame::new(Verb::Attack).agent(Ref::Person(p(1))).patient(Ref::Person(p(3))).at(Where::At(PlaceId(4))).on(When::Day(10));
    out.push(attack.mode(Mode::Asks(Role::Agent)));
    out.push(attack.mode(Mode::Asks(Role::Place)));
    out.push(attack.agent(Ref::Person(p(2))).mode(Mode::Asks(Role::Agent)));
    out.retain(|f| f.valid());
    out.sort();
    out.dedup();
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
    let set = frames();
    assert!(set.len() >= 200, "only {} frames", set.len());
    assert!(set.iter().any(|f| f.verb == Verb::Ruin && f.mode == Mode::Fact && matches!(f.agent, Ref::Beast(_))));
    assert!(set.iter().any(|f| f.verb == Verb::Kill && matches!(f.patient, Ref::Beast(_))));
}

#[test]
fn says_is_the_old_test_over_the_set() {
    let set = frames();
    let claims: Vec<Claim> = set.iter().map(claim_of).collect();
    let mut yes = 0usize;
    let mut bits = Vec::new();
    for (i, h) in set.iter().enumerate() {
        for (j, a) in set.iter().enumerate() {
            // Two claims are equal by their message since 4L1a: a question that names the role it
            // asks about (not exact) is equal to the same question with that role empty.
            let want = claims[i] == claims[j] || h.covers(a);
            assert_eq!(says(&claims[i], &claims[j]), want, "{h:?} {a:?}");
            bits.push(want);
            yes += usize::from(want && i != j);
        }
    }
    assert!(yes > 0, "no covering pair in the set");
    check("overmind-said-says", &format!("set {} pairs {} yes {yes} {:016x}\n", set.len(), bits.len(), bits_digest(&bits)));
}

#[test]
fn belies_is_frame_belies_over_the_set() {
    let set = frames();
    let claims: Vec<Claim> = set.iter().map(claim_of).collect();
    let mut yes = 0usize;
    let mut bits = Vec::new();
    for (i, s) in set.iter().enumerate() {
        for (j, c) in set.iter().enumerate() {
            let want = s.belies(c);
            assert_eq!(belies(&claims[i], &claims[j]), want, "{s:?} {c:?}");
            bits.push(want);
            yes += usize::from(want);
        }
    }
    assert!(yes > 0, "no belying pair in the set");
    check("overmind-said-belies", &format!("set {} pairs {} yes {yes} {:016x}\n", set.len(), bits.len(), bits_digest(&bits)));
}

#[test]
fn belies_on_the_cases_of_a_beast_ruining_around_a_kill() {
    let kill = |day| claim_of(&Frame::new(Verb::Kill).agent(Ref::Person(p(1))).patient(Ref::Beast(1)).on(When::Day(day)));
    let ruin = |agent, day, mode| claim_of(&Frame::new(Verb::Ruin).agent(agent).thing(Thing::Fields).at(Where::At(PlaceId(2))).on(When::Day(day)).mode(mode));
    // A ruin before the kill day does not show it false; on and after it does.
    assert!(!belies(&ruin(Ref::Beast(1), 9, Mode::Fact), &kill(10)));
    assert!(belies(&ruin(Ref::Beast(1), 10, Mode::Fact), &kill(10)));
    assert!(belies(&ruin(Ref::Beast(1), 11, Mode::Fact), &kill(10)));
    // Another beast, a person, and every mode but a fact do not.
    assert!(!belies(&ruin(Ref::Beast(2), 11, Mode::Fact), &kill(10)));
    assert!(!belies(&ruin(Ref::Person(p(1)), 11, Mode::Fact), &kill(10)));
    for mode in [Mode::Not, Mode::Maybe, Mode::Wants(Ref::Person(p(2))), Mode::Asks(Role::Agent), Mode::AsksIf] {
        let (s, k) = (ruin(Ref::Beast(1), 11, mode), kill(10));
        assert_eq!(belies(&s, &k), s.view().belies(k.view()), "{mode:?}");
        assert!(!belies(&s, &k), "{mode:?}");
    }
}

#[test]
fn clashes_is_know_contradicts_over_the_set() {
    let set = frames();
    let claims: Vec<Claim> = set.iter().map(claim_of).collect();
    let mut yes = 0usize;
    let mut bits = Vec::new();
    for (i, f) in set.iter().enumerate() {
        for (j, g) in set.iter().enumerate() {
            let want = contradicts(f, g);
            assert_eq!(clashes(&claims[i], &claims[j]), want, "{f:?} {g:?}");
            bits.push(want);
            yes += usize::from(want);
        }
    }
    assert!(yes > 0, "no contradicting pair in the set");
    check("overmind-said-clashes", &format!("set {} pairs {} yes {yes} {:016x}\n", set.len(), bits.len(), bits_digest(&bits)));
}

#[test]
fn the_rival_cases_clash() {
    let deed = |who: u32, at: u32| social::deed(Verb::Attack, p(who), Ref::Person(p(3)), Thing::None, PlaceId(at), 10);
    let kill = |who: u32| social::deed(Verb::Kill, p(who), Ref::Beast(1), Thing::None, PlaceId(4), 10);
    let fright = social::incident(incident::FRIGHT, PlaceId(4), 10);
    let quarrel = social::incident(incident::QUARREL, PlaceId(4), 10);
    let cases: [(&str, Frame, Frame, bool); 10] = [
        ("two killers of one beast", kill(1), kill(2), true),
        ("two doers of one attack on one day", deed(1, 4), deed(2, 4), true),
        ("two places of one deed", deed(1, 4), deed(1, 5), true),
        ("the same deed twice", deed(1, 4), deed(1, 4), false),
        ("a pleasant and an unpleasant feeling", social::feels(p(1), Feeling::Liking, p(3)), social::feels(p(1), Feeling::Fear, p(3)), true),
        ("two pleasant feelings", social::feels(p(1), Feeling::Liking, p(3)), social::feels(p(1), Feeling::Trust, p(3)), false),
        ("two incidents at one place on one day", fright, quarrel, true),
        ("two incidents at two places", fright, social::incident(incident::QUARREL, PlaceId(5), 10), false),
        ("a fright twice", fright, fright, false),
        ("a deed and its denial", deed(1, 4), deed(1, 4).mode(Mode::Not), true),
    ];
    for (what, a, b, want) in cases {
        let (ca, cb) = (claim_of(&a), claim_of(&b));
        assert_eq!(clashes(&ca, &cb), want, "{what}");
        assert_eq!(clashes(&cb, &ca), want, "{what}, reversed");
        assert_eq!(contradicts(&a, &b), want, "{what}: the old function");
    }
}

#[test]
fn own_wrong_is_the_old_test_over_the_set() {
    let set = frames();
    let mut yes = 0usize;
    let mut bits = Vec::new();
    for f in &set {
        let c = claim_of(f);
        for who in 0..5 {
            let want = f.doer() == Some(p(who)) && f.is_deed() && f.wrong();
            assert_eq!(own_wrong(p(who), &c), want, "{who} {f:?}");
            bits.push(want);
            yes += usize::from(want);
        }
    }
    assert!(yes > 0, "no wrong deed of a known doer in the set");
    check("overmind-said-own-wrong", &format!("pairs {} yes {yes} {:016x}\n", bits.len(), bits_digest(&bits)));
}

fn belief(claim: Frame, confidence: u32) -> Belief {
    Belief { claim, confidence: Unit::from_percent((confidence / 10) as u8), evidence: Evidence::Told, teller: None, via: None, hops: 1, acquired: GameTime::default(), worn: 0 }
}

/// What `Society::bears` filters with, written out from the frame functions.
fn old_filter(minds: &Minds, held: &Frame, t: &Frame, about: Option<PersonId>) -> bool {
    minds.fits(held, t) || t.covers(held) || contradicts(held, t) || held.belies(t) || about.is_some_and(|q| held.involves(q))
}

#[test]
fn bears_on_is_the_filter_of_bears_for_each_belief_of_a_minds_set() {
    let set = frames();
    let mut minds = Minds::new(4);
    minds.set_kinds(&[0, 1, 2, 2]);
    // Each person holds a spread of the set.
    for (i, f) in set.iter().enumerate() {
        if f.mode == Mode::Fact {
            minds.learn(p((i % 4) as u32), belief(*f, 400 + (i as u32 % 500)));
        }
    }
    let (mut yes, mut no) = (0usize, 0usize);
    let mut bits = Vec::new();
    for who in 0..4 {
        for b in minds.beliefs(p(who)) {
            let held = claim_of(&b.claim);
            for t in set.iter().step_by(3) {
                let tc = claim_of(t);
                for about in [None, Some(p(1)), Some(p(3))] {
                    let want = old_filter(&minds, &b.claim, t, about);
                    assert_eq!(bears_on(&minds, &held, &tc, about), want, "{:?} {t:?} {about:?}", b.claim);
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
fn the_corners_of_the_round_trip_answer_as_their_views() {
    let attack = Frame::new(Verb::Attack).agent(Ref::Person(p(1))).patient(Ref::Person(p(3))).at(Where::At(PlaceId(4))).on(When::Day(10));
    let question = attack.mode(Mode::Asks(Role::Agent));
    let corners = [question, Frame::new(Verb::Feel).agent(Ref::Person(p(1))).patient(Ref::Person(p(3))).thing(Thing::Feeling(2)), attack];
    let cc: Vec<Claim> = corners.iter().map(claim_of).collect();
    assert!(!cc[0].exact(), "a question about a filled role is not exact");
    let mut text = String::new();
    for (i, f) in corners.iter().enumerate() {
        for (j, g) in corners.iter().enumerate() {
            assert_eq!(says(&cc[i], &cc[j]), f == g || f.covers(g));
            assert_eq!(clashes(&cc[i], &cc[j]), contradicts(f, g));
            assert_eq!(belies(&cc[i], &cc[j]), f.belies(g));
            text.push_str(&format!("{i} {j} {} {} {}\n", says(&cc[i], &cc[j]), clashes(&cc[i], &cc[j]), belies(&cc[i], &cc[j])));
        }
    }
    check("overmind-said-corners", &text);
}
