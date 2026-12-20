//! A person's language profile (packet 6L3): the level a person understands and speaks at, the size of
//! the vocabulary, the accuracy, the wordiness and the depth of embedding. The composer keeps to it
//! through [`simplify`] and the reader through [`Profile::reads`]. The levels of the constructions are
//! those of languages/en/lingua-constructions.tsv (the `level` column). The default profile is the full speaker:
//! it changes no line.

use super::{Aspect, Attrs, Certainty, IfKind, Message, Modality, Node, NodeId, Op, Tense};

/// A level of the common scale of language learners.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Level { A1, A2, B1, B2, C1, C2 }

impl Level {
    /// Every level, lowest first.
    pub const ALL: [Level; 6] = [Level::A1, Level::A2, Level::B1, Level::B2, Level::C1, Level::C2];
    /// "A1" to "C2".
    pub fn name(self) -> &'static str {
        ["A1", "A2", "B1", "B2", "C1", "C2"][self as usize]
    }
    /// The level of a name.
    pub fn parse(s: &str) -> Option<Level> {
        Level::ALL.iter().copied().find(|l| l.name() == s)
    }
}

/// A person's language profile.
///
/// The default is the full speaker (C2 both ways, accuracy 1000, wordiness 1, depth 3, vocabulary 1000,
/// seed 0): it changes no line. At C2 a depth of 3 means no limit of depth.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Profile {
    pub understand: Level,
    pub speak: Level,
    /// Per mille of the language's concepts.
    pub vocabulary: u16,
    /// Per mille of lines said with no error (6L4).
    pub accuracy: u16,
    /// 0 terse, 1 plain, 2 wordy.
    pub wordiness: u8,
    /// The deepest nesting of operators composed and read: 1 one clause, 2 one inside another, 3 two inside.
    pub depth: u8,
    /// The person's own stream for errors.
    pub seed: u64,
}

impl Default for Profile {
    fn default() -> Profile {
        Profile { understand: Level::C2, speak: Level::C2, vocabulary: 1000, accuracy: 1000, wordiness: 1, depth: 3, seed: 0 }
    }
}

impl Profile {
    /// A typical speaker at a level, both ways.
    pub fn at(level: Level) -> Profile {
        let (accuracy, depth, wordiness, vocabulary) = match level {
            Level::A1 => (700, 1, 0, 250),
            // A2 joins two clauses ("I need a road because I go to the forest."): "because" is an A2 operator
            Level::A2 => (800, 2, 0, 400),
            Level::B1 => (880, 2, 1, 600),
            Level::B2 => (940, 2, 1, 750),
            Level::C1 => (980, 3, 1, 900),
            Level::C2 => (1000, 3, 2, 1000),
        };
        Profile { understand: level, speak: level, vocabulary, accuracy, wordiness, depth, seed: 0 }
    }

    /// Whether a depth is within the profile's (the full speaker has no limit).
    fn depth_ok(&self, d: u8) -> bool {
        (self.speak == Level::C2 && self.depth >= 3) || d <= self.depth
    }

    /// Whether the person says `m` as it is.
    pub fn says(&self, m: &Message) -> bool {
        level_of(m) <= self.speak && self.depth_ok(depth_of(m))
    }

    /// Whether the person reads `m`: its level is within what they understand and its depth within theirs.
    pub fn reads(&self, m: &Message) -> bool {
        level_of(m) <= self.understand && ((self.understand == Level::C2 && self.depth >= 3) || depth_of(m) <= self.depth)
    }
}

fn node_depth(m: &Message, id: NodeId, guard: u8) -> u8 {
    if guard > 12 {
        return 0;
    }
    match m.nodes.get(id.0 as usize) {
        Some(Node::Ev { .. }) => 1,
        Some(Node::Op { op, args }) => {
            let inner = args.iter().map(|a| node_depth(m, *a, guard + 1)).max().unwrap_or(0);
            if *op == Op::Not { inner } else { inner.saturating_add(1) }
        }
        _ => 0,
    }
}

