//! A language-free grammar engine (docs/lingua.md 20.7): a compiler of a text description and an Earley
//! chart parser with integer penalties. Nothing here knows a language; the classes, the rules and the
//! constructions all come from the text the caller compiles.
//!
//! The syntax of the text (`#` starts a comment; empty lines are skipped; a line that starts with white
//! space is a field of the block above it):
//!
//! ```text
//! classes  WH COP N ...                    the token classes
//! features base past 3s ...                at most 64; the bit of a feature is its place
//! open     N V                             classes an unknown word may stand for (penalty 5)
//! rule Np := PRON:h | DET:d? ADJ:q* N:h    a sub-sequence; a following "| ..." line adds alternatives
//! template name<P1, P2>                    a block of fields, with parameters
//! gives NAME "w" "w" = VALUE              what the alternative of rule NAME made of these literal words stands for
//! construction name                        a block: seq, means, level, penalty, example, other fields
//! construction name = template<A1, A2>     the template's fields, every whole word of a parameter
//!                                          replaced by its argument; the block's own fields follow
//! ```
//!
//! An item of a `seq` is one word: `SYMBOL`, `SYMBOL(f1,f2)` (a class with features that must hold),
//! `SYMBOL:label`, or `"word"` (a literal that matches the token text), each optionally followed by `?`
//! (absent or present) or `*` (repeated). A symbol is a rule or a class; `none` drops the item.
//! The `seq` is expanded into sequences (no sequence may be empty; at most 256 per alternative), each
//! one a production of the rule `Line`, which the parser starts from.
//!
//! In a `seq` (not in a rule), `@NAME`, optionally labelled (`@aux-question:q`) and with `?` or `*`, stands for a complete
//! parse of the construction `NAME` over a span of the line (the tree keeps it as a node whose `sym` is `NAME` and whose
//! kids are its own; `Tree::capture` goes through it by its label). The inner parse runs in the same chart, so it is
//! charged to the same `Meter`: one budget, one cause when it runs out. The construction's own `penalty` is added where
//! it stands inside another; its `agree` lines are checked only when it is a root. At most `MAX_NESTING` constructions
//! stand under one another; `NAME` must exist and no construction may name itself, directly or through others
//! (compile errors with the line).
//!
//! A block may also carry `agree PATH ~ PATH : FEAT FEAT ...` (repeatable; a template's lines are copied into each
//! instance like its other fields): the leaf readings at the two paths (labels joined by `.`, as in
//! `Tree::capture`; a side may list alternatives `x|L`, the first that captures a node is used, and none captured
//! means the agreement is not checked; a node that is not a leaf carries no features) must share one of the listed features, or either side carries none of them. A parse whose
//! tree breaks an agreement still stands; it costs `AGREEMENT_PENALTY` more for each one it breaks (`broken`). The
//! penalty is added after the tree is built, so a cheaper derivation of the same construction that agrees is not
//! searched for (first version).
//!
//! Output: `Grammar::parse` gives, per construction, its least-penalty parse as a tree (`Tree`), the
//! classes or literals that may come next at the furthest token (`expected`), and the open slots
//! there (`open`). Tree leaves are tokens; a rule is a node labelled with its item label; the
//! synthetic repetition rules leave no node.
#![forbid(unsafe_code)]

pub mod morph;
mod agree;
mod chart;
mod spec;
pub use agree::{broken, AGREEMENT_PENALTY};
#[cfg(test)]
mod tests;

/// The most constructions that may stand as `@NAME` under one another (a construction under a construction under one).
pub const MAX_NESTING: usize = 2;

/// A compiled grammar: its classes, features, rules, productions and constructions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grammar {
    classes: Vec<String>,
    features: Vec<String>,
    open: Vec<u16>,
    rules: Vec<Rule>,
    prods: Vec<Prod>,
    constructions: Vec<Construction>,
    gives: Vec<Given>,
    /// What each production can begin with, for the chart.
    firsts: chart::Firsts,
    needs: chart::Needs,
    /// The fingerprint of the text ([`Grammar::print`]).
    print: u64,
}

/// What an alternative of a rule stands for (`gives NAME "w" "w" = VALUE`): the words of the alternative, all literal, and a
/// value the crate keeps as text and never reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Given {
    pub rule: String,
    pub words: Vec<String>,
    pub value: String,
}

