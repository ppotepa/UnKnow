use kernel::{Hash64, PersonId, PlaceId};

use crate::*;

fn kind_of(p: PersonId) -> u8 {
    (p.0 % 5) as u8
}

/// A whole frame of a verb, every taken role filled.
fn full(v: Verb) -> Frame {
    let mut f = Frame::new(v);
    if v.takes(Role::Agent) {
        f = f.agent(Ref::Beast(0));
    }
    if v.takes(Role::Patient) {
        f = f.patient(Ref::Person(PersonId(12)));
    }
    if v.takes(Role::Thing) {
        f = f.thing(Thing::Coins(5));
    }
    if v.takes(Role::Place) {
        f = f.at(Where::Near(PlaceId(4)));
    }
    if v.takes(Role::Time) {
        f = f.on(When::Day(61));
    }
    f
}

fn boar() -> Frame {
    Frame::new(Verb::Attack)
        .agent(Ref::Beast(0))
        .patient(Ref::Person(PersonId(12)))
        .at(Where::Near(PlaceId(4)))
        .on(When::Day(61))
}

#[test]
fn gavin_retelling_never_turns_a_hunted_boar_into_a_human_victim() {
    let exact = Frame::new(Verb::Kill)
        .agent(Ref::Person(PersonId(7)))
        .patient(Ref::Beast(0))
        .on(When::Day(66));
    assert!(exact.valid());
    let told = exact.blur(Role::Patient, &kind_of, 66);
    assert!(told.valid());
    assert!(told.specificity() <= exact.specificity());
    assert!(!told.patient.covers(Ref::Someone), "an unidentified animal cannot identify a human victim");
    assert!(told.merge(&exact.patient(Ref::Person(PersonId(9)))).is_none());
    assert!(!told.spell_named(&PlainNames).contains("someone"));
}

fn blur_all(f: &Frame, today: u32) -> Frame {
    Role::ALL.into_iter().fold(*f, |g, r| g.blur(r, &kind_of, today))
}

#[test]
fn every_verb_spells_and_parses_back() {
    let modes = [
        Mode::Fact,
        Mode::Not,
        Mode::Maybe,
        Mode::Wants(Ref::Person(PersonId(3))),
        Mode::Asks(Role::Agent),
        Mode::AsksIf,
    ];
    for v in Verb::ALL {
        for m in modes {
            let f = full(v).mode(m);
            assert_eq!(Frame::decode(&f.encode()), Some(f));
            assert_eq!(Frame::parse(&f.spell()), Some(f), "{}", f.spell());
        }
        let empty = Frame::new(v);
        assert_eq!(Frame::parse(&empty.spell()), Some(empty));
    }
}

#[test]
fn every_value_spells_and_parses_back() {
    for bad in ["", "8", "000", "ff", "00z0", "🙂"] {
        assert_eq!(Frame::decode(bad), None);
    }
    let refs = [Ref::Someone, Ref::Kind(3), Ref::Person(PersonId(9)), Ref::Beast(2), Ref::Town, Ref::SomeBeast, Ref::Unspecified];
    let wheres = [Where::Outside, Where::InTown, Where::Wild(7), Where::Near(PlaceId(1)), Where::At(PlaceId(2))];
    let whens = [When::LongAgo, When::Lately, When::About(60), When::Day(0)];
    let things = [Thing::Item(2), Thing::Coins(65535), Thing::Fields, Thing::Stores, Thing::Help, Thing::Work, Thing::Feeling(4)];
    for r in refs {
        let f = Frame::new(Verb::Give).agent(r).patient(r).thing(Thing::Help);
        assert_eq!(Frame::parse(&f.spell()), Some(f));
    }
    for (w, t) in wheres.into_iter().zip(whens) {
        let f = Frame::new(Verb::Dwell).agent(Ref::Someone).at(w).on(t);
        assert_eq!(Frame::parse(&f.spell()), Some(f));
    }
    for t in things {
        let f = Frame::new(Verb::Need).agent(Ref::Someone).thing(t);
        assert_eq!(Frame::parse(&f.spell()), Some(f));
    }
}

