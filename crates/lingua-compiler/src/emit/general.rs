//! `general_classes.rs`, `core_words.rs` and `word_lists.rs`: the tables of words kept beside the lexicon, as the
//! constants the engine reads (docs/lingua.md 22.22).

use crate::diag::{file_of, Cursor};
use crate::{Diag, Legend, Package};

/// The text of `general_classes.rs`: the table `CLASSES`, the classes of every part in manifest order. A concept the
/// legend lacks is a `Diag`.
pub(super) fn classes(p: &Package, legend: &Legend) -> Result<String, Vec<Diag>> {
    let mut diags: Vec<Diag> = Vec::new();
    let mut table = String::new();
    for (file, part) in &p.general {
        let mut cursor = Cursor::new(p.texts.get(file).map_or("", String::as_str));
        for class in &part.classes {
            let line = cursor.next(Some("name"), &class.name);
            let mut unknown = |concept: &str, line: u32| {
                if !legend.names.iter().any(|name| name == concept) {
                    diags.push(Diag::new(file_of(&p.root, file), line, format!("unknown concept {concept}")));
                }
            };
            unknown(&class.concept, line);
            let reading = match &class.reading {
                Some(name) => format!("Some(EConcept::{name})"),
                None => "None".to_string(),
            };
            let own: Vec<String> = class
                .own
                .iter()
                .map(|word| {
                    let concept = word.concept.as_deref().unwrap_or("");
                    if !concept.is_empty() {
                        unknown(concept, cursor.clone().next(Some("word"), &word.word).max(line));
                    }
                    format!("({:?}, {:?}, &[{}])", word.word, concept, strings(&word.forms))
                })
                .collect();
            table.push_str(&format!(
                "    Class {{ name: {:?}, cat: Cat::{:?}, concept: {:?}, reading: {reading}, plain: &[{}], own: &[{}] }},\n",
                class.name,
                class.cat,
                class.concept,
                strings(&class.plain),
                own.join(", ")
            ));
        }
    }
    if diags.is_empty() {
        Ok(format!("pub const CLASSES: &[Class] = &[\n{table}];\n"))
    } else {
        Err(diags)
    }
}

/// The text of `core_words.rs`: the table `LEX`, one row a line.
pub(super) fn core(p: &Package) -> Result<String, Vec<Diag>> {
    let mut table = String::new();
    for (_, part) in &p.core {
        for row in &part.rows {
            let mut forms: Vec<String> = row.forms.iter().map(|form| format!("{form:?}")).collect();
            while forms.len() < 5 {
                forms.push("\"\"".to_string());
            }
            let gen = match &row.gen {
                Some(name) => format!("Some({name})"),
                None => "None".to_string(),
            };
            table.push_str(&format!(
                "    Lex {{ c: {}, verb: {}, w: [{}], alt: &[{}], alt_pl: &[{}], gen: {gen}, mass: {}, person: {} }},\n",
                row.concept,
                row.verb,
                forms.join(", "),
                strings(&row.alt),
                strings(&row.alt_pl),
                row.mass,
                row.person
            ));
        }
    }
    Ok(format!("pub const LEX: &[Lex] = &[\n{table}];\n"))
}

/// The text of `word_lists.rs`: the macros `word_list!` and `pair_list!`, one arm for each named list. The lists of
/// every file come in manifest order, the word lists first, then the pair lists. A pair list takes the name of the
/// type of its second items, so that the engine chooses the path.
pub(super) fn lists(p: &Package) -> Result<String, Vec<Diag>> {
    if p.lists.is_empty() {
        return Ok(String::new());
    }
    let mut words = String::new();
    for (_, lists) in &p.lists {
        for list in &lists.words {
            words.push_str(&format!("    ({}) => {{\n        [{}]\n    }};\n", list.name, strings(&list.words)));
        }
    }
    let mut pairs = String::new();
    for (_, lists) in &p.lists {
        for list in &lists.pairs {
            let rows: Vec<String> = list.rows.iter().map(|(word, variant)| format!("({word:?}, $t::{variant})")).collect();
            pairs.push_str(&format!("    ({}, $t:ident) => {{\n        [{}]\n    }};\n", list.name, rows.join(", ")));
        }
    }
    Ok(format!("macro_rules! word_list {{\n{words}}}\n\nmacro_rules! pair_list {{\n{pairs}}}\n"))
}

/// `"a", "b"`: each string as Rust writes it.
fn strings(items: &[String]) -> String {
    items.iter().map(|item| format!("{item:?}")).collect::<Vec<_>>().join(", ")
}

#[cfg(test)]
#[path = "general_tests.rs"]
mod tests;
