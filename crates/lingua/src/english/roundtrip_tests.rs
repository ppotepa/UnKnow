//! The reader's gate (packet 5L9, docs/lingua.md#composing-a-sentence): everything the composer can say
//! reads back as the same MCL.
//!
//! The messages are made here, not taken from a corpus: every act, every event of the legend with
//! the roles its signature needs, filled in turn from a small pool of entities, with every
//! combination of the attributes of the gate (depth two: the root and one level of leaves), and
//! then, by a seeded sample, messages of three and more levels (an operator over events, a
//! holder's attitude, a quoted clause). A message the composer has no words for (a [`Gap`]) is not
//! said and so is not in the gate; it is counted. Each said line is read by the reader as the
//! town's listener reads it (`Engine::analyze`, `reading_to_mcl`) and the message read back is
//! compared with the one said: `same` when each covers the other (the head's certainty and source
//! too), `content` when the act, nodes and attributes agree with the head's `c:` and `s:` set aside.
//!
//! The ratchet: the test asserts that the number of texts that read back does not fall below
//! [`READS_BACK_AT_LEAST`]; the strict gate (`the_gate_has_no_exception`, `#[ignore]`d until the number
//! is the whole) asserts all of them. `cargo test -p lingua gate_report -- --nocapture` prints the
//! counts and the first lines that do not read back, by the first word where they differ.

use super::constructions::{say, Gap, Who};
use super::compose::Style;
use super::adapt::reading_to_mcl;
use super::{Engine, LanguageContext, LanguageEngine};
use crate::mcl::legend::{self, Class};
use crate::mcl::{
    Act, Aspect, Attrs, Certainty, Concept, Ent, Message, Modality, Node, NodeId, Op, Role, Source, Tense,
};
use std::collections::BTreeMap;

/// The texts of the depth-two set (12 attribute sets, one filler: 5,093 texts on 2026-12-16) that read back as the
/// same MCL (or, for one text said for several acts, one of them) or as a message said with the same words, at least:
/// raised with the reader, never lowered. Before 5L10 it was 327 (232 the same MCL, 95 the same words); after the reader of 5L10 5,076.
pub const READS_BACK_AT_LEAST: usize = 5076;

fn parity(e: &Ent) -> Option<bool> {
    match e {
        Ent::Person(n) => Some(n % 2 == 1),
        _ => None,
    }
}

fn said(m: &Message) -> Result<String, Gap> {
    let who = Who { speaker: &Ent::Speaker, addressee: &Ent::Addressee, sex: &parity, name: &super::constructions::nobody };
    say(m, &who, Style { contract: true })
}

/// The messages of the gate come from one small generator so that a run is the same every time.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
}

fn concepts_of(class: Class) -> Vec<Concept> {
    (0..legend::CONCEPTS.len() as u16).map(Concept).filter(|c| legend::entry(*c).class == class).collect()
}

/// The fillers of a role, from the pool: entities and descriptions of the classes the role takes.
fn fillers(role: Role, k: usize) -> Vec<Node> {
    let desc = |c: Concept, given: bool, count: Option<u16>| {
        Node::En(Ent::Desc { concept: c, count, qualities: vec![], of: None, given })
    };
    let pick = |class: Class, k: usize| {
        let cs = concepts_of(class);
        cs[k % cs.len()]
    };
    match role {
        Role::Beneficiary | Role::Side | Role::Agent | Role::Patient | Role::Recipient | Role::Source => vec![
            Node::En(Ent::Speaker),
            Node::En(Ent::Addressee),
            Node::En(Ent::Person(1)),
            Node::En(Ent::Person(2)),
            desc(pick(Class::Person, k), true, None),
            desc(pick(Class::Person, k + 3), false, None),
        ],
        Role::Theme | Role::Instrument | Role::Topic | Role::Cause | Role::Purpose => vec![
            desc(pick(Class::Thing, k), false, None),
            desc(pick(Class::Thing, k + 1), true, None),
            desc(pick(Class::Thing, k + 2), false, Some(2)),
            Node::En(Ent::Thing(1)),
            Node::En(Ent::Unknown),
            desc(pick(Class::Material, k), false, None),
        ],
        Role::Place | Role::Goal => vec![
            desc(pick(Class::Place, k), true, None),
            desc(pick(Class::Place, k + 1), false, None),
            Node::En(Ent::Place(1)),
            Node::En(Ent::Unknown),
        ],
        Role::Time | Role::Until => vec![desc(pick(Class::Time, k), false, None), desc(pick(Class::Time, k + 5), false, None)],
        Role::Quality => vec![desc(pick(Class::Quality, k), false, None), desc(pick(Class::Feeling, k), false, None)],
        Role::Amount => vec![Node::Nu { n: 3, coins: true }, Node::Nu { n: 2, coins: false }],
    }
}

