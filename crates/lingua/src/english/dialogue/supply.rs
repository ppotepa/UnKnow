//! A phrase asked alone ("Your trade?", "The well?", "Tired?"): the rows of the turns whose `means` is
//! `supply CLASS|WORDS` say which words were left out of which phrase. Nothing here names a word of English.

use super::*;

/// What a row asks of the phrase before it supplies its words.
pub(in crate::english) struct Supplied {
    /// The whole question, as if said.
    pub line: String,
    /// The row serves only a phrase no reader takes for a question of its own.
    pub only_unread: bool,
}

/// The whole questions the line may be short for, in the order of the rows; none for a line that asks nothing.
pub(in crate::english) fn supplied(text: &str) -> Vec<Supplied> {
    let text = text.trim();
    let Some(said) = text.strip_suffix('?') else { return Vec::new() };
    let Some((words, false)) = prepared(text) else { return Vec::new() };
    let g = grammar();
    // every parse, not the best alone: a row of fixed words that reads the line must not hide the rows that supply to it
    let mut parses = graph::alternatives_noted(g, &words, &graph::tokens(g, &words)).parses;
    parses.sort_by_key(|p| p.construction);
    parses.iter().filter_map(|p| {
        let (class, frame) = g.constructions()[p.construction].means.strip_prefix("supply ")?.split_once('|')?;
        let node = &p.tree.nodes[p.tree.find("x")?];
        let phrase = words.get(node.from..node.to)?;
        // a name that ends in the word of a place is the place's ("Venner Farm"), and no person's
        let of_a_place = || phrase.last().and_then(|w| super::super::lexicon::lookup(&w.text.to_lowercase()).noun)
            .and_then(|(c, _)| crate::mcl::legend::get(c.mcl())).is_some_and(|e| e.class == crate::mcl::legend::Class::Place);
        if class == "name" && of_a_place() {
            return None;
        }
        if !matches!(class, "any" | "unread" | "name") {
            let (concept, _) = super::super::lexicon::lookup(&phrase.last()?.text.to_lowercase()).noun?;
            let of = format!("{:?}", crate::mcl::legend::get(concept.mcl())?.class);
            if !class.split(',').any(|c| c == of) {
                return None;
            }
        }
        let asked = said.get(phrase.first()?.span.0..phrase.last()?.span.1)?;
        Some(Supplied { line: format!("{frame} {asked}?"), only_unread: matches!(class, "unread" | "name") })
    }).collect()
}
