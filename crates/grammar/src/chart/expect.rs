//! What may come next: the classes and literals expected at the furthest token, the bounded search for
//! the role path of every expectation, and the open slots there.

use super::{Chart, MAX_EXPECTATION_DEPTH, MAX_EXPECTATION_VISITS};
use crate::{ChartSize, Expectation, ExpectationLimit, ExpectationSearch, Open, Sym};
use std::collections::BTreeSet;

/// Maximum distinct expectation paths returned by one call.
const MAX_EXPECTATIONS: usize = 4_096;

/// The bounded working state for collecting optional expectation paths.
#[derive(Default)]
struct ExpectationPaths {
    active: BTreeSet<(usize, usize)>,
    path_rev: Vec<String>,
    visits: usize,
    found: BTreeSet<(usize, Vec<String>, String)>,
    limits: BTreeSet<ExpectationLimit>,
}

impl ExpectationPaths {
    fn exhausted(&mut self) -> bool {
        let visits = self.visits >= MAX_EXPECTATION_VISITS;
        let results = self.found.len() >= MAX_EXPECTATIONS;
        if visits { self.limits.insert(ExpectationLimit::Visits); }
        if results { self.limits.insert(ExpectationLimit::Results); }
        visits || results
    }
}

impl<'g> Chart<'g> {
    /// The text of a symbol as the expect list gives it: a class with its features, a quoted literal, a rule.
    fn text(&self, sym: &Sym) -> String {
        match sym {
            Sym::Class(c, f) => {
                let name = self.g.class_name(*c);
                let mask = *f;
                let feats: Vec<&str> = self
                    .g
                    .features
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| (mask >> i) & 1 == 1)
                    .map(|(_, n)| n.as_str())
                    .collect();
                if feats.is_empty() {
                    name.to_string()
                } else {
                    format!("{name}({})", feats.join(","))
                }
            }
            Sym::Lit(s) => format!("\"{s}\""),
            Sym::Rule(r) => self.g.rules[*r].name.clone(),
        }
    }

    /// The slot a symbol names in an open slot: a class by its name, a literal quoted, a rule by its
    /// name, and a repetition rule by the symbol it repeats.
    fn slot(&self, sym: &Sym) -> String {
        match sym {
            Sym::Class(c, _) => self.g.class_name(*c).to_string(),
            Sym::Lit(s) => format!("\"{s}\""),
            Sym::Rule(r) => match &self.g.rules[*r].star {
                Some(inner) => self.slot(inner),
                None => self.g.rules[*r].name.clone(),
            },
        }
    }

    /// The classes and literals that may come next at set `furthest`, sorted, no repeats.
    pub(super) fn expected(&self, furthest: usize) -> Vec<String> {
        let g = self.g;
        // many items wait for the same symbol: each is written once
        let mut seen: Vec<&Sym> = Vec::new();
        for it in &self.b.sets[furthest] {
            match g.prods[it.prod].items.get(it.dot) {
                Some(e) if matches!(e.sym, Sym::Class(..) | Sym::Lit(_)) && !seen.contains(&&e.sym) => seen.push(&e.sym),
                _ => {}
            }
        }
        let mut out: Vec<String> = seen.into_iter().map(|sym| self.text(sym)).collect();
        out.sort();
        out.dedup();
        out
    }

    /// The terminals reachable at the end of this chart, with each requesting role path.
    pub(super) fn expectations(&self) -> ExpectationSearch {
        let chart = ChartSize {
            positions: self.b.sets.len(),
            items: self.b.sets.iter().map(Vec::len).sum(),
            edges: self.b.ways.len(),
        };
        let end = self.tokens.len();
        if self.b.sets[end].is_empty() {
            return ExpectationSearch { chart, exhausted: self.meter.cause(), work: self.meter.work(), ..ExpectationSearch::default() };
        }

        let mut walk = ExpectationPaths::default();
        for (i, item) in self.b.sets[end].iter().enumerate() {
            let Some(elem) = self.g.prods[item.prod].items.get(item.dot) else {
                continue;
            };
            if !matches!(elem.sym, Sym::Class(..) | Sym::Lit(_)) {
                continue;
            }
            if walk.exhausted() {
                break;
            }

            let terminal = self.text(&elem.sym);
            if let Some(label) = &elem.label {
                walk.path_rev.push(label.clone());
            }
            self.collect_expectation_paths(end, i, &terminal, &mut walk);
            if elem.label.is_some() {
                walk.path_rev.pop();
            }
        }

        let paths = walk.found
            .into_iter()
            .map(|(construction, path, terminal)| Expectation {
                construction,
                path,
                terminal,
            })
            .collect();
        ExpectationSearch { paths, limits: walk.limits, chart, exhausted: self.meter.cause(), work: self.meter.work() }
    }

    /// Follows chart parents from one live terminal prediction back to its construction.
    fn collect_expectation_paths(
        &self,
        set: usize,
        index: usize,
        terminal: &str,
        walk: &mut ExpectationPaths,
    ) {
        if walk.exhausted() {
            return;
        }
        if walk.active.len() >= MAX_EXPECTATION_DEPTH {
            walk.limits.insert(ExpectationLimit::Depth);
            return;
        }
        walk.visits += 1;
        if !walk.active.insert((set, index)) {
            return;
        }

        let item = &self.b.sets[set][index];
        let prod = &self.g.prods[item.prod];
        if prod.lhs == 0 {
            if let Some(construction) = prod.construction {
                let path = walk.path_rev.iter().rev().cloned().collect();
                walk.found
                    .insert((construction, path, terminal.to_string()));
            }
        } else {
            let child_rule = prod.lhs;
            let parents = &self.b.sets[item.origin];
            for (parent_index, parent) in parents.iter().enumerate() {
                let parent_prod = &self.g.prods[parent.prod];
                let Some(elem) = parent_prod.items.get(parent.dot) else {
                    continue;
                };
                if elem.sym != Sym::Rule(child_rule) {
                    continue;
                }
                if walk.exhausted() {
                    break;
                }

                let path_len = walk.path_rev.len();
                if self.g.rules[parent_prod.lhs].star.is_none() {
                    let child = &self.g.rules[child_rule];
                    if let Some(component) = elem.label.clone().or_else(|| {
                        child.star.is_none().then(|| child.name.clone())
                    }) {
                        if walk.path_rev.len() >= MAX_EXPECTATION_DEPTH {
                            walk.limits.insert(ExpectationLimit::Depth);
                            continue;
                        }
                        walk.path_rev.push(component);
                    }
                }
                self.collect_expectation_paths(item.origin, parent_index, terminal, walk);
                walk.path_rev.truncate(path_len);
            }
        }

        walk.active.remove(&(set, index));
    }
    /// The open slots at set `furthest`: from each item waiting there, the items that wait for its rule
    /// up to a `Line` production; each such production gives the symbol it waits for at its dot.
    pub(super) fn open(&mut self, furthest: usize) -> Vec<Open> {
        let g = self.g;
        // the parents of one rule from one set are the same for every item that leads there: they are followed once
        let mut followed = std::mem::take(&mut self.b.followed);
        let mut stack: Vec<(usize, usize)> = Vec::new();
        for (i, it) in self.b.sets[furthest].iter().enumerate() {
            if it.dot < g.prods[it.prod].items.len() {
                stack.push((furthest, i));
            }
        }
        let mut out = Vec::new();
        while let Some((k, i)) = stack.pop() {
            let it = &self.b.sets[k][i];
            let prod = &g.prods[it.prod];
            if prod.lhs == 0 {
                let Some(ci) = prod.construction else {
                    continue;
                };
                let elem = &prod.items[it.dot];
                out.push(Open {
                    construction: ci,
                    slot_sym: self.slot(&elem.sym),
                    label: elem.label.clone(),
                });
            } else if followed.insert((it.origin, prod.lhs)) {
                // the list of a set is whole unless the set was not finished, or was opened whole after it
                if it.origin < self.listed && it.origin != furthest {
                    let found = self.waiting_for(it.origin, prod.lhs);
                    stack.extend(self.b.waiting[it.origin][found].iter().map(|w| (it.origin, w.1)));
                } else {
                    for (j, parent) in self.b.sets[it.origin].iter().enumerate() {
                        let waits = g.prods[parent.prod]
                            .items
                            .get(parent.dot)
                            .is_some_and(|e| e.sym == Sym::Rule(prod.lhs));
                        if waits {
                            stack.push((it.origin, j));
                        }
                    }
                }
            }
        }
        out.sort_by(|a, b| {
            (a.construction, &a.slot_sym, &a.label).cmp(&(b.construction, &b.slot_sym, &b.label))
        });
        out.dedup();
        self.b.followed = followed;
        out
    }
}
