//! The text form: one line, total in both directions (docs/lingua.md#text-and-byte-forms, 1L9, and 15).

use super::legend::{self, name_of};
use super::*;

// ---------------------------------------------------------------- spelling

/// Spells a message as it stands, without renumbering.
pub(super) fn spell(m: &Message) -> String {
    let mut s = format!(
        "{} {} sp:{} ad:{} c:{} s:{}",
        TEXT_TAG,
        m.act.name(),
        ent_text(&m.speaker, true),
        ent_text(&m.addressee, true),
        m.certainty.name(),
        source_text(&m.source)
    );
    for (i, n) in m.nodes.iter().enumerate() {
        s.push_str(&format!(" | n{} {}", i, node_text(n)));
    }
    if !m.names.is_empty() {
        s.push_str(" | names ");
        s.push_str(&m.names.join(","));
    }
    s
}

fn source_text(s: &Source) -> String {
    match s {
        Source::Saw => "Saw".into(),
        Source::Did => "Did".into(),
        Source::Told(e) => format!("Told({})", ent_text(e, true)),
        Source::Inferred => "Inferred".into(),
        Source::Rumour => "Rumour".into(),
        Source::None => "None".into(),
        Source::Legend => "Legend".into(),
    }
}

/// The text of an entity; `with_of` leaves out the holder, which a shape does not carry.
pub(super) fn ent_text(e: &Ent, with_of: bool) -> String {
    match e {
        Ent::Record(n) => format!("#{n}"),
        Ent::Person(n) => format!("P{n}"),
        Ent::Place(n) => format!("L{n}"),
        Ent::Thing(n) => format!("T{n}"),
        Ent::Speaker => "speaker".into(),
        Ent::Addressee => "addressee".into(),
        Ent::Unknown => "unknown".into(),
        Ent::Asked => "asked".into(),
        Ent::Name(k) => format!("name:{k}"),
        Ent::Kind(c) => format!("K {}", name_of(*c)),
        Ent::Canon(n) => format!("C {n}"),
        // The name of the entry in the graph; a number the graph does not know has no name (it is not valid) and is `#key`.
        Ent::Entry(k) => match worldgraph::graph().by_key(*k) {
            Some(n) if worldgraph::graph().key_of(n) == *k => format!("entry:{}", worldgraph::graph().node(n).id),
            _ => format!("entry:#{k}"),
        },
        Ent::Desc { concept, count, qualities, of, given } => {
            let mut s = format!("D {}", name_of(*concept));
            if let Some(c) = count {
                s.push_str(&format!(" x{c}"));
            }
            for q in qualities {
                s.push_str(&format!(" q:{}", name_of(*q)));
            }
            if with_of {
                if let Some(o) = of {
                    s.push_str(&format!(" of:n{}", o.0));
                }
            }
            if *given {
                s.push_str(" given");
            }
            s
        }
    }
}

/// The attributes as tokens, in the canonical order: tense, aspect, modality, then `neg`
/// (the order of the worked examples; docs/lingua.md#text-and-byte-forms lists `neg` before the modality).
pub(super) fn attr_tokens(a: &Attrs) -> Vec<String> {
    let mut v = Vec::new();
    if let Some((t, day)) = a.tense {
        let mut s = format!(
            "t:{}",
            match t {
                Tense::Past => "past",
                Tense::Now => "now",
                Tense::Future => "fut",
            }
        );
        if let Some(d) = day {
            s.push_str(&format!("@{d}"));
        }
        v.push(s);
    }
    if let Some(x) = a.aspect {
        v.push(
            match x {
                Aspect::State => "a:state",
                Aspect::Ongoing => "a:ong",
                Aspect::Done => "a:done",
                Aspect::Habit => "a:hab",
                Aspect::DoneOngoing => "a:doneong",
            }
            .into(),
        );
    }
    let m = match a.modality {
        Modality::None => "",
        Modality::May => "m:may",
        Modality::Can => "m:can",
        Modality::Must => "m:must",
        Modality::Should => "m:should",
        Modality::Intend => "m:intend",
    };
    if !m.is_empty() {
        v.push(m.into());
    }
    if a.negative {
        v.push("neg".into());
    }
    v
}

