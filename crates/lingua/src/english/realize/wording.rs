//! The wording of a plan: social lines, paraphrases, the canonical form and the dressing of a text.

use super::*;
use crate::english::compose::capital_i;

/// The social lines that carry a small content (see `analyze::wellbeing` and its neighbours):
/// "how are you", "how is it going", "nice to meet you", "you are welcome", "never mind",
/// "are you sure", "say that again", "go on". Each reads back as the plan it came from.
pub(super) fn social_wording(act: Act, k: &Content, reg: Register) -> Option<(String, char)> {
    let text = |plain: &str, warm: &str, polite: &str, curt: &str| {
        capital_words(match reg {
            Register::Plain => plain,
            Register::Warm => warm,
            Register::Polite => polite,
            Register::Curt => curt,
        })
    };
    let plain_shape = |c: &Content| c.patient == Arg::None && c.thing == Arg::None && c.place == Arg::None && c.time == Time::None && !c.neg;
    match (act, k.pred) {
        (Act::Greet, Concept::Meet) if k.agent == Arg::Speaker && k.patient == Arg::Addressee => {
            Some((text("nice to meet you", "nice to meet you", "pleased to meet you", "nice to meet you"), if reg == Register::Warm { '!' } else { '.' }))
        }
        (Act::Greet, Concept::See) if k.agent == Arg::Speaker && k.patient == Arg::Addressee => {
            Some((text("long time no see", "good to see you", "nice to see you", "long time no see"), if reg == Register::Warm { '!' } else { '.' }))
        }
        (Act::AskWh(Wh::What), Concept::Be) if k.agent == Arg::Addressee && k.quality == Some(Quality::Fine) && plain_shape(k) => {
            Some((text("how are you", "how are you doing", "how are you today", "how are you"), '?'))
        }
        (Act::AskWh(Wh::What), Concept::Go) if k.agent == Arg::Third(2) && plain_shape(k) => {
            Some((text("how is it going", "how is it going", "how are things", "how is it going"), '?'))
        }
        (Act::AskIf, Concept::Be) if k.agent == Arg::Addressee && k.quality == Some(Quality::Sure) && plain_shape(k) => {
            Some((text("are you sure", "are you sure", "are you certain", "are you sure"), '?'))
        }
        (Act::Exclaim, Concept::HelpV) if k.agent == Arg::Speaker && k.patient == Arg::Addressee => {
            Some((text("you are welcome", "my pleasure", "you are very welcome", "no problem"), if reg == Register::Warm { '!' } else { '.' }))
        }
        (Act::Exclaim, Concept::Be) if k.agent == Arg::Third(2) && k.quality == Some(Quality::Fine) && plain_shape(k) => {
            Some((text("no harm done", "never mind", "that is all right", "never mind"), if reg == Register::Warm { '!' } else { '.' }))
        }
        (Act::Exclaim, Concept::Be) if k.agent == Arg::Third(2) && k.quality == Some(Quality::Bad) && plain_shape(k) => {
            Some((text("i am sorry to hear that", "i am so sorry to hear that", "i am very sorry to hear that", "too bad"), if reg == Register::Warm { '!' } else { '.' }))
        }
        (Act::Exclaim, Concept::Be) if k.agent == Arg::Third(2) && k.quality == Some(Quality::Good) && plain_shape(k) => {
            Some((text("i am glad", "i am so glad", "i am very glad", "good"), if reg == Register::Warm { '!' } else { '.' }))
        }
        (Act::Exclaim, Concept::See) if k.agent == Arg::Speaker && k.thing == Arg::Third(2) && k.patient == Arg::None && k.place == Arg::None && !k.neg => {
            Some((text("i see", "oh, i see", "i see", "i see"), '.'))
        }
        (Act::Request, Concept::Say) if k.agent == Arg::Addressee && k.patient == Arg::None && k.place == Arg::None => {
            if k.thing == Arg::Third(2) {
                Some((text("can you say that again", "would you say that again", "could you say that again, please", "say that again"), if reg == Register::Curt { '.' } else { '?' }))
            } else if k.thing == Arg::None {
                Some((text("go on", "go on", "go on", "go on"), '.'))
            } else {
                None
            }
        }
        _ => None,
    }
}

/// Every "I" of a composed text is a capital, word by word (`compose::capital_i`): a fixed phrase that does not
/// begin with it ("oh, i see") would else keep it small.
pub(super) fn capital_words(text: &str) -> String {
    text.split(' ').map(|w| capital_i(w.to_string())).collect::<Vec<_>>().join(" ")
}

pub(super) fn cue_text(c: Cue) -> String {
    match c {
        Cue::Smile => "\u{1F642}".into(),
        Cue::Laugh => "\u{1F602}".into(),
        Cue::Frown => "\u{1F641}".into(),
        Cue::Wink => "\u{1F609}".into(),
        Cue::Heart => "\u{2764}".into(),
        Cue::Wave => "\u{1F44B}".into(),
        Cue::Tears => "\u{1F622}".into(),
        Cue::Shrug => "\u{1F937}".into(),
        Cue::Other(c) => c.to_string(),
    }
}

