//! The Earley chart: items per token position, the ways back to their predecessors, the least penalty
//! of every item, the trees of the constructions, the classes expected at the furthest token, and the
//! open slots there.

use crate::{ChartSize, Elem, Expectation, ExpectationLimit, ExpectationSearch, Grammar, Leaf, Open, Outcome, Parse, ParseAlternatives, Sym, TNode, Token, Tree};
use std::collections::{BTreeMap, BTreeSet};

/// Maximum chart states followed while collecting expectation paths.
const MAX_EXPECTATION_VISITS: usize = 65_536;
/// Maximum nested chart states followed along one expectation path.
const MAX_EXPECTATION_DEPTH: usize = 64;
/// Maximum distinct expectation paths returned by one call.
const MAX_EXPECTATIONS: usize = 4_096;
/// Bounds the explicit trees and the work of traversing the packed chart.
const MAX_PARSE_ALTERNATIVES: usize = 64;
/// The penalty of a word that stands for an open class.
const UNKNOWN_PENALTY: u32 = 5;

/// A dotted production over the tokens from `origin` to the set it is in.
#[derive(Clone, Debug)]
struct Item {
    prod: usize,
    dot: usize,
    origin: usize,
    ways: Vec<Way>,
}

/// How an item was reached: from the item before it (`None` at dot 0), by the kid that was added.
#[derive(Clone, Debug)]
struct Way {
    prev: Option<(usize, usize)>,
    kid: Kid,
}

#[derive(Clone, Default)]
struct Derivation {
    steps: Vec<Kid>,
    /// Selected steps of completed rules in preorder, after this item.
    nested: Vec<Vec<Kid>>,
}

#[derive(Default)]
struct Derivations {
    active: BTreeSet<(usize, usize)>,
    visits: usize,
    incomplete: bool,
}

/// A step of a production: a token read as a reading (or as an unknown word), or a completed item.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kid {
    Tok {
        token: usize,
        lex: Option<usize>,
        unknown: bool,
        penalty: u32,
    },
    Done {
        set: usize,
        idx: usize,
    },
}

/// The least penalty of an item and the steps of its best way; `Busy` while it is being computed.
#[derive(Clone, Debug)]
enum Memo {
    Unset,
    Busy,
    Done(Option<(u32, Vec<Kid>)>),
}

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
/// The chart of one parse: the sets (one per token position, the last one after the last token), an
/// index of the items of each set, and the memo of the least penalties.
struct Chart<'g> {
    g: &'g Grammar,
    tokens: &'g [Token],
    sets: Vec<Vec<Item>>,
    index: Vec<BTreeMap<(usize, usize, usize), usize>>,
    memo: Vec<Vec<Memo>>,
}

impl Grammar {
    /// Parses the tokens against every construction. Each token is read by one of its readings; a token
    /// with no reading that is a plain word stands for an open class with penalty 5. A literal matches the
    /// token text only. Lines of any length are accepted; the cost is that of an Earley chart.
    pub fn parse(&self, tokens: &[Token]) -> Outcome {
        let mut chart = Chart::new(self, tokens);
        chart.run();
        chart.outcome()
    }

    /// Enumerate tied derivations without changing the first-only parser.
    pub fn parse_alternatives(&self, tokens: &[Token]) -> ParseAlternatives {
        let mut chart = Chart::new(self, tokens);
        chart.run();
        chart.prepare_memo();
        chart.alternatives()
    }

    /// Lists terminals reachable after every supplied token was consumed.
    ///
    /// Paths are sorted and deduplicated by construction, role path, and terminal. A path runs
    /// from the outer role to the inner role, uses a rule name when an item has no label, omits
    /// the construction name, and includes a terminal label when present. Synthetic repetition
    /// rules are hidden. Invalid prefixes return no expectations.
    ///
    /// To bound ambiguous or recursive grammars, one call follows at most 65,536 chart states,
    /// 64 states along one path, and returns at most 4,096 distinct results. Reaching a bound
    /// omits remaining paths. Normal parsing does not collect these paths.
    pub fn expectations(&self, tokens: &[Token]) -> Vec<Expectation> {
        self.expectation_search(tokens).paths
    }

    /// Like `expectations`, with the reasons any paths were omitted.
    pub fn expectation_search(&self, tokens: &[Token]) -> ExpectationSearch {
        let mut chart = Chart::new(self, tokens);
        chart.run();
        chart.expectations()
    }
}

impl<'g> Chart<'g> {
    fn new(g: &'g Grammar, tokens: &'g [Token]) -> Self {
        let n = tokens.len();
        Chart {
            g,
            tokens,
            sets: vec![Vec::new(); n + 1],
            index: vec![BTreeMap::new(); n + 1],
            memo: Vec::new(),
        }
    }

