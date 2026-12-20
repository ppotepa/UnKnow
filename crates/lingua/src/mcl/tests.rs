//! Tests of MCL version 1: the legend, the worked examples, equality, both
//! forms, validity and totality.

use super::legend::{self, Class};
use super::*;
use kernel::rng::{draw, draw_below, stream};

const TSV: &str = include_str!("../../../../languages/mcl-legend.tsv");
const EXAMPLES: &str = include_str!("../../../../languages/mcl-examples.txt");

/// Every message of the examples: each `mcl:` line and each `msg:` of an answer.
fn example_messages() -> Vec<&'static str> {
    let mut v = Vec::new();
    for line in EXAMPLES.lines() {
        if let Some(r) = line.strip_prefix("mcl: ") {
            v.push(r);
        } else if let Some((_, r)) = line.split_once(" msg: ") {
            v.push(r);
        }
    }
    v
}

fn msg(nodes: &str) -> String {
    format!("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | {nodes}")
}

fn invalid_of(text: &str) -> Invalid {
    match Message::parse(text) {
        Ok(m) => match m.validate() {
            Ok(()) => panic!("valid, but expected invalid: {text}"),
            Err(e) => e,
        },
        Err(e) => panic!("does not parse ({e:?}): {text}"),
    }
}

#[test]
fn legend_matches_the_tsv() {
    let rows: Vec<Vec<&str>> = TSV.lines().skip(1).filter(|l| !l.is_empty()).map(|l| l.split('\t').collect()).collect();
    assert_eq!(rows.len(), legend::CONCEPTS.len());
    // Frozen ordered names of the 356 pre-Fight wire IDs, separated by NUL.
    let old_ids = legend::CONCEPTS[..356].iter().flat_map(|e| e.name.bytes().chain([0]))
        .fold(0xcbf29ce484222325u64, |hash, byte| (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3));
    assert_eq!(old_ids, 0x1d33d833166523c6);
    assert_eq!(legend::concept("Fight"), Some(Concept(356)));
    for (i, (row, e)) in rows.iter().zip(legend::CONCEPTS.iter()).enumerate() {
        assert_eq!(row.len(), 4, "row {i}");
        assert_eq!(row[0], e.name, "row {i}");
        assert_eq!(row[1], format!("{:?}", e.class).to_lowercase(), "row {i}");
        assert_eq!(row[2], e.signature, "row {i}");
        assert_eq!(row[3], e.joins, "row {i}");
        assert_eq!(legend::concept(e.name), Some(Concept(i as u16)));
        assert_eq!(legend::entry(Concept(i as u16)).name, e.name);
    }
    let go = legend::signature(legend::concept("Be").unwrap());
    assert_eq!(go.needs, vec![vec![Role::Theme], vec![Role::Quality, Role::Place]]);
    assert_eq!(go.may, vec![Role::Time]);
}

#[test]
fn every_worked_example_parses_validates_and_spells_back() {
    let all = example_messages();
    assert_eq!(all.len(), 92);
    for text in all {
        let m = Message::parse(text).unwrap_or_else(|e| panic!("{e:?}: {text}"));
        m.validate().unwrap_or_else(|e| panic!("{e:?}: {text}"));
        assert_eq!(m.spell(), text);
    }
}

#[test]
fn rejected_lines_are_refused() {
    let rejected: Vec<&str> =
        EXAMPLES.lines().filter_map(|l| l.strip_prefix("rejected: ")).collect();
    assert_eq!(rejected.len(), 6);
    // E14: the `asked` stands outside an AskWh.
    assert_eq!(invalid_of(rejected[0]), Invalid::AskedOutsideAskWh);
    // E36: Go takes no instrument.
    assert_eq!(invalid_of(rejected[1]), Invalid::RoleNotAllowed(NodeId(0), Role::Instrument));
    // E48: rejected for its meaning (a trade is not a quality of the one asked about);
    // the grammar and the signature allow it, so it is accepted here.
    assert!(Message::parse(rejected[2]).unwrap().validate().is_ok());
    // E50: `Nx "Why"` is a placeholder the checker replaces by a span; with the span it is
    // valid by the rules (a proposition cannot be asked, but here `asked` is the theme of Do).
    assert!(matches!(Message::parse(rejected[3]), Err(Error::Syntax { .. })));
    let spanned = rejected[3].replace("Nx \"Why\"", "Nx 0+3");
    assert!(Message::parse(&spanned).unwrap().validate().is_ok());
    // E54: refused for its meaning (the forest where it is not); valid by the rules, accepted.
    assert!(Message::parse(rejected[4]).unwrap().validate().is_ok());
    // E60: `q:Good` on a workshop is the stand-in the note replaces; valid by the rules, accepted.
    assert!(Message::parse(rejected[5]).unwrap().validate().is_ok());
}