/// How many discourse markers ("well,", "say,", "just so you know,", "really", "indeed") a line carries.
#[cfg(test)]
pub fn marker_count(text: &str) -> usize {
    let mut rest = text;
    let mut n = 0;
    'lead: loop {
        for m in ["Well, ", "Say, ", "Just so you know, ", "well, ", "say, ", "just so you know, "] {
            if let Some(r) = rest.strip_prefix(m) {
                rest = r;
                n += 1;
                continue 'lead;
            }
        }
        break;
    }
    n + rest.split(|c: char| !c.is_alphabetic()).filter(|w| matches!(*w, "really" | "indeed")).count()
}

pub(super) use crate::english::lead::lower_first;

/// Other clauses with the meaning of a stock statement ("the inn has four pieces of wood").
pub(super) fn stock_clauses(clause: &str) -> Vec<String> {
    let Some(rest) = clause.strip_prefix("the ") else { return Vec::new() };
    if let Some((place, what)) = rest.split_once(" doesn't have ") {
        return vec![format!("there is no {what} at the {place}"), format!("the {place} has no {what}"), format!("the {place} is out of {what}")];
    }
    let Some((place, what)) = rest.split_once(" has ") else { return Vec::new() };
    let one = what.starts_with("one ") || what.starts_with("a ");
    vec![
        format!("there {} {what} at the {place}", if one { "is" } else { "are" }),
        format!("the {place} is holding {what}"),
        format!("the {place} keeps {what}"),
    ]
}

/// Different sentences with the same meaning as `body` (no end mark), by shape. The analyser
/// filters them afterwards; a form it cannot read back is not used.
pub(super) fn paraphrases(body: &str, plan: &SpeechPlan, cx: &LanguageContext) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    let name = cx.addressee_name.as_deref();
    match plan.utt.act {
        Act::Greet => {
            let bare = body.split(',').next().unwrap_or(body).to_string();
            let mut heads = vec![bare.clone(), format!("{bare} there")];
            if bare == "Good day" || bare == "Good morning" || bare == "Good evening" {
                heads.push(format!("{bare} to you"));
            }
            for h in heads {
                if let Some(n) = name {
                    v.push(format!("{h}, {n}"));
                }
                v.push(h);
            }
            if let Some(n) = name {
                v.push(format!("{n}, {}", lower_first(&bare)));
            }
        }
        Act::Assert | Act::Exclaim => {
            if let Some(rest) = body.strip_prefix("I heard that ") {
                let mut clauses = vec![rest.to_string()];
                clauses.extend(stock_clauses(rest));
                for (j, c) in clauses.iter().enumerate() {
                    for (i, pre) in ["I heard that ", "I heard ", "Someone told me ", "They say ", "I was told that "].iter().enumerate() {
                        if (i + j) % 2 == 0 || j == 0 {
                            v.push(format!("{pre}{c}"));
                        }
                    }
                }
            } else if body.starts_with("The ") && (body.contains(" has ") || body.contains(" doesn't have ")) {
                for c in stock_clauses(&lower_first(body)) {
                    v.push(c);
                }
            } else if let Some(w) = body.strip_prefix("I need to ") {
                v.extend([format!("I must {w}"), format!("I have to {w}")]);
                v.push(format!("I need some {w}"));
            } else if let Some(w) = body.strip_prefix("I need ") {
                v.extend([format!("I need some {w}"), format!("I am short of {w}"), format!("I am out of {w}"), format!("I could use {w}"), format!("I must have {w}")]);
            } else if let Some(w) = body.strip_prefix("I want to ") {
                v.extend([format!("I would like to {w}"), format!("I wish to {w}")]);
            } else if let Some(w) = body.strip_prefix("I want ") {
                v.extend([format!("I would like {w}"), format!("I would like some {w}"), format!("I want some {w}")]);
            } else if let Some(w) = body.strip_prefix("The ").and_then(|b| b.strip_suffix(" is fine")) {
                v.extend([format!("This {w} is fine"), format!("The {w} is good"), format!("The {w} is nice")]);
                if w != "work" {
                    v.extend([format!("The {w} is pleasant"), format!("The {w} is lovely")]);
                }
            }
        }
        Act::Request => {
            {
                if let Some(rest) = body.strip_prefix("Can you ") {
                    for t in ["Could you ", "Would you ", "Will you ", "Can you please "] {
                        v.push(format!("{t}{rest}"));
                    }
                    v.push(format!("Please {rest}."));
                    v.push(format!("{}, please.", cap_first(rest)));
                }
            }
        }
        _ => {}
    }
    v
}

