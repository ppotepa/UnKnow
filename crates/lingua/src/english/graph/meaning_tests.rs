//! Tests of the choice among the candidates of a clause (round R2): candidates that differ in meaning are a conflict, and
//! the wording of the line chooses only among candidates that say the same. Written by reading the source; not compiled
//! or run.

use super::*;

fn have(tense: &str) -> Message {
    Message::parse(&format!("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Have agent:n1 theme:n2 t:{tense} | n1 En speaker | n2 En D Bread"))
        .expect("a message")
}

fn frame() -> Frame {
    Frame { tense: None, aspect: None, modality: mcl::Modality::None, act: None, message: None }
}

#[test]
fn candidates_that_differ_in_meaning_are_a_conflict_and_never_the_first() {
    let cands = vec![(have("past"), frame()), (have("fut"), frame())];
    assert_eq!(choose(&cands, "I had bread.", true), Choice::Conflict);
    // the older route took the first, or the one the composer words as the line
    assert_eq!(choose(&cands, "I had bread.", false), Choice::One(0));
}

#[test]
fn candidates_that_say_the_same_are_not_a_conflict_and_the_wording_picks_among_them() {
    let cands = vec![(have("past"), frame()), (have("past"), Frame { aspect: Some(mcl::Aspect::Done), ..frame() })];
    let picked = choose(&cands, "I had bread.", true);
    assert!(matches!(picked, Choice::One(_)), "{picked:?}");
    assert_eq!(choose(&[], "I had bread.", true), Choice::Nothing);
}

#[test]
fn a_single_candidate_is_chosen_whatever_the_switch() {
    let cands = vec![(have("now"), frame())];
    assert_eq!(choose(&cands, "I have bread.", true), Choice::One(0));
    assert_eq!(choose(&cands, "I have bread.", false), Choice::One(0));
}

#[test]
fn an_agreement_is_broken_with_an_optional_modal_and_not_with_an_auxiliary_rule() {
    use super::super::{classes::classify, noted::run, tokens, with_grammar};
    // The agreements the chart's best parse of each construction breaks, by construction name.
    let broken = |line: &str, name: &str| {
        with_grammar(|g| {
            let words = classify(line);
            let out = run(g, line, &words).outcome.clone();
            out.parses.iter().any(|p| g.constructions()[p.construction].name == name && !grammar::broken(g, p, &tokens(g, &words)).is_empty())
        })
        .expect("the grammar")
    };
    // No modal: the verb is compared with the subject; with a modal, the modal is.
    assert!(broken("I wants to go home.", "to-infinitive-statement"));
    assert!(!broken("I want to go home.", "to-infinitive-statement"));
    assert!(!broken("I will wants to go home.", "to-infinitive-statement"));
    // An auxiliary read through a rule is not compared, as before.
    assert!(!broken("Does he wants to go home?", "to-infinitive-question"));
    assert!(broken("Today I wants bread.", "fronted-time-statement"));
    assert!(!broken("Today I want bread.", "fronted-time-statement"));
}
