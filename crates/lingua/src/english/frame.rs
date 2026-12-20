//! The clause read by its words (packet 5L10, docs/lingua.md#composing-a-sentence): the part of the reader that
//! takes the tense, aspect and modality of a clause from its verb group, the concept from its verb,
//! the roles from the verb's valency, and the act from the way the line is worded.
//!
//! The older parser reads a clause for the roles the town's answers ask for and keeps no tense,
//! aspect or modality; it reads a verb it does not know as `Do` and some wordings of the composer as
//! another act or not at all ("Bread can't be good.", "Yes. Bread is good."). This reader makes the
//! verb group of the clause simple, cuts the rest of the clause into noun groups and prepositional
//! complements, gives them their roles by [`super::roles::fill`], and builds the message of the
//! event the verb names. A reading stands only when the composer, saying the message read, says
//! the line again with the line's own words (the act is the first that does): nothing is made up.
//! An older reading of the town's concepts keeps its act and content and takes the message beside
//! them in [`Frame`]; [`super::adapt::reading_to_mcl`] gives that message.

use super::adapt::reading_to_mcl;
use super::chunk::Form;
use super::constructions::{say, say_set, Setting, Who};
use super::compose::Style;
use super::plan::{ClauseType, Modal, Tense as PTense, VerbGroup};
use super::segment::segment;
use super::token::tokenize;
use super::verbgroup::verb_words;
use super::{Analysis, Content, Frame, LanguageContext, Reading};
use crate::mcl::{self, Aspect, Ent, IfKind, Modality, Tense};

mod b2;
pub(super) use b2::over;

/// Join validated assertions. Indices in a message are local, including
/// those in its header. Intern names before checking who said what.
pub(super) fn conjoin(mut parts: Vec<mcl::Message>) -> Option<mcl::Message> {
    if !(2..=4).contains(&parts.len()) { return None; }
    let mut names = Vec::new();
    let mut args = Vec::new();
    let mut nodes = vec![Node::En(Ent::Unknown)];
    for part in &mut parts {
        part.validate().ok()?;
        let mut map = Vec::new();
        for name in part.names.drain(..) {
            let k = names.iter().position(|n| n == &name).unwrap_or_else(|| {
                names.push(name);
                names.len() - 1
            });
            if k >= mcl::MAX_NAMES { return None; }
            map.push(k as u8);
        }
        let reindex = |entity: &mut Ent| {
            if let Ent::Name(k) = entity { *k = map[*k as usize]; }
        };
        reindex(&mut part.speaker);
        reindex(&mut part.addressee);
        if let mcl::Source::Told(e) = &mut part.source { reindex(e); }
        for node in &mut part.nodes {
            if let Node::En(e) = node { reindex(e); }
        }
        let base = nodes.len() as u8;
        args.push(NodeId(base));
        nodes.extend(shifted(part, base));
    }
    let mut group = parts.into_iter();
    let head = group.next()?;
    if group.any(|p| p.speaker != head.speaker || p.addressee != head.addressee
        || p.certainty != head.certainty || p.source != head.source) { return None; }
    nodes[0] = Node::Op { op: Op::And, args };
    let joined = b2::one_speaker(mcl::Message { nodes, names, ..head });
    joined.validate().ok().map(|_| joined)
}

/// The openings the composer puts before a clause.
const OPENERS: [&str; 4] = ["Be careful. ", "Yes. ", "No. ", "Oh! "];

fn parity(e: &Ent) -> Option<bool> {
    match e {
        Ent::Person(n) => Some(n % 2 == 1),
        _ => None,
    }
}

/// The message with the role asked about, for the chart reader (`graph`).
pub(super) fn with_asked(m: &mcl::Message, role: Role) -> Option<mcl::Message> {
    b2::with_asked(m, role)
}

/// What the composer says of a message, as the town's listener would hear it.
pub(crate) fn worded(m: &mcl::Message) -> Option<String> {
    let who = Who { speaker: &Ent::Speaker, addressee: &Ent::Addressee, sex: &parity, name: &super::constructions::nobody };
    say(m, &who, Style { contract: true }).ok()
}