#[test]
fn same_meaning_built_two_ways_is_equal() {
    let e44 = "mcl1 Offer sp:speaker ad:addressee c:Sure s:None | n0 Op If.open n1 n4 | n1 Ev Need agent:n2 theme:n3 t:now | n2 En addressee | n3 En D Wood | n4 Ev Cut agent:n5 theme:n3 t:fut m:can | n5 En speaker";
    assert!(example_messages().contains(&e44));
    // The same nodes in another order, roles and attributes written another way round.
    let other = "mcl1 Offer sp:speaker ad:addressee c:Sure s:None | n0 Op If.open n3 n1 | n1 Ev Cut theme:n5 agent:n2 m:can t:fut | n2 En speaker | n3 Ev Need theme:n5 agent:n4 t:now | n4 En addressee | n5 En D Wood";
    let a = Message::parse(e44).unwrap();
    let b = Message::parse(other).unwrap();
    assert_ne!(a.nodes, b.nodes);
    assert_eq!(a, b);
    assert_eq!(b.spell(), e44);
    assert_eq!(a.fingerprint(), b.fingerprint());
    assert_eq!(a.to_bytes(), b.to_bytes());
    assert_eq!(b.canonical().nodes, a.canonical().nodes);

    // An And with its arguments swapped.
    let and = "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Op And n1 n4 | n1 Ev Feel agent:n2 quality:n3 t:now a:state | n2 En speaker | n3 En D Bad | n4 Ev Feel agent:n2 quality:n5 t:now a:state | n5 En D Hunger";
    let swapped = "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Op And n1 n4 | n1 Ev Feel agent:n2 quality:n5 t:now a:state | n2 En speaker | n3 En D Bad | n4 Ev Feel agent:n2 quality:n3 t:now a:state | n5 En D Hunger";
    let a = Message::parse(and).unwrap();
    let b = Message::parse(swapped).unwrap();
    assert_ne!(a.nodes, b.nodes);
    assert_eq!(a, b);
    assert_eq!(b.spell(), and);
    assert_eq!(a.fingerprint(), b.fingerprint());

    // A different meaning is not equal.
    let c = Message::parse(&and.replace("Hunger", "Bad")).unwrap();
    assert_ne!(a, c);
    assert_ne!(a.fingerprint(), c.fingerprint());
}

#[test]
fn bytes_round_trip_on_the_examples() {
    for text in example_messages() {
        let m = Message::parse(text).unwrap();
        let b = m.to_bytes();
        // a message that holds a kind, a canon entry or the source Legend is written as version 3, any other as version 2
        assert!(b[..2] == VERSION.to_le_bytes() || b[..2] == VERSION_KIND.to_le_bytes(), "{text}");
        let back = Message::from_bytes(&b).unwrap_or_else(|e| panic!("{e:?}: {text}"));
        assert_eq!(back, m);
        assert_eq!(back.spell(), text);
        assert_eq!(back.to_bytes(), b);
        assert_eq!(back.fingerprint(), m.fingerprint());
    }
}

// ------------------------------------------------------------- the generator

struct Gen {
    seed: u64,
    ctr: u64,
    nodes: Vec<Node>,
    names: u32,
    owner: Option<NodeId>,
    events: Vec<Concept>,
    describable: Vec<Concept>,
    qualities: Vec<Concept>,
}

