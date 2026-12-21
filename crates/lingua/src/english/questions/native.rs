//! The questions of the families read by the recipes of `languages/en/questions.txt` (docs/lingua.md 22.22): every
//! recipe is compiled once, when the grammar is first used, and lowered from the tree of a parse. With the native switch
//! of `graph::bind` off, or for a construction with no recipe (the questions with a preposition), the older templates of
//! the parent module read the line.

use std::sync::OnceLock;

use grammar::{Grammar, Parse};

use super::Said;
use crate::english::graph::bind::{self, Lowered, Recipe};
use crate::english::graph::classes::Word;

/// The recipe of each construction of the grammar, in its order, or why it does not compile.
pub(super) fn recipes(g: &Grammar) -> &'static [Result<Option<Recipe>, String>] {
    static RECIPES: OnceLock<Vec<Result<Option<Recipe>, String>>> = OnceLock::new();
    RECIPES.get_or_init(|| g.constructions().iter().map(bind::compile).collect())
}

/// What the recipe of the parse's construction says, when the native switch is on and the construction has a recipe: one
/// message, or none when the tree is not the shape the recipe names. None when the older templates are to read it.
pub(super) fn said(g: &Grammar, parse: &Parse, words: &[Word]) -> Option<Vec<Said>> {
    if !bind::native() {
        return None;
    }
    let Ok(Some(recipe)) = recipes(g).get(parse.construction)? else { return None };
    Some(match bind::lower(recipe, &parse.tree, words) {
        Lowered::Meaning(message) => vec![Said { message, unsaid: Vec::new() }],
        _ => Vec::new(),
    })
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
        let (a, b) = (recipes(g), recipes(g));
        assert!(std::ptr::eq(a.as_ptr(), b.as_ptr()), "one compiled table, not one per turn");
        assert!(a.iter().all(Result::is_ok), "{:?}", a.iter().filter_map(|r| r.as_ref().err()).collect::<Vec<_>>());
        assert_eq!(a.iter().filter(|r| matches!(r, Ok(Some(_)))).count(), 37);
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
