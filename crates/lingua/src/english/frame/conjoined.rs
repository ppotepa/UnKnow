//! The frames of conjoined and worded clauses.

use super::*;
use crate::kept::{kept, Store};

/// Join validated assertions. Indices in a message are local, including those in its header; names are interned
/// before who said what is compared. The one checked join of `mcl::graft` (shared header, names interned).
pub(in super::super) fn conjoin(parts: Vec<mcl::Message>) -> Option<mcl::Message> {
    joined_by(Op::And, parts)
}

/// As [`conjoin`], by the joining operator given.
pub(in super::super) fn joined_by(op: Op, parts: Vec<mcl::Message>) -> Option<mcl::Message> {
    use mcl::graft::{graft, Graft, Header};
    if !(2..=4).contains(&parts.len()) { return None; }
    if parts.iter().any(|part| part.validate().is_err()) { return None; }
    let refs: Vec<&mcl::Message> = parts.iter().collect();
    graft(&Graft { op, holder: None, holder_names: Vec::new(), parts: &refs, header: Header::SharedActless, intern: true, one_speaker: true }).ok()
}

/// The openings the composer puts before a clause.
pub(super) const OPENERS: [&str; 4] = ["Be careful. ", "Yes. ", "No. ", "Oh! "];

pub(super) fn parity(e: &Ent) -> Option<bool> {
    match e {
        Ent::Person(n) => Some(n % 2 == 1),
        _ => None,
    }
}

/// The message with the role asked about, for the chart reader (`graph`).
pub(in super::super) fn with_asked(m: &mcl::Message, role: Role) -> Option<mcl::Message> {
    b2::with_asked(m, role)
}

/// What the composer says of a message, as the town's listener would hear it.
pub(crate) fn worded(m: &mcl::Message) -> Option<String> {
    let who = Who { speaker: &Ent::Speaker, addressee: &Ent::Addressee, sex: &parity, name: &super::super::constructions::nobody };
    say(m, &who, Style { contract: true }).ok()
}

/// Whether the composer says the message as the line, contracted ("I'll go.") or in full ("I will go.", packet 6L1).
/// A message may be said by a row of the grammar and by the table of constructions in different words ("Bread, please."
/// and "Can I have bread?" are one request), so the line is a wording of the message when either says it.
pub(in super::super) fn worded_as(m: &mcl::Message, text: &str) -> bool {
    if worded_as_by(m, text) {
        return true;
    }
    if !super::super::realize::from_grammar() {
        return false;
    }
    super::super::realize::set_from_grammar(false);
    let by_table = worded_as_by(m, text);
    super::super::realize::set_from_grammar(true);
    by_table
}

fn worded_as_by(m: &mcl::Message, text: &str) -> bool {
    let said = said_once(m, 0, || worded(m));
    if said.as_deref() == Some(text) {
        return true;
    }
    let who = Who { speaker: &Ent::Speaker, addressee: &Ent::Addressee, sex: &parity, name: &super::super::constructions::nobody };
    // The town's own voice ("this morning", "3 coins") is a wording of the same message (packet 6L9).
    for item in 0..2u8 {
        let set = Setting { item, ..Setting::default() };
        if said_once(m, 1 + item, || say_set(m, &who, Style { contract: true }, super::super::Register::Plain, &set).ok()).as_deref() == Some(text) {
            return true;
        }
    }
    let full = said_once(m, 3, || say(m, &who, Style { contract: false }).ok());
    if full.as_deref() == Some(text) {
        return true;
    }
    // A number written in digits is the number the composer spells ("5 coins", "five coins": packet 6L9).
    let digits = numerals(text);
    if [said.as_ref(), full.as_ref()].into_iter().flatten().any(|s| numerals(s) == digits) {
        return true;
    }
    // A contraction is the same words ("What's your name?", "What is your name?"): the tokens, which spell
    // contractions out, are compared, and the end mark must be the same (6L9).
    let words = |s: &str| -> Vec<String> { tokenize(s).into_iter().map(|t| t.t).filter(|w| w.chars().any(char::is_alphanumeric)).collect() };
    let end = |s: &str| s.trim_end().chars().last();
    // "somebody" is the same word as the composer's "someone"
    let kin = |w: String| match w.as_str() { "somebody" => "someone".to_string(), "anybody" => "anyone".to_string(), _ => w };
    let mine: Vec<String> = words(&numerals(text)).into_iter().map(kin).collect();
    let same = [said.as_ref(), full.as_ref()].into_iter().flatten().any(|s| end(s) == end(text) && words(&numerals(s)).into_iter().map(kin).collect::<Vec<_>>() == mine);
    same
}

