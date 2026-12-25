use know::fx::GistForms;
use super::*;
use crate::journal::Journal;
use kernel::Unit;
use know::{Heard, Told};
use world::social::{asks_feeling, deed};
use know::fx::Belief;
use world::{beast, Evidence, Params, Who, Stuff, Moment, Site};

const DEMO: Params = Params { seed: 2, size: 44, people: 16, scenario: world::Scenario::Town, tile_cm: world::TILE_CM, tempo: world::Tempo::DEFAULT };

fn noon() -> Game {
    let mut g = Game::start(&DEMO, Journal::on("test"));
    g.sim.advance(6 * 3600);
    g.prejot();
    g
}

/// Journal lines so far that are keys.
fn key_lines(g: &Game) -> Vec<String> {
    g.journal.lines_from(0).iter().filter(|l| l.contains("KEY")).cloned().collect()
}

/// Letters typed in the free line are not world keys: the journal writes none of them, nor the Enter that sends.
#[test]
fn a_typed_line_writes_no_walking_keys() {
    let mut g = noon();
    g.enable_living();
    g.open_line();
    assert!(g.typing());
    let before = key_lines(&g).len();
    for k in [Key::WalkUp, Key::Act, Key::WalkLeft, Key::Talk, Key::Up, Key::Page(6), Key::Confirm] {
        g.key(k, true);
        g.key(k, false);
    }
    g.typed('h');
    g.typed('i');
    assert_eq!(key_lines(&g).len(), before, "{:?}", key_lines(&g));
    assert!(!key_lines(&g).iter().any(|l| l.contains("on:walk") && l.contains("pick:")), "no pick while typing");
}

/// The two last pages have their own words.
#[test]
fn the_last_two_pages_are_told_apart() {
    assert_eq!(key_word(Key::Page(5)), "Page:5");
    assert_eq!(key_word(Key::Page(6)), "Page:6");
}

/// Frames the game writes about: deeds whole and blurred, a feeling, a question, a lie.
fn set(me: PersonId, other: PersonId) -> Vec<Gist> {
    let place = kernel::PlaceId(2);
    let mut out = vec![
        deed("Kill", me, Who::Beast(beast::BOAR), Stuff::None, place, 3),
        deed("Give", me, Who::Person(other), Stuff::Item(world::items::Item::Meat as u8), place, 4),
        deed("Insult", other, Who::Person(me), Stuff::None, place, 5),
        asks_feeling(me, other),
        Gist::new("Lie").agent(Who::Person(other)).patient(Who::Person(me)).on(Moment::Day(2)),
        Gist::new("Ruin").agent(Who::Beast(beast::BOAR)).thing(Stuff::Fields).on(Moment::Day(6)),
    ];
    let blurred: Vec<Gist> = out.iter().take(3).map(|f| Gist { place: Site::Unknown, ..*f }).collect();
    out.extend(blurred);
    out
}

fn told(heard: Heard, claim: Gist) -> Told {
    let b = Belief { claim, confidence: Unit::from_percent(60), evidence: Evidence::Told, teller: None, via: None, hops: 1, acquired: kernel::GameTime(0), worn: 0 };
    Told { heard, new_belief: matches!(heard, Heard::New | Heard::Doubted), contradicted: matches!(heard, Heard::Doubted | Heard::Refuted { .. }).then_some(b.into()) }
}

/// Each twin writes what its frame form writes: the same lines, the same sources, the same
/// deeds, over deeds whole and blurred, with beliefs held and not held.
#[test]
fn each_twin_equals_its_frame_form() {
    let mut old = noon();
    let mut new = noon();
    let (a, b) = (PersonId(1), PersonId(2));
    let fs = set(a, b);
    for (i, f) in fs.iter().enumerate() {
        let c = claim_of(f);
        assert_eq!(old.said(f), new.said_claim(&c));
        if i % 2 == 0 {
            for g in [&mut old, &mut new] {
                let belief = Belief { claim: *f, confidence: Unit::from_percent(80), evidence: Evidence::Witnessed, teller: None, via: None, hops: 0, acquired: g.sim.now(), worn: 0 };
                g.soc.minds.learn(b, belief);
            }
        }
        let (e1, e2) = (old.jot_deed(Some(f), "at:1,1", None), new.jot_deed_claim(Some(&c), "at:1,1", None));
        assert_eq!(e1, e2);
        assert_eq!(old.jot_deed(None, "plain", e1), new.jot_deed_claim(None, "plain", e2));
        assert_eq!(old.deed_event(f), new.deed_event_claim(&c));
        for h in [Heard::New, Heard::Known, Heard::Doubted, Heard::Refuted { liar: a }] {
            let t = told(h, *f);
            assert_eq!(old.jot_tell(a, b, f, t.clone(), e1), new.jot_tell_claim(a, b, &c, t.clone(), e2));
        }
        assert_eq!(old.jot_learnt(a, f, "from:board", &[e1]), new.jot_learnt_claim(a, &c, "from:board", &[e2]));
        assert_eq!(old.jot_learnt(b, f, "saw", &[e1]), new.jot_learnt_claim(b, &c, "saw", &[e2]));
        old.jot_rumour(f, 2, 10, 12, e1);
        new.jot_rumour_claim(&c, 2, 10, 12, e2);
        let held = fs[(i + 1) % fs.len()];
        assert_eq!(old.jot_refuted(a, f, b, Some(held), e1), new.jot_refuted_claim(a, &c, b, Some(&claim_of(&held)), e2));
        assert_eq!(old.jot_refuted(a, f, b, None, e1), new.jot_refuted_claim(a, &c, b, None, e2));
        let w = know::Witnessed { event: None, seen: vec![a, b], newly: vec![b], took: vec![claim_of(f), claim_of(&fs[(i + 2) % fs.len()])] };
        assert_eq!(old.jot_seen(e1, &w), new.jot_seen(e2, &w));
        assert_eq!(old.journal.deeds, new.journal.deeds);
    }
    assert_eq!(old.journal.lines_from(0), new.journal.lines_from(0));
    assert!(old.journal.lines_from(0).len() > 100);
}
