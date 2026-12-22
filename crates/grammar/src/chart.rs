//! The Earley chart: items per token position, the ways back to their predecessors, the least penalty
//! of every item, the trees of the constructions, the classes expected at the furthest token, and the
//! open slots there.

use crate::{Elem, Expectation, ExpectationSearch, Grammar, Outcome, ParseAlternatives, SearchBudget, Searched, Sym, Token};
use meter::{Charge, Meter};
use std::collections::BTreeMap;

mod alternatives;
mod expect;
mod first;
mod meter;

pub(crate) use first::Firsts;

/// Maximum chart states followed while collecting expectation paths.
const MAX_EXPECTATION_VISITS: usize = 65_536;
/// Maximum nested chart states followed along one expectation path.
const MAX_EXPECTATION_DEPTH: usize = 64;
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
    Done(Option<(u64, Vec<Kid>)>),
}

/// The chart of one parse: the sets (one per token position, the last one after the last token), an
/// index of the items of each set, and the memo of the least penalties.
struct Chart<'g> {
    g: &'g Grammar,
    tokens: &'g [Token],
    sets: Vec<Vec<Item>>,
    index: Vec<BTreeMap<(usize, usize, usize), usize>>,
    memo: Vec<Vec<Memo>>,
    /// The work counters and budgets of this search: the chart stops, with a cause, when one runs out.
    meter: Meter,
}

impl Grammar {
    /// Parses the tokens against every construction. Each token is read by one of its readings; a token
    /// with no reading that is a plain word stands for an open class with penalty 5. A literal matches the
    /// token text only. The cost is that of an Earley chart, held to `SearchBudget::DEFAULT`: a chart that
    /// passes it gives no parses. Use [`Grammar::parse_searched`] to see that, and the work done.
    pub fn parse(&self, tokens: &[Token]) -> Outcome {
        self.parse_searched(tokens, &SearchBudget::DEFAULT).outcome
    }

    /// [`Grammar::parse`] under the budget given, with the work it did and, when the chart was cut short,
    /// the cause. A cut chart gives no parses, so a partial chart never names a winner.
    pub fn parse_searched(&self, tokens: &[Token], budget: &SearchBudget) -> Searched {
        let mut chart = Chart::new(self, tokens, *budget);
        chart.run();
        chart.outcome()
    }

    /// Enumerate tied derivations without changing the first-only parser, under `SearchBudget::DEFAULT`.
    pub fn parse_alternatives(&self, tokens: &[Token]) -> ParseAlternatives {
        self.parse_alternatives_within(tokens, &SearchBudget::DEFAULT)
    }

    /// [`Grammar::parse_alternatives`] under the budget given. `incomplete` is set, with its `cause`, when the
    /// chart or the enumeration was cut short; a cut chart gives no parses, a cut enumeration gives the
    /// minimum-cost derivations found so far.
    pub fn parse_alternatives_within(&self, tokens: &[Token], budget: &SearchBudget) -> ParseAlternatives {
        let mut chart = Chart::new(self, tokens, *budget);
        chart.run();
        if chart.meter.halted() {
            return ParseAlternatives { parses: Vec::new(), incomplete: true, cause: chart.meter.cause(), work: chart.meter.work() };
        }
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

    /// Like `expectations`, with the reasons any paths were omitted, under `SearchBudget::DEFAULT`.
    pub fn expectation_search(&self, tokens: &[Token]) -> ExpectationSearch {
        self.expectation_search_within(tokens, &SearchBudget::DEFAULT)
    }

    /// [`Grammar::expectation_search`] under the budget given, as [`Grammar::parse_searched`] holds a parse to
    /// one. The chart is the very chart of the parse, so `work` is the same count and `exhausted` the same cause;
    /// when a budget cuts the chart short, `paths` is only what the cut chart allowed, and `exhausted` says so.
    /// The caps on the walk over the chart (visits, depth, results) are unchanged and are named in `limits`.
    pub fn expectation_search_within(&self, tokens: &[Token], budget: &SearchBudget) -> ExpectationSearch {
        let mut chart = Chart::new(self, tokens, *budget);
        chart.run();
        chart.expectations()
    }
}

impl<'g> Chart<'g> {
    fn new(g: &'g Grammar, tokens: &'g [Token], budget: SearchBudget) -> Self {
        let n = tokens.len();
        Chart {
            g,
            tokens,
            sets: vec![Vec::new(); n + 1],
            index: vec![BTreeMap::new(); n + 1],
            memo: Vec::new(),
            meter: Meter::new(budget),
        }
    }