impl Gen {
    fn new(seed: u64) -> Gen {
        let mut events = Vec::new();
        let mut describable = Vec::new();
        let mut qualities = Vec::new();
        for (i, e) in legend::CONCEPTS.iter().enumerate() {
            let c = Concept(i as u16);
            match e.class {
                Class::Event => events.push(c),
                Class::Quality | Class::Feeling | Class::Material => {
                    qualities.push(c);
                    describable.push(c);
                }
                _ => describable.push(c),
            }
        }
        Gen { seed, ctr: 0, nodes: Vec::new(), names: 0, owner: None, events, describable, qualities }
    }

    fn r(&mut self, n: u32) -> u32 {
        self.ctr += 1;
        draw_below(self.seed, stream::TALK, self.ctr, 0, 0, n)
    }

    fn push(&mut self, n: Node) -> NodeId {
        self.nodes.push(n);
        NodeId((self.nodes.len() - 1) as u8)
    }

    fn simple_ent(&mut self) -> Ent {
        match self.r(8) {
            0 => Ent::Record(self.r(256) as u8),
            1 => Ent::Person(self.r(100_000)),
            2 => Ent::Place(self.r(1000)),
            3 => Ent::Thing(self.r(1000)),
            4 => Ent::Speaker,
            5 => Ent::Addressee,
            6 if self.names > 0 => Ent::Name(self.r(self.names) as u8),
            _ => Ent::Unknown,
        }
    }

    fn entity(&mut self, depth: usize) -> NodeId {
        if self.r(100) < 45 {
            let k = self.r(self.describable.len() as u32) as usize;
            let concept = self.describable[k];
            let count = if self.r(10) < 3 { Some(self.r(100) as u16) } else { None };
            let mut qualities = Vec::new();
            for _ in 0..self.r(4) {
                let k = self.r(self.qualities.len() as u32) as usize;
                qualities.push(self.qualities[k]);
            }
            let of = if depth <= 5 && self.r(100) < 25 {
                Some(match self.owner {
                    Some(o) => o,
                    None => {
                        let e = if self.r(2) == 0 { Ent::Speaker } else { Ent::Person(7) };
                        let o = self.push(Node::En(e));
                        self.owner = Some(o);
                        o
                    }
                })
            } else {
                None
            };
            let given = self.r(2) == 0;
            self.push(Node::En(Ent::Desc { concept, count, qualities, of, given }))
        } else {
            let e = self.simple_ent();
            self.push(Node::En(e))
        }
    }

    fn leaf(&mut self, depth: usize) -> NodeId {
        match self.r(20) {
            0..=2 => {
                let n = self.r(1000);
                let coins = self.r(2) == 0;
                self.push(Node::Nu { n, coins })
            }
            3 => {
                let start = self.r(200) as u16;
                let len = self.r(30) as u16 + 1;
                self.push(Node::Nx { start, len })
            }
            _ => self.entity(depth),
        }
    }

    fn prop(&mut self, depth: usize) -> NodeId {
        if depth > 4 || self.nodes.len() > 18 {
            let start = self.r(200) as u16;
            let len = self.r(30) as u16 + 1;
            return self.push(Node::Nx { start, len });
        }
        if self.r(100) < 75 || self.nodes.len() > 12 {
            self.event(depth)
        } else {
            self.operator(depth)
        }
    }

