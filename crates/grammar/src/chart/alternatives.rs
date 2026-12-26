//! The trees of the chart: the least-penalty parse of every construction, the tied derivations (bounded),
//! and the building of a `Tree` from the selected steps.

use super::meter::{Charge, Meter};
use super::{Chart, Kid, Link, Memo, MAX_EXPECTATION_DEPTH, MAX_EXPECTATION_VISITS, MAX_PARSE_ALTERNATIVES, NONE};
use crate::{Elem, AGREEMENT_PENALTY, Exhausted, Leaf, Parse, ParseAlternatives, Sym, TNode, Tree};
use std::collections::BTreeSet;

#[derive(Clone, Default)]
struct Derivation {
    steps: Vec<Kid>,
    /// Selected steps of completed rules in preorder, after this item.
    nested: Vec<Vec<Kid>>,
}

/// The working state of the enumeration: the states being followed, the visits made, and the meter (which
/// carries the work counters from the chart and keeps the cause when the enumeration is cut short).
struct Derivations {
    active: BTreeSet<(usize, usize)>,
    visits: usize,
    meter: Meter,
}

/// A cost as the u32 of `Parse::penalty`: the cost itself, or `u32::MAX` when it does not fit.
fn shown(cost: u64) -> u32 {
    u32::try_from(cost).unwrap_or(u32::MAX)
}

impl<'g> Chart<'g> {
    /// One parse per construction: its complete `Line` item of least penalty (the first on a tie).
    pub(super) fn parses(&mut self) -> Vec<Parse> {
        let n = self.tokens.len();
        let mut pars = Vec::new();
        // Ranked by the full sum, then shown as the u32 of `Parse::penalty` (u32::MAX when it does not fit).
        let mut roots = self.best_roots();
        roots.sort_by_key(|(ci, penalty, _)| (*penalty, *ci));
        for (ci, penalty, roots) in roots {
            let mut parse = Parse { construction: ci, penalty: shown(penalty), tree: self.tree(n, roots[0], ci, &mut std::iter::empty()) };
            self.charge_agreements(&mut parse);
            pars.push(parse);
        }
        pars.sort_by_key(|p| p.penalty);
        pars
    }

    /// The least cost of each construction that has a complete parse, with its roots. The cost is a u64: the words'
    /// sum and the construction's penalty (up to u32::MAX each) cannot overflow it.
    fn best_roots(&mut self) -> Vec<(usize, u64, Vec<usize>)> {
        let g = self.g;
        let n = self.tokens.len();
        let mut found: Vec<(usize, u64, usize)> = Vec::new();
        let complete: Vec<(usize, usize)> = self.roots().collect();
        for (i, ci) in complete {
            let Some((penalty, _)) = self.best(n, i) else {
                continue;
            };
            found.push((ci, penalty, i));
        }
        // by construction, then cost, then the place in the set
        found.sort_unstable();
        found
            .chunk_by(|a, b| a.0 == b.0)
            .map(|of| {
                let (ci, penalty, _) = of[0];
                let roots = of.iter().take_while(|r| r.1 == penalty).map(|r| r.2).collect();
                (ci, penalty.saturating_add(u64::from(g.constructions[ci].penalty)), roots)
            })
            .collect()
    }

    /// The tied derivations of the constructions `wanted` names; those of the others are not listed.
    pub(super) fn alternatives(&mut self, wanted: impl Fn(usize) -> bool) -> ParseAlternatives {
        let n = self.tokens.len();
        let mut result = ParseAlternatives::default();
        let mut search = Derivations { active: BTreeSet::new(), visits: 0, meter: self.meter };
        let mut roots = self.best_roots();
        roots.retain(|(ci, ..)| wanted(*ci));
        roots.sort_by_key(|(ci, penalty, _)| (*penalty, *ci));
        for (ci, penalty, items) in roots {
            for idx in items {
                let paths = self.derivations(n, idx, &mut search);
                let built = paths.len();
                for path in paths {
                    let mut steps = std::iter::once(path.steps).chain(path.nested);
                    let mut parse = Parse { construction: ci, penalty: shown(penalty), tree: self.tree(n, idx, ci, &mut steps) };
                    self.charge_agreements(&mut parse);
                    if result.parses.contains(&parse) { continue; }
                    if result.parses.len() == MAX_PARSE_ALTERNATIVES {
                        search.meter.stop(Exhausted::Alternatives);
                        return Self::finished(result, &search);
                    }
                    result.parses.push(parse);
                }
                search.meter.release(built);
            }
        }
        Self::finished(result, &search)
    }

    /// Adds `AGREEMENT_PENALTY` to the parse for each agreement its tree breaks.
    fn charge_agreements(&self, parse: &mut Parse) {
        let broken = u32::try_from(crate::broken(self.g, parse, self.tokens).len()).unwrap_or(u32::MAX);
        parse.penalty = parse.penalty.saturating_add(AGREEMENT_PENALTY.saturating_mul(broken));
    }

    /// The result with the cause the enumeration stopped for (the first it met), if any, and the work done.
    fn finished(mut result: ParseAlternatives, search: &Derivations) -> ParseAlternatives {
        result.parses.sort_by_key(|p| p.penalty);
        result.cause = search.meter.cause();
        result.incomplete = result.cause.is_some();
        result.work = search.meter.work();
        result
    }