pub(super) fn op_name(op: Op) -> String {
    match op {
        Op::Not => "Not".into(),
        Op::And => "And".into(),
        Op::Or => "Or".into(),
        Op::If(IfKind::Open) => "If.open".into(),
        Op::If(IfKind::Unlikely) => "If.unlikely".into(),
        Op::If(IfKind::Counter) => "If.counter".into(),
        Op::Because => "Because".into(),
        Op::SoThat => "SoThat".into(),
        Op::Before => "Before".into(),
        Op::After => "After".into(),
        Op::While => "While".into(),
        Op::Says => "Says".into(),
        Op::Believes => "Believes".into(),
        Op::Knows => "Knows".into(),
        Op::Wants => "Wants".into(),
        Op::AsksWhether => "AsksWhether".into(),
        Op::Rel => "Rel".into(),
        Op::Although => "Although".into(),
        Op::Result => "Result".into(),
        Op::InCase => "InCase".into(),
        Op::AsIf => "AsIf".into(),
        Op::Wishes => "Wishes".into(),
        Op::Causes => "Causes".into(),
        Op::AsksFor(r) => format!("AsksFor.{}", r.name()),
    }
}

fn op_from_name(s: &str) -> Option<Op> {
    Some(match s {
        "Not" => Op::Not,
        "And" => Op::And,
        "Or" => Op::Or,
        "If.open" => Op::If(IfKind::Open),
        "If.unlikely" => Op::If(IfKind::Unlikely),
        "If.counter" => Op::If(IfKind::Counter),
        "Because" => Op::Because,
        "SoThat" => Op::SoThat,
        "Before" => Op::Before,
        "After" => Op::After,
        "While" => Op::While,
        "Says" => Op::Says,
        "Believes" => Op::Believes,
        "Knows" => Op::Knows,
        "Wants" => Op::Wants,
        "AsksWhether" => Op::AsksWhether,
        "Rel" => Op::Rel,
        "Although" => Op::Although,
        "Result" => Op::Result,
        "InCase" => Op::InCase,
        "AsIf" => Op::AsIf,
        "Wishes" => Op::Wishes,
        "Causes" => Op::Causes,
        _ => return s.strip_prefix("AsksFor.").and_then(Role::from_name).map(Op::AsksFor),
    })
}

fn node_text(n: &Node) -> String {
    match n {
        Node::Ev { concept, roles, attrs } => {
            let mut s = format!("Ev {}", name_of(*concept));
            for (r, id) in roles {
                s.push_str(&format!(" {}:n{}", r.name(), id.0));
            }
            for t in attr_tokens(attrs) {
                s.push(' ');
                s.push_str(&t);
            }
            s
        }
        Node::Op { op, args } => {
            let mut s = format!("Op {}", op_name(*op));
            for a in args {
                s.push_str(&format!(" n{}", a.0));
            }
            s
        }
        Node::En(e) => format!("En {}", ent_text(e, true)),
        Node::Nu { n, coins } => format!("Nu {}{}", n, if *coins { "c" } else { "" }),
        Node::Nx { start, len } => format!("Nx {start}+{len}"),
    }
}

// ----------------------------------------------------------------- parsing

fn syn<T>(at: usize, what: &'static str) -> Result<T, Error> {
    Err(Error::Syntax { at, what })
}

/// Reads digits only; no sign, no space.
fn num<T: core::str::FromStr>(s: &str) -> Option<T> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse().ok()
}

/// `entry:<name>` of the graph of the world's concepts, or `entry:#<key>` for a saved number the graph may not know.
fn entry_of(r: &str) -> Option<Ent> {
    if let Some(k) = r.strip_prefix('#') {
        return Some(Ent::Entry(num(k)?));
    }
    let g = worldgraph::graph();
    let n = g.look(r).filter(|&n| g.node(n).id == r)?;
    Some(Ent::Entry(g.key_of(n)))
}

fn ent_simple(s: &str) -> Option<Ent> {
    Some(match s {
        "speaker" => Ent::Speaker,
        "addressee" => Ent::Addressee,
        "unknown" => Ent::Unknown,
        "asked" => Ent::Asked,
        _ => {
            if let Some(r) = s.strip_prefix("entry:") {
                return entry_of(r);
            }
            if let Some(r) = s.strip_prefix('#') {
                Ent::Record(num(r)?)
            } else if let Some(r) = s.strip_prefix("name:") {
                Ent::Name(num(r)?)
            } else if let Some(r) = s.strip_prefix('P') {
                Ent::Person(num(r)?)
            } else if let Some(r) = s.strip_prefix('L') {
                Ent::Place(num(r)?)
            } else {
                Ent::Thing(num(s.strip_prefix('T')?)?)
            }
        }
    })
}

