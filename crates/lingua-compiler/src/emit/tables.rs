//! The Rust tables of the lexicon and of the valency (docs/lingua.md 22.22): the texts `crates/lingua/build.rs` wrote into
//! `entries.rs` and `valency.rs`, character for character. The format strings are those of `build.rs`.
//!
//! A checked package is assumed. A name the legend or the lexicon lacks is still a `Diag`, never a panic.

use std::collections::BTreeSet;

use crate::schema::{Cat, Comp, Word};
use crate::{Diag, Legend, Package};

/// The texts of `entries.rs` (the lexicon, then the overlay) and of `valency.rs`.
pub struct Tables {
    pub entries: String,
    pub valency: String,
}

/// The two tables of `p`, with each concept given its place in `legend`.
pub fn tables(p: &Package, legend: &Legend) -> Result<Tables, Vec<Diag>> {
    let mut diags: Vec<Diag> = Vec::new();
    let entries = lexicon_text(p, legend, &mut diags);
    let valency = valency_text(p);
    if diags.is_empty() {
        Ok(Tables { entries, valency })
    } else {
        Err(diags)
    }
}

/// `ENTRIES`: the rows of the lexicon parts in manifest order. Then `VERB_OVERLAY`: the rows of the overlay verbs in
/// overlay order, each the lexicon's row of that verb with the overlay's concept.
fn lexicon_text(p: &Package, legend: &Legend, diags: &mut Vec<Diag>) -> String {
    let mut words: Vec<(&str, &Word)> = Vec::new();
    for (file, part) in &p.lexicon {
        for word in part.words.iter().filter(|word| !word.forms_only) {
            words.push((file.as_str(), word));
        }
    }

    let mut table = String::new();
    for &(file, word) in &words {
        let concept = match &word.concept {
            None => "None".to_string(),
            Some(name) => concept_expr(p, file, name.as_str(), legend, diags),
        };
        table.push_str(&entry(word, &concept));
    }
    let lexicon = format!(
        "/// Every entry: the present lexicon, every verb of the valency, every irregular word, the nouns of\n/// the legend and common adjectives and adverbs.\n#[allow(clippy::large_const_arrays)]\npub const ENTRIES: [Entry; {}] = [\n{table}];\n\
         /// The number of rows the package gives, counted by the compiler: the tests compare `ENTRIES` with it.\n#[cfg(test)]\npub const ENTRY_COUNT: usize = {};\n",
        words.len(),
        words.len()
    );

    let valency_lemmas: BTreeSet<&str> = p
        .valency
        .iter()
        .flat_map(|(_, part)| part.verbs.iter().map(|verb| verb.lemma.as_str()))
        .collect();
    let file = p.overlay.0.as_str();
    let mut overlay = String::new();
    let mut given = 0usize;
    for verb in &p.overlay.1.verbs {
        let lemma = verb.lemma.as_str();
        let concept = verb.concept.as_str();
        let found = words.iter().find(|hit| hit.1.cat == Cat::Verb && hit.1.lemma == lemma);
        let Some(&(_, word)) = found else {
            diags.push(fail(p, file, lemma, format!("{lemma} is no verb of the lexicon")));
            continue;
        };
        if word.concept.is_some() {
            diags.push(fail(p, file, lemma, format!("{lemma} has a concept already")));
            continue;
        }
        if !valency_lemmas.contains(lemma) {
            diags.push(fail(p, file, lemma, format!("{lemma} has no valency")));
            continue;
        }
        let Some(event) = legend.index(concept) else {
            diags.push(fail(p, file, concept, format!("unknown concept {concept}")));
            continue;
        };
        if !legend.events.contains(concept) {
            diags.push(fail(p, file, concept, format!("{concept} is no event")));
            continue;
        }
        overlay.push_str(&entry(word, &format!("Some(Concept({event}))")));
        given += 1;
    }
    let overlay = format!(
        "/// The verbs whose concept `languages/en/lexicon/overlay.ron` gives: each is the table's entry with that concept. `entries_for`\n/// serves these in place of the table's entries.\npub const VERB_OVERLAY: [Entry; {}] = [\n{overlay}];\n",
        given
    );
    format!("{lexicon}{overlay}")
}

