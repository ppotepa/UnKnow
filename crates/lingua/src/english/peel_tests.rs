//! The words of talk in the reader (docs/lingua.md 22.18): a line reads as its core, with what the words say put on it.
//! I1: noise changes nothing. I2: what is social leaves the question as it is. I3: how often makes it a habit.
//! I4: a line read whole today reads the same.

use super::formula::{Kind as FKind, TABLE};
use super::peel::{lists, set_peel, Kind};
use super::speech::heard;
use super::*;
use crate::mcl::{Aspect, Node};

fn cx() -> LanguageContext {
    LanguageContext { speaker_name: Some("Tom".into()), addressee_name: Some("Alta Reed".into()), ..LanguageContext::everything() }
}

fn read(line: &str) -> Analysis {
    set_peel(true);
    let a = Engine.analyze(line, &cx());
    set_peel(false);
    a
}

/// What the line asks, as the message of its first reading.
fn asked(line: &str) -> String {
    let a = read(line);
    let r = a.readings.first().unwrap_or_else(|| panic!("{line}: no reading"));
    heard(r).0.spell()
}

const BASES: [&str; 5] = ["What do you do?", "Who are you?", "What is your name?", "Where is the inn?", "How much is the bread?"];

#[test]
fn noise_changes_nothing() {
    for base in BASES {
        let want = asked(base);
        let (low, bare) = (format!("{}{}", base[..1].to_lowercase(), &base[1..]), base.trim_end_matches('?'));
        for line in [
            format!("So {low}"), format!("Well, {low}"), format!("Tell me, {low}"), format!("By the way, {low}"), format!("Alta, {low}"),
            format!("{bare}, Alta?"), format!("{bare}, friend?"), format!("{bare} then?"), format!("{bare}, eh?"), format!("{bare} exactly?"),
            format!("So, Alta, {}{} then?", low[..1].to_lowercase(), &bare[1..]),
        ] {
            assert_eq!(asked(&line), want, "{line}");
        }
    }
}

#[test]
fn noise_comes_off_each_sentence_of_a_line() {
    let last = |line: &str| {
        let a = read(line);
        heard(a.sentences.last().unwrap_or_else(|| panic!("{line}: no sentence"))).0.spell()
    };
    let want = last("I am Tom. What do you do?");
    for line in ["I am Tom. By the way, what do you do, stranger?", "I am Tom. So what do you do, mate?"] {
        assert_eq!(last(line), want, "{line}");
    }
}

#[test]
fn courtesy_is_taken_off_with_the_switch_on_and_off() {
    for line in ["Could you please tell me where the inn is?", "Where is the inn, please?", "Excuse me, where is the inn?"] {
        let off = Engine.analyze(line, &cx());
        assert_eq!(heard(off.readings.first().expect("a reading")).0.spell(), asked("Where is the inn?"), "{line}");
        assert_eq!(asked(line), asked("Where is the inn?"), "{line}");
    }
}

#[test]
fn a_greeting_before_a_question_is_a_sentence_of_its_own() {
    for base in BASES {
        let line = format!("Hey, {}{}", base[..1].to_lowercase(), &base[1..]);
        let a = read(&line);
        assert_eq!(asked(&line), asked(base), "{line}");
        assert!(a.sentences.iter().any(|r| r.utt.act == Act::Greet) && a.sentences.len() == 2, "{line}: {:?}", a.sentences.iter().map(|r| r.utt.act).collect::<Vec<_>>());
    }
}

#[test]
fn again_is_kept_for_the_one_who_answers() {
    let a = read("What is your name again?");
    assert_eq!(asked("What is your name again?"), asked("What is your name?"));
    assert!(a.marks.iter().any(|m| m.kind == Kind::Again));
    assert!(read("What is your name?").marks.is_empty());
}

