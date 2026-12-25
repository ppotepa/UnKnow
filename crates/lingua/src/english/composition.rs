//! Local questions under an opening, conjunction or request for information.
//! The chart supplies boundaries and roles. Only the listener can bind a
//! projected question or authorise a response.
use super::{
    dialogue,
    graph::{
        self,
        classes::{classify, has, Word},
    },
};
use grammar::{Grammar, Lex, Parse, Token, Tree};
pub use grammar::ExpectationLimit;
use std::cell::Cell;
use std::sync::OnceLock;

mod children;
mod direct;
mod expect;
mod nested;
mod overflow;
mod preferences;
mod repair;
pub use self::children::{graph_children, set_graph_children};
use self::children::questions_of;
pub use self::expect::{expectations, Predictions};
#[cfg(test)]
use self::expect::expectations_with;
pub use self::overflow::overflow;
pub use self::nested::MAX_NESTING;
pub(in crate::english) use self::nested::level;
pub use crate::turn_parts::{ChildState, Question, Turn};
use crate::turn_parts::QuestionChild;
pub(crate) use self::repair::repaired_line;
pub(crate) use self::direct::direct_questions;
use self::preferences::polar_preferences;
use self::preferences::preferred_forms;
use self::preferences::local_questions;
use self::preferences::goods_questions;
use self::preferences::synthetic;
use self::preferences::direct_words;

/// The grammar of compositions as the build writes it (`complex.txt` of the package).
const SPEC: &str = include_str!(concat!(env!("OUT_DIR"), "/en/complex.txt"));

pub(super) struct Composition {
    grammar: Grammar,
    connectors: Vec<String>,
}

impl Composition {
    fn compile(spec: &str) -> Result<Self, String> {
        let grammar = Grammar::compile(spec)?;
        let connectors = grammar.literal_choices("Connector")
            .filter(|words| !words.is_empty())
            .ok_or("Connector must list literal words")?
            .into_iter().map(str::to_owned).collect();
        for (id, construction) in grammar.constructions().iter().enumerate() {
            let labels: std::collections::BTreeSet<_> = grammar.construction_labels(id).collect();
            if !matches!(construction.means.as_str(), "direct" | "embedded")
                || !labels.contains("first")
                || labels.contains("second") != labels.contains("join")
                || labels.contains("third") != labels.contains("last_join")
                || (labels.contains("third") && !labels.contains("second"))
                || labels.contains("request") != (construction.means == "embedded")
                || labels.iter().any(|label| !matches!(*label, "opening" | "request" | "first" | "join" | "second" | "last_join" | "third" | "denies"))
            {
                return Err(format!("invalid labels or meaning in {}", construction.name));
            }
        }
        Ok(Self { grammar, connectors })
    }

    fn connector(&self, word: &str) -> bool {
        self.connectors.iter().any(|connector| connector == word)
    }
}

thread_local! {
    /// The grammar this thread reads with, when [`install`] gave one. It lives for the rest of the process (it is leaked), so
    /// that [`grammar`] keeps giving a `&'static Composition`; a load is rare.
    static LOADED: Cell<Option<&'static Composition>> = const { Cell::new(None) };
}

/// A composition grammar text compiled and checked, ready for [`install`]; nothing changes on the thread.
pub(super) fn prepare(text: &str) -> Result<Composition, String> {
    Composition::compile(text)
}

/// Makes the grammar the one this thread reads with; none gives back the compiled-in one.
pub(super) fn install(c: Option<Composition>) {
    LOADED.with(|l| l.set(c.map(|c| &*Box::leak(Box::new(c)))));
}

impl Composition {
    /// The number of constructions.
    pub(super) fn constructions(&self) -> usize {
        self.grammar.constructions().len()
    }
}

/// The words a rule of the grammar of compositions lists (the words of saying, of condition).
pub(crate) fn listed(rule: &str) -> Vec<&'static str> {
    grammar().grammar.literal_choices(rule).unwrap_or_default()
}

/// Whether the grammar of compositions (complex.txt) is itself written with the word (a lower-case word such as "both").
pub(super) fn grammar_has_word(word: &str) -> bool {
    grammar().grammar.has_literal(word)
}

/// The grammar of compositions this thread reads with: the loaded one, else the compiled-in one.
fn grammar() -> &'static Composition {
    if let Some(c) = LOADED.with(Cell::get) {
        return c;
    }
    static G: OnceLock<Composition> = OnceLock::new();
    G.get_or_init(|| {
        Composition::compile(SPEC).expect("checked English question grammar")
    })
}

