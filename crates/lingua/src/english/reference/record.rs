//! What an utterance leaves behind: the records a later pronoun or a part of a sentence points back to.

use super::*;

pub(super) fn mention(kind: Kind, concept: Concept) -> Mention {
    Mention { kind, concept, name: None, id: None, coins: None, plural: false, said: None, quality: None, ago: 0 }
}

fn collect_clause_mentions(c: &Content, out: &mut Vec<Mention>) {
    if super::speech::stated_age(c).is_some() {
        return;
    }
    let start = out.len();
    let priced = matches!(c.pred, Concept::Cost | Concept::Sell | Concept::Buy);
    // "The apple is red.": the quality is said of the subject, the agent or, with no agent, the thing
    let described = if c.pred == Concept::Be && !c.neg && c.quality.is_some() {
        if matches!(c.agent, Arg::Thing { .. }) {
            Some(0)
        } else if c.agent == Arg::None && matches!(c.thing, Arg::Thing { .. }) {
            Some(2)
        } else {
            None
        }
    } else {
        None
    };
    for (slot, arg) in [(0, &c.agent), (1, &c.patient), (2, &c.thing), (3, &c.place), (4, &c.owner)] {
        match arg {
            Arg::Name(n) => {
                let mut m = if slot == 3 && !matches!(c.pred, Concept::Go | Concept::Come) {
                    mention(Kind::Place, Concept::Place)
                } else {
                    mention(Kind::Person, Concept::Man)
                };
                m.name = Some(n.clone());
                if !out.iter().any(|o| same(o, &m)) {
                    out.push(m);
                }
            }
            // "anybody", "something": nothing is named, so what was spoken of before stays
            Arg::Thing { concept: Concept::Person | Concept::Thing, det: Det::Open, referent: None } => {}
            // a time, a length of time or a property of something else is nothing a pronoun points at
            Arg::Thing { concept, .. } if !pointable(*concept) => {}
            Arg::Thing { concept, det, referent } => {
                let kind = if is_person_concept(*concept) || *concept == Concept::Person {
                    Kind::Person
                } else if slot == 3 || is_place_concept(*concept) {
                    Kind::Place
                } else {
                    Kind::Thing
                };
                let mut m = mention(kind, *concept);
                m.id = *referent;
                m.plural = kind == Kind::Thing
                    && (c.qty.is_some_and(|q| q > 1) || (*det == Det::Bare && !super::lexicon::entry(*concept).mass));
                if priced && kind == Kind::Thing {
                    m.coins = c.coins;
                }
                if kind == Kind::Thing && described == Some(slot) {
                    m.quality = c.quality;
                }
                if !out.iter().any(|o| same(o, &m)) {
                    out.push(m);
                }
            }
            _ => {}
        }
    }
    // Copular identification ("Hera is the farmer.", "The farmer is Hera.") names one person, not two.
    if c.link.is_none() && matches!(c.pred, Concept::Be | Concept::Name) {
        let added = &out[start..];
        let persons: Vec<usize> = added
            .iter()
            .enumerate()
            .filter(|(_, m)| m.kind == Kind::Person)
            .map(|(i, _)| start + i)
            .collect();
        if let [i, j] = persons.as_slice() {
            let (a, b) = (&out[*i], &out[*j]);
            if (a.name.is_some() && b.name.is_none() && b.concept != Concept::Man)
                || (b.name.is_some() && a.name.is_none() && a.concept != Concept::Man)
            {
                let concept = if a.name.is_none() { a.concept } else { b.concept };
                let name = a.name.clone().or_else(|| b.name.clone());
                let id = a.id.or(b.id);
                out.remove(*j);
                out[*i].concept = concept;
                out[*i].name = name;
                out[*i].id = id;
            }
        }
    }
    if let (Some(coins), false) = (c.coins, out[start..].iter().any(|m| m.coins.is_some())) {
        let mut m = mention(Kind::Price, Concept::Cost);
        m.coins = Some(coins);
        out.push(m);
    }
    if let Some(link) = &c.link {
        for other in &link.others {
            collect_clause_mentions(other, out);
        }
    }
}

/// The things a message lists ("I sell bread and grain."), in the order said: the clause of a plan keeps only the first of them.
fn listed(c: &Content) -> Vec<Mention> {
    use crate::mcl::{Ent, Message, Node, NodeId, Op, Role};
    fn walk(m: &Message, id: NodeId, left: u8, out: &mut Vec<Mention>) {
        let (Some(node), Some(left)) = (m.nodes.get(usize::from(id.0)), left.checked_sub(1)) else { return };
        match node {
            Node::Op { op: Op::And, args } => args.iter().for_each(|a| walk(m, *a, left, out)),
            Node::Ev { roles, .. } => roles.iter().filter(|(r, _)| matches!(r, Role::Theme | Role::Patient)).for_each(|(_, a)| walk(m, *a, left, out)),
            Node::En(Ent::Desc { concept, count, given, .. }) => {
                let Some(concept) = crate::concepts::from_mcl(*concept).filter(|c| !is_person_concept(*c) && !is_place_concept(*c) && pointable(*c) && *c != Concept::Person) else { return };
                let mut thing = mention(Kind::Thing, concept);
                thing.plural = count.map_or(!*given && !super::lexicon::entry(concept).mass, |n| n > 1);
                out.push(thing);
            }
            _ => {}
        }
    }
    let mut out = Vec::new();
    if let Some(m) = c.frame.as_ref().and_then(|f| f.message.as_deref()) {
        walk(m, NodeId(0), 4, &mut out);
    }
    if out.len() > 1 { out } else { Vec::new() }
}