/// `Some(Concept(N))` for a concept of the legend, N being its place; a name the legend lacks is a `Diag`.
fn concept_expr(p: &Package, file: &str, name: &str, legend: &Legend, diags: &mut Vec<Diag>) -> String {
    match legend.index(name) {
        Some(at) => format!("Some(Concept({at}))"),
        None => {
            diags.push(fail(p, file, name, format!("unknown concept {name}")));
            "None".to_string()
        }
    }
}

/// One `Entry` row of the table: the word, the concept expression, and the rest of the row as `build.rs` writes it.
fn entry(word: &Word, concept: &str) -> String {
    let lemma = &word.lemma;
    let cat = format!("{:?}", word.cat);
    let forms = old_forms(word);
    let irregular = if forms.is_empty() {
        "None".to_string()
    } else {
        let forms: Vec<String> = forms.iter().map(|form| format!("{form:?}")).collect();
        format!("Some(&[{}])", forms.join(", "))
    };
    let class = match word.class {
        None => "None".to_string(),
        Some(class) => format!("Some(VerbClass::{class:?})"),
    };
    let register = format!("{:?}", word.register);
    let level = format!("{:?}", word.level);
    let tail = format!("irregular: {irregular}, class: {class}, register: Register::{register}, level: Level::{level}");
    format!("    Entry {{ lemma: {lemma:?}, cat: Cat::{cat}, concept: {concept}, {tail} }},\n")
}

/// The old `irregular` column of a row, rebuilt from the typed forms: a verb's past and participle, a noun's plural (its
/// own lemma for a mass noun) or an adjective's comparative and superlative; the variant spellings of a verb or noun follow.
fn old_forms(word: &Word) -> Vec<&str> {
    let mut forms: Vec<&str> = Vec::new();
    match word.cat {
        Cat::Verb => {
            forms.extend(word.past.as_deref());
            forms.extend(word.part.as_deref());
        }
        Cat::Noun => {
            if word.mass {
                forms.push(word.lemma.as_str());
            } else {
                forms.extend(word.plural.as_deref());
            }
        }
        Cat::Adj => {
            forms.extend(word.comparative.as_deref());
            forms.extend(word.superlative.as_deref());
        }
        Cat::Adv => {}
    }
    if matches!(word.cat, Cat::Verb | Cat::Noun) {
        forms.extend(word.variants.iter().map(|(_, text)| text.as_str()));
    }
    forms
}

/// `VALENCY`: each verb of the valency parts in order, with its patterns.
fn valency_text(p: &Package) -> String {
    let mut rows = String::new();
    let mut count = 0usize;
    for (_, part) in &p.valency {
        for verb in &part.verbs {
            let lemma = verb.lemma.as_str();
            let class = format!("{:?}", verb.class);
            rows.push_str(&format!("    Valency {{ lemma: {lemma:?}, class: VerbClass::{class}, patterns: &[\n"));
            for pattern in &verb.patterns {
                let comps: Vec<String> = pattern.comps.iter().map(comp).collect();
                let roles: Vec<String> = pattern.roles.iter().map(|role| format!("Role::{role:?}")).collect();
                let example = pattern.example.as_str();
                let concept = pattern.concept.as_deref();
                rows.push_str(&format!(
                    "        Pattern {{ comps: &[{}], roles: &[{}], concept: {concept:?}, example: {example:?} }},\n",
                    comps.join(", "),
                    roles.join(", ")
                ));
            }
            rows.push_str("    ] },\n");
            count += 1;
        }
    }
    format!("/// The verbs that have a valency.\npub const VALENCY: [Valency; {count}] = [\n{rows}];\n/// The number of verbs the package gives, counted by the compiler: the tests compare `VALENCY` with it.\n#[cfg(test)]\npub const VALENCY_COUNT: usize = {count};\n")
}

/// The `Comp` expression of one complement: `Comp::Np`, or `Comp::Particle("away")` for a particle.
fn comp(c: &Comp) -> String {
    match c {
        Comp::Particle(word) => format!("Comp::Particle({word:?})"),
        other => format!("Comp::{other:?}"),
    }
}

/// A `Diag` about `name` in `file`. Its line is found in the file's text; 0 when the file cannot be read.
fn fail(p: &Package, file: &str, name: &str, message: String) -> Diag {
    let line = std::fs::read_to_string(p.root.join(file))
        .map(|text| crate::locate(&text, name))
        .unwrap_or(0);
    Diag { file: file.to_string(), line, message }
}

#[cfg(test)]
#[path = "tables_tests.rs"]
mod tests;
