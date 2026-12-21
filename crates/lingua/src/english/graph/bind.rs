//! The meaning of a construction as data (docs/lingua.md 22.22): the recipe lines under a construction of the grammar
//! (`meaning`, `bind`, `fixed`, `require`, `ignore`, `direction`) compiled once into a [`Recipe`], and [`lower`], which
//! builds the message of a parse from its tree by captures (`Tree::capture`). The grammar crate keeps the lines as text;
//! nothing here names a construction, a word list or an English phrase: a second construction with the same lines
//! reads the same.
//!
//! Compiled recipes are not cached: a recipe is a handful of short lines and only a construction that has some is
//! compiled, once per parse that reaches `meaning.rs`, so there is no cache to go stale when [`super::load`] swaps the
//! grammar. [`check`] compiles every recipe of a grammar and is what `load` calls before it takes one.
//!
//! Extensions to contract C1, named in the report: `ignore LABEL...` (labels of the construction's own items that the
//! meaning does not keep, such as the copula `x`), `require PATH = "a"|"b" [opt]` (alternatives; `opt` lets a missing
//! path pass). Everything under a path the recipe walks must be covered by a `bind`, a `require` or an `ignore`; what
//! is not covered makes the line no match, so a recipe reads exactly the shape it names.

use std::cell::Cell;

use super::classes::Word;
use crate::mcl::legend::{self, Class};
use crate::mcl::{Act, Attrs, Certainty, Concept, Ent, Message, Node, NodeId, Role, Source};
use grammar::{Capture, Construction, Grammar, Tree};

#[path = "bind_legacy.rs"]
mod legacy;
#[cfg(test)]
#[path = "bind_tests.rs"]
mod tests;

thread_local! {
    /// Whether this thread reads constructions by their recipes (it does, by default).
    static NATIVE: Cell<bool> = const { Cell::new(true) };
}

/// The switch of this thread: with it off a construction that has a recipe is read by the older `told_lack`.
pub fn set_native(on: bool) {
    NATIVE.with(|n| n.set(on));
}

/// Whether recipes read constructions (they do, by default).
pub fn native() -> bool {
    NATIVE.with(|n| n.get())
}

/// What lowering a parse gave.
#[allow(dead_code)]
#[derive(Debug)]
pub(crate) enum Lowered {
    /// The message of the parse.
    Meaning(Message),
    /// The tree is not the shape the recipe names.
    NoMatch,
    /// Materially different messages from one tree (not given by a single recipe today).
    Conflict(Vec<Message>),
    /// A message that lacks these roles.
    Incomplete(Vec<Role>),
    /// A recipe that is not for reading (`direction output`).
    Refused,
}

/// Which way a recipe works.
#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Direction {
    Input,
    Output,
    Both,
    Lossy,
}

/// A role no capture fills.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Fixed {
    Unknown,
    Speaker,
    Addressee,
    Asked,
}

#[derive(Clone, Debug)]
struct Bind {
    role: Role,
    path: Vec<String>,
    classes: Vec<Class>,
    opt: bool,
}

#[derive(Clone, Debug)]
struct Require {
    path: Vec<String>,
    words: Vec<String>,
    opt: bool,
}

/// A compiled `meaning` block: immutable.
#[derive(Clone, Debug)]
pub(crate) struct Recipe {
    act: Act,
    event: Concept,
    negative: bool,
    fixed: Vec<(Role, Fixed)>,
    binds: Vec<Bind>,
    requires: Vec<Require>,
    ignore: Vec<String>,
    direction: Direction,
}

const CLASSES: [Class; 13] = [
    Class::Event, Class::Thing, Class::Trade, Class::Place, Class::Feeling, Class::Time, Class::Quality,
    Class::Person, Class::Skill, Class::Material, Class::Need, Class::Animal, Class::Relation,
];

fn class_of(name: &str) -> Option<Class> {
    CLASSES.iter().copied().find(|c| format!("{c:?}") == name)
}

fn path_of(text: &str) -> Result<Vec<String>, String> {
    let steps: Vec<String> = text.trim().split('.').map(|s| s.trim().to_string()).collect();
    let ok = |s: &String| !s.is_empty() && s.chars().all(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | '(' | ')'));
    if steps.iter().all(ok) {
        Ok(steps)
    } else {
        Err(format!("bad path '{}'", text.trim()))
    }
}