fn source_parse(s: &str) -> Option<Source> {
    Some(match s {
        "Saw" => Source::Saw,
        "Did" => Source::Did,
        "Inferred" => Source::Inferred,
        "Rumour" => Source::Rumour,
        "None" => Source::None,
        "Legend" => Source::Legend,
        _ => {
            let inner = s.strip_prefix("Told(")?.strip_suffix(')')?;
            Source::Told(ent_simple(inner)?)
        }
    })
}

fn node_id(s: &str) -> Option<NodeId> {
    num::<u8>(s.strip_prefix('n')?).map(NodeId)
}

pub(super) fn parse(text: &str) -> Result<Message, Error> {
    let mut segs: Vec<(usize, &str)> = Vec::new();
    let mut start = 0;
    for (i, _) in text.match_indices(" | ") {
        if i >= start {
            segs.push((start, &text[start..i]));
            start = i + 3;
        }
    }
    segs.push((start, &text[start..]));

    let mut names: Vec<String> = Vec::new();
    if segs.len() > 1 {
        if let Some(rest) = segs[segs.len() - 1].1.strip_prefix("names ") {
            names = rest.split(',').map(str::to_string).collect();
            segs.pop();
        }
    }

    let (_, head) = segs[0];
    let toks: Vec<&str> = head.split(' ').collect();
    if toks.len() != 6 {
        return syn(0, "a header of six words");
    }
    if toks[0] != TEXT_TAG {
        return syn(0, "the version mcl1");
    }
    let Some(act) = Act::from_name(toks[1]) else { return syn(5, "an act") };
    let Some(speaker) = toks[2].strip_prefix("sp:").and_then(ent_simple) else { return syn(0, "sp:<entity>") };
    let Some(addressee) = toks[3].strip_prefix("ad:").and_then(ent_simple) else { return syn(0, "ad:<entity>") };
    let Some(certainty) = toks[4].strip_prefix("c:").and_then(Certainty::from_name) else {
        return syn(0, "c:<certainty>");
    };
    let Some(source) = toks[5].strip_prefix("s:").and_then(source_parse) else { return syn(0, "s:<source>") };

    let mut numbered: Vec<(u32, Node)> = Vec::new();
    for &(at, seg) in &segs[1..] {
        let Some((id, rest)) = seg.split_once(' ') else { return syn(at, "a node: n<k> <kind> ...") };
        let Some(k) = id.strip_prefix('n').and_then(num::<u8>) else { return syn(at, "a node number") };
        let node = parse_node(at, rest)?;
        numbered.push((k as u32, node));
    }
    if numbered.is_empty() {
        return syn(text.len(), "at least one node");
    }
    numbered.sort_by_key(|(k, _)| *k);
    for (i, (k, _)) in numbered.iter().enumerate() {
        if *k as usize != i {
            return syn(0, "node numbers n0, n1, ... each once");
        }
    }
    Ok(Message {
        act,
        speaker,
        addressee,
        certainty,
        source,
        nodes: numbered.into_iter().map(|(_, n)| n).collect(),
        names,
    })
}

fn parse_node(at: usize, rest: &str) -> Result<Node, Error> {
    let (kind, body) = rest.split_once(' ').unwrap_or((rest, ""));
    let toks: Vec<&str> = if body.is_empty() { Vec::new() } else { body.split(' ').collect() };
    match kind {
        "Ev" => parse_event(at, &toks),
        "Op" => {
            let Some((name, args)) = toks.split_first() else { return syn(at, "an operator name") };
            let Some(op) = op_from_name(name) else { return syn(at, "an operator") };
            let mut ids = Vec::new();
            for a in args {
                let Some(id) = node_id(a) else { return syn(at, "an argument n<k>") };
                ids.push(id);
            }
            Ok(Node::Op { op, args: ids })
        }
        "En" => parse_entity(at, &toks).map(Node::En),
        "Nu" => {
            if toks.len() != 1 {
                return syn(at, "a number");
            }
            let (digits, coins) = match toks[0].strip_suffix('c') {
                Some(d) => (d, true),
                None => (toks[0], false),
            };
            match num::<u32>(digits) {
                Some(n) => Ok(Node::Nu { n, coins }),
                None => syn(at, "a number"),
            }
        }
        "Nx" => {
            if toks.len() != 1 {
                return syn(at, "a span start+length");
            }
            let Some((a, b)) = toks[0].split_once('+') else { return syn(at, "a span start+length") };
            match (num::<u16>(a), num::<u16>(b)) {
                (Some(start), Some(len)) => Ok(Node::Nx { start, len }),
                _ => syn(at, "a span start+length"),
            }
        }
        _ => syn(at, "Ev, Op, En, Nu or Nx"),
    }
}

