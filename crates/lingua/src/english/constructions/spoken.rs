//! Speaking from the rows of the grammar (docs/lingua.md 22.22, R3): a construction whose recipe says
//! `direction both` or `direction output` is said as well as read. Given a message, the row whose recipe names its act,
//! event, tense, aspect, modality and roles is found, its `seq` is filled with the words of the roles (the wording of
//! `simple`: noun groups, pronouns, the verb group of `verbgroup`), and the text is offered to the composer as a piece
//! before the table [`super::CONSTRUCTIONS`] is asked.
//!
//! The index is read from the loaded grammar at each call (only the rows that say `direction both|output` are
//! compiled), so it can never be stale after `graph::load`; with no such row the call costs one scan of the rows' lines.
//! A row is used only when everything in it can be filled: a literal word, a bound role, an auxiliary or the verb, a
//! single-step `require` or a preposition given by a `require ...p`. Anything else (an unbound mandatory item, a role
//! of the message the row does not bind, a `require` that nothing consumed) gives no piece, and the older construction
//! says the message. The switch is `realize::set_from_grammar` and it is off by default.

use super::simple::{Got, B};
use super::{shape, Kind, Piece, Who};
use crate::english::compose::Style;
use crate::english::graph::{self, bind::{self, Fix, Spoken, TenseSpec}};
use crate::english::noungroup::noun_words;
use crate::english::plan::{Arg, Case, ClauseType, NounHead, Number, Person};
use crate::english::verbgroup::verb_words;
use crate::english::Register;
use crate::mcl::{legend, select, Act, Certainty, Ent, Message, Node, NodeId, Op, Role, Source};
use grammar::Construction;

/// One element of a `seq`: a literal word or a symbol, with its label and its mark (`?` or `*`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Item {
    lit: Option<String>,
    sym: String,
    arg: Option<String>,
    label: Option<String>,
    opt: bool,
    star: bool,
}

impl Item {
    /// The name a path step names this item by: its label, else its symbol.
    fn key(&self) -> &str {
        self.label.as_deref().unwrap_or(&self.sym)
    }
}

/// The symbols that stand for an auxiliary or the copula.
const AUX: [&str; 7] = ["COP", "DO", "MOD", "HAVE", "Aux", "Be", "Can"];

/// The elements of a `seq`, or none when it does not read.
fn items(seq: &str) -> Option<Vec<Item>> {
    let mut out = Vec::new();
    let mut at = seq.chars().peekable();
    loop {
        while at.next_if(|c| c.is_whitespace()).is_some() {}
        let Some(&c) = at.peek() else { break };
        let mut item = Item::default();
        if c == '"' {
            at.next();
            let mut word = String::new();
            loop {
                match at.next()? {
                    '"' => break,
                    ch => word.push(ch),
                }
            }
            item.lit = Some(word);
        } else {
            while let Some(ch) = at.next_if(|c| !c.is_whitespace() && !matches!(c, ':' | '?' | '*' | '(')) {
                item.sym.push(ch);
            }
            if item.sym.is_empty() {
                return None;
            }
            if at.next_if_eq(&'(').is_some() {
                let mut arg = String::new();
                loop {
                    match at.next()? {
                        ')' => break,
                        ch => arg.push(ch),
                    }
                }
                item.arg = Some(arg);
            }
        }
        if at.next_if_eq(&':').is_some() {
            let mut label = String::new();
            while let Some(ch) = at.next_if(|c| !c.is_whitespace() && !matches!(c, '?' | '*')) {
                label.push(ch);
            }
            item.label = Some(label);
        }
        item.opt = at.next_if_eq(&'?').is_some();
        item.star = at.next_if_eq(&'*').is_some();
        out.push(item);
    }
    Some(out)
}

/// A row of the grammar that can be said.
struct Row {
    id: String,
    items: Vec<Item>,
    spec: Spoken,
    /// The examples of the construction: where a closed word list says which of its words the row means.
    examples: Vec<String>,
}

thread_local! {
    /// A construction the check of speaking treats as if its recipe said `direction both` (see [`say_forced`]).
    static FORCED: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}