fn quoted(text: &str) -> Result<Vec<String>, String> {
    text.split('|')
        .map(|w| {
            let w = w.trim();
            match w.strip_prefix('"').and_then(|w| w.strip_suffix('"')) {
                Some(word) if !word.is_empty() => Ok(word.to_string()),
                _ => Err(format!("'{w}' is not a quoted word")),
            }
        })
        .collect()
}

/// One recipe line, parsed into the recipe being built.
fn line_into(r: &mut Recipe, line: &str) -> Result<(), String> {
    let (key, rest) = line.split_once(char::is_whitespace).map_or((line, ""), |(k, r)| (k, r.trim()));
    match key {
        "meaning" => {} // read first, by `compile`
        "bind" => {
            let (role, right) = rest.split_once("<-").ok_or("bind needs 'ROLE <- PATH : CLASS'")?;
            let role = Role::from_name(role.trim()).ok_or_else(|| format!("unknown role '{}'", role.trim()))?;
            let (path, classes) = right.split_once(':').ok_or("bind needs ': CLASS' after the path")?;
            let mut it = classes.split_whitespace();
            let names = it.next().ok_or("bind names no class")?;
            let opt = match it.next() {
                None => false,
                Some("opt") if it.next().is_none() => true,
                Some(other) => return Err(format!("unexpected '{other}' after the classes")),
            };
            let classes = names.split('|').map(|n| class_of(n).ok_or_else(|| format!("unknown class '{n}'"))).collect::<Result<Vec<_>, _>>()?;
            if r.binds.iter().any(|b| b.role == role) || r.fixed.iter().any(|(f, _)| *f == role) {
                return Err(format!("role {} is filled twice", role.name()));
            }
            r.binds.push(Bind { role, path: path_of(path)?, classes, opt });
        }
        "fixed" => {
            let (role, what) = rest.split_once('=').ok_or("fixed needs 'ROLE = unknown|speaker|addressee|asked'")?;
            let role = Role::from_name(role.trim()).ok_or_else(|| format!("unknown role '{}'", role.trim()))?;
            let what = match what.trim() {
                "unknown" => Fixed::Unknown,
                "speaker" => Fixed::Speaker,
                "addressee" => Fixed::Addressee,
                "asked" => Fixed::Asked,
                other => return Err(format!("'{other}' is not unknown, speaker, addressee or asked")),
            };
            if r.binds.iter().any(|b| b.role == role) || r.fixed.iter().any(|(f, _)| *f == role) {
                return Err(format!("role {} is filled twice", role.name()));
            }
            r.fixed.push((role, what));
        }
        "require" => {
            let (path, words) = rest.split_once('=').ok_or("require needs 'PATH = \"word\"'")?;
            let words = words.trim();
            let (words, opt) = match words.strip_suffix(" opt") {
                Some(w) => (w, true),
                None => (words, false),
            };
            r.requires.push(Require { path: path_of(path)?, words: quoted(words)?, opt });
        }
        "ignore" => {
            if rest.is_empty() {
                return Err("ignore names no label".to_string());
            }
            r.ignore.extend(rest.split_whitespace().map(str::to_string));
        }
        "direction" => {
            let mut it = rest.split_whitespace();
            r.direction = match it.next() {
                Some("input") => Direction::Input,
                Some("output") => Direction::Output,
                Some("both") => Direction::Both,
                Some("lossy") if it.next().is_some() => Direction::Lossy,
                Some("lossy") => return Err("lossy needs a reason".to_string()),
                _ => return Err("direction is input, output, both or lossy REASON".to_string()),
            };
        }
        other => return Err(format!("unknown recipe line '{other}'")),
    }
    Ok(())
}