/// One construction of the text, with its fields (`seq` and `means` are required; `level` defaults to
/// empty, `penalty` to 0). `fields` holds the other keys, in the order read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Construction {
    pub name: String,
    /// The template the construction was made from, if any.
    pub template: Option<String>,
    pub seq: String,
    /// Empty when the construction has `meaning` lines instead.
    pub means: String,
    /// The meaning-recipe lines (`meaning`, `bind`, `fixed`, `require`, `direction`), verbatim as
    /// "key rest", in order. The crate never interprets them.
    pub semantics: Vec<String>,
    /// The source line of each entry of `semantics`.
    pub semantics_lines: Vec<usize>,
    pub level: String,
    pub penalty: u32,
    /// The `agree` lines, in the order written.
    pub agreements: Vec<Agreement>,
    pub examples: Vec<String>,
    pub fields: Vec<(String, String)>,
    /// The `gives` lines of every rule the construction reaches, in the order of the text, so that whoever compiles its
    /// meaning needs no grammar beside it.
    pub gives: Vec<Given>,
}

/// An agreement between two slots of a construction: the paths (labels from the root) and the features compared.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Agreement {
    /// The alternatives of each side (paths from the root); the first that captures a node is used.
    pub left: Vec<Vec<String>>,
    pub right: Vec<Vec<String>>,
    pub feats: u64,
}

impl Agreement {
    /// The nodes the left side reaches in a tree: those of the first alternative that captures any.
    pub fn left_nodes(&self, tree: &Tree) -> Vec<usize> {
        reach(tree, &self.left)
    }

    /// The nodes the right side reaches in a tree.
    pub fn right_nodes(&self, tree: &Tree) -> Vec<usize> {
        reach(tree, &self.right)
    }
}

fn reach(tree: &Tree, alternatives: &[Vec<String>]) -> Vec<usize> {
    alternatives.iter().find_map(|path| {
        let steps: Vec<&str> = path.iter().map(String::as_str).collect();
        match tree.capture(0, &steps) {
            Capture::Missing => None,
            Capture::One(n) => Some(vec![n]),
            Capture::Many(ns) => Some(ns),
        }
    }).unwrap_or_default()
}

impl Construction {
    /// The agreements of the construction, in the order written.
    pub fn agreements(&self) -> &[Agreement] {
        &self.agreements
    }
}

/// One reading of a token: its class, the features it has, a penalty (a slip), and a tag for the caller.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Lex {
    pub class: u16,
    pub feats: u64,
    pub penalty: u8,
    pub tag: u32,
}

/// A word of the line with every reading the caller found for it. A token with no reading may still
/// stand for an open class (see `Grammar::parse`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Token {
    pub text: String,
    pub lex: Vec<Lex>,
}

/// The tree of one parse. `nodes[0]` is the construction; a node's kids are in order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tree {
    pub nodes: Vec<TNode>,
}

/// A node of a tree: its symbol (the construction's name, a rule's name, or a class for a leaf), its
/// label in the construction, the tokens it spans (`from..to`), its kids, and for a leaf the token.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TNode {
    pub sym: String,
    pub label: Option<String>,
    pub from: usize,
    pub to: usize,
    pub kids: Vec<usize>,
    pub leaf: Option<Leaf>,
}

/// A leaf: the token, the reading used (`None` for a literal or an unknown word), and whether the word
/// was unknown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Leaf {
    pub token: usize,
    pub lex: Option<usize>,
    pub unknown: bool,
}

/// A complete parse of one construction: its penalty (the parse's plus the construction's) and tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Parse {
    pub construction: usize,
    pub penalty: u32,
    pub tree: Tree,
}

/// Minimum-cost derivations for each construction, with a bound on enumeration.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ParseAlternatives {
    pub parses: Vec<Parse>,
    /// True if the search could not enumerate every minimum derivation: `cause` is then set.
    pub incomplete: bool,
    /// Why the search is incomplete (the first cause it met), or none when it finished.
    pub cause: Option<Exhausted>,
    /// The work the search did.
    pub work: SearchWork,
}

