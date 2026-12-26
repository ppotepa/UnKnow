//! What a pronoun of a line points at, for the lines the constructions read. A construction reads the pronoun itself and leaves
//! it open; the talk settles it here in one way for all of them, as the older reader does, so that two things that fit are asked
//! about and never taken by chance.

use super::super::reference::replace_third;
use super::super::Referent;
use super::token::tokenize;
use super::{Act, Analysis, Arg, Concept, Content, Det, LanguageContext, Time, Utterance, Wh};
use std::borrow::Cow;

/// Which third person a pronoun is, in the numbers of [`Arg::Third`], and whether it is the doer's form.
fn third(w: &str) -> Option<(u8, bool)> {
    Some(match w {
        "he" => (0, true),
        "she" => (1, true),
        "they" => (3, true),
        "we" => (4, true),
        "him" => (0, false),
        "her" => (1, false),
        "them" => (3, false),
        "it" => (2, false),
        _ => return None,
    })
}

/// Whether "him" or "her" of the line is the one a deed is done for or to, and not the holder of a thing or a companion.
fn receives(text: &str) -> bool {
    let words: Vec<String> = tokenize(text).into_iter().map(|t| t.t).collect();
    let Some(i) = words.iter().position(|w| matches!(w.as_str(), "him" | "her")) else { return false };
    let holds = words[i] == "her" && words.get(i + 1).is_some_and(|w| super::lex::lookup(w).noun.is_some());
    !holds && !(i > 0 && matches!(words[i - 1].as_str(), "with" | "about" | "from" | "of" | "by" | "at" | "on" | "near"))
}

/// Whether a person and then "it" stand side by side ("sell you it").
fn two_objects(text: &str) -> bool {
    let words = tokenize(text);
    words.windows(2).any(|w| matches!(w[0].t.as_str(), "me" | "you" | "him" | "her" | "them" | "us") && w[1].t == "it")
}

/// Whether the last doer the line names among the speakers is "we" ("I heard that we need bread."), "let's" being one.
fn for_us(text: &str) -> bool {
    let words = tokenize(text);
    let lets = words.windows(2).any(|w| w[0].t == "let" && w[1].t == "us");
    lets || words.iter().rev().find(|t| matches!(t.t.as_str(), "i" | "we")).is_some_and(|t| t.t == "we")
}

/// The pronouns of a line; "that", "this" and "some" count where they stand for a thing and not before one ("Give me that.").
fn pronouns(text: &str) -> Vec<(u8, bool)> {
    let words: Vec<String> = tokenize(text).into_iter().map(|t| t.t).collect();
    let alone = |i: usize| words.get(i + 1).is_none_or(|w| matches!(w.as_str(), "." | "!" | "?" | "," | "please" | "is" | "was" | "for" | "to" | "today" | "now"));
    let said = |(i, w): (usize, &String)| third(w).or_else(|| (matches!(w.as_str(), "that" | "this" | "some") && alone(i)).then_some((2, false)));
    words.iter().enumerate().filter_map(said).collect()
}

/// The context a construction reads the line in: with no thing or person standing by when the line has a pronoun, so that the
/// pronoun stays open. What is written as a name or a noun does not need them.
pub(super) fn open<'a>(text: &str, cx: &'a LanguageContext) -> Cow<'a, LanguageContext> {
    if cx.referents.is_empty() || pronouns(text).is_empty() {
        return Cow::Borrowed(cx);
    }
    let mut out = cx.clone();
    out.referents.clear();
    Cow::Owned(out)
}