fn parse_event(at: usize, toks: &[&str]) -> Result<Node, Error> {
    let Some((name, rest)) = toks.split_first() else { return syn(at, "a concept") };
    let Some(concept) = legend::concept(name) else { return Err(Error::UnknownConcept((*name).to_string())) };
    let mut roles = Vec::new();
    let mut attrs = Attrs::NONE;
    let (mut has_t, mut has_a, mut has_m) = (false, false, false);
    for t in rest {
        if *t == "neg" {
            if attrs.negative {
                return syn(at, "neg once");
            }
            attrs.negative = true;
            continue;
        }
        let Some((key, val)) = t.split_once(':') else { return syn(at, "a role or an attribute") };
        match key {
            "t" => {
                if has_t {
                    return syn(at, "t: once");
                }
                has_t = true;
                let (w, day) = match val.split_once('@') {
                    Some((w, d)) => (w, Some(d)),
                    None => (val, None),
                };
                let tense = match w {
                    "past" => Tense::Past,
                    "now" => Tense::Now,
                    "fut" => Tense::Future,
                    _ => return syn(at, "past, now or fut"),
                };
                let day = match day {
                    None => None,
                    Some(d) => match d.parse::<i16>() {
                        Ok(v) if !d.starts_with('+') => Some(v),
                        _ => return syn(at, "a day"),
                    },
                };
                attrs.tense = Some((tense, day));
            }
            "a" => {
                if has_a {
                    return syn(at, "a: once");
                }
                has_a = true;
                attrs.aspect = Some(match val {
                    "state" => Aspect::State,
                    "ong" => Aspect::Ongoing,
                    "done" => Aspect::Done,
                    "hab" => Aspect::Habit,
                    "doneong" => Aspect::DoneOngoing,
                    _ => return syn(at, "state, ong, done or hab"),
                });
            }
            "m" => {
                if has_m {
                    return syn(at, "m: once");
                }
                has_m = true;
                attrs.modality = match val {
                    "may" => Modality::May,
                    "can" => Modality::Can,
                    "must" => Modality::Must,
                    "should" => Modality::Should,
                    "intend" => Modality::Intend,
                    _ => return syn(at, "a modality"),
                };
            }
            _ => {
                let (Some(role), Some(id)) = (Role::from_name(key), node_id(val)) else {
                    return syn(at, "role:n<k>");
                };
                roles.push((role, id));
            }
        }
    }
    Ok(Node::Ev { concept, roles, attrs })
}

fn parse_entity(at: usize, toks: &[&str]) -> Result<Ent, Error> {
    let Some((first, rest)) = toks.split_first() else { return syn(at, "an entity") };
    if *first == "K" {
        let [name] = rest else { return syn(at, "K <concept>") };
        return match legend::concept(name) {
            Some(c) => Ok(Ent::Kind(c)),
            None => Err(Error::UnknownConcept((*name).to_string())),
        };
    }
    if *first == "C" {
        let [id] = rest else { return syn(at, "C <id>") };
        return match num::<u32>(id) {
            Some(n) => Ok(Ent::Canon(n)),
            None => syn(at, "C <id>"),
        };
    }
    if *first != "D" {
        if !rest.is_empty() {
            return syn(at, "one entity word");
        }
        return match ent_simple(first) {
            Some(e) => Ok(e),
            None => syn(at, "an entity"),
        };
    }
    let Some((name, parts)) = rest.split_first() else { return syn(at, "a concept") };
    let Some(concept) = legend::concept(name) else { return Err(Error::UnknownConcept((*name).to_string())) };
    let (mut count, mut of, mut given) = (None, None, false);
    let mut qualities = Vec::new();
    for p in parts {
        if *p == "given" {
            if given {
                return syn(at, "given once");
            }
            given = true;
        } else if let Some(q) = p.strip_prefix("q:") {
            match legend::concept(q) {
                Some(c) => qualities.push(c),
                None => return Err(Error::UnknownConcept(q.to_string())),
            }
        } else if let Some(x) = p.strip_prefix('x') {
            if count.is_some() {
                return syn(at, "x<n> once");
            }
            count = num::<u16>(x);
            if count.is_none() {
                return syn(at, "x<n>");
            }
        } else if let Some(o) = p.strip_prefix("of:") {
            if of.is_some() {
                return syn(at, "of: once");
            }
            of = node_id(o);
            if of.is_none() {
                return syn(at, "of:n<k>");
            }
        } else {
            return syn(at, "x<n>, q:<concept>, of:n<k> or given");
        }
    }
    Ok(Ent::Desc { concept, count, qualities, of, given })
}