/// The recipe of a construction; None when it has no `meaning` line. An error names the construction and the source
/// line of the fault.
pub(crate) fn compile(c: &Construction) -> Result<Option<Recipe>, String> {
    let at = |i: usize| c.semantics_lines.get(i).copied().unwrap_or(0);
    let fault = |i: usize, why: String| format!("{}: line {}: {why}", c.name, at(i));
    let key = |l: &String| l.split_whitespace().next().unwrap_or("").to_string();
    let heads: Vec<usize> = (0..c.semantics.len()).filter(|&i| key(&c.semantics[i]) == "meaning").collect();
    let Some(&head) = heads.first() else {
        return match c.semantics.iter().position(|l| key(l) != "direction") {
            Some(i) => Err(fault(i, "recipe lines with no `meaning` line".to_string())),
            None => Ok(None),
        };
    };
    if heads.len() > 1 {
        return Err(fault(heads[1], "a construction has one `meaning` line".to_string()));
    }
    if !matches!(c.means.trim(), "" | "none") {
        return Err(fault(head, format!("has `means {}` and `meaning`: a construction has one of them", c.means.trim())));
    }
    let mut words = c.semantics[head].split_whitespace().skip(1);
    let act = words.next().and_then(Act::from_name).ok_or_else(|| fault(head, "meaning needs an act of MCL".to_string()))?;
    let name = words.next().ok_or_else(|| fault(head, "meaning needs an event".to_string()))?;
    let event = legend::concept(name).filter(|e| legend::get(*e).is_some_and(|e| e.class == Class::Event)).ok_or_else(|| fault(head, format!("'{name}' is not an event of the legend")))?;
    let negative = match words.next() {
        None => false,
        Some("neg") if words.next().is_none() => true,
        Some(other) => return Err(fault(head, format!("unexpected '{other}' after the event"))),
    };
    let mut r = Recipe { act, event, negative, fixed: Vec::new(), binds: Vec::new(), requires: Vec::new(), ignore: Vec::new(), direction: Direction::Input };
    for (i, line) in c.semantics.iter().enumerate() {
        line_into(&mut r, line.trim()).map_err(|why| fault(i, why))?;
    }
    // `ignore` is no key of the grammar crate's recipe lines; the crate keeps it among the other fields of the block.
    for (key, value) in &c.fields {
        if key == "ignore" {
            line_into(&mut r, &format!("ignore {value}")).map_err(|why| fault(head, why))?;
        }
    }
    Ok(Some(r))
}

/// The symbols and labels of the items of a construction's `seq`: what the first step of a path may name.
fn seq_names(seq: &str) -> Vec<String> {
    let mut out = Vec::new();
    for item in seq.split(|c: char| c.is_whitespace() || c == '|') {
        let item = item.trim_end_matches(['?', '*', '+']);
        if item.is_empty() || item.starts_with('"') {
            continue;
        }
        match item.rsplit_once(':') {
            Some((sym, label)) => out.extend([sym.to_string(), label.to_string()]),
            None => out.push(item.to_string()),
        }
    }
    out
}

/// Compiles the recipe of every construction of a grammar; the first fault, with the construction and the line, is
/// the error, so a grammar with a bad recipe is refused before it is used. The first step of every path must name an
/// item of the construction's `seq`; the deeper steps are met at lowering (the grammar crate gives no rule listing).
pub(crate) fn check(g: &Grammar) -> Result<(), String> {
    for c in g.constructions() {
        let Some(r) = compile(c)? else { continue };
        let names = seq_names(&c.seq);
        let line_of = |what: &str| c.semantics.iter().position(|l| l.contains(what)).and_then(|i| c.semantics_lines.get(i)).copied().unwrap_or(0);
        let firsts = r.binds.iter().map(|b| &b.path[0]).chain(r.requires.iter().map(|q| &q.path[0])).chain(r.ignore.iter());
        for first in firsts {
            if !names.contains(first) {
                return Err(format!("{}: line {}: '{first}' is no item of `seq {}`", c.name, line_of(first), c.seq));
            }
        }
    }
    Ok(())
}

/// The nodes a capture found.
fn found(c: Capture) -> Vec<usize> {
    match c {
        Capture::Missing => Vec::new(),
        Capture::One(n) => vec![n],
        Capture::Many(v) => v,
    }
}

fn token_of(tree: &Tree, n: usize) -> Option<usize> {
    tree.nodes.get(n)?.leaf.as_ref().map(|l| l.token)
}

fn steps(path: &[String]) -> Vec<&str> {
    path.iter().map(String::as_str).collect()
}

/// A noun phrase a bind reaches: its concept and whether the hearer is held to know it.
struct Phrase {
    concept: Concept,
    given: bool,
}

/// The noun phrase at the end of a bind's path: a node of the phrase (its head `h` and determiner `d` are its kids,
/// and no other kid may stand) or the head leaf itself (its determiner is then a kid of its parent).
fn phrase(b: &Bind, tree: &Tree, words: &[Word], at: usize) -> Option<Phrase> {
    let (head, owner) = if tree.nodes[at].leaf.is_some() {
        let owner = match b.path.len() {
            1 => 0,
            n => match tree.capture(0, &steps(&b.path[..n - 1])) {
                Capture::One(o) => o,
                _ => return None,
            },
        };
        (at, owner)
    } else {
        if tree.nodes[at].kids.iter().any(|&k| !matches!(tree.nodes[k].label.as_deref(), Some("h" | "d"))) {
            return None;
        }
        (tree.kid(at, "h")?, at)
    };
    let (concept, _) = crate::english::lexicon::lookup(&words[token_of(tree, head)?].text).noun?;
    let concept = concept.mcl();
    if !b.classes.contains(&legend::get(concept)?.class) {
        return None;
    }
    let det = tree.kid(owner, "d").and_then(|d| token_of(tree, d)).map(|t| words[t].text.as_str());
    Some(Phrase { concept, given: matches!(det, Some("the" | "that" | "this")) })
}