/// The depth of operator nesting: 1 for a message whose root is an event; one more for each operator on the
/// deepest path from the root (`Op::Not` does not count).
pub fn depth_of(m: &Message) -> u8 {
    node_depth(m, NodeId(0), 0)
}

fn max_level(a: Level, b: Level) -> Level {
    if a > b { a } else { b }
}

fn past(a: &Attrs) -> bool {
    matches!(a.tense, Some((Tense::Past, _)))
}

/// The level of a perfect: a present perfect B1 ("present perfect"), a past perfect B2 ("past perfect").
fn done_level(a: &Attrs) -> Level {
    if past(a) { Level::B2 } else { Level::B1 }
}

/// The level of an ongoing aspect: A2 for the present continuous, B1 for the past continuous (TSV rows
/// "present continuous" A2 and "past continuous" B1; the packet said A2 for both).
fn ongoing_level(a: &Attrs) -> Level {
    if past(a) { Level::B1 } else { Level::A2 }
}

/// The level of a modality. TSV: "can for ability" A1 (the packet said A2), "must for obligation" B1 (the
/// packet said A2); "should for advice" and "might for possibility" B1; Intend B1 ("promise to").
/// May is read as the possibility of "might" (B1), not as the request "may I" (A2).
fn modality_level(m: Modality) -> Level {
    match m {
        Modality::None | Modality::Can => Level::A1,
        Modality::May | Modality::Must | Modality::Should | Modality::Intend => Level::B1,
    }
}

/// The level of an operator. TSV: "because with a clause" A2 (the packet said B1); "if" first conditional B1,
/// second and third conditional B2; "when and while clause" B1; "so that" B1; "that-clause after think" and
/// "reported statement with said" B1; "want followed by to" A2 (Wants); two clauses joined with and: A2.
fn op_level(op: Op) -> Level {
    match op {
        Op::Not => Level::A1,
        Op::And | Op::Or | Op::Because | Op::Wants => Level::A2,
        Op::If(IfKind::Open) | Op::SoThat | Op::Before | Op::After | Op::While => Level::B1,
        Op::If(IfKind::Unlikely) | Op::If(IfKind::Counter) => Level::B2,
        // TSV: "defining relative clause" B1; "so ... that", "in case", "as if", "wish with the past" and the causative B2.
        Op::Rel => Level::B1,
        Op::Although | Op::Result | Op::InCase | Op::AsIf | Op::Wishes | Op::Causes => Level::B2,
        Op::Says | Op::Believes | Op::Knows | Op::AsksWhether | Op::AsksFor(_) => Level::B1,
    }
}

fn ev_level(a: &Attrs) -> Level {
    let mut l = Level::A1;
    // "past simple" A2, "future with will" A2.
    if matches!(a.tense, Some((Tense::Past, _)) | Some((Tense::Future, _))) {
        l = Level::A2;
    }
    match a.aspect {
        Some(Aspect::Ongoing) => l = max_level(l, ongoing_level(a)),
        Some(Aspect::Done) => l = max_level(l, done_level(a)),
        // TSV: "present perfect continuous" B2.
        Some(Aspect::DoneOngoing) => l = max_level(l, Level::B2),
        _ => {}
    }
    max_level(l, modality_level(a.modality))
}

fn walk_level(m: &Message, id: NodeId, inside_op: bool, guard: u8) -> Level {
    if guard > 12 {
        return Level::A1;
    }
    match m.nodes.get(id.0 as usize) {
        Some(Node::Ev { attrs, .. }) => ev_level(attrs),
        Some(Node::Op { op, args }) => {
            let mut l = op_level(*op);
            // A holder operator inside another operator: B2.
            if op.has_holder() && inside_op {
                l = max_level(l, Level::B2);
            }
            let inside = inside_op || *op != Op::Not;
            for a in args {
                l = max_level(l, walk_level(m, *a, inside, guard + 1));
            }
            l
        }
        _ => Level::A1,
    }
}

