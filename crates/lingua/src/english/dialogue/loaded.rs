//! The dialogue grammar and the recipes of its constructions that one thread reads with in place of the compiled-in ones
//! (`pack::load`): the tool and the chat lab test an edited package with them, without a rebuild. With nothing loaded
//! the compiled-in grammar and recipes are read, once for the process, as before.
//!
//! A loaded pair lives for the rest of the process (it is leaked), so that [`super::grammar`] keeps giving a
//! `&'static Grammar` to its callers; a load is rare (a lab command, a test), and an unloaded pair is not read again.

use std::cell::Cell;

use grammar::Grammar;

use super::recipes::{self, Compiled};
use super::TURNS_TEXT;

/// A dialogue grammar and its recipes, compiled and checked together: the recipes are compiled against the
/// constructions of this grammar, so one is never read with the other's.
pub(in crate::english) struct Prepared {
    turns: String,
    recipe_text: String,
    grammar: Grammar,
    recipes: Compiled,
}

impl Prepared {
    /// The number of constructions of the grammar.
    pub(in crate::english) fn constructions(&self) -> usize {
        self.grammar.constructions().len()
    }

    /// The number of constructions that have a recipe.
    pub(in crate::english) fn recipes(&self) -> usize {
        self.recipes.recipes.iter().flatten().count()
    }

    pub(super) fn grammar(&self) -> &Grammar {
        &self.grammar
    }

    pub(super) fn compiled(&self) -> &Compiled {
        &self.recipes
    }
}

thread_local! {
    /// The pair this thread reads with, when [`install`] gave one.
    static LOADED: Cell<Option<&'static Prepared>> = const { Cell::new(None) };
}

/// The pair of this thread, none when it reads the compiled-in ones.
pub(super) fn get() -> Option<&'static Prepared> {
    LOADED.with(Cell::get)
}

/// Whether this thread reads with a loaded dialogue grammar.
pub(in crate::english) fn is_loaded() -> bool {
    LOADED.with(|l| l.get().is_some())
}

/// Compiles and checks a dialogue grammar text and a recipe text. A text left out is the one this thread reads with now
/// (the loaded one, else the compiled-in one). A recipe that does not compile, or names no construction of the grammar,
/// is an error. Nothing changes on the thread.
pub(in crate::english) fn prepare(turns: Option<&str>, recipe_text: Option<&str>) -> Result<Prepared, String> {
    let now = get();
    let turns = match (turns, now) {
        (Some(text), _) => text.to_owned(),
        (None, Some(loaded)) => loaded.turns.clone(),
        (None, None) => TURNS_TEXT.concat(),
    };
    let recipe_text = match (recipe_text, now) {
        (Some(text), _) => text.to_owned(),
        (None, Some(loaded)) => loaded.recipe_text.clone(),
        (None, None) => recipes::TEXT.to_owned(),
    };
    let grammar = Grammar::compile(&turns).map_err(|e| format!("turns.txt: {e}"))?;
    let recipes = recipes::compile_all(grammar.constructions(), &recipe_text);
    if let Some(fault) = recipes.faults.first() {
        return Err(format!("turns-meaning.txt: {fault}"));
    }
    Ok(Prepared { turns, recipe_text, grammar, recipes })
}

/// Makes the pair the one this thread reads with; none gives back the compiled-in ones.
pub(in crate::english) fn install(pair: Option<Prepared>) {
    LOADED.with(|l| l.set(pair.map(|p| &*Box::leak(Box::new(p)))));
}
