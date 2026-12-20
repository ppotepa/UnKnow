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

// ---- B03C: agreement, negation, irregular verbs and refusals (O04.01, O04.03, O04.04, O04.06) ----

/// I, you, she, they and we, with their person and number.
fn subjects() -> [(&'static str, Person, Number); 5] {
    [
        ("I", Person::First, Number::Singular),
        ("you", Person::Second, Number::Singular),
        ("she", Person::Third, Number::Singular),
        ("they", Person::Third, Number::Plural),
        ("we", Person::First, Number::Plural),
    ]
}

/// The sentence (without a complement) of the group for each of the five subjects, in a kind of clause.
fn for_each_subject(v: &VerbGroup, kind: &ClauseType) -> Vec<String> {
    subjects()
        .into_iter()
        .map(|(word, person, number)| {
            let w = verb_words(v, person, number, kind).expect("the group is allowed");
            sentence(&w, word)
        })
        .collect()
}

#[test]
fn the_verb_and_its_auxiliary_agree_with_i_you_she_they_and_we() {
    let (st, yn) = (ClauseType::Statement, ClauseType::YesNo);
    let sell = group("sell");
    assert_eq!(for_each_subject(&sell, &st), ["I sell", "You sell", "She sells", "They sell", "We sell"]);
    assert_eq!(for_each_subject(&sell, &yn), ["Do I sell", "Do you sell", "Does she sell", "Do they sell", "Do we sell"]);
    let sold = VerbGroup { tense: Tense::Past, ..group("sell") };
    assert_eq!(for_each_subject(&sold, &st), ["I sold", "You sold", "She sold", "They sold", "We sold"]);
    assert_eq!(for_each_subject(&sold, &yn), ["Did I sell", "Did you sell", "Did she sell", "Did they sell", "Did we sell"]);

    let be = group("be");
    assert_eq!(for_each_subject(&be, &st), ["I am", "You are", "She is", "They are", "We are"]);
    assert_eq!(for_each_subject(&be, &yn), ["Am I", "Are you", "Is she", "Are they", "Are we"]);
    let was = VerbGroup { tense: Tense::Past, ..group("be") };
    assert_eq!(for_each_subject(&was, &st), ["I was", "You were", "She was", "They were", "We were"]);
    assert_eq!(for_each_subject(&was, &yn), ["Was I", "Were you", "Was she", "Were they", "Were we"]);

    let bought = VerbGroup { perfect: true, ..group("buy") };
    assert_eq!(
        for_each_subject(&bought, &st),
        ["I have bought", "You have bought", "She has bought", "They have bought", "We have bought"]
    );
    assert_eq!(
        for_each_subject(&bought, &yn),
        ["Have I bought", "Have you bought", "Has she bought", "Have they bought", "Have we bought"]
    );
    let buying = VerbGroup { progressive: true, ..group("buy") };
    assert_eq!(
        for_each_subject(&buying, &st),
        ["I am buying", "You are buying", "She is buying", "They are buying", "We are buying"]
    );
    assert_eq!(
        for_each_subject(&buying, &yn),
        ["Am I buying", "Are you buying", "Is she buying", "Are they buying", "Are we buying"]
    );
    // The negated forms agree the same way: the operator is the one that takes the "not".
    let not_sell = VerbGroup { negative: true, ..group("sell") };
    assert_eq!(
        for_each_subject(&not_sell, &st),
        ["I do not sell", "You do not sell", "She does not sell", "They do not sell", "We do not sell"]
    );
    let not_be = VerbGroup { negative: true, ..group("be") };
    assert_eq!(
        for_each_subject(&not_be, &st),
        ["I am not", "You are not", "She is not", "They are not", "We are not"]
    );
}

#[test]
fn the_irregular_verbs_keep_one_inflection_in_every_group() {
    let (st, yn) = (ClauseType::Statement, ClauseType::YesNo);
    let third = |v: &VerbGroup, kind: &ClauseType| {
        let w = verb_words(v, Person::Third, Number::Singular, kind).expect("allowed");
        sentence(&w, "she")
    };
    let give = group("give");
    assert_eq!(third(&VerbGroup { tense: Tense::Past, ..give.clone() }, &st), "She gave");
    assert_eq!(third(&VerbGroup { perfect: true, ..give.clone() }, &st), "She has given");
    assert_eq!(third(&VerbGroup { perfect: true, tense: Tense::Past, ..give.clone() }, &st), "She had given");
    assert_eq!(third(&VerbGroup { passive: true, perfect: true, ..give.clone() }, &st), "She has been given");
    // After "did" the verb is the base form: never "did gave".
    assert_eq!(third(&VerbGroup { tense: Tense::Past, ..give.clone() }, &yn), "Did she give");
    assert_eq!(third(&VerbGroup { tense: Tense::Past, negative: true, ..give.clone() }, &st), "She did not give");
    let buy = group("buy");
    assert_eq!(third(&VerbGroup { tense: Tense::Past, ..buy.clone() }, &st), "She bought");
    assert_eq!(third(&VerbGroup { perfect: true, ..buy.clone() }, &st), "She has bought");
    assert_eq!(third(&VerbGroup { passive: true, tense: Tense::Past, ..buy.clone() }, &st), "She was bought");
    assert_eq!(third(&VerbGroup { passive: true, perfect: true, ..buy.clone() }, &st), "She has been bought");
    assert_eq!(third(&VerbGroup { progressive: true, ..buy.clone() }, &st), "She is buying");
    assert_eq!(third(&VerbGroup { modal: Some(Modal::Should), perfect: true, ..buy }, &st), "She should have bought");
    // Habitual, ongoing and completed readings of one verb are three different groups.
    let bake = group("bake");
    assert_eq!(third(&bake, &st), "She bakes");
    assert_eq!(third(&VerbGroup { progressive: true, ..bake.clone() }, &st), "She is baking");
    assert_eq!(third(&VerbGroup { perfect: true, ..bake.clone() }, &st), "She has baked");
    assert_eq!(third(&VerbGroup { tense: Tense::Past, ..bake }, &st), "She baked");
}

#[test]
fn a_negation_is_written_once_in_every_group_that_can_be_written() {
    let modals = [None, Some(Modal::Can), Some(Modal::Could), Some(Modal::May), Some(Modal::Might), Some(Modal::Must), Some(Modal::Should), Some(Modal::Would)];
    let is_not = |w: &String| w == "not" || w == "cannot";
    let mut written = 0;
    for kind in [ClauseType::Statement, ClauseType::YesNo] {
        for tense in [Tense::Present, Tense::Past, Tense::Future] {
            for (perfect, progressive, passive) in
                [(false, false, false), (true, false, false), (false, true, false), (true, true, false), (false, false, true), (true, false, true), (false, true, true)]
            {
                for modal in &modals {
                    let positive = VerbGroup { lemma: "sell", tense: tense.clone(), perfect, progressive, passive, modal: modal.clone(), negative: false };
                    let negative = VerbGroup { negative: true, ..positive.clone() };
                    // Negation never changes whether a group may be written.
                    assert_eq!(allowed(&positive), allowed(&negative), "{positive:?}");
                    let Ok(p) = verb_words(&positive, Person::Third, Number::Singular, &kind) else { continue };
                    let n = verb_words(&negative, Person::Third, Number::Singular, &kind).expect("the negative of a group that is written");
                    assert_eq!(p.words.iter().filter(|w| is_not(w)).count(), 0, "{positive:?}");
                    assert_eq!(n.words.iter().filter(|w| is_not(w)).count(), 1, "{negative:?}: {:?}", n.words);
                    assert_eq!(p.subject_after, n.subject_after, "{negative:?}");
                    written += 1;
                }
            }
        }
    }
    assert!(written > 100, "only {written} groups were written");
}

#[test]
fn a_negated_lexical_or_auxiliary_predicate_says_not_after_its_operator() {
    let st = ClauseType::Statement;
    let said_not = |v: VerbGroup, kind: &ClauseType| {
        let w = verb_words(&v, Person::Third, Number::Singular, kind).expect("allowed");
        sentence(&w, "she")
    };
    let neg = |lemma: &'static str| VerbGroup { negative: true, ..group(lemma) };
    // A lexical verb takes "do"; an auxiliary takes the "not" itself.
    assert_eq!(said_not(neg("sell"), &st), "She does not sell");
    assert_eq!(said_not(VerbGroup { tense: Tense::Past, ..neg("sell") }, &st), "She did not sell");
    assert_eq!(said_not(neg("be"), &st), "She is not");
    assert_eq!(said_not(VerbGroup { perfect: true, ..neg("sell") }, &st), "She has not sold");
    assert_eq!(said_not(VerbGroup { progressive: true, ..neg("sell") }, &st), "She is not selling");
    assert_eq!(said_not(VerbGroup { passive: true, tense: Tense::Past, ..neg("sell") }, &st), "She was not sold");
    assert_eq!(said_not(VerbGroup { tense: Tense::Future, ..neg("sell") }, &st), "She will not sell");
    assert_eq!(said_not(VerbGroup { modal: Some(Modal::Should), perfect: true, ..neg("sell") }, &st), "She should not have sold");
    assert_eq!(said_not(VerbGroup { modal: Some(Modal::Can), ..neg("sell") }, &st), "She cannot sell");
    // A command takes "do not" for a lexical verb, and for "be" too; it has no subject.
    let command = |lemma: &'static str| verb_words(&neg(lemma), Person::Second, Number::Singular, &ClauseType::Command).expect("allowed");
    assert_eq!(command("sell").words, ["do", "not", "sell"]);
    assert_eq!(command("be").words, ["do", "not", "be"]);
    assert_eq!(command("sell").subject_after, 0);
}

#[test]
fn a_negated_question_keeps_the_negation_after_the_subject() {
    let yn = ClauseType::YesNo;
    let ask = |v: VerbGroup| {
        let w = verb_words(&v, Person::Third, Number::Singular, &yn).expect("allowed");
        sentence(&w, "she")
    };
    let neg = |lemma: &'static str| VerbGroup { negative: true, ..group(lemma) };
    assert_eq!(ask(VerbGroup { tense: Tense::Past, ..neg("sell") }), "Did she not sell");
    assert_eq!(ask(VerbGroup { perfect: true, ..neg("sell") }), "Has she not sold");
    assert_eq!(ask(VerbGroup { progressive: true, ..neg("sell") }), "Is she not selling");
    // "can" and "not" are one word only in a statement: "cannot she sell" is not English.
    assert_eq!(ask(VerbGroup { modal: Some(Modal::Can), ..neg("sell") }), "Can she not sell");
    assert_eq!(ask(VerbGroup { modal: Some(Modal::Can), tense: Tense::Past, ..neg("sell") }), "Could she not sell");
}

#[test]
fn a_form_that_is_already_inflected_is_no_verb_of_the_lexicon() {
    for inflected in ["gave", "given", "gived", "bought", "sold", "went", "selling"] {
        let v = group(inflected);
        assert_eq!(allowed(&v), Err(Refused::UnknownVerb), "{inflected}");
        assert_eq!(verb_words(&v, Person::Third, Number::Singular, &ClauseType::Statement).err(), Some(Refused::UnknownVerb));
    }
}

#[test]
fn a_negation_does_not_make_an_impossible_group_possible() {
    let st = ClauseType::Statement;
    let cases = [
        (VerbGroup { negative: true, progressive: true, ..group("know") }, Refused::ProgressiveStative),
        (VerbGroup { negative: true, passive: true, ..group("go") }, Refused::PassiveIntransitive),
        (VerbGroup { negative: true, tense: Tense::Future, modal: Some(Modal::Must), ..group("sell") }, Refused::ModalFuture),
    ];
    for (v, why) in cases {
        assert_eq!(verb_words(&v, Person::Third, Number::Singular, &st).err(), Some(why), "{v:?}");
    }
}

// ---- R5.1 S1.6: agreement of a plural subject of any person across auxiliaries, and embedded questions (O04.01, O04.05, O04.06) ----

#[test]
fn a_plural_subject_of_every_person_takes_the_plural_operator_in_every_group() {
    // A compound subject is plural for the verb whatever its person: "you and I", "Mira and I", "Mira and Tom".
    for person in [Person::First, Person::Second, Person::Third] {
        let words = |v: &VerbGroup, kind: &ClauseType| verb_words(v, person.clone(), Number::Plural, kind).expect("allowed").words.join(" ");
        let st = ClauseType::Statement;
        assert_eq!(words(&group("be"), &st), "are", "{person:?}");
        assert_eq!(words(&VerbGroup { tense: Tense::Past, ..group("be") }, &st), "were", "{person:?}");
        assert_eq!(words(&VerbGroup { perfect: true, ..group("buy") }, &st), "have bought", "{person:?}");
        assert_eq!(words(&VerbGroup { perfect: true, tense: Tense::Past, ..group("buy") }, &st), "had bought", "{person:?}");
        assert_eq!(words(&VerbGroup { progressive: true, ..group("buy") }, &st), "are buying", "{person:?}");
        assert_eq!(words(&VerbGroup { progressive: true, tense: Tense::Past, ..group("buy") }, &st), "were buying", "{person:?}");
        assert_eq!(words(&VerbGroup { passive: true, tense: Tense::Past, ..group("sell") }, &st), "were sold", "{person:?}");
        assert_eq!(words(&VerbGroup { negative: true, ..group("sell") }, &st), "do not sell", "{person:?}");
        assert_eq!(words(&VerbGroup { negative: true, tense: Tense::Past, ..group("sell") }, &st), "did not sell", "{person:?}");
        assert_eq!(words(&group("sell"), &ClauseType::YesNo), "do sell", "{person:?}");
        // A modal and a future take no agreement at all.
        assert_eq!(words(&VerbGroup { modal: Some(Modal::Should), ..group("sell") }, &st), "should sell", "{person:?}");
        assert_eq!(words(&VerbGroup { tense: Tense::Future, negative: true, ..group("sell") }, &st), "will not sell", "{person:?}");
    }
}

#[test]
fn an_embedded_question_with_an_irregular_verb_keeps_the_inflection_and_the_do_support_of_a_statement() {
    use super::order::clause_words;
    use super::plan::{AdjunctKind, Arg, Clause, Det, Function, NounGroup, NounHead};
    use crate::mcl::Role;
    let np = |head: NounHead| Arg::Noun(NounGroup { det: Det::None, adjectives: Vec::new(), head, number: Number::Singular, quantity: None, of: None, relative: None, and: None });
    let asked = || np(NounHead::Noun("?"));
    let mira = || np(NounHead::Name("Mira".to_string()));
    let bread = || np(NounHead::Noun("bread"));
    let past = |lemma: &'static str, negative: bool| VerbGroup { tense: Tense::Past, negative, ..group(lemma) };
    let know_that = |inner: Clause, role: Role| Clause {
        kind: ClauseType::YesNo,
        verb: group("know"),
        args: vec![(Function::Subject, np(NounHead::Pronoun(super::plan::Pronoun { person: Person::Second, number: Number::Singular, case: super::plan::Case::Subject, sex: None }))), (Function::Object, Arg::Clause(Box::new(inner), super::plan::Embed::Wh(role)))],
        adjuncts: Vec::new(),
        joined: Vec::new(),
    };
    let said = |c: &Clause| clause_words(c).expect("ordered").join(" ");
    // The subject is asked: no auxiliary, the irregular past of the verb itself ("who gave"), and after "not" the base form.
    for (negative, want) in [(false, "do you know who gave bread"), (true, "do you know who did not give bread")] {
        let inner = Clause { kind: ClauseType::Wh(Role::Agent), verb: past("give", negative), args: vec![(Function::Subject, asked()), (Function::Object, bread())], adjuncts: Vec::new(), joined: Vec::new() };
        assert_eq!(said(&know_that(inner, Role::Agent)), want);
    }
    // The place is asked: statement order, the subject before the verb, the irregular past or the do-support with a base form.
    for (negative, want) in [(false, "do you know where Mira bought bread"), (true, "do you know where Mira did not buy bread")] {
        let inner = Clause { kind: ClauseType::Wh(Role::Place), verb: past("buy", negative), args: vec![(Function::Subject, mira()), (Function::Object, bread())], adjuncts: vec![(AdjunctKind::Place, asked())], joined: Vec::new() };
        let words = said(&know_that(inner, Role::Place));
        assert_eq!(words, want);
        assert!(!words.contains("bought") || !negative, "no inflected form after do-support: {words}");
    }
}
