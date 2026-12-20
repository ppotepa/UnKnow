use super::*;

fn is_legend(d: Does) -> bool {
    match d {
        Does::Act(a) => Act::ALL.contains(&a),
        Does::Certainty(c) => Certainty::ALL.contains(&c),
        // The registers, operators and discourse functions are closed enums: a row can name
        // only those, so the type is the check.
        Does::Register(_) | Does::Operator(_) | Does::Discourse(_) => true,
    }
}

#[test]
fn the_table_has_about_three_hundred_entries() {
    assert!((280..=340).contains(&TABLE.len()), "{}", TABLE.len());
}

#[test]
fn every_entry_has_a_reading_in_the_legend() {
    for r in readings() {
        assert!(is_legend(r.does), "{} has no reading in the legend", r.text);
        assert!(!r.text.is_empty(), "an empty entry");
    }
}

#[test]
fn no_text_is_listed_twice() {
    let mut keys: Vec<String> = TABLE.iter().map(|f| key(f.text)).collect();
    keys.sort();
    for pair in keys.windows(2) {
        assert_ne!(pair[0], pair[1], "duplicate formula");
    }
}

#[test]
fn there_are_at_least_fifteen_kinds_of_eight_entries_each() {
    let kinds = Kind::ALL.iter().filter(|k| TABLE.iter().filter(|f| f.kind == **k).count() >= 8).count();
    assert!(kinds >= 15, "{kinds} kinds with eight entries");
    for k in Kind::ALL {
        let n = TABLE.iter().filter(|f| f.kind == k).count();
        assert!(n >= 8, "{k:?} has {n} entries");
    }
}

#[test]
fn variants_are_entries_of_their_own() {
    for text in ["thanks", "thank you", "thanks a lot", "many thanks"] {
        let f = formula(text).unwrap_or_else(|| panic!("{text} is missing"));
        assert_eq!(f.kind, Kind::Thanks);
    }
}

#[test]
fn thank_you_with_a_mark_gives_thanks() {
    let f = formula("thank you!").unwrap();
    assert_eq!(f.kind, Kind::Thanks);
    assert_eq!(f.does, Does::Act(Act::Thank));
}

#[test]
fn by_the_way_gives_a_topic_shift() {
    let f = formula("By the way").unwrap();
    assert_eq!(f.kind, Kind::TopicShift);
    assert_eq!(f.does, Does::Discourse(Discourse::Shift));
}

#[test]
fn im_afraid_gives_a_hedge() {
    let f = formula("I'm afraid").unwrap();
    assert_eq!(f.kind, Kind::Hedge);
    assert_eq!(f.does, Does::Certainty(Certainty::Think));
}

#[test]
fn well_with_a_comma_gives_hesitation() {
    let f = formula("well,").unwrap();
    assert_eq!(f.kind, Kind::Hesitation);
    assert_eq!(f.does, Does::Discourse(Discourse::Hesitate));
}

#[test]
fn please_is_a_softener_in_the_polite_register() {
    let f = formula("please").unwrap();
    assert_eq!(f.kind, Kind::Softener);
    assert_eq!(f.does, Does::Register(Register::Polite));
}

#[test]
fn because_is_the_operator_of_cause() {
    let f = formula("because").unwrap();
    assert_eq!(f.kind, Kind::Cause);
    assert_eq!(f.does, Does::Operator(Op::Because));
}

#[test]
fn the_other_examples_read_as_their_kinds() {
    let cases: [(&str, Kind); 8] = [
        ("hello", Kind::Greeting),
        ("goodbye", Kind::Farewell),
        ("sorry", Kind::Apology),
        ("however", Kind::Contrast),
        ("therefore", Kind::Conclusion),
        ("no", Kind::Refusal),
        ("oh no", Kind::Sympathy),
        ("hey", Kind::AttentionGetter),
    ];
    for (text, kind) in cases {
        assert_eq!(formula(text).map(|f| f.kind), Some(kind), "{text}");
    }
}

#[test]
fn lookup_ignores_case_and_spacing_and_misses_what_is_not_listed() {
    assert_eq!(formula("  HELLO  ").map(|f| f.kind), Some(Kind::Greeting));
    assert_eq!(formula("thank  you").map(|f| f.kind), Some(Kind::Thanks));
    assert!(formula("the quick brown fox").is_none());
    assert!(formula("").is_none());
}
