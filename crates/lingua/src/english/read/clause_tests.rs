use crate::english::read::analyze;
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
