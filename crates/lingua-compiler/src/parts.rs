//! The parts every grammar may use (`parts` of the manifest): which of them a grammar takes.

use crate::check::symbols;
use crate::schema::{GrammarFile, Item};
use std::collections::BTreeSet;

/// The name of a rule or a part, and the texts of its alternatives; none for a block.
pub(crate) fn alternatives(item: &Item) -> Option<(&str, Vec<&str>)> {
    match item {
        Item::Rule(rule) => Some((rule.name.as_str(), rule.alts.iter().map(String::as_str).collect())),
        Item::Part(part) => Some((part.name.as_str(), part.alts.iter().map(|a| a.say.as_str()).collect())),
        Item::Template(_) | Item::Construction(_) => None,
    }
}

/// The symbols an item names: those of the alternatives of a rule, of the `seq` of a block and of the arguments it gives a template.
fn named(item: &Item) -> Vec<String> {
    let texts: Vec<&str> = match item {
        Item::Template(block) | Item::Construction(block) => {
            block.seq.iter().chain(block.template.iter().flat_map(|t| t.args.iter())).map(String::as_str).collect()
        }
        rule => alternatives(rule).map_or_else(Vec::new, |(_, alts)| alts),
    };
    texts.into_iter().flat_map(symbols).map(str::to_string).collect()
}

/// The files of parts cut to what the files of a grammar name, directly or through another part, in the order of the parts. A
/// file nothing is taken from is left out, so a grammar whose classes a part needs and lacks is not troubled by it.
pub(crate) fn used(parts: &[(String, GrammarFile)], files: &[(String, GrammarFile)]) -> Vec<(String, GrammarFile)> {
    let mut wanted: BTreeSet<String> = files.iter().flat_map(|(_, f)| f.items.iter()).flat_map(named).collect();
    loop {
        let before = wanted.len();
        for item in parts.iter().flat_map(|(_, f)| f.items.iter()) {
            if alternatives(item).is_some_and(|(name, _)| wanted.contains(name)) {
                wanted.extend(named(item));
            }
        }
        if wanted.len() == before {
            break;
        }
    }
    parts
        .iter()
        .map(|(rel, file)| {
            let items = file.items.iter().filter(|i| alternatives(i).is_some_and(|(name, _)| wanted.contains(name))).cloned().collect();
            (rel.clone(), GrammarFile { header: None, items })
        })
        .filter(|(_, file)| !file.items.is_empty())
        .collect()
}