/// Whether the construction's recipe lines say `direction both` or `direction output`, or the check forces it.
fn says(c: &Construction) -> bool {
    forced(c) || c.semantics.iter().any(|line| {
        let mut words = line.split_whitespace();
        words.next() == Some("direction") && matches!(words.next(), Some("both" | "output"))
    })
}

/// Whether the check of speaking forces this construction to say `direction both`.
fn forced(c: &Construction) -> bool {
    FORCED.with(|f| f.borrow().as_deref() == Some(c.name.as_str()))
}

fn row_of(c: &Construction) -> Option<Row> {
    let recipe = if forced(c) {
        // the recipe as if its lines said `direction both` (a line already there is replaced)
        let mut t = c.clone();
        let lines: Vec<(String, usize)> = t.semantics.iter().cloned().zip(t.semantics_lines.iter().copied().chain(std::iter::repeat(0))).filter(|(l, _)| l.split_whitespace().next() != Some("direction")).collect();
        (t.semantics, t.semantics_lines) = lines.into_iter().unzip();
        t.semantics.push("direction both".to_string());
        t.semantics_lines.push(0);
        bind::compile(&t).ok()??
    } else {
        bind::compile(c).ok()??
    };
    Some(Row { id: c.name.clone(), items: items(&c.seq)?, spec: bind::spoken(&recipe)?, examples: c.examples.clone() })
}

/// The rows of the loaded grammar that can be said, in the order of the text.
fn rows() -> Vec<Row> {
    graph::with_grammar(|g| g.constructions().iter().filter(|c| says(c)).filter_map(row_of).collect()).unwrap_or_default()
}

/// What the rows said of a message when one construction was forced to say `direction both`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Spoke {
    /// The text and the construction that gave it.
    Text(String, String),
    /// A row met the message and could not be filled: the construction and the item.
    Unfilled(String, String),
    /// No row met the message (or the forced row has no recipe that can be said): the reason.
    NoRow(String),
}

const CHART: &str = include_str!(concat!(env!("OUT_DIR"), "/en/grammar.txt"));
const QUESTIONS: &str = include_str!(concat!(env!("OUT_DIR"), "/en/questions.txt"));
const TURNS: &str = include_str!(concat!(env!("OUT_DIR"), "/en/turns.txt"));
const TURNS_MEANING: &str = include_str!(concat!(env!("OUT_DIR"), "/en/turns-meaning.txt"));

/// The grammar texts that hold constructions with recipes, as the chart reads them: the chart, the family questions, and the
/// dialogue grammar with its recipe blocks (`turns-meaning.txt`) joined to its constructions. For the check of speaking.
pub fn grammar_sources() -> Vec<(&'static str, String)> {
    let mut recipes: Vec<(&str, Vec<&str>)> = Vec::new();
    for line in TURNS_MEANING.lines() {
        match line.strip_prefix("recipe ") {
            Some(name) => recipes.push((name.trim(), Vec::new())),
            None => {
                if let Some((_, lines)) = recipes.last_mut() {
                    lines.push(line);
                }
            }
        }
    }
    let mut turns = String::new();
    let mut open: Option<&str> = None;
    let close = |turns: &mut String, name: Option<&str>| {
        if let Some((_, lines)) = name.and_then(|n| recipes.iter().find(|(r, _)| *r == n)) {
            for l in lines {
                turns.push_str(l);
                turns.push('\n');
            }
        }
    };
    for line in TURNS.lines() {
        if !line.starts_with(' ') {
            close(&mut turns, open.take());
            open = line.strip_prefix("construction ").map(str::trim);
        }
        turns.push_str(line);
        turns.push('\n');
    }
    close(&mut turns, open);
    vec![("grammar.txt", CHART.to_string()), ("questions.txt", QUESTIONS.to_string()), ("turns.txt", turns)]
}

/// Runs `f` with the grammar text as the one this thread reads with, and gives the thread its own grammar back after.
pub fn with_text<R>(text: &str, f: impl FnOnce() -> R) -> Result<R, String> {
    graph::install(Some(graph::prepare(text)?));
    let got = f();
    graph::install(None);
    Ok(got)
}

