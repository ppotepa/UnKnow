//! The questions a wrapper holds ("Can you tell me how old you are?", "I wonder whether you live here."), each as its
//! direct question: the askers and the word order are those of the grammar of compositions (complex.ron).

use super::*;

/// The direct questions inside the wrapper of a line, in order; none for a line that is no wrapped question.
pub(crate) fn direct_questions(text: &str) -> Option<Vec<String>> {
    let composition = grammar();
    let words = classify(text);
    if words.len() > graph::MAX_WORDS + 1 || !dialogue::single_turn(text, &words) {
        return None;
    }
    let g = &composition.grammar;
    let tokens = tokens(composition, &words);
    let parse = graph::parse_noted(g, &words, &tokens).outcome.parses.into_iter()
        .filter(|p| g.constructions()[p.construction].means == "embedded")
        .min_by_key(|p| p.penalty)?;
    let tree = &parse.tree;
    std::iter::once(tree.kid(0, "first")?).chain(tree.kid(0, "second"))
        .map(|id| {
            let mut line = preferences::direct_words(tree, &words, &tokens, id)?.iter().map(|w| w.orig.clone()).collect::<Vec<_>>().join(" ");
            line.get_mut(..1)?.make_ascii_uppercase();
            line.push('?');
            Some(line)
        })
        .collect()
}
