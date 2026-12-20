use super::*;

const VERBS: [&str; 10] = ["be", "have", "do", "go", "give", "take", "buy", "sell", "see", "eat"];

fn text(words: &[String]) -> Vec<&str> {
    words.iter().map(String::as_str).collect()
}

/// Every verb group of 4L3 for the ten verbs: composed, read back, and the same parameters
/// among the readings. Prints the counts and the ambiguous word sequences.
#[test]
fn every_verb_group_reads_back() {
    let (mut total, mut composed, mut refused, mut read_back) = (0usize, 0usize, 0usize, 0usize);
    let mut statements = 0usize;
    let mut statement_sets = 0usize;
    let mut ambiguous_groups: Vec<String> = Vec::new();
    let mut ambiguous_agreement = 0usize;
    let mut ambiguous_form = 0usize;
    for lemma in VERBS {
        for r in verb_space(lemma) {
            total += 1;
            let Some(words) = compose_verb(&r) else {
                refused += 1;
                continue;
            };
            composed += 1;
            if r.form == Form::Statement {
                statement_sets += 1;
            }
            let canonical = canon_verb(r.clone());
            assert_eq!(compose_verb(&canonical).as_ref(), Some(&words), "canon_verb changes the words of {r:?}");
            let readings = read_verb_group(&text(&words));
            if readings.contains(&canonical) {
                read_back += 1;
                if r.form == Form::Statement {
                    statements += 1;
                }
            } else {
                panic!("not read back: {:?} as {:?}", words, r);
            }
            let mut groups: Vec<&VerbGroup> = Vec::new();
            let mut forms: Vec<Form> = Vec::new();
            let mut pairs: Vec<(&VerbGroup, Form)> = Vec::new();
            for x in &readings {
                if !groups.contains(&&x.group) {
                    groups.push(&x.group);
                }
                if !forms.contains(&x.form) {
                    forms.push(x.form);
                }
                if !pairs.contains(&(&x.group, x.form)) {
                    pairs.push((&x.group, x.form));
                }
            }
            if groups.len() > 1 {
                ambiguous_groups.push(format!("{} [{} groups]", words.join(" "), groups.len()));
            }
            if forms.len() > 1 {
                ambiguous_form += 1;
            }
            if readings.len() > pairs.len() {
                ambiguous_agreement += 1;
            }
        }
    }
    println!("verb groups: {total} parameter sets, {refused} refused by 4L3, {read_back} of {composed} composed read back");
    println!("statements: {statements} of {statement_sets} read back");
    println!("verb words read as two or more different groups: {}", ambiguous_groups.len());
    println!("verb words read as both statement and question (subject removed): {ambiguous_form}");
    println!("verb words read with two or more agreements: {ambiguous_agreement}");
    let mut seen: Vec<&String> = ambiguous_groups.iter().collect();
    seen.sort();
    seen.dedup();
    for s in seen.iter().take(40) {
        println!("  {s}");
    }
    assert_eq!(read_back, composed);
    assert!(composed > 0);
}

#[test]
fn go_twelve_forms_read_back_as_the_plan() {
    let go = |tense: Tense, perfect: bool, progressive: bool| VerbGroup {
        lemma: "go",
        tense,
        perfect,
        progressive,
        passive: false,
        modal: None,
        negative: false,
    };
    let r = read_verb_group(&["has", "gone"]);
    assert!(r.iter().any(|x| x.group == go(Tense::Present, true, false) && x.person == Person::Third));
    let r = read_verb_group(&["will", "have", "been", "going"]);
    assert!(r.iter().any(|x| x.group == go(Tense::Future, true, true)));
    assert!(read_verb_group(&["knows", "going"]).is_empty());
}

