//! Tests of the compiler and the chart, on small grammars written here and on the English file.

use crate::{Grammar, Lex, Token};

mod compiler;
mod budget;
mod budget_edges;
mod mutations;
mod expectations;
mod search;
mod semantics;
mod agreement;
mod nesting;
mod gives;

/// A grammar's text from its lines.
fn text(lines: &[&str]) -> String {
    lines.join("\n")
}

fn compile(src: &str) -> Grammar {
    Grammar::compile(src).unwrap_or_else(|e| panic!("{e}"))
}

fn class(g: &Grammar, name: &str) -> u16 {
    g.class(name).unwrap_or_else(|| panic!("no class {name}"))
}

fn feats(g: &Grammar, names: &[&str]) -> u64 {
    names
        .iter()
        .fold(0, |mask, n| mask | g.feat(n).unwrap_or_else(|| panic!("no feature {n}")))
}

/// One reading of a class, with the features and the penalty given.
fn lex(g: &Grammar, class_name: &str, feat_names: &[&str], penalty: u8) -> Lex {
    Lex {
        class: class(g, class_name),
        feats: feats(g, feat_names),
        penalty,
        tag: 0,
    }
}

/// A word with one reading (no features, no penalty) for each class given.
fn word(g: &Grammar, text: &str, class_names: &[&str]) -> Token {
    Token {
        text: text.to_string(),
        lex: class_names.iter().map(|c| lex(g, c, &[], 0)).collect(),
    }
}

/// A word with no reading at all.
fn unknown(text: &str) -> Token {
    Token {
        text: text.to_string(),
        lex: Vec::new(),
    }
}