#[test]
fn spelling_examples() {
    assert_eq!(boar().spell(), "attack(agent:beast0 patient:P12 place:near(p4) time:d61)");
    let wish = Frame::new(Verb::Kill)
        .agent(Ref::Someone)
        .patient(Ref::Beast(0))
        .mode(Mode::Wants(Ref::Person(PersonId(12))));
    assert_eq!(wish.spell(), "wants(P12 kill(agent:someone patient:beast0))");
    let q = Frame::new(Verb::Attack).patient(Ref::Person(PersonId(12))).mode(Mode::Asks(Role::Agent));
    assert_eq!(q.spell(), "ask(agent attack(patient:P12))");
    assert!(q.valid());
    assert_eq!(boar().mode(Mode::Not).spell(), format!("not({})", boar().spell()));
}

#[test]
fn named_spelling() {
    let n = PlainNames;
    assert_eq!(boar().spell_named(&n), "beast 0 attacked person 12 near place 4 on day 61");
    let give = Frame::new(Verb::Give).agent(Ref::Person(PersonId(1))).patient(Ref::Kind(2)).thing(Thing::Coins(3));
    assert_eq!(give.spell_named(&n), "person 1 gave 3 coins to kind 2");
    let ruin = Frame::new(Verb::Ruin).agent(Ref::Beast(1)).thing(Thing::Fields).at(Where::Wild(2));
    assert_eq!(ruin.spell_named(&n), "beast 1 ruined the fields in the wild to the east");
    let q = Frame::new(Verb::Dwell).agent(Ref::Person(PersonId(7))).at(Where::At(PlaceId(3))).mode(Mode::AsksIf);
    assert_eq!(q.spell_named(&n), "asks whether: person 7 was found at place 3");
}

#[test]
fn parse_rejects_malformed_text() {
    let bad = [
        "",
        "attack",
        "attack(",
        "attack(agent:beast0",
        "attack(agent:beast0))",
        "not(attack(agent:beast0)",
        "maybe(attack(agent:beast0)))",
        "frobnicate(agent:beast0)",
        "attack(boss:beast0)",
        "attack(agent beast0)",
        "attack(agent:beast0 agent:beast1)",
        "lie(thing:coins5)",
        "dwell(patient:P1)",
        "owe(place:at(p1))",
        "attack(agent:beast)",
        "attack(agent:beast999)",
        "attack(place:near(4))",
        "attack(place:near(p4)",
        "attack(place:wild9)",
        "attack(time:d)",
        "not(not(attack()))",
        "wants(attack())",
        "wants(P1 )",
        "ask(boss attack())",
        "attack() extra",
        "attack(agent:\u{e9})",
        ")(",
        "(((",
    ];
    for t in bad {
        assert_eq!(Frame::parse(t), None, "{t:?}");
    }
}

#[test]
fn valid_needs_the_needed_roles() {
    for v in Verb::ALL {
        assert!(full(v).valid(), "{v:?}");
        for r in Role::ALL {
            if !v.needs(r) {
                continue;
            }
            let mut f = full(v);
            match r {
                Role::Agent => f.agent = Ref::Unknown,
                Role::Patient => f.patient = Ref::Unknown,
                Role::Thing => f.thing = Thing::None,
                Role::Place => f.place = Where::Unknown,
                Role::Time => f.time = When::Unknown,
            }
            assert!(!f.valid(), "{v:?} without {r:?}");
            assert!(f.mode(Mode::Asks(r)).valid(), "{v:?} asking {r:?}");
        }
    }
    // A role the verb does not take must stay empty.
    assert!(!Frame::new(Verb::Lie).agent(Ref::Someone).thing(Thing::Help).valid());
    // A question about a role the verb does not take.
    assert!(!Frame::new(Verb::Lie).agent(Ref::Someone).mode(Mode::Asks(Role::Thing)).valid());
}

