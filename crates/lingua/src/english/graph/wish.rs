//! A deed wanted or promised: "I want to help Bran.", "Would you like to trade?", "I promise to bring you wood.", "I want you
//! to sell salt.". The deed is the clause of its own words, of the one who wants it or of the one it is wanted of.

use super::acts::{completed, counted_coins};
use crate::english::frame::{self, Clause};
use crate::english::plan::{Tense, VerbGroup};
use crate::english::{entry, morph, LanguageContext};
use crate::mcl::{self, Ent, Message, Node, NodeId, Op};

/// The words of the line that the deed is made of.
pub(super) struct Wish<'a> {
    pub line: &'a str,
    /// The verb of the wish and of the deed.
    pub verb: &'static str,
    pub deed: &'static str,
    /// Who wishes, and of whom the deed is wanted when it is not the same one.
    pub holder: Vec<String>,
    pub of: Vec<String>,
    pub after: Vec<String>,
    pub negative: bool,
    /// Said with "would", "will" or no such word.
    pub modal: Option<&'a str>,
    pub asks: bool,
}

/// Whether the lexicon gives the verb the event of that name.
fn names(verb: &str, event: &str) -> bool {
    entry::entries_for(verb).any(|e| e.cat == morph::Cat::Verb && e.concept.is_some_and(|c| mcl::legend::name_of(c) == event))
}

/// The message of a wish or a promise; none when the verb is neither or the deed is no clause.
pub(super) fn message(w: &Wish, cx: &LanguageContext) -> Option<Message> {
    let own = w.holder.len() == 1 && matches!(w.holder[0].to_ascii_lowercase().as_str(), "i" | "we");
    let promises = names(w.verb, "Promise") && own && w.of.is_empty() && !w.negative && !w.asks;
    let wants = names(w.verb, "Want") || (w.verb == "like" && w.modal == Some("would"));
    if !promises && !wants {
        return None;
    }
    let group = VerbGroup { lemma: w.deed, tense: Tense::Future, perfect: false, progressive: false, passive: false, modal: None, negative: false };
    let before = if w.of.is_empty() { w.holder.clone() } else { w.of.clone() };
    let clause = Clause { line: w.line.to_string(), group: group.clone(), question: false, command: false, before, after: w.after.clone() };
    let deed = frame::frames_of(&group).iter().find_map(|f| {
        let mut m = completed(frame::clause_message_open(&clause, f, cx)?, false);
        counted_coins(&mut m);
        Message { act: mcl::Act::Assert, ..m.clone() }.validate().ok().map(|_| m)
    })?;
    if promises {
        return Some(Message { act: mcl::Act::Promise, ..deed });
    }
    let holder = if w.of.is_empty() {
        let Some(Node::Ev { roles, .. }) = deed.nodes.first() else { return None };
        let doer = roles.iter().find(|(r, _)| *r == mcl::Role::Agent).or_else(|| roles.iter().find(|(r, _)| *r == mcl::Role::Theme))?;
        deed.nodes.get(usize::from(doer.1 .0))?.clone()
    } else if own {
        Node::En(Ent::Speaker)
    } else {
        return None;
    };
    let lead = if w.negative { 3 } else { 2 };
    let moved = |id: NodeId| NodeId(id.0 + lead);
    let mut nodes = Vec::new();
    if w.negative {
        nodes.push(Node::Op { op: Op::Not, args: vec![NodeId(1)] });
    }
    nodes.push(Node::Op { op: Op::Wants, args: vec![NodeId(lead - 1), NodeId(lead)] });
    nodes.push(holder);
    for node in deed.nodes {
        nodes.push(match node {
            Node::Ev { concept, roles, mut attrs } => {
                attrs.tense = None;
                Node::Ev { concept, roles: roles.into_iter().map(|(r, id)| (r, moved(id))).collect(), attrs }
            }
            Node::Op { op, args } => Node::Op { op, args: args.into_iter().map(moved).collect() },
            Node::En(Ent::Desc { concept, count, qualities, of, given }) => Node::En(Ent::Desc { concept, count, qualities, of: of.map(moved), given }),
            other => other,
        });
    }
    let act = if w.asks { mcl::Act::AskIf } else { mcl::Act::Assert };
    let certainty = if w.asks { mcl::Certainty::DontKnow } else { mcl::Certainty::Sure };
    let m = Message { act, certainty, nodes, names: deed.names, speaker: deed.speaker, addressee: deed.addressee, source: deed.source }.canonical();
    m.validate().ok().map(|_| m)
}