/// The constructions with a recipe that have examples and are not made from a template: name and examples, in the order
/// of the text.
pub fn recipe_examples() -> Vec<(String, Vec<String>)> {
    graph::with_grammar(|g| {
        g.constructions()
            .iter()
            .filter(|c| c.template.is_none() && !c.examples.is_empty() && c.semantics.iter().any(|l| l.starts_with("meaning")))
            .map(|c| (c.name.clone(), c.examples.clone()))
            .collect()
    })
    .unwrap_or_default()
}

/// Says the message from the rows that say `direction both|output` and from the construction `forced`, as if its recipe
/// said `direction both`; the first row of the text that fits and can be filled wins, as in [`construct`].
pub fn say_forced(m: &Message, who: &Who, forced: &str) -> Spoke {
    FORCED.with(|f| *f.borrow_mut() = Some(forced.to_string()));
    let all = rows();
    FORCED.with(|f| *f.borrow_mut() = None);
    if !all.iter().any(|r| r.id == forced) {
        return Spoke::NoRow("the recipe cannot be said".to_string());
    }
    let b = B { m, who };
    let mut unfilled: Option<(String, String)> = None;
    for row in &all {
        let Some(hit) = meets(&row.spec, m) else { continue };
        match fill(row, &b, &hit) {
            Ok(t) => return Spoke::Text(t, row.id.clone()),
            Err(why) if unfilled.is_none() || row.id == forced => unfilled = Some((row.id.clone(), why)),
            Err(_) => {}
        }
    }
    match unfilled {
        Some((row, why)) => Spoke::Unfilled(row, why),
        None => Spoke::NoRow("no row meets the message".to_string()),
    }
}

/// The ids of the rows that can be said.
pub fn spoken_rows() -> Vec<String> {
    rows().into_iter().map(|r| r.id).collect()
}

/// The constructions of [`super::CONSTRUCTIONS`] whose act has no row that can be said: the table is still the only
/// speaker of these.
pub fn without_row() -> Vec<super::Construction> {
    let acts: Vec<Act> = rows().iter().map(|r| r.spec.act).collect();
    super::CONSTRUCTIONS.iter().filter(|c| !acts.contains(&c.act)).copied().collect()
}

/// Where a message meets a row: the event and the roles it holds.
struct Hit {
    ev: NodeId,
    roles: Vec<(Role, NodeId)>,
}

fn is_unsaid(n: &Node) -> bool {
    matches!(n, Node::En(Ent::Unknown | Ent::Asked) | Node::Ev { .. } | Node::Op { .. } | Node::Nx { .. })
}

/// Whether the message is exactly what the recipe means, and the roles it holds if so.
fn meets(spec: &Spoken, m: &Message) -> Option<Hit> {
    // the certainty a reading of the row gives: a question is asked in doubt, anything else is sure
    let certainty = if matches!(spec.act, Act::AskIf | Act::AskWh) { Certainty::DontKnow } else { Certainty::Sure };
    if m.act != spec.act || m.certainty != certainty || m.source != Source::None {
        return None;
    }
    let (ev, wrapper) = select::root_event(m)?;
    let wrapped = match wrapper {
        None => false,
        Some(Op::Not) => true,
        Some(_) => return None,
    };
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.get(usize::from(ev.0)) else { return None };
    if *concept != spec.event || (attrs.negative || wrapped) != spec.negative {
        return None;
    }
    let tense_ok = match (spec.tense, attrs.tense) {
        (Some(TenseSpec::Is(t)), Some((u, _))) => t == u,
        (Some(TenseSpec::Aux), Some(_)) | (None, None) => true,
        _ => false,
    };
    if !tense_ok || spec.aspect != attrs.aspect || spec.modality != attrs.modality {
        return None;
    }
    for (role, id) in roles {
        let node = m.nodes.get(usize::from(id.0))?;
        if let Some((_, fix)) = spec.fixed.iter().find(|(r, _)| r == role) {
            let same = matches!(
                (fix, node),
                (Fix::Unknown, Node::En(Ent::Unknown))
                    | (Fix::Asked, Node::En(Ent::Asked))
                    | (Fix::Speaker, Node::En(Ent::Speaker))
                    | (Fix::Addressee, Node::En(Ent::Addressee))
                    | (Fix::Desc(_), Node::En(Ent::Desc { .. }))
            );
            let concept_ok = match (fix, node) {
                (Fix::Desc(want), Node::En(Ent::Desc { concept, .. })) => want == concept,
                _ => true,
            };
            if !same || !concept_ok {
                return None;
            }
        } else if !spec.binds.iter().any(|(r, _, _)| r == role) || is_unsaid(node) {
            return None;
        }
    }
    let held = |r: &Role| roles.iter().any(|(k, _)| k == r);
    if spec.binds.iter().any(|(r, _, opt)| !opt && !held(r)) || spec.fixed.iter().any(|(r, _)| !held(r)) {
        return None;
    }
    Some(Hit { ev, roles: roles.clone() })
}