#[test]
fn blurring_never_raises_and_reaches_the_bottom() {
    for v in Verb::ALL {
        let mut f = full(v);
        let mut steps = 0;
        loop {
            let g = blur_all(&f, 100);
            assert!(g.specificity() <= f.specificity());
            assert!(g.valid(), "{g:?}");
            if g == f {
                break;
            }
            f = g;
            steps += 1;
            assert!(steps <= 6, "{v:?} did not settle");
        }
    }
}

#[test]
fn blur_ladders() {
    let p = PersonId(12);
    let r = |x: Ref| x.blur(&kind_of, false);
    assert_eq!(r(Ref::Person(p)), Ref::Kind(2));
    assert_eq!(r(Ref::Kind(2)), Ref::Someone);
    assert_eq!(r(Ref::Someone), Ref::Unknown);
    assert_eq!(r(Ref::Beast(0)), Ref::SomeBeast);
    assert_eq!(r(Ref::SomeBeast), Ref::Unknown);
    assert_eq!(r(Ref::Unspecified), Ref::Unknown);
    assert_eq!(r(Ref::Town), Ref::Town);
    assert_eq!(Ref::Someone.blur(&kind_of, true), Ref::Someone);
    assert_eq!(Ref::Beast(0).blur(&kind_of, true), Ref::SomeBeast);
    assert_eq!(Ref::SomeBeast.blur(&kind_of, true), Ref::SomeBeast);
    assert_eq!(Ref::Unspecified.blur(&kind_of, true), Ref::Unspecified);
    let a = PlaceId(4);
    assert_eq!(Where::At(a).blur(false), Where::Near(a));
    assert_eq!(Where::Near(a).blur(false), Where::InTown);
    assert_eq!(Where::InTown.blur(false), Where::Unknown);
    assert_eq!(Where::Wild(3).blur(false), Where::Outside);
    assert_eq!(Where::Outside.blur(true), Where::Outside);
    assert_eq!(When::Day(61).blur(70, false), When::About(61));
    assert_eq!(When::About(61).blur(70, false), When::Lately);
    assert_eq!(When::About(61).blur(200, false), When::LongAgo);
    assert_eq!(When::Lately.blur(70, false), When::LongAgo);
    assert_eq!(When::LongAgo.blur(70, false), When::Unknown);
}

#[test]
fn a_frame_covers_each_of_its_blurrings() {
    for v in Verb::ALL {
        let f = full(v);
        let mut g = f;
        for _ in 0..6 {
            for r in Role::ALL {
                let b = g.blur(r, &kind_of, 70);
                assert!(g.covers(&b), "{g:?} {b:?}");
                assert!(f.covers(&b), "{f:?} {b:?}");
                g = b;
            }
        }
    }
}

#[test]
fn covers_needs_the_same_mode_and_verb() {
    let f = boar();
    assert!(f.covers(&f));
    assert!(!f.covers(&f.mode(Mode::Maybe)));
    assert!(!f.mode(Mode::Maybe).covers(&f));
    assert!(f.mode(Mode::Maybe).covers(&f.mode(Mode::Maybe)));
    assert!(!f.covers(&Frame { verb: Verb::Hunt, ..f }));
    let less = f.blur(Role::Time, &kind_of, 70);
    assert!(f.covers(&less) && !less.covers(&f));
}

#[test]
fn merging_blurrings_gives_what_the_original_covers() {
    for v in Verb::ALL {
        let f = full(v);
        for a in Role::ALL {
            for b in Role::ALL {
                let x = f.blur(a, &kind_of, 70);
                let y = f.blur(b, &kind_of, 70);
                let m = x.merge(&y).expect("blurrings of one frame merge");
                assert!(f.covers(&m), "{f:?} {m:?}");
                assert!(m.covers(&x) && m.covers(&y));
            }
        }
    }
}