    /// Builds the sets: the productions of `Line` start at set 0; each set is walked while it grows. Only productions the
    /// next token can start are opened; the furthest set is opened whole at the end, as what may come next is read off
    /// it. Stops, with the cause kept in the meter, when a budget runs out.
    fn run(&mut self) {
        let g = self.g;
        let tokens = self.tokens;
        let n = tokens.len();
        let starts: Vec<Option<Vec<u64>>> = (0..=n)
            .map(|k| tokens.get(k).map(|t| {
                let unread = t.lex.is_empty() && is_word(&t.text);
                g.firsts.of_token(t, |class| unread && g.open.contains(&class))
            }))
            .collect();
        let opens = |k: usize, p: usize| starts[k].as_ref().is_none_or(|t| g.firsts.can_start(p, t));
        for &p in g.rules[0].prods.iter().filter(|p| opens(0, **p)) {
            self.add(0, p, 0, 0, None);
        }
        for k in 0..=n {
            let mut i = 0;
            while i < self.sets[k].len() {
                if self.meter.halted() {
                    return;
                }
                let (p, d, o) = {
                    let it = &self.sets[k][i];
                    (it.prod, it.dot, it.origin)
                };
                match g.prods[p].items.get(d) {
                    None => self.complete(k, i, p, o),
                    Some(Elem { sym, .. }) => match sym {
                        Sym::Rule(r) => {
                            for &q in g.rules[*r].prods.iter().filter(|q| opens(k, **q)) {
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
        self.open_whole((0..=n).rev().find(|&k| !self.sets[k].is_empty()).unwrap_or(0));
    }

    /// Opens every production that may start at set `k`, also those its token cannot start.
    fn open_whole(&mut self, k: usize) {
        let g = self.g;
        if k == 0 {
            for &p in &g.rules[0].prods {
                self.add(0, p, 0, 0, None);
            }
        }
        let mut i = 0;
        while i < self.sets[k].len() && !self.meter.halted() {
            let it = &self.sets[k][i];
            if let Some(Elem { sym: Sym::Rule(r), .. }) = g.prods[it.prod].items.get(it.dot) {
                for &q in &g.rules[*r].prods {
                    self.add(k, q, 0, k, None);
                }
            }
            i += 1;
        }
    }

    /// Keep incoming edges in the packed chart so cost minimization can see
    /// every candidate. Diagnostic traversal has its own budget.
    fn add(&mut self, set: usize, prod: usize, dot: usize, origin: usize, way: Option<Way>) {
        if !self.meter.charge(Charge::Edge) {
            return;
        }
        if let Some(&i) = self.index[set].get(&(prod, dot, origin)) {
            if let Some(w) = way {
                let item = &mut self.sets[set][i];
                item.ways.push(w);
            }
            return;
        }
        if !self.meter.charge(Charge::Insertion) {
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
            if !self.meter.charge(Charge::Edge) {
                return;
            }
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
        let mut hits: Vec<(usize, u8)> = Vec::new();
        for (e, l) in token.lex.iter().enumerate() {
            if !self.meter.charge(Charge::Edge) {
                return;
            }
            if l.class == class && (l.feats & feats) == feats {
                hits.push((e, l.penalty));
            }
        }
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
    fn best(&mut self, k: usize, i: usize) -> Option<(u64, Vec<Kid>)> {
        match &self.memo[k][i] {
            Memo::Done(r) => return r.clone(),
            Memo::Busy => return None,
            Memo::Unset => {}
        }
        let item = self.sets[k][i].clone();
        let extra = self.nest_penalty(k, i);
        let result = if item.dot == 0 {
            Some((0, Vec::new()))
        } else {
            self.memo[k][i] = Memo::Busy;
            let mut best: Option<(u64, Vec<Kid>)> = None;
            for way in &item.ways {
                let prev = match way.prev {
                    Some((pk, pi)) => self.best(pk, pi),
                    None => Some((0, Vec::new())),
                };
                let Some((prev_penalty, mut kids)) = prev else {
                    continue;
                };
                let kid_penalty = match way.kid {
                    Kid::Tok { penalty, .. } => u64::from(penalty),
                    Kid::Done { set, idx } => match self.best(set, idx) {
                        Some((penalty, _)) => penalty,
                        None => continue,
                    },
                };
                // Sums are u64: a construction penalty of up to u32::MAX plus the words cannot wrap or panic.
                let total = prev_penalty.saturating_add(kid_penalty).saturating_add(extra);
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

    /// The penalty of the construction `@NAME` stands for, added where its item completes; 0 for any other item.
    fn nest_penalty(&self, set: usize, idx: usize) -> u64 {
        let g = self.g;
        let item = &self.sets[set][idx];
        let prod = &g.prods[item.prod];
        if item.dot != prod.items.len() {
            return 0;
        }
        g.rules[prod.lhs].nest.map_or(0, |ci| u64::from(g.constructions[ci].penalty))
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

    /// The outcome of the finished chart. A chart cut short by a budget gives no parses.
    fn outcome(mut self) -> Searched {
        let n = self.tokens.len();
        let cause = self.meter.cause();
        let parses = if self.meter.halted() {
            Vec::new()
        } else {
            self.prepare_memo();
            self.parses()
        };
        let furthest = (0..=n).rev().find(|&k| !self.sets[k].is_empty()).unwrap_or(0);
        let outcome = Outcome { parses, furthest, expected: self.expected(furthest), open: self.open(furthest) };
        Searched { outcome, work: self.meter.work(), cause }
    }
}

/// A word that is letters only (an unknown word the open classes may stand for).
fn is_word(text: &str) -> bool {
    !text.is_empty() && text.chars().all(char::is_alphabetic)
}
