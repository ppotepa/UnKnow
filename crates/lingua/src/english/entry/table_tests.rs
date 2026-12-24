//! The generated tables keep their sizes and the fields of known words, and the verb overlay of `languages/en/lexicon/overlay.ron`
//! (built into `VERB_OVERLAY`) serves its concepts and nothing else. The refusals of a bad row are build.rs panics with
//! file and line; no test here can run them. Written, not run: lane H2 of the lingua-graph batch, round R2.

use super::*;
use crate::english::adapt::reading_to_mcl;
use crate::english::compose::Style;
use crate::english::constructions::{nobody, say, Who};
use crate::english::frames::{self, Comp, VerbClass};
use crate::english::morph::Cat;
use crate::english::{Engine, LanguageContext, LanguageEngine};
use crate::mcl::{legend, Concept, Ent, Message, Role};

#[test]
fn table_lengths_are_the_counts_the_compiler_gives() {
    assert_eq!(ENTRIES.len(), ENTRY_COUNT);
    assert_eq!(frames::VALENCY.len(), frames::VALENCY_COUNT);
}

#[test]
fn known_noun_person_keeps_its_concept_and_irregular_plural() {
    let person = ENTRIES.iter().find(|e| e.lemma == "person" && e.cat == Cat::Noun).expect("person is a noun");
    assert_eq!(person.concept, Some(Concept(62)));
    assert_eq!(person.irregular, Some(&["people", "persons"][..]));
    assert_eq!((person.class, person.register, person.level), (None, Register::Neutral, Level::A1));
}

#[test]
fn known_verb_wish_keeps_its_note_level_and_the_concept_of_wanting() {
    let wish = ENTRIES.iter().find(|e| e.lemma == "wish" && e.cat == Cat::Verb).expect("wish is a verb");
    assert_eq!(wish.concept.map(|c| format!("{c:?}")), ENTRIES.iter().find(|e| e.lemma == "want" && e.cat == Cat::Verb).and_then(|e| e.concept).map(|c| format!("{c:?}")));
    assert_eq!((wish.irregular, wish.class), (None, None));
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

#[test]
fn the_verb_file_gives_hand_the_event_of_give_and_the_table_stays_as_written() {
    let give = legend::concept("Give").expect("Give is an event of the legend");
    // the table has the verb with no concept; the lexicon asks `entries_for`, which has the overlay's entry in its place
    let table = ENTRIES.iter().find(|e| e.lemma == "hand" && e.cat == Cat::Verb).expect("hand is a verb of the table");
    assert_eq!(table.concept, None);
    let hand: Vec<_> = entries_for("hand").filter(|e| e.cat == Cat::Verb).collect();
    assert_eq!(hand.len(), 1, "one entry for the verb, not two");
    assert_eq!((hand[0].concept, hand[0].class, hand[0].irregular), (Some(give), table.class, table.irregular));
    // a verb the file does not name is as it was
    let find = entries_for("find").find(|e| e.cat == Cat::Verb).expect("a verb");
    assert_eq!(find.concept, ENTRIES.iter().find(|e| e.lemma == "find" && e.cat == Cat::Verb).and_then(|e| e.concept));
}

#[test]
fn every_overlay_row_is_a_verb_of_the_table_with_no_concept_and_a_valency() {
    assert!(!VERB_OVERLAY.is_empty(), "the shipped file has a row");
    for o in &VERB_OVERLAY {
        let base: Vec<&Entry> = ENTRIES.iter().filter(|e| e.lemma == o.lemma && e.cat == Cat::Verb).collect();
        assert_eq!(base.len(), 1, "{}: one verb of the table", o.lemma);
        assert_eq!(base[0].concept, None, "{}: the table gives no concept", o.lemma);
        assert!(frames::valency(o.lemma).is_some(), "{}: a valency", o.lemma);
        assert!(o.concept.is_some(), "{}: the overlay names a concept", o.lemma);
    }
}

#[test]
fn the_overlay_changes_only_the_concept_and_the_roles_of_the_valency_fit_the_event() {
    for o in &VERB_OVERLAY {
        // every entry served for the lemma: the table's, with the verb's concept changed to the overlay's
        let served: Vec<&Entry> = entries_for(o.lemma).collect();
        let table: Vec<&Entry> = ENTRIES.iter().filter(|e| e.lemma == o.lemma).collect();
        assert_eq!(served.len(), table.len(), "{}: an entry is added or shadowed", o.lemma);
        for (s, t) in served.iter().zip(table.iter()) {
            let want = if t.cat == Cat::Verb { Entry { concept: o.concept, ..**t } } else { **t };
            assert_eq!(**s, want, "{}: the entry of {:?}", o.lemma, t.cat);
        }
        let sig = legend::signature(o.concept.expect("an overlay row names a concept"));
        let valency = frames::valency(o.lemma).expect("an overlay row has a valency");
        for pattern in valency.patterns {
            for role in pattern.roles {
                let allowed = matches!(role, Role::Place | Role::Time) || sig.may.contains(role) || sig.needs.iter().any(|alt| alt.contains(role));
                assert!(allowed, "{}: the valency has {role:?}, which the event of the row cannot take", o.lemma);
            }
        }
    }
}

#[test]
fn no_lemma_has_two_entries_of_one_category_in_the_table() {
    for (i, e) in ENTRIES.iter().enumerate() {
        assert!(!ENTRIES[..i].iter().any(|o| o.lemma == e.lemma && o.cat == e.cat), "{} is in the table twice", e.lemma);
    }
}

/// The first reading of a line by the English reader, as the town's listener takes it.
fn read(line: &str) -> Message {
    let analysis = Engine.analyze(line, &LanguageContext::everything());
    let reading = analysis.readings.first().unwrap_or_else(|| panic!("{line}: no reading: {analysis:?}"));
    reading_to_mcl(reading).0
}

fn unknown_sex(_: &Ent) -> Option<bool> {
    None
}

fn said(m: &Message) -> String {
    let (speaker, addressee) = (Ent::Speaker, Ent::Addressee);
    let who = Who { speaker: &speaker, addressee: &addressee, sex: &unknown_sex, name: &nobody };
    say(m, &who, Style { contract: true }).unwrap_or_else(|g| panic!("{}: {g:?}", m.spell()))
}

#[test]
fn an_unseen_verb_is_read_through_the_port_as_the_verb_of_its_event_with_fillers_it_never_met() {
    // the same line with "give" and with "hand" is the same message, for goods and names no table row of "hand" names
    for (handed, given) in [
        ("I hand bread to John.", "I give bread to John."),
        ("I handed flour to Hera.", "I gave flour to Hera."),
        ("He hands bread to John.", "He gives bread to John."),
    ] {
        let (a, b) = (read(handed), read(given));
        assert_eq!(a, b, "{handed}: {} against {}", a.spell(), b.spell());
        assert!(a.spell().contains("Give"), "{handed}: {}", a.spell());
    }
}

#[test]
fn what_is_read_of_the_unseen_verb_is_said_back_whole() {
    let m = read("I hand flour to Hera.");
    let line = said(&m);
    assert!(line.contains("flour") && line.contains("Hera"), "{line}");
    // and it reads back to the same message: the recipient and the goods were kept
    assert_eq!(read(&line), m, "{line}");
}