/// Whether every kid of every node the recipe walks through is named by it: a bind, a require, an ignore, or (under
/// the root only) a leaf that is no item of its own (the words of the pattern, the end of the line).
fn covered(r: &Recipe, tree: &Tree) -> bool {
    let paths = r.binds.iter().map(|b| &b.path).chain(r.requires.iter().map(|q| &q.path));
    let (mut closed, mut named) = (vec![0usize], Vec::new());
    for path in paths {
        for k in 1..=path.len() {
            let nodes = found(tree.capture(0, &steps(&path[..k])));
            if k < path.len() {
                closed.extend(nodes.iter().copied());
            }
            named.extend(nodes);
        }
    }
    closed.iter().all(|&n| {
        tree.nodes[n].kids.iter().all(|&k| {
            let label = tree.nodes[k].label.as_deref();
            named.contains(&k) || label.is_some_and(|l| r.ignore.iter().any(|i| i == l)) || (n == 0 && label.is_none() && tree.nodes[k].leaf.is_some())
        })
    })
}

/// The message of a parse by the recipe: the roles filled by captures of the tree and the fixed ones, checked and
/// canonical; or why there is none.
pub(crate) fn lower(r: &Recipe, tree: &Tree, words: &[Word]) -> Lowered {
    if r.direction == Direction::Output {
        return Lowered::Refused;
    }
    if !covered(r, tree) {
        return Lowered::NoMatch;
    }
    for q in &r.requires {
        match tree.capture(0, &steps(&q.path)) {
            Capture::Missing if q.opt => {}
            Capture::One(n) => match token_of(tree, n) {
                Some(t) if q.words.iter().any(|w| *w == words[t].text) => {}
                _ => return Lowered::NoMatch,
            },
            _ => return Lowered::NoMatch,
        }
    }
    let mut ents: Vec<Node> = Vec::new();
    let mut roles: Vec<(Role, NodeId)> = Vec::new();
    let mut lacking: Vec<Role> = Vec::new();
    let mut push = |role: Role, node: Node, ents: &mut Vec<Node>| {
        ents.push(node);
        roles.push((role, NodeId(ents.len() as u8)));
    };
    for (role, what) in &r.fixed {
        let ent = match what {
            Fixed::Unknown => Ent::Unknown,
            Fixed::Speaker => Ent::Speaker,
            Fixed::Addressee => Ent::Addressee,
            Fixed::Asked => Ent::Asked,
        };
        push(*role, Node::En(ent), &mut ents);
    }
    for b in &r.binds {
        match tree.capture(0, &steps(&b.path)) {
            Capture::Missing if b.opt => {}
            Capture::Missing => lacking.push(b.role),
            Capture::Many(_) => return Lowered::NoMatch,
            Capture::One(n) => {
                let Some(p) = phrase(b, tree, words, n) else { return Lowered::NoMatch };
                let desc = Ent::Desc { concept: p.concept, count: None, qualities: Vec::new(), of: None, given: p.given };
                push(b.role, Node::En(desc), &mut ents);
            }
        }
    }
    if !lacking.is_empty() {
        return Lowered::Incomplete(lacking);
    }
    roles.sort_by_key(|(role, _)| *role);
    let attrs = Attrs { negative: r.negative, ..Attrs::NONE };
    let mut nodes = vec![Node::Ev { concept: r.event, roles, attrs }];
    nodes.extend(ents);
    let m = Message { act: r.act, speaker: Ent::Speaker, addressee: Ent::Addressee, certainty: Certainty::Sure, source: Source::None, nodes, names: Vec::new() };
    if m.validate().is_ok() {
        Lowered::Meaning(m.canonical())
    } else {
        Lowered::NoMatch
    }
}

/// With the native switch off: what the older `told_lack` made of a tree whose construction has a recipe.
pub(super) fn legacy_lack(tree: &Tree, words: &[Word]) -> Option<Message> {
    legacy::told_lack(tree, words)
}
