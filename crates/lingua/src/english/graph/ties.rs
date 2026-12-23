//! The ties of a line: the readings the chart gives at one cost that say different things.

use super::classes::Word;
use super::search::{self, note, touched, Alt, Note, Tie, Touch};
use super::{collect, run_alternatives, span_of};
use crate::english::{LanguageContext, Reading};
use crate::mcl::{self, Message, Node};
use grammar::{Grammar, Parse};

/// Notes the other readings the chart gives at the cost of the reading `read_with_gaps` takes, and the cause when it
/// cannot list them all. The reading taken stays the same: only what stood beside it is no longer lost.
pub(super) fn note_ties(g: &Grammar, text: &str, words: &[Word], cx: &LanguageContext, winner: &Parse, reading: &Reading, message: &Message) {
    // a diagnostic: it spends none of the turn's account, so the reading taken is the same with or without a watch
    search::diagnostic(|| note_ties_in(g, text, words, cx, winner, reading, message));
}

fn note_ties_in(g: &Grammar, text: &str, words: &[Word], cx: &LanguageContext, winner: &Parse, reading: &Reading, message: &Message) {
    let out = run_alternatives(g, text, words);
    let (mut alts, _) = collect(g, &out.parses, words, text, cx, true);
    let row = |c: &grammar::Construction| c.semantics.iter().any(|line| line.starts_with("meaning") && !line.split_whitespace().any(|w| w == "clause"));
    let named = row(&g.constructions()[winner.construction]);
    // a construction written for the very words and a clause of any verb do not put each other in doubt, nor does the same
    // meaning said in another form
    alts.retain(|alt| {
        let other_kind = g.constructions().iter().any(|c| c.name == alt.construction && row(c) != named);
        alt.cost == winner.penalty && (alt.message == *message || !other_kind && !restated(message, &alt.message))
    });
    if !alts.iter().any(|alt| alt.message == *message) {
        let construction = g.constructions()[winner.construction].name.clone();
        let first = Alt { construction, cost: winner.penalty, span: span_of(winner, words, text), reading: reading.clone(), message: message.clone() };
        alts.insert(0, first);
    }
    if let Some(tie) = tie_of(text, alts) {
        note(Note::Tie(tie));
    }
}

/// Whether another reading says only what the one taken says: the question turned round ("Who is Kana?": who is Kana, Kana is
/// who), the intention beside the deed to come, and the bare statement beside the act it is made for (a promise, an offer).
fn restated(taken: &Message, other: &Message) -> bool {
    // "Where is Ember Plow?": the two words of one name are not two names
    if other.names.len() > 1 && taken.names.contains(&other.names.join(" ")) {
        return true;
    }
    // "Wait.": to wait is to stay where one is
    let event = |m: &Message| match m.nodes.first() {
        Some(Node::Ev { concept, .. }) => mcl::legend::name_of(*concept),
        _ => "",
    };
    if taken.act == other.act && matches!((event(taken), event(other)), ("Wait", "Stay") | ("Stay", "Wait")) {
        return true;
    }
    let mut plain = other.clone();
    if let Some(Node::Ev { roles, .. }) = plain.nodes.first_mut() {
        let asked = |id: &mcl::NodeId| other.nodes.get(usize::from(id.0)) == Some(&Node::En(mcl::Ent::Asked));
        let at = |r: mcl::Role| roles.iter().position(|(x, _)| *x == r);
        if let (Some(t), Some(q)) = (at(mcl::Role::Theme), at(mcl::Role::Quality)) {
            if asked(&roles[t].1) {
                (roles[t].1, roles[q].1) = (roles[q].1, roles[t].1);
            }
        }
    }
    if let Some(Node::Ev { attrs, .. }) = plain.nodes.first_mut() {
        if attrs.modality == mcl::Modality::Intend {
            attrs.modality = mcl::Modality::None;
        }
    }
    if plain.act == mcl::Act::Assert && matches!(taken.act, mcl::Act::Promise | mcl::Act::Offer | mcl::Act::Refuse) {
        plain.act = taken.act;
    }
    let (plain, taken) = (named(plain), &named(taken.clone()));
    let whole = |m: Message| super::defaults::fill(m).canonical();
    whole(plain) == whole(taken.clone())
}

/// "My name is Ada." as "I am Ada." says it: the one who has the name, and the name.
fn named(mut m: Message) -> Message {
    let node = |id: mcl::NodeId| m.nodes.get(usize::from(id.0));
    let Some(Node::Ev { concept, roles, .. }) = m.nodes.first() else { return m };
    let at = |r: mcl::Role| roles.iter().find(|(x, _)| *x == r).map(|(_, id)| *id);
    let (Some(t), Some(q)) = (at(mcl::Role::Theme), at(mcl::Role::Quality)) else { return m };
    let of_whom = match node(t) {
        Some(Node::En(mcl::Ent::Desc { concept, of: Some(w), .. })) if mcl::legend::name_of(*concept) == "Name" => *w,
        _ => return m,
    };
    let (true, Some(have)) = (mcl::legend::name_of(*concept) == "Be" && roles.len() == 2, mcl::legend::concept("Have")) else { return m };
    let (Some(who), Some(name)) = (node(of_whom).cloned(), node(q).cloned()) else { return m };
    if let Some(Node::Ev { concept, roles, .. }) = m.nodes.first_mut() {
        *concept = have;
        *roles = vec![(mcl::Role::Agent, mcl::NodeId(1)), (mcl::Role::Theme, mcl::NodeId(2))];
    }
    m.nodes.truncate(1);
    m.nodes.extend([who, name]);
    m
}

/// The tie of readings given at one cost: equal messages are one reading, and none stands for another. None when one
/// reading is left.
pub(in crate::english) fn tie_of(line: &str, alts: Vec<Alt>) -> Option<Tie> {
    let mut distinct: Vec<Alt> = Vec::new();
    for alt in alts {
        if !distinct.iter().any(|known| known.message == alt.message) {
            distinct.push(alt);
        }
    }
    if distinct.len() < 2 {
        return None;
    }
    let mut touches: Vec<Touch> = distinct[1..].iter().flat_map(|alt| touched(&distinct[0].message, &alt.message)).collect();
    touches.sort();
    touches.dedup();
    Some(Tie { line: line.to_string(), alts: distinct, touches })
}