#[test]
fn a_tag_asks_whether_the_statement_is_so() {
    let a = read("You work at the mill, am I right?");
    assert_eq!(a.readings.first().map(|r| r.utt.act), Some(Act::AskIf), "{a:?}");
    // a statement read whole is a question again when its tag was lost; the same without a question mark is no tag
    let a = read("You work at the mill, don't you?");
    assert_eq!(a.readings.first().map(|r| r.utt.act), Some(Act::AskIf), "{a:?}");
    assert!(read("You work at the mill, right.").marks.is_empty());
}

#[test]
fn how_often_makes_the_core_a_habit() {
    for (line, base) in [("What do you usually do?", "What do you do?"), ("So what do you normally do, Alta?", "What do you do?")] {
        let a = read(line);
        let r = a.readings.first().expect("a reading");
        let c = r.utt.content.as_ref().expect("a clause");
        assert_eq!(c.frame.as_ref().and_then(|f| f.aspect), Some(Aspect::Habit), "{line}");
        let m = heard(r).0;
        assert!(m.nodes.iter().any(|n| matches!(n, Node::Ev { attrs, .. } if attrs.aspect == Some(Aspect::Habit))), "{line}");
        assert!(m.validate().is_ok(), "{line}: {}", m.spell());
        assert_eq!(r.utt.act, read(base).readings[0].utt.act);
    }
    for line in ["Do you work every day?", "Do you usually sleep at the inn?", "Do you go to the mill every day?"] {
        assert!(read::is_habit(&read(line)), "{line}");
    }
}

#[test]
fn a_line_read_whole_reads_the_same_with_the_switch_on() {
    for line in [
        "Hello.", "Good morning.", "I need a hammer.", "I am Tom.", "My friend is a smith.", "I work every day.", "Yes, I do.", "How often do you come here?",
        "The bread is good.", "Thank you, friend.", "What happened then?",
    ] {
        set_peel(false);
        let before = Engine.analyze(line, &cx());
        let now = read(line);
        if !before.readings.is_empty() && before.unknown.is_empty() && before.unsupported.is_none() {
            assert_eq!(now.readings, before.readings, "{line}");
        }
    }
}

#[test]
fn with_the_switch_off_nothing_is_taken_off() {
    let a = Engine.analyze("So, Alta, what do you usually do then?", &cx());
    assert!(a.marks.is_empty());
    assert_ne!(read::reader_of("So, Alta, what do you usually do then?", &cx()), "peel");
}

/// The formulas that hold, shift or ask for attention are words of talk: each is in the file, or is here with its reason.
#[test]
fn the_formulas_of_talk_are_in_the_file() {
    // a whole move of its own, with nothing after it
    const MOVES: [&str; 12] = [
        "go on", "go ahead", "carry on", "your turn", "you go first", "please continue", "you were saying", "i'm listening", "i'm all ears", "let me finish",
        "can i add something", "hold that thought",
    ];
    // they name what comes next ("as for the bread")
    const NAMES_NEXT: [&str; 4] = ["as for", "as to", "regarding", "back to"];
    for f in TABLE.iter().filter(|f| matches!(f.kind, FKind::Hesitation | FKind::TopicShift | FKind::AttentionGetter | FKind::TurnTaking)) {
        let text = f.text.to_lowercase();
        assert!(lists(&text.replace('\'', "")) || MOVES.contains(&text.as_str()) || NAMES_NEXT.contains(&text.as_str()), "{text} is not in languages/en/discourse/peel.ron");
    }
}

/// The adverbs the reader of verb groups passes over: each is a word of talk of the file, or means something and is here.
#[test]
fn the_adverbs_of_the_verb_group_are_in_the_file_or_mean_something() {
    const MEANS: [&str; 16] = [
        "possibly", "also", "never", "still", "even", "probably", "quite", "only", "already", "ever", "rather", "certainly", "definitely", "finally",
        "soon", "perhaps",
    ];
    for w in super::segment::ADVERBS {
        assert!(lists(w) != MEANS.contains(&w), "{w}");
    }
}
