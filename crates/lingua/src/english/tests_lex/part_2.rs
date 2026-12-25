#[test]
fn valency_is_well_formed() {
    assert!(VALENCY.len() >= 240, "only {} verbs", VALENCY.len());
    let all = [VForm::Base, VForm::Third, VForm::Past, VForm::Participle, VForm::Ing];
    let mut with_event = 0;
    let mut problems = Vec::new();
    for v in VALENCY.iter() {
        assert!(!v.patterns.is_empty(), "{} has no pattern", v.lemma);
        let mut seen: Vec<&[Comp]> = Vec::new();
        for p in v.patterns {
            if p.comps.len() != p.roles.len() {
                problems.push(format!("{}: comps and roles differ in {:?}", v.lemma, p.example));
            }
            let words: Vec<String> = p
                .example
                .split(|c: char| !c.is_ascii_alphabetic())
                .filter(|w| !w.is_empty())
                .map(|w| w.to_ascii_lowercase())
                .collect();
            if !all.iter().any(|f| words.contains(&verb_form(v.lemma, *f))) {
                problems.push(format!("{}: no form of the verb in {:?}", v.lemma, p.example));
            }
            if seen.contains(&p.comps) && !p.comps.is_empty() {
                problems.push(format!("{}: pattern {:?} twice", v.lemma, p.comps));
            }
            seen.push(p.comps);
            if !p.example.ends_with('.') {
                problems.push(format!("{}: example {:?} does not end in a full stop", v.lemma, p.example));
            }
        }
        if let Some(c) = event_of(v.lemma) {
            with_event += 1;
            let sig = legend::signature(c);
            let mut allowed: Vec<Role> = sig.needs.iter().flatten().copied().collect();
            allowed.extend(sig.may.iter().copied());
            allowed.extend(Role::ALL.into_iter().filter(|r| *r == Role::Agent || crate::english::any_deed(*r)));
            for p in v.patterns {
                for r in p.roles {
                    let excused = ROLE_EXCEPTIONS.iter().any(|(l, role, _)| *l == v.lemma && role == r);
                    let own = p.concept.and_then(legend::concept).map(legend::signature);
                    let owned = own.is_some_and(|s| s.may.contains(r) || s.needs.iter().any(|a| a.contains(r)));
                    if !allowed.contains(r) && !owned && !excused {
                        problems.push(format!(
                            "{}: role {} is not in the signature of {} ({:?})",
                            v.lemma,
                            r.name(),
                            legend::name_of(c),
                            p.example
                        ));
                    }
                }
            }
        }
    }
    assert!(problems.is_empty(), "{} problems:\n{}", problems.len(), problems.join("\n"));
    assert!(with_event >= 50, "only {with_event} verbs matched an event");
    // Lemmas are unique.
    for (i, v) in VALENCY.iter().enumerate() {
        assert!(!VALENCY[..i].iter().any(|w| w.lemma == v.lemma), "{} twice", v.lemma);
    }
}

fn is_lower(s: &str) -> bool {
    !s.is_empty() && !s.starts_with(' ') && !s.ends_with(' ') && s.bytes().all(|b| b.is_ascii_lowercase() || b == b' ')
}

