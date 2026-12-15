//! An indirect question to its direct act (packet 5L4): "Do you know where the inn is?", "Could you
//! tell me if the smith is working today?", "I wonder whether the shop is still open.", "Tell me what
//! you sell." ask what the clause asks: `AskWh` or `AskIf`. The clause that follows the question
//! word or "if" is put back in the order of a question ("where is the inn", "is the smith
//! working today", "what do you sell") and read as a line. A softening modal ("could you tell me")
//! is the polite manner.

use super::super::super::chunk::Form;
use super::super::super::plan::{Number, Person, Tense};
use super::super::super::segment::{Comp, ClauseForm, Link, Segmentation};
use super::super::super::Act;
use super::*;

/// What the asking clause may be, as its own words.
const ASKERS: [&str; 30] = [
    "do you know",
    "would you know",
    "do you happen to know",
    "do you have any idea",
    "can you tell me",
    "could you tell me",
    "would you tell me",
    "will you tell me",
    "can you show me",
    "could you show me",
    "can you let me know",
    "could you let me know",
    "would you let me know",
    "could you explain",
    "i wonder",
    "i was wondering",
    "i am wondering",
    "i would like to know",
    "i want to know",
    "i need to know",
    "i have to know",
    "i would be glad to know",
    "tell me",
    "show me",
    "let me know",
    "please tell me",
    "i would like you to tell me",
    "i would love to know",
    "do you remember",
    "i do not know",
];

const OPERATORS: [&str; 21] = [
    "cannot", "do", "does", "did", "is", "are", "am", "was", "were", "have", "has", "had", "will", "would", "shall",
    "should", "can", "could", "may", "might", "must",
];

/// The clause that follows the asking, put in the order of a question.
fn direct(s: &Segmentation, kid: usize) -> Option<String> {
    let seg = &s.segments[kid];
    let idx = own_idx(s, kid);
    let w = |i: usize| s.words[i].clone();
    let Some(sub) = &seg.subject else {
        // The question word is the subject: "who needs help" keeps its order.
        if matches!(seg.link, Link::Complement(Comp::Wh(_))) {
            return Some(sentence(&idx.iter().map(|i| w(*i)).collect::<Vec<_>>(), '?'));
        }
        return None;
    };
    let head: Vec<String> = idx.iter().filter(|i| **i < sub.start).map(|i| w(*i)).collect();
    let subject: Vec<String> = sub.clone().map(w).collect();
    let between: Vec<String> = idx.iter().filter(|i| **i >= sub.end && **i < seg.verb.start).map(|i| w(*i)).collect();
    let verb: Vec<String> = seg.verb.clone().map(w).collect();
    let after: Vec<String> = idx.iter().filter(|i| **i >= seg.verb.end).map(|i| w(*i)).collect();
    let reading = seg.readings.iter().find(|r| r.form == Form::Statement).or(seg.readings.first())?;
    let g = &reading.group;
    let first = verb.first()?.to_lowercase();
    let operator = OPERATORS.contains(&first.as_str())
        && (g.perfect || g.progressive || g.passive || g.modal.is_some() || g.lemma == "be" || matches!(first.as_str(), "do" | "does" | "did"));
    let mut q = head;
    if operator {
        q.push(first);
        q.extend(subject);
        q.extend(between);
        q.extend(verb[1..].iter().cloned());
    } else {
        let aux = if g.tense == Tense::Past {
            "did"
        } else if reading.person == Person::Third && reading.number == Number::Singular {
            "does"
        } else {
            "do"
        };
        q.push(aux.to_string());
        q.extend(subject);
        q.extend(between);
        q.extend(verb[..verb.len() - 1].iter().cloned());
        q.push(g.lemma.to_string());
    }
    q.extend(after);
    Some(sentence(&q, '?'))
}

pub(super) fn read(ctx: &Ctx, s: &Segmentation) -> Option<Built> {
    let r = root(s)?;
    if s.segments.len() != 2 {
        return None;
    }
    let kid = children(s, r).into_iter().find(|k| matches!(s.segments[*k].link, Link::Complement(Comp::Wh(_) | Comp::Whether(_))))?;
    if s.segments[r].form == ClauseForm::Wh("") {
        return None;
    }
    let asking = own_words(s, r);
    let key = asking.iter().map(|w| w.to_lowercase()).collect::<Vec<_>>().join(" ");
    if !ASKERS.contains(&key.as_str()) {
        return None;
    }
    let q = ctx.sub(&direct(s, kid)?)?;
    if !matches!(q.reading.utt.act, Act::AskWh(_) | Act::AskIf) {
        return None;
    }
    let mut b = built("question", q.reading.utt.clone(), q.reading.certainty, &[&q]);
    if super::polite::opens_polite(&asking) {
        b.manner = manner(Register::Polite);
    }
    Some(b)
}
