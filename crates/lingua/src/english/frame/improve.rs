//! The improvement of a frame reading and its probe of the town.

use super::*;
use crate::english::analyze::shape::shape;

/// Whether the older reading gives the speaker's name (a `Name` owned by the speaker, with the name as its thing) and
/// the frame reading is a bare `Be`: no agent, patient, thing, owner or place, or only an unknown word in one of them.
fn names_over_bare_be(first: &Reading, r: &Reading) -> bool {
    let (Some(f), Some(c)) = (first.utt.content.as_ref(), r.utt.content.as_ref()) else { return false };
    let named = f.pred == super::super::Concept::Name && f.owner == super::super::Arg::Speaker && matches!(f.thing, super::super::Arg::Name(_));
    let empty = |x: &super::super::Arg| matches!(x, super::super::Arg::None | super::super::Arg::Unknown);
    named && c.pred == super::super::Concept::Be && [&c.agent, &c.patient, &c.thing, &c.owner, &c.place].iter().all(|x| empty(x))
}

pub fn improve(text: &str, a: &mut Analysis, cx: &LanguageContext) {
    if !enabled() {
        return;
    }
    // Two formulas of 6L9. "Never mind." is a `Cancel` with nothing said (the composer's formula for that act); "Nice to meet you,
    // I'm Tom." is a formula and a clause: the clause's message is the line's, the formula is the old reading's own.
    let own: Option<Message> = if text.trim_end_matches('.').eq_ignore_ascii_case("never mind") {
        let m = Message { act: mcl::Act::Cancel, speaker: Ent::Speaker, addressee: Ent::Addressee, certainty: mcl::Certainty::Sure, source: mcl::Source::None, nodes: vec![Node::En(Ent::Unknown)], names: Vec::new() };
        (m.validate().is_ok() && worded_as(&m, text)).then_some(m)
    } else if let Some(rest) = text.strip_prefix("Nice to meet you, ") {
        direct(rest, cx).and_then(|r| r.utt.content.and_then(|c| c.frame).and_then(|f| f.message).map(|m| *m))
    } else {
        None
    };
    let own = shape!("frame/formula", own);
    if let Some(message) = own {
        if let Some(mut first) = a.readings.first().cloned() {
            if let Some(c) = first.utt.content.as_mut() {
                c.frame = Some(Frame { tense: None, aspect: None, modality: Modality::None, act: None, message: Some(Box::new(message)) });
                a.readings[0] = first.clone();
                if let Some(s) = a.sentences.first_mut() {
                    *s = first;
                }
                return;
            }
        }
    }
    let mut keep = false;
    let mut old_stands = false;
    // The B2 constructions are read by their words first: the older reading says the same words, but not the same message.
    let entries = !a.unknown.is_empty();
    let b2 = super::super::worldread::with_entries(entries, || b2::direct(text, cx).or_else(|| b2::plain_of(text).and_then(|p| b2::direct(&p, cx).or_else(|| direct(&p, cx)))));
    if let (Some(first), true) = (a.readings.first(), b2.is_some()) {
        keep = first.utt.content.is_some() && a.unknown.is_empty() && a.unsupported.is_none() && !collapsed(first, text);
    }
    if b2.is_none() {
    if let Some(first) = a.readings.first() {
        // A formula ("See you.", "I refuse.") the older parser reads for what it is has no clause to read again.
        if first.utt.content.is_none() && matches!(first.utt.act, super::super::Act::Greet | super::super::Act::Farewell | super::super::Act::Thank | super::super::Act::Apologize) || (first.utt.act == super::super::Act::Refuse && lower(text).trim_end_matches('.') == "i refuse") {
            return;
        }
        // A word known only by its class that is a noun of an entry of the world's files is read by the clause reader as that entry:
        // the older reading does not stand for it where the line is a statement or a question about it.
        let entry_word = a.class_only.iter().any(|&(s, e)| text.get(s..e).is_some_and(|w| super::super::worldread::entry_noun(&lower(w))));
        if a.unknown.is_empty() && a.unsupported.is_none() && first.utt.content.is_some() && !entry_word {
            keep = !collapsed(first, text);
            // A plain present statement or question that the older parser reads whole (no place that may be a goal, no
            // copula that may be a feeling) has no tense, aspect or modality to add: it stands as it is.
            let c = first.utt.content.as_ref();
            let simple = matches!(first.utt.act, super::super::Act::Assert | super::super::Act::AskIf)
                && c.is_some_and(|c| c.place == super::super::Arg::None && c.pred != super::super::Concept::Be)
                && !OPENERS.iter().any(|o| text.starts_with(o))
                && !has_own_binding(text, cx)
                && simple_clauses(text).iter().all(|k| frame_of(&k.group).is_some_and(|f| f.tense.is_none() && f.aspect.is_none() && f.modality == Modality::None));
            if ((keep && simple) || says(first, text)) && !has_own_binding(text, cx) {
                // The older reading stands, and takes the frame message beside it where the line has one.
                old_stands = true;
            }
        }
    }
    }
    let direct_reading = b2.or_else(|| super::super::worldread::with_entries(entries, || direct(text, cx)));
    // A learner's slip ("He goed home.", 6L4): the line with one slip mended is read, when the line itself is not.
    let direct_reading = direct_reading.or_else(|| if old_stands { None } else { super::super::constructions::errors::mend(text).iter().find_map(|t| direct(t, cx)) });
    // "The name is Ilka.": the name the older reading gives stands over a bare copula of the frame reader.
    if let (Some(first), Some(r)) = (a.readings.first(), direct_reading.as_ref()) {
        if names_over_bare_be(first, r) {
            // The name stays as the content; the frame reader's message for the line is kept beside it, as the older reading's is.
            let mut first = first.clone();
            if let Some(c) = first.utt.content.as_mut() {
                c.frame = Some(Frame { tense: None, aspect: None, modality: Modality::None, act: None, message: Some(Box::new(reading_to_mcl(r).0)) });
            }
            a.readings[0] = first.clone();
            if let Some(s) = a.sentences.first_mut() {
                *s = first;
            }
            return;
        }
    }
    // No reading by the words, but the composer says the older reading's own message back as the line: that message
    // is the line's message (a formula such as "Nice to meet you." has no verb group to read).
    if direct_reading.is_none() && old_stands {
        if let Some(first) = a.readings.first().cloned() {
            let mut first = first;
            // only a message that lost nothing: what the older reading lost stays known (`lost`) while it stands alone
            let (message, lost) = reading_to_mcl(&first);
            if lost.0.is_empty() {
                if let Some(c) = first.utt.content.as_mut() {
                    c.frame = Some(Frame { tense: None, aspect: None, modality: Modality::None, act: None, message: Some(Box::new(message)) });
                }
                a.readings[0] = first.clone();
                if let Some(s) = a.sentences.first_mut() {
                    *s = first;
                }
            }
        }
        return;
    }
    // The frame reader has no reading of the words, but the older reading lost nothing and the composer says its message back
    // as the line: that message is the line's (6L7: the same say-back rule, with the older reading's lossless message).
    if direct_reading.is_none() && !old_stands {
        adopt_old_message(text, a);
        return;
    }
    let Some(r) = direct_reading else { return };
    if keep || old_stands {
        let mut message = reading_to_mcl(&r).0;
        let mut first = a.readings[0].clone();
        // The older reading's act stands where the composer words the message under it as well ("Can I see the knife?" asks for the knife).
        let mut act = super::super::adapt::mcl_act(first.utt.act);
        if act == mcl::Act::Assert {
            act = takes_up(&message).unwrap_or(act);
        }
        let simple_future = matches!(message.nodes.first(), Some(Node::Ev { attrs, .. }) if attrs.aspect.is_none() && attrs.tense.is_some_and(|t| t.0 == Tense::Future));
        if act != message.act && (matches!(act, mcl::Act::Request | mcl::Act::Offer) && matches!(message.act, mcl::Act::AskIf | mcl::Act::Assert) || act == mcl::Act::Promise && message.act == mcl::Act::Assert && simple_future) {
            let cand = Message { act, ..message.clone() };
            if cand.validate().is_ok() && (worded_as(&cand, text) || without_any(text).is_some_and(|t| worded_as(&cand, &t))) {
                message = cand;
            }
        }
        // the verb group of the clause is what the line says of tense, aspect and modality: the older reading has no room for it
        let verb_group = r.utt.content.as_ref().and_then(|c| c.frame.as_ref()).map(|f| (f.tense, f.aspect, f.modality));
        if let Some(c) = first.utt.content.as_mut() {
            let (tense, aspect, modality) = verb_group.unwrap_or((None, None, Modality::None));
            c.frame = Some(Frame { tense, aspect, modality, act: None, message: Some(Box::new(message)) });
        }
        a.readings[0] = first.clone();
        if let Some(s) = a.sentences.first_mut() {
            *s = first;
        }
        return;
    }
    // The older reading's request or offer stands where the composer words the message under it as well ("Give me a helmet.").
    let mut r = r;
    let old_act = a.readings.first().map(|f| f.utt.act);
    if let (Some(old @ (super::super::Act::Request | super::super::Act::Offer)), super::super::Act::Assert) = (old_act, r.utt.act) {
        if let Some(m) = r.utt.content.as_mut().and_then(|c| c.frame.as_mut()).and_then(|f| f.message.as_mut()) {
            let cand = Message { act: super::super::adapt::mcl_act(old), ..(**m).clone() };
            if m.act == mcl::Act::Order {
                r.utt.act = old;
            } else if cand.validate().is_ok() && worded_as(&cand, text) {
                **m = cand;
                r.utt.act = old;
            }
        }
    }
    a.readings = vec![r.clone()];
    a.sentences = vec![r];
    a.unknown = Vec::new();
    a.class_only = Vec::new();
    a.unsupported = None;
    a.missing = Vec::new();
    a.alternatives = Vec::new();
}
