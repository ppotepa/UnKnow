//! Counting the word forms of the lexicon that are written and read back, and their report.

use super::*;

/// The counts of the lexicon's word forms, and one line for each form that fails.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormCount {
    /// Lemma and category pairs of the lexicon.
    pub pairs: usize,
    /// Irregular forms listed in `irregular.rs`, and how many the writer writes as listed.
    pub listed: usize,
    pub listed_ok: usize,
    /// Forms the writer makes for each pair, and how many the reader gives back as the same lemma,
    /// category and features.
    pub forms: usize,
    pub read_ok: usize,
    /// One line per failure, listed ones first, then the forms read back.
    pub failures: Vec<String>,
}

/// The forms a lemma of a category has, as the writer makes them, with the features the reader
/// must give back for each. An adjective has no comparative where "more" and "most" are used.
fn forms_of(lemma: &str, cat: Cat) -> Vec<(String, Features)> {
    match cat {
        Cat::Verb => [VForm::Base, VForm::Third, VForm::Past, VForm::Participle, VForm::Ing]
            .into_iter()
            .map(|f| (verb_form(lemma, f), Features::Verb(f)))
            .collect(),
        Cat::Noun => [NForm::Singular, NForm::Plural].into_iter().map(|f| (noun_form(lemma, f), Features::Noun(f))).collect(),
        Cat::Adj => [AForm::Plain, AForm::Comparative, AForm::Superlative]
            .into_iter()
            .filter_map(|f| adj_form(lemma, f).map(|s| (s, Features::Adj(f))))
            .collect(),
        Cat::Adv => vec![(lemma.to_string(), Features::Other)],
    }
}

/// Counts the lexicon's word forms. Two checks, both over `lingua`'s public lexicon:
/// the irregular forms of `irregular.rs` must be written as listed; and every form the writer
/// makes for each lemma and category must be read back as that lemma, category and features.
pub fn lexicon_forms() -> FormCount {
    let mut failures = Vec::new();

    // (what, written, listed)
    let mut table: Vec<(String, String, &str)> = Vec::new();
    for (base, past, part) in IRREGULAR_VERBS {
        table.push((format!("verb {base} past"), verb_form(base, VForm::Past), past));
        table.push((format!("verb {base} participle"), verb_form(base, VForm::Participle), part));
    }
    for (sing, plural) in IRREGULAR_NOUNS {
        table.push((format!("noun {sing} plural"), noun_form(sing, NForm::Plural), plural));
    }
    for (base, comp, sup) in IRREGULAR_ADJS {
        table.push((format!("adjective {base} comparative"), adj_form(base, AForm::Comparative).unwrap_or_default(), comp));
        table.push((format!("adjective {base} superlative"), adj_form(base, AForm::Superlative).unwrap_or_default(), sup));
    }
    let listed = table.len();
    let mut listed_ok = 0;
    for (what, written, want) in &table {
        if written == want {
            listed_ok += 1;
        } else {
            failures.push(format!("not as listed | {what} | written \"{written}\" | listed \"{want}\""));
        }
    }

    let mut seen: BTreeSet<(&str, u8)> = BTreeSet::new();
    let (mut pairs, mut forms, mut read_ok) = (0, 0, 0);
    for e in ENTRIES.iter() {
        if !seen.insert((e.lemma, e.cat as u8)) {
            continue;
        }
        pairs += 1;
        for (form, features) in forms_of(e.lemma, e.cat) {
            forms += 1;
            let readings = analyse(&form);
            if readings.iter().any(|a| a.lemma == e.lemma && a.cat == e.cat && a.features == features) {
                read_ok += 1;
            } else {
                let got: Vec<String> = readings.iter().map(|a| format!("{} {:?} {:?}", a.lemma, a.cat, a.features)).collect();
                let got = if got.is_empty() { "none".to_string() } else { got.join("; ") };
                failures.push(format!("read back | {} {:?} {:?} written \"{form}\" | read as {got}", e.lemma, e.cat, features));
            }
        }
    }
    FormCount { pairs, listed, listed_ok, forms, read_ok, failures }
}

/// The report of the word forms: a header with what each count means, one line per failure, and
/// a summary with the per mille of each count and whether it meets its target (last line).
pub fn lexicon_forms_report(c: &FormCount) -> String {
    let mut out = vec![
        format!(
            "# word forms of the lexicon (crates/lingua/src/english/entry.rs: {} entries, {} lemma and category pairs; irregular.rs)",
            ENTRIES.len(),
            c.pairs
        ),
        "# written as listed: each irregular verb form (past, participle), noun plural and adjective form of irregular.rs, written by verb_form, noun_form or adj_form; the writer reads those tables, so this checks the lookup only".to_string(),
        "# read back: each form the writer makes for a lemma and category (verb: base, third, past, participle, -ing; noun: singular, plural; adjective: plain, comparative, superlative; adverb: itself) is read by analyse as that lemma, category and features; the reader and the writer share the forms, so this measures that the reader finds each lexicon form, not what it finds in a text".to_string(),
        "# targets of lingua.md section 11: written forms at least 99.5 percent, known forms read at least 99 percent".to_string(),
    ];
    out.extend(c.failures.iter().cloned());
    let share = |part: usize, whole: usize| {
        let pm = per_mille(part, whole);
        format!("{} of {} ({}.{} percent)", part, whole, pm / 10, pm % 10)
    };
    let verdict = |part: usize, whole: usize, target: usize| if part * 1000 >= whole * target { "yes" } else { "no" };
    out.push(format!(
        "written as listed {} | at least 99.5 percent: {} | read back {} | at least 99 percent: {}",
        share(c.listed_ok, c.listed),
        verdict(c.listed_ok, c.listed, WRITTEN_TARGET),
        share(c.read_ok, c.forms),
        verdict(c.read_ok, c.forms, READ_TARGET),
    ));
    join(&out)
}