/// The records an utterance makes, in the order of its roles.
pub fn mentions_of(u: &Utterance) -> Vec<Mention> {
    let mut out = Vec::new();
    if u.act == Act::Refuse || u.content.as_ref().is_some_and(|c| c.neg && u.act == Act::Assert) {
        let mut m = mention(Kind::Refusal, u.content.as_ref().map_or(Concept::Do, |c| c.pred));
        m.said = Some(Box::new(u.clone()));
        out.push(m);
    }
    if let Some(c) = &u.content {
        collect_clause_mentions(c, &mut out);
        for m in listed(c) {
            if !out.iter().any(|o| same(o, &m)) {
                out.push(m);
            }
        }
    }
    out
}

pub(super) fn same(a: &Mention, b: &Mention) -> bool {
    if a.kind != b.kind || matches!(a.kind, Kind::Refusal | Kind::Asked | Kind::Price) {
        return false;
    }
    // one place of the world is one however it was named ("the inn", "The Ember Plow")
    if a.kind == Kind::Place && b.kind == Kind::Place && a.id.is_some() && a.id == b.id {
        return true;
    }
    let ids_ok = a.id == b.id || a.id.is_none() || b.id.is_none();
    if !ids_ok || a.concept != b.concept {
        return false;
    }
    // two things of one concept that were told apart by different qualities, and not known to be one by id, are two
    if a.kind == Kind::Thing && a.quality.is_some() && b.quality.is_some() && a.quality != b.quality && !(a.id.is_some() && a.id == b.id) {
        return false;
    }
    if a.name == b.name {
        return true;
    }
    // "the smith" and the smith who was named, "the inn" and the inn that was named
    let named_once = a.name.is_none() || b.name.is_none();
    named_once && (a.kind == Kind::Person && a.concept != Concept::Man || a.kind == Kind::Place && a.concept != Concept::Place)
}

/// One record of two of the same: the newer keeps what it says and takes the rest from the older.
fn joined(mut newer: Mention, older: &Mention) -> Mention {
    newer.coins = newer.coins.or(older.coins);
    newer.id = newer.id.or(older.id);
    newer.name = newer.name.or_else(|| older.name.clone());
    newer.plural |= older.plural;
    newer.quality = newer.quality.or(older.quality);
    newer
}

/// A record whose name is that of a place or a thing that stands by is a record of it: a clause keeps "The Ember Plow" as a
/// name only, and does not say that it is the inn.
pub(super) fn by_name(mut m: Mention, cx: &LanguageContext) -> Mention {
    let known = m.name.as_deref().and_then(|n| cx.referents.iter().rev().find(|r| !r.person && r.name.as_deref().is_some_and(|x| x.eq_ignore_ascii_case(n))));
    if let Some(r) = known {
        m.kind = if is_place_concept(r.concept) { Kind::Place } else { Kind::Thing };
        (m.concept, m.id) = (r.concept, Some(r.id));
    }
    m
}

/// The records of the talk, newest first, each thing, place and person once.
pub(super) fn known(cx: &LanguageContext) -> Vec<Mention> {
    let mut out: Vec<Mention> = Vec::new();
    for m in &cx.mentions {
        let m = by_name(m.clone(), cx);
        match out.iter().position(|o| same(o, &m)) {
            Some(at) => out[at] = joined(out[at].clone(), &m),
            None => out.push(m),
        }
    }
    out
}

/// Whether an utterance is a question or a request, which a later "And a candle." goes on from.
fn asks(u: &Utterance) -> bool {
    u.content.as_ref().is_some_and(|c| {
        !c.neg
            && match u.act {
                Act::AskIf | Act::AskWh(_) | Act::Request => true,
                Act::Promise => matches!(c.pred, Concept::Take | Concept::Buy),
                Act::Assert => c.pred == Concept::Want,
                _ => false,
            }
    })
}

/// Puts the records of one line at the front in their order; one mentioned again moves up and keeps what it had.
fn put_first(records: &mut Vec<Mention>, found: Vec<Mention>) {
    for mut m in found.into_iter().rev() {
        if let Some(at) = records.iter().position(|o| same(o, &m)) {
            m = joined(m, &records.remove(at));
        }
        records.insert(0, m);
    }
}

