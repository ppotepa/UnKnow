//! The Earley chart: items per token position, the ways back to their predecessors, the least penalty
//! of every item, the trees of the constructions, the classes expected at the furthest token, and the
//! open slots there.

use crate::{Elem, Expectation, ExpectationSearch, Grammar, Outcome, ParseAlternatives, SearchBudget, Searched, Sym, Token};
use buffers::Buffers;
use meter::{Charge, Meter};

mod alternatives;
mod buffers;
mod expect;
mod first;
mod meter;

pub(crate) use first::{Firsts, Needs};

/// Maximum chart states followed while collecting expectation paths.
const MAX_EXPECTATION_VISITS: usize = 65_536;
/// Maximum nested chart states followed along one expectation path.
const MAX_EXPECTATION_DEPTH: usize = 64;
/// Bounds the explicit trees and the work of traversing the packed chart.
const MAX_PARSE_ALTERNATIVES: usize = 64;
/// The penalty of a word that stands for an open class.
const UNKNOWN_PENALTY: u32 = 5;

/// A dotted production over the tokens from `origin` to the set it is in.
#[derive(Clone, Copy, Debug)]
struct Item {
    prod: usize,
    dot: usize,
    origin: usize,
    /// The first and last of its ways, places in `Buffers::ways`; [`NONE`] while it has none.
    first: usize,
    last: usize,
}

/// No way: the end of an item's list of ways.
const NONE: usize = usize::MAX;

/// How an item was reached: from the item before it (`None` at dot 0), by the kid that was added.
#[derive(Clone, Copy, Debug)]
struct Way {
    prev: Option<(usize, usize)>,
    kid: Kid,
}

/// A way of an item and the place of its next one.
#[derive(Clone, Copy, Debug)]
struct Link {
    way: Way,
    next: usize,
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

/// The least penalty of an item and the place of its best way ([`NONE`] at dot 0); `Busy` while it is being computed.
/// The steps of the best way are read back from it ([`Chart::steps`]).
#[derive(Clone, Copy, Debug)]
enum Memo {
    Unset,
    Busy,
    Done(Option<(u64, usize)>),
}

/// The chart of one parse: the sets (one per token position, the last one after the last token), the
/// tables over them, and the memo of the least penalties ([`Buffers`]).
struct Chart<'g> {
    g: &'g Grammar,
    tokens: &'g [Token],
    b: Buffers,
    /// How many sets, from the first, are finished and have their waiting items listed.
    listed: usize,
    /// Whether the chart is kept whole, for a caller that asks what may come next. Else a production the rest of the line
    /// cannot complete is not opened: the parses are the same, and the work is less.
    whole: bool,
    /// The work counters and budgets of this search: the chart stops, with a cause, when one runs out.
    meter: Meter,
}

impl Drop for Chart<'_> {
    fn drop(&mut self) {
        std::mem::take(&mut self.b).give_back();
    }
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
        let mut chart = Chart::new(self, tokens, *budget, true);
        chart.run();
        chart.outcome(true)
    }

    /// [`Grammar::parse_searched`] for a caller that reads only the parses: the same parses with less work, as what the
    /// rest of the line cannot complete is not looked at, and an outcome that says nothing of what was expected or left
    /// open (both lists are empty); `furthest` is only that of the chart searched.
    pub fn parse_searched_bare(&self, tokens: &[Token], budget: &SearchBudget) -> Searched {
        let mut chart = Chart::new(self, tokens, *budget, false);
        chart.run();
        chart.outcome(false)
    }

    /// Enumerate tied derivations without changing the first-only parser, under `SearchBudget::DEFAULT`.
    pub fn parse_alternatives(&self, tokens: &[Token]) -> ParseAlternatives {
        self.parse_alternatives_within(tokens, &SearchBudget::DEFAULT)
    }

    /// [`Grammar::parse_alternatives`] under the budget given. `incomplete` is set, with its `cause`, when the
    /// chart or the enumeration was cut short; a cut chart gives no parses, a cut enumeration gives the
    /// minimum-cost derivations found so far.
    pub fn parse_alternatives_within(&self, tokens: &[Token], budget: &SearchBudget) -> ParseAlternatives {
        let mut chart = Chart::new(self, tokens, *budget, false);
        chart.run();
        chart.listed_alternatives(|_| true)
    }

    /// [`Grammar::parse_alternatives_within`] for a caller that reads only the constructions `wanted` names: the
    /// derivations of the others are not listed, and count neither as work nor towards the number that is kept. Where the
    /// finished chart has no complete parse of a wanted one, the `work` is the chart's alone.
    pub fn parse_alternatives_where(&self, tokens: &[Token], budget: &SearchBudget, wanted: impl Fn(usize) -> bool) -> ParseAlternatives {
        let mut chart = Chart::new(self, tokens, *budget, false);
        chart.run();
        if !chart.meter.halted() && !chart.roots().any(|(_, ci)| wanted(ci)) {
            return ParseAlternatives { work: chart.meter.work(), ..ParseAlternatives::default() };
        }
        chart.listed_alternatives(wanted)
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
        let mut chart = Chart::new(self, tokens, *budget, true);
        chart.run();
        chart.expectations()
    }
}

