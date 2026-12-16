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
//! * "How much?" after a mention of goods asks the price of those goods.
//!
//! Nothing is guessed: with no record, or two that fit equally, the reading keeps the pronoun
//! (`Arg::Third`) or marks the line `ambiguous_ref`, and the repair question "Which one do you
//! mean?" is asked.

use super::*;

/// What a mention is of.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Person,
    Place,
    Thing,
    /// A sum said without a thing.
    Price,
    /// A refusal, kept whole in [`Mention::said`].
    Refusal,
}

/// One record of what was spoken of.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Mention {
    pub kind: Kind,
    pub concept: Concept,
    pub name: Option<String>,
    pub id: Option<u32>,
    /// The price said of the thing.
    pub coins: Option<u32>,
    /// More than one of it was spoken of.
    pub plural: bool,
    /// The utterance itself, for a refusal.
    pub said: Option<Box<Utterance>>,
}

/// How many records a context keeps.
pub const KEEP: usize = 12;

fn mention(kind: Kind, concept: Concept) -> Mention {
    Mention { kind, concept, name: None, id: None, coins: None, plural: false, said: None }
}

/// The records an utterance makes, in the order of its roles.
pub fn mentions_of(u: &Utterance) -> Vec<Mention> {
    let mut out = Vec::new();
    if u.act == Act::Refuse || u.content.as_ref().is_some_and(|c| c.neg && u.act == Act::Assert) {
        let mut m = mention(Kind::Refusal, u.content.as_ref().map_or(Concept::Do, |c| c.pred));
        m.said = Some(Box::new(u.clone()));
        out.push(m);
    }
    let Some(c) = &u.content else { return out };
    let priced = matches!(c.pred, Concept::Cost | Concept::Sell | Concept::Buy);
    for (slot, arg) in [(0, &c.agent), (1, &c.patient), (2, &c.thing), (3, &c.place), (4, &c.owner)] {
        match arg {
            Arg::Name(n) => {
                let mut m = mention(Kind::Person, Concept::Man);
                m.name = Some(n.clone());
                out.push(m);
            }
            Arg::Thing { concept, referent, .. } => {
                let kind = if slot == 3 { Kind::Place } else { Kind::Thing };
                let mut m = mention(kind, *concept);
                m.id = *referent;
                m.plural = c.qty.is_some_and(|q| q > 1) && slot != 3;
                if priced && slot != 3 {
                    m.coins = c.coins;
                }
                out.push(m);
            }
            _ => {}
        }
    }
    if let (Some(coins), false) = (c.coins, out.iter().any(|m| m.coins.is_some())) {
        let mut m = mention(Kind::Price, Concept::Cost);
        m.coins = Some(coins);
        out.push(m);
    }
    out
}

fn same(a: &Mention, b: &Mention) -> bool {
    a.kind == b.kind && a.concept == b.concept && a.name == b.name && (a.id == b.id || a.id.is_none() || b.id.is_none()) && a.kind != Kind::Refusal && a.kind != Kind::Price
}

