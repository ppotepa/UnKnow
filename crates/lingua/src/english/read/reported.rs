//! Reported speech and conditions as general clauses: the clause inside is read alone by the constructions, as the
//! wrapped questions are, and put under the operator the older reader uses (a source of what was said, a denial of the
//! saying, an "if" over two clauses). The words of saying are listed in the grammar of compositions (complex.ron).

use super::*;
use crate::english::composition::listed;
use crate::speech_plan::Link;
use crate::english::Certainty;
use crate::mcl::{IfKind, Op};

/// The one statement or other reading of a clause, read alone.
fn clause(text: &str, cx: &LanguageContext) -> Option<Reading> {
    clause_kept(text, cx).map(|(r, _)| r)
}

/// As [`clause`], with the message the row gave the clause alone: it is taken out of the reading, for what is put over the
/// clause is said from the content.
fn clause_kept(text: &str, cx: &LanguageContext) -> Option<(Reading, Option<crate::mcl::Message>)> {
    let mut line = text.trim().trim_matches(['"', '\u{201c}', '\u{201d}']).to_string();
    line.get_mut(..1)?.make_ascii_uppercase();
    if !line.ends_with(['.', '!', '?']) {
        line.push('.');
    }
    let a = super::composed::row(&line, cx)?;
    let [r] = a.readings.as_slice() else { return None };
    let mut r = r.clone();
    let c = r.utt.content.as_mut().filter(|c| c.link.is_none())?;
    let kept = c.frame.as_mut().and_then(|f| f.message.take()).map(|m| *m);
    Some((r, kept))
}

fn whole(text: &str, mut r: Reading, cx: &LanguageContext) -> (Analysis, &'static str) {
    r.confidence = r.confidence.max(super::lines::SHAPE_CONFIDENCE);
    let mut a = Analysis::from_reading(r);
    a.seq = super::super::sequence::read(text, &a, cx);
    super::lines::stand_for(text, &mut a);
    (a, "parts")
}

/// "She told me you sell bread.", "I didn't say he stole it.", 'He said, "I will buy your grain."'
pub(super) fn reported(text: &str, cx: &LanguageContext) -> Option<(Analysis, &'static str)> {
    let words: Vec<&str> = text.split_whitespace().collect();
    let low: Vec<String> = words.iter().map(|w| w.trim_matches([',', '.']).to_lowercase()).collect();
    let is = |rule: &str, w: &str| listed(rule).contains(&w);
    let at = (1..low.len().min(5)).find(|&i| is("Saying", &low[i]) || is("Hearsay", &low[i]) || is("Guessing", &low[i]) || is("Asking", &low[i]))?;
    let mut subject = &words[..at];
    let denied = subject.last().is_some_and(|w| is("Negator", &w.to_lowercase()));
    if denied {
        subject = &subject[..subject.len() - 1];
        if subject.last().is_some_and(|w| w.eq_ignore_ascii_case("did")) {
            subject = &subject[..subject.len() - 1];
        }
    }
    // "Please don't tell Win.": a word of courtesy is nobody who says
    if subject.iter().any(|w| crate::english::graph::classes::classify(w).iter().any(|c| crate::english::graph::classes::has(c, "PLEASE"))) {
        return None;
    }
    // "Please tell me what time it is.": the bare verb with nobody to say it is asked of the hearer, not reported
    let bare = is("BareSaying", &low[at]);
    if bare && !denied && !matches!(subject, [w] if is("Sayer", &w.to_lowercase())) {
        return None;
    }
    let mut rest = at + 1;
    if low.get(rest).is_some_and(|w| is("Listener", w)) {
        rest += 1;
    }
    if low.get(rest).is_some_and(|w| w == "that") {
        rest += 1;
    }
    // "He asked me whether you sell bread.": what was asked is the statement after the word of asking
    let asked = is("Asking", &low[at]);
    if asked {
        if !low.get(rest).is_some_and(|w| is("Polar", w)) {
            return None;
        }
        rest += 1;
    }
    let (mut r, said) = clause_kept(&words.get(rest..)?.join(" "), cx)?;
    let holder = holder_of(subject, cx)?;
    let mut content = r.utt.content.take()?;
    if denied {
        // "I didn't say he stole it.": the saying is denied, not what was said
        content.link = Some(Box::new(Link { op: Op::Says, others: Vec::new(), holder }));
        let mut denial = Content::new(Concept::Say);
        denial.link = Some(Box::new(Link { op: Op::Not, others: vec![content], holder: Arg::None }));
        content = denial;
        r.certainty = Certainty::Sure;
    } else if asked {
        content.link = Some(Box::new(Link { op: Op::AsksWhether, others: Vec::new(), holder }));
    } else {
        // "I think I can make a table for you.": the speaker's own offer, hedged, is still an offer
        let own_offer = r.utt.act == Act::Offer && holder == Arg::Speaker && is("Guessing", &low[at]);
        // what one heard has no one to hold it, and what the speaker thinks is the speaker's own word, only less sure
        let nobody = is("Hearsay", &low[at]) || is("Guessing", &low[at]) && holder == Arg::Speaker;
        r.certainty = match is("Guessing", &low[at]) {
            true if holder == Arg::Speaker => Certainty::Think,
            true => Certainty::Guess,
            false => Certainty::Heard,
        };
        content.source = if nobody { Arg::None } else { holder };
        // what one heard, or thinks, and nobody holds is the clause itself, only less sure: its own message stands with that
        // certainty ("I heard that Kan insulted Elna." keeps the insult, for which the older content has no concept)
        if let (true, Act::Assert, Some(f), Some(m)) = (nobody, r.utt.act, content.frame.as_mut(), said) {
            f.message = Some(Box::new(crate::mcl::Message { certainty: r.certainty, ..m }));
        }
        // a promise or a request told by the way binds nobody here: it is news of what was said
        if !own_offer && matches!(r.utt.act, Act::Promise | Act::Request | Act::Offer | Act::Propose) {
            r.utt.act = Act::Assert;
        }
    }
    r.utt.content = Some(content);
    let (mut a, how) = whole(text, r, cx);
    refer(&mut a, cx);
    Some((a, how))
}