impl<'g> Chart<'g> {
    fn new(g: &'g Grammar, tokens: &'g [Token], budget: SearchBudget, whole: bool) -> Self {
        Chart { g, tokens, whole, b: Buffers::take(tokens.len() + 1), listed: 0, meter: Meter::new(budget) }
    }

    /// Whether the production is opened at set `k`: the token there can start it and the rest of the line can hold it. Where
    /// there is no token a whole chart opens it, as no production is empty.
    fn opens(&self, k: usize, p: usize) -> bool {
        let n = self.tokens.len();
        if k >= n {
            return self.whole;
        }
        let words = self.g.firsts.words();
        let held = self.g.needs.words();
        self.g.firsts.can_start(p, &self.b.starts[k * words..(k + 1) * words])
            && (self.whole || self.g.needs.met(p, &self.b.held[k * held..(k + 1) * held], n - k))
    }

    /// Builds the sets: the productions of `Line` start at set 0; each set is walked while it grows. Only productions the
    /// next token can start are opened; the furthest set is opened whole at the end, as what may come next is read off
    /// it. Stops, with the cause kept in the meter, when a budget runs out.
    fn run(&mut self) {
        let g = self.g;
        let tokens = self.tokens;
        let n = tokens.len();
        let words = g.firsts.words();
        self.b.starts.resize(n * words, 0);
        for (k, t) in tokens.iter().enumerate() {
            let unread = t.lex.is_empty() && is_word(&t.text);
            g.firsts.of_token(t, |class| unread && g.open.contains(&class), &mut self.b.starts[k * words..(k + 1) * words]);
        }
        if !self.whole {
            let words = g.needs.words();
            self.b.held.resize(n * words, 0);
            for (k, t) in tokens.iter().enumerate().rev() {
                if k + 1 < n {
                    self.b.held.copy_within((k + 1) * words..(k + 2) * words, k * words);
                }
                let unread = t.lex.is_empty() && is_word(&t.text);
                g.needs.of_token(t, |class| unread && g.open.contains(&class), &mut self.b.held[k * words..(k + 1) * words]);
            }
        }
        for &p in &g.rules[0].prods {
            if self.opens(0, p) {
                self.add(0, p, 0, 0, None);
            }
        }
        for k in 0..=n {
            let mut i = 0;
            while i < self.b.sets[k].len() {
                if self.meter.halted() {
                    return;
                }
                let Item { prod: p, dot: d, origin: o, .. } = self.b.sets[k][i];
                match g.prods[p].items.get(d) {
                    None => self.complete(k, i, p, o),
                    Some(Elem { sym, .. }) => match sym {
                        Sym::Rule(r) => self.predict(k, *r, false),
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
            self.list_waiting(k);
        }
        if !self.whole {
            return;
        }
        self.open_whole((0..=n).rev().find(|&k| !self.b.sets[k].is_empty()).unwrap_or(0));
    }

    /// Puts the productions of `rule` at set `k`: those the token there can start, or with `whole` all of them. Asked
    /// again for the same set they are all there already, so each only counts as looked at.
    fn predict(&mut self, k: usize, rule: usize, whole: bool) {
        if let Some(&tried) = self.b.predicted.get(&(k, rule, whole)) {
            self.meter.charge_edges(tried);
            return;
        }
        let g = self.g;
        let mut tried = 0;
        for &q in &g.rules[rule].prods {
            if whole || self.opens(k, q) {
                self.add(k, q, 0, k, None);
                tried += 1;
            }
        }
        self.b.predicted.insert((k, rule, whole), tried);
    }

    /// Lists the items of the finished set `k` that wait for a rule, by the rule.
    fn list_waiting(&mut self, k: usize) {
        let g = self.g;
        let waiting = &mut self.b.waiting[k];
        for (j, it) in self.b.sets[k].iter().enumerate() {
            if let Some(Elem { sym: Sym::Rule(r), .. }) = g.prods[it.prod].items.get(it.dot) {
                waiting.push((*r, j));
            }
        }
        waiting.sort_unstable();
        self.listed = k + 1;
    }

    /// The places in the list of set `k` of the items that wait for `rule`.
    fn waiting_for(&self, k: usize, rule: usize) -> std::ops::Range<usize> {
        let list = &self.b.waiting[k];
        let from = list.partition_point(|w| w.0 < rule);
        from..from + list[from..].partition_point(|w| w.0 == rule)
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
        while i < self.b.sets[k].len() && !self.meter.halted() {
            let it = self.b.sets[k][i];
            if let Some(Elem { sym: Sym::Rule(r), .. }) = g.prods[it.prod].items.get(it.dot) {
                self.predict(k, *r, true);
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
        let at = self.b.ways.len();
        let key = (set, prod, dot, origin);
        if let Some(&i) = self.b.index.get(&key) {
            if let Some(way) = way {
                let last = std::mem::replace(&mut self.b.sets[set][i].last, at);
                match self.b.ways.get_mut(last) {
                    Some(link) => link.next = at,
                    None => self.b.sets[set][i].first = at,
                }
                self.b.ways.push(Link { way, next: NONE });
            }
            return;
        }
        if !self.meter.charge(Charge::Insertion) {
            return;
        }
        let i = self.b.sets[set].len();
        self.b.index.insert(key, i);
        let mut item = Item { prod, dot, origin, first: NONE, last: NONE };
        if let Some(way) = way {
            (item.first, item.last) = (at, at);
            self.b.ways.push(Link { way, next: NONE });
        }
        self.b.sets[set].push(item);
    }

    /// The item `i` of set `k` is complete: every item of its origin that waits for its rule moves on. Each item of the
    /// origin counts as looked at.
    fn complete(&mut self, k: usize, i: usize, p: usize, o: usize) {
        // no production is empty, so the origin is an earlier set, finished and listed
        debug_assert!(o < self.listed && o < k);
        let lhs = self.g.prods[p].lhs;
        if !self.meter.charge_edges(self.b.sets[o].len()) {
            return;
        }
        for x in self.waiting_for(o, lhs) {
            let j = self.b.waiting[o][x].1;
            let parent = self.b.sets[o][j];
            self.add(
                k,
                parent.prod,
                parent.dot + 1,
                parent.origin,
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
        if !self.meter.charge_edges(token.lex.len()) {
            return;
        }
        for (e, l) in token.lex.iter().enumerate() {
            if l.class != class || (l.feats & feats) != feats {
                continue;
            }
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
                        penalty: u32::from(l.penalty),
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

    /// The memo of item `i` of set `k`.
    fn memo(&self, k: usize, i: usize) -> Memo {
        self.b.memo[self.b.bases[k] + i]
    }

    /// The least penalty of item `i` of set `k` and the place of its best way. An item that is being computed gives no
    /// way, so a cycle cannot loop.
    fn best(&mut self, k: usize, i: usize) -> Option<(u64, usize)> {
        let at = self.b.bases[k] + i;
        match self.b.memo[at] {
            Memo::Done(r) => return r,
            Memo::Busy => return None,
            Memo::Unset => {}
        }
        let item = self.b.sets[k][i];
        let result = if item.dot == 0 {
            Some((0, NONE))
        } else {
            let extra = self.nest_penalty(k, i);
            self.b.memo[at] = Memo::Busy;
            let mut best: Option<(u64, usize)> = None;
            let mut next = item.first;
            while next != NONE {
                let (here, Link { way, next: after }) = (next, self.b.ways[next]);
                next = after;
                let prev = match way.prev {
                    Some((pk, pi)) => self.best(pk, pi),
                    None => Some((0, NONE)),
                };
                let Some((prev_penalty, _)) = prev else {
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
                if best.is_none_or(|(b, _)| total < b) {
                    best = Some((total, here));
                }
            }
            best
        };
        self.b.memo[at] = Memo::Done(result);
        result
    }

    /// The penalty of the construction `@NAME` stands for, added where its item completes; 0 for any other item.
    fn nest_penalty(&self, set: usize, idx: usize) -> u64 {
        let g = self.g;
        let item = &self.b.sets[set][idx];
        let prod = &g.prods[item.prod];
        if item.dot != prod.items.len() {
            return 0;
        }
        g.rules[prod.lhs].nest.map_or(0, |ci| u64::from(g.constructions[ci].penalty))
    }

    /// The steps of an item whose best way was computed (one step per dot); empty if it was not.
    fn steps(&self, set: usize, idx: usize) -> Vec<Kid> {
        let mut kids = Vec::new();
        let mut at = Some((set, idx));
        while let Some((k, i)) = at {
            let Memo::Done(Some((_, way))) = self.memo(k, i) else { break };
            let Some(link) = self.b.ways.get(way) else { break };
            kids.push(link.way.kid);
            at = link.way.prev;
        }
        kids.reverse();
        kids
    }

    fn prepare_memo(&mut self) {
        let mut size = 0;
        self.b.bases.clear();
        for set in &self.b.sets {
            self.b.bases.push(size);
            size += set.len();
        }
        self.b.memo.clear();
        self.b.memo.resize(size, Memo::Unset);
    }

    /// The derivations of the finished chart; a chart cut short by a budget gives none.
    fn listed_alternatives(&mut self, wanted: impl Fn(usize) -> bool) -> ParseAlternatives {
        if self.meter.halted() {
            return ParseAlternatives { parses: Vec::new(), incomplete: true, cause: self.meter.cause(), work: self.meter.work() };
        }
        self.prepare_memo();
        self.alternatives(wanted)
    }

    /// The complete `Line` items over the whole line, each as `(item, construction)`, in the order of the last set.
    fn roots(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
        let g = self.g;
        self.b.sets[self.tokens.len()].iter().enumerate().filter_map(move |(i, it)| {
            let prod = &g.prods[it.prod];
            let whole = it.origin == 0 && prod.lhs == 0 && it.dot == prod.items.len();
            prod.construction.filter(|_| whole).map(|ci| (i, ci))
        })
    }

    /// The outcome of the finished chart. A chart cut short by a budget gives no parses.
    fn outcome(mut self, whole: bool) -> Searched {
        let n = self.tokens.len();
        let cause = self.meter.cause();
        let parses = if self.meter.halted() {
            Vec::new()
        } else {
            self.prepare_memo();
            self.parses()
        };
        let furthest = (0..=n).rev().find(|&k| !self.b.sets[k].is_empty()).unwrap_or(0);
        let (expected, open) = if whole { (self.expected(furthest), self.open(furthest)) } else { Default::default() };
        let outcome = Outcome { parses, furthest, expected, open };
        Searched { outcome, work: self.meter.work(), cause }
    }
}

/// A word that is letters only (an unknown word the open classes may stand for).
fn is_word(text: &str) -> bool {
    !text.is_empty() && text.chars().all(char::is_alphabetic)
}