/// Adds what the utterance mentions to the records, newest first: a thing mentioned again moves to
/// the front and keeps the price it had when the new mention gives none.
pub fn note(records: &mut Vec<Mention>, u: &Utterance) {
    for mut m in mentions_of(u).into_iter().rev() {
        if let Some(at) = records.iter().position(|o| same(o, &m)) {
            let old = records.remove(at);
            m.coins = m.coins.or(old.coins);
            m.id = m.id.or(old.id);
            m.plural |= old.plural;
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
    }
}

/// The question last asked, with its content, from the last line.
fn last_question(cx: &LanguageContext) -> Option<(Act, Content)> {
    let u = cx.last.as_ref()?;
    matches!(u.act, Act::AskIf | Act::AskWh(_)).then_some(())?;
    Some((u.act, u.content.clone()?))
}

/// The last refusal: the line before, or the newest one recorded.
fn last_refusal(cx: &LanguageContext) -> Option<Utterance> {
    if let Some(u) = cx.last.as_ref().filter(|u| u.act == Act::Refuse || u.content.as_ref().is_some_and(|c| c.neg && u.act == Act::Assert)) {
        return Some(u.clone());
    }
    cx.mentions.iter().find(|m| m.kind == Kind::Refusal).and_then(|m| m.said.as_deref().cloned())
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

/// The things mentioned, oldest first, one for each referent or concept.
fn things(cx: &LanguageContext) -> Vec<&Mention> {
    let mut v: Vec<&Mention> = Vec::new();
    for m in cx.mentions.iter().filter(|m| m.kind == Kind::Thing) {
        if !v.iter().any(|o| o.concept == m.concept && (o.id == m.id || o.id.is_none() || m.id.is_none())) {
            v.push(m);
        }
    }
    v.reverse();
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
    Arg::Thing { concept: m.concept, det: Det::The, referent: m.id }
}

/// The reading of a follow-up the parser would misread or not read, against the records: None when
/// the line is none of those. [`super::read::analyze`] asks first.
pub fn resolve(text: &str, cx: &LanguageContext) -> Option<Analysis> {
    let w = lower_words(text);
    let key = w.join(" ");
    match key.as_str() {
        // "And you?": the last question asked of the speaker, turned to the listener
        "and you" | "what about you" | "how about you" | "and yourself" => {
            let (act, c) = last_question(cx)?;
            return Some(reading(act, Some(turned(&c)), 85));
        }
        // "Why not?": the reason of the last refusal
        "why not" | "but why not" | "and why not" => {
            return Some(match last_refusal(cx) {
                Some(u) => reading(Act::AskWh(Wh::Why), u.content, 85),
                // nothing was refused: the bare "Why?" of the parser, which asks about the last claim
                None => super::read::base("Why?", cx),
            });
        }
        _ => {}
    }
    if let Some((from, to, pick)) = comparison(&w) {
        return Some(compare(&w, from, to, pick, cx));
    }
    None
}

/// A line with "the cheaper one": the phrase is replaced by "it", read with the thing it picks as
/// the only one spoken of; with no pick, "it" stays unresolved, and with a tie the line is marked
/// ambiguous.
fn compare(w: &[String], from: usize, to: usize, pick: Pick, cx: &LanguageContext) -> Analysis {
    let set = things(cx);
    let indefinite = matches!(w[from].as_str(), "a" | "an");
    let chosen = choose(&set, pick);
    // "is there a cheaper one" / "have you got a cheaper one": the same question in a shape the parser reads
    let (head, tail): (Vec<String>, &[String]) = if indefinite && w[..from].ends_with(&["is".to_string(), "there".to_string()]) {
        let lead = w[..from].len();
        (w[..lead - 2].iter().cloned().chain(["do", "you", "have"].map(String::from)).collect(), &w[to..])
    } else {
        (w[..from].to_vec(), &w[to..])
    };
    // the indefinite asks whether another of the thing in hand exists: with no pick to compare, the newest thing
    let chosen = if indefinite && matches!(chosen, Ok(None)) { set.last().map(|m| Ok(Some((*m).clone()))).unwrap_or(Ok(None)) } else { chosen };
    let mut words: Vec<String> = head;
    words.push("it".into());
    words.extend(tail.iter().cloned());
    let line = words.join(" ");
    let mut c2 = cx.clone();
    c2.last = None;
    c2.referents.clear();
    c2.mentions.clear();
    let mut ambiguous = false;
    match &chosen {
        Ok(Some(m)) => {
            if let Some(id) = m.id {
                c2.referents.push(Referent { id, concept: m.concept, person: false, name: None });
            } else {
                // a thing named but without an id: the line is read of its concept
                c2.mentions.push(m.clone());
            }
        }
        Ok(None) => {}
        Err(()) => ambiguous = true,
    }
    let mut a = super::read::base(&line, &c2);
    if ambiguous {
        a.ambiguous_ref = true;
        // two fit: the newest is taken, with less confidence, and the repair asks which
        if let Some(m) = set.last() {
            let arg = thing_arg(m);
            for r in a.readings.iter_mut().chain(a.sentences.iter_mut()) {
                replace_third(&mut r.utt, 2, &arg);
                r.confidence = r.confidence.min(60);
            }
        }
    }
    fill(&mut a, &c2);
    a
}

fn each_arg(c: &mut Content, f: &mut dyn FnMut(&mut Arg)) {
    for a in [&mut c.agent, &mut c.patient, &mut c.thing, &mut c.owner, &mut c.place] {
        f(a);
    }
}

fn replace_third(u: &mut Utterance, n: u8, with: &Arg) {
    if let Some(c) = &mut u.content {
        each_arg(c, &mut |a| {
            if *a == Arg::Third(n) {
                *a = with.clone();
            }
        });
    }
}

/// Resolves what the parser left as a pronoun or a bare price question, from the records: "it" is
/// the newest thing, "he" and "she" the newest person, "they" the newest plural thing, and "How
/// much?" asks the price of the newest thing. A pronoun with no record stays. Never replaces
/// what the parser resolved.
pub fn fill(a: &mut Analysis, cx: &LanguageContext) {
    if cx.mentions.is_empty() {
        return;
    }
    // "it" with two things spoken of is the one the last line was about, else the newest, and asked
    let set = things(cx);
    let from_last = cx.last.as_ref().and_then(|u| u.content.as_ref()).and_then(|c| match &c.thing {
        Arg::Thing { concept, .. } => Some(*concept),
        _ => None,
    });
    let mut unsure = false;
    let thing = if set.len() > 1 {
        let hit: Vec<&&Mention> = set.iter().filter(|m| Some(m.concept) == from_last).collect();
        if hit.len() == 1 {
            Some(*hit[0])
        } else {
            unsure = true;
            set.last().copied()
        }
    } else {
        set.last().copied()
    };
    let person = cx.mentions.iter().find(|m| m.kind == Kind::Person);
    let plural = cx.mentions.iter().find(|m| m.kind == Kind::Thing && m.plural);
    let fix = |u: &mut Utterance| {
        let act = u.act;
        let Some(c) = &mut u.content else { return };
        // "How much?" after goods
        if act == Act::AskWh(Wh::HowMuch) && c.pred == Concept::Cost && c.thing == Arg::None {
            if let Some(m) = thing {
                c.thing = thing_arg(m);
            }
        }
        let expletive = super::read::expletive_it(act, c);
        each_arg(c, &mut |x| match x {
            Arg::Third(2) if !expletive => {
                if let Some(m) = thing {
                    *x = thing_arg(m);
                }
            }
            Arg::Third(0 | 1) => {
                if let Some(Mention { name: Some(n), .. }) = person {
                    *x = Arg::Name(n.clone());
                }
            }
            Arg::Third(3) => {
                if let Some(m) = plural {
                    *x = thing_arg(m);
                }
            }
            _ => {}
        });
    };
    let before = a.readings.first().and_then(|r| r.utt.content.clone());
    for r in a.readings.iter_mut().chain(a.sentences.iter_mut()).chain(a.alternatives.iter_mut()) {
        fix(&mut r.utt);
    }
    // the doubt counts only if "it" was one of what was filled
    if unsure && a.readings.first().and_then(|r| r.utt.content.clone()) != before {
        a.ambiguous_ref = true;
    }
}
