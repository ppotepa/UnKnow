//! The reader's gate (packet 5L9, docs/lingua.md section 8.1): everything the composer can say
//! reads back as the same MCL. It ran as a test of `lingua`; it lives here since it is slow and
//! needs only the public interface.
//!
//! The messages are made here, not taken from a corpus: every act, every event of the legend with
//! the roles its signature needs, filled in turn from a small pool of entities, with every
//! combination of the attributes of the gate (depth two: the root and one level of leaves), and
//! then, by a seeded sample, messages of three and more levels (an operator over events, a
//! holder's attitude, a quoted clause). A message the composer has no words for (a `Gap`) is not
//! said and so is not in the gate; it is counted. Each said line is read by the reader as the
//! town's listener reads it (`Engine::analyze`, `speech::heard`) and the message read back is
//! compared with the one said: `same` when each covers the other (the head's certainty and source
//! too), `content` when the act, nodes and attributes agree with the head's `c:` and `s:` set aside.
//!
//! The ratchet: `lingua-bench --check` fails when the number of texts that read back falls below
//! [`GATE_READS_BACK_AT_LEAST`]. `--gate-full` prints the larger sets, `--gate-strict` fails unless
//! every text reads back as the same MCL, and `--probe "line|line"` prints the reading of lines.

use super::{join, par, Report};
use lingua::english::compose::Style;
use lingua::english::constructions::{construct, nobody, say, Gap, Piece, Who};
use lingua::english::speech::heard as reading_to_mcl;
use lingua::english::{Concept as English, Engine, LanguageContext, LanguageEngine, Referent};
use lingua::mcl::legend::{self, Class};
use lingua::mcl::{
    Act, Aspect, Attrs, Certainty, Concept, Ent, IfKind, Message, Modality, Node, NodeId, Op, Role, Source, Tense,
};
use std::collections::BTreeMap;

/// The report of the gate, by file name in `docs/bench/`.
pub const GATE_REPORT: &str = "gate-reads-back.txt";

/// The texts of the depth-two set (12 attribute sets, one filler: 5,093 texts on 2026-12-16) that read back as the
/// same MCL (or, for one text said for several acts, one of them) or as a message said with the same words, at least:
/// raised with the reader, never lowered. Before 5L10 it was 327 (232 the same MCL, 95 the same words); after the reader of 5L10 5,076.
pub const GATE_READS_BACK_AT_LEAST: usize = 5076;

fn parity(e: &Ent) -> Option<bool> {
    match e {
        Ent::Person(n) => Some(n % 2 == 1),
        _ => None,
    }
}

