//! Cultural variants across a save and its replay (packet B07C): the state is rebuilt from the recorded inputs, before and
//! after a transfer, and the next choices and digests are the same; the old mode holds none; a save from another engine
//! is refused by name.

use std::sync::OnceLock;

use kernel::{Hash64, PersonId};
use town::features::Organic;
use town::variants::{Variant, Variants, DOMAINS};

use super::*;
use crate::save::codec::Save;
use crate::save::replay::resume;
use crate::save::{Session, ENGINE};

fn organic_options() -> Options {
    let mut o = opts("rules", "off", false, true);
    o.living = true;
    o.speech = true;
    o.features.organic = Organic::parse("turns,native-vocab,focus,repair,ladder,grammar,intent,synonyms").unwrap();
    o
}

fn digest_of(v: &Variants) -> u64 {
    let mut h = Hash64::new();
    v.hash_into(&mut h);
    h.finish()
}

/// What a run holds of the variants that a replay must reproduce: their digest, what everyone would choose next in each
/// domain for a few draws, and the town's own hash.
#[derive(Debug, PartialEq, Eq)]
struct Look {
    variants: u64,
    choices: Vec<(u32, Variant)>,
    town: u64,
}

fn look(s: &Session) -> Look {
    let variants = s.town.life.chat().variants();
    let mut choices = Vec::new();
    for i in 0..s.town.sim.world().people.len() as u32 {
        for d in DOMAINS {
            for draw in 0..4u64 {
                choices.push((i, variants.choose(PersonId(i), d, 0x9E37 * (draw + 1))));
            }
        }
    }
    Look { variants: digest_of(variants), choices, town: s.town.hash() }
}

/// A fresh run with the inputs due by `until`, advanced to `until`.
fn run_to(p: &world::Params, o: &Options, inputs: &[Cmd], until: u64) -> Session {
    let mut s = Session::new(p, o, false).unwrap();
    for c in inputs.iter().filter(|c| c.due() <= until) {
        s.input(c.clone());
    }
    s.advance_to(until);
    s
}

/// Saves the run at `when`, rebuilds it from the text, and checks that the rebuilt run looks the same, then that both reach
/// the same look at `end` once the inputs after `when` are given.
/// `straight` holds the look of the uninterrupted run at `end`, made once for all the cuts that are compared with it.
fn resumed_matches(p: &world::Params, o: &Options, inputs: &[Cmd], when: u64, end: u64, straight: &OnceLock<Look>) {
    let at_when = run_to(p, o, inputs, when);
    let saved = Save::decode(&at_when.save().encode()).unwrap();
    let mut rebuilt = resume(&saved, false).unwrap();
    assert_eq!(look(&rebuilt), look(&at_when), "the rebuilt run at {when}");
    for c in inputs.iter().filter(|c| c.due() > when) {
        rebuilt.input(c.clone());
    }
    rebuilt.advance_to(end);
    assert_eq!(&look(&rebuilt), straight.get_or_init(|| look(&run_to(p, o, inputs, end))), "after {when}, at {end}");
}

#[test]
fn with_speech_off_the_variants_stay_off_across_a_save() {
    let o = opts("rules", "off", false, true);
    let p = params(2, Scenario::Town);
    let start = at(0, 12, 0, 0);
    let inputs = vec![say(start, None, "Hello"), say(start + 40, None, "Good day.")];
    for when in [start - 1, start + 20] {
        let s = run_to(&p, &o, &inputs, when);
        assert!(!s.town.life.chat().variants().is_on(), "the old mode starts none");
        assert_eq!(digest_of(s.town.life.chat().variants()), digest_of(&Variants::off()), "and hashes none");
        resumed_matches(&p, &o, &inputs, when, start + 120, &OnceLock::new());
    }
}

#[test]
fn a_save_from_another_engine_or_with_its_inputs_altered_is_refused_and_says_why() {
    let o = organic_options();
    let p = params(1, Scenario::Town);
    let start = at(0, 12, 0, 0);
    let inputs = vec![say(start, None, "Hello")];
    let s = run_to(&p, &o, &inputs, start + 20);
    let saved = Save::decode(&s.save().encode()).unwrap();
    let mut other = saved.clone();
    other.engine = "headless-0".to_string();
    assert_ne!(other.engine, ENGINE);
    let mut state = saved.clone();
    state.state ^= 1;
    let mut dropped = saved.clone();
    dropped.inputs.clear();
    // The save and its three alterations are resumed on their own, all at once (decision 309).
    let errors = golden::par(vec![saved, other, state, dropped], |save| resume(&save, false).err());
    assert!(errors[0].is_none(), "the unaltered save resumes");
    let err = errors[1].as_ref().expect("another engine is refused");
    assert!(err.contains("incompatible engine version"), "{err}");
    let err = errors[2].as_ref().expect("a state that is not reached is refused");
    assert!(err.contains("state hash mismatch"), "{err}");
    assert!(errors[3].is_some(), "inputs removed: the run does not reach the saved state");
}

mod slow {
    use super::*;

    #[test]
    fn a_run_rebuilt_from_its_inputs_before_and_after_a_transfer_chooses_and_digests_alike() {
        let o = organic_options();
        let mut found = 0;
        for seed in 1..=12u64 {
            for (h, m) in [(7, 30), (12, 0), (19, 30)] {
                let p = params(seed, Scenario::Town);
                let start = at(0, h, m, 0);
                let mut look_around = Session::new(&p, &o, false).unwrap();
                look_around.advance_to(start);
                let tavern = look_around.town.sim.world().places.iter().find(|p| p.kind == world::PlaceKind::Tavern).map(|p| p.id);
                let Some(who) = look_around.town.sim.bodies().iter().position(|b| b.inside().is_some() && b.inside() == tavern) else { continue };
                let name = look_around.town.sim.world().people[who].name.clone();
                let inputs = vec![say(start, Some(&name), "Hello"), say(start + 40, Some(&name), "Good day.")];
                // The first second at which someone's customs differ from what they were before the line: a transfer.
                let mut probe = Session::new(&p, &o, false).unwrap();
                probe.advance_to(start - 1);
                let before = digest_of(probe.town.life.chat().variants());
                probe.input(inputs[0].clone());
                let Some(moved) = (start..start + 30).find(|t| {
                    probe.advance_to(*t);
                    digest_of(probe.town.life.chat().variants()) != before
                }) else { continue };
                found += 1;
                let end = start + 120;
                // The uninterrupted run and the two cuts are independent and are made at once (decision 309).
                let straight = OnceLock::new();
                golden::par(vec![None, Some(moved - 1), Some(moved)], |cut| match cut {
                    None => {
                        straight.get_or_init(|| look(&run_to(&p, &o, &inputs, end)));
                    }
                    Some(when) => resumed_matches(&p, &o, &inputs, when, end, &straight),
                });
            }
            if found >= 2 {
                return;
            }
        }
        panic!("no seed and moment found where a line moved someone's customs ({found} found)");
    }
}