/// The words of a role's filler and the person and number a verb agrees with.
fn said(b: &B, id: NodeId, case: Case, bare: bool, counted: bool) -> Option<(Vec<String>, Person, Number)> {
    let Got::Arg(arg) = b.got(id, case, 0).ok()? else { return None };
    match arg {
        Arg::Noun(mut g) => {
            // a bare noun item (`N`) follows a determiner the row already says: no article of its own
            // a count the message holds is said as a number, also one ("one loaf")
            if let (Some(Node::En(Ent::Desc { count: Some(n), .. })), None) = (b.m.nodes.get(usize::from(id.0)).filter(|_| counted), g.quantity) {
                g.quantity = Some(u32::from(*n));
                g.det = crate::english::plan::Det::None;
            }
            if bare {
                g.det = crate::english::plan::Det::None;
            }
            let (person, number) = match (&g.head, &g.and) {
                (_, Some(_)) => (Person::Third, Number::Plural),
                (NounHead::Pronoun(p), None) => (p.person.clone(), p.number.clone()),
                _ => (Person::Third, g.number.clone()),
            };
            Some((noun_words(&g), person, number))
        }
        Arg::Adj(a) => Some((vec![a.to_string()], Person::Third, Number::Singular)),
        _ => None,
    }
}

/// The text of the row for the message, or the item that could not be filled.
fn fill(row: &Row, b: &B, hit: &Hit) -> Result<String, String> {
    let (spec, items) = (&row.spec, &row.items);
    let Some(Node::Ev { attrs, .. }) = b.m.nodes.get(usize::from(hit.ev.0)) else { return Err("the message has no event".into()) };
    // `Can` is an auxiliary only where the recipe has a modality and a verb item; else it is a list of words (`Could you open up?`)
    let verb_at = items.iter().position(|i| i.lit.is_none() && i.sym == "V");
    let aux_at = items.iter().position(|i| i.lit.is_none() && AUX.contains(&i.sym.as_str()) && !(i.sym == "Can" && (spec.modality == crate::mcl::Modality::None || verb_at.is_none())));
    let subject_role = spec
        .binds
        .iter()
        .find(|(_, p, _)| p.first().is_some_and(|s| s == "S"))
        .or_else(|| spec.binds.iter().find(|(r, _, _)| *r == Role::Agent))
        .or_else(|| spec.binds.first())
        .map(|(r, _, _)| *r);
    let node_of = |r: Role| hit.roles.iter().find(|(k, _)| *k == r).map(|(_, id)| *id);
    let subject = subject_role.and_then(|r| node_of(r)).and_then(|id| said(b, id, Case::Subject, false, false));
    let (person, number) = subject.as_ref().map_or((Person::Third, Number::Singular), |(_, p, n)| (p.clone(), n.clone()));
    // a literal copula or `do` of the row cannot agree with every subject: it is said only when the subject takes that form
    let third = person == Person::Third && number == Number::Singular;
    let agrees = |w: &str| match w {
        "is" | "does" => third,
        "am" => person == Person::First && number == Number::Singular,
        "are" => !third && !(person == Person::First && number == Number::Singular),
        _ => true,
    };
    if subject.is_some() {
        if let Some(word) = items.iter().filter_map(|i| i.lit.as_deref()).find(|w| !agrees(w)) {
            return Err(format!("the literal \"{word}\" does not agree with the subject"));
        }
    }
    let subject_at = subject_role.and_then(|r| spec.binds.iter().find(|(k, _, _)| *k == r)).and_then(|(_, p, _)| {
        items.iter().position(|i| p.first().is_some_and(|s| s == i.key()))
    });
    let question = matches!((aux_at, subject_at), (Some(a), Some(s)) if a < s);
    let kind = if question { ClauseType::YesNo } else { ClauseType::Statement };
    // The verb: the event's own when the row has a verb item; the copula when only an auxiliary carries it.
    let be_like = matches!(legend::name_of(spec.event), "Be" | "Cost");
    let (lemma, group_attrs) = match verb_at {
        Some(_) if !be_like => (super::simple::verb_lemma(spec.event).ok_or("the verb has no lemma")?, *attrs),
        _ => ("be", crate::mcl::Attrs { aspect: None, modality: crate::mcl::Modality::None, ..*attrs }),
    };
    let only_aux = verb_at.is_none() && aux_at.is_some();
    if only_aux && !be_like && (attrs.modality != crate::mcl::Modality::None || spec.aspect.is_some_and(|a| a != crate::mcl::Aspect::State && a != crate::mcl::Aspect::Ongoing)) {
        return Err("an auxiliary alone cannot carry this modality or aspect".into());
    }
    let group = b.verb_group(lemma, &group_attrs, spec.negative, &shape(spec.act, "", "", Kind::Statement), false).map_err(|_| "the verb group cannot be built")?;
    let said_verb = if aux_at.is_some() || verb_at.is_some() { Some(verb_words(&group, person.clone(), number.clone(), &kind).map_err(|_| "the verb words cannot be built")?) } else { None };
    // The words of the auxiliary and of the verb.
    // `HAVE` with no verb item is the word itself (`Have you got bread?`), agreeing with the subject
    // `Be` with a progressive and no verb item is the copula before the row's own `going` (`Where are you going next?`)
    let be_word = aux_at
        .filter(|&a| items[a].sym == "Be" && verb_at.is_none() && !be_like && spec.aspect == Some(crate::mcl::Aspect::Ongoing))
        .map(|_| match (attrs.tense, person == Person::First && number == Number::Singular) {
            (Some((crate::mcl::Tense::Past, _)), _) if third || (person == Person::First && number == Number::Singular) => "was",
            (Some((crate::mcl::Tense::Past, _)), _) => "were",
            (_, true) => "am",
            _ if third => "is",
            _ => "are",
        });
    let have_word = be_word.or(aux_at
        .filter(|&a| items[a].sym == "HAVE" && verb_at.is_none() && legend::name_of(spec.event) == "Have")
        .and_then(|_| match attrs.tense {
            Some((crate::mcl::Tense::Now, _)) | None => Some(if person == Person::Third && number == Number::Singular { "has" } else { "have" }),
            Some((crate::mcl::Tense::Past, _)) => Some("had"),
            _ => None,
        }));
    let (aux_words, verb_part): (Vec<String>, Vec<String>) = match (&said_verb, aux_at, verb_at) {
        _ if have_word.is_some() => (vec![have_word.unwrap_or_default().to_string()], Vec::new()),
        (None, ..) => (Vec::new(), Vec::new()),
        (Some(v), Some(_), Some(_)) => {
            let at = if question { v.subject_after } else { v.words.len().checked_sub(1).ok_or("the verb group is empty")? };
            if at == 0 || at >= v.words.len() {
                return Err("the verb group has no auxiliary to split off".into());
            }
            (v.words[..at].to_vec(), v.words[at..].to_vec())
        }
        (Some(v), Some(_), None) => {
            if question && v.subject_after != v.words.len() {
                return Err("the verb group has a word after the subject".into());
            }
            (v.words.clone(), Vec::new())
        }
        (Some(v), None, _) => (Vec::new(), v.words.clone()),
    };
    let mut out: Vec<String> = Vec::new();
    let mut used_roles: Vec<Role> = Vec::new();
    let mut used_requires = vec![false; spec.requires.len()];
    let mut end = '.';
    for (i, item) in items.iter().enumerate() {
        if let Some(word) = &item.lit {
            // a labelled literal that a bind names (`"tomorrow":time`) says that role when the message's filler is that word
            if let Some((role, ..)) = spec.binds.iter().find(|(_, p, _)| p.first().is_some_and(|s| Some(s.as_str()) == item.label.as_deref())) {
                if let Some(id) = node_of(*role) {
                    let same = match (role, b.time(id)) {
                        (Role::Time, Ok(Some(Arg::Adj(w)))) => w == word.as_str(),
                        _ => false,
                    };
                    if !same {
                        return Err(format!("the literal \"{word}\" is not the {role:?} of the message"));
                    }
                    used_roles.push(*role);
                }
            }
            if !item.opt || in_example(&row.examples[..row.examples.len().min(1)], std::slice::from_ref(word)) {
                out.push(word.clone());
            }
            continue;
        }
        match item.sym.as_str() {
            "END" => {
                match item.arg.as_deref() {
                    Some("q") => end = '?',
                    Some("bang") => end = '!',
                    _ => {}
                }
                continue;
            }
            "NOT" => continue,
            _ => {}
        }
        if Some(i) == aux_at || Some(i) == verb_at {
            let words = if Some(i) == aux_at { &aux_words } else { &verb_part };
            out.extend(words.iter().cloned());
            // the verb's own `require` (L = "have") and the auxiliary's (x = "do"|...) are met by the group
            for (q, (path, _)) in spec.requires.iter().enumerate() {
                if path.len() == 1 && path[0] == item.key() {
                    used_requires[q] = true;
                }
            }
            continue;
        }
        let key = item.key();
        let here: Vec<&(Role, Vec<String>, bool)> = spec.binds.iter().filter(|(_, p, _)| p.first().is_some_and(|s| s == key)).collect();
        match here.as_slice() {
            [] => {
                if let Some(q) = spec.requires.iter().position(|(p, _)| p.len() == 1 && p[0] == key) {
                    used_requires[q] = true;
                    let word = spec.requires[q].1.first().ok_or("a require holds no word")?;
                    if !item.opt || in_example(&row.examples[..row.examples.len().min(1)], std::slice::from_ref(word)) {
                        out.push(word.clone());
                    }
                } else if let Some(words) = listed_words(row, item) {
                    out.extend(words);
                } else if !(item.opt || item.star) {
                    return Err(format!("item {key} is bound to no role and no require"));
                }
            }
            [(role, path, _)] => {
                let Some(id) = node_of(*role) else { continue };
                let case = if Some(*role) == subject_role { Case::Subject } else { Case::Object };
                let (words, ..) = said(b, id, case, item.sym == "N", graph::with_grammar(|g| g.rule_uses_class(&item.sym, "NUM")).unwrap_or(false)).ok_or_else(|| format!("item {key}: the filler of {role:?} cannot be said"))?;
                if path.len() > 2 || (path.len() == 2 && path[1] != "h") {
                    // a phrase: the preposition is the one the row requires at the same place
                    let mut prep = path[..path.len() - 1].to_vec();
                    prep.push("p".to_string());
                    let q = spec.requires.iter().position(|(p, _)| *p == prep).ok_or_else(|| format!("item {key}: no preposition is required for the phrase"))?;
                    used_requires[q] = true;
                    out.push(spec.requires[q].1.first().ok_or("a require holds no word")?.clone());
                }
                out.extend(words);
                used_roles.push(*role);
            }
            _ => return Err(format!("item {key} is bound to more than one role")),
        }
    }
    // every role the message holds was said, every `require` was met or is optional by being a preposition not needed
    let held_bound: Vec<Role> = hit.roles.iter().map(|(r, _)| *r).filter(|r| spec.binds.iter().any(|(k, _, _)| k == r)).collect();
    if let Some(r) = held_bound.iter().find(|r| !used_roles.contains(r)) {
        return Err(format!("the role {r:?} of the message is in no item of the row"));
    }
    if !prepositions_only(spec, &used_requires, hit) {
        return Err("a require was not consumed".into());
    }
    let mark = match (end, spec.act) {
        ('.', Act::AskIf | Act::AskWh) => '?',
        (e, _) => e,
    };
    let mut text = out.iter().map(|w| if w == "i" { "I" } else { w.as_str() }).collect::<Vec<_>>().join(" ");
    let mut chars = text.chars();
    text = chars.next().map(|f| f.to_uppercase().chain(chars).collect()).unwrap_or_default();
    Ok(format!("{text}{mark}"))
}