/// A reading with what a paraphrase may change set aside: who is quoted, "some" against nothing,
/// "this" against "the", "there are N W at the P" against "the P has N W", and any word of praise
/// ("good", "nice", "pleasant") against "fine" said of a time of day or work.
pub(in super::super) fn canon(u: &Utterance) -> Utterance {
    let mut u = u.clone();
    if let Some(c) = u.content.as_mut() {
        c.source = Arg::None;
        if let Arg::Thing { det, .. } = &mut c.thing {
            if *det == Det::Some {
                *det = Det::Bare;
            }
        }
        if c.pred == Concept::Be {
            if let (Arg::Thing { concept: w, det, referent }, Arg::Thing { .. }, Arg::None, None) = (&c.agent, &c.place, &c.thing, c.quality) {
                let thing = Arg::Thing { concept: *w, det: *det, referent: *referent };
                c.pred = Concept::Have;
                c.agent = std::mem::replace(&mut c.place, Arg::None);
                c.thing = thing;
            } else if let Arg::Thing { det, .. } = &mut c.agent {
                if *det == Det::This {
                    *det = Det::The;
                }
                if matches!(c.quality, Some(Quality::Good | Quality::Fine)) || (c.quality.is_none() && c.thing == Arg::Unknown) {
                    c.quality = Some(Quality::Fine);
                    c.thing = Arg::None;
                }
            }
        }
    }
    u
}

/// The text in the form `phrase` names (organic speech M5, M6). Form 0 is the plain wording. The
/// forms 1 to 8 are different sentences of the same meaning (word order, another verb, another way
/// to hear of it); the last three carry one discourse marker ("well,", "say,", "really", "indeed"), never on a
/// greeting and never two to a line. Every form reads back through
/// the analyser as the plain wording does; a form that does not is left out.
pub(super) fn dress(text: String, plan: &SpeechPlan, cx: &LanguageContext, phrase: u32) -> String {
    let phrase = (phrase % PHRASES) as usize;
    if phrase == 0 || text.is_empty() {
        return text;
    }
    let (body, end) = match text.char_indices().last() {
        Some((i, c @ ('.' | '!' | '?'))) => (&text[..i], c.to_string()),
        _ => (&text[..], String::new()),
    };
    let Some(want) = Engine.analyze(&text, cx).readings.into_iter().next() else { return text };
    let want_c = canon(&want.utt);
    let reads = |t: &str| Engine.analyze(t, cx).readings.first().is_some_and(|r| canon(&r.utt) == want_c && r.certainty == want.certainty);
    let mut alts: Vec<String> = Vec::new();
    for p in paraphrases(body, plan, cx) {
        let full = if p.ends_with(['.', '?', '!']) { p } else { format!("{}{end}", cap_first(&p)) };
        if full != text && !alts.contains(&full) && reads(&full) {
            alts.push(full);
        }
    }
    let marked = phrase >= PHRASES as usize - 3;
    if !marked || matches!(plan.utt.act, Act::Greet | Act::AskIf | Act::AskWh(_)) {
        return match alts.len() {
            0 => text,
            // The choice asks its gate of the plain wording and of the variants only, and each of them has been
            // read in this call: none is read a second time.
            n if super::choose::is_on() => super::choose::pick(&text, &alts, (phrase - 1) % n, phrase, &|t| t == text || alts.iter().any(|a| a == t) || reads(t)),
            n => alts[(phrase - 1) % n].clone(),
        };
    }
    let base = if alts.is_empty() || phrase % 2 == 1 { text.clone() } else { alts[phrase % alts.len()].clone() };
    let (b, e) = match base.char_indices().last() {
        Some((i, c @ ('.' | '!' | '?'))) => (base[..i].to_string(), c.to_string()),
        _ => (base.clone(), String::new()),
    };
    let stock = b.contains(" has ") && !b.contains("heard") && !b.contains("told") && !b.contains("say");
    let cand = match phrase - (PHRASES as usize - 3) {
        0 => format!("Well, {}{e}", lower_first(&b)),
        1 if plan.utt.act == Act::Request => format!("Well, {}{e}", lower_first(&b)),
        // no end tag after hearsay, a hedge or a bare count: it stays on a feeling, a need or a judgement
        1 if plan.certainty != Certainty::Sure || plan.utt.content.as_ref().is_some_and(|c| c.source != Arg::None || c.qty.is_some() || c.coins.is_some()) => base.clone(),
        1 => format!("{b}, {}{e}", if stock { "indeed" } else { "really" }),
        _ => format!("Say, {}{e}", lower_first(&b)),
    };
    if reads(&cand) { cand } else { base }
}

#[cfg(test)]
mod capital_tests {
    use super::*;

    #[test]
    fn i_is_a_capital_inside_a_fixed_phrase() {
        let mut k = Content::new(Concept::See);
        k.agent = Arg::Speaker;
        k.thing = Arg::Third(2);
        assert_eq!(social_wording(Act::Exclaim, &k, Register::Warm).map(|w| w.0).as_deref(), Some("oh, I see"));
        assert_eq!(capital_words("oh, i see what i'm told"), "oh, I see what I'm told");
    }
}