    /// Builds the sets: the productions of `Line` start at set 0; each set is walked while it grows.
    fn run(&mut self) {
        let g = self.g;
        let tokens = self.tokens;
        let n = tokens.len();
        for &p in &g.rules[0].prods {
            self.add(0, p, 0, 0, None);
        }
        for k in 0..=n {
            let mut i = 0;
            while i < self.sets[k].len() {
                let (p, d, o) = {
                    let it = &self.sets[k][i];
                    (it.prod, it.dot, it.origin)
                };
                match g.prods[p].items.get(d) {
                    None => self.complete(k, i, p, o),
                    Some(Elem { sym, .. }) => match sym {
                        Sym::Rule(r) => {
                            for &q in &g.rules[*r].prods {
                                self.add(k, q, 0, k, None);
                            }
                        }
                        Sym::Class(c, f) => self.scan_class(k, i, (p, d, o), *c, *f),
                        Sym::Lit(s) => {
                            if tokens.get(k).is_some_and(|t| t.text == *s) {
                                self.add(
                                    k + 1,
                                    p,
                                    d + 1,
                                    o,
                                    Some(Way {
                                        prev: Some((k, i)),
                                        kid: Kid::Tok {
                                            token: k,
                                            lex: None,
                                            unknown: false,
                                            penalty: 0,
                                        },
                                    }),
                                );
                            }
                        }
                    },
                }
                i += 1;
            }
        }
    }

    /// Keep incoming edges in the packed chart so cost minimization can see
    /// every candidate. Diagnostic traversal has its own budget.
    fn add(&mut self, set: usize, prod: usize, dot: usize, origin: usize, way: Option<Way>) {
        if let Some(&i) = self.index[set].get(&(prod, dot, origin)) {
            if let Some(w) = way {
                let item = &mut self.sets[set][i];
                item.ways.push(w);
            }
            return;
        }
        let i = self.sets[set].len();
        self.index[set].insert((prod, dot, origin), i);
        self.sets[set].push(Item {
            prod,
            dot,
            origin,
            ways: way.into_iter().collect(),
        });
    }

    /// The item `i` of set `k` is complete: every item of its origin that waits for its rule moves on.
    fn complete(&mut self, k: usize, i: usize, p: usize, o: usize) {
        let g = self.g;
        let lhs = g.prods[p].lhs;
        let mut found = Vec::new();
        for (j, parent) in self.sets[o].iter().enumerate() {
            if let Some(e) = g.prods[parent.prod].items.get(parent.dot) {
                if e.sym == Sym::Rule(lhs) {
                    found.push((j, parent.prod, parent.dot + 1, parent.origin));
                }
            }
        }
        for (j, q, dot, origin) in found {
            self.add(
                k,
                q,
                dot,
                origin,
                Some(Way {
                    prev: Some((o, j)),
                    kid: Kid::Done { set: k, idx: i },
                }),
            );
        }
    }

    /// The item `(p, d, o)` at index `i` of set `k` waits for a class: each reading of the token with that
    /// class and the features it needs moves it on; an unknown plain word stands for an open class.
    fn scan_class(&mut self, k: usize, i: usize, item: (usize, usize, usize), class: u16, feats: u64) {
        let (p, d, o) = item;
        let tokens = self.tokens;
        if k >= tokens.len() {
            return;
        }
        let token = &tokens[k];
        let hits: Vec<(usize, u8)> = token
            .lex
            .iter()
            .enumerate()
            .filter(|(_, l)| l.class == class && (l.feats & feats) == feats)
            .map(|(e, l)| (e, l.penalty))
            .collect();
        for (e, penalty) in hits {
            self.add(
                k + 1,
                p,
                d + 1,
                o,
                Some(Way {
                    prev: Some((k, i)),
                    kid: Kid::Tok {
                        token: k,
                        lex: Some(e),
                        unknown: false,
                        penalty: u32::from(penalty),
                    },
                }),
            );
        }
        if token.lex.is_empty() && is_word(&token.text) && self.g.open.contains(&class) {
            self.add(
                k + 1,
                p,
                d + 1,
                o,
                Some(Way {
                    prev: Some((k, i)),
                    kid: Kid::Tok {
                        token: k,
                        lex: None,
                        unknown: true,
                        penalty: UNKNOWN_PENALTY,
                    },
                }),
            );
        }
    }

