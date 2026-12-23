//! The shapes read first, checked against the examples of the package.

use super::classes::classify;
use super::*;

/// The lines where a specific row and a general one ("I like the baker.", "I like ...") disagree and the specific one, written
/// first, is read (looked through on 2026-12-23). The number only goes down: a new pair is narrowed.
const KNOWN: usize = 67;

/// Two shapes read first that cover one example line of the package and mean different things by it are an ambiguity: between
/// them the file order decides, which no author meant. Rows that give one message are two ways to say one thing. A line two
/// rows disagree on is named here, so that one of the two rows is narrowed.
#[test]
fn no_example_is_read_two_ways_by_shapes_read_first() {
    let g = Grammar::compile(GRAMMAR).expect("grammar.txt compiles");
    let cx = LanguageContext::everything();
    // an unnamed-verb row (with a penalty) ranks below a specific row: that order is written, so the pair is no ambiguity; two rows
    // of one rank covering a line are
    let penalised = |c: usize| g.constructions()[c].penalty > 0;
    let first = |c: usize| g.constructions()[c].fields.iter().any(|(k, v)| k == "first" && v == "yes");
    let mut twice = Vec::new();
    for c in g.constructions() {
        for line in &c.examples {
            let words = classify(line);
            let out = g.parse_alternatives_within(&tokens(&g, &words), &budget());
            for rank in [false, true] {
                // each row with the messages it can give the line; a row with none does not read it
                let mut rows: Vec<(&str, Vec<crate::mcl::Message>)> = Vec::new();
                for p in out.parses.iter().filter(|p| first(p.construction) && penalised(p.construction) == rank) {
                    let mut more = Vec::new();
                    let Ok(meaning::Meaning::Reading(_, message)) = meaning::of_with_alternatives(&g, p, &words, line, &cx, Some(&mut more)) else { continue };
                    let name = g.constructions()[p.construction].name.as_str();
                    let all = std::iter::once(message).chain(more.into_iter().map(|(_, m)| m)).map(|m| m.canonical());
                    match rows.iter_mut().find(|(n, _)| *n == name) {
                        Some((_, known)) => known.extend(all),
                        None => rows.push((name, all.collect())),
                    }
                }
                let apart = rows.iter().enumerate().any(|(i, (_, a))| rows[i + 1..].iter().any(|(_, b)| !a.iter().any(|m| b.contains(m))));
                if apart {
                    twice.push(format!("{line:?}: {:?}", rows.iter().map(|(n, ms)| format!("{n} = {}", ms[0].spell())).collect::<Vec<_>>()));
                }
            }
        }
    }
    twice.sort();
    twice.dedup();
    assert!(twice.len() <= KNOWN, "{} lines read two ways by shapes read first, {KNOWN} known: {twice:#?}", twice.len());
}