    fn event(&mut self, depth: usize) -> NodeId {
        let id = self.push(Node::Nx { start: 0, len: 0 });
        let k = self.r(self.events.len() as u32) as usize;
        let concept = self.events[k];
        let sig = legend::signature(concept);
        let mut chosen: Vec<Role> = Vec::new();
        for alt in &sig.needs {
            chosen.push(alt[self.r(alt.len() as u32) as usize]);
        }
        for r in sig.may.iter().chain([Role::Time, Role::Place].iter()) {
            if !chosen.contains(r) && self.r(100) < 25 {
                chosen.push(*r);
            }
        }
        let rot = self.r(chosen.len().max(1) as u32) as usize;
        chosen.rotate_left(rot);
        let mut roles = Vec::new();
        for r in chosen {
            let child = if r == Role::Topic {
                self.prop(depth + 1)
            } else if r == Role::Amount && self.r(2) == 0 {
                let n = self.r(500);
                let coins = self.r(2) == 0;
                self.push(Node::Nu { n, coins })
            } else if r == Role::Agent && self.owner.is_some() && self.r(10) < 3 {
                self.owner.unwrap_or(NodeId(0))
            } else {
                self.leaf(depth + 1)
            };
            roles.push((r, child));
        }
        let tense = match self.r(4) {
            0 => None,
            k => {
                let t = [Tense::Past, Tense::Now, Tense::Future][(k - 1) as usize];
                let day = if self.r(3) == 0 { Some(self.r(2000) as i16 - 1000) } else { None };
                Some((t, day))
            }
        };
        let aspect = match self.r(5) {
            0 => None,
            k => Some([Aspect::State, Aspect::Ongoing, Aspect::Done, Aspect::Habit][(k - 1) as usize]),
        };
        let negative = self.r(5) == 0;
        let modality =
            [Modality::None, Modality::May, Modality::Can, Modality::Must, Modality::Should, Modality::Intend]
                [self.r(6) as usize];
        self.nodes[id.0 as usize] = Node::Ev { concept, roles, attrs: Attrs { tense, aspect, negative, modality } };
        id
    }

    fn operator(&mut self, depth: usize) -> NodeId {
        let id = self.push(Node::Nx { start: 0, len: 0 });
        let ops = [
            Op::Not,
            Op::And,
            Op::Or,
            Op::If(IfKind::Open),
            Op::If(IfKind::Unlikely),
            Op::If(IfKind::Counter),
            Op::Because,
            Op::SoThat,
            Op::Before,
            Op::After,
            Op::While,
            Op::Says,
            Op::Believes,
            Op::Knows,
            Op::Wants,
            Op::AsksWhether,
            Op::AsksFor(Role::ALL[self.r(14) as usize]),
        ];
        let op = ops[self.r(ops.len() as u32) as usize];
        let (lo, hi) = op.arity();
        let n = lo + self.r((hi - lo + 1) as u32) as usize;
        let mut args = Vec::new();
        for i in 0..n {
            if i == 0 && op.has_holder() {
                args.push(self.entity(depth + 1));
            } else {
                args.push(self.prop(depth + 1));
            }
        }
        self.nodes[id.0 as usize] = Node::Op { op, args };
        id
    }

    fn message(mut self) -> Message {
        const POOL: [&str; 6] = ["Ilka", "Tom", "Mara", "O'neil", "Gerd", "Anna"];
        self.names = self.r(5);
        let names: Vec<String> = (0..self.names).map(|i| POOL[(i + self.r(2)) as usize % 6].to_string()).collect();
        let root = self.prop(1);
        debug_assert_eq!(root, NodeId(0));
        let act = Act::ALL[self.r(37) as usize];
        let certainty = Certainty::ALL[self.r(5) as usize];
        let speaker = self.simple_ent();
        let addressee = self.simple_ent();
        let source = match self.r(6) {
            0 => Source::Saw,
            1 => Source::Did,
            2 => {
                let e = self.simple_ent();
                Source::Told(e)
            }
            3 => Source::Inferred,
            4 => Source::Rumour,
            _ => Source::None,
        };
        let mut nodes = self.nodes;
        if act == Act::AskWh {
            let spots: Vec<usize> = nodes
                .iter()
                .enumerate()
                .filter(|(_, n)| matches!(n, Node::En(e) if !matches!(e, Ent::Desc { .. })))
                .map(|(i, _)| i)
                .collect();
            if !spots.is_empty() {
                let k = (draw(self.seed, stream::TALK, 99, 0, 0) % spots.len() as u64) as usize;
                nodes[spots[k]] = Node::En(Ent::Asked);
            }
        }
        Message { act, speaker, addressee, certainty, source, nodes, names }
    }
}

