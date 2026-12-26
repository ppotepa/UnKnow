//! A clause inside the clause (docs/lingua.md 22.25): what is said, known, hoped or liked ("Tell her that I am here.", "I like talking to
//! you."), and what a thing is for ("Do you have time to talk?"). A clause with a subject is read by the rows of a line, so whatever a
//! line can say an inner clause can; one with none, and a question, is bound by its own verb (bind_inner.rs). Its message stands in the
//! role the valency of the verb gives it. The doer an infinitive or a gerund leaves unsaid is the one its clause is about ("teach me to
//! hunt"), else the subject.

use std::cell::{Cell, RefCell};

use super::loose;
use crate::english::frame::{joined_by, over};
use crate::english::frames::Comp;
use crate::english::graph::classes::{marked, Word};
use crate::english::graph::{child_search, generation, search};
use crate::english::peel::Kind;
use crate::english::read::{analyze, graph_first};
use crate::english::{speech, Arg, LanguageContext};
use crate::mcl::legend;
use crate::mcl::{graft, Act, Aspect, Certainty, Ent, IfKind, Message, Modality, Node, NodeId, Op, Role, Source, Tense};
use grammar::Tree;

/// The most clauses that stand in one another.
const DEPTH: usize = 3;
/// How many inner clauses are kept read: a line asks for the same one several times.
const KEPT: usize = 16;

/// What a reading of a line hangs on besides its words: the number of the grammar, how deep the clause stands, and the order of the
/// readers, and which of them come first. A clause read under another state is read again, so that no reading hangs on the lines before it.
type State = (u64, usize, bool, bool, bool, bool);
/// An inner clause, what it was read as, and what that leaves out.
type Known = (State, String, Vec<Message>, loose::Left);

thread_local! {
    static LEVEL: Cell<usize> = const { Cell::new(0) };
    static READ: RefCell<Vec<Known>> = const { RefCell::new(Vec::new()) };
}

/// How many inner clauses are being read, one in another.
pub(in crate::english) fn depth() -> usize {
    LEVEL.with(Cell::get)
}

/// The messages of the words read as a line of their own: by the rows, else by the readers of a whole line. None past the depth.
pub(super) fn alone(line: &str) -> Vec<Message> {
    kept(line, false)
}

/// The same, read as it is where nothing is joined to it: by the readers of a whole line in their order, else by the rows.
pub(super) fn in_full(line: &str) -> Vec<Message> {
    kept(line, true)
}

fn kept(line: &str, in_order: bool) -> Vec<Message> {
    let now = (generation(), LEVEL.with(Cell::get), graph_first(), super::native(), loose::loose(), in_order);
    let kept = READ.with(|r| r.borrow().iter().find(|(g, l, ..)| *g == now && l == line).map(|(_, _, m, left)| (m.clone(), left.clone())));
    if let Some((known, left)) = kept {
        loose::note(left);
        return known;
    }
    if LEVEL.with(Cell::get) >= DEPTH {
        return Vec::new();
    }
    LEVEL.with(|l| l.set(l.get() + 1));
    let cx = LanguageContext::everything();
    let rows = || child_search(line, &cx).readings.into_iter().map(|alt| alt.message).collect::<Vec<Message>>();
    // a part that is read as it stands leaves nothing out, whatever the rest of the line does
    let open = loose::loose();
    let strict = || -> Vec<Message> {
        let first: Vec<Message> = if in_order { whole(line, &cx, open).into_iter().collect() } else { rows() };
        match (first.is_empty(), in_order) {
            (false, _) => first,
            (true, true) => rows(),
            (true, false) => whole(line, &cx, open).into_iter().collect(),
        }
    };
    let (found, left) = loose::noted(|| search::diagnostic(|| {
        let found = loose::under(false, strict);
        if found.is_empty() && open { rows() } else { found }
    }));
    LEVEL.with(|l| l.set(l.get() - 1));
    READ.with(|r| {
        let mut r = r.borrow_mut();
        if r.len() >= KEPT {
            r.remove(0);
        }
        r.push((now, line.to_string(), found.clone(), left.clone()));
    });
    loose::note(left);
    found
}

