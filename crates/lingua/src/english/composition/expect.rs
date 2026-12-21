//! What a prefix of a composition may continue with: the expectations of the outer chart and of the child charts.

use super::*;

#[derive(Default, Debug)]
pub struct Predictions {
    pub terminals: Vec<String>,
    pub paths: Vec<String>,
    pub limits: std::collections::BTreeSet<ExpectationLimit>,
    pub outer_chart: grammar::ChartSize,
}

/// Follow a direct question into its child charts, including when only
/// the head has been heard. ATOM is a boundary marker, never a suggestion.
/// The outer chart supplies the role for an embedded continuation itself.
pub fn expectations(prefix: &str) -> Predictions {
    expectations_with(grammar(), prefix)
}

pub(super) fn expectations_with(composition: &Composition, prefix: &str) -> Predictions {
    let mut words = classify(prefix);
    if words.len() > graph::MAX_WORDS + 1 || !dialogue::single_turn(prefix, &words) {
        return Predictions::default();
    }
    let g = &composition.grammar;
    let outer = graph::parse_noted(g, &words, &tokens(composition, &words)).outcome;
    let direct = outer.parses.iter().find(|p| g.constructions()[p.construction].means == "direct");
    let mut result = Predictions::default();
    if words.last().is_some_and(|w| w.text.is_empty()) {
        words.pop();
    }
    if words.is_empty() {
        return result;
    }
    let collect =
        |result: &mut Predictions, chart: &Grammar, input: &[Token], said: &[Word], parent: &str, outer: bool, can_join: bool| {
            let search = graph::expectation_noted(chart, said, input);
            if outer {
                result.outer_chart = search.chart;
            }
            result.limits.extend(search.limits);
            // A chart cut short by the budget gives no expectation (the search is noted, as a cut parse is).
            if search.exhausted.is_some() {
                return;
            }
            for e in search.paths {
                let spec = &chart.constructions()[e.construction];
                let name = &spec.name;
                if e.terminal == "ATOM" || (outer && e.terminal == "END" && spec.means == "direct") {
                    continue;
                }
                if outer && !can_join && spec.means == "direct" && e.path.first().is_some_and(|role| role == "join" || role == "last_join") {
                    continue;
                }
                let connector = e.terminal.strip_prefix('"').and_then(|t| t.strip_suffix('"'))
                    .is_some_and(|word| composition.connector(word));
                if outer && e.path.is_empty() && e.terminal != "END" && !connector {
                    continue;
                }
                let mut path = format!("{parent}{name}");
                for role in e.path {
                    path.push('.');
                    path.push_str(&role);
                }
                result.paths.push(format!("{path}={}", e.terminal));
                result.terminals.push(e.terminal);
            }
        };
    let (parent, child) = direct
        .and_then(|p| {
            let label = ["third", "second", "first"].into_iter().find(|label| p.tree.kid(0, label).is_some())?;
            let node = &p.tree.nodes[p.tree.kid(0, label)?];
            Some((format!("{}.{label}.", p.tree.nodes[0].sym), words.get(node.from..node.to)?))
        })
        .unwrap_or_else(|| (String::new(), &words[..]));
    graph::with_grammar(|sentence| {
        collect(&mut result, sentence, &graph::tokens(sentence, child), child, &parent, false, false)
    });
    let turn = dialogue::grammar();
    collect(&mut result, turn, &graph::tokens(turn, child), child, &parent, false, false);
    let can_join = result.terminals.iter().any(|t| t == "END");
    collect(&mut result, g, &tokens(composition, &words), &words[..], "", true, can_join);
    result.paths.sort();
    result.paths.dedup();
    result.terminals.sort();
    result.terminals.dedup();
    result
}

