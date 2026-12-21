//! Tests of the inflection interpreter, with English letters and small rule tables written here.

use super::*;

const EN: Letters = Letters {
    vowels: "aeiouy",
    not_after: &[(b'u', b'q')],
    not_first: "y",
    silent_final: "e",
    silent_kept_after: "l",
    never_doubled: "wxy",
};

/// Stressed-ending verbs (sorted) and nouns in "-o" taking "-es" (sorted).
static CLASSES: [&[&str]; 2] = [&["admit", "begin", "occur"], &["echo", "hero", "potato", "tomato"]];

static THIRD: [Rule; 3] = [
    Rule { when: Cond::EndsWithAny(&["s", "x", "z", "ch", "sh", "o"]), then: Op::Append("es") },
    Rule {
        when: Cond::All(&[Cond::ConsonantBefore("y"), Cond::Not(&Cond::EndsWith("yy"))]),
        then: Op::Replace(1, "ies"),
    },
    Rule { when: Cond::Always, then: Op::Append("s") },
];

static PAST: [Rule; 4] = [
    Rule { when: Cond::All(&[Cond::Cvc, Cond::Syllables(1)]), then: Op::Double("ed") },
    Rule { when: Cond::All(&[Cond::Cvc, Cond::EndsWithClass(0)]), then: Op::Double("ed") },
    Rule { when: Cond::EndsWith("e"), then: Op::Append("d") },
    Rule { when: Cond::Always, then: Op::Append("ed") },
];

static ODD: [Rule; 4] = [
    Rule { when: Cond::Is("gone"), then: Op::Nothing },
    Rule { when: Cond::Is("it"), then: Op::Replace(5, "x") },
    Rule { when: Cond::Is(""), then: Op::Double("z") },
    Rule { when: Cond::InClass(1), then: Op::Keep },
];

static PARADIGMS: [&[Rule]; 3] = [&THIRD, &PAST, &ODD];

static T: Tables = Tables { letters: EN, classes: &CLASSES, paradigms: &PARADIGMS };

fn form(p: usize, w: &str) -> Option<String> {
    apply(&T, p, w)
}

/// Every number below was worked out by hand from `crates/lingua/src/english/morph.rs::syllables` (groups of
/// vowels, "y" a vowel after the first letter, "u" none after "q", then one less for a final "e" after a
/// consonant unless "-le" after a consonant), not from how the word is spoken.
#[test]
fn syllables_by_the_reference() {
    let cases: [(&str, usize); 40] = [
        ("make", 1),      // a, e = 2; silent e
        ("table", 2),     // a, e = 2; "-ble" kept
        ("apple", 2),     // "-ple" kept
        ("the", 1),       // one group; a count of 1 is never lowered
        ("queue", 1),     // u after q is no vowel; "eue" is one group
        ("quiet", 1),     // u after q no vowel; "ie" is one group (spoken: 2)
        ("yes", 1),       // first y no vowel
        ("happy", 2),     // a, y
        ("simple", 2),    // i, e kept
        ("clever", 2),    // e, e
        ("handsome", 2),  // a, o, e = 3; silent e
        ("beautiful", 3), // eau, i, u
        ("see", 1),       // "ee" one group; vowel before the e
        ("eye", 1),       // "eye" one group
        ("be", 1),        // two letters: no silent-e rule
        ("little", 2),    // "-tle" kept
        ("people", 2),    // eo, e kept
        ("were", 1),      // e, e = 2; silent e
        ("cube", 1),      // u, e = 2; silent e
        ("rhythm", 1),    // y is the only vowel
        ("a", 1),
        ("rhyme", 1),     // y, e = 2; silent e
        ("strengths", 1),
        ("yellow", 2),    // e, o
        ("beyond", 1),    // "eyo" one group
        ("stone", 1),
        ("able", 2),      // "-ble" kept
        ("ale", 1),       // vowel before the l: not kept
        ("tree", 1),
        ("queen", 1),
        ("quit", 1),
        ("equal", 2),     // e, a
        ("yy", 1),        // second y is the vowel
        ("y", 1),         // no vowel at all: at least 1
        ("bcd", 1),
        ("e", 1),
        ("ye", 1),
        ("rye", 1),       // "ye" one group
        ("admit", 2),
        ("syllable", 3),  // y, a, e kept
    ];
    for (w, n) in cases {
        assert_eq!(syllables(&EN, w), n, "{w}");
    }
}

