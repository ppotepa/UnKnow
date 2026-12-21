//! The meaning recipes of the dialogue grammar (docs/lingua.md 22.22, round R3). The constructions of `turns.txt` and
//! `turns-2.txt` keep their `means` for the [`Form`](super::Form); the recipes that say the same line as an MCL message
//! stand in `languages/en/turns-meaning.txt`, a block `recipe CONSTRUCTION` with the lines the chart grammar uses
//! (`meaning bind fixed require ignore`). They are the grammar crate's lines, given to a copy of the construction and
//! compiled by `graph::bind`, so the same lowering reads both grammars. Nothing here names a word of English.

use std::sync::OnceLock;

use super::grammar;
use crate::english::graph::{bind, classes::Word};
use crate::mcl::Message;
use grammar::Tree;

/// The file of the recipes.
pub(super) const TEXT: &str = include_str!("../../../../../languages/en/turns-meaning.txt");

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

/// The recipes of the grammar text of the file, by the index of the construction in `constructions`: none for a
/// construction with no block. The first fault is the error: the construction, the line and why.
pub(super) fn compile_all(constructions: &[grammar::Construction], text: &str) -> Result<Vec<Option<bind::Recipe>>, String> {
    let mut out: Vec<Option<bind::Recipe>> = vec![None; constructions.len()];
    for b in blocks(text)? {
        let i = constructions.iter().position(|c| c.name == b.name).ok_or_else(|| format!("line {}: no construction '{}'", b.at, b.name))?;
        if out[i].is_some() {
            return Err(format!("line {}: a second recipe for '{}'", b.at, b.name));
        }
        let mut c = constructions[i].clone();
        c.semantics = b.lines.iter().map(|(_, l)| l.clone()).collect();
        c.semantics_lines = b.lines.iter().map(|(n, _)| *n).collect();
        out[i] = Some(bind::check_construction(&c)?.ok_or_else(|| format!("line {}: '{}' has no `meaning` line", b.at, b.name))?);
    }
    Ok(out)
}

/// The recipes of the dialogue grammar, compiled once. A fault leaves every construction with no message; a test of
/// this crate says there is none.
pub(super) fn all() -> &'static Result<Vec<Option<bind::Recipe>>, String> {
    static RECIPES: OnceLock<Result<Vec<Option<bind::Recipe>>, String>> = OnceLock::new();
    RECIPES.get_or_init(|| compile_all(grammar().constructions(), TEXT))
}

/// The message of a parse of the construction by its recipe; none when it has no recipe or the tree is not its shape.
pub(super) fn message(construction: usize, tree: &Tree, words: &[Word]) -> Option<Message> {
    let recipe = all().as_ref().ok()?.get(construction)?.as_ref()?;
    match bind::lower(recipe, tree, words) {
        bind::Lowered::Meaning(m) => Some(m),
        _ => None,
    }
}
