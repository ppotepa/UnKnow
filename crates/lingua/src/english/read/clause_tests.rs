use crate::english::read::analyze;
use crate::acts::Act;
use crate::peel_kinds::Kind;
use crate::speech_plan::LanguageContext;

/// The words left unread, when the line was taken by a clause.
fn taken(line: &str) -> Option<String> {
    let a = analyze(line, &LanguageContext::everything());
    let left: Vec<&str> = a.marks.iter().filter(|m| m.kind == Kind::Unread).map(|m| m.text.as_str()).collect();
    (!left.is_empty() && !a.readings.is_empty()).then(|| left.join(" / "))
}

/// Lines of the logged talks, to be judged: `CLAUSE_LINES` names a file of one line each.
#[test]
#[ignore]
fn count_the_lines_taken_by_a_clause() {
    let path = std::env::var("CLAUSE_LINES").expect("a file of lines");
    let text = std::fs::read_to_string(path).expect("readable");
    let (mut unread, mut got) = (0, 0);
    for line in text.lines() {
        let a = analyze(line, &LanguageContext::everything());
        if let Some(left) = taken(line) {
            (unread, got) = (unread + 1, got + 1);
            println!("TAKEN\t{line}\tleft: {left}\t{:?}", a.readings[0].utt.act);
        } else if !super::whole(&a) {
            unread += 1;
        }
    }
    println!("COUNT unread {unread} by clause {got}");
}

#[test]
fn a_line_is_taken_by_the_clause_that_is_read() {
    for line in [
        "Where is the mill, and have you ever thought the sky might xq the vv?",
        "Do you have bread, or do you zzq the vvk?",
        "Zzq vvk the wrrm, but who is the smith?",
        "Is the forge open or should a zzq vvk it?",
        "I feel lonely here, the zzq vvk wrrm.",
        "Zzq the vvk wrrm and are you hungry?",
        "What is your name, since the zzq vvk the wrrm?",
        "I am tired because the zzq vvk the wrrm.",
        "Zzq vvk wrrm; do you like fish?",
        "My cart broke on the way and I wondered zzq the vvk about it.",
        "I am new in town and zzq the vvk.",
    ] {
        assert!(taken(line).is_some(), "{line}");
    }
}

#[test]
fn what_may_not_stand_for_the_line_stays_a_miss() {
    for line in [
        "I do not zzq the vvk and I am hungry.",
        "If the zzq vvk, I am leaving.",
        "I am happy unless the zzq vvk.",
        "Zzq vvk wrrm, never, where is the mill?",
        "Sell me bread and zzq the vvk.",
        "You stole my purse and zzq the vvk.",
        "I wonder whether I zzq the vvk.",
        "I am hungry or the zzq vvk.",
        "Zzq the vvk wrrm, do you think?",
    ] {
        assert_eq!(taken(line), None, "{line}");
    }
}

/// The acts of the messages of a line, in the order said.
fn acts(line: &str) -> Vec<Act> {
    analyze(line, &LanguageContext::everything()).sentences.iter().map(|r| r.utt.act).collect()
}

#[test]
fn a_courtesy_is_a_part_of_its_own() {
    for (line, first) in [("Thank you, Win. I'll try the lane first.", Act::Thank), ("Sorry, Jomon, I should have kept that to myself.", Act::Apologize)] {
        let got = acts(line);
        assert!(got.len() == 2 && got[0] == first, "{line} -> {got:?}");
    }
    assert_eq!(acts("I didn't say anything at the time, I'm sorry.").last(), Some(&Act::Apologize));
    assert_eq!(acts("Thanks, the zzq vvk wrrm."), [Act::Thank]);
}

#[test]
fn a_question_of_another_time_or_of_what_was_said_is_no_clause() {
    for line in [
        "How old were you when you first came to this town?",
        "Where did you live before you came here?",
        "What should a newcomer do when the money runs thin?",
        "So is it true or just talk?",
        "where did it last show itself, near Brantley Farm?",
    ] {
        assert_eq!(taken(line), None, "{line}");
    }
}

#[test]
fn a_clause_of_time_after_a_past_deed_is_left_out() {
    for line in ["What did you do this morning, before the zzq vvk wrrm got busy?", "Man, what did you do this morning, before the square got busy?",
        "What did you do before you took up the service?"] {
        assert!(taken(line).is_some() || acts(line).iter().any(|a| matches!(a, Act::AskWh(_))), "{line}");
    }
}

/// A mark inside a word: the piece before it once ran over it, was as long as its line and was read without end.
#[test]
fn a_mark_inside_a_word_ends_the_piece_and_the_reading() {
    for line in ["Bread\u{2014}bread\u{2026}, or bread", "well\u{2014}yes\u{2026}or", "a, b\u{2014}c", "\u{2026}or\u{2014}"] {
        acts(line);
    }
}
