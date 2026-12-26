//! A word the reader knows is never reported as not known, nor asked about; a line of such words that is not followed is a
//! miss of construction. A word nobody knows is still reported.

use super::clarify::held;
use super::read::analyze;
use crate::speech_plan::LanguageContext;

fn said(line: &str) -> Vec<String> {
    analyze(line, &LanguageContext::everything()).unknown.iter().map(|&(a, b)| line[a..b].to_lowercase()).collect()
}

#[test]
fn a_line_of_known_words_reports_none() {
    for line in [
        "Hour the blue up off.",
        "Broke ran sat the roof overnight.",
        "Outside beyond the upstairs hour twice.",
        "Worse gentler than safest cheapest sooner.",
        "What did you do last spring that you still talk about?",
        "Your bread is so hard I could knock a door down with it.",
        "I quarrelled with my sister and it has not stopped hurting.",
        "Because I have a long way to go, I need something sturdy that I can carry on my back.",
        "How much does a bowl of soup cost here?",
        "Is it going to be warm enough to sit outside by the Well?",
    ] {
        assert_eq!(said(line), Vec::<String>::new(), "{line}");
    }
}

#[test]
fn a_word_nobody_knows_is_still_reported() {
    for (line, word) in [
        ("Do you sell zorbles?", "zorbles"),
        ("Do you have any quixels?", "quixels"),
        ("I have some glorps.", "glorps"),
        ("Is the vronk blue?", "vronk"),
    ] {
        assert!(said(line).iter().any(|w| w == word), "{line}: {:?}", said(line));
    }
}

#[test]
fn a_known_word_is_never_the_one_asked_about() {
    for word in ["blue", "hour", "broke", "up", "off", "outside", "beyond", "overnight", "stopped", "worse"] {
        assert!(held(word, (0, word.len())), "{word}");
    }
}

#[test]
fn a_new_word_of_the_lexicon_is_not_respelled_into_another() {
    let cx = LanguageContext::everything();
    for word in ["coop", "tray", "midday", "sturdy", "fabric", "patience", "sunrise", "trough", "grumpy", "yeast"] {
        let line = format!("Do you like the {word} today?");
        let a = analyze(&line, &cx);
        assert!(a.marks.iter().all(|m| m.kind != crate::peel_kinds::Kind::Slip), "{line}: {:?}", a.marks);
    }
}
