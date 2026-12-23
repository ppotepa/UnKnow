//! The meaning recipes of the dialogue grammar (docs/lingua.md 22.22, round R3). The constructions of the turns keep
//! their `means` for the [`Form`](super::Form); the recipes that say the same line as an MCL message stand inside
//! their constructions (`meaning: (..)` in `languages/en/constructions/turns-*.ron`). The package writes them as the
//! text `turns-meaning.txt`, a block `recipe CONSTRUCTION` whose lines are those of the chart grammar, such as
//! `meaning bind fixed require ignore`. They are the grammar crate's lines, given to a copy of the construction and
//! compiled by `graph::bind`, so the same lowering reads both grammars. Nothing here names a word of English.

use std::sync::OnceLock;

use super::grammar;
use crate::english::graph::{bind, classes::Word};
use crate::mcl::Message;
use grammar::Tree;

/// The text of the recipes, as the build writes it.
pub(super) const TEXT: &str = include_str!(concat!(env!("OUT_DIR"), "/en/turns-meaning.txt"));

/// A block of the file: the construction, the line it starts on, and its lines as "key rest" with their line numbers.
struct Block {
    name: String,
    at: usize,
    lines: Vec<(usize, String)>,
}

fn blocks(text: &str) -> Result<Vec<Block>, String> {
    let mut out: Vec<Block> = Vec::new();
    for (i, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(name) = line.strip_prefix("recipe ") {
            out.push(Block { name: name.trim().to_string(), at: i + 1, lines: Vec::new() });
            continue;
        }
        let block = out.last_mut().ok_or_else(|| format!("line {}: a recipe line before any `recipe NAME`", i + 1))?;
        let (key, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
        block.lines.push((i + 1, format!("{key} {}", rest.trim())));
    }
    Ok(out)
}

/// The recipes of a file, by the index of the construction in `constructions`, and the faults: a block that names no
/// construction, names one twice, or does not compile is skipped and named (construction, line, why), and every other
/// block works.
pub(super) struct Compiled {
    pub recipes: Vec<Option<bind::Recipe>>,
    pub faults: Vec<String>,
}

pub(super) fn compile_all(constructions: &[grammar::Construction], text: &str) -> Compiled {
    let mut out = Compiled { recipes: vec![None; constructions.len()], faults: Vec::new() };
    let found = match blocks(text) {
        Ok(found) => found,
        Err(why) => {
            out.faults.push(why);
            return out;
        }
    };
    for b in found {
        let Some(i) = constructions.iter().position(|c| c.name == b.name) else {
            out.faults.push(format!("line {}: no construction '{}'", b.at, b.name));
            continue;
        };
        if out.recipes[i].is_some() {
            out.faults.push(format!("line {}: a second recipe for '{}'", b.at, b.name));
            continue;
        }
        let mut c = constructions[i].clone();
        c.semantics = b.lines.iter().map(|(_, l)| l.clone()).collect();
        c.semantics_lines = b.lines.iter().map(|(n, _)| *n).collect();
        match bind::check_construction(&c) {
            Ok(Some(recipe)) => out.recipes[i] = Some(recipe),
            Ok(None) => out.faults.push(format!("line {}: '{}' has no `meaning` line", b.at, b.name)),
            Err(why) => out.faults.push(why),
        }
    }
    out
}

/// The recipes of the dialogue grammar this thread reads with: the loaded ones (`pack::load`), else the compiled-in ones,
/// compiled once. A construction whose recipe is faulty has no message; the others read (a test of this crate says there is
/// no fault).
pub(super) fn all() -> &'static Compiled {
    if let Some(loaded) = super::loaded::get() {
        return loaded.compiled();
    }
    static RECIPES: OnceLock<Compiled> = OnceLock::new();
    RECIPES.get_or_init(|| compile_all(grammar().constructions(), TEXT))
}

/// The turns that have a recipe, each with it.
pub(in crate::english) fn turns_with_recipes() -> impl Iterator<Item = (&'static grammar::Construction, &'static bind::Recipe)> {
    grammar().constructions().iter().zip(&all().recipes).filter_map(|(c, r)| r.as_ref().map(|r| (c, r)))
}

/// The message of a parse of the construction by its recipe; none when it has no recipe or the tree is not its shape.
pub(super) fn message(construction: usize, tree: &Tree, words: &[Word]) -> Option<Message> {
    let recipe = all().recipes.get(construction)?.as_ref()?;
    match bind::lower(recipe, tree, words) {
        bind::Lowered::Meaning(m) => Some(crate::english::graph::tidied(m, words)),
        _ => None,
    }
}