fn generated(i: u64) -> (Message, u32) {
    for attempt in 0..200u32 {
        let seed = draw(0x2a10, stream::TALK, i, attempt as u64, 7);
        let m = Gen::new(seed).message();
        if m.validate().is_ok() {
            return (m, attempt);
        }
    }
    panic!("no valid message for {i}");
}

#[test]
fn bytes_round_trip_on_ten_thousand_generated() {
    let mut retries = 0u64;
    let mut shared = 0;
    let mut biggest = 0;
    let mut acts = std::collections::BTreeSet::new();
    for i in 0..10_000u64 {
        let (m, attempt) = generated(i);
        retries += attempt as u64;
        assert!(m.nodes.len() <= MAX_NODES);
        biggest = biggest.max(m.nodes.len());
        acts.insert(m.act);
        let text = m.spell();
        let p = Message::parse(&text).unwrap_or_else(|e| panic!("{e:?}: {text}"));
        p.validate().unwrap_or_else(|e| panic!("{e:?}: {text}"));
        assert_eq!(p, m, "{text}");
        assert_eq!(p.spell(), text);
        let b = m.to_bytes();
        let q = Message::from_bytes(&b).unwrap_or_else(|e| panic!("{e:?}: {text}"));
        assert_eq!(q, m, "{text}");
        assert_eq!(q.spell(), text);
        assert_eq!(q.to_bytes(), b);
        assert_eq!(q.fingerprint(), m.fingerprint());
        assert_eq!(m.canonical().canonical(), m.canonical());
        if m.nodes.iter().any(|n| matches!(n, Node::En(Ent::Desc { of: Some(_), .. }))) {
            shared += 1;
        }
    }
    assert!(retries < 20_000, "retries {retries}");
    assert!(shared > 500, "descriptions with a holder: {shared}");
    assert!(biggest >= 20, "biggest {biggest}");
    assert_eq!(acts.len(), 37);
}

// ------------------------------------------------------------ invalid messages