    fn derivations(&self, set: usize, idx: usize, search: &mut Derivations) -> Vec<Derivation> {
        let cost = |set: usize, idx: usize| match self.memo(set, idx) {
            Memo::Done(Some((penalty, _))) => Some(penalty),
            _ => None,
        };
        let Some(best) = cost(set, idx) else { return Vec::new() };
        let item = self.b.sets[set][idx];
        if item.dot == 0 {
            return if search.meter.keep_free() { vec![Derivation::default()] } else { Vec::new() };
        }
        if search.visits >= MAX_EXPECTATION_VISITS {
            search.meter.stop(Exhausted::Visits);
            return Vec::new();
        }
        if search.active.len() >= MAX_EXPECTATION_DEPTH {
            search.meter.stop(Exhausted::Depth);
            return Vec::new();
        }
        if !search.active.insert((set, idx)) {
            search.meter.stop(Exhausted::Cycle);
            return Vec::new();
        }
        search.visits += 1;
        let mut results = Vec::new();
        let mut next = item.first;
        'ways: while next != NONE {
            let Link { way, next: after } = self.b.ways[next];
            next = after;
            let prefix_cost = way.prev.map_or(Some(0), |(s, i)| cost(s, i));
            let child_cost = match way.kid {
                Kid::Tok { penalty, .. } => Some(u64::from(penalty)),
                Kid::Done { set, idx } => cost(set, idx),
            };
            if prefix_cost.zip(child_cost).is_none_or(|(prefix, child)| prefix.saturating_add(child).saturating_add(self.nest_penalty(set, idx)) != best) {
                continue;
            }
            let start = |search: &mut Derivations| if search.meter.keep_free() { vec![Derivation::default()] } else { Vec::new() };
            let prefixes = match way.prev {
                None => start(search),
                Some((s, i)) => self.derivations(s, i, search),
            };
            let children = match way.kid {
                Kid::Tok { .. } => start(search),
                Kid::Done { set, idx } => self.derivations(set, idx, search),
            };
            let made = prefixes.len() + children.len();
            for prefix in &prefixes {
                for child in &children {
                    if results.len() == MAX_PARSE_ALTERNATIVES {
                        search.meter.stop(Exhausted::Alternatives);
                        search.meter.release(made);
                        break 'ways;
                    }
                    if !search.meter.charge(Charge::Derivation) {
                        search.meter.release(made);
                        break 'ways;
                    }
                    let mut path = prefix.clone();
                    path.steps.push(way.kid);
                    if matches!(way.kid, Kid::Done { .. }) {
                        path.nested.push(child.steps.clone());
                        path.nested.extend(child.nested.iter().cloned());
                    }
                    results.push(path);
                }
            }
            search.meter.release(made);
        }
        search.active.remove(&(set, idx));
        results
    }

    /// The tree of the complete `Line` item `i` of set `n`: node 0 is the construction.
    fn tree(&self, n: usize, i: usize, ci: usize, selected: &mut impl Iterator<Item = Vec<Kid>>) -> Tree {
        let g = self.g;
        let prod = self.b.sets[n][i].prod;
        let mut nodes = vec![TNode {
            sym: g.constructions[ci].name.clone(),
            label: None,
            from: 0,
            to: n,
            kids: Vec::new(),
            leaf: None,
        }];
        let mut kids = Vec::new();
        for (t, step) in selected.next().unwrap_or_else(|| self.steps(n, i)).into_iter().enumerate() {
            self.emit(step, &g.prods[prod].items[t], &mut kids, &mut nodes, selected);
        }
        nodes[0].kids = kids;
        Tree { nodes }
    }

    /// Adds the node(s) of one step of a production (the element `elem` it fills) to `out`. A token is
    /// a leaf; a completed rule is a node with its kids; a repetition rule leaves no node, its kids are
    /// put in its place.
    fn emit(&self, step: Kid, elem: &Elem, out: &mut Vec<usize>, nodes: &mut Vec<TNode>, selected: &mut impl Iterator<Item = Vec<Kid>>) {
        let g = self.g;
        match step {
            Kid::Tok {
                token,
                lex,
                unknown,
                ..
            } => {
                let sym = match &elem.sym {
                    Sym::Class(c, _) => g.class_name(*c).to_string(),
                    Sym::Lit(s) => s.clone(),
                    Sym::Rule(r) => g.rules[*r].name.clone(),
                };
                nodes.push(TNode {
                    sym,
                    label: elem.label.clone(),
                    from: token,
                    to: token + 1,
                    kids: Vec::new(),
                    leaf: Some(Leaf {
                        token,
                        lex,
                        unknown,
                    }),
                });
                out.push(nodes.len() - 1);
            }
            Kid::Done { set, idx } => {
                let item = &self.b.sets[set][idx];
                let (prod, origin) = (item.prod, item.origin);
                let rule = g.prods[prod].lhs;
                let steps = selected.next().unwrap_or_else(|| self.steps(set, idx));
                if g.rules[rule].star.is_some() {
                    for (t, s) in steps.into_iter().enumerate() {
                        self.emit(s, &g.prods[prod].items[t], out, nodes, selected);
                    }
                } else {
                    let at = nodes.len();
                    nodes.push(TNode {
                        sym: g.rules[rule].name.clone(),
                        label: elem.label.clone(),
                        from: origin,
                        to: set,
                        kids: Vec::new(),
                        leaf: None,
                    });
                    let mut kids = Vec::new();
                    for (t, s) in steps.into_iter().enumerate() {
                        self.emit(s, &g.prods[prod].items[t], &mut kids, nodes, selected);
                    }
                    nodes[at].kids = kids;
                    out.push(at);
                }
            }
        }
    }
}