/// The message of a line by the readers of a whole one, when every word of it is read as it is written. What it leaves to the hearer
/// ("if I asked") is unknown.
fn whole(line: &str, cx: &LanguageContext, open: bool) -> Option<Message> {
    let a = analyze(line, cx);
    // a part that leaves something out is one of a line read so
    let left = a.unsupported.and_then(|(from, to)| line.get(from..to)).map(|said| {
        let mut said = said.split_whitespace().map(str::to_string);
        let first = said.next().unwrap_or_default();
        (first.clone(), said.last().unwrap_or(first))
    });
    // a noun the reader passed over is no phrase beside the deed: such a part is not read
    let passed = open && a.unsupported.is_some() && a.unsupported == crate::english::graph::left_out(line, &a);
    let clean = a.unknown.is_empty() && a.class_only.is_empty() && (left.is_none() || open && !passed) && !a.marks.iter().any(|m| m.kind == Kind::Slip);
    let [reading] = a.readings.as_slice() else { return None };
    let (mut m, lost) = speech::heard(reading);
    // "her bowl" of someone the message has no node for loses whose it is
    let owned = matches!(reading.utt.content.as_ref().map(|c| &c.owner), Some(Arg::Third(_))) && !m.nodes.iter().any(|n| matches!(n, Node::En(Ent::Desc { of: Some(_), .. })));
    if owned || lost.0.iter().any(|l| *l != "pronoun") {
        return None;
    }
    for n in &mut m.nodes {
        if matches!(n, Node::Nx { .. }) {
            *n = Node::En(Ent::Unknown);
        }
    }
    (clean && m.validate().is_ok()).then(|| {
        loose::note(left);
        m.canonical()
    })
}

/// The words as a line, the first letter a capital.
fn line_of(words: &[Word]) -> String {
    capital_line(&spoken(words))
}

/// The words with a space between them, a name and "I" as they are written.
fn spoken(words: &[Word]) -> String {
    let said: Vec<&str> = words.iter().map(|w| if w.text == "i" { "I" } else if w.cls.iter().any(|c| matches!(c.class, "NAME" | "SITESTART" | "SITEMIDDLE" | "SITEHEAD")) { w.orig.as_str() } else { w.text.as_str() }).collect();
    said.join(" ")
}

fn capital_line(said: &str) -> String {
    let mut chars = said.chars();
    chars.next().map(|c| c.to_uppercase().chain(chars).chain(['.']).collect()).unwrap_or_default()
}

/// Two clauses joined by the word between them: "Would you help me if I asked?", "He is tall and wears a green coat.". The act is
/// that of the clause a condition is put on, or of the first; a second clause with no subject has that of the first.
pub(super) fn halves(op: Op, tree: &Tree, words: &[Word]) -> Option<Message> {
    let part = |label: &str| tree.nodes[0].kids.iter().copied().find(|&k| tree.nodes[k].label.as_deref() == Some(label));
    let of = |k: usize| words.get(tree.nodes[k].from..tree.nodes[k].to);
    let shared = part("S").and_then(of).unwrap_or(&[]);
    let read = |label: &str| -> Option<(Vec<Message>, bool)> {
        let k = part(label)?;
        let mut line = line_of(&[shared, of(k)?].concat());
        let asks = matches!(tree.nodes[k].sym.as_str(), "Asking");
        if asks {
            line.pop();
            line.push('?');
        }
        Some((alone(&line), of(k)?.iter().any(|w| marked(w, "MOD", "unreal"))))
    };
    // where the line pauses ("If you see the smith, tell him.") the clauses part
    let ends: Vec<usize> = ["a", "b"].iter().filter_map(|l| part(l)).map(|k| tree.nodes[k].to).collect();
    let pauses = || (1..words.len()).filter(|&i| words[i].span.0 > words[i - 1].span.1 + 1);
    if pauses().next().is_some() && !pauses().any(|i| ends.contains(&i)) {
        return None;
    }
    let ((main, would), (other, _)) = (read("a")?, read("b")?);
    // "Do you know if he is at home?", "Do you remember when you sold it?": where the deed lacks what it is about, the second clause says
    // that, and no condition and no time
    // "Tell the warden if you see her.": whom one has yet to meet is told then, and not whether one does
    let met = |m: &Message| matches!((op, m.nodes.first()), (Op::If(_), Some(Node::Ev { concept, roles, .. })) if legend::name_of(*concept) == "Tell"
        && roles.iter().any(|(r, id)| *r == Role::Recipient && !matches!(m.nodes[usize::from(id.0)], Node::En(Ent::Speaker | Ent::Unknown))));
    let open = |m: &Message| !met(m) && matches!(m.nodes.first(), Some(Node::Ev { roles, .. }) if roles.iter().any(|(r, id)| *r == Role::Topic && m.nodes[usize::from(id.0)] == Node::En(Ent::Unknown)));
    // "I am not sure if the farm has flour.": one is sure of something, and the second clause says of what
    let sure = |m: &Message| matches!(m.nodes.first(), Some(Node::Ev { roles, .. }) if roles.iter().any(|(r, id)| *r == Role::Quality
        && matches!(&m.nodes[usize::from(id.0)], Node::En(Ent::Desc { concept, .. }) if legend::name_of(*concept) == "Sure")));
    let told_by = matches!(op, Op::If(_)) || tree.nodes[0].kids.iter().any(|&k| tree.nodes[k].sym == "Once");
    if told_by && tree.nodes[part("a")?].from < tree.nodes[part("b")?].from && main.first().is_some_and(|m| open(m) || sure(m)) {
        return None;
    }
    if let Op::If(_) = op {
        let kind = if would { IfKind::Unlikely } else { IfKind::Open };
        let mut main = main.into_iter().next()?;
        // "I'd cut wood": what would be is to come
        if let (true, Act::Assert, Some(Node::Ev { attrs, .. })) = (would, main.act, main.nodes.first_mut()) {
            if attrs.modality == Modality::None {
                attrs.tense = Some((Tense::Future, None));
            }
        }
        let told = other.into_iter().find(|m| m.act == Act::Assert)?;
        // "If you had sold bread, I would buy it.": against what was, which the reader of conditions keeps
        if would && matches!(told.nodes.first(), Some(Node::Ev { attrs, .. }) if attrs.aspect == Some(Aspect::Done)) {
            return None;
        }
        return over(Op::If(kind), None, &[&told, &main], &main);
    }
    if op != Op::And {
        let (main, told) = (main.into_iter().next()?, other.into_iter().find(|m| matches!(m.act, Act::Assert | Act::Promise))?);
        return over(op, None, &[&main, &told], &main);
    }
    let first = main.into_iter().next()?;
    let second = other.into_iter().find(|m| m.act == first.act)?;
    joined_by(op, vec![first, second])
}