#[test]
fn invalid_list_is_refused_with_a_reason() {
    let n = NodeId;
    let cases: Vec<(String, Invalid)> = vec![
        (msg("n0 Ev Sleep agent:n1 | n1 En speaker | n2 En unknown"), Invalid::Unreached(n(2))),
        (msg("n0 Ev Sleep agent:n5"), Invalid::Missing(n(5))),
        (msg("n0 Op Not n0"), Invalid::Cycle(n(0))),
        (
            msg("n0 Op Not n1 | n1 Op Not n2 | n2 Op Not n0"),
            Invalid::Cycle(n(0)),
        ),
        (
            msg("n0 Op Not n1 | n1 Op Not n2 | n2 Op Not n3 | n3 Op Not n4 | n4 Op Not n5 | n5 Op Not n6 | n6 Ev Sleep agent:n7 | n7 En speaker"),
            Invalid::TooDeep,
        ),
        (msg("n0 Ev Go agent:n1 | n1 En speaker"), Invalid::NeedsRole(n(0), "goal")),
        (msg("n0 Ev Be theme:n1 | n1 En speaker"), Invalid::NeedsRole(n(0), "quality|place")),
        (msg("n0 Ev Sleep agent:n1 theme:n1 | n1 En speaker"), Invalid::RoleNotAllowed(n(0), Role::Theme)),
        (msg("n0 Ev Sleep agent:n1 agent:n1 | n1 En speaker"), Invalid::RoleNotAllowed(n(0), Role::Agent)),
        (
            // one knows a person or a thing (decision 55), but says a fact, not a thing
            msg("n0 Ev Say agent:n1 topic:n2 | n1 En speaker | n2 En unknown"),
            Invalid::TopicNotProposition(n(2)),
        ),
        (
            msg("n0 Ev Have agent:n1 theme:n2 | n1 En speaker | n2 Ev Sleep agent:n1"),
            Invalid::PropositionInRole(n(0), Role::Theme),
        ),
        (
            msg("n0 Op Says n1 n2 | n1 Ev Sleep agent:n3 | n2 Ev Sleep agent:n3 | n3 En speaker"),
            Invalid::HolderNotEntity(n(1)),
        ),
        (
            msg("n0 Ev Sleep agent:n1 | n1 En D Bread of:n2 | n2 Nu 3"),
            Invalid::HolderNotEntity(n(1)),
        ),
        (
            msg("n0 Op Says n1 n2 | n1 En speaker | n2 En unknown"),
            Invalid::ArgumentNotProposition(n(2)),
        ),
        (
            msg("n0 Op And n1 n2 | n1 Ev Sleep agent:n3 | n2 Nu 4 | n3 En speaker"),
            Invalid::ArgumentNotProposition(n(2)),
        ),
        (msg("n0 Op Not n1 n1 | n1 Ev Sleep agent:n2 | n2 En speaker"), Invalid::Arity(n(0))),
        (msg("n0 Op And n1 | n1 Ev Sleep agent:n2 | n2 En speaker"), Invalid::Arity(n(0))),
        (
            "mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Sleep agent:n1 | n1 En speaker".into(),
            Invalid::AskedCount(0),
        ),
        (
            "mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Meet agent:n1 patient:n2 | n1 En asked | n2 En asked".into(),
            Invalid::AskedCount(2),
        ),
        (msg("n0 Ev Sleep agent:n1 | n1 En asked"), Invalid::AskedOutsideAskWh),
        ("mcl1 Assert sp:asked ad:addressee c:Sure s:None | n0 Ev Sleep agent:n1 | n1 En speaker".into(), Invalid::AskedOutsideAskWh),
        (msg("n0 Ev Sleep agent:n1 | n1 En D Go"), Invalid::DescClass(n(1))),
        (msg("n0 Ev Sleep agent:n1 | n1 En D Bread q:Axe"), Invalid::QualityClass(n(1))),
        (
            msg("n0 Ev Sleep agent:n1 | n1 En D Bread q:Good q:Good q:Good q:Good"),
            Invalid::QualityClass(n(1)),
        ),
        (msg("n0 Ev Bread agent:n1 | n1 En speaker"), Invalid::DescClass(n(0))),
        (msg("n0 Ev Sleep agent:n1 | n1 En name:0"), Invalid::NameMissing(0)),
        (
            "mcl1 Assert sp:name:2 ad:addressee c:Sure s:None | n0 Ev Sleep agent:n1 | n1 En speaker | names Ilka,Tom".into(),
            Invalid::NameMissing(2),
        ),
        (
            format!("{} | names ilka", msg("n0 Ev Sleep agent:n1 | n1 En name:0")),
            Invalid::BadName,
        ),
        (
            format!("{} | names A,B,C,D,E", msg("n0 Ev Sleep agent:n1 | n1 En speaker")),
            Invalid::BadName,
        ),
    ];
    assert!(cases.len() >= 20);
    for (text, want) in &cases {
        assert_eq!(&invalid_of(text), want, "{text}");
    }
    // Too many nodes, which the text can carry too.
    let mut m = Message::parse(&msg("n0 Ev Sleep agent:n1 | n1 En speaker")).unwrap();
    m.nodes.extend(std::iter::repeat_n(Node::En(Ent::Unknown), 31));
    assert_eq!(m.nodes.len(), 33);
    assert_eq!(m.validate(), Err(Invalid::TooMany));
    // No root.
    let mut empty = m.clone();
    empty.nodes.clear();
    assert_eq!(empty.validate(), Err(Invalid::Missing(NodeId(0))));
    // A description in the header cannot be spelled; it is refused.
    let mut header = Message::parse(&msg("n0 Ev Sleep agent:n1 | n1 En speaker")).unwrap();
    header.speaker = Ent::Desc { concept: Concept(60), count: None, qualities: vec![], of: None, given: false };
    assert!(matches!(header.validate(), Err(Invalid::DescClass(_))));
    // The byte form refuses them as well, with the same reason.
    let bad = Message::parse(&msg("n0 Ev Sleep agent:n1 theme:n1 | n1 En speaker")).unwrap();
    let bytes = super::bytes::to_bytes(&bad);
    assert_eq!(
        Message::from_bytes(&bytes),
        Err(Error::Invalid(Invalid::RoleNotAllowed(NodeId(0), Role::Theme)))
    );
}