#[test]
fn every_entry_is_valid() {
    let mut keys: Vec<(&str, u8)> = ENTRIES.iter().map(|e| (e.lemma, e.cat as u8)).collect();
    keys.sort();
    for w in keys.windows(2) {
        assert!(w[0] != w[1], "two entries share {:?}", w[0]);
    }
    for e in ENTRIES.iter() {
        assert!(is_lower(e.lemma), "lemma {:?}", e.lemma);
        let fs = forms(e);
        assert!(!fs.is_empty());
        for (f, _) in &fs {
            assert!(is_lower(f), "{}: form {f:?}", e.lemma);
        }
        if let Some(c) = e.concept {
            assert!(legend::get(c).is_some(), "{}: concept {c:?} is not in the legend", e.lemma);
        }
        match (e.cat, e.irregular) {
            (Cat::Verb, Some(sl)) => {
                if let Some(t) = IRREGULAR_VERBS.iter().find(|t| t.0 == e.lemma) {
                    assert_eq!((sl[0], sl[1]), (t.1, t.2), "{}", e.lemma);
                }
                for f in sl.iter() {
                    assert!(
                        fs.iter().any(|(g, _)| g == f),
                        "{}: irregular form {f} is not among its forms",
                        e.lemma
                    );
                }
            }
            (Cat::Noun, Some(sl)) => assert_eq!(sl[0], noun_form(e.lemma, NForm::Plural), "{}", e.lemma),
            (Cat::Adj, Some(sl)) => {
                assert_eq!(Some(sl[0].to_string()), adj_form(e.lemma, AForm::Comparative), "{}", e.lemma);
                assert_eq!(Some(sl[1].to_string()), adj_form(e.lemma, AForm::Superlative), "{}", e.lemma);
            }
            (Cat::Adv, Some(_)) => panic!("{}: an adverb has no irregular forms", e.lemma),
            (_, None) => {}
        }
        if e.class.is_some() {
            assert_eq!(e.cat, Cat::Verb, "{}", e.lemma);
            assert_eq!(valency(e.lemma).map(|v| v.class), e.class, "{}", e.lemma);
        }
    }
    // Every verb of the valency and every irregular word has an entry.
    for v in VALENCY.iter() {
        let e: Vec<&Entry> = entries_for(v.lemma).filter(|e| e.cat == Cat::Verb).collect();
        assert_eq!(e.len(), 1, "{}", v.lemma);
        assert_eq!(e[0].class, Some(v.class));
    }
    for (b, _, _) in IRREGULAR_VERBS.iter() {
        assert!(entries_for(b).any(|e| e.cat == Cat::Verb), "{b}");
    }
    for (s, _) in IRREGULAR_NOUNS.iter() {
        assert!(entries_for(s).any(|e| e.cat == Cat::Noun), "{s}");
    }
    for (l, f, _) in VARIANT_VERBS.iter() {
        let e = entries_for(l).find(|e| e.cat == Cat::Verb).expect("variant verb has an entry");
        assert!(e.irregular.is_some_and(|s| s.contains(f)), "{l} {f}");
    }
    // The concept of every word of the present lexicon is the legend's, by the legend's own join.
    for l in LEX.iter() {
        let cat = if l.verb { Cat::Verb } else { Cat::Noun };
        let e = entries_for(l.w[0]).find(|e| e.cat == cat).unwrap_or_else(|| panic!("no entry for {}", l.w[0]));
        let c = e.concept.unwrap_or_else(|| panic!("{} has no concept", l.w[0]));
        let joined = format!("english {:?}", l.c);
        let row = legend::entry(c);
        let ok = row.joins.split(';').any(|j| j.trim() == joined) || row.name == format!("{:?}", l.c);
        assert!(ok, "{} joins {} but its legend row is {}", l.w[0], joined, row.name);
    }
    // Levels: the table spans the scale.
    for lv in [super::entry::Level::A1, super::entry::Level::B2, super::entry::Level::C1] {
        assert!(ENTRIES.iter().any(|e| e.level == lv));
    }
    assert!(ENTRIES.iter().any(|e| e.register == super::entry::Register::Formal));
    assert!(ENTRIES.iter().any(|e| e.register == super::entry::Register::Informal));
}

#[test]
fn present_lexicon_is_covered() {
    let covered = |spelling: &str, cat: Cat| ENTRIES.iter().any(|e| e.cat == cat && forms(e).iter().any(|(f, _)| f == spelling));
    let mut missing = Vec::new();
    for l in LEX.iter() {
        let (cat, spellings): (Cat, Vec<&str>) = if l.verb {
            (Cat::Verb, l.w.iter().copied().chain(l.alt.iter().copied()).collect())
        } else {
            (Cat::Noun, l.w[..2].iter().copied().chain(l.alt.iter().copied()).chain(l.alt_pl.iter().copied()).collect())
        };
        for s in spellings {
            if !s.is_empty() && !covered(s, cat) {
                missing.push(s);
            }
        }
    }
    assert!(missing.is_empty(), "no entry has these forms: {missing:?}");
}

/// Packet 3L vocabulary: the sense of an existing concept that the reader reads ("needs a hand"), as the
/// concept: the spelling the composer says is "help".
#[test]
fn help_has_its_senses() {
    use super::lexicon::{lookup, noun_word};
    use crate::concepts::Concept;
    use super::{Engine, LanguageEngine};
    assert_eq!(noun_word(Concept::Help, false), "help");
    for w in ["help", "hand"] {
        assert_eq!(lookup(w).noun, Some((Concept::Help, false)), "{w}");
    }
    let cx = super::LanguageContext::everything();
    let a = Engine.analyze("Do you know anyone who needs a hand?", &cx);
    assert!(a.unknown.is_empty(), "unknown {:?}", a.unknown);
    assert!(a.class_only.is_empty(), "class-only {:?}", a.class_only);
}