#[test]
fn merge_refuses_conflicts_and_contradictions() {
    let f = boar();
    assert_eq!(f.merge(&f.mode(Mode::Maybe)), None);
    assert_eq!(f.merge(&f.on(When::Day(62))), None);
    assert_eq!(f.merge(&f.agent(Ref::Beast(1))), None);
    assert_eq!(f.merge(&Frame::new(Verb::Hunt)), None);
    let a = Frame::new(Verb::Kill).agent(Ref::Person(PersonId(1))).patient(Ref::Person(PersonId(3)));
    let b = a.agent(Ref::Person(PersonId(2)));
    assert!(a.contradicts(&b));
    assert_eq!(a.merge(&b), None);
    let c = Frame::new(Verb::Kill).agent(Ref::Someone).patient(Ref::Person(PersonId(3))).on(When::Day(5));
    assert_eq!(a.merge(&c), Some(a.on(When::Day(5))));
}

#[test]
fn contradiction_rules() {
    let f = boar();
    let denial = f.mode(Mode::Not);
    assert!(f.contradicts(&denial) && denial.contradicts(&f));
    // A denial of something more exact leaves the less exact fact standing.
    let narrow = f.on(When::Day(62)).mode(Mode::Not);
    assert!(!f.contradicts(&narrow));
    // A denial of something vaguer is broken by the exact fact.
    let vague = f.blur(Role::Time, &kind_of, 70).mode(Mode::Not);
    assert!(f.contradicts(&vague));
    // Wishes, guesses and questions contradict nothing.
    assert!(!f.contradicts(&f.mode(Mode::Maybe).mode(Mode::Maybe)));
    assert!(!denial.contradicts(&f.mode(Mode::Wants(Ref::Someone))));
    assert!(!denial.contradicts(&f.mode(Mode::AsksIf)));
    assert!(!denial.contradicts(&denial));
    // Two killers of one victim.
    let k = |a: Ref, p: Ref| Frame::new(Verb::Kill).agent(a).patient(p);
    let (x, y, v) = (Ref::Person(PersonId(1)), Ref::Beast(0), Ref::Person(PersonId(9)));
    assert!(k(x, v).contradicts(&k(y, v)));
    assert!(!k(x, v).contradicts(&k(x, v)));
    assert!(!k(x, v).contradicts(&k(Ref::Someone, v)));
    assert!(!k(x, v).contradicts(&k(y, Ref::Person(PersonId(8)))));
    assert!(!k(x, v).contradicts(&k(y, v).mode(Mode::Maybe)));
    // Other verbs allow rival agents.
    let a = |a: Ref| Frame::new(Verb::Attack).agent(a).patient(v);
    assert!(!a(x).contradicts(&a(y)));
}

#[test]
fn asserts_is_for_fact_and_not_only() {
    let f = boar();
    assert!(f.asserts() && f.mode(Mode::Not).asserts());
    for m in [Mode::Maybe, Mode::Wants(Ref::Someone), Mode::Asks(Role::Agent), Mode::AsksIf] {
        assert!(!f.mode(m).asserts());
    }
}

#[test]
fn news_wears_down_over_three_tellings() {
    let today = 63;
    let t0 = boar();
    let t1 = t0.blur(Role::Time, &kind_of, today).blur(Role::Place, &kind_of, today);
    let t2 = t1.blur(Role::Patient, &kind_of, today).blur(Role::Agent, &kind_of, today);
    let t3 = t2.blur(Role::Time, &kind_of, today).blur(Role::Place, &kind_of, today);
    assert_eq!(t1.spell_named(&PlainNames), "beast 0 attacked person 12 in town around day 61");
    assert_eq!(t2.agent, Ref::SomeBeast);
    assert_eq!(t2.patient, Ref::Kind(2));
    assert_eq!(t3.place, Where::Unknown);
    assert_eq!(t3.time, When::Lately);
    assert!(t0.covers(&t1) && t1.covers(&t2) && t2.covers(&t3));
    assert!(t0.specificity() > t1.specificity());
    assert!(t1.specificity() > t2.specificity());
    assert!(t2.specificity() > t3.specificity());
    assert!(t3.valid());
    // Two different half-heard versions come back together.
    let a = t0.blur(Role::Patient, &kind_of, today).blur(Role::Time, &kind_of, today);
    let b = t0.blur(Role::Place, &kind_of, today).blur(Role::Agent, &kind_of, today);
    let m = a.merge(&b).unwrap();
    assert!(t0.covers(&m));
    assert_eq!(m.agent, Ref::Beast(0));
    assert_eq!(m.patient, Ref::Person(PersonId(12)));
    assert_eq!(m.place, Where::Near(PlaceId(4)));
    assert_eq!(m.time, When::Day(61));
    assert_eq!(m, t0);
}

