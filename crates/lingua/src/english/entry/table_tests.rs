//! The generated tables keep their sizes and the fields of known words (written, not run: lane H2 of the lingua-graph batch).

use super::*;
use crate::english::frames::{self, Comp, VerbClass};
use crate::english::morph::Cat;
use crate::mcl::{Concept, Role};

#[test]
fn table_lengths_are_1028_entries_and_298_valencies() {
    assert_eq!(ENTRIES.len(), 1028);
    assert_eq!(frames::VALENCY.len(), 298);
}

#[test]
fn known_noun_person_keeps_its_concept_and_irregular_plural() {
    let person = ENTRIES.iter().find(|e| e.lemma == "person" && e.cat == Cat::Noun).expect("person is a noun");
    assert_eq!(person.concept, Some(Concept(62)));
    assert_eq!(person.irregular, Some(&["people", "persons"][..]));
    assert_eq!((person.class, person.register, person.level), (None, Register::Neutral, Level::A1));
}

#[test]
fn known_verb_wish_keeps_its_note_level_and_missing_concept() {
    let wish = ENTRIES.iter().find(|e| e.lemma == "wish" && e.cat == Cat::Verb).expect("wish is a verb");
    assert_eq!((wish.concept, wish.irregular, wish.class), (None, None, None));
    assert_eq!((wish.register, wish.level), (Register::Neutral, Level::B2));
}

#[test]
fn known_valency_give_keeps_its_class_and_first_pattern() {
    let give = frames::valency("give").expect("give has a valency");
    assert_eq!(give.class, VerbClass::Transfer);
    assert_eq!(give.patterns.len(), 4);
    assert_eq!(give.patterns[0].comps, &[Comp::Np, Comp::Np2][..]);
    assert_eq!(give.patterns[0].roles, &[Role::Recipient, Role::Theme][..]);
}