/// Why a search stopped before it finished. These are limits of the search, never of the input: a line with
/// more words than the caller allows is refused by the caller before the grammar is asked, and that refusal is
/// a different thing from any of these.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Exhausted {
    /// The chart would hold more items than `SearchBudget::insertions`.
    Insertions,
    /// The chart search looked at more candidate edges than `SearchBudget::edge_visits`.
    EdgeVisits,
    /// The enumeration built more partial derivations than `SearchBudget::derivations`.
    Derivations,
    /// The search would retain more items and partial derivations than `SearchBudget::peak_items`.
    PeakItems,
    /// The enumeration followed more chart states than its visit cap.
    Visits,
    /// The enumeration went deeper than its depth cap.
    Depth,
    /// The enumeration met a state it was already inside (a cycle of equal cost).
    Cycle,
    /// There are more tied derivations than the cap on explicit alternatives.
    Alternatives,
}

/// What a chart search did, in whole units. The same grammar, tokens and budget always give the same numbers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SearchWork {
    /// Items that entered the chart.
    pub insertions: u64,
    /// Candidate edges looked at (tries to add an item, parents looked at on completion, readings scanned).
    pub edge_visits: u64,
    /// Partial derivations built while tied derivations were enumerated (zero for `parse`).
    pub derivations: u64,
    /// The most items and partial derivations retained at one time.
    pub peak_items: u64,
}

/// The integer budgets of one search: the most work of each kind it may do. A budget of `n` allows `n` units;
/// the search stops, with the cause, on the `n + 1`-th.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SearchBudget {
    pub insertions: u64,
    pub edge_visits: u64,
    pub derivations: u64,
    pub peak_items: u64,
}

impl SearchBudget {
    /// PROPOSED, NOT FROZEN (B03D): to be frozen by the lead after the work of the longest accepted English
    /// lines is measured (`SearchWork` of a 24-word line). Chosen so that nothing a line within the callers'
    /// word limit does today is cut: `derivations` is the product of the two existing caps (64 results per
    /// state times 65,536 states followed); the others are far above any chart measured so far.
    pub const DEFAULT: SearchBudget =
        SearchBudget { insertions: 1 << 20, edge_visits: 1 << 24, derivations: 64 * 65_536, peak_items: 1 << 23 };
}

impl Default for SearchBudget {
    fn default() -> SearchBudget {
        SearchBudget::DEFAULT
    }
}

/// An outcome with the work behind it and, when the chart was cut short, why. A chart that was cut gives no
/// parses (a parse found in half a chart need not be the cheapest); `furthest`, `expected` and `open` still say
/// how far it got.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Searched {
    pub outcome: Outcome,
    pub work: SearchWork,
    pub cause: Option<Exhausted>,
}

/// An open slot at the furthest token: the construction, the symbol expected (a class, a quoted
/// literal, or a rule), and the label of that item.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Open {
    pub construction: usize,
    pub slot_sym: String,
    pub label: Option<String>,
}

/// One terminal expected at the end of a fully consumed prefix.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Expectation {
    /// The construction that leads to this expectation.
    pub construction: usize,
    /// Roles from the outer constituent inward; the construction itself is omitted.
    pub path: Vec<String>,
    /// A class or literal, formatted as by the chart outcome.
    pub terminal: String,
}

/// A budget which cut short the search for expectation paths.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ExpectationLimit {
    Depth,
    Visits,
    Results,
}

/// Diagnostics for an expectation search. An empty list of limits means it finished.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ExpectationSearch {
    pub paths: Vec<Expectation>,
    pub limits: std::collections::BTreeSet<ExpectationLimit>,
    pub chart: ChartSize,
    /// Set when the chart itself was cut short by the budget (then `paths` is what the cut chart allowed).
    pub exhausted: Option<Exhausted>,
    /// The work the chart did, in the whole units of `SearchWork`.
    pub work: SearchWork,
}

/// The size of the packed input chart before expectation paths are enumerated.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ChartSize {
    pub positions: usize,
    pub items: usize,
    pub edges: usize,
}

/// What the parser found: the parses (sorted by penalty, then construction), the furthest token that
/// some parse state reached, what may come there, and the open slots there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome {
    pub parses: Vec<Parse>,
    pub furthest: usize,
    pub expected: Vec<String>,
    pub open: Vec<Open>,
}

/// What a `seq` item matches: a rule, a class with the features it needs, or a literal word.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Sym {
    Rule(usize),
    Class(u16, u64),
    Lit(String),
}

/// A symbol of a production with its label.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Elem {
    sym: Sym,
    label: Option<String>,
}

/// A production: its left side (a rule index; 0 is `Line`), its items, and for a construction's
/// production the construction it came from.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Prod {
    lhs: usize,
    items: Vec<Elem>,
    construction: Option<usize>,
}