/// The attribute sets of the gate: tense, aspect, negation and modality in the combinations a
/// speaker uses.
fn attr_sets() -> Vec<Attrs> {
    let mut out = vec![Attrs::NONE];
    for tense in [Tense::Now, Tense::Past, Tense::Future] {
        for aspect in [None, Some(Aspect::State), Some(Aspect::Ongoing), Some(Aspect::Done), Some(Aspect::Habit)] {
            for negative in [false, true] {
                for modality in [Modality::None, Modality::Can, Modality::Must, Modality::Should, Modality::May, Modality::Intend] {
                    out.push(Attrs { tense: Some((tense, None)), aspect, negative, modality });
                }
            }
        }
    }
    out
}

/// An event of `concept` with the roles its signature needs (the first of each alternative), the
/// fillers taken at index `k` (wrapping), and the attributes.
fn event(concept: Concept, k: usize, attrs: Attrs) -> Option<Vec<Node>> {
    let sig = legend::signature(concept);
    let mut roles = Vec::new();
    let mut leaves = Vec::new();
    for alt in &sig.needs {
        let role = *alt.first()?;
        if role == Role::Topic {
            return None;
        }
        let pool = fillers(role, k);
        leaves.push(pool[k % pool.len()].clone());
        roles.push((role, NodeId(leaves.len() as u8)));
    }
    let mut nodes = vec![Node::Ev { concept, roles, attrs }];
    nodes.extend(leaves);
    Some(nodes)
}

fn message(act: Act, nodes: Vec<Node>) -> Message {
    let (certainty, source) = (Certainty::Sure, Source::None);
    let asked = act == Act::AskWh;
    let mut m = Message { act, speaker: Ent::Speaker, addressee: Ent::Addressee, certainty, source, nodes, names: vec![] };
    if asked {
        // the question asks for its first leaf
        if let Some(i) = m.nodes.iter().position(|n| matches!(n, Node::En(_))) {
            m.nodes[i] = Node::En(Ent::Asked);
        }
    }
    m
}

/// How a group of messages (one text) went.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Fate {
    /// Read back as the message said (each covers the other).
    Same,
    /// The text is the same for several acts and the reader gave one of them with the same content.
    Class,
    /// A different message that the composer says with the same words: the text does not tell them apart.
    Text,
    /// The same but for the head's `c:` and `s:`.
    Content,
    Differs(String),
}

fn content_only(m: &Message) -> Message {
    Message { certainty: Certainty::Sure, source: Source::None, ..m.clone() }
}

fn first_difference(wanted: &str, got: &str) -> String {
    let (a, b): (Vec<&str>, Vec<&str>) = (wanted.split_whitespace().collect(), got.split_whitespace().collect());
    for i in 0..a.len().max(b.len()) {
        if a.get(i) != b.get(i) {
            let x = a.get(i).map_or("(end)".to_string(), |w| w.to_string());
            let y = b.get(i).map_or("(end)".to_string(), |w| w.to_string());
            return format!("{x} -> {y}");
        }
    }
    "same words".to_string()
}

/// Whether the composer says the message as a fixed formula, which holds none of its content.
fn formula(m: &Message) -> bool {
    let who = Who { speaker: &Ent::Speaker, addressee: &Ent::Addressee, sex: &parity, name: &super::constructions::nobody };
    matches!(super::constructions::construct(m, &who, Style { contract: true }),
        Ok(p) if p.iter().all(|x| matches!(x, super::constructions::Piece::Formula(_))))
}

/// One text, and the messages (different acts, one content) the composer says with it.
struct Group {
    text: String,
    msgs: Vec<Message>,
}