/// Whether the composer says the message as the line, contracted ("I'll go.") or in full ("I will go.", packet 6L1).
pub(super) fn worded_as(m: &mcl::Message, text: &str) -> bool {
    let said = worded(m);
    if said.as_deref() == Some(text) {
        return true;
    }
    let who = Who { speaker: &Ent::Speaker, addressee: &Ent::Addressee, sex: &parity, name: &super::constructions::nobody };
    // The town's own voice ("this morning", "3 coins") is a wording of the same message (packet 6L9).
    for item in 0..2u8 {
        let set = Setting { item, ..Setting::default() };
        if say_set(m, &who, Style { contract: true }, super::Register::Plain, &set).ok().as_deref() == Some(text) {
            return true;
        }
    }
    let full = say(m, &who, Style { contract: false }).ok();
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

/// The line with each number word written as digits ("five coins" to "5 coins"), for comparing two spellings.
fn numerals(s: &str) -> String {
    s.split(' ')
        .map(|w| {
            let core = w.trim_end_matches(|c: char| !c.is_alphanumeric());
            let tail = &w[core.len()..];
            match super::lexicon::number_word(&core.to_lowercase()) {
                Some(n) if !core.eq_ignore_ascii_case("one") => format!("{n}{tail}"),
                _ => w.to_string(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// The acts to try, the commonest first.
const ACTS: [mcl::Act; 37] = {
    use mcl::Act::*;
    [
        Assert, AskIf, Request, Report, Introduce, Confirm, Correct, Warn, Exclaim, Deny, Advise, Order, Forbid, Permit,
        Offer, Promise, Propose, Refuse, Threaten, Announce, Doubt, Praise, Comfort, Tease, Insult, Insist, Invite,
        AskWh, Clarify, Greet, Farewell, Thank, Apologise, Dismiss, Accept, Cancel, NotUnderstood,
    ]
};

/// What a verb group says, as the attributes of an event.
fn frame_of(g: &VerbGroup) -> Option<Frame> {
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
pub(super) fn frames_of(g: &VerbGroup) -> Vec<Frame> {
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
fn joined_frames(g: &VerbGroup) -> Vec<Frame> {
    let mut out = frames_of(g);
    for f in out.clone() {
        if f.aspect.is_none() {
            out.push(Frame { aspect: Some(Aspect::Habit), ..f.clone() });
            out.push(Frame { aspect: Some(Aspect::State), ..f });
        }
    }
    out
}

/// The simple clauses a line may be: its words with the verb group made present and plain, each
/// with the group it had and whether it was a question.
#[derive(Clone)]
pub(super) struct Clause {
    pub(super) line: String,
    pub(super) group: VerbGroup,
    pub(super) question: bool,
    /// "Avoid you.": no subject, the one spoken to.
    pub(super) command: bool,
    pub(super) before: Vec<String>,
    pub(super) after: Vec<String>,
}

fn simple_clauses(rest: &str) -> Vec<Clause> {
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

fn clauses_of(rest: &str) -> Vec<Clause> {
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
            if question {
                let Ok(q) = verb_words(g, r.person.clone(), r.number.clone(), &ClauseType::YesNo) else { continue };
                let n = q.words.len();
                let range = seg.verb.end - seg.verb.start;
                if range < n || q.subject_after == 0 || q.subject_after > n {
                    continue;
                }
                let slen = range - n;
                let subj: Vec<String> = s.words[seg.verb.start + q.subject_after..seg.verb.start + q.subject_after + slen].to_vec();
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
                out.push(Clause { line, group: g.clone(), question, command, before, after });
            }
        }
    }
    out
}

/// Whether the reading is said with the line's words by the composer.
fn says(r: &Reading, text: &str) -> bool {
    worded_as(&reading_to_mcl(r).0, text)
}

// ----------------------------------------------------------------------- the clause by its words

use super::entry::entries_for;
use super::lexicon::number_word;
use super::morph::{analyse, verb_form, Cat, Features, NForm, VForm};
use super::roles::{fill, Comps, Filled, Role as RRole, Roles};
use crate::mcl::legend::{self, Class};
use crate::mcl::{Attrs, Message, Node, NodeId, Op, Role};

const PREPS: [&str; 10] = ["alongside", "against", "in", "at", "on", "to", "for", "from", "with", "about"];
const DETS: [&str; 7] = ["the", "a", "an", "this", "that", "some", "any"];
/// The possessive determiners the reader takes as the holder of a thing ("my axe": `Desc.of`, 6L7). "her" is
/// a pronoun first and is not read as one.
const POSS: [&str; 5] = ["my", "your", "his", "our", "their"];
/// Words that name a day: they end a noun group before them ("the bread today").
const DAY_WORDS: [&str; 4] = ["today", "yesterday", "tomorrow", "tonight"];
const PRONOUNS: [&str; 18] = [
    "i", "me", "you", "he", "him", "she", "her", "it", "we", "us", "they", "them", "myself", "something", "anything", "someone", "there", "here",
];

fn lower(w: &str) -> String {
    w.to_lowercase()
}

/// The event concept of a verb lemma.
fn event_of(lemma: &str) -> Option<crate::mcl::Concept> {
    entries_for(lemma)
        .filter(|e| e.cat == Cat::Verb)
        .filter_map(|e| e.concept)
        .find(|c| legend::get(*c).is_some_and(|e| e.class == Class::Event))
}

/// The concept of a noun spelt as the words say it, and whether it is plural.
fn noun_concept(words: &[String]) -> Option<(crate::mcl::Concept, bool)> {
    let last = lower(words.last()?);
    for a in analyse(&last) {
        if a.cat != Cat::Noun {
            continue;
        }
        let plural = matches!(a.features, Features::Noun(NForm::Plural));
        let lemma = if words.len() > 1 {
            let mut v: Vec<String> = words[..words.len() - 1].iter().map(|w| lower(w)).collect();
            v.push(a.lemma.to_string());
            v.join(" ")
        } else {
            a.lemma.to_string()
        };
        let found = entries_for(&lemma).filter(|e| e.cat == Cat::Noun).find_map(|e| e.concept);
        if let Some(c) = found {
            return Some((c, plural));
        }
    }
    None
}

fn adjective_concept(w: &str) -> Option<crate::mcl::Concept> {
    let w = lower(w);
    for a in analyse(&w) {
        if a.cat == Cat::Adj {
            if let Some(c) = entries_for(a.lemma).filter(|e| e.cat == Cat::Adj).find_map(|e| e.concept) {
                return Some(c);
            }
        }
    }
    None
}

/// What a pronoun of the third person stands for in the listener's context (packet 6L6): the person, thing or
/// place last spoken of. The context does not know a person's sex, so "he" takes the newest person of an odd
/// number and "she" the newest of an even one (the composer's own parity, `parity`), the newest person of
/// either where there is none of that kind; with nobody spoken of the pronoun stays unknown.
fn bound(w: &str, cx: &LanguageContext) -> Ent {
    let place = |r: &super::Referent| {
        super::adapt::to_legend(r.concept).is_some_and(|c| legend::get(c).is_some_and(|e| e.class == Class::Place))
    };
    let newest = |keep: &dyn Fn(&super::Referent) -> bool| cx.referents.iter().rev().find(|r| keep(r));
    match w {
        "he" | "him" => newest(&|r| r.person && r.id % 2 == 1).or_else(|| newest(&|r| r.person)).map_or(Ent::Unknown, |r| Ent::Person(r.id)),
        "she" | "her" => newest(&|r| r.person && r.id % 2 == 0).or_else(|| newest(&|r| r.person)).map_or(Ent::Unknown, |r| Ent::Person(r.id)),
        "it" => newest(&|r| !r.person && !place(r)).map_or(Ent::Unknown, |r| Ent::Thing(r.id)),
        // "here" is the place where the line is said, when the context says it (docs/lingua.md#message)
        "here" if cx.here.is_some() => cx.here.map_or(Ent::Unknown, Ent::Place),
        // "there" is the place last spoken of in the talk: a named place over a kind of place
        "there" if mention_place(cx).is_some() => mention_place(cx).map_or(Ent::Unknown, Ent::Place),
        _ => newest(&|r| !r.person && place(r)).map_or(Ent::Unknown, |r| Ent::Place(r.id)),
    }
}

/// The world id of the place last mentioned in the talk (`cx.mentions`, newest first).
fn mention_place(cx: &LanguageContext) -> Option<u32> {
    let places = || cx.mentions.iter().filter(|m| m.kind == super::reference::Kind::Place && m.id.is_some());
    places().find(|m| m.concept != crate::concepts::Concept::Place).or_else(|| places().next()).and_then(|m| m.id)
}

/// Whether the words are a place's name of two or more capitalised words whose last is a kind of place ("Market Square").
pub(super) fn place_name(words: &[String]) -> bool {
    let capital = |w: &String| w.chars().next().is_some_and(char::is_uppercase) && w.chars().all(|c| c.is_alphabetic() || c == '\'');
    words.len() >= 2
        && words.iter().all(capital)
        && !words.iter().any(|w| PRONOUNS.contains(&lower(w).as_str()) || DETS.contains(&lower(w).as_str()))
        && noun_concept(&words[words.len() - 1..]).is_some_and(|(c, _)| legend::get(c).is_some_and(|e| e.class == Class::Place))
}

/// Whether word `i` is in a run of capitalised words, not at the start of the line, that names a place ("Market Square").
fn in_place_name(words: &[String], i: usize) -> bool {
    let cap = |w: &String| w.chars().next().is_some_and(char::is_uppercase);
    if i == 0 || !cap(&words[i]) {
        return false;
    }
    let mut a = i;
    while a > 1 && cap(&words[a - 1]) {
        a -= 1;
    }
    let mut b = i + 1;
    while b < words.len() && cap(&words[b]) {
        b += 1;
    }
    b - a >= 2 && place_name(&words[a..b])
}

/// Whether the word is a person's name: capitalised in the line, and no word the lexicon knows.
pub(super) fn is_name(w: &str) -> bool {
    w.chars().next().is_some_and(char::is_uppercase)
        && w.chars().all(|c| c.is_alphabetic() || c == '\'')
        && !PRONOUNS.contains(&lower(w).as_str())
        && !DETS.contains(&lower(w).as_str())
        && entries_for(&lower(w)).next().is_none()
}

/// As [`node_of`], a name of the words being put in `names` and standing as `Ent::Name`. A possessive noun
/// group ("my axe") is not read here (it needs a holder node: [`node_of_h`]).
fn node_of_n(words: &[String], cx: &LanguageContext, names: &mut Vec<String>) -> Option<Node> {
    let mut holder = None;
    node_of_h(words, cx, names, &mut holder).filter(|_| holder.is_none())
}

/// As [`node_of_n`], and a possessive noun group read too: "my axe" is the axe with the speaker as its
/// holder, put in `holder` for the caller to place as a node of its own and point `of` at.
fn node_of_h(words: &[String], cx: &LanguageContext, names: &mut Vec<String>, holder: &mut Option<Ent>) -> Option<Node> {
    let lw: Vec<String> = words.iter().map(|w| lower(w)).collect();
    if words.len() > 1 && POSS.contains(&lw[0].as_str()) {
        let h = match lw[0].as_str() {
            "my" | "our" => Ent::Speaker,
            "your" => Ent::Addressee,
            "his" => bound("he", cx),
            _ => Ent::Unknown,
        };
        let (c, _) = noun_concept(&words[1..])?;
        *holder = Some(h);
        return Some(Node::En(Ent::Desc { concept: c, count: None, qualities: vec![], of: None, given: true }));
    }
    // "Market Square", "North Gate": a place named by capitalised words, the last a kind of place
    let label = if lw.first().is_some_and(|s| s == "the") { &words[1..] } else { words };
    if place_name(label) {
        let name = label.join(" ");
        let k = match names.iter().position(|n| *n == name) {
            Some(k) => k,
            None => {
                names.push(name);
                names.len() - 1
            }
        };
        return Some(Node::En(Ent::Name(u8::try_from(k).ok()?)));
    }
    if let [w] = lw.as_slice() {
        return Some(Node::En(match w.as_str() {
            "i" | "me" | "myself" | "we" | "us" => Ent::Speaker,
            "you" => Ent::Addressee,
            "who" | "what" => Ent::Asked,
            "he" | "him" | "she" | "her" | "it" | "there" | "here" => bound(w, cx),
            "something" | "anything" | "someone" | "somebody" | "anyone" | "anybody" | "they" | "them" => Ent::Unknown,
            _ => {
                let n = lw[0].parse::<u32>().ok().or_else(|| number_word(&lw[0]));
                if let Some(n) = n {
                    return Some(Node::Nu { n, coins: false });
                }
                if noun_concept(words).is_none() && is_name(&words[0]) {
                    let k = match names.iter().position(|n| *n == words[0]) {
                        Some(k) => k,
                        None => {
                            names.push(words[0].clone());
                            names.len() - 1
                        }
                    };
                    return Some(Node::En(Ent::Name(u8::try_from(k).ok()?)));
                }
                let Some((c, plural)) = noun_concept(words) else {
                    // the last resort, with the switch on: the graph of the world's concepts (worldread.rs)
                    return super::worldread::read_noun(words).map(Node::En);
                };
                // dragons, spoken of as a kind: "Dragons live in the mountains." (docs/lingua.md#contracts-of-reading)
                if plural && legend::name_of(c) == "Dragon" {
                    return Some(Node::En(Ent::Kind(c)));
                }
                let plural = plural && super::adapt::from_legend(c).is_some_and(|e| super::adapt::is_plural_group(e, super::Det::Bare, None));
                Ent::Desc { concept: c, count: None, qualities: if plural { super::adapt::plural_quality().into_iter().collect() } else { vec![] }, of: None, given: false }
            }
        }));
    }
    let (given, rest) = match lw[0].as_str() {
        "the" | "this" | "that" => (true, &words[1..]),
        "a" | "an" | "some" | "any" => (false, &words[1..]),
        _ => (false, words),
    };
    let mut count = None;
    let mut rest = rest;
    if let Some(n) = lower(&rest[0]).parse::<u32>().ok().or_else(|| number_word(&lower(&rest[0]))) {
        if rest.len() == 2 && matches!(lower(&rest[1]).as_str(), "coin" | "coins") {
            return Some(Node::Nu { n, coins: true });
        }
        if rest.len() == 1 {
            return Some(Node::Nu { n, coins: false });
        }
        count = u16::try_from(n).ok();
        rest = &rest[1..];
    }
    let Some((c, plural)) = noun_concept(rest) else {
        // the last resort, with the switch on: the graph of the world's concepts (worldread.rs)
        return super::worldread::read_noun(rest).map(Node::En);
    };
    // "apples", "some apples": more than one with no number said (docs/lingua.md#message)
    let mut qualities = vec![];
    if plural && count.is_none() && !given && !matches!(lw[0].as_str(), "a" | "an") && super::adapt::from_legend(c).is_some_and(|e| super::adapt::is_plural_group(e, super::Det::Bare, None)) {
        qualities.extend(super::adapt::plural_quality());
    }
    // "this morning": the one morning that is now (as the adapter reads it)
    if lw[0] == "this" && count.is_none() && legend::get(c).is_some_and(|e| e.class == Class::Time) {
        count = Some(1);
    }
    Some(Node::En(Ent::Desc { concept: c, count, qualities, of: None, given }))
}

/// The complements of a clause's rest, as spans of the roles' words from `at`.
fn comps_of(rest: &[String], at: usize, be: bool) -> Option<Vec<Comps>> {
    let lw: Vec<String> = rest.iter().map(|w| lower(w)).collect();
    let mut out = Vec::new();
    let mut k = 0;
    let np_end = |k: usize| -> Option<usize> {
        let t = lw.get(k)?.as_str();
        if PRONOUNS.contains(&t) {
            return Some(k + 1);
        }
        let numeric = lw[k].parse::<u32>().is_ok() || number_word(t).is_some();
        if DETS.contains(&t) || POSS.contains(&t) || numeric {
            let mut j = k + 1;
            while j < lw.len() && !PREPS.contains(&lw[j].as_str()) && !DETS.contains(&lw[j].as_str()) && !PRONOUNS.contains(&lw[j].as_str()) && !DAY_WORDS.contains(&lw[j].as_str()) {
                j += 1;
            }
            return (j > k + 1).then_some(j);
        }
        // a place named by capitalised words ("at Market Square") is one group
        let mut j = k + 1;
        while j < rest.len() && rest[j].chars().next().is_some_and(char::is_uppercase) {
            j += 1;
        }
        Some(if j > k + 1 && place_name(&rest[k..j]) { j } else { k + 1 })
    };
    while k < lw.len() {
        let t = lw[k].as_str();
        if PREPS.contains(&t) {
            let e = np_end(k + 1)?;
            out.push(Comps::Pp(PREPS.iter().copied().find(|p| *p == t)?, at + k + 1..at + e));
            k = e;
        } else {
            let e = np_end(k)?;
            if be && adjective_concept(&lw[k]).is_some() && e == k + 1 && noun_concept(&rest[k..e]).is_none() {
                out.push(Comps::Adj(at + k..at + e));
            } else {
                out.push(Comps::Np(at + k..at + e));
            }
            k = e;
        }
    }
    Some(out)
}

/// The clause with a trailing frequency taken off ("often", "every day", "daily": the legend's `Often` or `Daily`) and a
/// "here" or "there" that stands before a word of day moved to the end, where the verb's patterns look for it.
fn peel_tail(c: &Clause) -> (Clause, Option<&'static str>) {
    let mut after = c.after.clone();
    let lw: Vec<String> = after.iter().map(|w| lower(w)).collect();
    let n = lw.len();
    let mut freq = None;
    if lw.last().is_some_and(|w| w == "often") {
        after.pop();
        freq = Some("Often");
    } else if lw.last().is_some_and(|w| w == "daily") {
        after.pop();
        freq = Some("Daily");
    } else if n >= 2 && lw[n - 2] == "every" && lw[n - 1] == "day" {
        after.truncate(n - 2);
        freq = Some("Daily");
    }
    let lw: Vec<String> = after.iter().map(|w| lower(w)).collect();
    if let Some(i) = lw.iter().rposition(|w| w == "here" || w == "there") {
        if i + 1 < lw.len() && lw[i + 1..].iter().all(|w| DAY_WORDS.contains(&w.as_str())) {
            let w = after.remove(i);
            after.push(w);
        }
    }
    (Clause { after, ..c.clone() }, freq)
}

/// The message of a clause read by its words alone, with the act left open.
fn clause_message(c: &Clause, f: &Frame, cx: &LanguageContext) -> Option<Message> {
    clause_message_open(c, f, cx).filter(|m| m.validate().is_ok())
}

/// As [`clause_message`], not yet checked for the roles its event needs (a question about one of
/// them leaves it out: "where the inn is").
pub(super) fn clause_message_open(c: &Clause, f: &Frame, cx: &LanguageContext) -> Option<Message> {
    if let Some(m) = clause_message_plain(c, f, cx) {
        return Some(m);
    }
    // A price tail the verb's patterns do not name ("I will kill the boar for 15 coins."): the coins of the same event,
    // as "I'll pay you four coins." has them.
    let (bare, price) = price_tail(c)?;
    let mut m = clause_message_plain(&bare, f, cx)?;
    let mut names = Vec::new();
    let coins = node_of_n(&price, cx, &mut names)?;
    if !matches!(coins, Node::Nu { coins: true, .. }) {
        return None;
    }
    let id = NodeId(m.nodes.len() as u8);
    match m.nodes.first_mut() {
        Some(Node::Ev { roles, .. }) if !roles.iter().any(|(r, _)| *r == Role::Amount) => roles.push((Role::Amount, id)),
        _ => return None,
    }
    m.nodes.push(coins);
    Some(m)
}

/// The clause without a trailing "for N coins", and those three words: the price a clause names after its event.
fn price_tail(c: &Clause) -> Option<(Clause, Vec<String>)> {
    let n = c.after.len();
    if n < 3 || lower(&c.after[n - 3]) != "for" || !matches!(lower(&c.after[n - 1]).as_str(), "coin" | "coins") {
        return None;
    }
    let amount = lower(&c.after[n - 2]);
    if amount.parse::<u32>().is_err() && number_word(&amount).is_none() {
        return None;
    }
    let mut bare = c.clone();
    bare.after.truncate(n - 3);
    Some((bare, c.after[n - 2..].to_vec()))
}

/// The message of a clause by the verb's own patterns (see [`clause_message_open`]).
fn clause_message_plain(c: &Clause, f: &Frame, cx: &LanguageContext) -> Option<Message> {
    if let Some(m) = passive_message(c, f, cx) {
        return Some(m);
    }
    // A frequency ("often", "every day") and a "here" or "there" before a word of day are read apart from the verb's patterns.
    let (peeled, freq) = peel_tail(c);
    let c = &peeled;
    let lemma = c.group.lemma;
    let feel = lemma == "be" && c.after.len() == 1 && lower(&c.after[0]) == "well";
    let concept = if feel { legend::concept("Feel")? } else { event_of(lemma).or_else(|| matches!(lemma, "be").then(|| legend::concept("Be")).flatten())? };
    let name = legend::name_of(concept);
    let be = name == "Be";
    let cost = name == "Cost";
    let sig = legend::signature(concept);
    let allowed = |r: Role| matches!(r, Role::Time | Role::Place) || sig.may.contains(&r) || sig.needs.iter().any(|a| a.contains(&r));
    let mut words: Vec<String> = c.before.clone();
    let ns = words.len();
    words.extend(c.after.iter().cloned());
    // a trailing "there" or "here" is the place of the event, outside the verb's patterns
    let there = c.after.last().is_some_and(|w| matches!(lower(w).as_str(), "there" | "here"));
    // a trailing "until tomorrow" is the time the event lasts to (6L8), outside the verb's patterns too
    let n_after = c.after.len();
    let until = (!there && n_after >= 2 && lower(&c.after[n_after - 2]) == "until" && DAY_WORDS.contains(&lower(&c.after[n_after - 1]).as_str()))
        .then(|| c.after[n_after - 1].clone());
    let feeling = name == "Feel";
    let comps = comps_of(&c.after[..n_after - usize::from(there) - 2 * usize::from(until.is_some())], ns, be || cost || feel || feeling)?;
    let mut r = Roles {
        words: words.clone(),
        cap: vec![false; words.len()],
        mark: Some('.'),
        op: None,
        lemma: Some(lemma.to_string()),
        class: None,
        group: None,
        subject: (ns > 0).then_some(0..ns),
        yes_no: false,
        asked: None,
        filled: Vec::new(),
    };
    r.class = super::frames::valency(lemma).map(|v| v.class);
    fill(&mut r, &comps)?;
    if there {
        r.filled.push(Filled { role: RRole::Place, span: words.len() - 1..words.len() });
    }
    let mut names: Vec<String> = Vec::new();
    let mut roles: Vec<(Role, NodeId)> = Vec::new();
    let mut leaves: Vec<Node> = Vec::new();
    let agentive = sig.needs.iter().any(|a| a.contains(&Role::Agent));
    let mut taken: Vec<Role> = Vec::new();
    let filled: Vec<Filled> = r.filled.clone();
    for Filled { role, span } in filled {
        let mut mr = match role {
            RRole::Agent if be || cost || !agentive => Role::Theme,
            RRole::Agent => Role::Agent,
            RRole::Patient => Role::Patient,
            RRole::Theme => Role::Theme,
            RRole::Recipient => Role::Recipient,
            RRole::Source => Role::Source,
            RRole::Goal => Role::Goal,
            RRole::Place => Role::Place,
            RRole::Time => Role::Time,
            RRole::Instrument => Role::Instrument,
            RRole::Cause => Role::Cause,
            RRole::Purpose => Role::Purpose,
            RRole::Amount => Role::Amount,
            RRole::Quality => Role::Quality,
            RRole::Topic => Role::Topic,
            RRole::Side => Role::Side,
            RRole::Beneficiary => Role::Beneficiary,
            RRole::Manner | RRole::Owner => return None,
        };
        let mut holder = None;
        let node = if feel && span.start >= ns { legend::concept("Good").map(|g| Node::En(Ent::Desc { concept: g, count: None, qualities: vec![], of: None, given: false })) } else { node_of_h(&words[span.clone()], cx, &mut names, &mut holder) };
        let is_adj_comp = comps.iter().any(|k| matches!(k, Comps::Adj(s) if *s == span));
        let node = match node {
            Some(n) => n,
            None if is_adj_comp => Node::En(Ent::Desc { concept: adjective_concept(&words[span.start])?, count: None, qualities: vec![], of: None, given: false }),
            None => return None,
        };
        if (be || feel || feeling) && span.start >= ns && !(be && role == RRole::Place) {
            mr = Role::Quality;
        }
        // A word of time ("earlier", "tomorrow") is the time of the event, whatever the verb's patterns made of it.
        // A day of the week ("on Monday") is a time of the message, whatever the verb or the mood.
        let weekday = matches!(&node, Node::En(Ent::Desc { concept, .. }) if matches!(legend::name_of(*concept), "Monday" | "Tuesday" | "Wednesday" | "Thursday" | "Friday" | "Saturday" | "Sunday"));
        if weekday && span.start > 0 && lower(&words[span.start - 1]) == "on" {
            mr = Role::Time;
        } else if matches!(&node, Node::En(Ent::Desc { concept, .. }) if legend::get(*concept).is_some_and(|e| e.class == Class::Time)) && (!be || matches!(lower(&words[span.start]).as_str(), "this" | "last" | "next") || (there && DAY_WORDS.contains(&lower(&words[span.start]).as_str()))) && !c.command {
            mr = Role::Time;
        }
        // "there" is a place, a goal where the verb needs one ("arrive there")
        if span.len() == 1 && matches!(lower(&words[span.start]).as_str(), "there" | "here") && span.start >= ns {
            mr = Role::Place;
        }
        if cost && matches!(node, Node::Nu { .. }) {
            mr = Role::Amount;
        }
        let open_need = |taken: &[Role]| -> Option<Role> {
            sig.needs.iter().find(|a| !a.iter().any(|r| taken.contains(r))).and_then(|a| a.first().copied())
        };
        if mr == Role::Place {
            // "arrive in the home": the place of an event that needs a goal is its goal
            if let Some(a) = sig.needs.iter().find(|a| !a.iter().any(|r| taken.contains(r)) && !a.contains(&Role::Place)) {
                if a.contains(&Role::Goal) {
                    mr = Role::Goal;
                }
            }
        }
        if !allowed(mr) || taken.contains(&mr) {
            // the role the verb's patterns did not name: the first that the event needs and has not got, else one it may take
            mr = open_need(&taken).or_else(|| sig.may.iter().copied().find(|x| !taken.contains(x)))?;
        }
        taken.push(mr);
        leaves.push(node);
        roles.push((mr, NodeId(leaves.len() as u8)));
        // "my axe": the holder is a node of its own after the thing, and the thing's `of` points at it
        if let Some(h) = holder {
            let at = leaves.len() - 1;
            leaves.push(Node::En(h));
            let id = NodeId(leaves.len() as u8);
            if let Node::En(Ent::Desc { of, .. }) = &mut leaves[at] {
                *of = Some(id);
            }
        }
    }
    // "Do wolves exist?": a beast in the plural with no number that exists is spoken of as a kind
    if name == "Exist" {
        let plural = super::adapt::plural_quality();
        for (role, id) in &roles {
            let Some(leaf) = leaves.get_mut(usize::from(id.0).wrapping_sub(1)) else { continue };
            if *role != Role::Agent {
                continue;
            }
            let kind = match &*leaf {
                Node::En(Ent::Desc { concept, count: None, qualities, of: None, given: false })
                    if legend::get(*concept).map(|e| e.class) == Some(Class::Animal)
                        && !qualities.is_empty()
                        && qualities.iter().all(|q| Some(*q) == plural) => Some(*concept),
                _ => None,
            };
            if let Some(c) = kind {
                *leaf = Node::En(Ent::Kind(c));
            }
        }
    }
    // "I give a loaf every day.": to whom is not said, as an unknown recipient (the old reader leaves it open too)
    // A lone "me" ("Give me") is the one given to, the thing is what is missing: the line is cut short, not whole.
    let person_given = roles.iter().any(|(r, id)| {
        *r == Role::Theme && matches!(leaves.get(usize::from(id.0).wrapping_sub(1)), Some(Node::En(Ent::Speaker | Ent::Addressee | Ent::Name(_))))
    });
    if name == "Give" && !person_given && !roles.iter().any(|(r, _)| *r == Role::Recipient) {
        leaves.push(Node::En(Ent::Unknown));
        roles.push((Role::Recipient, NodeId(leaves.len() as u8)));
    }
    // "I carry the wood every day.": to where is not said, as an unknown goal
    if name == "Bring" && freq.is_some() && !roles.iter().any(|(r, _)| matches!(r, Role::Goal | Role::Recipient)) {
        leaves.push(Node::En(Ent::Unknown));
        roles.push((Role::Goal, NodeId(leaves.len() as u8)));
    }
    if let Some(word) = freq {
        // the frequency is the time of the habit; a line that has another time says no more than the reader holds
        if roles.iter().any(|(r, _)| *r == Role::Time) {
            return None;
        }
        leaves.push(Node::En(Ent::Desc { concept: legend::concept(word)?, count: None, qualities: vec![], of: None, given: false }));
        roles.push((Role::Time, NodeId(leaves.len() as u8)));
    }
    if let Some(day) = until {
        leaves.push(node_of_n(&[day], cx, &mut names)?);
        roles.push((Role::Until, NodeId(leaves.len() as u8)));
    }
    // "Bran stole the bread": from whom is not said, as an unknown source (the composer leaves it out)
    if name == "Steal" && !roles.iter().any(|(r, _)| *r == Role::Source) {
        leaves.push(Node::En(Ent::Unknown));
        roles.push((Role::Source, NodeId(leaves.len() as u8)));
    }
    let attrs = Attrs {
        tense: f.tense.map(|t| (t, None)),
        aspect: f.aspect,
        negative: c.group.negative,
        modality: f.modality,
    };
    let mut nodes = vec![Node::Ev { concept, roles, attrs }];
    nodes.extend(leaves);
    let asked = nodes.iter().any(|n| matches!(n, Node::En(Ent::Asked)));
    let m = Message {
        act: if asked { mcl::Act::AskWh } else { mcl::Act::Assert },
        speaker: Ent::Speaker,
        addressee: Ent::Addressee,
        certainty: mcl::Certainty::Sure,
        source: mcl::Source::None,
        nodes,
        names,
    };
    Some(m)
}

/// "The bread was stolen (by Bran) (yesterday).": the passive, read as the event with the subject as its patient
/// or theme and the doer after "by", else unknown (6L1; the composer says an unknown doer's event so).
fn passive_message(c: &Clause, f: &Frame, cx: &LanguageContext) -> Option<Message> {
    if c.before.is_empty() {
        return None;
    }
    // The segmenter gives either the event's own verb marked passive ("was stolen" as steal), or "be" with the
    // participle after it ("was" + "stolen"; "has been" + "stolen"; "is" + "being repaired", 6L1).
    // "The price is lost.", "The shop is closed.": a participle that is also a quality is the quality after "is",
    // as the worked lines read it; with "been" or "being" it is the passive
    let quality_word = |w: &str| analyse(w).iter().any(|a| a.cat == Cat::Adj);
    let (lemma, from, being) = if c.group.passive && c.group.lemma != "be" {
        if !c.group.perfect && !c.group.progressive && quality_word(&verb_form(c.group.lemma, VForm::Participle)) {
            return None;
        }
        (c.group.lemma, 0, false)
    } else if c.group.lemma == "be" && !c.after.is_empty() {
        let being = lower(&c.after[0]) == "being";
        let at = usize::from(being);
        let part = lower(c.after.get(at)?);
        if !being && !c.group.perfect && quality_word(&part) {
            return None;
        }
        let lemma = analyse(&part).into_iter().find(|a| a.cat == Cat::Verb && matches!(a.features, Features::Verb(VForm::Participle | VForm::Past)))?.lemma;
        (lemma, at + 1, being)
    } else {
        return None;
    };
    let concept = event_of(lemma)?;
    let sig = legend::signature(concept);
    let has = |r: Role| sig.may.contains(&r) || sig.needs.iter().any(|a| a.contains(&r));
    let subject_role = if has(Role::Patient) {
        Role::Patient
    } else if has(Role::Theme) {
        Role::Theme
    } else {
        return None;
    };
    let mut names: Vec<String> = Vec::new();
    let mut leaves = vec![node_of_n(&c.before, cx, &mut names)?];
    let mut roles = vec![(subject_role, NodeId(1))];
    let rest: Vec<String> = c.after[from..].to_vec();
    let lr: Vec<String> = rest.iter().map(|w| lower(w)).collect();
    let mut k = 0;
    let mut agent = Node::En(Ent::Unknown);
    if lr.first().map(String::as_str) == Some("by") {
        let end = lr.iter().position(|w| DAY_WORDS.contains(&w.as_str())).unwrap_or(lr.len());
        agent = node_of_n(&rest[1..end], cx, &mut names)?;
        k = end;
    }
    leaves.push(agent);
    roles.push((Role::Agent, NodeId(leaves.len() as u8)));
    if k < lr.len() {
        if k + 1 != lr.len() || !DAY_WORDS.contains(&lr[k].as_str()) {
            return None;
        }
        leaves.push(node_of_n(&rest[k..], cx, &mut names)?);
        roles.push((Role::Time, NodeId(leaves.len() as u8)));
    }
    if legend::name_of(concept) == "Steal" {
        leaves.push(Node::En(Ent::Unknown));
        roles.push((Role::Source, NodeId(leaves.len() as u8)));
    }
    let aspect = if being || c.group.progressive { Some(mcl::Aspect::Ongoing) } else { f.aspect.or(c.group.perfect.then_some(mcl::Aspect::Done)) };
    let attrs = Attrs { tense: f.tense.map(|t| (t, None)), aspect, negative: c.group.negative, modality: f.modality };
    let mut nodes = vec![Node::Ev { concept, roles, attrs }];
    nodes.extend(leaves);
    Some(Message { act: mcl::Act::Assert, speaker: Ent::Speaker, addressee: Ent::Addressee, certainty: mcl::Certainty::Sure, source: mcl::Source::None, nodes, names })
}

/// Whether the listener has every concept of the message (of the 115 a villager says it must be in the
/// vocabulary; the rest the reader understands always).
pub(super) fn message_known(m: &Message, cx: &LanguageContext) -> bool {
    let known = |c: crate::mcl::Concept| match super::adapt::from_legend(c) {
        Some(e) => !super::Concept::ALL.contains(&e) || cx.knows.binary_search(&e).is_ok(),
        None => true,
    };
    m.nodes.iter().all(|n| match n {
        Node::Ev { concept, .. } => known(*concept),
        Node::En(Ent::Desc { concept, .. }) => known(*concept),
        _ => true,
    })
}

/// The act of the town's older frame nearest to an act of MCL.
pub(super) fn old_act(a: mcl::Act) -> super::Act {
    use mcl::Act as A;
    match a {
        A::AskIf => super::Act::AskIf,
        A::AskWh => super::Act::AskWh(super::Wh::What),
        A::Request => super::Act::Request,
        A::Offer => super::Act::Offer,
        A::Promise => super::Act::Promise,
        A::Propose => super::Act::Propose,
        A::Refuse => super::Act::Refuse,
        A::Warn => super::Act::Warn,
        A::Exclaim => super::Act::Exclaim,
        A::Clarify => super::Act::Clarify,
        _ => super::Act::Assert,
    }
}

/// Whether an act could be worded as the line is, by what the composer adds to a clause under it: a modal
/// (request, order, permission, offer, advice, proposal), the future (promise, threat, refusal), a
/// negation (denial, refusal, prohibition) and an opening ("Yes.", "No.", "Be careful.", "Oh!").
fn act_fits(act: mcl::Act, g: &VerbGroup, command: bool, text: &str) -> bool {
    use mcl::Act as A;
    let opens = |o: &str| text.starts_with(o);
    match act {
        A::Order | A::Invite | A::Forbid if command => true,
        _ if command => matches!(act, A::Assert),
        A::Request | A::Offer | A::Permit | A::Order | A::Invite | A::Advise | A::Forbid if g.modal.is_none() => false,
        A::Promise | A::Threaten if g.tense != PTense::Future => false,
        A::Refuse if g.tense != PTense::Future || !g.negative => false,
        A::Deny if !g.negative => false,
        A::Confirm => opens("Yes. "),
        A::Correct => opens("No. "),
        A::Warn => opens("Be careful. "),
        A::Exclaim => opens("Oh! "),
        _ => true,
    }
}

/// The line without its "any" ("Do you have any bread?" to "Do you have bread?"), when it has one.
fn without_any(text: &str) -> Option<String> {
    let words: Vec<&str> = text.split(' ').collect();
    let i = words.iter().position(|w| w.eq_ignore_ascii_case("any"))?;
    let mut out: Vec<String> = words.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, w)| w.to_string()).collect();
    if i == 0 {
        let mut cs = out[0].chars();
        let first: String = cs.next()?.to_uppercase().chain(cs).collect();
        out[0] = first;
    }
    Some(out.join(" "))
}

/// MCL has no "no" before a thing: "I have no bread." is the message of "I don't have bread." (6L9). The line
/// with "have no" or "has no" said with the negation on the verb, or none when it has neither.
fn without_no(text: &str) -> Option<String> {
    let words: Vec<&str> = text.split(' ').collect();
    let i = words.iter().position(|w| w.eq_ignore_ascii_case("no"))?;
    let verb = words.get(i.checked_sub(1)?)?.to_lowercase();
    let neg = match verb.as_str() {
        "have" => "don't have",
        "has" => "doesn't have",
        _ => return None,
    };
    let mut out: Vec<String> = words[..i - 1].iter().map(|w| w.to_string()).collect();
    out.push(neg.to_string());
    out.extend(words[i + 1..].iter().map(|w| w.to_string()));
    Some(out.join(" "))
}

/// The act a statement of the speaker's own deed is said under (docs/lingua.md#contracts-of-reading): "I will kill the boar." (the simple
/// future, the speaker the agent of the event) promises it and "I can kill the boar." offers it. A question, a negation, a
/// condition, a report and a quotation (their first node is no event, or the event is negated) are no such act.
pub(super) fn takes_up(m: &Message) -> Option<mcl::Act> {
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    // Only a deed a posted request or a trade can hold: a perception, a state or a movement ("I can see it.", "I will go
    // home.", "I can help you.") stays a statement. A deed with a price ("I can do it for 15 coins.") is a trade as well.
    let held = matches!(legend::name_of(*concept), "Kill" | "Hunt" | "Cut" | "Bring" | "Build" | "Sell" | "Buy" | "Give" | "Lend" | "Pay" | "Labour")
        || roles.iter().any(|(r, _)| *r == Role::Amount);
    if !held || m.act != mcl::Act::Assert || attrs.negative || attrs.aspect.is_some() {
        return None;
    }
    let agent = roles.iter().find(|(r, _)| *r == Role::Agent)?.1;
    if !matches!(m.nodes.get(usize::from(agent.0)), Some(Node::En(Ent::Speaker))) {
        return None;
    }
    if attrs.modality == Modality::Can && attrs.tense.is_none_or(|t| t.0 == Tense::Now) {
        Some(mcl::Act::Offer)
    } else if attrs.modality == Modality::None && attrs.tense.is_some_and(|t| t.0 == Tense::Future)
        && legend::name_of(*concept) != "Buy" {
        Some(mcl::Act::Promise)
    } else {
        None
    }
}

/// The reading of a message that the composer says as the line, under the first act that does.
fn found(m: &Message, c: &Clause, text: &str, f: &Frame) -> Option<Reading> {
    let asks = text.ends_with('?');
    for act in takes_up(m).into_iter().chain(ACTS) {
        if asks != matches!(act, mcl::Act::AskIf | mcl::Act::AskWh | mcl::Act::Request | mcl::Act::Clarify) || !act_fits(act, &c.group, c.command, text) {
            continue;
        }
        let cand = Message { act, ..m.clone() };
        // MCL has no "any": a line that says it ("Do you have any bread?") is the message that says the line without it.
        if worded_as(&cand, text) || (without_any(text).is_some_and(|t| worded_as(&cand, &t))) || without_no(text).is_some_and(|t| worded_as(&cand, &t)) {
            let event = cand.nodes.iter().find_map(|n| match n {
                Node::Ev { concept, .. } => super::adapt::from_legend(*concept),
                _ => None,
            });
            let mut content = Content::new(event.unwrap_or(super::Concept::Do));
            content.frame = Some(Frame { message: Some(Box::new(cand)), ..f.clone() });
            let mut old = old_act(act);
            if act == mcl::Act::AskWh {
                // the question word of the line (a message has only the asked role)
                let core = OPENERS.iter().find_map(|o| text.strip_prefix(o)).unwrap_or(text);
                old = super::Act::AskWh(match core.split(' ').next().map(lower).as_deref() {
                    Some("who" | "whom") => super::Wh::Who,
                    Some("whose") => super::Wh::Whose,
                    Some("where") => super::Wh::Where,
                    Some("when") => super::Wh::When,
                    Some("why") => super::Wh::Why,
                    _ => super::Wh::What,
                });
            }
            return Some(Reading { utt: super::Utterance { act: old, content: Some(content), cue: None }, confidence: 70, certainty: super::Certainty::Sure });
        }
    }
    None
}

/// The reading of the line by its words alone, when the composer says it back with them.
fn direct(text: &str, cx: &LanguageContext) -> Option<Reading> {
    // "here" is the place of the talk (`cx.here`, docs/lingua.md#message). The composer words a place it holds only by an id
    // as "there", so the line is read with "there" for "here" and that place the one last spoken of.
    if let Some(id) = cx.here {
        let lc = lower(text);
        if lc.split(|c: char| !c.is_alphabetic()).any(|w| w == "here") {
            let mut there = String::with_capacity(text.len() + 1);
            let mut word = String::new();
            let flush = |word: &mut String, out: &mut String| {
                out.push_str(&if word.eq_ignore_ascii_case("here") { word.replace("here", "there").replace("Here", "There") } else { std::mem::take(word) });
                word.clear();
            };
            for ch in text.chars() {
                if ch.is_alphabetic() {
                    word.push(ch);
                } else {
                    flush(&mut word, &mut there);
                    there.push(ch);
                }
            }
            flush(&mut word, &mut there);
            let mut at = cx.clone();
            at.here = None;
            at.mentions.insert(0, super::reference::Mention { kind: super::reference::Kind::Place, concept: crate::concepts::Concept::Place, name: None, id: Some(id), coins: None, plural: false, said: None });
            return direct_text(&there, &at);
        }
    }
    direct_text(text, cx)
}

fn direct_text(text: &str, cx: &LanguageContext) -> Option<Reading> {
    // "I have no bread." is read as "I don't have bread." and said back either way (`found`)
    let negated = without_no(text);
    let mut cores: Vec<&str> = vec![text];
    if let Some(n) = negated.as_deref() {
        cores.push(n);
    }
    for o in OPENERS {
        if let Some(rest) = text.strip_prefix(o) {
            cores.push(rest);
        }
    }
    for core in cores {
        for c in simple_clauses(core) {
            for f in frames_of(&c.group) {
                let Some(m) = clause_message(&c, &f, cx) else { continue };
                if !message_known(&m, cx) {
                    continue;
                }
                if let Some(r) = found(&m, &c, text, &f) {
                    return Some(r);
                }
            }
        }
        if let Some(r) = wh_fronted(core, text, cx) {
            return Some(r);
        }
        if let Some(r) = direct_joined(core, text, cx) {
            return Some(r);
        }
    }
    None
}

/// The roles a fronted question word may ask for, the likeliest first.
pub(super) fn fronted_roles(wh: &str) -> &'static [Role] {
    match wh {
        "where" => &[Role::Place, Role::Goal, Role::Source],
        "when" => &[Role::Time],
        "what" => &[Role::Theme, Role::Patient, Role::Topic],
        "who" | "whom" => &[Role::Patient, Role::Recipient, Role::Theme],
        _ => &[],
    }
}

/// "Where can I find the smith?", "What do you want?": the question word fronted before the subject, read as the
/// clause without it with that role asked, when the composer says the question back as the line.
fn wh_fronted(core: &str, text: &str, cx: &LanguageContext) -> Option<Reading> {
    if !core.ends_with('?') {
        return None;
    }
    for c in simple_clauses(core) {
        if !c.question || c.before.len() < 2 {
            continue;
        }
        // "How often do I come here?": the time asked of a habit (docs/lingua.md#message)
        if lower(&c.before[0]) == "how" && lower(&c.before[1]) == "often" && c.before.len() > 2 {
            let inner = Clause { before: c.before[2..].to_vec(), ..c.clone() };
            for f in frames_of(&c.group) {
                let Some(open) = clause_message_open(&inner, &f, cx) else { continue };
                let Some(mut m) = b2::with_asked(&open, Role::Time) else { continue };
                if let Some(Node::Ev { attrs, .. }) = m.nodes.first_mut() {
                    attrs.aspect = Some(Aspect::Habit);
                }
                if !message_known(&m, cx) || m.validate().is_err() {
                    continue;
                }
                if let Some(r) = found(&m, &c, text, &f) {
                    return Some(r);
                }
            }
        }
        let roles = fronted_roles(&lower(&c.before[0]));
        if roles.is_empty() {
            continue;
        }
        // "Who is the baker?": the question word is the subject and the rest its complement
        if c.group.lemma == "be" && matches!(lower(&c.before[0]).as_str(), "who" | "what") {
            let after: Vec<String> = c.before[1..].iter().chain(c.after.iter()).cloned().collect();
            let asked = Clause { before: vec![c.before[0].clone()], after, ..c.clone() };
            for f in frames_of(&c.group) {
                if let Some(m) = clause_message(&asked, &f, cx).filter(|m| message_known(m, cx)) {
                    if let Some(r) = found(&m, &c, text, &f) {
                        return Some(r);
                    }
                }
            }
        }
        let inner = Clause { before: c.before[1..].to_vec(), ..c.clone() };
        for f in frames_of(&c.group) {
            let Some(open) = clause_message_open(&inner, &f, cx) else { continue };
            for role in roles {
                let Some(m) = b2::with_asked(&open, *role) else { continue };
                if !message_known(&m, cx) {
                    continue;
                }
                if let Some(r) = found(&m, &c, text, &f) {
                    return Some(r);
                }
            }
        }
    }
    None
}

// ----------------------------------------------------------------------- joined clauses

/// The clauses a segment of a cut line may be: its own words, the link word and the dependents left out.
fn seg_clauses(s: &super::segment::Segmentation, i: usize) -> Vec<Clause> {
    use super::segment::Link;
    let seg = &s.segments[i];
    let skip = match seg.link {
        Link::Subordinate(w) => w.split_whitespace().count().max(1),
        Link::Coordinate(_) | Link::Complement(_) => 1,
        _ => 0,
    };
    let own: Vec<usize> = (seg.span.start..seg.span.end)
        .filter(|w| !s.segments.iter().enumerate().any(|(j, d)| j != i && d.parent == Some(i) && d.span.contains(w)))
        .filter(|w| match seg.link_at {
            Some(f) => !(*w >= f && *w < f + skip),
            None => true,
        })
        .collect();
    let mut out = Vec::new();
    for r in &seg.readings {
        if r.form != Form::Statement {
            continue;
        }
        let before: Vec<String> = own.iter().filter(|w| **w < seg.verb.start).map(|w| s.words[*w].clone()).collect();
        let after: Vec<String> = own.iter().filter(|w| **w >= seg.verb.end).map(|w| s.words[*w].clone()).collect();
        out.push(Clause { line: String::new(), group: r.group.clone(), question: false, command: false, before, after });
    }
    out
}

/// A message of a clause alone, with its nodes put behind `base` others.
pub(super) fn shifted(m: &Message, base: u8) -> Vec<Node> {
    shifted_n(m, base, 0)
}

/// As [`shifted`], the names put behind `noff` others.
fn shifted_n(m: &Message, base: u8, noff: u8) -> Vec<Node> {
    let sh = |id: NodeId| NodeId(id.0 + base);
    m.nodes
        .iter()
        .map(|n| match n {
            Node::Ev { concept, roles, attrs } => Node::Ev { concept: *concept, roles: roles.iter().map(|(r, id)| (*r, sh(*id))).collect(), attrs: *attrs },
            Node::Op { op, args } => Node::Op { op: *op, args: args.iter().map(|a| sh(*a)).collect() },
            Node::En(Ent::Desc { concept, count, qualities, of, given }) => {
                Node::En(Ent::Desc { concept: *concept, count: *count, qualities: qualities.clone(), of: of.map(sh), given: *given })
            }
            Node::En(Ent::Name(k)) => Node::En(Ent::Name(*k + noff)),
            other => other.clone(),
        })
        .collect()
}

/// A line of two clauses joined by and, or, because, so that, before, after or while.
fn direct_joined(core: &str, text: &str, cx: &LanguageContext) -> Option<Reading> {
    use super::segment::Link;
    let toks = tokenize(core);
    let words: Vec<String> = toks.iter().map(|t| if t.cap { t.orig.clone() } else { t.t.clone() }).collect();
    let refs: Vec<&str> = words.iter().map(String::as_str).collect();
    for s in segment(&refs) {
        if s.segments.len() != 2 || s.segments.iter().any(|g| g.span.start != 0 && g.span.end != s.words.len() && g.parent.is_none()) {
            continue;
        }
        let Some(r) = s.segments.iter().position(|g| g.parent.is_none() && g.link == Link::Root) else { continue };
        let c = 1 - r;
        if s.segments[c].parent != Some(r) {
            continue;
        }
        let op = match s.segments[c].link {
            Link::Coordinate("and") => Op::And,
            Link::Coordinate("or") => Op::Or,
            Link::Subordinate("because") => Op::Because,
            Link::Subordinate("so that") => Op::SoThat,
            Link::Subordinate("before") => Op::Before,
            Link::Subordinate("after") => Op::After,
            Link::Subordinate("while") => Op::While,
            _ => continue,
        };
        for main in seg_clauses(&s, r) {
            for fm in joined_frames(&main.group) {
                let Some(mm) = clause_message(&main, &fm, cx).filter(|m| m.names.is_empty()) else { continue };
                for sub in seg_clauses(&s, c) {
                    for fs in joined_frames(&sub.group) {
                        let Some(ms) = clause_message(&sub, &fs, cx).filter(|m| m.names.is_empty()) else { continue };
                        // the composer puts the clauses in its own order (a negated one after the others): both orders
                        for swap in [false, true] {
                            let (first, second) = if swap { (&ms, &mm) } else { (&mm, &ms) };
                            let mut nodes = vec![Node::Op { op, args: vec![NodeId(1), NodeId(1 + first.nodes.len() as u8)] }];
                            nodes.extend(shifted(first, 1));
                            nodes.extend(shifted(second, 1 + first.nodes.len() as u8));
                            // the entities of the clauses as they are (each its own node: "you ... from you"), then
                            // the speaker and the addressee as one node each
                            let apart = Message { nodes, ..mm.clone() };
                            for m in [apart.clone(), b2::one_speaker(apart)] {
                                if m.validate().is_err() || !message_known(&m, cx) {
                                    continue;
                                }
                                if let Some(r) = found(&m, &main, text, &fm) {
                                    return Some(r);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    None
}


/// Whether the older reading names another event than the line's verb does (a verb it does not know is read as `Do`, `attack` as `Do`).
/// `steal` is read as `Steal`; a `Take` is not accepted for it: `Take` is only the general view of a theft, not the same event.
fn collapsed(r: &Reading, text: &str) -> bool {
    let Some(c) = r.utt.content.as_ref() else { return true };
    let old = super::adapt::to_legend(c.pred);
    let same = |x: crate::mcl::Concept| Some(x) == old;
    simple_clauses(text).iter().any(|k| event_of(k.group.lemma).is_some_and(|x| !same(x)) || (k.group.lemma != "be" && old.is_some_and(|o| legend::name_of(o) == "Be")))
}

// The analysis of a line, with the whole message of the line's words where the composer does not
// say the older parser's reading with them and does say this one. An older reading of the town's
// concepts keeps its act and its content (the town's answers rest on them) and takes the message
// beside them, which is what [`reading_to_mcl`] gives; an older reading that is none, or that names
// another event than the line's verb, is replaced.
thread_local! {
    static ENABLED: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
}

/// The switch of packet 5L10: with it off (this thread) the reader is the older parser alone, as before the packet.
pub fn set_enabled(on: bool) {
    ENABLED.with(|e| e.set(on));
}

/// Whether the new reader is on (it is, by default).
pub fn enabled() -> bool {
    ENABLED.with(|e| e.get())
}

/// Whether the line has a word the older reading binds otherwise than this reader does: a pronoun the listener
/// has a referent for (the older parser takes the newest), and "flour", which the older lexicon has as the wheat and
/// the legend as the flour.
fn has_own_binding(text: &str, cx: &LanguageContext) -> bool {
    tokenize(text).iter().any(|t| match t.t.as_str() {
        "he" | "him" | "she" | "her" | "it" | "there" | "here" => !cx.referents.is_empty(),
        "flour" => true,
        _ => false,
    })
}

/// The words of a line as MCL keeps them: lower case, contractions open, and what the message does not carry left out
/// (articles, "please", "just", "a loaf of", "possibly"), "could" as "can", "going to" as "will", "this" as "the",
/// the part of the night or the day as the day.
fn loose(text: &str) -> String {
    let mut t = format!(" {} ", text.to_lowercase().replace(['?', '.', ',', '!'], " "));
    for (from, to) in [
        ("'ll ", " will "), ("'m ", " am "), ("n't ", " not "), ("'d ", " would "), ("'s ", " is "), ("'re ", " are "), ("won't", "will not"),
        (" am going to ", " will "), (" is going to ", " will "), (" are going to ", " will "), (" could ", " can "), (" would ", " will "),
        (" a loaf of ", " "), (" a few ", " "), (" a piece of ", " "), (" please ", " "), (" just ", " "), (" possibly ", " "), (" this ", " the "),
        (" that ", " the "), (" tonight ", " today "), (" last night ", " yesterday "), (" this morning ", " today "), (" anyone ", " someone "),
        (" any ", " "), (" there ", " "), (" nearby ", " near "),
    ] {
        while t.contains(from) {
            t = t.replace(from, to);
        }
    }
    t.split_whitespace().filter(|w| !matches!(*w, "a" | "an" | "the" | "and" | "oh")).collect::<Vec<_>>().join(" ")
}

/// Whether the composer says the message as the line, up to [`loose`].
fn loosely_said(m: &Message, text: &str) -> bool {
    let want = loose(text);
    let who = Who { speaker: &Ent::Speaker, addressee: &Ent::Addressee, sex: &parity, name: &super::constructions::nobody };
    [true, false].iter().any(|c| say(m, &who, Style { contract: *c }).ok().is_some_and(|s| loose(&s) == want))
}

/// The older reading's message as the frame message, when it lost nothing and the composer says it as the line.
fn adopt_old_message(text: &str, a: &mut Analysis) {
    let Some(mut first) = a.readings.first().cloned() else { return };
    if first.utt.content.is_none() || !a.unknown.is_empty() || a.unsupported.is_some() {
        return;
    }
    let (message, lost) = reading_to_mcl(&first);
    if !lost.0.is_empty() || message.validate().is_err() {
        return;
    }
    let said = worded_as(&message, text) || without_any(text).is_some_and(|t| worded_as(&message, &t)) || without_no(text).is_some_and(|t| worded_as(&message, &t)) || loosely_said(&message, text);
    if !said {
        return;
    }
    if let Some(c) = first.utt.content.as_mut() {
        c.frame = Some(Frame { tense: None, aspect: None, modality: Modality::None, act: None, message: Some(Box::new(message)) });
    }
    a.readings[0] = first.clone();
    if let Some(s) = a.sentences.first_mut() {
        *s = first;
    }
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
    let b2 = b2::direct(text, cx).or_else(|| b2::plain_of(text).and_then(|p| b2::direct(&p, cx).or_else(|| direct(&p, cx))));
    if let (Some(first), true) = (a.readings.first(), b2.is_some()) {
        keep = first.utt.content.is_some() && a.unknown.is_empty() && a.unsupported.is_none() && !collapsed(first, text);
    }
    if b2.is_none() {
    if let Some(first) = a.readings.first() {
        // A formula ("See you.", "I refuse.") the older parser reads for what it is has no clause to read again.
        if first.utt.content.is_none() && matches!(first.utt.act, super::Act::Greet | super::Act::Farewell | super::Act::Thank | super::Act::Apologize) || (first.utt.act == super::Act::Refuse && lower(text).trim_end_matches('.') == "i refuse") {
            return;
        }
        if a.unknown.is_empty() && a.unsupported.is_none() && first.utt.content.is_some() {
            keep = !collapsed(first, text);
            // A plain present statement or question that the older parser reads whole (no place that may be a goal, no
            // copula that may be a feeling) has no tense, aspect or modality to add: it stands as it is.
            let c = first.utt.content.as_ref();
            let simple = matches!(first.utt.act, super::Act::Assert | super::Act::AskIf)
                && c.is_some_and(|c| c.place == super::Arg::None && c.pred != super::Concept::Be)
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
    let direct_reading = b2.or_else(|| direct(text, cx));
    // A learner's slip ("He goed home.", 6L4): the line with one slip mended is read, when the line itself is not.
    let direct_reading = direct_reading.or_else(|| if old_stands { None } else { super::constructions::errors::mend(text).iter().find_map(|t| direct(t, cx)) });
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
        let mut act = super::adapt::mcl_act(first.utt.act);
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
        if let Some(c) = first.utt.content.as_mut() {
            c.frame = Some(Frame { tense: None, aspect: None, modality: Modality::None, act: None, message: Some(Box::new(message)) });
        }
        a.readings[0] = first.clone();
        if let Some(s) = a.sentences.first_mut() {
            *s = first;
        }
        return;
    }
    a.readings = vec![r.clone()];
    a.sentences = vec![r];
    a.unknown = Vec::new();
    a.class_only = Vec::new();
    a.unsupported = None;
    a.missing = Vec::new();
    a.alternatives = Vec::new();
}



#[cfg(test)]
mod switch_tests {
    use super::*;
    use crate::english::{read, Engine, LanguageEngine};

    const SAMPLE: [&str; 8] = [
        "Do you have bread?", "I need ten coins.", "I'm going to the shop.", "Is the bridge safe?",
        "Could I buy wood?", "I can't help you.", "See you.", "Bread can't be good.",
    ];

    #[test]
    fn switched_off_the_readings_are_the_older_parsers() {
        let cx = LanguageContext::everything();
        set_enabled(false);
        for l in SAMPLE {
            let off = Engine.analyze(l, &cx).readings;
            let old = read::analyze_piece(l, &cx).readings;
            assert_eq!(off, old, "{l}");
        }
        set_enabled(true);
        assert!(enabled());
        // on: a line the older parser does not read is read
        assert!(!Engine.analyze("Bread can't be good.", &cx).readings.is_empty());
    }
}

#[cfg(test)]
mod steal_tests {
    use super::*;
    use crate::english::{read, Engine, LanguageEngine};

    /// The name of the event of the message the reader gives a line, and whether the line is negated.
    fn event_name(line: &str) -> (String, bool) {
        let a = Engine.analyze(line, &LanguageContext::everything());
        let r = a.readings.first().unwrap_or_else(|| panic!("no reading of {line}"));
        let m = r.utt.content.as_ref().and_then(|c| c.frame.as_ref()).and_then(|f| f.message.as_ref()).unwrap_or_else(|| panic!("no message of {line}"));
        m.nodes
            .iter()
            .find_map(|n| match n {
                Node::Ev { concept, attrs, .. } => Some((legend::name_of(*concept).to_string(), attrs.negative)),
                _ => None,
            })
            .unwrap_or_else(|| panic!("no event in {line}"))
    }

    #[test]
    fn a_theft_stays_a_theft_in_the_message_and_a_taking_stays_a_taking() {
        assert_eq!(event_name("Mara stole the bread.").0, "Steal");
        assert_eq!(event_name("Mara took the bread.").0, "Take");
    }

    #[test]
    fn a_taking_that_is_not_a_theft_is_not_collapsed_into_one() {
        // The older reading says Steal for the theft; it is not accepted as the line's event for a taking, nor the other way.
        let cx = LanguageContext::everything();
        let stole = read::analyze_piece("Mara stole the bread.", &cx);
        let took = read::analyze_piece("Mara took the bread.", &cx);
        assert!(!collapsed(stole.readings.first().expect("a reading"), "Mara stole the bread."));
        assert!(!collapsed(took.readings.first().expect("a reading"), "Mara took the bread."));
        assert!(collapsed(took.readings.first().expect("a reading"), "Mara stole the bread."));
    }
}

#[cfg(test)]
mod probe_clauses {
    use super::*;
    #[test]
    #[ignore]
    fn clauses() {
        let cx = LanguageContext::everything();
        for l in std::env::var("PROBE").unwrap_or_default().split('|') {
            let toks = tokenize(l);
            let w: Vec<String> = toks.iter().map(|t| t.t.clone()).collect();
            let refs: Vec<&str> = w.iter().map(String::as_str).collect();
            for sg in segment(&refs) {
                eprintln!("CL seg {l:?}: words {:?} segs {:?}", sg.words, sg.segments.iter().map(|x| (x.span.clone(), x.verb.clone(), x.form, x.readings.len())).collect::<Vec<_>>());
            }
            for c in simple_clauses(l) {
                for f in frames_of(&c.group) {
                    let m = clause_message(&c, &f, &cx);
                    eprintln!("CL {l:?}: before {:?} after {:?} group {:?} -> {:?} said {:?}", c.before, c.after, c.group.lemma, m.as_ref().map(|m| m.spell().replace('\n', " ")), m.as_ref().and_then(|m| worded(m)));
                }
            }
        }
    }
}

#[cfg(test)]
mod probe_town {
    use super::*;
    use crate::english::{Engine, LanguageEngine};
    /// Prints, for each line of `PROBE` (split by `|`), whether the frame reader reads it with the town's listener and what the clause reader makes of it.
    #[test]
    #[ignore]
    fn town_lines() {
        let cx = LanguageContext::everything();
        for l in std::env::var("PROBE").unwrap_or_default().split('|') {
            let a = Engine.analyze(l, &cx);
            let has = a.readings.first().and_then(|r| r.utt.content.as_ref()).and_then(|c| c.frame.as_ref()).and_then(|f| f.message.as_ref()).map(|m| m.spell().replace('\n', " "));
            eprintln!("TL {l:?}: direct {} message {:?}", direct(l, &cx).is_some(), has);
            if let Some(r) = a.readings.first() {
                let old = reading_to_mcl(r).0;
                eprintln!("TL   old message says {:?}", worded(&old));
            }
            for c in simple_clauses(l) {
                for f in frames_of(&c.group) {
                    let m = clause_message(&c, &f, &cx);
                    if m.is_none() {
                        let o = clause_message_open(&c, &f, &cx);
                        eprintln!("TL   open {:?} invalid {:?}", o.as_ref().map(|m| m.spell().replace('\n', " ")), o.as_ref().map(|m| m.validate()));
                    }
                    if let Some(m) = m.as_ref() {
                        let who = Who { speaker: &Ent::Speaker, addressee: &Ent::Addressee, sex: &parity, name: &crate::english::constructions::nobody };
                        for item in 0..2u8 {
                            eprintln!("TL   town voice item {item}: {:?}", say_set(m, &who, Style { contract: true }, crate::english::Register::Plain, &Setting { item, ..Setting::default() }).ok());
                        }
                    }
                    eprintln!("TL   clause before {:?} after {:?} -> {:?} said {:?}", c.before, c.after, m.as_ref().map(|m| m.spell().replace('\n', " ")), m.as_ref().and_then(|m| worded(m)));
                }
            }
        }
    }
}

#[cfg(test)]
mod probe_adopt {
    use super::*;
    use crate::english::{read, Engine, LanguageEngine};

    /// A probe (`PROBE` lines split by `|`): the older reading's message, what the composer says of it, the frame message.
    #[test]
    #[ignore = "a probe"]
    fn probe_adopt() {
        let cx = LanguageContext::everything();
        for l in std::env::var("PROBE").unwrap_or_default().split('|') {
            let old = read::analyze_piece(l, &cx);
            let a = Engine.analyze(l, &cx);
            let Some(r) = old.readings.first() else { println!("PA {l:?}: no old reading; analyze: {:?}", a.readings.first().and_then(|r| r.utt.content.as_ref()).and_then(|c| c.frame.as_ref()).and_then(|f| f.message.as_ref()).map(|m| m.spell().replace('\n', " "))); continue };
            let (m, lost) = reading_to_mcl(r);
            println!("PA {l:?}\n   old   {} lost {:?}\n   said  {:?}\n   unknown {:?} unsupp {:?}\n   frame {:?}", m.spell().replace('\n', " "), lost.0, worded(&m), a.unknown, a.unsupported, a.readings.first().and_then(|r| r.utt.content.as_ref()).and_then(|c| c.frame.as_ref()).and_then(|f| f.message.as_ref()).map(|m| m.spell().replace('\n', " ")));
        }
    }
}