fn tokens(composition: &Composition, words: &[Word]) -> Vec<Token> {
    let g = &composition.grammar;
    let mut tokens = graph::tokens(g, words);
    let atom = g.class("ATOM").unwrap();
    for (t, w) in tokens.iter_mut().zip(words) {
        if !has(w, "END") && !composition.connector(&w.text) {
            t.lex.push(Lex { class: atom, feats: 0, penalty: 0, tag: 0 });
        }
    }
    tokens
}

fn span(tree: &Tree, words: &[Word], node: usize) -> (usize, usize) {
    let n = &tree.nodes[node];
    (words[n.from].span.0, words[n.to - 1].span.1)
}

/// No arbitrary sentence splitting. Both sides of a join need a question
/// head and the caller must still check each local reading in context.
pub fn parse(text: &str) -> Option<Turn> {
    parses(text).into_iter().next()
}

/// Outer alternatives keep their trees and source spans until the listener
/// chooses how to interpret the turn.
pub fn parses(text: &str) -> Vec<Turn> {
    parses_with(grammar(), text)
}

fn parses_with(composition: &Composition, text: &str) -> Vec<Turn> {
    const MAX_TURNS: usize = 64;
    // one level deeper for as long as this composition is being read: a child that is itself a composition counts it
    let _level = nested::Level::enter();
    let words = classify(text);
    if words.len() > graph::MAX_WORDS + 1 || !dialogue::single_turn(text, &words) {
        return Vec::new();
    }
    // A fully analysed complement outranks an opaque direct clause even
    // if a lexical verb also has a cheaper auxiliary reading ("do").
    let g = &composition.grammar;
    let tokens = tokens(composition, &words);
    // Under the search budget: a cut search is noted, and its parses are the ones the budgeted search still gives.
    let alternatives = graph::alternatives_noted(g, &words, &tokens);
    let mut parses = alternatives.parses;
    if alternatives.incomplete && parses.is_empty() { parses = graph::parse_noted(g, &words, &tokens).outcome.parses; }
    let embedded = |parse: &Parse| g.constructions()[parse.construction].means == "embedded";
    parses.sort_by_key(|parse| (!embedded(parse), parse.penalty));
    let mut turns = Vec::new();
    for parse in parses {
        let is_embedded = embedded(&parse);
        if let Some(candidates) = turn_of(composition, parse, &words, &tokens, text, is_embedded, MAX_TURNS - turns.len(), alternatives.incomplete) {
            let incomplete = candidates.iter().any(Turn::is_incomplete);
            turns.extend(candidates);
            if incomplete { break; }
        }
    }
    // the children of children share the turn's own limit: the moves of one turn
    for turn in &mut turns {
        nested::limit(turn);
    }
    turns
}

fn turn_of(composition: &Composition, parse: Parse, words: &[Word], tokens: &[Token], text: &str, embedded: bool, remaining: usize, incomplete: bool) -> Option<Vec<Turn>> {
    let tree = &parse.tree;
    let greeting = tree.find("greeting").is_some();
    let denial = tree.find("denies").map(|id| span(tree, words, id));
    let denies = denial.is_some();
    let listener = tree.find("listener").map(|id| {
        let (i, j) = span(tree, words, id);
        text[i..j].to_owned()
    });
    if incomplete || remaining == 0 {
        return Some(vec![Turn { parse, embedded, incomplete: true, greeting, denies, denial, listener, questions: Vec::new(), over: None }]);
    }
    let mut combinations = vec![Vec::new()];
    for id in std::iter::once(tree.kid(0, "first")?).chain(tree.kid(0, "second")).chain(tree.kid(0, "third")) {
        let alternatives = questions_of(composition, tree, words, tokens, id, text)?;
        if combinations.len() * alternatives.len() > remaining {
            return Some(vec![Turn { parse, embedded, incomplete: true, greeting, denies, denial, listener, questions: Vec::new(), over: None }]);
        }
        combinations = combinations.into_iter().flat_map(|previous| {
            alternatives.iter().map(move |next| {
                let mut questions = previous.clone();
                questions.push(next.clone());
                questions
            })
        }).collect();
    }
    Some(combinations.into_iter().map(|questions| Turn {
        parse: parse.clone(), embedded, incomplete, greeting, denies, denial, listener: listener.clone(), questions, over: None,
    }).collect())
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod state_tests;
