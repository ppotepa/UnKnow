use super::*;
use crate::english::adapt::reading_to_mcl;
use crate::english::compose::Style;
use crate::english::constructions::{nobody, say, Who};
use crate::english::{Engine, LanguageContext, LanguageEngine};
use crate::mcl::{Ent, Message};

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

fn give() -> crate::mcl::Concept {
    legend::concept("Give").expect("Give is an event of the legend")
}

#[test]
fn the_file_gives_hand_the_event_of_give_and_the_table_stays_as_written() {
    let rows = parse(DATA).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(rows.iter().map(|e| (e.lemma, e.concept)).collect::<Vec<_>>(), vec![("hand", Some(give()))]);
    // the table has the verb with no concept; the lexicon asks `entries_for`, which has the row's entry in its place
    let table = ENTRIES.iter().find(|e| e.lemma == "hand" && e.cat == Cat::Verb).expect("hand is a verb of the table");
    assert_eq!(table.concept, None);
    let hand: Vec<_> = crate::english::entry::entries_for("hand").filter(|e| e.cat == Cat::Verb).collect();
    assert_eq!(hand.len(), 1, "one entry for the verb, not two");
    assert_eq!((hand[0].concept, hand[0].class, hand[0].irregular), (Some(give()), table.class, table.irregular));
    // a verb the file does not name is as it was
    let find = crate::english::entry::entries_for("find").find(|e| e.cat == Cat::Verb).expect("a verb");
    assert_eq!(find.concept, ENTRIES.iter().find(|e| e.lemma == "find" && e.cat == Cat::Verb).and_then(|e| e.concept));
}

#[test]
fn a_row_that_fails_a_check_is_refused_with_its_line() {
    let bad = |row: &str| parse(&format!("# a comment\n\n{row}\n")).expect_err(row);
    // the line of the row, from 1, and the reason
    assert_eq!(bad("verb hand concept Give\nverb hand concept Give").line, 4);
    assert_eq!(bad("verb hand concept Give\nverb hand concept Give").what, "`hand` is given twice");
    assert_eq!(bad("verb zorbify concept Give").what, "`zorbify` is no verb of the table of entries");
    assert_eq!(bad("verb give concept Give").what, "`give` has a concept already");
    assert_eq!(bad("verb hand concept Zorb").what, "`Zorb` is no concept of the legend");
    assert_eq!(bad("verb hand concept Bread").what, "`Bread` is no event");
    assert!(bad("verb hand Give").what.starts_with("a row is"));
    assert!(bad("noun hand concept Give").what.starts_with("a row is"));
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