/// Lets the oldest records go; the kept question is not one of them.
fn cap(records: &mut Vec<Mention>) {
    while records.len() > KEEP {
        let Some(at) = records.iter().rposition(|r| r.kind != Kind::Asked) else { return };
        records.remove(at);
    }
}

/// Adds what the utterance mentions to the records, newest first: a thing mentioned again moves to
/// the front and keeps the price it had when the new mention gives none. Every other record is one line older. The last
/// question or request is kept whole at the end.
pub fn note(records: &mut Vec<Mention>, u: &Utterance) {
    for r in records.iter_mut() {
        r.ago = r.ago.saturating_add(1);
    }
    put_first(records, mentions_of(u));
    let kept = if asks(u) {
        records.retain(|r| r.kind != Kind::Asked);
        let mut m = mention(Kind::Asked, u.content.as_ref().map_or(Concept::Do, |c| c.pred));
        m.said = Some(Box::new(u.clone()));
        Some(m)
    } else {
        records.iter().position(|r| r.kind == Kind::Asked).map(|at| records.remove(at))
    };
    records.truncate(KEEP - usize::from(kept.is_some()));
    records.extend(kept);
}

/// Records the people a heard line names, by full or first name ("Elna's" too): `people` are those who can be named, by id
/// and name. A first name several bear is recorded without an id. A named person is the newest record.
pub fn note_people(records: &mut Vec<Mention>, line: &str, people: &[(u32, &str)]) {
    let words = crate::english::token::tokenize(line);
    let said = |name: &[&str]| !name.is_empty() && words.windows(name.len()).any(|w| w.iter().zip(name).all(|(t, n)| t.t.eq_ignore_ascii_case(n)));
    let first = |name: &str| name.split_whitespace().next().map(str::to_string);
    let whole: Vec<u32> = people.iter().filter(|(_, n)| n.contains(' ') && said(&n.split_whitespace().collect::<Vec<_>>())).map(|p| p.0).collect();
    for &(id, name) in people {
        let Some(called) = first(name).filter(|f| said(&[f.as_str()])) else { continue };
        let bearers: Vec<u32> = people.iter().filter(|(_, n)| first(n).is_some_and(|f| f.eq_ignore_ascii_case(&called))).map(|p| p.0).collect();
        // a full name picks its bearer out of those who share the first
        let picked = bearers.iter().copied().find(|b| whole.contains(b));
        if picked.is_some_and(|p| p != id) {
            continue;
        }
        let known = (picked.is_some() || bearers.len() == 1).then_some(id);
        let named = |m: &Mention| {
            m.kind == Kind::Person && (known.is_some() && m.id == known
                || m.name.as_deref().and_then(first).is_some_and(|f| f.eq_ignore_ascii_case(&called)) && (known.is_none() || m.id.is_none()))
        };
        let at = records.iter().position(named);
        let mut record = match at {
            Some(i) => records.remove(i),
            None => {
                let mut m = mention(Kind::Person, Concept::Man);
                m.name = Some(called.clone());
                m
            }
        };
        record.id = known.or(record.id);
        // one the line's reading has already noted keeps its place among the line's records
        let here = at.filter(|_| record.ago == 0).unwrap_or(0);
        record.ago = 0;
        records.insert(here.min(records.len()), record);
    }
    cap(records);
}

/// Records what one sentence of a line leaves for the ones after it: what its readings mention, the people it names and, for
/// a sentence with no clause read ("Back to the shrine."), the things and people its noun groups and names say.
pub fn note_sentence(cx: &mut LanguageContext, sentence: &str, readings: &[crate::speech_plan::Reading]) {
    for r in readings {
        note(&mut cx.mentions, &r.utt);
    }
    let people: Vec<(u32, &str)> = cx.referents.iter().filter(|r| r.person).filter_map(|r| Some((r.id, r.name.as_deref()?))).collect();
    note_people(&mut cx.mentions, sentence, &people);
    if readings.iter().any(|r| r.utt.content.is_some()) {
        return;
    }
    let mut found = Vec::new();
    // the two who talk are not spoken of, and a resident's name is recorded above, whole
    let taken: Vec<&str> = [&cx.speaker_name, &cx.addressee_name].into_iter().flatten().map(String::as_str).chain(people.iter().map(|p| p.1))
        .flat_map(str::split_whitespace).collect();
    for arg in crate::english::named_things(sentence, cx) {
        if matches!(&arg, Arg::Name(n) if taken.iter().any(|t| t.eq_ignore_ascii_case(n))) {
            continue;
        }
        let mut c = Content::new(Concept::Thing);
        c.thing = arg;
        collect_clause_mentions(&c, &mut found);
    }
    put_first(&mut cx.mentions, found);
    cap(&mut cx.mentions);
}