/// What the phrase says of the outer clause, for the one it may be about.
pub(super) struct Outer {
    /// The one who does what the inner clause leaves without a doer.
    pub doer: Option<NodeId>,
    /// The thing the inner clause may lack ("something to eat").
    pub thing: Option<NodeId>,
    /// What the preposition at its end is said of ("someone to talk to").
    pub gap: Option<NodeId>,
}

/// The inner clause of a `Told` phrase, its nodes put behind `ents`: which complement it is, and the node it is.
pub(super) fn read(tree: &Tree, root: usize, words: &[Word], outer: &Outer, ents: &mut Vec<Node>, names: &mut Vec<String>) -> Option<(Comp, NodeId)> {
    let node = &tree.nodes[root];
    let last = *node.kids.last()?;
    let inner = tree.nodes.get(last)?;
    let at = ents.len() + 1;
    let id = NodeId(u8::try_from(at).ok()?);
    if inner.sym == "Sub" {
        // "that" opens the clause, or is its subject ("I know that is good.")
        let m = alone(&line_of(words.get(inner.from..inner.to)?)).into_iter().find(|m| matches!(m.act, Act::Assert | Act::Promise | Act::Offer | Act::Refuse | Act::Report))?;
        ents.extend(placed(m, at, names)?);
        return Some((Comp::That, id));
    }
    if inner.sym == "Asked" {
        return Some((Comp::Wh, super::inner::question(tree, last, words, outer.doer, ents, names)?));
    }
    if let Some(done) = super::inner::deed(tree, root, words, outer, ents, names) {
        return Some(done);
    }
    // what a row of its own says ("to give me two loaves for three coins"): its words read as the command they are
    let verb = node.kids.iter().map(|&k| &tree.nodes[k]).find(|n| n.label.as_deref() == Some("v"))?;
    let comp = if verb.from > node.from { Comp::ToInf } else if node.sym == "Bare" { Comp::BareInf } else { return None };
    let m = alone(&line_of(words.get(verb.from..node.to)?)).into_iter().find(|m| matches!(m.act, Act::Request | Act::Order))?;
    ents.extend(governed(placed(m, at, names)?, at, outer.doer?)?);
    Some((comp, id))
}