/// The messages grouped by what the composer says; gaps and formulas dropped (counted in `out`).
fn group(msgs: Vec<Message>, out: &mut usize) -> Vec<Group> {
    let mut by: BTreeMap<String, Vec<Message>> = BTreeMap::new();
    for m in msgs {
        match said(&m) {
            Ok(_) if formula(&m) => *out += 1,
            Ok(t) => by.entry(t).or_default().push(m),
            Err(_) => *out += 1,
        }
    }
    by.into_iter().map(|(text, msgs)| Group { text, msgs }).collect()
}

fn gate_of(g: &Group, cx: &LanguageContext) -> (Fate, String) {
    let a = Engine.analyze(&g.text, cx);
    let Some(b) = a.readings.first().map(|r| reading_to_mcl(r).0) else {
        return (Fate::Differs("no reading".into()), "none".into());
    };
    let spelled = b.spell();
    let covers = |x: &Message, y: &Message| x.covers(y) && y.covers(x);
    if g.msgs.iter().any(|m| m.act == b.act && covers(&m.canonical(), &b)) {
        return (if g.msgs.len() == 1 { Fate::Same } else { Fate::Class }, spelled);
    }
    let bc = content_only(&b);
    if g.msgs.iter().any(|m| m.act == b.act && covers(&content_only(&m.canonical()), &bc)) {
        return (Fate::Content, spelled);
    }
    if said(&b).as_deref() == Ok(g.text.as_str()) {
        return (Fate::Text, spelled);
    }
    let m = g.msgs.iter().find(|m| m.act == b.act).unwrap_or(&g.msgs[0]);
    (Fate::Differs(first_difference(&content_only(&m.canonical()).spell(), &bc.spell())), spelled)
}

/// Every message of depth two: each act, each event, the fillers `0..ks` in turn, each attribute
/// set taken at `stride`.
fn depth_two(ks: usize, stride: usize) -> Vec<Message> {
    let attrs = attr_sets();
    let mut out = Vec::new();
    for concept in concepts_of(Class::Event) {
        for k in 0..ks {
            for (i, at) in attrs.iter().enumerate() {
                if i % stride != 0 {
                    continue;
                }
                let Some(nodes) = event(concept, k, *at) else { continue };
                for act in Act::ALL {
                    if act == Act::NotUnderstood {
                        continue;
                    }
                    let m = message(act, nodes.clone());
                    if m.validate().is_ok() {
                        out.push(m);
                    }
                }
            }
        }
    }
    out
}

/// A seeded sample of three and more levels: an operator over events, a holder's attitude, an if.
fn deeper(n: usize, seed: u64) -> Vec<Message> {
    let mut rng = Rng(seed);
    let events = concepts_of(Class::Event);
    let attrs = attr_sets();
    let ops = [
        Op::And, Op::Or, Op::Because, Op::SoThat, Op::Before, Op::After, Op::While,
        Op::If(crate::mcl::IfKind::Open), Op::If(crate::mcl::IfKind::Unlikely), Op::If(crate::mcl::IfKind::Counter),
        Op::Says, Op::Believes, Op::Knows, Op::Wants, Op::Not,
    ];
    let acts = [Act::Assert, Act::Report, Act::AskIf, Act::Request, Act::Announce, Act::Promise, Act::Warn];
    let mut out = Vec::new();
    let mut tries = 0;
    while out.len() < n && tries < n * 20 {
        tries += 1;
        let op = ops[rng.below(ops.len())];
        let mut nodes = vec![Node::Op { op, args: vec![] }];
        let (lo, _) = op.arity();
        let mut args = Vec::new();
        if op.has_holder() {
            nodes.push(Node::En(if rng.below(2) == 0 { Ent::Speaker } else { Ent::Person(1) }));
            args.push(NodeId(1));
        }
        let mut ok = true;
        while args.len() < lo.max(1) {
            let at = attrs[rng.below(attrs.len())];
            let Some(sub) = event(events[rng.below(events.len())], rng.below(6), at) else { ok = false; break };
            let base = nodes.len() as u8;
            args.push(NodeId(base));
            for (j, node) in sub.into_iter().enumerate() {
                nodes.push(match node {
                    Node::Ev { concept, roles, attrs } => Node::Ev {
                        concept,
                        roles: roles.into_iter().map(|(r, id)| (r, NodeId(id.0 + base))).collect(),
                        attrs,
                    },
                    other => {
                        let _ = j;
                        other
                    }
                });
            }
        }
        if !ok {
            continue;
        }
        nodes[0] = Node::Op { op, args };
        let m = message(acts[rng.below(acts.len())], nodes);
        if m.validate().is_ok() {
            out.push(m);
        }
    }
    out
}

