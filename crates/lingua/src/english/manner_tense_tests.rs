//! A short manner may drop words the listener can supply, never the tense: a past or modal statement keeps its verb.

use crate::english::compose::{compose_in, Style};
use crate::english::manner::WHOLE;
use crate::english::plan::{Arg, Case, Clause, ClauseType, Det, Function, Modal, NounGroup, NounHead, Number, Person, Pronoun, Tense, VerbGroup};
use crate::mcl::Manner;

const ON: Style = Style { contract: true };
const SHORT: Manner = Manner { brevity: 2, ..WHOLE };

fn pronoun(person: Person) -> Arg {
    Arg::Noun(NounGroup {
        det: Det::None,
        adjectives: Vec::new(),
        head: NounHead::Pronoun(Pronoun { person, number: Number::Singular, case: Case::Subject, sex: Some(false) }),
        number: Number::Singular,
        quantity: None,
        of: None,
        relative: None,
        and: None,
    })
}

fn state(subject: Person, lemma: &'static str, adjective: &'static str, tense: Tense, modal: Option<Modal>) -> Clause {
    Clause {
        kind: ClauseType::Statement,
        verb: VerbGroup { lemma, tense, perfect: false, progressive: false, passive: false, modal, negative: false },
        args: vec![(Function::Subject, pronoun(subject)), (Function::Complement, Arg::Adj(adjective))],
        adjuncts: Vec::new(),
        joined: Vec::new(),
    }
}

#[test]
fn a_short_statement_in_the_past_keeps_its_verb_while_the_same_in_the_present_is_clipped() {
    // the present controls: the clip still works, so the contrast below is the tense and nothing else
    let present = state(Person::First, "be", "hungry", Tense::Present, None);
    assert_eq!(compose_in(&present, ON, SHORT).unwrap(), "Hungry.");
    let she_present = state(Person::Third, "be", "ready", Tense::Present, None);
    assert_eq!(compose_in(&she_present, ON, SHORT).unwrap(), "She ready.");

    let past = state(Person::First, "be", "hungry", Tense::Past, None);
    assert_eq!(compose_in(&past, ON, SHORT).unwrap(), compose_in(&past, ON, WHOLE).unwrap());
    assert!(compose_in(&past, ON, SHORT).unwrap().contains("was"), "the past is said");
    let she_past = state(Person::Third, "be", "ready", Tense::Past, None);
    assert_eq!(compose_in(&she_past, ON, SHORT).unwrap(), compose_in(&she_past, ON, WHOLE).unwrap());
    let felt = state(Person::First, "feel", "calm", Tense::Past, None);
    assert_eq!(compose_in(&felt, ON, SHORT).unwrap(), compose_in(&felt, ON, WHOLE).unwrap());
}