fn participant_cases() -> [Ref; 11] {
    [Ref::Unknown, Ref::Unspecified, Ref::Someone, Ref::SomeBeast, Ref::Kind(0), Ref::Kind(255), Ref::Person(PersonId(0)), Ref::Person(PersonId(u32::MAX)), Ref::Beast(0), Ref::Beast(255), Ref::Town]
}

#[test]
fn participant_categories_have_an_exhaustive_coverage_and_merge_matrix() {
    for a in participant_cases() {
        for b in participant_cases() {
            let expected = a == b || b == Ref::Unknown
                || (b == Ref::Unspecified && a != Ref::Unknown)
                || (b == Ref::Someone && matches!(a, Ref::Person(_) | Ref::Kind(_)))
                || (b == Ref::SomeBeast && matches!(a, Ref::Beast(_)))
                || matches!((a, b), (Ref::Person(_), Ref::Kind(_)));
            assert_eq!(a.covers(b), expected, "{a:?} covers {b:?}");
            let merged = a.merge(b);
            assert_eq!(merged, b.merge(a), "merge symmetry: {a:?}, {b:?}");
            assert_eq!(merged.is_some(), a.covers(b) || b.covers(a));
            if let Some(whole) = merged {
                assert!(whole.covers(a) && whole.covers(b));
            }
        }
    }
    assert!(!Ref::SomeBeast.is_exact() && !Ref::Unspecified.is_exact());
    assert!(Ref::Beast(0).is_exact() && Ref::Person(PersonId(0)).is_exact());
}

#[test]
fn every_participant_degrades_without_crossing_categories_or_increasing_detail() {
    for original in participant_cases() {
        for needed in [false, true] {
            let mut r = original;
            for _ in 0..8 {
                let next = r.blur(&kind_of, needed);
                assert!(r.covers(next), "{r:?} blurred to unsupported {next:?}");
                assert!(next.rank() <= r.rank());
                if matches!(original, Ref::Beast(_) | Ref::SomeBeast) {
                    assert!(matches!(next, Ref::Beast(_) | Ref::SomeBeast | Ref::Unknown));
                }
                if matches!(original, Ref::Person(_) | Ref::Kind(_) | Ref::Someone) {
                    assert!(matches!(next, Ref::Person(_) | Ref::Kind(_) | Ref::Someone | Ref::Unknown));
                }
                r = next;
            }
            assert_eq!(r.blur(&kind_of, needed), r);
            if needed && original != Ref::Unknown { assert_ne!(r, Ref::Unknown); }
        }
        for verb in Verb::ALL {
            for role in [Role::Agent, Role::Patient] {
                if !verb.takes(role) { continue; }
                let f = match role { Role::Agent => full(verb).agent(original), _ => full(verb).patient(original) };
                let g = f.blur(role, &kind_of, 100);
                assert!(f.covers(&g));
                assert!(g.specificity() <= f.specificity());
                assert!(!f.valid() || g.valid());
                assert_eq!(Frame::decode(&g.encode()), Some(g));
                for owner in participant_cases() {
                    let wish = g.mode(Mode::Wants(owner));
                    assert_eq!(Frame::parse(&wish.spell()), Some(wish));
                }
            }
        }
    }
}

