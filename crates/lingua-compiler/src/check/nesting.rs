//! `@NAME` in a `seq`: a construction standing as a symbol inside another. `NAME` must be a construction of the same
//! grammar, no construction may name itself (directly or through others) and at most `grammar::MAX_NESTING` stand
//! under one another. Rule alternatives take no `@NAME`.

use super::diag;
use crate::diag::Diag;
use crate::load::Package;
use std::collections::BTreeMap;

/// One construction of a grammar: where its `seq` is and the `seq` itself (an instance of a template's, when it has no own).
pub(super) struct Use<'a> {
    pub rel: &'a str,
    pub line: u32,
    pub name: &'a str,
    pub seq: String,
}

/// The names `@NAME` refers to in a `seq`, without label or quantifier.
fn refs(seq: &str) -> Vec<&str> {
    seq.split_whitespace()
        .filter_map(|item| {
            let core = item.strip_suffix('?').or_else(|| item.strip_suffix('*')).unwrap_or(item);
            let name = core.strip_prefix('@')?;
            Some(&name[..name.find(['(', ':']).unwrap_or(name.len())])
        })
        .collect()
}

/// Reports an `@NAME` in a rule alternative.
pub(super) fn in_rule(p: &Package, rel: &str, line: u32, rule: &str, alt: &str, out: &mut Vec<Diag>) {
    if !refs(alt).is_empty() {
        out.push(diag(p, rel, line, format!("rule {rule}: @NAME stands inside a construction's seq only")));
    }
}

/// Checks every `@NAME` of the constructions of one grammar.
pub(super) fn check(p: &Package, uses: &[Use<'_>], out: &mut Vec<Diag>) {
    let index: BTreeMap<&str, usize> = uses.iter().enumerate().map(|(i, u)| (u.name, i)).collect();
    let mut edges: Vec<Vec<usize>> = Vec::new();
    for u in uses {
        let mut mine = Vec::new();
        for name in refs(&u.seq) {
            match index.get(name) {
                Some(&at) => mine.push(at),
                None => out.push(diag(p, u.rel, u.line, format!("construction {}: @{name} names no construction of this grammar", u.name))),
            }
        }
        edges.push(mine);
    }
    let mut memo: Vec<Option<usize>> = vec![None; uses.len()];
    for at in 0..uses.len() {
        let mut stack = Vec::new();
        if let Err(why) = height(at, &edges, &mut memo, &mut stack) {
            let u = &uses[at];
            out.push(diag(p, u.rel, u.line, format!("construction {}: {why}", u.name)));
        }
    }
}

/// How many constructions stand under one another below `at`; an error text for a cycle or a nesting that is too deep.
/// A cycle is reported at the construction where the walk began.
fn height(at: usize, edges: &[Vec<usize>], memo: &mut [Option<usize>], stack: &mut Vec<usize>) -> Result<usize, String> {
    if let Some(h) = memo[at] {
        return Ok(h);
    }
    if stack.contains(&at) {
        return Err(if stack[0] == at { "names itself through @NAME" } else { "reaches a construction that names itself through @NAME" }.to_string());
    }
    stack.push(at);
    let mut high = 0;
    for &inner in &edges[at] {
        high = high.max(1 + height(inner, edges, memo, stack)?);
    }
    stack.pop();
    if high > grammar::MAX_NESTING {
        return Err(format!("nests more than {} constructions under one another", grammar::MAX_NESTING));
    }
    memo[at] = Some(high);
    Ok(high)
}