/// The level a message needs, the highest of what it holds (A1 by default; each rule is a row of
/// languages/en/lingua-constructions.tsv, named above in `ev_level`, `op_level` and the helpers).
pub fn level_of(m: &Message) -> Level {
    walk_level(m, NodeId(0), false, 0)
}

pub(crate) fn with_root(m: &Message, id: NodeId) -> Message {
    let mut out = m.clone();
    if let Some(n) = out.nodes.get(id.0 as usize).cloned() {
        out.nodes[0] = n;
    }
    out.canonical()
}

fn lower_attrs(a: &mut Attrs, p: &Profile) {
    // A perfect progressive above the level is an ongoing event.
    if a.aspect == Some(Aspect::DoneOngoing) && Level::B2 > p.speak {
        a.aspect = Some(Aspect::Ongoing);
    }
    // (1) a perfect above the level is dropped; a present-tense done event becomes past.
    if a.aspect == Some(Aspect::Done) && done_level(a) > p.speak {
        a.aspect = None;
        if !past(a) {
            a.tense = Some((Tense::Past, a.tense.and_then(|t| t.1)));
        }
    }
    // (2) an ongoing aspect above the level is dropped.
    if a.aspect == Some(Aspect::Ongoing) && ongoing_level(a) > p.speak {
        a.aspect = None;
    }
    // (3) a modality above the level becomes the nearest at or below it, else none.
    if modality_level(a.modality) > p.speak {
        let near: &[Modality] = match a.modality {
            Modality::Should => &[Modality::Must],
            Modality::May => &[Modality::Can],
            _ => &[],
        };
        a.modality = near.iter().copied().find(|c| modality_level(*c) <= p.speak).unwrap_or(Modality::None);
    }
}

fn lower_if(k: IfKind, p: &Profile) -> IfKind {
    let mut k = k;
    // (4) a counterfactual becomes unlikely, an unlikely one open, while above the level.
    loop {
        if op_level(Op::If(k)) <= p.speak {
            return k;
        }
        k = match k {
            IfKind::Counter => IfKind::Unlikely,
            IfKind::Unlikely => IfKind::Open,
            IfKind::Open => return k,
        };
    }
}

fn shorten(m: Message, p: &Profile, out: &mut Vec<Message>, guard: u8) {
    if p.depth_ok(depth_of(&m)) || guard > 8 {
        out.push(m);
        return;
    }
    match m.nodes.first().cloned() {
        // (5) a holder operator deeper than the depth gives its inner clause alone.
        Some(Node::Op { op, args }) if op.has_holder() && args.len() == 2 => {
            let mut inner = with_root(&m, args[1]);
            if op == Op::Believes && inner.certainty == Certainty::Sure {
                inner.certainty = Certainty::Think;
            }
            shorten(inner, p, out, guard + 1);
        }
        // (6) a joining operator deeper than the depth gives its clauses as messages.
        Some(Node::Op { op, args }) if op != Op::Not => {
            for a in args {
                shorten(with_root(&m, a), p, out, guard + 1);
            }
        }
        _ => out.push(m),
    }
}

/// What a speaker with profile `p` says for `m`: `vec![m.clone()]` when it fits the profile; otherwise a
/// simpler message (or several), losing detail but never adding meaning: a perfect, an ongoing aspect and a
/// modality above the level are lowered, a conditional is lowered, then a holder operator or a joining
/// operator deeper than the profile's depth gives its inner clause or its clauses alone. Past tense and
/// future above the level stay (changing them would change the meaning). A result that is not valid gives
/// the message itself.
pub fn simplify(m: &Message, p: &Profile) -> Vec<Message> {
    if p.says(m) {
        return vec![m.clone()];
    }
    let mut w = m.clone();
    for n in w.nodes.iter_mut() {
        match n {
            Node::Ev { attrs, .. } => lower_attrs(attrs, p),
            Node::Op { op: Op::If(k), .. } => *k = lower_if(*k, p),
            _ => {}
        }
    }
    let mut out = Vec::new();
    shorten(w, p, &mut out, 0);
    if out.is_empty() || out.iter().any(|x| x.validate().is_err()) {
        return vec![m.clone()];
    }
    out
}
