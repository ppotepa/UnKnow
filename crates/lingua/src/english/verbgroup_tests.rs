use super::morph::{verb_form, VForm};
use super::plan::{ClauseType, Modal, Number, Person, Tense, VerbGroup};
use super::verbgroup::{allowed, verb_words, Refused, Words};

/// A present, simple, affirmative group of a verb.
fn group(lemma: &'static str) -> VerbGroup {
    VerbGroup { lemma, tense: Tense::Present, perfect: false, progressive: false, passive: false, modal: None, negative: false }
}

/// The words of a group for a subject, joined with spaces.
fn said(v: &VerbGroup, person: Person, number: Number, kind: &ClauseType) -> String {
    verb_words(v, person, number, kind).expect("the group is allowed").words.join(" ")
}

/// The words with the subject placed at its position, the first letter capitalised.
fn sentence(w: &Words, subject: &str) -> String {
    let mut parts: Vec<&str> = w.words.iter().map(String::as_str).collect();
    parts.insert(w.subject_after, subject);
    let s = parts.join(" ");
    let mut chars = s.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

#[test]
fn go_gives_the_twelve_forms() {
    let mut forms = Vec::new();
    for (perfect, progressive) in [(false, false), (false, true), (true, false), (true, true)] {
        for tense in [Tense::Present, Tense::Past, Tense::Future] {
            let v = VerbGroup { tense, perfect, progressive, ..group("go") };
            forms.push(said(&v, Person::Third, Number::Singular, &ClauseType::Statement));
        }
    }
    assert_eq!(
        forms,
        [
            "goes",
            "went",
            "will go",
            "is going",
            "was going",
            "will be going",
            "has gone",
            "had gone",
            "will have gone",
            "has been going",
            "had been going",
            "will have been going",
        ]
    );
}

#[test]
fn questions_and_negation_take_do_where_needed() {
    let third = (Person::Third, Number::Singular);
    let yes_no = ClauseType::YesNo;
    let statement = ClauseType::Statement;
    let ask = |v: &VerbGroup| {
        let w = verb_words(v, third.0.clone(), third.1.clone(), &yes_no).expect("allowed");
        (sentence(&w, "she"), w.subject_after)
    };

    assert_eq!(ask(&group("go")), ("Does she go".to_string(), 1));
    assert_eq!(ask(&VerbGroup { tense: Tense::Past, ..group("go") }), ("Did she go".to_string(), 1));
    assert_eq!(ask(&VerbGroup { progressive: true, ..group("go") }), ("Is she going".to_string(), 1));
    assert_eq!(ask(&VerbGroup { perfect: true, ..group("go") }), ("Has she gone".to_string(), 1));
    assert_eq!(ask(&VerbGroup { modal: Some(Modal::Can), ..group("go") }), ("Can she go".to_string(), 1));
    // "be" takes no "do": the complement ("here") is the caller's.
    let be = group("be");
    let (is_here, _) = ask(&be);
    assert_eq!(format!("{is_here} here"), "Is she here");
    let (was_here, _) = ask(&VerbGroup { tense: Tense::Past, ..group("be") });
    assert_eq!(format!("{was_here} here"), "Was she here");

    let negative = VerbGroup { negative: true, ..group("go") };
    let w = verb_words(&negative, Person::Third, Number::Singular, &statement).expect("allowed");
    assert_eq!(sentence(&w, "she"), "She does not go");
    assert_eq!(w.subject_after, 0);
    let w = verb_words(&VerbGroup { tense: Tense::Past, negative: true, ..group("go") }, Person::Third, Number::Singular, &statement)
        .expect("allowed");
    assert_eq!(sentence(&w, "she"), "She did not go");
}

#[test]
fn modals_compose() {
    let modals = [
        (Modal::Can, "can"),
        (Modal::Could, "could"),
        (Modal::May, "may"),
        (Modal::Might, "might"),
        (Modal::Must, "must"),
        (Modal::Should, "should"),
        (Modal::Would, "would"),
    ];
    for (modal, word) in modals {
        let with = |perfect: bool, progressive: bool| VerbGroup {
            modal: Some(modal.clone()),
            perfect,
            progressive,
            ..group("go")
        };
        let st = ClauseType::Statement;
        assert_eq!(said(&with(false, false), Person::Third, Number::Singular, &st), format!("{word} go"));
        assert_eq!(said(&with(true, false), Person::Third, Number::Singular, &st), format!("{word} have gone"));
        assert_eq!(said(&with(false, true), Person::Third, Number::Singular, &st), format!("{word} be going"));
        assert_eq!(said(&with(true, true), Person::Third, Number::Singular, &st), format!("{word} have been going"));
    }
    let st = ClauseType::Statement;
    let should_have = VerbGroup { modal: Some(Modal::Should), perfect: true, ..group("go") };
    assert_eq!(said(&should_have, Person::Third, Number::Singular, &st), "should have gone");
    let must_be = VerbGroup { modal: Some(Modal::Must), progressive: true, ..group("go") };
    assert_eq!(said(&must_be, Person::Third, Number::Singular, &st), "must be going");
    let might = VerbGroup { modal: Some(Modal::Might), perfect: true, progressive: true, ..group("go") };
    assert_eq!(said(&might, Person::Third, Number::Singular, &st), "might have been going");
}

#[test]
fn passives_compose() {
    let st = ClauseType::Statement;
    let made = |tense: Tense, perfect: bool, progressive: bool, modal: Option<Modal>| VerbGroup {
        tense,
        perfect,
        progressive,
        passive: true,
        modal,
        ..group("make")
    };
    let third = |v: &VerbGroup| said(v, Person::Third, Number::Singular, &st);
    assert_eq!(third(&made(Tense::Present, false, false, None)), "is made");
    assert_eq!(third(&made(Tense::Past, false, false, None)), "was made");
    assert_eq!(third(&made(Tense::Present, false, true, None)), "is being made");
    assert_eq!(third(&made(Tense::Present, true, false, None)), "has been made");
    assert_eq!(third(&made(Tense::Future, false, false, None)), "will be made");
    assert_eq!(third(&made(Tense::Present, false, false, Some(Modal::Can))), "can be made");

    let go_passive = VerbGroup { passive: true, ..group("go") };
    assert_eq!(verb_words(&go_passive, Person::Third, Number::Singular, &st).err(), Some(Refused::PassiveIntransitive));
}

#[test]
fn wrong_ones_are_refused() {
    let st = ClauseType::Statement;
    let knowing = VerbGroup { progressive: true, ..group("know") };
    assert_eq!(
        verb_words(&knowing, Person::Third, Number::Singular, &st).err(),
        Some(Refused::ProgressiveStative)
    );
    assert_eq!(allowed(&knowing), Err(Refused::ProgressiveStative));

    let owning = VerbGroup { progressive: true, tense: Tense::Past, ..group("own") };
    assert_eq!(verb_words(&owning, Person::Third, Number::Singular, &st).err(), Some(Refused::ProgressiveStative));

    let future_modal = VerbGroup { tense: Tense::Future, modal: Some(Modal::Can), ..group("go") };
    assert_eq!(verb_words(&future_modal, Person::Third, Number::Singular, &st).err(), Some(Refused::ModalFuture));

    let unknown = group("blorp");
    assert_eq!(allowed(&unknown), Err(Refused::UnknownVerb));
}

#[test]
fn irregulars_are_used() {
    let forms = [
        ("be", "was", "been"),
        ("have", "had", "had"),
        ("do", "did", "done"),
        ("go", "went", "gone"),
        ("make", "made", "made"),
        ("take", "took", "taken"),
        ("see", "saw", "seen"),
        ("come", "came", "come"),
        ("eat", "ate", "eaten"),
        ("buy", "bought", "bought"),
    ];
    for (lemma, past, participle) in forms {
        assert_eq!(verb_form(lemma, VForm::Past), past, "past of {lemma}");
        assert_eq!(verb_form(lemma, VForm::Participle), participle, "participle of {lemma}");
    }
}

#[test]
fn can_and_not_are_one_word() {
    use super::plan::{ClauseType, Modal, Number, Person, Tense, VerbGroup};
    let v = VerbGroup { lemma: "go", tense: Tense::Present, perfect: false, progressive: false, passive: false, modal: Some(Modal::Can), negative: true };
    let w = super::verbgroup::verb_words(&v, Person::Third, Number::Singular, &ClauseType::Statement).expect("allowed");
    assert_eq!(w.words.join(" "), "cannot go");
}
