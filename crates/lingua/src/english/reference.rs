//! Reference to the context (packet 5L5): what was mentioned becomes records, and the reader
//! resolves what points back to them.
//!
//! [`note`] turns an utterance into [`Mention`] records, newest first: the people it names, the
//! things it speaks of with the price said of them, and a refusal as a whole. The reader's
//! [`resolve`] and [`fill`] read the follow-ups of a conversation against those records and the
//! last line:
//!
//! * "And you?" is the last question asked of the speaker, turned to the listener;
//! * "Why not?" asks the reason of the last refusal;
//! * "the cheaper one", "the other one", "the first one" pick one of the things mentioned;
//! * "it", "he", "she", "they" left unresolved by the parser take the newest record that fits;
//! * "How much?" after a mention of goods asks the price of those goods;
//! * "About the bread you asked, ...", "Back to the price -" point back to an earlier question ([`back_reference`]).
//!
//! Nothing is guessed: with no record, or two that fit equally, the reading keeps the pronoun
//! (`Arg::Third`) or marks the line `ambiguous_ref`, and the repair question "Which one do you
//! mean?" is asked.

use super::*;

mod back;
pub use self::back::{back_reference, Asker, BackReference};
mod chart;
mod repair;
pub use self::repair::{repair_request, RepairRequest};
mod resolve;
pub use self::resolve::resolve;
pub use self::resolve::fill;
pub use self::resolve::needs_mentions;
pub(super) use self::resolve::{replace_third, wants_place};

pub use crate::mentions::{Kind, Mention, KEEP};

fn mention(kind: Kind, concept: Concept) -> Mention {
    Mention { kind, concept, name: None, id: None, coins: None, plural: false, said: None, quality: None, ago: 0 }
}

fn is_person_concept(c: Concept) -> bool {
    super::lexicon::is_person(c) && c != Concept::Person
}

pub(super) fn is_place_concept(c: Concept) -> bool {
    c != Concept::Place
        && matches!(crate::mcl::legend::get(c.mcl()).map(|e| e.class), Some(crate::mcl::legend::Class::Place))
}

/// A trade ("a keeper"): who has one also has the work of it, which "it" may stand for.
fn is_trade(c: Concept) -> bool {
    matches!(crate::mcl::legend::get(c.mcl()).map(|e| e.class), Some(crate::mcl::legend::Class::Trade))
}

/// A property of something else, no thing of its own that a later "it" stands for: "What is your name?", "How much does it pay?".
fn is_property(c: Concept) -> bool {
    matches!(c, Concept::Name | Concept::Price | Concept::Reward | Concept::Distance)
}

fn is_time_concept(c: Concept) -> bool {
    matches!(crate::mcl::legend::get(c.mcl()).map(|e| e.class), Some(crate::mcl::legend::Class::Time))
        || matches!(
            c,
            Concept::Day
                | Concept::Tomorrow
                | Concept::Today
                | Concept::Yesterday
                | Concept::Morning
                | Concept::Evening
                | Concept::Night
                | Concept::Week
                | Concept::Year
                | Concept::Noon
                | Concept::Afternoon
                | Concept::Earlier
        )
}

