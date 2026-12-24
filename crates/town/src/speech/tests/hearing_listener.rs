//! What reaches each listener, and what a listener keeps of it (R5 card B01B). A line is kept only by a listener it
//! reached, who attended to it and heard it clearly; every clause of it is kept in the order said; a refusal has a
//! typed reason. Written without a run: none of these has been run yet.

use super::*;
use crate::hear::{self, Hearing, Why};
use know::Held;
use lingua::concepts::Concept;
use lingua::speech_plan::{LanguageContext, Reading};
use crate::test_tongue::tongue;
use lingua::mcl::{Ent, Message, Node, Role};

/// Wide memory, as the shipped profile has it, so a stock the player says can be held.
fn wide() -> crate::features::Organic {
    crate::features::Organic { native_vocab: true, focus: true, memory: true, wide_memory: true, ..Default::default() }
}

/// A counter with the host at work and the visitor two tiles away, speech organic and memory wide.
fn counter(seed: u64) -> Fix {
    let mut f = at_the_counter(seed);
    f.life.set_organic(wide());
    f
}

/// Whether a message says a thing is none: a negated `Have`, or one counted at zero (as `chain::shortage::stock_claim`
/// reads it).
fn says_none(m: &Message) -> bool {
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return false };
    if *concept != Concept::Have.mcl() {
        return false;
    }
    let theme = roles.iter().find(|(r, _)| *r == Role::Theme).and_then(|(_, id)| m.nodes.get(usize::from(id.0)));
    attrs.negative || matches!(theme, Some(Node::En(Ent::Desc { count: Some(0), .. })))
}

/// Whether a message says a thing is there: a `Have` that is neither negated nor counted at zero.
fn says_some(m: &Message) -> bool {
    matches!(m.nodes.first(), Some(Node::Ev { concept, .. }) if *concept == Concept::Have.mcl()) && !says_none(m)
}

/// What `who` holds of a stock that the visitor told them first-hand.
fn told_stocks(f: &Fix, who: PersonId) -> Vec<Held> {
    f.soc.minds.all_held(who).into_iter()
        .filter(|h| h.teller == Some(f.visitor) && h.evidence == world::Evidence::Told && (says_none(h.claim.message()) || says_some(h.claim.message())))
        .collect()
}

/// What `who` holds that the visitor told them, whatever it is.
fn told(f: &Fix, who: PersonId) -> usize {
    f.soc.minds.all_held(who).iter().filter(|h| h.teller == Some(f.visitor)).count()
}

/// The visitor said a name to `who`.
fn knows_name(f: &Fix, who: PersonId, name: &str) -> bool {
    f.life.chat().facts().of(who, f.visitor).iter().any(|x| x.said.kind == crate::player_facts::Kind::Name && x.said.text == name)
}

/// The deeds the town has booked and the coins of the two at the counter: what an authoritative act would move.
fn books(f: &mut Fix) -> (usize, u32, u32) {
    let (host, visitor) = (f.host, f.visitor);
    (f.life.living().expect("living").ledger.entries().len(), coins_of(f, host), coins_of(f, visitor))
}

fn reach_of(out: &[Delivery], who: PersonId) -> Option<Reach> {
    out.iter().find(|d| d.listener == who).map(|d| d.reach)
}

// --- Every clause is heard, in the order said ------------------------------------------------------------------

#[test]
fn a_shortage_said_after_an_introduction_is_kept_with_the_name() {
    let mut f = counter(1);
    let (host, visitor) = (f.host, f.visitor);
    say_from(&mut f, visitor, "My name is Ada. I have no bread.", Volume::Say, Some(host));
    let stocks = told_stocks(&f, host);
    assert_eq!(stocks.len(), 1, "one telling of the shortage: {:?}", f.life.chat().kept_of(host));
    assert!(says_none(stocks[0].claim.message()), "said as none, not as some");
    assert!(knows_name(&f, host, "Ada"), "the name of the first clause is kept too");
    assert!(matches!(f.life.chat().kept_of(host), Some(Kept::Stored(_))), "{:?}", f.life.chat().kept_of(host));
}

#[test]
fn a_shortage_said_before_an_introduction_is_kept_with_the_name() {
    let mut f = counter(1);
    let (host, visitor) = (f.host, f.visitor);
    say_from(&mut f, visitor, "I have no bread. My name is Ada.", Volume::Say, Some(host));
    let stocks = told_stocks(&f, host);
    assert_eq!(stocks.len(), 1, "one telling of the shortage: {:?}", f.life.chat().kept_of(host));
    assert!(says_none(stocks[0].claim.message()));
    assert!(knows_name(&f, host, "Ada"));
}

#[test]
fn the_order_of_the_clauses_does_not_change_what_is_held() {
    let (mut first, mut second) = (counter(2), counter(2));
    let (host, visitor) = (first.host, first.visitor);
    say_from(&mut first, visitor, "My name is Ada. I have no bread.", Volume::Say, Some(host));
    say_from(&mut second, visitor, "I have no bread. My name is Ada.", Volume::Say, Some(host));
    let claims = |f: &Fix| -> Vec<(bool, u16)> {
        told_stocks(f, host).iter().map(|h| (says_none(h.claim.message()), h.confidence.0)).collect()
    };
    assert_eq!(claims(&first).len(), 1, "the shortage is held when it comes second");
    assert_eq!(claims(&first), claims(&second), "and the same as when it comes first");
}