    /// The least penalty of item `i` of set `k` and the steps of its best way (one step per dot).
    /// An item that is being computed gives no way, so a cycle cannot loop.
    fn best(&mut self, k: usize, i: usize) -> Option<(u32, Vec<Kid>)> {
        match &self.memo[k][i] {
            Memo::Done(r) => return r.clone(),
            Memo::Busy => return None,
            Memo::Unset => {}
        }
        let item = self.sets[k][i].clone();
        let result = if item.dot == 0 {
            Some((0, Vec::new()))
        } else {
            self.memo[k][i] = Memo::Busy;
            let mut best: Option<(u32, Vec<Kid>)> = None;
            for way in &item.ways {
                let prev = match way.prev {
                    Some((pk, pi)) => self.best(pk, pi),
                    None => Some((0, Vec::new())),
                };
                let Some((prev_penalty, mut kids)) = prev else {
                    continue;
                };
                let kid_penalty = match way.kid {
                    Kid::Tok { penalty, .. } => penalty,
                    Kid::Done { set, idx } => match self.best(set, idx) {
                        Some((penalty, _)) => penalty,
                        None => continue,
                    },
                };
                let total = prev_penalty + kid_penalty;
                kids.push(way.kid);
                if best.as_ref().is_none_or(|(b, _)| total < *b) {
                    best = Some((total, kids));
                }
            }
            best
        };
        self.memo[k][i] = Memo::Done(result.clone());
        result
    }

    /// The steps of an item whose best way was computed; empty if it was not.
    fn steps(&self, set: usize, idx: usize) -> Vec<Kid> {
        match &self.memo[set][idx] {
            Memo::Done(Some((_, kids))) => kids.clone(),
            _ => Vec::new(),
        }
    }

    fn prepare_memo(&mut self) {
        self.memo = self
            .sets
            .iter()
            .map(|s| vec![Memo::Unset; s.len()])
            .collect();
    }

    fn outcome(mut self) -> Outcome {
        let n = self.tokens.len();
        self.prepare_memo();
        let furthest = (0..=n).rev().find(|&k| !self.sets[k].is_empty()).unwrap_or(0);
        Outcome {
            parses: self.parses(),
            furthest,
            expected: self.expected(furthest),
            open: self.open(furthest),
        }
    }

    /// One parse per construction: its complete `Line` item of least penalty (the first on a tie).
    fn parses(&mut self) -> Vec<Parse> {
        let n = self.tokens.len();
        let mut pars = Vec::new();
        for (ci, penalty, roots) in self.best_roots() {
            pars.push(Parse { construction: ci, penalty, tree: self.tree(n, roots[0], ci, &mut std::iter::empty()) });
        }
        pars.sort_by_key(|p| (p.penalty, p.construction));
        pars
    }

    fn best_roots(&mut self) -> Vec<(usize, u32, Vec<usize>)> {
        let g = self.g;
        let n = self.tokens.len();
        let mut best_of: Vec<Option<(u32, Vec<usize>)>> = vec![None; g.constructions.len()];
        for i in 0..self.sets[n].len() {
            let (p, d, o) = {
                let it = &self.sets[n][i];
                (it.prod, it.dot, it.origin)
            };
            if o != 0 || g.prods[p].lhs != 0 || d != g.prods[p].items.len() {
                continue;
            }
            let Some(ci) = g.prods[p].construction else {
                continue;
            };
            let Some((penalty, _)) = self.best(n, i) else {
                continue;
            };
            match &mut best_of[ci] {
                Some((old, roots)) if penalty == *old => roots.push(i),
                Some((old, _)) if penalty > *old => {}
                slot => *slot = Some((penalty, vec![i])),
            }
        }
        best_of.into_iter().enumerate().filter_map(|(ci, slot)| {
            let (penalty, roots) = slot?;
            Some((ci, penalty + g.constructions[ci].penalty, roots))
        }).collect()
    }

    fn alternatives(&mut self) -> ParseAlternatives {
        let n = self.tokens.len();
        let mut result = ParseAlternatives::default();
        let mut search = Derivations::default();
        let mut roots = self.best_roots();
        roots.sort_by_key(|(ci, penalty, _)| (*penalty, *ci));
        for (ci, penalty, items) in roots {
            for idx in items {
                for path in self.derivations(n, idx, &mut search) {
                    let mut steps = std::iter::once(path.steps).chain(path.nested);
                    let parse = Parse { construction: ci, penalty, tree: self.tree(n, idx, ci, &mut steps) };
                    if result.parses.contains(&parse) { continue; }
                    if result.parses.len() == MAX_PARSE_ALTERNATIVES {
                        result.incomplete = true;
                        return result;
                    }
                    result.parses.push(parse);
                }
            }
        }
        result.incomplete = search.incomplete;
        result
    }