fn kind_of_arg(a: &Arg) -> Option<Kind> {
    match a {
        Arg::Name(_) => Some(Kind::Person),
        Arg::Thing { concept, .. } => {
            if is_person_concept(*concept) {
                Some(Kind::Person)
            } else if is_place_concept(*concept) {
                Some(Kind::Place)
            } else if *concept != Concept::Coin && !is_time_concept(*concept) {
                Some(Kind::Thing)
            } else {
                None
            }
        }
        _ => None,
    }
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
            Arg::Thing { concept, det, referent } => {
                let kind = if is_person_concept(*concept) {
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
                let Some(concept) = crate::concepts::from_mcl(*concept).filter(|c| !is_person_concept(*c) && !is_place_concept(*c)) else { return };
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

fn same(a: &Mention, b: &Mention) -> bool {
    if a.kind != b.kind || a.kind == Kind::Refusal || a.kind == Kind::Price {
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
fn by_name(mut m: Mention, cx: &LanguageContext) -> Mention {
    let known = m.name.as_deref().and_then(|n| cx.referents.iter().rev().find(|r| !r.person && r.name.as_deref().is_some_and(|x| x.eq_ignore_ascii_case(n))));
    if let Some(r) = known {
        m.kind = if is_place_concept(r.concept) { Kind::Place } else { Kind::Thing };
        (m.concept, m.id) = (r.concept, Some(r.id));
    }
    m
}

/// The records of the talk, newest first, each thing, place and person once.
fn known(cx: &LanguageContext) -> Vec<Mention> {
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

/// Adds what the utterance mentions to the records, newest first: a thing mentioned again moves to
/// the front and keeps the price it had when the new mention gives none. Every other record is one line older.
pub fn note(records: &mut Vec<Mention>, u: &Utterance) {
    for r in records.iter_mut() {
        r.ago = r.ago.saturating_add(1);
    }
    for mut m in mentions_of(u).into_iter().rev() {
        if let Some(at) = records.iter().position(|o| same(o, &m)) {
            m = joined(m, &records.remove(at));
        }
        records.insert(0, m);
    }
    records.truncate(KEEP);
}

fn lower_words(text: &str) -> Vec<String> {
    text.split(|c: char| !(c.is_alphanumeric() || c == '\''))
        .filter(|w| !w.is_empty())
        .map(|w| w.to_lowercase())
        .collect()
}

fn reading(act: Act, content: Option<Content>, confidence: u8) -> Analysis {
    let r = Reading { utt: Utterance { act, content, cue: None }, confidence, certainty: Certainty::Sure };
    Analysis {
        class_only: Vec::new(),
        readings: vec![r.clone()],
        unknown: Vec::new(),
        missing: Vec::new(),
        unsupported: None,
        ambiguous_ref: false,
        sentences: vec![r],
        alternatives: Vec::new(),
        seq: Default::default(),
        marks: Vec::new(),
    }
}

/// The question last asked, with its content, from the last line.
fn last_question(cx: &LanguageContext) -> Option<(Act, Content)> {
    let u = cx.last.as_ref()?;
    matches!(u.act, Act::AskIf | Act::AskWh(_)).then_some(())?;
    Some((u.act, borrowed(u.content.clone()?)))
}

/// The last refusal: the line before, or the newest one recorded.
fn last_refusal(cx: &LanguageContext) -> Option<Utterance> {
    if let Some(u) = cx.last.as_ref().filter(|u| u.act == Act::Refuse || u.content.as_ref().is_some_and(|c| c.neg && u.act == Act::Assert)) {
        return Some(u.clone());
    }
    cx.mentions.iter().find(|m| m.kind == Kind::Refusal).and_then(|m| m.said.as_deref().cloned())
}

/// The content of an earlier line taken for a new one: the message it carried says the earlier act, so it stays behind.
fn borrowed(mut c: Content) -> Content {
    if let Some(f) = c.frame.as_mut() {
        f.message = None;
    }
    c
}

/// What the second person of a question asked of the speaker becomes, turned to the listener: the
/// same question; the first person of the old line, who was the asker, is the listener now.
fn turned(c: &Content) -> Content {
    let swap = |a: &Arg| match a {
        Arg::Speaker => Arg::Addressee,
        a => a.clone(),
    };
    let mut k = c.clone();
    k.agent = swap(&c.agent);
    k.patient = swap(&c.patient);
    k.thing = swap(&c.thing);
    k.owner = swap(&c.owner);
    k
}

/// A noun-less comparison word and what it picks among the things mentioned.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Pick {
    Cheapest,
    Dearest,
    Other,
    First,
    Second,
    Last,
}

fn pick_of(w: &str) -> Option<Pick> {
    Some(match w {
        "cheaper" | "cheapest" => Pick::Cheapest,
        "dearer" | "pricier" | "dearest" | "priciest" => Pick::Dearest,
        "other" | "another" => Pick::Other,
        "first" => Pick::First,
        "second" => Pick::Second,
        "last" => Pick::Last,
        _ => return None,
    })
}

/// The span of words "the cheaper one", "the other one", "the more expensive one" ... in a line:
/// the index of "the", the index after the span, the pick.
fn comparison(w: &[String]) -> Option<(usize, usize, Pick)> {
    for i in 0..w.len() {
        let article = w[i].as_str();
        if !matches!(article, "the" | "that" | "this" | "a" | "an") {
            continue;
        }
        let mut j = i + 1;
        let pick = if w.get(j).is_some_and(|x| x == "more") && w.get(j + 1).is_some_and(|x| matches!(x.as_str(), "expensive" | "costly")) {
            j += 2;
            Pick::Dearest
        } else if w.get(j).is_some_and(|x| x == "less") && w.get(j + 1).is_some_and(|x| x == "expensive") {
            j += 2;
            Pick::Cheapest
        } else if let Some(p) = w.get(j).and_then(|x| pick_of(x)) {
            j += 1;
            p
        } else {
            continue;
        };
        // "a"/"an" only with a price word: "a cheaper one", never "a first one" or "a other one"
        if matches!(article, "a" | "an") && !matches!(pick, Pick::Cheapest | Pick::Dearest) {
            continue;
        }
        if w.get(j).is_some_and(|x| x == "one" || x == "ones") {
            return Some((i, j + 1, pick));
        }
        // "I want the cheapest.": a price word with no noun after it
        if matches!(pick, Pick::Cheapest | Pick::Dearest) && w.get(j).is_none_or(|x| matches!(x.as_str(), "please" | "then" | "instead")) {
            return Some((i, j, pick));
        }
    }
    None
}

/// The things mentioned, one for each referent or concept: those of the oldest line first, those of one line in the order said.
fn things(cx: &LanguageContext) -> Vec<&Mention> {
    let mut v: Vec<&Mention> = Vec::new();
    for m in cx.mentions.iter().filter(|m| m.kind == Kind::Thing) {
        if !v.iter().any(|o| o.concept == m.concept && (o.id == m.id || o.id.is_none() || m.id.is_none())) {
            v.push(m);
        }
    }
    v.sort_by_key(|m| std::cmp::Reverse(m.ago));
    v
}

/// What a pick chooses among the things: the one, or none (nothing mentioned) or `Err` for a tie.
fn choose(set: &[&Mention], pick: Pick) -> Result<Option<Mention>, ()> {
    match pick {
        Pick::Cheapest | Pick::Dearest => {
            let priced: Vec<&&Mention> = set.iter().filter(|m| m.coins.is_some()).collect();
            if priced.len() < 2 {
                // a set without prices to compare is no ground to choose
                return Ok(None);
            }
            let want = if pick == Pick::Cheapest { priced.iter().map(|m| m.coins).min().flatten() } else { priced.iter().map(|m| m.coins).max().flatten() };
            let best: Vec<&&&Mention> = priced.iter().filter(|m| m.coins == want).collect();
            if best.len() == 1 { Ok(Some((***best[0]).clone())) } else { Err(()) }
        }
        Pick::Other => match set.len() {
            // the newest is the one in hand; the other is the one before it
            2 => Ok(Some(set[0].clone())),
            0 | 1 => Ok(None),
            _ => Err(()),
        },
        Pick::First => Ok(if set.len() > 1 { set.first().map(|m| (*m).clone()) } else { None }),
        Pick::Second => Ok(set.get(1).map(|m| (*m).clone())),
        Pick::Last => Ok(if set.len() > 1 { set.last().map(|m| (*m).clone()) } else { None }),
    }
}

/// The things spoken of as arguments, the newest first (for a pronoun that two of them fit).
pub(super) fn candidates(cx: &LanguageContext) -> Vec<Arg> {
    things(cx).into_iter().rev().map(thing_arg).collect()
}

fn thing_arg(m: &Mention) -> Arg {
    if let Some(n) = &m.name {
        return Arg::Name(n.clone());
    }
    Arg::Thing { concept: m.concept, det: Det::The, referent: m.id }
}

fn thing_arg_in(m: &Mention, cx: &LanguageContext) -> Arg {
    if let Some(n) = &m.name {
        return Arg::Name(n.clone());
    }
    let id = m.id.or_else(|| {
        cx.referents.iter().rev().find(|r| !r.person && r.concept == m.concept).map(|r| r.id)
    });
    Arg::Thing { concept: m.concept, det: Det::The, referent: id }
}

fn person_arg_in(m: &Mention, cx: &LanguageContext) -> Arg {
    if let Some(n) = &m.name {
        return Arg::Name(n.clone());
    }
    let id = m.id.or_else(|| {
        cx.referents.iter().rev().find(|r| r.person && r.concept == m.concept).map(|r| r.id)
    });
    Arg::Thing { concept: m.concept, det: Det::The, referent: id }
}

/// Distinct mentions matching `keep`, newest first, scored with integer salience and margin:
/// one candidate in focus wins, and the one of a later line wins over one of an earlier line; two
/// candidates of the same line return `ambiguous = true` so the reader asks rather than guessing.
fn pick_kind(cx: &LanguageContext, keep: impl Fn(&Mention) -> bool) -> (Option<Mention>, bool) {
    let all = known(cx);
    let cands: Vec<&Mention> = all.iter().filter(|m| keep(m)).collect();
    if let [] | [_] = cands.as_slice() {
        return (cands.first().map(|m| (*m).clone()), false);
    }
    let last_ms: Vec<Mention> = cx.last.as_ref().map(mentions_of).unwrap_or_default().into_iter().map(|m| by_name(m, cx)).collect();
    let denied_in_last = cx
        .last
        .as_ref()
        .and_then(|u| u.content.as_ref())
        .is_some_and(|c| c.neg && matches!(c.pred, Concept::Have | Concept::Sell));
    let has_priced_alt = |m: &Mention| {
        m.kind == Kind::Thing && cands.iter().any(|o| !same(o, m) && o.coins.is_some())
    };
    // Two or more candidates that are particular items of the world (each has its id: things delivered or seen) are all eligible
    // for a pronoun: neither the last line speaking of one of them nor its being newer chooses it (O01.07), so the reader asks which.
    let identified = cands.iter().filter(|m| m.id.is_some()).count() >= 2;
    let mut scored: Vec<(i32, usize, &Mention)> = cands
        .iter()
        .enumerate()
        .map(|(idx, &m)| {
            let item = identified && m.id.is_some() && m.kind == Kind::Thing;
            let lines = if item { 0 } else { i32::from(m.ago.min(4)) };
            let recency = 70i32 - (idx as i32 * 4) - lines * 15;
            let mentioned_last = !item && last_ms.iter().any(|lm| keep(lm) && same(lm, m));
            let in_last = if mentioned_last && denied_in_last && m.kind == Kind::Thing {
                if has_priced_alt(m) { -100 } else { 0 }
            } else if mentioned_last {
                40
            } else {
                0
            };
            (recency + in_last, idx, m)
        })
        .collect();
    scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    let margin = scored[0].0 - scored[1].0;
    (Some(scored[0].2.clone()), margin < 15)
}

fn price_followup(m: &Mention, amb: bool, cx: &LanguageContext) -> Analysis {
    let mut c = Content::new(Concept::Cost);
    c.thing = thing_arg_in(m, cx);
    let mut a = reading(Act::AskWh(Wh::HowMuch), Some(c), if amb { 60 } else { 85 });
    a.ambiguous_ref = amb;
    a
}

fn orig_words(text: &str) -> Vec<String> {
    super::token::tokenize(text)
        .into_iter()
        .filter(|t| matches!(t.k, super::token::TK::Word | super::token::TK::Num(_)))
        .map(|t| t.orig)
        .collect()
}

fn qud_noun_arg(span: &[String], cx: &LanguageContext) -> Option<Arg> {
    if span.is_empty() || span.len() > 2 {
        return None;
    }
    let lc: Vec<String> = span.iter().map(|s| s.to_lowercase()).collect();
    if lc.iter().any(|w| {
        matches!(
            w.as_str(),
            "i" | "me" | "you" | "he" | "him" | "she" | "her" | "it" | "we" | "us" | "they" | "them"
                | "this" | "that" | "these" | "those" | "here" | "there" | "one" | "ones"
        ) || super::lexicon::number_word(w).is_some()
            || w.chars().all(|c| c.is_ascii_digit())
    }) {
        return None;
    }
    if lc[0].ends_with("ing") && super::lexicon::lookup(&lc[0]).noun.is_none() {
        return None;
    }
    let arg = super::read::arg_of_text(span, cx)?;
    let kind = kind_of_arg(&arg)?;
    if let Arg::Thing { concept: Concept::Road, .. } = arg {
        let place_turn = cx.last.as_ref().and_then(|u| u.content.as_ref()).is_some_and(|c| {
            c.pred == Concept::Be && (c.place != Arg::None || matches!(kind_of_arg(&c.agent), Some(Kind::Place)))
        });
        if !place_turn {
            return None;
        }
    }
    let _ = kind;
    Some(arg)
}

#[cfg(test)]
mod focus_qud_tests;