#[test]
fn the_same_shortage_said_twice_in_one_line_is_held_once() {
    let mut f = counter(1);
    let (host, visitor) = (f.host, f.visitor);
    say_from(&mut f, visitor, "I have no bread. I have no bread.", Volume::Say, Some(host));
    assert_eq!(told_stocks(&f, host).len(), 1, "{:?}", f.life.chat().kept_of(host));
}

// --- A line that asserts nothing holds nothing, and moves nothing ----------------------------------------------

#[test]
fn a_question_a_hypothesis_and_a_fragment_hold_no_shortage_and_move_nothing() {
    // The control: the plain statement is held, so the cases below are not empty for want of a working line.
    let mut f = counter(1);
    let (host, visitor) = (f.host, f.visitor);
    say_from(&mut f, visitor, "I have no bread.", Volume::Say, Some(host));
    assert_eq!(told_stocks(&f, host).len(), 1, "{:?}", f.life.chat().kept_of(host));
    for line in ["Do you have bread?", "If I have no bread, I will leave.", "I will leave if I have no bread.", "No bread.", "Five bags."] {
        let mut f = counter(1);
        let before = books(&mut f);
        say_from(&mut f, visitor, line, Volume::Say, Some(host));
        f.wait(14);
        assert!(told_stocks(&f, host).is_empty(), "{line}: {:?}", f.life.chat().kept_of(host));
        assert_eq!(books(&mut f), before, "{line}: nothing is booked or paid");
    }
}

#[test]
fn a_quoted_shortage_is_not_the_speakers_own() {
    let mut f = counter(1);
    let (other, name) = met_pair(&mut f);
    let (host, visitor) = (f.host, f.visitor);
    let before = books(&mut f);
    say_from(&mut f, visitor, &format!("{name} says I have no bread."), Volume::Say, Some(host));
    f.wait(14);
    let held = f.soc.minds.all_held(host);
    assert!(held.iter().all(|h| !(h.teller == Some(visitor) && h.evidence == world::Evidence::Told && says_none(h.claim.message()))),
        "a first-hand telling of the shortage was made of a quote");
    // What of it is kept is hearsay, through the one quoted, never the visitor's own word.
    assert!(held.iter().filter(|h| h.teller == Some(visitor) && says_none(h.claim.message())).all(|h| h.evidence == world::Evidence::Hearsay && h.via == Some(other)));
    assert_eq!(books(&mut f), before);
}

#[test]
fn the_reasons_a_line_is_refused_are_typed_and_agree_with_the_codes() {
    for (i, why) in Why::ALL.iter().enumerate() {
        assert_eq!(why.code(), hear::REASONS[i], "{why:?}");
    }
    let known = |n: &str| match n {
        "Bran" => Some(PersonId(1)),
        "Ilse" => Some(PersonId(2)),
        _ => None,
    };
    let at = |now| Hearing { listener: PersonId(0), speaker: PersonId(9), trust: 0, now, known: &known, places: &[], likely: None };
    let read = |text: &str| -> Reading { tongue().analyze(text, &LanguageContext::everything()).readings.into_iter().next().expect("a reading") };
    let day = GameTime(10 * GameTime::DAY);
    let why = |text: &str, now| hear::normalise_line(&read(text), &at(now), true, 100).expect_err(text);
    // A question asserts nothing; the reason is the act.
    assert_eq!(why("Do you have bread?", day).why, Why::Act);
    // A name the listener has not met stands for no one.
    assert_eq!(why("Bran gave Mira the bread.", day).why, Why::Name);
    // Yesterday of the first day is no day.
    assert_eq!(why("Bran gave Ilse the bread yesterday.", GameTime(0)).why, Why::Time);
    // The code the older callers read is the type's.
    assert_eq!(why("Do you have bread?", day).reason, Why::Act.code());
    // And a line that is kept names no reason.
    assert!(hear::normalise_line(&read("Bran gave Ilse the bread."), &at(day), true, 100).is_ok());
}

#[test]
fn a_negation_never_turns_into_its_opposite_on_the_way() {
    // The words said are the only ones that reach: said with "no", held as none; said without, held as some; and a line
    // that lost words on the way is not kept, so a lost "no" is never read as a stock the speaker has.
    let held_after = |line: &str| {
        let mut f = counter(1);
        let (host, visitor) = (f.host, f.visitor);
        say_from(&mut f, visitor, line, Volume::Say, Some(host));
        told_stocks(&f, host).iter().map(|h| says_none(h.claim.message())).collect::<Vec<bool>>()
    };
    assert_eq!(held_after("I have no bread."), vec![true]);
    assert_eq!(held_after("I have bread."), vec![false]);
    let mut blurred = 0;
    for seed in 1..=2u64 {
        for d in 3..=9 {
            let mut f = counter(seed);
            let (host, visitor) = (f.host, f.visitor);
            let at = f.host_stand().tile;
            f.place_visitor(Some(f.inn), Some(Pos::new(at.x + d, at.y)));
            let out = say_from(&mut f, visitor, "I have no bread.", Volume::Say, Some(host));
            let heard = out.iter().find(|x| x.listener == host).map(|x| x.heard.clone()).unwrap_or_default();
            let lost = !heard.is_empty() && heard != "I have no bread.";
            blurred += u32::from(lost);
            assert!(f.soc.minds.all_held(host).iter().all(|h| h.teller != Some(visitor) || !says_some(h.claim.message())), "{heard:?}");
            if lost {
                assert_eq!(told(&f, host), 0, "a line that lost words is not kept: {heard:?}");
            }
        }
    }
    assert!(blurred > 0, "some distance loses words of the line");
}