/// The words of an example, lower case, without the marks around them.
fn example_words(example: &str) -> Vec<String> {
    example.split_whitespace().map(|w| w.trim_matches(|c: char| matches!(c, '.' | ',' | '?' | '!' | ';')).to_lowercase()).collect()
}

/// Whether the words stand together in one of the examples.
fn in_example<S: AsRef<str>>(examples: &[String], words: &[S]) -> bool {
    examples.iter().any(|e| example_words(e).windows(words.len()).any(|w| w.iter().zip(words).all(|(a, b)| a == b.as_ref())))
}

/// An item that no role and no `require` fills, when it is a closed word list (a rule of literals only): the alternative
/// the row's examples use. A mandatory item with no such alternative is said as the first one; an optional item is said
/// only when the first example has it.
fn listed_words(row: &Row, item: &Item) -> Option<Vec<String>> {
    if item.lit.is_some() {
        return None;
    }
    let alts: Option<Option<Vec<Vec<String>>>> = graph::with_grammar(|g| {
        g.literal_alternatives(&item.sym).map(|a| a.into_iter().map(|w| w.into_iter().map(str::to_string).collect()).collect())
    });
    // a class named for its one word (`PLEASE`), when the row's own example uses it
    let Some(alts) = alts.flatten() else {
        let word = item.sym.to_lowercase();
        return (item.sym.chars().all(|c| c.is_ascii_uppercase()) && in_example(&row.examples[..row.examples.len().min(1)], std::slice::from_ref(&word))).then(|| vec![word]);
    };
    let optional = item.opt || item.star;
    let scope = if optional { &row.examples[..row.examples.len().min(1)] } else { &row.examples[..] };
    let used = scope.iter().find_map(|e| {
        let words = example_words(e);
        alts.iter().filter(|a| words.windows(a.len()).any(|w| w == a.as_slice())).max_by_key(|a| a.len())
    });
    match used {
        Some(a) => Some(a.clone()),
        None if optional => None,
        None => alts.into_iter().next(),
    }
}

/// Whether every `require` nothing consumed is the preposition of a phrase whose role the message does not hold.
fn prepositions_only(spec: &Spoken, used: &[bool], hit: &Hit) -> bool {
    let held = |r: &Role| hit.roles.iter().any(|(k, _)| k == r);
    spec.requires.iter().zip(used).filter(|(_, u)| !**u).all(|((path, _), _)| {
        let phrase = &path[..path.len().saturating_sub(1)];
        path.last().is_some_and(|l| l == "p")
            && spec.binds.iter().filter(|(_, p, _)| p.len() > 1 && p[..p.len() - 1] == *phrase).all(|(r, _, _)| !held(r))
    })
}

/// The pieces of the message said from a row of the grammar, when one fits; the first row of the text wins.
pub(super) fn construct(m: &Message, who: &Who, _style: Style, reg: Register) -> Option<Vec<Piece>> {
    if reg != Register::Plain {
        return None;
    }
    let b = B { m, who };
    rows().iter().find_map(|row| {
        let hit = meets(&row.spec, m)?;
        fill(row, &b, &hit).ok().map(|t| vec![Piece::Text(t)])
    })
}

#[cfg(test)]
#[path = "spoken_tests.rs"]
mod tests;