/// The nodes of the message numbered from `at`, its names put behind those of the line.
fn placed(m: Message, at: usize, names: &mut Vec<String>) -> Option<Vec<Node>> {
    let nodes = graft::rebase(&m, u8::try_from(at).ok()?, u8::try_from(names.len()).ok()?);
    names.extend(m.names);
    Some(nodes)
}

/// The nodes of a command as what `doer` does: the one it is said to gives place to the doer in every deed of it. Nodes nothing points
/// to any more are taken out.
fn governed(mut nodes: Vec<Node>, at: usize, doer: NodeId) -> Option<Vec<Node>> {
    let deeds: Vec<usize> = match nodes.first()? {
        Node::Op { args, .. } => args.iter().filter_map(|a| usize::from(a.0).checked_sub(at)).collect(),
        _ => vec![0],
    };
    for k in deeds {
        let Node::Ev { concept, roles, attrs } = nodes.get_mut(k)? else { return None };
        let doing = if legend::name_of(*concept) == "Be" { Role::Theme } else { Role::Agent };
        roles.iter_mut().find(|(r, _)| *r == doing)?.1 = doer;
        attrs.tense = None;
    }
    Some(reached(nodes, at))
}

pub(super) fn children(n: &mut Node) -> Vec<&mut NodeId> {
    match n {
        Node::Ev { roles, .. } => roles.iter_mut().map(|(_, id)| id).collect(),
        Node::Op { args, .. } => args.iter_mut().collect(),
        Node::En(Ent::Desc { of: Some(of), .. }) => vec![of],
        _ => Vec::new(),
    }
}

/// The nodes the first one reaches, numbered again from `at`; a node before `at` keeps its number.
pub(super) fn reached(mut nodes: Vec<Node>, at: usize) -> Vec<Node> {
    let (mut keep, mut open) = (vec![false; nodes.len()], vec![0usize]);
    while let Some(k) = open.pop() {
        if k < nodes.len() && !std::mem::replace(&mut keep[k], true) {
            open.extend(children(&mut nodes[k]).into_iter().filter_map(|id| usize::from(id.0).checked_sub(at)));
        }
    }
    let place: Vec<usize> = keep.iter().scan(at, |next, k| Some(std::mem::replace(next, *next + usize::from(*k)))).collect();
    for n in &mut nodes {
        for id in children(n) {
            if let Some(k) = usize::from(id.0).checked_sub(at).and_then(|k| place.get(k)) {
                *id = NodeId(u8::try_from(*k).unwrap_or(u8::MAX));
            }
        }
    }
    nodes.into_iter().zip(keep).filter_map(|(n, k)| k.then_some(n)).collect()
}

/// The purpose over the message: "time to talk" is time so that one talks.
pub(super) fn purposed(m: &Message, purpose: NodeId) -> Message {
    let nodes = std::iter::once(Node::Op { op: Op::SoThat, args: vec![NodeId(1), NodeId(purpose.0 + 1)] }).chain(graft::rebase(m, 1, 0)).collect();
    Message { nodes, ..m.clone() }
}

/// "What trade do you know?": what the one is that the clause is about.
pub(super) fn which(m: &Message, one: NodeId) -> Option<Message> {
    let mut nodes = vec![Node::Op { op: Op::Rel, args: Vec::new() }];
    nodes.extend(graft::rebase(m, 1, 0));
    if let Some(Node::Ev { concept, attrs, .. }) = nodes.get_mut(1) {
        // a state is said as one, as in a clause that stands alone
        attrs.aspect = attrs.aspect.or(crate::mcl::implied::is_state(*concept).then_some(Aspect::State));
    }
    let asked = NodeId(u8::try_from(nodes.len()).ok()?);
    nodes.extend([Node::En(Ent::Asked), super::open::be_so(legend::concept("Be")?, NodeId(one.0 + 1), asked)]);
    nodes[0] = Node::Op { op: Op::Rel, args: vec![NodeId(asked.0 + 1), NodeId(1)] };
    Some(Message { nodes, ..m.clone() })
}

/// The act of the clause within the line, where it is more than a statement ("I think I'll go." promises).
pub(super) fn act_within(tree: &Tree, words: &[Word]) -> Option<Act> {
    let sub = tree.nodes.iter().find(|n| n.sym == "Sub")?;
    alone(&line_of(words.get(sub.from..sub.to)?)).first().map(|m| m.act).filter(|act| matches!(act, Act::Promise | Act::Offer | Act::Refuse))
}

