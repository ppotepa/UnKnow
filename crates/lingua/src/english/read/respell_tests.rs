use super::*;
use crate::english::read::analyze;

fn meaning(line: &str) -> Option<String> {
    let a = analyze(line, &LanguageContext::everything());
    clean(&a).then(|| a.readings.first().map(|r| format!("{:?}", r.utt))).flatten()
}

fn slipped(line: &str) -> Vec<Mark> {
    analyze(line, &LanguageContext::everything()).marks.into_iter().filter(|m| m.kind == Kind::Slip).collect()
}

#[test]
fn the_five_slips_read_as_the_lines_typed_right() {
    for (typed, right) in [
        ("Wher is the forge?", "Where is the forge?"),
        ("How mch is a candle?", "How much is a candle?"),
        ("Waht is your name?", "What is your name?"),
        ("I am lokking for work.", "I am looking for work."),
    ] {
        let want = meaning(right).unwrap_or_else(|| panic!("{right} reads whole"));
        assert_eq!(meaning(typed).as_deref(), Some(want.as_str()), "{typed}");
        let marks = slipped(typed);
        assert_eq!(marks.len(), 1, "{typed}: one slip is noted");
        let a = analyze(typed, &LanguageContext::everything());
        assert!(a.unknown.is_empty(), "{typed}: the word is no unknown word");
        let (s, e) = marks[0].span;
        assert_ne!(&typed[s..e], marks[0].text, "{typed}: the span is the typed word, the mark the word read");
    }
}

#[test]
fn a_slip_of_a_casual_spelling_is_read_by_the_class_as_before() {
    // "bred" is a casual spelling of the class reader: the line reads whole as the class's own line, with no slip noted.
    let m = meaning("Do you sell bred?").expect("reads whole");
    assert!(m.contains("AskIf") && m.contains("Bread"), "{m}");
    assert!(slipped("Do you sell bred?").is_empty());
}

#[test]
fn a_dropped_letter_is_tried_before_a_changed_one() {
    let [dropped, changed] = ranks("bred");
    assert!(dropped.iter().any(|w| w == "bread"));
    assert!(!changed.is_empty(), "a changed letter has its own rank");
    assert!(!dropped.iter().any(|w| changed.contains(w)), "a candidate is in one rank only");
    assert!(ranks("wher")[0].iter().any(|w| w == "where"));
}

#[test]
fn two_readings_of_one_rank_leave_the_line_as_it_is_read() {
    // "bred" is one letter from "bread" and from "breed" and "bored": a line in which more than one of them reads, to
    // different meanings, is not respelled.
    let cx = LanguageContext::everything();
    let line = "I want bred";
    let direct = analyze_plain(line, &cx);
    let tried: Vec<String> = ranks("bred")[0].iter().filter(|c| whole(&read_line(&format!("I want {c}"), &cx).0)).cloned().collect();
    let got = slip(line, &direct, &cx);
    if tried.len() > 1 {
        let meanings: Vec<_> = tried.iter().map(|c| meaning(&format!("I want {c}"))).collect();
        if meanings.iter().any(|m| *m != meanings[0]) {
            assert!(got.is_none(), "{tried:?}");
        }
    }
}

#[test]
fn a_name_a_word_of_the_world_and_a_known_word_are_not_respelled() {
    let cx = LanguageContext::everything();
    for line in ["I met Wher in the inn.", "Where is the tannery?", "Where is the forge?", "What is your name?"] {
        assert!(slipped(line).is_empty(), "{line}");
    }
    assert!(known("forge", &cx) && known("bread", &cx) && known("tannery", &cx));
    assert!(!known("wher", &cx));
    // a word the grammar is written with ("both" is no slip of "broth")
    assert!(known("both", &cx));
    assert!(slip("I'll take both.", &analyze_plain("I'll take both.", &cx), &cx).is_none());
    // a capital inside a line is a name, a digit is no letter
    let direct = analyze_plain("I am Brek here.", &cx);
    assert!(slip("I am Brek here.", &direct, &cx).is_none());
    assert!(words("Take b4d bread").iter().all(|w| w.text != "b4d"));
}

#[test]
fn a_line_that_reads_whole_is_never_respelled() {
    let cx = LanguageContext::everything();
    for line in ["Where is the inn?", "How much is the bread?", "Hello."] {
        let direct = analyze_plain(line, &cx);
        assert!(slip(line, &direct, &cx).is_none(), "{line}");
    }
}