/// Every noun group of 4L4 over the nouns of the lexicon: determiner, quantity, number, and
/// pronouns and names; then the adjectives and an "of" phrase over the same nouns.
#[test]
fn every_noun_group_reads_back() {
    let mut nouns: Vec<&'static str> = Vec::new();
    for e in ENTRIES.iter().filter(|e| e.cat == Cat::Noun) {
        if !nouns.contains(&e.lemma) {
            nouns.push(e.lemma);
        }
    }
    let quantities: [Option<u32>; 8] = [None, Some(0), Some(1), Some(2), Some(3), Some(12), Some(13), Some(20)];
    // The groups are collected first and checked on a pool of threads (each is independent).
    let mut groups: Vec<NounGroup> = Vec::new();
    for lemma in &nouns {
        for det in det_space() {
            for q in quantities {
                for number in [Number::Singular, Number::Plural] {
                    if q.is_some() && number == Number::Plural {
                        continue;
                    }
                    let g = NounGroup {
                        det: det.clone(),
                        adjectives: Vec::new(),
                        head: NounHead::Noun(lemma),
                        number,
                        quantity: q,
                        of: None,
                        relative: None,
                        and: None,
                    };
                    groups.push(g);
                }
            }
        }
    }
    // Adjectives and an "of" phrase, with the determiners "the", "a" and "my" and a quantity.
    let old = adjective_of("old").expect("old is an adjective");
    let big = adjective_of("big").expect("big is an adjective");
    let smith = NounGroup {
        det: Det::The,
        adjectives: Vec::new(),
        head: NounHead::Noun("smith"),
        number: Number::Singular,
        quantity: None,
        of: None,
        relative: None,
        and: None,
    };
    for lemma in &nouns {
        for (adjectives, q) in [(vec![old], None), (vec![big, old], None), (vec![old], Some(2))] {
            for det in [Det::The, Det::A] {
                let base = NounGroup {
                    det: det.clone(),
                    adjectives: adjectives.clone(),
                    head: NounHead::Noun(lemma),
                    number: Number::Singular,
                    quantity: q,
                    of: None,
                    relative: None,
                    and: None,
                };
                groups.push(base.clone());
                let with_of = NounGroup { of: Some(Box::new(smith.clone())), ..base };
                groups.push(with_of);
            }
        }
    }
    // Pronouns (each with the determiner and quantity the composer throws away) and names.
    for p in pronoun_space() {
        let g = NounGroup {
            det: Det::None,
            adjectives: Vec::new(),
            head: NounHead::Pronoun(p.clone()),
            number: p.number.clone(),
            quantity: None,
            of: None,
            relative: None,
            and: None,
        };
        groups.push(g);
    }
    for name in ["Anna", "Bram", "Oskar"] {
        let g = NounGroup {
            det: Det::None,
            adjectives: Vec::new(),
            head: NounHead::Name(name.to_string()),
            number: Number::Singular,
            quantity: None,
            of: None,
            relative: None,
            and: None,
        };
        groups.push(g);
    }
    let composed = groups.len();
    let mut ambiguous: Vec<String> = crate::testpar::in_parallel(&groups, |g| {
        let words = compose_noun(g);
        let canonical = canon(g.clone());
        assert_eq!(compose_noun(&canonical), words, "canon changes the words of {g:?}");
        let readings = read_noun_group(&text(&words));
        assert!(readings.contains(&canonical), "not read back: {words:?} as {g:?}; got {readings:?}");
        (readings.len() > 1).then(|| format!("{} [{}]", words.join(" "), readings.len()))
    })
    .into_iter()
    .flatten()
    .collect();
    let read_back = composed;
    println!("noun groups: {read_back} of {composed} composed read back");
    println!("noun word sequences with two or more canonical readings: {}", ambiguous.len());
    ambiguous.sort();
    ambiguous.dedup();
    for s in ambiguous.iter().take(40) {
        println!("  {s}");
    }
    assert_eq!(read_back, composed);
}

/// A noun group cut short (a lone determiner or quantity, a dangling "of") and a group with a multibyte word
/// read as nothing or as the one thing they are, and never panic on a byte offset.
#[test]
fn a_cut_noun_group_is_no_reading_and_a_multibyte_name_is_read_whole() {
    let cut: [&[&str]; 9] = [
        &[],
        &["the"],
        &["two"],
        &["of"],
        &["of", "bread"],
        &["bread", "of"],
        &["bread", "of", "the"],
        &["the", "Zo\u{eb}"],
        &["the", "caf\u{e9}"],
    ];
    for words in cut {
        assert!(read_noun_group(words).is_empty(), "{words:?} is read as {:?}", read_noun_group(words));
    }
    let read = read_noun_group(&["Zo\u{eb}"]);
    assert_eq!(read.len(), 1, "{read:?}");
    assert_eq!(read[0].head, NounHead::Name("Zo\u{eb}".to_string()));
}