/// A message whose event is one of saying, knowing, believing or wanting a proposition, under the operator the legend has for it. One
/// told in the past ("I knew that"), under a modal or with more roles stays the event.
pub(super) fn attitude(m: Message, within: Option<Act>) -> Message {
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return m };
    let at = |role: Role| roles.iter().find(|(r, _)| *r == role).map(|(_, id)| *id);
    let (Some(who), Some(what)) = (at(Role::Agent), at(Role::Topic)) else { return m };
    let node = |id: NodeId| m.nodes.get(usize::from(id.0));
    if !matches!(node(what), Some(Node::Ev { .. } | Node::Op { .. })) {
        return m;
    }
    let name = legend::name_of(*concept);
    // "He told me the inn is closed.": what the speaker was told is what another one says; an order ("He told me to wait.") is not
    let clause = !matches!(node(what), Some(Node::Ev { attrs, roles, .. }) if attrs.tense.is_none() && roles.iter().any(|(_, id)| *id == who || Some(*id) == at(Role::Recipient)));
    let told = name == "Tell" && m.act == Act::Assert && clause && at(Role::Recipient).and_then(node) == Some(&Node::En(Ent::Speaker));
    // to tell someone that something is so is to say it to them
    if name == "Tell" && !told {
        let mut out = m.clone();
        if let (Some(Node::Ev { concept, .. }), Some(say)) = (out.nodes.first_mut(), legend::concept("Say")) {
            *concept = say;
        }
        return out;
    }
    let past = matches!(attrs.tense, Some((Tense::Past, _)));
    let own = m.act == Act::Assert && node(who) == Some(&Node::En(Ent::Speaker));
    let deed = matches!(node(what), Some(Node::Ev { roles, .. }) if roles.contains(&(Role::Agent, who)));
    let bare = |act: Act, certainty: Certainty| {
        let mut out = Message { act, certainty, ..m.clone() };
        out.nodes[0] = out.nodes[usize::from(what.0)].clone();
        if let (Act::Refuse | Act::Promise, Node::Ev { attrs, .. }) = (act, &mut out.nodes[0]) {
            attrs.tense = Some((Tense::Future, None));
        }
        out.canonical()
    };
    // what the speaker heard or thinks is told with that certainty and nobody to hold it
    match name {
        "Hear" if own && !attrs.negative => return bare(within.unwrap_or(Act::Assert), Certainty::Heard),
        "Believe" if own && !past && !attrs.negative && attrs.modality == Modality::None => return bare(within.unwrap_or(Act::Assert), Certainty::Think),
        // "I promise to bring it.": to say so is to promise it
        "Promise" if own && !past && !attrs.negative && attrs.modality == Modality::None && deed => return bare(Act::Promise, Certainty::Sure),
        // "I don't want to sell it.": the speaker's own deed is refused
        "Want" if own && !past && attrs.negative && deed => {
            return bare(Act::Refuse, Certainty::Sure);
        }
        _ => {}
    }
    let talker = matches!(node(who), Some(Node::En(Ent::Speaker | Ent::Addressee)));
    let op = match name {
        "Know" if !past => Op::Knows,
        "Believe" if !past => Op::Believes,
        "Want" if !past => Op::Wants,
        "Say" if m.act == Act::Assert && clause => Op::Says,
        "Tell" if told => Op::Says,
        _ => return m,
    };
    if roles.len() != if told { 3 } else { 2 } || attrs.modality != Modality::None {
        return m;
    }
    let mut out = m.clone();
    if op == Op::Wants {
        let wanted = match &out.nodes[usize::from(what.0)] {
            Node::Op { args, .. } => args.clone(),
            _ => vec![what],
        };
        for k in wanted {
            if let Some(Node::Ev { attrs, .. }) = out.nodes.get_mut(usize::from(k.0)) {
                attrs.tense = Some((Tense::Future, None));
            }
        }
    }
    // the word of another one is news; what the talkers said themselves, or nobody said, is not
    if op == Op::Says && !talker && !attrs.negative {
        out.act = Act::Report;
        out.certainty = Certainty::Heard;
        out.source = Source::Told(Ent::Unknown);
    }
    out.nodes[0] = Node::Op { op, args: vec![who, what] };
    if attrs.negative {
        out.nodes = std::iter::once(Node::Op { op: Op::Not, args: vec![NodeId(1)] }).chain(graft::rebase(&out, 1, 0)).collect();
    }
    out
}
