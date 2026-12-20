//! Style (tone, wits, tension) dresses a plan and never changes it (packet A05): the act's claim keeps its
//! participants and its quantity, no stranger is named, and no deed is added. Each case is read at the
//! same seed, speaker, listener and day.

use super::*;
use kernel::PlaceId;
use know::claim::build::deed;
use world::{beast, Feeling, Stuff, Who};

struct N;
const P: [&str; 8] = ["Tom", "Anna", "Edda", "Boris", "Mira", "Joss", "Olga", "Finn"];
impl Namer for N {
    fn person(&self, id: PersonId) -> String { P[id.index() % 8].into() }
    fn place(&self, _: PlaceId) -> String { "the mill".into() }
    fn kind(&self, k: u8) -> String { world::kind_word(k).into() }
    fn beast(&self, b: u8) -> String { beast::word(b).into() }
    fn item(&self, i: u8) -> String { ["knife", "bread"][i as usize % 2].into() }
    fn feeling(&self, f: u8) -> String { Feeling::from_code(f).word().into() }
}

const TONES: [Tone; 4] = [Tone::Plain, Tone::Warm, Tone::Firm, Tone::Sly];
const SPEAKER: PersonId = PersonId(0);
const LISTENER: PersonId = PersonId(1);

fn speaker(wits: u8, tense: bool) -> Speaker {
    let mut tension = Tension::default();
    if tense {
        tension.anxiety = Unit::ONE;
    }
    Speaker { id: SPEAKER, wits, warmth: 5, tension }
}

fn utterance(act: Act, tone: Tone, claim: Option<Claim>) -> Utterance {
    Utterance { act, tone, claim, evidence: Some(Evidence::Witnessed), source: None, confidence: Unit::ONE, about: Some(PersonId(3)) }
}

/// The people of the cast named in a line, in alphabetical order of the cast list.
fn names_in(line: &str) -> Vec<&'static str> {
    let words: Vec<&str> = line.split(|c: char| !c.is_alphanumeric()).collect();
    P.iter().copied().filter(|name| words.contains(name)).collect()
}

/// How many times a line says the quantity five, in words or in digits.
fn fives(line: &str) -> usize {
    line.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| matches!(*w, "five" | "5")).count()
}

#[test]
fn tone_wits_and_tension_name_the_same_people_and_no_stranger() {
    // Boris is helped by the listener (Anna, "you"); the speaker (Tom, "I") is never named.
    let claim = deed("Aid", LISTENER, Who::Person(PersonId(3)), Stuff::None, PlaceId(0), 8);
    for act in Act::ALL {
        for wits in [2, 5, 9] {
            for tense in [false, true] {
                for seed in 0..4 {
                    for tone in TONES {
                        let line = say(&utterance(act, tone, Some(claim.clone())), &speaker(wits, tense), LISTENER, 10, &N, seed);
                        assert!(names_in(&line).contains(&"Boris"), "{act:?} {tone:?} wits {wits}: {line}");
                        assert!(!names_in(&line).iter().any(|n| matches!(*n, "Tom" | "Anna")), "{act:?} {tone:?}: {line}");
                        assert_eq!(names_in(&line), ["Boris"], "a stranger was named: {line}");
                    }
                }
            }
        }
    }
}

#[test]
fn a_tone_keeps_the_quantity_and_the_people_of_the_same_plain_line() {
    let claim = Claim::event("Owe").agent(Who::Person(PersonId(3))).patient(Who::Person(PersonId(2))).thing(Stuff::Coins(5));
    for wits in [2, 5, 9] {
        for seed in 0..6 {
            let plain = say(&utterance(Act::Tell, Tone::Plain, Some(claim.clone())), &speaker(wits, false), LISTENER, 10, &N, seed);
            for tone in TONES {
                let line = say(&utterance(Act::Tell, tone, Some(claim.clone())), &speaker(wits, false), LISTENER, 10, &N, seed);
                assert_eq!(fives(&line), fives(&plain), "{tone:?} wits {wits} seed {seed}: {plain} / {line}");
                assert_eq!(names_in(&line), names_in(&plain), "{tone:?} wits {wits} seed {seed}: {plain} / {line}");
            }
        }
    }
}

#[test]
fn a_tone_adds_no_deed_to_an_act_without_a_claim() {
    // Greetings and leave-takings carry no claim: no tone may bring a person or a quantity into them.
    for act in [Act::Greet, Act::TakeLeave] {
        for tone in TONES {
            for wits in [2, 5, 9] {
                let line = say(&utterance(act, tone, None), &speaker(wits, false), LISTENER, 10, &N, 3);
                assert!(!names_in(&line).iter().any(|n| matches!(*n, "Edda" | "Boris" | "Mira" | "Joss" | "Olga" | "Finn")), "{act:?} {tone:?}: {line}");
                assert_eq!(fives(&line), 0, "{line}");
            }
        }
    }
}

#[test]
fn the_same_style_and_seed_give_the_same_line() {
    let claim = deed("Aid", LISTENER, Who::Person(PersonId(3)), Stuff::None, PlaceId(0), 8);
    for tone in TONES {
        for tense in [false, true] {
            let f = utterance(Act::Warn, tone, Some(claim.clone()));
            assert_eq!(say(&f, &speaker(5, tense), LISTENER, 10, &N, 9), say(&f, &speaker(5, tense), LISTENER, 10, &N, 9));
        }
    }
}