#[test]
fn participant_tokens_words_and_old_hash_tags_are_stable() {
    let ref_hash = |r: Ref| { let mut h = Hash64::new(); r.hash_into(&mut h); h.finish() };
    for (r, tag) in [(Ref::Unknown, 0), (Ref::Someone, 1), (Ref::Town, 5), (Ref::SomeBeast, 6), (Ref::Unspecified, 7)] {
        assert_eq!(ref_hash(r), Hash64::new().u8(tag).finish());
    }
    for value in 0..=u8::MAX {
        assert_eq!(ref_hash(Ref::Kind(value)), Hash64::new().u8(2).u8(value).finish());
        assert_eq!(ref_hash(Ref::Beast(value)), Hash64::new().u8(4).u8(value).finish());
        for r in [Ref::Kind(value), Ref::Beast(value)] {
            let f = Frame::new(Verb::Kill).agent(Ref::Someone).patient(r);
            assert_eq!(Frame::decode(&f.encode()), Some(f));
        }
    }
    for id in [0, 1, u32::MAX] {
        assert_eq!(ref_hash(Ref::Person(PersonId(id))), Hash64::new().u8(3).u32(id).finish());
    }
    let frame = Frame::new(Verb::Kill).agent(Ref::Unspecified).patient(Ref::SomeBeast);
    assert_eq!(frame.spell(), "kill(agent:unspecified patient:some-beast)");
    assert_eq!(frame.spell_named(&PlainNames), "something killed an animal");
    assert!(frame.valid());
    for bad in ["kill(patient:some--beast)", "kill(patient:some-beast-)", "kill(patient:unspecified0)"] {
        assert!(Frame::parse(bad).is_none());
    }
}

#[test]
fn animal_and_human_denials_do_not_cross_categories() {
    let kill = |patient| Frame::new(Verb::Kill).agent(Ref::Person(PersonId(1))).patient(patient);
    for animal in [Ref::Beast(0), Ref::SomeBeast] {
        for human in [Ref::Person(PersonId(3)), Ref::Kind(0), Ref::Someone] {
            assert!(!kill(animal).contradicts(&kill(human).mode(Mode::Not)));
            assert!(!kill(human).contradicts(&kill(animal).mode(Mode::Not)));
            assert!(kill(animal).merge(&kill(human)).is_none());
        }
        assert!(kill(animal).contradicts(&kill(Ref::SomeBeast).mode(Mode::Not)));
        assert!(kill(animal).contradicts(&kill(Ref::Unspecified).mode(Mode::Not)));
    }
}

#[test]
fn hashing_tells_frames_apart_and_is_stable() {
    let h = |f: &Frame| {
        let mut x = Hash64::new();
        f.hash_into(&mut x);
        x.finish()
    };
    assert_eq!(h(&boar()), h(&boar()));
    let mut seen = Vec::new();
    for v in Verb::ALL {
        seen.push(h(&full(v)));
    }
    for m in [Mode::Not, Mode::Maybe, Mode::AsksIf, Mode::Asks(Role::Time), Mode::Wants(Ref::Town)] {
        seen.push(h(&boar().mode(m)));
    }
    seen.push(h(&boar().on(When::Day(62))));
    let n = seen.len();
    seen.sort_unstable();
    seen.dedup();
    assert_eq!(seen.len(), n);
}

#[test]
fn verb_signatures_are_consistent() {
    for v in Verb::ALL {
        assert_eq!(Verb::from_name(v.name()), Some(v));
        for r in Role::ALL {
            assert!(!v.needs(r) || v.takes(r), "{v:?} {r:?}");
        }
    }
    assert!(Verb::Give.needs(Role::Thing) && Verb::Kill.takes(Role::Place));
    assert!(!Verb::Kill.needs(Role::Agent) && !Verb::Lie.takes(Role::Thing));
}