/// Gives the pronouns of both clauses what the talk spoke of; a message kept from before would say them open.
fn refer(a: &mut Analysis, cx: &LanguageContext) {
    let before: Vec<Option<Content>> = a.readings.iter().chain(a.sentences.iter()).map(|r| r.utt.content.clone()).collect();
    super::super::reference::fill(a, cx);
    for (r, old) in a.readings.iter_mut().chain(a.sentences.iter_mut()).zip(before) {
        if r.utt.content != old {
            if let Some(f) = r.utt.content.as_mut().and_then(|c| c.frame.as_mut()) {
                f.message = None;
            }
        }
    }
}

/// "I promise I will pay you back tomorrow.": the speaker's word of promising before a clause of their own doing; the clause is the promise.
pub(super) fn promised(text: &str, cx: &LanguageContext) -> Option<(Analysis, &'static str)> {
    let words: Vec<&str> = text.split_whitespace().collect();
    let low: Vec<String> = words.iter().map(|w| w.trim_matches([',', '.']).to_lowercase()).collect();
    if low.len() < 4 || !listed("Promising").contains(&low[1].as_str()) || holder_of(&words[..1], cx)? != Arg::Speaker {
        return None;
    }
    let rest = if low[2] == "that" { 3 } else { 2 };
    let mut r = clause(&words.get(rest..)?.join(" "), cx)?;
    let own = r.utt.content.as_ref().is_some_and(|c| c.agent == Arg::Speaker);
    if !own || !matches!(r.utt.act, Act::Promise | Act::Assert | Act::Offer) {
        return None;
    }
    r.utt.act = Act::Promise;
    Some(whole(text, r, cx))
}

/// Who said it: the speaker, a pronoun left open, a name, or a thing with its article.
fn holder_of(words: &[&str], cx: &LanguageContext) -> Option<Arg> {
    if matches!(words, [w] if listed("Anyone").contains(&w.to_lowercase().as_str())) {
        return Some(Arg::Unknown);
    }
    let words: Vec<String> = words.iter().map(|w| w.to_string()).collect();
    crate::english::constructions::read::arg_of_words(&words, cx)
}