/// A rule: its name, its productions, and for a repetition rule (`X*`) the symbol it repeats.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Rule {
    name: String,
    prods: Vec<usize>,
    star: Option<Sym>,
    /// For the rule that stands for `@NAME`: the construction `NAME`, whose penalty the rule adds where it completes.
    nest: Option<usize>,
}

impl Grammar {
    /// The id of a class, by name.
    pub fn class(&self, name: &str) -> Option<u16> {
        self.classes
            .iter()
            .position(|c| c == name)
            .and_then(|i| u16::try_from(i).ok())
    }

    /// The name of a class; an unknown id gives "".
    pub fn class_name(&self, id: u16) -> &str {
        self.classes.get(usize::from(id)).map_or("", String::as_str)
    }

    /// The bit of a feature: the feature's place in the `features` line.
    pub fn feat(&self, name: &str) -> Option<u64> {
        self.features
            .iter()
            .position(|f| f == name)
            .map(|i| 1u64 << i)
    }

    /// A number of the text the grammar was compiled from: another text has another number.
    pub fn print(&self) -> u64 {
        self.print
    }

    /// The constructions, in the order of the text.
    pub fn constructions(&self) -> &[Construction] {
        &self.constructions
    }

    /// The `gives` lines, in the order of the text.
    pub fn gives(&self) -> &[Given] {
        &self.gives
    }

    /// Whether the word is a literal of some production: a word the grammar itself is written with.
    pub fn has_literal(&self, word: &str) -> bool {
        self.firsts.written(word)
    }

    /// The spellings of a rule made entirely of one-literal alternatives.
    pub fn literal_choices(&self, name: &str) -> Option<Vec<&str>> {
        let rule = self.rules.iter().find(|rule| rule.name == name)?;
        rule.prods.iter().map(|&id| match self.prods[id].items.as_slice() {
            [Elem { sym: Sym::Lit(word), .. }] => Some(word.as_str()),
            _ => None,
        }).collect()
    }

    /// The word sequences of a rule whose every alternative is made of literals and of other such rules (`"how" "many"`,
    /// `Can "i"`); none for any other rule, and at most 64 sequences.
    pub fn literal_alternatives(&self, name: &str) -> Option<Vec<Vec<&str>>> {
        let at = self.rules.iter().position(|rule| rule.name == name)?;
        let out = self.expand(at, 4)?;
        (!out.is_empty() && out.len() <= 64).then_some(out)
    }

    /// How many of the words, from the first, the rule or class may cover: each count once, the longest first. `is` tells
    /// whether a word is of a class.
    pub fn covers(&self, name: &str, words: &[String], is: &dyn Fn(&str, &str) -> bool) -> Vec<usize> {
        let sym = match self.rules.iter().position(|rule| rule.name == name) {
            Some(at) => Sym::Rule(at),
            None => match self.class(name) {
                Some(id) => Sym::Class(id, 0),
                None => return Vec::new(),
            },
        };
        let mut ends = self.ends(&sym, words, is, 8);
        ends.sort_unstable_by(|a, b| b.cmp(a));
        ends.dedup();
        ends
    }

    fn ends(&self, sym: &Sym, words: &[String], is: &dyn Fn(&str, &str) -> bool, depth: u8) -> Vec<usize> {
        let one = |yes: bool| if yes { vec![1] } else { Vec::new() };
        let rule = match sym {
            Sym::Lit(w) => return one(words.first() == Some(w)),
            Sym::Class(id, _) => return one(words.first().is_some_and(|w| is(self.class_name(*id), w))),
            Sym::Rule(r) => &self.rules[*r],
        };
        if depth == 0 || rule.star.is_some() {
            return Vec::new();
        }
        let mut out = Vec::new();
        for &id in &rule.prods {
            let mut at = vec![0];
            for elem in &self.prods[id].items {
                at = at.iter().flat_map(|&n| self.ends(&elem.sym, &words[n..], is, depth - 1).into_iter().map(move |k| n + k)).collect();
                at.sort_unstable();
                at.dedup();
            }
            out.extend(at);
        }
        out
    }

