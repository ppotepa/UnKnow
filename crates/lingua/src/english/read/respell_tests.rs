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
    assert!(changed.is_empty(), "a short word with one other letter is another word");
    assert!(ranks("breal")[1].iter().any(|w| w == "bread"), "a changed letter has its own rank");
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

#[test]
fn one_line_costs_a_bounded_number_of_readings_and_a_candidate_is_never_respelled_again() {
    let cx = LanguageContext::everything();
    // four words nobody knows, each one slip from several known forms
    let line = "Do you sell tast sant hane bame?";
    let direct = analyze_plain(line, &cx);
    let _ = slip(line, &direct, &cx);
    assert!(last_readings() <= MAX_READINGS, "{}", last_readings());
    assert!(last_readings() > 0, "the words were tried");
    // the budget is spent inside one try only: the next line has all of it again
    let _ = slip("Do you sell tast?", &analyze_plain("Do you sell tast?", &cx), &cx);
    assert!(last_readings() <= MAX_READINGS);
}

#[test]
fn a_name_is_never_turned_into_a_question() {
    for line in ["Whit is my brother.", "Wren is here.", "Wina is here."] {
        assert!(slipped(line).is_empty(), "{line}");
    }
    // the names of the two who talk, and a name told in the talk, are never respelled
    let mut cx = LanguageContext::everything();
    cx.speaker_name = Some("Wher".to_string());
    assert!(!slip_of("Wher is the forge?", &cx));
    let mut cx = LanguageContext::everything();
    cx.referents.push(crate::speech_plan::Referent { id: 7, concept: crate::concepts::Concept::Forge, person: true, name: Some("Wher".to_string()) });
    assert!(!slip_of("Wher is the forge?", &cx));
}

fn slip_of(line: &str, cx: &LanguageContext) -> bool {
    let direct = analyze_plain(line, cx);
    slip(line, &direct, cx).is_some()
}

#[test]
fn a_respelling_that_reads_whole_comes_before_the_unknown_thing() {
    let cx = LanguageContext::everything();
    assert_eq!(meaning("Do you sell bascets?"), meaning("Do you sell baskets?"));
    assert!(slipped("Do you sell bascets?").iter().any(|m| m.text == "baskets"));
    // no candidate reads: the line stays as it is read, with its unknown word, for the town to answer as an unknown thing
    let a = analyze("Do you sell zorgons?", &cx);
    assert!(slipped("Do you sell zorgons?").is_empty());
    assert!(!a.unknown.is_empty(), "{:?}", a.unknown);
}

#[test]
fn the_slips_of_the_lead_read_as_the_lines_typed_right() {
    for (typed, right) in [
        ("I want to buy a swrod.", "I want to buy a sword."),
        ("Do you sell breead?", "Do you sell bread?"),
        ("Do you sell cnadle?", "Do you sell candle?"),
        ("Waht do you sell?", "What do you sell?"),
        ("Whta do you sell?", "What do you sell?"),
    ] {
        let want = meaning(right).unwrap_or_else(|| panic!("{right} reads whole"));
        assert_eq!(meaning(typed).as_deref(), Some(want.as_str()), "{typed}");
    }
}