/// Puts the pronoun of the line where the reading has an unknown, and then what stands by in the place of the pronoun.
pub(super) fn settle(text: &str, a: &mut Analysis, cx: &LanguageContext) {
    let said = pronouns(text);
    let receives = receives(text);
    let me = |x: &Arg, n: &Option<String>| matches!((x, n), (Arg::Name(x), Some(n)) if x.eq_ignore_ascii_case(n));
    let mut ambiguous = false;
    for r in a.readings.iter_mut().chain(a.sentences.iter_mut()) {
        let Utterance { act, content: Some(c), .. } = &mut r.utt else { continue };
        asked_word(text, act);
        // "Vamon gave Hera ...": what was given is not heard
        if c.pred == Concept::Give && c.thing == Arg::None && !matches!(c.patient, Arg::None | Arg::Unknown) && c.coins.is_none() {
            c.thing = Arg::Unknown;
        }
        if let [one] = said.as_slice() {
            point_back(c, *one, receives);
        }
        // "We need planks.": a message has one speaker; the clause keeps that they speak for more than themself. A deed they
        // take on is their own.
        if c.agent == Arg::Speaker && matches!(act, Act::Assert | Act::Propose) && for_us(text) {
            c.agent = Arg::Third(4);
        }
        // "I will not sell you it.": of two objects the second is the thing, though nothing is by to name it
        if c.thing == Arg::None && c.pred != Concept::Be && two_objects(text) {
            c.thing = Arg::Third(2);
        }
        // a deed refused or asked for "later" keeps the word, which no tense of those acts says
        if c.time == Time::None && matches!(act, Act::Refuse) && tokenize(text).iter().any(|t| t.t == "later") {
            c.time = Time::Later;
        }
        // "I'll take another loaf.": one more of it
        if c.qty.is_none() && *act == Act::Promise && c.pred == Concept::Take && tokenize(text).iter().any(|t| t.t == "another") {
            c.qty = Some(1);
        }
        identity(*act, c);
        // "Can you help Ada?", said by Ada: the two who talk are the speaker and the one addressed, by whatever word
        if !matches!(c.pred, Concept::Name | Concept::Be) {
            for x in [&mut c.agent, &mut c.patient] {
                match (me(x, &cx.speaker_name), me(x, &cx.addressee_name)) {
                    (true, _) => *x = Arg::Speaker,
                    (_, true) => *x = Arg::Addressee,
                    _ => {}
                }
            }
        }
        // a price is the price of what is spoken of: "How much?", "How about 4 coins?", "I can't pay that."
        let price = *act == Act::AskWh(Wh::HowMuch) && c.pred == Concept::Cost && c.coins.is_none();
        let sum = matches!(c.pred, Concept::Pay | Concept::Take | Concept::Cost)
            && (c.coins.is_some() && matches!(act, Act::Propose | Act::Request | Act::AskIf) || matches!(said.as_slice(), [(2, _)]));
        if (price || sum) && matches!(c.thing, Arg::None | Arg::Unknown) {
            // with nothing by, the thing is left out, and the records of the talk give it
            // a sum offered is for the thing whose price stands, whatever else is by: only a price that is asked can be of two
            let mut two = false;
            let found = thing(cx, &mut two);
            c.thing = found.filter(|_| price || !two).unwrap_or(Arg::None);
            ambiguous |= two && price;
        }
        // "Who told you that?": what was told is a matter and no thing
        let matter = matches!(c.pred, Concept::Tell | Concept::Say) && c.thing == Arg::Third(2);
        if !super::expletive_it(*act, c) && !super::super::reference::impersonal(c) && !matter && holds(c, 2) {
            let found = place_asked(c, cx, &mut ambiguous);
            if let Some(found) = found {
                replace_third(&mut r.utt, 2, &found);
            }
        }
        for k in [0, 1] {
            let found = r.utt.content.as_ref().filter(|c| holds(c, k)).and_then(|_| person(cx, &mut ambiguous));
            if let Some(found) = found {
                replace_third(&mut r.utt, k, &found);
            }
        }
    }
    if ambiguous {
        a.ambiguous_ref = true;
        // two fit: the newest is taken, with less confidence, and the repair asks which
        for r in a.readings.iter_mut().chain(a.sentences.iter_mut()) {
            r.confidence = r.confidence.min(60);
        }
    }
}

/// The message asks for a role; whether a person or a thing is asked for only the word of the line says. "Who is the smith?" and
/// "The smith is who?" ask the same: who is asked about is the one the question is of.
fn identity(act: Act, c: &mut Content) {
    // "Is there bread at the inn?": that there is one, and nobody in particular who has it
    if c.pred == Concept::Have && c.agent == Arg::Unknown && act == Act::AskIf && matches!(c.thing, Arg::Thing { .. }) && c.owner == Arg::None {
        (c.pred, c.frame) = (Concept::Be, None);
        c.agent = std::mem::replace(&mut c.thing, Arg::None);
        return;
    }
    let Act::AskWh(wh @ (Wh::Who | Wh::What)) = act else { return };
    if c.pred != Concept::Be || c.quality.is_some() || c.place != Arg::None {
        return;
    }
    match (&c.agent, &c.thing) {
        (Arg::Asked, Arg::Name(_) | Arg::Thing { .. } | Arg::Speaker | Arg::Addressee | Arg::Third(_)) if wh == Wh::Who => std::mem::swap(&mut c.agent, &mut c.thing),
        (Arg::Name(_) | Arg::Thing { .. }, Arg::None) => c.thing = Arg::Asked,
        _ => {}
    }
}

/// What the word of the question asks for, which the message leaves out: a person or a thing, an amount or a number.
fn asked_word(text: &str, act: &mut Act) {
    let Act::AskWh(wh) = act else { return };
    let words: Vec<String> = tokenize(text).into_iter().map(|t| t.t).collect();
    let how = |x: &str| words.windows(2).any(|w| w[0] == "how" && w[1] == x);
    let first = words.iter().find(|w| matches!(w.as_str(), "who" | "whom" | "what" | "which" | "how" | "where" | "when" | "why"));
    *wh = match (*wh, first.map(String::as_str)) {
        (Wh::Who | Wh::What, Some("who" | "whom")) => Wh::Who,
        (Wh::Who | Wh::What, Some("what" | "which")) => Wh::What,
        (Wh::HowMany, Some("how")) if how("much") => Wh::HowMuch,
        (Wh::HowMuch, Some("how")) if how("many") => Wh::HowMany,
        (wh, _) => wh,
    };
}