#[test]
fn syntax_errors_are_named() {
    assert!(matches!(Message::parse(""), Err(Error::Syntax { .. })));
    assert!(matches!(Message::parse("mcl2 Greet sp:speaker ad:addressee c:Sure s:None | n0 En speaker"), Err(Error::Syntax { .. })));
    assert!(matches!(Message::parse(&msg("n0 Ev Fly agent:n1 | n1 En speaker")), Err(Error::UnknownConcept(c)) if c == "Fly"));
    assert!(matches!(Message::parse(&msg("n0 Ev Sleep agent:n1 | n2 En speaker")), Err(Error::Syntax { .. })));
    assert!(matches!(Message::parse(&msg("n0 Nu 99999999999")), Err(Error::Syntax { .. })));
    assert!(matches!(Message::parse(&msg("n300 Nu 3")), Err(Error::Syntax { .. })));
    // A day outside i16 and a plus sign are refused.
    assert!(matches!(Message::parse(&msg("n0 Ev Sleep t:past@40000")), Err(Error::Syntax { .. })));
    assert!(matches!(Message::parse(&msg("n0 Ev Sleep t:past@+1")), Err(Error::Syntax { .. })));
}

// ----------------------------------------------------------------- totality

struct Rnd(u64, u64);

impl Rnd {
    fn n(&mut self, n: u32) -> u32 {
        self.1 += 1;
        draw_below(self.0, stream::TALK, self.1, 1, 1, n)
    }
}

fn exercise(m: &Message) {
    let _ = m.validate();
    let c = m.canonical();
    let _ = c.spell();
    let _ = m.spell();
    let _ = m.fingerprint();
    let _ = m == &c;
}

#[test]
fn parse_and_from_bytes_are_total() {
    const PIECES: [&str; 40] = [
        "mcl1 ", "Assert ", "AskWh ", "sp:speaker ", "ad:addressee ", "c:Sure ", "s:None", "s:Told(P4)", " | ",
        "n0 ", "n1 ", "n2 ", "n31 ", "n999 ", "Ev ", "Op ", "En ", "Nu ", "Nx ", "Go ", "Sleep ", "agent:n1 ",
        "theme:n2 ", "t:past@-1 ", "a:ong ", "neg ", "m:can ", "D ", "Bread ", "x3 ", "q:Good ", "of:n1 ",
        "given", "If.open ", "AsksFor.place ", "names Ilka,Tom", "3c", "6+5", "é日\u{1F600}", "#",
    ];
    let examples = example_messages();
    let mut r = Rnd(0x70, 0);
    let mut parsed = 0;
    for i in 0..10_000u32 {
        let text: String = match i % 3 {
            0 => (0..r.n(30)).map(|_| PIECES[r.n(PIECES.len() as u32) as usize]).collect(),
            1 => {
                // An example with a few characters replaced, dropped or inserted.
                let mut s: Vec<char> = examples[r.n(examples.len() as u32) as usize].chars().collect();
                for _ in 0..1 + r.n(4) {
                    let at = r.n(s.len() as u32 + 1) as usize;
                    match r.n(3) {
                        0 if at < s.len() => s[at] = char::from_u32(32 + r.n(200)).unwrap_or('x'),
                        1 if at < s.len() => {
                            s.remove(at);
                        }
                        _ => s.insert(at, char::from_u32(32 + r.n(200)).unwrap_or('y')),
                    }
                }
                s.into_iter().collect()
            }
            _ => {
                // An example cut short at any character.
                let e = examples[r.n(examples.len() as u32) as usize];
                let cuts: Vec<usize> = e.char_indices().map(|(i, _)| i).collect();
                e[..cuts[r.n(cuts.len() as u32) as usize]].to_string()
            }
        };
        if let Ok(m) = Message::parse(&text) {
            parsed += 1;
            exercise(&m);
        }
    }
    assert!(parsed > 100, "parsed {parsed}");

    let mut valid_bytes: Vec<Vec<u8>> = example_messages().iter().map(|t| Message::parse(t).unwrap().to_bytes()).collect();
    valid_bytes.extend((0..100).map(|i| generated(i).0.to_bytes()));
    let mut ok = 0;
    for i in 0..10_000u32 {
        let b: Vec<u8> = match i % 3 {
            0 => {
                let mut v = vec![1, 0];
                v.extend((0..r.n(60)).map(|_| r.n(256) as u8));
                v
            }
            1 => {
                let v = &valid_bytes[r.n(valid_bytes.len() as u32) as usize];
                v[..r.n(v.len() as u32 + 1) as usize].to_vec()
            }
            _ => {
                let mut v = valid_bytes[r.n(valid_bytes.len() as u32) as usize].clone();
                for _ in 0..1 + r.n(3) {
                    let at = r.n(v.len() as u32) as usize;
                    v[at] = r.n(256) as u8;
                }
                v
            }
        };
        if let Ok(m) = Message::from_bytes(&b) {
            ok += 1;
            assert!(m.validate().is_ok());
            exercise(&m);
        }
    }
    assert!(ok > 100, "decoded {ok}");
    // Every truncation of every valid byte string is refused.
    for v in &valid_bytes {
        for len in 0..v.len() {
            assert!(Message::from_bytes(&v[..len]).is_err());
        }
        let mut longer = v.clone();
        longer.push(0);
        assert_eq!(Message::from_bytes(&longer), Err(Error::Bytes("trailing bytes")));
    }
}