    fn derivations(&self, set: usize, idx: usize, search: &mut Derivations) -> Vec<Derivation> {
        let cost = |set: usize, idx: usize| match &self.memo[set][idx] {
            Memo::Done(Some((penalty, _))) => Some(*penalty),
            _ => None,
        };
        let Some(best) = cost(set, idx) else { return Vec::new() };
        let item = &self.sets[set][idx];
        if item.dot == 0 { return vec![Derivation::default()]; }
        if search.visits >= MAX_EXPECTATION_VISITS || search.active.len() >= MAX_EXPECTATION_DEPTH
            || !search.active.insert((set, idx))
        {
            search.incomplete = true;
            return Vec::new();
        }
        search.visits += 1;
        let mut results = Vec::new();
        'ways: for way in &item.ways {
            let prefix_cost = way.prev.map_or(Some(0), |(s, i)| cost(s, i));
            let child_cost = match way.kid {
                Kid::Tok { penalty, .. } => Some(penalty),
                Kid::Done { set, idx } => cost(set, idx),
            };
            if prefix_cost.zip(child_cost).is_none_or(|(prefix, child)| prefix + child != best) {
                continue;
            }
            let prefixes = way.prev.map_or_else(|| vec![Derivation::default()], |(s, i)| self.derivations(s, i, search));
            let children = match way.kid {
                Kid::Tok { .. } => vec![Derivation::default()],
                Kid::Done { set, idx } => self.derivations(set, idx, search),
            };
            for prefix in &prefixes {
                for child in &children {
                    if results.len() == MAX_PARSE_ALTERNATIVES {
                        search.incomplete = true;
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
        }
        search.active.remove(&(set, idx));
        results
    }

    /// The tree of the complete `Line` item `i` of set `n`: node 0 is the construction.
    fn tree(&self, n: usize, i: usize, ci: usize, selected: &mut impl Iterator<Item = Vec<Kid>>) -> Tree {
        let g = self.g;
        let prod = self.sets[n][i].prod;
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
                let item = &self.sets[set][idx];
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
    fn expected(&self, furthest: usize) -> Vec<String> {
        let g = self.g;
        let mut out: Vec<String> = self.sets[furthest]
            .iter()
            .filter_map(|it| g.prods[it.prod].items.get(it.dot))
            .filter(|e| matches!(e.sym, Sym::Class(..) | Sym::Lit(_)))
            .map(|e| self.text(&e.sym))
            .collect();
        out.sort();
        out.dedup();
        out
    }

    /// The terminals reachable at the end of this chart, with each requesting role path.
    fn expectations(&self) -> ExpectationSearch {
        let chart = ChartSize {
            positions: self.sets.len(),
            items: self.sets.iter().map(Vec::len).sum(),
            edges: self.sets.iter().flatten().map(|item| item.ways.len()).sum(),
        };
        let end = self.tokens.len();
        if self.sets[end].is_empty() {
            return ExpectationSearch { chart, ..ExpectationSearch::default() };
        }

        let mut walk = ExpectationPaths::default();
        for (i, item) in self.sets[end].iter().enumerate() {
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
        ExpectationSearch { paths, limits: walk.limits, chart }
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

        let item = &self.sets[set][index];
        let prod = &self.g.prods[item.prod];
        if prod.lhs == 0 {
            if let Some(construction) = prod.construction {
                let path = walk.path_rev.iter().rev().cloned().collect();
                walk.found
                    .insert((construction, path, terminal.to_string()));
            }
        } else {
            let child_rule = prod.lhs;
            let parents = &self.sets[item.origin];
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
    fn open(&self, furthest: usize) -> Vec<Open> {
        let g = self.g;
        let mut seen: Vec<Vec<bool>> = self.sets.iter().map(|s| vec![false; s.len()]).collect();
        let mut stack: Vec<(usize, usize)> = Vec::new();
        for (i, it) in self.sets[furthest].iter().enumerate() {
            if it.dot < g.prods[it.prod].items.len() {
                stack.push((furthest, i));
            }
        }
        let mut out = Vec::new();
        while let Some((k, i)) = stack.pop() {
            if seen[k][i] {
                continue;
            }
            seen[k][i] = true;
            let it = &self.sets[k][i];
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
            } else {
                for (j, parent) in self.sets[it.origin].iter().enumerate() {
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
        out.sort_by(|a, b| {
            (a.construction, &a.slot_sym, &a.label).cmp(&(b.construction, &b.slot_sym, &b.label))
        });
        out.dedup();
        out
    }
}

/// A word that is letters only (an unknown word the open classes may stand for).
fn is_word(text: &str) -> bool {
    !text.is_empty() && text.chars().all(char::is_alphabetic)
}