    /// Whether every alternative of the rule has an item of the class (`NUM` in `NUM:count N:item`).
    pub fn rule_uses_class(&self, name: &str, class: &str) -> bool {
        let Some(id) = self.class(class) else { return false };
        let prods: Vec<usize> = self.rules.iter().filter(|rule| rule.name == name).flat_map(|rule| rule.prods.iter().copied()).collect();
        !prods.is_empty() && prods.iter().all(|&p| self.prods[p].items.iter().any(|e| matches!(e.sym, Sym::Class(c, _) if c == id)))
    }

    fn expand(&self, rule: usize, depth: u8) -> Option<Vec<Vec<&str>>> {
        let rule = self.rules.get(rule)?;
        if rule.prods.is_empty() || rule.star.is_some() || depth == 0 {
            return None;
        }
        let mut out: Vec<Vec<&str>> = Vec::new();
        for &id in &rule.prods {
            let mut seqs: Vec<Vec<&str>> = vec![Vec::new()];
            for elem in &self.prods[id].items {
                let parts: Vec<Vec<&str>> = match &elem.sym {
                    Sym::Lit(w) => vec![vec![w.as_str()]],
                    Sym::Rule(r) => self.expand(*r, depth - 1)?,
                    Sym::Class(..) => return None,
                };
                seqs = seqs.iter().flat_map(|s| parts.iter().map(move |p| s.iter().chain(p).copied().collect())).collect();
                if seqs.len() > 64 {
                    return None;
                }
            }
            if seqs.iter().any(Vec::is_empty) {
                return None;
            }
            out.extend(seqs);
        }
        Some(out)
    }

    /// The labels on the immediate children of a construction, across its productions.
    pub fn construction_labels(&self, id: usize) -> impl Iterator<Item = &str> {
        self.prods.iter().filter(move |prod| prod.construction == Some(id))
            .flat_map(|prod| prod.items.iter().filter_map(|elem| elem.label.as_deref()))
    }
}

/// What a path finds in a tree: nothing, one node, or several (in preorder of the steps).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Capture {
    Missing,
    One(usize),
    Many(Vec<usize>),
}

impl Tree {
    /// The nodes a path of steps reaches from node `of`. A step matches a direct kid by label, or by
    /// symbol when the kid has no label; each step descends from every node matched so far.
    pub fn capture(&self, of: usize, path: &[&str]) -> Capture {
        let mut here = vec![of];
        for step in path {
            let mut next = Vec::new();
            for &n in &here {
                let Some(node) = self.nodes.get(n) else { continue };
                for &k in &node.kids {
                    let Some(kid) = self.nodes.get(k) else { continue };
                    let hit = match kid.label.as_deref() {
                        Some(l) => l == *step,
                        None => kid.sym == *step,
                    };
                    if hit {
                        next.push(k);
                    }
                }
            }
            here = next;
        }
        if path.is_empty() || here.is_empty() {
            return Capture::Missing;
        }
        match here.as_slice() {
            [one] => Capture::One(*one),
            _ => Capture::Many(here),
        }
    }

    /// The first direct kid of node `of` with the label.
    pub fn kid(&self, of: usize, label: &str) -> Option<usize> {
        self.kids(of, label).first().copied()
    }

    /// The direct kids of node `of` with the label, in order.
    pub fn kids(&self, of: usize, label: &str) -> Vec<usize> {
        let Some(node) = self.nodes.get(of) else {
            return Vec::new();
        };
        node.kids
            .iter()
            .copied()
            .filter(|&k| self.nodes[k].label.as_deref() == Some(label))
            .collect()
    }

    /// The first node with the label, in preorder from the root.
    pub fn find(&self, label: &str) -> Option<usize> {
        self.preorder(0)
            .into_iter()
            .find(|&i| self.nodes[i].label.as_deref() == Some(label))
    }

    /// The leaf nodes under node `of` (and `of` itself if it is a leaf), left to right.
    pub fn leaves(&self, of: usize) -> Vec<usize> {
        self.preorder(of)
            .into_iter()
            .filter(|&i| self.nodes[i].leaf.is_some())
            .collect()
    }

    /// Node indices in preorder, starting at `start`, kids in order.
    fn preorder(&self, start: usize) -> Vec<usize> {
        let mut out = Vec::new();
        let mut stack = Vec::new();
        if start < self.nodes.len() {
            stack.push(start);
        }
        while let Some(i) = stack.pop() {
            out.push(i);
            stack.extend(self.nodes[i].kids.iter().rev().copied());
        }
        out
    }
}