pub(crate) fn said(m: &Message) -> Result<String, Gap> {
    let who = Who { speaker: &Ent::Speaker, addressee: &Ent::Addressee, sex: &parity, name: &nobody };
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
    let who = Who { speaker: &Ent::Speaker, addressee: &Ent::Addressee, sex: &parity, name: &nobody };
    matches!(construct(m, &who, Style { contract: true }),
        Ok(p) if p.iter().all(|x| matches!(x, Piece::Formula(_))))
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
pub(crate) fn depth_two(ks: usize, stride: usize) -> Vec<Message> {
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
        Op::If(IfKind::Open), Op::If(IfKind::Unlikely), Op::If(IfKind::Counter),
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
            for node in sub {
                nodes.push(match node {
                    Node::Ev { concept, roles, attrs } => Node::Ev {
                        concept,
                        roles: roles.into_iter().map(|(r, id)| (r, NodeId(id.0 + base))).collect(),
                        attrs,
                    },
                    other => other,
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

/// The outcome of one set of messages.
pub struct Tally {
    /// Messages the composer has no words for, or says as a fixed formula.
    pub out: usize,
    pub same: usize,
    pub class: usize,
    pub content: usize,
    pub text: usize,
    pub differs: usize,
    /// The `differs` by their first difference: the count and one example.
    by: BTreeMap<String, (usize, String)>,
}

impl Tally {
    /// The texts that read back: the same MCL, the same by class of acts, the same but for the
    /// head's `c:` and `s:`, or the same words.
    pub fn reads_back(&self) -> usize {
        self.same + self.class + self.content + self.text
    }
    /// All texts of the set.
    pub fn texts(&self) -> usize {
        self.reads_back() + self.differs
    }
}

/// The listener of the gate: it has spoken of the persons 1 (odd, "he") and 2 ("she"), the thing 1 ("it") and
/// the place 1 ("there"), which are the entities the gate's messages name with those pronouns (packet 6L6).
pub(crate) fn gate_context() -> LanguageContext {
    let mut cx = LanguageContext::everything();
    cx.referents = vec![
        Referent { id: 1, concept: English::Axe, person: false, name: None },
        Referent { id: 1, concept: English::Shop, person: false, name: None },
        Referent { id: 1, concept: English::Man, person: true, name: None },
        Referent { id: 2, concept: English::Man, person: true, name: None },
    ];
    cx
}

fn run(msgs: Vec<Message>) -> Tally {
    let cx = gate_context();
    let mut t = Tally { out: 0, same: 0, class: 0, content: 0, text: 0, differs: 0, by: BTreeMap::new() };
    let mut out = 0;
    let groups = group(msgs, &mut out);
    t.out = out;
    // Each text is read on whichever thread is free; the tally is made in the order of the texts.
    let fates = par::map(&groups, |g| gate_of(g, &cx));
    for (g, (fate, back)) in groups.iter().zip(fates) {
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

/// The lines of a set's report: the counts, then the 25 largest groups of `differs` (ties by key),
/// each with one example cut to 380 characters and on one line.
fn report_lines(name: &str, n: usize, t: &Tally) -> Vec<String> {
    let mut lines = vec![format!(
        "{name}: {n} messages, {} out, {} texts: same {}, same by class of acts {}, content only {}, same words {}, differs {}",
        t.out, t.texts(), t.same, t.class, t.content, t.text, t.differs
    )];
    let mut rows: Vec<_> = t.by.iter().collect();
    rows.sort_by(|a, b| b.1 .0.cmp(&a.1 .0));
    for (why, (count, ex)) in rows.iter().take(25) {
        let ex: String = ex.replace('\n', " ").chars().take(380).collect();
        lines.push(format!("  {count:6} {why}  e.g. {ex}"));
    }
    lines
}

/// Runs a set and gives its report lines and tally.
fn report(name: &str, msgs: Vec<Message>) -> (Vec<String>, Tally) {
    let n = msgs.len();
    let t = run(msgs);
    (report_lines(name, n, &t), t)
}

const DEPTH_TWO: &str = "depth two (12 attribute sets, one filler)";
const DEEPER: &str = "deeper sample";

/// The report `gate-reads-back.txt` (depth two at stride 8, then `deeper(300, 5)`) and the number
/// of texts of depth two that read back, for the ratchet.
pub fn gate_report() -> (Report, usize) {
    let (mut lines, t) = report(DEPTH_TWO, depth_two(1, 8));
    lines.extend(report(DEEPER, deeper(300, 5)).0);
    (Report { file: GATE_REPORT, text: join(&lines) }, t.reads_back())
}

/// The larger sets (`--gate-full`): every attribute set with three fillers, and 5,000 deeper messages.
pub fn gate_full() -> String {
    let mut lines = report("depth two, every attribute set, 3 fillers", depth_two(3, 1)).0;
    lines.extend(report(DEEPER, deeper(5000, 11)).0);
    join(&lines)
}

/// The strict gate (`--gate-strict`): whether no text of the larger sets differs, with a summary.
pub fn gate_strict() -> (bool, String) {
    let mut lines = Vec::new();
    let mut ok = true;
    for (name, msgs) in [("depth two, 3 fillers", depth_two(3, 1)), (DEEPER, deeper(5000, 11))] {
        let t = run(msgs);
        let bad = t.differs + t.content;
        ok &= bad == 0;
        lines.push(format!("{name}: {bad} lines do not read back as the same MCL ({} differ, {} content only)", t.differs, t.content));
    }
    (ok, join(&lines))
}

/// The reading of each line of `lines` (split by `|`) with the gate's listener (`--probe`).
pub fn probe(lines: &str) -> String {
    let cx = gate_context();
    let mut out = Vec::new();
    for l in lines.split('|') {
        let a = Engine.analyze(l, &cx);
        match a.readings.first() {
            Some(r) => out.push(format!("{l:?} => {}", reading_to_mcl(r).0.spell().replace('\n', " "))),
            None => out.push(format!("{l:?} => none")),
        }
    }
    join(&out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_generator_is_deterministic() {
        let (mut a, mut b, mut c) = (Rng(5), Rng(5), Rng(6));
        let xs: Vec<u64> = (0..8).map(|_| a.next()).collect();
        let ys: Vec<u64> = (0..8).map(|_| b.next()).collect();
        assert_eq!(xs, ys);
        assert_ne!(xs[0], c.next());
        assert!((0..100).all(|_| a.below(7) < 7));
        assert_eq!(Rng(1).below(0), 0);
        let one: Vec<String> = deeper(10, 5).iter().map(|m| m.spell()).collect();
        let two: Vec<String> = deeper(10, 5).iter().map(|m| m.spell()).collect();
        assert_eq!(one, two);
    }

    #[test]
    fn the_first_difference_names_the_first_word() {
        assert_eq!(first_difference("a b c", "a b c"), "same words");
        assert_eq!(first_difference("a b c", "a x c"), "b -> x");
        assert_eq!(first_difference("a b", "a b c"), "(end) -> c");
    }

    #[test]
    fn a_sample_is_graded_and_the_report_is_stable() {
        let sample: Vec<Message> = depth_two(1, 8).into_iter().step_by(97).take(40).collect();
        assert!(!sample.is_empty());
        let n = sample.len();
        let t = run(sample.clone());
        assert!(t.out + t.texts() <= n, "every text and every message left out comes from a message");
        assert!(t.reads_back() > 0, "some texts of the sample read back");
        let (a, _) = report("sample", sample.clone());
        let (b, _) = report("sample", sample);
        assert_eq!(a, b);
        assert!(a[0].starts_with(&format!("sample: {n} messages, ")), "{}", a[0]);
    }
}