// --- Who is reached --------------------------------------------------------------------------------------------

#[test]
fn a_line_said_out_of_earshot_reaches_no_one_and_the_clerk_beside_hears_it() {
    let (near, far) = (1, 9);
    for (d, reached) in [(near, true), (far, false)] {
        let mut f = counter(1);
        let (host, visitor) = (f.host, f.visitor);
        let at = f.host_stand().tile;
        f.place_visitor(Some(f.inn), Some(Pos::new(at.x + d, at.y)));
        let out = say_from(&mut f, visitor, "I have no bread.", Volume::Say, Some(host));
        let reach = reach_of(&out, host);
        assert_eq!(reach != Some(Reach::OutOfRange), reached, "distance {d}: {reach:?}");
        assert_eq!(told_stocks(&f, host).len(), usize::from(reached), "distance {d}: {:?}", f.life.chat().kept_of(host));
        if !reached {
            assert_eq!(f.life.chat().kept_of(host), None);
        }
    }
}

#[test]
fn a_whisper_is_kept_only_by_the_one_it_is_for_and_only_within_two_tiles() {
    let mut f = counter(1);
    let (other, _) = met_pair(&mut f);
    let (host, visitor) = (f.host, f.visitor);
    // For someone else: the host does not catch it, however near.
    let out = say_from(&mut f, visitor, "I have no bread.", Volume::Whisper, Some(other));
    assert_eq!(reach_of(&out, host), Some(Reach::OutOfRange), "{out:?}");
    assert!(told_stocks(&f, host).is_empty());
    // For the host, from a tile away: kept. From five tiles away: not.
    for (d, reached) in [(1, true), (5, false)] {
        let mut f = counter(1);
        let at = f.host_stand().tile;
        f.place_visitor(Some(f.inn), Some(Pos::new(at.x + d, at.y)));
        let out = say_from(&mut f, visitor, "I have no bread.", Volume::Whisper, Some(host));
        assert_eq!(reach_of(&out, host) != Some(Reach::OutOfRange), reached, "{d}: {out:?}");
        assert_eq!(told_stocks(&f, host).len(), usize::from(reached), "{d}: {:?}", f.life.chat().kept_of(host));
    }
}

#[test]
fn a_sleeper_hears_nothing_the_visitor_says() {
    let mut f = counter(1);
    let visitor = f.visitor;
    let mut sleeper = None;
    for _ in 0..(36 * 60) {
        f.sim.advance(60);
        sleeper = resident_stands(&f.sim).into_iter()
            .find(|s| s.place.is_some() && f.sim.bodies()[s.who.index()].activity == world::Activity::Sleep);
        if sleeper.is_some() {
            break;
        }
    }
    let sleeper = sleeper.expect("someone sleeps within a day and a half");
    f.life.set_visitors(vec![Stand { who: visitor, place: sleeper.place, tile: sleeper.tile }], 0);
    let out = say_from(&mut f, visitor, "I have no bread.", Volume::Say, Some(sleeper.who));
    assert_eq!(f.sim.bodies()[sleeper.who.index()].activity, world::Activity::Sleep, "still asleep");
    assert_eq!(reach_of(&out, sleeper.who), Some(Reach::Ignored), "{out:?}");
    assert_eq!(told(&f, sleeper.who), 0);
    assert!(f.life.chat().facts().of(sleeper.who, visitor).is_empty());
}

#[test]
fn a_bystander_who_was_not_spoken_to_holds_nothing_of_a_line_said_to_another() {
    let (mut tried, mut controlled) = (0, 0);
    for seed in 1..=4u64 {
        let mut f = Fix::seeded(seed);
        f.life.set_speech_mode(SpeechMode::Organic);
        f.life.set_organic(wide());
        let near = crowd_at(&mut f, 2, true);
        let (a, b) = (*near.last().expect("a resident"), near[0]);
        if a == b {
            continue;
        }
        tried += 1;
        let visitor = f.visitor;
        say_from(&mut f, visitor, "I have no bread.", Volume::Say, Some(a));
        assert_eq!(told(&f, b), 0, "seed {seed}: a bystander not spoken to holds nothing the visitor told");
        controlled += usize::from(!told_stocks(&f, a).is_empty());
    }
    assert!(tried > 0, "some seed has two residents near one another");
    assert!(controlled > 0, "the one spoken to held it in at least one of {tried}");
}