#[test]
fn version_is_checked() {
    let m = Message::parse(example_messages()[0]).unwrap();
    let b = m.to_bytes();
    assert_eq!(Message::from_bytes(&b).unwrap(), m);
    for v in [0u16, 1, 5, 256, 0xffff] {
        let mut other = b.clone();
        other[..2].copy_from_slice(&v.to_le_bytes());
        assert_eq!(Message::from_bytes(&other), Err(Error::Bytes("another version")), "{v}");
    }
    assert_eq!(Message::from_bytes(&[]), Err(Error::Bytes("the bytes end too soon")));
    assert_eq!(Message::from_bytes(&[1]), Err(Error::Bytes("the bytes end too soon")));
}

#[test]
fn tired_composes_and_reads_back() {
    // Tired is the quality of a state ("I'm tired"), in the legend since version 2.
    use crate::english::adapt::reading_to_mcl;
    use crate::english::compose::Style;
    use crate::english::constructions::{say, Who};
    use crate::english::{Engine, LanguageContext, LanguageEngine};
    assert_eq!(legend::concept("Tired"), Some(Concept(251)));
    let tired = Message::parse("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Feel agent:n1 quality:n2 t:now a:state | n1 En speaker | n2 En D Tired").unwrap();
    let sex = |_: &Ent| -> Option<bool> { None };
    let who = Who { speaker: &Ent::Speaker, addressee: &Ent::Addressee, sex: &sex, name: &crate::english::constructions::nobody };
    assert_eq!(say(&tired, &who, Style { contract: true }), Ok("I'm tired.".to_string()));
    let analysis = Engine.analyze("I'm tired.", &LanguageContext::everything());
    let back = analysis.readings.first().map(|r| reading_to_mcl(r).0).expect("I'm tired. has a reading");
    assert!(back.spell().ends_with("quality:n2 | n1 En speaker | n2 En D Tired"), "{}", back.spell());
}

#[test]
fn appended_participant_roles_keep_wire_and_text_identity() {
    for (event, role, other) in [("Buy", "beneficiary", "theme"), ("Fight", "side", "patient")] {
        let line = format!("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev {event} agent:n1 {other}:n2 {role}:n3 | n1 En speaker | n2 En unknown | n3 En addressee");
        let m = Message::parse(&line).unwrap();
        m.validate().unwrap();
        assert_eq!(Message::from_bytes(&m.to_bytes()).unwrap(), m);
        assert!(m.spell().contains(&format!("{role}:n3")));
    }
}