struct Tally {
    out: usize,
    same: usize,
    class: usize,
    content: usize,
    text: usize,
    differs: usize,
    by: BTreeMap<String, (usize, String)>,
}

/// The listener of the gate: it has spoken of the persons 1 (odd, "he") and 2 ("she"), the thing 1 ("it") and
/// the place 1 ("there"), which are the entities the gate's messages name with those pronouns (packet 6L6).
fn gate_context() -> LanguageContext {
    use super::{Concept as C, Referent};
    let mut cx = LanguageContext::everything();
    cx.referents = vec![
        Referent { id: 1, concept: C::Axe, person: false, name: None },
        Referent { id: 1, concept: C::Shop, person: false, name: None },
        Referent { id: 1, concept: C::Man, person: true, name: None },
        Referent { id: 2, concept: C::Man, person: true, name: None },
    ];
    cx
}

fn run(msgs: Vec<Message>) -> Tally {
    let cx = gate_context();
    let mut t = Tally { out: 0, same: 0, class: 0, content: 0, text: 0, differs: 0, by: BTreeMap::new() };
    let mut out = 0;
    let groups = group(msgs, &mut out);
    t.out = out;
    for g in groups {
        let (fate, back) = gate_of(&g, &cx);
        match fate {
            Fate::Same => t.same += 1,
            Fate::Class => t.class += 1,
            Fate::Content => t.content += 1,
            Fate::Text => t.text += 1,
            Fate::Differs(why) => {
                t.differs += 1;
                let e = t.by.entry(why).or_insert((0, format!("{} | said {:?} | back {back}", g.msgs[0].spell(), g.text)));
                e.0 += 1;
            }
        }
    }
    t
}

fn report(name: &str, msgs: Vec<Message>) -> Tally {
    let n = msgs.len();
    let t = run(msgs);
    let texts = t.same + t.class + t.content + t.text + t.differs;
    eprintln!(
        "{name}: {n} messages, {} out, {texts} texts: same {}, same by class of acts {}, content only {}, same words {}, differs {}",
        t.out, t.same, t.class, t.content, t.text, t.differs
    );
    let mut rows: Vec<_> = t.by.iter().collect();
    rows.sort_by(|a, b| b.1 .0.cmp(&a.1 .0));
    for (why, (n, ex)) in rows.iter().take(25) {
        let ex: String = ex.chars().take(380).collect();
        eprintln!("  {n:6} {why}  e.g. {ex}");
    }
    t
}

#[test]
fn gate_report() {
    let t = report("depth two (12 attribute sets, one filler)", depth_two(1, 8));
    assert!(t.same + t.class + t.content + t.text >= READS_BACK_AT_LEAST, "the reader read back fewer texts than before");
    report("deeper sample", deeper(300, 5));
}

#[test]
#[ignore]
fn gate_report_full() {
    report("depth two, every attribute set, 3 fillers", depth_two(3, 1));
    report("deeper sample", deeper(5000, 11));
}

#[test]
#[ignore]
fn the_gate_has_no_exception() {
    let t = run(depth_two(3, 1));
    assert_eq!(t.differs + t.content, 0, "{} lines do not read back as the same MCL", t.differs + t.content);
    let t = run(deeper(5000, 11));
    assert_eq!(t.differs + t.content, 0);
}

/// Prints the reading of each line of the environment variable `PROBE` (lines split by `|`).
#[test]
#[ignore]
fn probe_lines() {
    let cx = gate_context();
    for l in std::env::var("PROBE").unwrap_or_default().split('|') {
        let a = Engine.analyze(l, &cx);
        match a.readings.first() {
            Some(r) => eprintln!("{l:?} => {}", reading_to_mcl(r).0.spell().replace('\n', " ")),
            None => eprintln!("{l:?} => none"),
        }
    }
}