#[test]
fn vowel_at_rules() {
    let w = b"quy";
    assert!(!vowel_at(&EN, w, 1)); // u after q
    assert!(vowel_at(&EN, w, 2)); // y not first
    assert!(!vowel_at(&EN, b"yes", 0)); // y first
    assert!(vowel_at(&EN, b"yes", 1));
    assert!(!vowel_at(&EN, b"yes", 9)); // outside
    assert!(!vowel_at(&EN, "é".as_bytes(), 0));
}

#[test]
fn cvc_cases() {
    for w in ["stop", "plan", "open"] {
        assert!(holds(&T, &Cond::Cvc, w), "{w}");
    }
    for w in ["play", "fix", "snow", "eat", "go", ""] {
        assert!(!holds(&T, &Cond::Cvc, w), "{w}");
    }
    assert!(!holds(&T, &Cond::All(&[Cond::Cvc, Cond::Syllables(1)]), "open"));
}

#[test]
fn consonant_before_cases() {
    assert!(holds(&T, &Cond::ConsonantBefore("y"), "carry"));
    assert!(!holds(&T, &Cond::ConsonantBefore("y"), "play"));
    assert!(!holds(&T, &Cond::ConsonantBefore("y"), "y")); // not longer than the text
    assert!(holds(&T, &Cond::ConsonantBefore("ed"), "rped"));
}

#[test]
fn third_person_paradigm() {
    let cases = [
        ("pass", "passes"),
        ("fix", "fixes"),
        ("go", "goes"),
        ("carry", "carries"),
        ("play", "plays"),
        ("make", "makes"),
    ];
    for (w, f) in cases {
        assert_eq!(form(0, w).as_deref(), Some(f), "{w}");
    }
}

#[test]
fn doubling_paradigm() {
    assert_eq!(form(1, "stop").as_deref(), Some("stopped"));
    assert_eq!(form(1, "open").as_deref(), Some("opened"));
    assert_eq!(form(1, "admit").as_deref(), Some("admitted"));
    assert_eq!(form(1, "readmit").as_deref(), Some("readmitted"));
    assert_eq!(form(1, "visit").as_deref(), Some("visited"));
    assert_eq!(form(1, "bake").as_deref(), Some("baked"));
    assert_eq!(form(1, "play").as_deref(), Some("played"));
}

#[test]
fn classes_and_ends() {
    assert!(holds(&T, &Cond::InClass(1), "hero"));
    assert!(holds(&T, &Cond::InClass(1), "echo"));
    assert!(holds(&T, &Cond::InClass(1), "tomato"));
    assert!(!holds(&T, &Cond::InClass(1), "hera"));
    assert!(!holds(&T, &Cond::InClass(1), "zebra"));
    assert!(!holds(&T, &Cond::InClass(1), ""));
    assert!(!holds(&T, &Cond::InClass(7), "hero")); // no such class
    assert!(!holds(&T, &Cond::EndsWithClass(7), "hero"));
    assert!(holds(&T, &Cond::EndsWithClass(0), "forbegin"));
    assert!(!holds(&T, &Cond::EndsWithClass(0), "begins"));
    assert!(holds(&T, &Cond::Any(&[Cond::Is("a"), Cond::Is("b")]), "b"));
    assert!(!holds(&T, &Cond::Any(&[]), "b"));
    assert!(holds(&T, &Cond::All(&[]), "b"));
}

#[test]
fn nothing_and_no_rule() {
    assert_eq!(form(2, "gone"), None); // Nothing
    assert_eq!(form(2, "hero").as_deref(), Some("hero")); // Keep
    assert_eq!(form(2, "cat"), None); // no rule held
    assert_eq!(form(5, "cat"), None); // no such paradigm
}

#[test]
fn replace_and_double_limits() {
    assert_eq!(form(2, "it"), None); // Replace(5) on two letters
    assert_eq!(form(2, ""), None); // Double of nothing
    static R: [Rule; 1] = [Rule { when: Cond::Always, then: Op::Replace(2, "i") }];
    static P: [&[Rule]; 1] = [&R];
    let t = Tables { letters: EN, classes: &[], paradigms: &P };
    assert_eq!(apply(&t, 0, "ab").as_deref(), Some("i")); // exactly the length
    assert_eq!(apply(&t, 0, "abc").as_deref(), Some("ai"));
    assert_eq!(apply(&t, 0, "a"), None);
}