/// All of a message that the composer words, the switches of the composer a reader turns, and which of the wordings.
type Asked = (u64, bool, bool, u8, mcl::Act, Ent, Ent, mcl::Certainty, mcl::Source, Vec<Node>, Vec<String>);

thread_local! {
    static SAID: std::cell::RefCell<Store<Asked, Option<String>>> = const { std::cell::RefCell::new(Store::new(32768)) };
}

/// A wording of a message, composed once in a reading ([`super::super::read::call`]): a line is compared with the
/// wordings of the same messages many times over. A composer set up from outside a reading is not kept.
fn said_once(m: &mcl::Message, which: u8, compose: impl FnOnce() -> Option<String>) -> Option<String> {
    let Some(call) = super::super::read::call::number().filter(|_| super::super::constructions::composer_bare()) else { return compose() };
    let (grammar, to) = (super::super::realize::from_grammar(), super::super::constructions::recipient_after_to());
    let key = (call, grammar, to, which, m.act, m.speaker.clone(), m.addressee.clone(), m.certainty, m.source.clone(), m.nodes.clone(), m.names.clone());
    kept(&SAID, &key, compose)
}

/// The line with each number word written as digits ("five coins" to "5 coins"), for comparing two spellings.
pub(super) fn numerals(s: &str) -> String {
    s.split(' ')
        .map(|w| {
            let core = w.trim_end_matches(|c: char| !c.is_alphanumeric());
            let tail = &w[core.len()..];
            match super::super::lexicon::number_word(&core.to_lowercase()) {
                Some(n) if !core.eq_ignore_ascii_case("one") => format!("{n}{tail}"),
                _ => w.to_string(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// The acts to try, the commonest first.
pub(super) const ACTS: [mcl::Act; 37] = {
    use mcl::Act::*;
    [
        Assert, AskIf, Request, Report, Introduce, Confirm, Correct, Warn, Exclaim, Deny, Advise, Order, Forbid, Permit,
        Offer, Promise, Propose, Refuse, Threaten, Announce, Doubt, Praise, Comfort, Tease, Insult, Insist, Invite,
        AskWh, Clarify, Greet, Farewell, Thank, Apologise, Dismiss, Accept, Cancel, NotUnderstood,
    ]
};

/// What a verb group says, as the attributes of an event.
pub(super) fn frame_of(g: &VerbGroup) -> Option<Frame> {
    let mut tense = match g.tense {
        PTense::Past => Some(Tense::Past),
        PTense::Future => Some(Tense::Future),
        PTense::Present => None,
    };
    let mut aspect = None;
    let modality = match g.modal {
        None => Modality::None,
        Some(Modal::Can | Modal::Could) => Modality::Can,
        Some(Modal::May | Modal::Might) => Modality::May,
        Some(Modal::Must) => Modality::Must,
        Some(Modal::Should) => Modality::Should,
        Some(Modal::Would) => return None,
    };
    if g.modal.is_some() {
        if g.perfect {
            tense = Some(Tense::Past);
        } else if tense.is_none() {
            tense = Some(Tense::Now);
        }
    } else if g.perfect && tense.is_none() {
        tense = Some(Tense::Now);
        aspect = Some(Aspect::Done);
    } else if g.perfect {
        aspect = Some(Aspect::Done);
    }
    if g.progressive {
        // "I have been walking": perfect and progressive together (6L1, row "present perfect continuous")
        aspect = Some(if g.perfect && g.modal.is_none() { Aspect::DoneOngoing } else { Aspect::Ongoing });
        if tense.is_none() {
            tense = Some(Tense::Now);
        }
    }
    Some(Frame { tense, aspect, modality, act: None, message: None })
}

/// The frames a verb group may be, the likeliest first: what [`frame_of`] gives, the intention of a bare past or
/// future, and for a modal with a perfect ("can have been") the present perfect, which the composer words so for
/// every modal (a past is worded so only for may, must and should).
pub(in super::super) fn frames_of(g: &VerbGroup) -> Vec<Frame> {
    let Some(f0) = frame_of(g) else { return Vec::new() };
    let mut frames = vec![f0.clone()];
    if f0.modality == Modality::None && matches!(f0.tense, Some(Tense::Past | Tense::Future)) {
        frames.push(Frame { modality: Modality::Intend, ..f0.clone() });
    }
    if g.modal.is_some() && g.perfect {
        frames.push(Frame { tense: Some(Tense::Now), aspect: Some(Aspect::Done), ..f0.clone() });
        // the modal of the act ("could have been" for a proposal): the event has none of its own
        frames.push(Frame { tense: Some(Tense::Now), aspect: Some(Aspect::Done), modality: Modality::None, ..f0 });
    }
    frames
}

/// The frames of a clause of a joined line: those of [`frames_of`] and, for each without an aspect, the habit and
/// the state, which are worded as the bare verb. The composer orders the clauses of a join by the whole message
/// (`canonical`), so the aspect the clause had decides which is first.
pub(super) fn joined_frames(g: &VerbGroup) -> Vec<Frame> {
    let mut out = frames_of(g);
    for f in out.clone() {
        if f.aspect.is_none() {
            out.push(Frame { aspect: Some(Aspect::Habit), ..f.clone() });
            out.push(Frame { aspect: Some(Aspect::State), ..f });
        }
    }
    out
}

pub(super) fn simple_clauses(rest: &str) -> Vec<Clause> {
    thread_local! {
        static MEMO: std::cell::RefCell<std::collections::HashMap<String, Vec<Clause>>> = std::cell::RefCell::new(std::collections::HashMap::new());
    }
    if let Some(v) = MEMO.with(|m| m.borrow().get(rest).cloned()) {
        return v;
    }
    let out = clauses_of(rest);
    MEMO.with(|m| {
        let mut m = m.borrow_mut();
        if m.len() > 4096 {
            m.clear();
        }
        m.insert(rest.to_string(), out.clone());
    });
    out
}

pub(super) fn clauses_of(rest: &str) -> Vec<Clause> {
    let toks = tokenize(rest);
    let words: Vec<String> = toks.iter().enumerate().map(|(i, t)| if t.cap || (i == 0 && is_name(&t.orig)) { t.orig.clone() } else { t.t.clone() }).collect();
    // The segmenter takes a quantity before a noun ("two flour") for a subject and a verb: it cuts the line with
    // "the" in its place, and the quantity is put back into the clauses.
    let quantity = |i: usize| {
        let w = lower(&words[i]);
        (w.parse::<u32>().is_ok() || number_word(&w).is_some()) && words.get(i + 1).is_some_and(|n| n.chars().all(char::is_alphabetic))
    };
    let cut: Vec<String> = (0..words.len()).map(|i| if quantity(i) { "the".to_string() } else { words[i].clone() }).collect();
    let refs: Vec<&str> = cut.iter().map(String::as_str).collect();
    let mut out = Vec::new();
    for mut s in segment(&refs) {
        // the segmentation's words are the line's without its punctuation, "can not" joined: walk the two together
        let kept: Vec<usize> = (0..words.len()).filter(|i| words[*i].chars().any(char::is_alphanumeric)).collect();
        let (mut j, mut k) = (0, 0);
        let mut back = s.words.clone();
        while j < s.words.len() && k < kept.len() {
            let w = cut[kept[k]].to_lowercase();
            if s.words[j].to_lowercase() == w {
                if quantity(kept[k]) || is_name(&words[kept[k]]) || in_place_name(&words, kept[k]) {
                    back[j] = words[kept[k]].clone();
                }
                j += 1;
                k += 1;
            } else if k + 1 < kept.len() && s.words[j].to_lowercase() == format!("{w}{}", cut[kept[k + 1]].to_lowercase()) {
                j += 1;
                k += 2;
            } else {
                break;
            }
        }
        s.words = back;
        // One clause only: a compound subject is two clauses joined by "and" (decision 310), which
        // [`direct_joined`] reads, one subject each; it is no clause of one subject here.
        if s.segments.len() != 1 {
            continue;
        }
        let seg = &s.segments[0];
        if seg.span.start != 0 || seg.span.end != s.words.len() {
            continue;
        }
        for r in &seg.readings {
            let question = r.form == Form::Question;
            let command = r.form == Form::Command;
            if !matches!(r.form, Form::Statement | Form::Question | Form::Command) {
                continue;
            }
            let g = &r.group;
            let simple = VerbGroup { tense: PTense::Present, perfect: false, progressive: false, modal: None, ..g.clone() };
            let Ok(plain) = verb_words(&simple, r.person.clone(), r.number.clone(), &ClauseType::Statement) else { continue };
            let (before, after): (Vec<String>, Vec<String>);
            let mut composed: Option<String> = None;
            if question {
                let Ok(q) = verb_words(g, r.person.clone(), r.number.clone(), &ClauseType::YesNo) else { continue };
                let n = q.words.len();
                let range = seg.verb.end - seg.verb.start;
                if range < n || q.subject_after == 0 || q.subject_after > n {
                    continue;
                }
                let slen = range - n;
                // The subject the cut found: "do not you want" (a contracted negative question) has it after "not", where the
                // composer's "do you not want" has it right after the operator.
                let subj: Vec<String> = match &seg.subject {
                    Some(own) if !own.is_empty() && own.end <= s.words.len() => s.words[own.clone()].to_vec(),
                    _ => s.words[seg.verb.start + q.subject_after..seg.verb.start + q.subject_after + slen].to_vec(),
                };
                // the composer's order of the same words: the subject after the operator
                let mut composed_words: Vec<String> = s.words[..seg.verb.start].to_vec();
                composed_words.extend(q.words[..q.subject_after].iter().cloned());
                composed_words.extend(subj.iter().cloned());
                composed_words.extend(q.words[q.subject_after..].iter().cloned());
                composed_words.extend(s.words[seg.verb.end..].iter().cloned());
                let mut letters = composed_words.join(" ");
                if let Some(first) = letters.chars().next() {
                    letters = first.to_uppercase().chain(letters.chars().skip(1)).collect();
                }
                composed = Some(format!("{letters}?"));
                before = s.words[..seg.verb.start].iter().cloned().chain(subj).collect();
                after = s.words[seg.verb.end..].to_vec();
            } else if command {
                before = vec!["you".to_string()];
                after = s.words[seg.verb.end..].to_vec();
            } else {
                before = s.words[..seg.verb.start].to_vec();
                after = s.words[seg.verb.end..].to_vec();
            }
            let mut w = before.clone();
            w.extend(plain.words);
            w.extend(after.iter().cloned());
            let line = format!("{}.", w.join(" "));
            if !out.iter().any(|c: &Clause| c.line == line && c.group == *g && c.question == question && c.command == command) {
                out.push(Clause { line: composed.unwrap_or(line), group: g.clone(), question, command, before, after });
            }
        }
    }
    out
}

#[cfg(test)]
#[path = "distribute_tests.rs"]
mod distribute_tests;