fn holds(c: &Content, k: u8) -> bool {
    [&c.agent, &c.patient, &c.thing, &c.owner, &c.place].contains(&&Arg::Third(k))
}

/// Whether a slot holds nothing but that something was said.
fn is_open(a: &Arg) -> bool {
    matches!(a, Arg::Unknown | Arg::Thing { concept: Concept::Thing, det: Det::The, referent: None })
}

fn point_back(c: &mut Content, (k, doer): (u8, bool), receives: bool) {
    if holds(c, k) {
        return;
    }
    let slots = if doer { vec![&mut c.agent] } else { vec![&mut c.agent, &mut c.thing, &mut c.patient] };
    let none = !slots.iter().any(|a| is_open(a));
    let mut open: Vec<_> = slots.into_iter().filter(|a| is_open(a)).collect();
    if let [one] = open.as_mut_slice() {
        **one = Arg::Third(k);
    } else if none && c.pred == Concept::Be && c.agent == Arg::Asked && c.thing == Arg::None {
        // "Who is she?"
        c.thing = Arg::Third(k);
    } else if none && receives && c.patient == Arg::None {
        // "I will bring him bread.": the one a thing is brought to
        c.patient = Arg::Third(k);
    }
}

/// "Why?" asks for the reason of what was said last; with nothing said it is left to its row.
pub(super) fn why(body: &str, cx: &LanguageContext) -> Option<Analysis> {
    let last = cx.last.as_ref().filter(|u| matches!(u.act, Act::Assert | Act::Promise | Act::Request | Act::Refuse))?;
    let content = last.content.clone().filter(|_| body.eq_ignore_ascii_case("why"))?;
    Some(super::super::moves::why_said(content))
}

/// What "it" stands for in this clause. Where a place is asked about ("Is it far?") the records of the talk say which, and with
/// no record it is the only place that stands by; anywhere else it is a thing.
fn place_asked(c: &Content, cx: &LanguageContext, ambiguous: &mut bool) -> Option<Arg> {
    // what is killed is a creature: the records of the talk say which, and nothing else that stands by is one
    if c.pred == Concept::Kill {
        return None;
    }
    if !super::super::reference::wants_place(c) {
        return thing(cx, ambiguous);
    }
    if !cx.mentions.is_empty() {
        return None;
    }
    let places: Vec<&Referent> = cx.referents.iter().filter(|r| !r.person && super::super::reference::is_place_concept(r.concept)).collect();
    match places.as_slice() {
        [one] => Some(Arg::Thing { concept: one.concept, det: Det::The, referent: Some(one.id) }),
        _ => thing(cx, ambiguous),
    }
}

/// The thing "it" stands for among what stands by: the one there is, or of several the one the last line spoke of; else the
/// newest, and that is a guess to ask about. A place that stands by is no such thing while the talk has records, which say
/// whether it is meant.
fn thing(cx: &LanguageContext, ambiguous: &mut bool) -> Option<Arg> {
    let last = cx.last.as_ref().and_then(|u| u.content.as_ref()).and_then(|c| match &c.thing {
        // a time or a property told last is no "it", nor is the settlement
        Arg::Thing { concept, .. } if super::super::reference::pointable(*concept) && *concept != Concept::Town => Some(*concept),
        _ => None,
    });
    let known = |concept: Concept, id: Option<u32>| Arg::Thing { concept, det: Det::The, referent: id };
    let by: Vec<&Referent> = cx.referents.iter()
        .filter(|r| !r.person && r.concept != Concept::Town && super::super::reference::pointable(r.concept))
        .filter(|r| cx.mentions.is_empty() || !super::super::reference::is_place_concept(r.concept))
        .collect();
    let spoken: Vec<&&Referent> = by.iter().filter(|r| Some(r.concept) == last).collect();
    match (by.as_slice(), spoken.as_slice()) {
        ([], _) if cx.mentions.is_empty() => last.map(|c| known(c, None)),
        ([], _) => None,
        ([one], _) => Some(known(one.concept, Some(one.id))),
        (_, [one]) => Some(known(one.concept, Some(one.id))),
        ([.., newest], _) => {
            *ambiguous = true;
            Some(known(newest.concept, Some(newest.id)))
        }
    }
}

/// The person "he" or "she" stands for among those who stand by: neither of the two who talk.
fn person(cx: &LanguageContext, ambiguous: &mut bool) -> Option<Arg> {
    let same = |a: &Option<String>, b: &Option<String>| a.as_deref().zip(b.as_deref()).is_some_and(|(a, b)| a.eq_ignore_ascii_case(b));
    let by: Vec<&Referent> = cx.referents.iter().filter(|r| r.person && !same(&r.name, &cx.speaker_name) && !same(&r.name, &cx.addressee_name)).collect();
    *ambiguous |= by.len() > 1;
    by.last().map(|r| match &r.name {
        Some(n) => Arg::Name(n.clone()),
        None => Arg::Thing { concept: r.concept, det: Det::The, referent: Some(r.id) },
    })
}