/// "What if I sold you flour?": what follows from the clause is asked.
pub(super) fn what_if(text: &str, cx: &LanguageContext) -> Option<(Analysis, &'static str)> {
    let body = text.trim().trim_end_matches('?');
    let rest = body.get(..8).filter(|w| w.eq_ignore_ascii_case("what if ")).and_then(|_| body.get(8..))?;
    let mut cond = clause(&format!("{rest}."), cx)?;
    let past = crate::english::adapt::reading_to_mcl(&cond).0.spell().contains("t:past");
    let said = cond.utt.content.take()?;
    let kind = if past { IfKind::Unlikely } else { IfKind::Open };
    let mut content = Content::new(Concept::Happen);
    content.thing = Arg::Asked;
    content.link = Some(Box::new(Link { op: Op::If(kind), others: vec![said], holder: Arg::None }));
    cond.utt = Utterance { act: Act::AskWh(Wh::What), content: Some(content), cue: None };
    Some(whole(text, cond, cx))
}

/// "If you have bread, I will buy two loaves.": the clause after the comma under the condition before it.
pub(super) fn condition(text: &str, cx: &LanguageContext) -> Option<(Analysis, &'static str)> {
    // "I will pay provided that the bread is fresh.": the same condition said after its clause
    if let Some((main, cond)) = text.trim_end_matches('.').split_once(" provided that ") {
        let (mut a, _) = super::reading::read_older(&format!("If {cond}, {main}."), cx);
        super::lines::stand_for(text, &mut a);
        return Some((a, "parts"));
    }
    // "What will you give me if I kill it?": the condition said after its clause is read as the same line with the condition first.
    // A word of asking before it ("Do you know if ...", "Tell me if ...") makes it a "whether", which is no condition.
    if !text.contains(',') {
        let line = text.trim();
        let said = line.trim_end_matches(['.', '!', '?']);
        let mark = if said.len() == line.len() { "." } else { &line[said.len()..] };
        let words: Vec<&str> = said.split_whitespace().collect();
        let low: Vec<String> = words.iter().map(|w| w.to_lowercase()).collect();
        let is = |rule: &str, w: &str| listed(rule).contains(&w);
        let at = (1..words.len().saturating_sub(1)).find(|&i| is("Condition", &low[i]))?;
        // what is joined after the condition ("... if you bring flour and I will give you bread") is not part of it
        if low[at + 1..].iter().any(|w| is("Connector", w)) {
            return None;
        }
        if low[..at].iter().any(|w| is("Asks", w) || is("Asking", w)) {
            return None;
        }
        let (mut a, _) = super::reading::read_older(&format!("{} {}, {}{mark}", words[at], words[at + 1..].join(" "), words[..at].join(" ")), cx);
        if !clean(&a) {
            return None;
        }
        refer(&mut a, cx);
        super::lines::stand_for(text, &mut a);
        return Some((a, "parts"));
    }
    let (first, main) = text.split_once(", ")?;
    let (word, rest) = first.split_once(' ')?;
    if !listed("Condition").contains(&word.to_lowercase().as_str()) {
        return None;
    }
    let cond = clause(rest, cx).filter(|r| r.utt.act == Act::Assert)?;
    // the clause that follows may be one only the older reader reads ("would you deliver it?")
    let mut r = clause(main, cx).or_else(|| {
        if !main.ends_with('?') {
            return None;
        }
        let a = analyze_plain(main, cx);
        clean(&a).then(|| a.readings.first().cloned()).flatten().filter(|r| r.utt.content.as_ref().is_some_and(|c| c.link.is_none()))
    })?;
    if let Some(f) = r.utt.content.as_mut().and_then(|c| c.frame.as_mut()) {
        f.message = None;
    }
    let would = main.split_whitespace().any(|w| listed("Would").contains(&w.to_lowercase().as_str()));
    let mut content = r.utt.content.take()?;
    let kind = if would { IfKind::Unlikely } else { IfKind::Open };
    // "What would you do if ...?" asks what the one spoken to would do, where the bare line asks advice
    if content.agent == Arg::Speaker && main.split_whitespace().any(|w| w.eq_ignore_ascii_case("you")) {
        content.agent = Arg::Addressee;
        content.frame = None;
    }
    content.link = Some(Box::new(Link { op: Op::If(kind), others: vec![cond.utt.content?], holder: Arg::None }));
    r.utt.content = Some(content);
    Some(whole(text, r, cx))
}
