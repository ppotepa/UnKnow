//! The one way into the reader for messy lines (docs/lingua.md 22.18): world words, chat forms, wordings of several words,
//! names in any case, lines read by their parts, and names set before or after what is said.

use super::*;
use crate::english::intents::respelled;
use crate::english::peel::{peel, Kind};
use crate::mcl::Op;
use crate::speech_plan::Referent;

fn cx() -> LanguageContext {
    let told = Referent { id: 1, concept: Concept::Man, person: true, name: Some("Cata Miller".into()) };
    LanguageContext { speaker_name: Some("Tom".into()), addressee_name: Some("Hera".into()), referents: vec![told], ..LanguageContext::everything() }
}

#[test]
fn a_word_of_the_world_is_not_asked_about() {
    let g = worldgraph::graph();
    let known = |w: &str| {
        let hit = lex::lookup(w);
        hit.noun.is_some() || hit.verb.is_some() || lex::is_function(w) || crate::english::graph::classed(w)
    };
    let word = g.words.lexemes.iter().map(|l| l.lemma.as_str()).find(|w| w.chars().all(|c| c.is_ascii_lowercase()) && !known(w) && !g.words.find(w).is_empty()).expect("a word of the world only");
    let line = format!("Do you like the {word}?");
    crate::english::set_worldgraph(true);
    let a = crate::english::analyze::analyze(&line, &cx());
    crate::english::set_worldgraph(false);
    assert!(a.unknown.is_empty(), "{line}: {:?}", a.unknown);
}

#[test]
fn chat_short_forms_are_written_out() {
    for (line, want) in [("tmrw", "tomorrow"), ("tho", "though"), ("u", "you"), ("didnt", "did not")] {
        assert_eq!(respelled(line).as_deref(), Some(want), "{line}");
    }
}

#[test]
fn wordings_of_several_words_are_written_as_one() {
    for (line, want) in [
        ("I give up.", "I stop."),
        ("Do you look after the mill?", "Do you keep the mill?"),
        ("Who is in charge of the mill?", "Who keeps the mill?"),
        ("How are you these days?", "How are you now?"),
    ] {
        assert_eq!(respelled(line).as_deref(), Some(want), "{line}");
    }
}

#[test]
fn a_name_in_any_case_is_no_slip() {
    let line = "Where is cata?";
    let a = analyze(line, &cx());
    assert!(a.marks.iter().all(|m| m.kind != Kind::Slip), "{:?}", a.marks);
}

#[test]
fn a_line_unread_whole_is_read_by_its_parts() {
    let line = "Where is the inn, zorp blat quux, who are you?";
    let a = parts::by_parts(line, &Analysis::default(), &cx()).expect("read by its parts");
    assert_eq!(a.sentences.len(), 2, "{a:?}");
    let gap = a.unsupported.expect("a gap");
    assert!(line[gap.0..gap.1].contains("zorp"), "{a:?}");
}

#[test]
fn a_question_outweighs_a_statement_of_the_same_line() {
    let line = "I am Tom, because where is the inn?";
    let a = parts::by_parts(line, &Analysis::default(), &cx()).expect("read by its parts");
    assert!(matches!(a.readings.first().map(|r| r.utt.act), Some(Act::AskWh(_))), "{a:?}");
}

#[test]
fn the_other_choice_of_a_question_is_joined_by_or() {
    let line = "Do you sell bread, or ale?";
    let a = parts::by_parts(line, &Analysis::default(), &cx()).expect("read by its parts");
    let link = a.readings.first().and_then(|r| r.utt.content.as_ref()).and_then(|c| c.link.as_ref());
    assert_eq!(link.map(|l| l.op), Some(Op::Or), "{a:?}");
}

#[test]
fn the_listeners_name_at_the_end_is_an_address() {
    let (with, bare) = (analyze("How do you know, Hera?", &cx()), analyze("How do you know?", &cx()));
    assert_eq!(with.readings, bare.readings);
    assert!(with.marks.iter().any(|m| m.kind == Kind::Address), "{:?}", with.marks);
}

#[test]
fn a_thing_named_before_a_comma_takes_the_place_of_its_pronoun() {
    for (line, want) in [
        ("The bread, is it fresh?", "Is the bread fresh?"),
        ("The mill, how do I get there?", "How do I get to the mill?"),
        ("My brother, where does he live?", "Where does my brother live?"),
    ] {
        assert_eq!(peel(line, &[]).map(|p| p.core).as_deref(), Some(want), "{line}");
    }
    assert!(peel("The inn is closed, is there ale?", &[]).is_none());
}
