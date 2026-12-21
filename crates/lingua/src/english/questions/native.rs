//! The questions of the families read by the recipes of `constructions/questions-1.ron` (docs/lingua.md 22.22): every
//! recipe is compiled once, when the grammar is first used, and lowered from the tree of a parse. With the native switch
//! of `graph::bind` off, or for a construction with no recipe (the questions with a preposition), the older templates of
//! the parent module read the line.

use grammar::{Grammar, Parse};

use super::Said;
use crate::english::graph::bind::{self, Lowered};
use crate::english::graph::classes::Word;

/// What the recipe of the parse's construction says, when the native switch is on and the construction has a recipe: its
/// message. None when the older templates are to read the line: no recipe, or a tree that is not the shape the recipe
/// names (the template then serves it, so the two routes agree by construction).
pub(super) fn said(g: &Grammar, parse: &Parse, words: &[Word]) -> Option<Vec<Said>> {
    if !bind::native() {
        return None;
    }
    let compiled = bind::recipe(g.constructions().get(parse.construction)?);
    let Ok(Some(recipe)) = &*compiled else { return None };
    match bind::lower(recipe, &parse.tree, words) {
        Lowered::Meaning(message) => Some(vec![Said { message, unsaid: Vec::new() }]),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::super::{grammar, read};
    use super::*;

    struct Off;
    impl Off {
        fn new() -> Off {
            bind::set_native(false);
            Off
        }
    }
    impl Drop for Off {
        fn drop(&mut self) {
            bind::set_native(true);
        }
    }

    /// What the question reader makes of a line, sorted: the message and the bytes it leaves unsaid.
    fn said_of(text: &str) -> Vec<(String, Vec<(usize, usize)>)> {
        let mut out: Vec<_> = read(text).into_iter().map(|s| (s.message.spell(), s.unsaid)).collect();
        out.sort();
        out
    }

    #[test]
    fn the_recipes_are_compiled_once_and_all_but_the_preposition_question_have_one() {
        let g = grammar();
        let table: Vec<_> = g.constructions().iter().map(bind::recipe).collect();
        for (c, first) in g.constructions().iter().zip(&table) {
            assert!(std::rc::Rc::ptr_eq(first, &bind::recipe(c)), "{}: one compiled recipe, not one per turn", c.name);
        }
        assert!(table.iter().all(|r| r.is_ok()), "{:?}", table.iter().filter_map(|r| r.as_ref().as_ref().err()).collect::<Vec<_>>());
        assert_eq!(table.iter().filter(|r| matches!(&***r, Ok(Some(_)))).count(), 37);
    }

    #[test]
    fn a_recipe_that_does_not_match_leaves_the_line_to_the_template() {
        let g = grammar();
        let words = crate::english::graph::classes::classify("Where are you going to the mill?");
        let parses = crate::english::graph::parse_noted(g, &words, &crate::english::graph::tokens(g, &words)).outcome.parses;
        for p in &parses {
            if bind::recipe(&g.constructions()[p.construction]).as_ref().as_ref().is_ok_and(Option::is_some) {
                assert!(said(g, p, &words).is_none(), "{}: no match is no answer of the recipe", g.constructions()[p.construction].name);
            }
        }
    }

    #[test]
    fn the_recipe_says_what_the_template_says_for_every_example_of_the_question_grammar() {
        let examples: Vec<String> = grammar().constructions().iter().flat_map(|c| c.examples.iter().cloned()).collect();
        assert!(examples.len() >= 38, "{}", examples.len());
        let by_recipe: Vec<_> = examples.iter().map(|e| said_of(e)).collect();
        let by_template: Vec<_> = {
            let _off = Off::new();
            examples.iter().map(|e| said_of(e)).collect()
        };
        for ((example, new), old) in examples.iter().zip(&by_recipe).zip(&by_template) {
            assert_eq!(new, old, "{example}");
        }
        assert!(by_recipe.iter().filter(|s| !s.is_empty()).count() >= 30, "most examples are read");
    }

    #[test]
    fn a_line_the_recipe_does_not_name_is_not_read_by_the_template_either() {
        for line in ["Where are you going to the mill?", "Are you going to the bread?", "Did you eat Yora?"] {
            assert_eq!(said_of(line), Vec::new(), "{line}");
            let _off = Off::new();
            assert_eq!(said_of(line), Vec::new(), "{line} (templates)");
        }
    }
}
