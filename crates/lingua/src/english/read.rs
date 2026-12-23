//! The reader's use of roles (packet 5L3): a question read for its roles ([`super::roles`]) is given
//! the reading the town's answers expect, or the name of the concept the legend lacks.
//!
//! Wired in [`super::Engine::analyze`]: when the line is one question and the older parser of
//! `analyze.rs` gives no reading, an unknown word or unsupported syntax, the reading here is taken
//! in its place. A question that is read for its roles but has no place in a [`Content`] (a
//! frequency, a selection, a kind) is not given a reading; [`gap`] says
//! which role or concept is missing, so that nothing is made up.
//!
//! The shapes follow what the answers of `town/src/answers` ask for: the time of day is
//! `AskWh(When)` over "it is"; "What day is it?" is `AskWh(What)` of the day; "Is it winter?" is
//! `AskIf` of "it is" and the season; the weather is the same over the weather or the rain; what
//! is thought of a person is a request to tell the opinion, as "Tell me about X."; "Which way is
//! the well?" asks where the well is.

use super::lexicon as lex;
use super::peel::{Kind, Peeled};
use super::roles::{assign, Asked, Role, Roles, SEASON_WORDS};
use super::*;
use crate::mcl::{legend, Aspect, Ent, Node as MNode};

mod lines;
pub(super) use self::lines::analyze_canonical;
use self::lines::stand_for;
pub use self::lines::analyze_piece;
use self::lines::adopt;
use self::lines::shape;
use self::lines::hold_back;
pub use self::lines::{hold_back_on, set_hold_back};
pub use self::lines::expletive_it;
mod reading;
mod yields;
mod edge;
mod respell;
mod parts;
mod counted;
mod bound;
mod off;
pub use self::off::set_readers_off;
mod pointed;
pub use self::parts::trouble_by_sentences;
mod first;
mod composed;
mod joined;
mod reported;
mod unknown_role;
mod age_guess;
pub use self::age_guess::guessed_age;
pub use self::unknown_role::{set_unknown_role_unclean, unknown_role_unclean};
use self::first::read_line;
pub use self::first::{graph_fallbacks, graph_first, reset_graph_fallbacks, set_graph_first};
pub use self::reading::is_habit;
use self::reading::apply;

/// The concept of a noun word of a question: the lexicon's, or one of the legend's that the
/// lexicon does not carry yet.
pub(crate) fn noun_concept(w: &str) -> Option<Concept> {
    Some(match w {
        "winter" => Concept::Winter,
        "spring" => Concept::Spring,
        "summer" => Concept::Summer,
        "autumn" => Concept::Autumn,
        "weather" => Concept::Weather,
        "rain" => Concept::Rain,
        "day" => Concept::Day,
        "morning" => Concept::Morning,
        "evening" => Concept::Evening,
        "night" => Concept::Night,
        _ => return super::general::after(lex::lookup(w), w).noun.map(|(c, _)| c),
    })
}

/// Whether the listener has the concept: of the 115 a villager says it must be in the vocabulary;
/// the rest ([`Concept::MORE`]) the reader understands always.
fn known(cx: &LanguageContext, c: Concept) -> bool {
    !Concept::ALL.contains(&c) || cx.knows.binary_search(&c).is_ok()
}

/// The argument a span of words is.
fn arg_of(r: &Roles, span: &std::ops::Range<usize>, cx: &LanguageContext, det: Det) -> Option<Arg> {
    if span.len() == 1 {
        match r.words[span.start].as_str() {
            // "here" is this town, as the answers of the place take it
            "here" => return Some(Arg::Thing { concept: Concept::Town, det: Det::This, referent: None }),
            "you" => return Some(Arg::Addressee),
            "i" => return Some(Arg::Speaker),
            "he" | "him" => return Some(Arg::Third(0)),
            "she" | "her" => return Some(Arg::Third(1)),
            "it" | "that" => return Some(Arg::Third(2)),
            "they" | "them" | "those" => return Some(Arg::Third(3)),
            "there" => {
                let m = cx
                    .mentions
                    .iter()
                    .find(|m| m.kind == super::reference::Kind::Place && m.concept != Concept::Place)
                    .or_else(|| cx.mentions.iter().find(|m| m.kind == super::reference::Kind::Place))?;
                if let Some(n) = &m.name {
                    return Some(Arg::Name(n.clone()));
                }
                return Some(Arg::Thing { concept: m.concept, det: Det::The, referent: m.id });
            }
            _ => {}
        }
    }
    if r.is_name(span) {
        let name = r.name(span);
        let same = |o: &Option<String>| o.as_ref().is_some_and(|n| n.to_lowercase() == name.to_lowercase());
        return Some(if same(&cx.speaker_name) {
            Arg::Speaker
        } else if same(&cx.addressee_name) {
            Arg::Addressee
        } else {
            Arg::Name(name)
        });
    }
    let noun = r.words[span.clone()].last()?;
    let concept = noun_concept(noun).filter(|c| known(cx, *c))?;
    let det = match r.words[span.start].as_str() {
        "the" => Det::The,
        "this" => Det::This,
        "a" | "an" => Det::A,
        _ if span.len() == 1 => det,
        _ => return None,
    };
    Some(Arg::Thing { concept, det, referent: None })
}

fn the_it() -> Content {
    let mut k = Content::new(Concept::Be);
    k.agent = Arg::Third(2);
    k
}

pub(super) fn clock_content() -> (Act, Content) {
    (Act::AskWh(Wh::When), the_it())
}

pub(super) fn calendar_content(day: Arg) -> (Act, Content) {
    let mut content = Content::new(Concept::Be);
    content.agent = day;
    content.thing = Arg::Asked;
    (Act::AskWh(Wh::What), content)
}

pub(super) fn question_reading((act, content): (Act, Content)) -> Reading {
    Reading { utt: Utterance { act, content: Some(content), cue: None }, confidence: 80, certainty: Certainty::Sure }
}

/// Whether the subject is the empty "it".
fn it_subject(r: &Roles) -> bool {
    r.subject.as_ref().is_some_and(|s| s.len() == 1 && r.words[s.start] == "it")
}

fn is_you(r: &Roles, role: Role) -> bool {
    r.get(role).is_some_and(|s| s.len() == 1 && r.words[s.start] == "you")
}

/// The opinion asked of the one spoken to about a person: "Tell me about X.", as `people.rs` takes it.
fn opinion(r: &Roles, topic: &std::ops::Range<usize>, cx: &LanguageContext) -> Option<(Act, Content)> {
    let thing = arg_of(r, topic, cx, Det::Bare)?;
    match &thing {
        Arg::Name(_) | Arg::Third(0 | 1) => {}
        Arg::Thing { concept, .. } if lex::is_person(*concept) && *concept != Concept::Person => {}
        _ => return None,
    }
    let mut k = Content::new(Concept::Tell);
    k.agent = Arg::Addressee;
    k.patient = Arg::Speaker;
    k.thing = thing;
    Some((Act::Request, k))
}

/// The act and content of a question's roles, when the legend and the frame can carry them.
pub fn content_of(r: &Roles, cx: &LanguageContext) -> Option<(Act, Content)> {
    let lemma = r.lemma.as_deref()?;
    match (&r.asked, lemma) {
        // what time is it
        (Some(Asked::TimePoint), "be") if it_subject(r) => Some(clock_content()),
        // what day is it
        (Some(Asked::Selection(n)), "be") if it_subject(r) && r.words[n.start] == "day" => {
            Some(calendar_content(arg_of(r, n, cx, Det::The)?))
        }
        // how is the weather
        (Some(Asked::Manner), "be") if r.subject.as_ref().is_some_and(|s| r.words[s.end - 1] == "weather") => {
            let mut k = the_it();
            k.thing = arg_of(r, r.subject.as_ref()?, cx, Det::The)?;
            Some((Act::AskIf, k))
        }
        // where is the inn, which way is the well
        (Some(Asked::Role(Role::Place)), "be") if r.subject.is_some() && !it_subject(r) => {
            let mut k = Content::new(Concept::Be);
            k.agent = arg_of(r, r.subject.as_ref()?, cx, Det::Bare)?;
            k.place = Arg::Asked;
            Some((Act::AskWh(Wh::Where), k))
        }
        // who works there, who works at the inn
        (Some(Asked::Who(Role::Agent) | Asked::Role(Role::Agent)), "work")
            if r.get(Role::Place).is_some() && r.filled.iter().all(|f| f.role == Role::Place) =>
        {
            let mut k = Content::new(Concept::WorkV);
            k.agent = Arg::Asked;
            k.place = arg_of(r, r.get(Role::Place)?, cx, Det::The)?;
            Some((Act::AskWh(Wh::Who), k))
        }
        // what do you think of X
        (Some(Asked::Opinion), "think") if is_you(r, Role::Agent) => opinion(r, r.get(Role::Topic)?, cx),
        // what is X like
        (Some(Asked::Like), _) => opinion(r, r.get(Role::Theme)?, cx),
        // do you like X: a name is asked for an opinion of the person, a thing is liked or not
        (None, "like") if r.yes_no && is_you(r, Role::Agent) => {
            let what = r.get(Role::Patient).or_else(|| r.get(Role::Theme))?;
            opinion(r, what, cx).or_else(|| {
                let mut k = Content::new(Concept::Like);
                k.agent = Arg::Addressee;
                k.thing = arg_of(r, what, cx, Det::Bare)?;
                Some((Act::AskIf, k))
            })
        }
        // what do you like
        (Some(Asked::Role(Role::Theme)), "like") if is_you(r, Role::Agent) && r.subject.is_some() => {
            let mut k = Content::new(Concept::Like);
            k.agent = Arg::Addressee;
            k.thing = Arg::Asked;
            Some((Act::AskWh(Wh::What), k))
        }
        // what are you doing
        (Some(Asked::Role(Role::Theme)), "do") if is_you(r, Role::Agent) && r.group.as_ref().is_some_and(|g| g.progressive) => {
            let mut k = Content::new(Concept::Do);
            k.agent = Arg::Addressee;
            k.thing = Arg::Asked;
            k.ongoing = true;
            Some((Act::AskWh(Wh::What), k))
        }
        // what season is it, what year is it, what day of the week is it
        (Some(Asked::Selection(n)), "be") if it_subject(r) && matches!(r.words[n.start].as_str(), "season" | "year" | "week") => {
            let mut k = Content::new(Concept::Be);
            k.agent = arg_of(r, n, cx, Det::The)?;
            k.thing = Arg::Asked;
            Some((Act::AskWh(Wh::What), k))
        }
        // do you have a family
        (None, "have") if r.yes_no && is_you(r, Role::Agent) => {
            let what = r.get(Role::Patient).or_else(|| r.get(Role::Theme))?;
            if r.words[what.end - 1] != "family" {
                return None;
            }
            let mut k = Content::new(Concept::Have);
            k.agent = Arg::Addressee;
            k.patient = arg_of(r, what, cx, Det::A)?;
            Some((Act::AskIf, k))
        }
        // how long have you lived here
        (Some(Asked::Duration), verb) if verb != "be" && r.subject.is_some() => {
            let pred = super::general::after(lex::lookup(verb), verb).verb.map(|(c, _)| c)?;
            let mut k = Content::new(pred);
            k.agent = arg_of(r, r.get(Role::Agent)?, cx, Det::Bare)?;
            k.place = arg_of(r, r.get(Role::Place)?, cx, Det::This)?;
            k.thing = Arg::Thing { concept: Concept::Duration, det: Det::Bare, referent: None };
            Some((Act::AskWh(Wh::HowMuch), k))
        }
        // how far is the inn, how far is it
        (Some(Asked::Distance), "be") if r.subject.is_some() => {
            let mut k = Content::new(Concept::Be);
            k.agent = Arg::Thing { concept: Concept::Distance, det: Det::The, referent: None };
            k.place = arg_of(r, r.subject.as_ref()?, cx, Det::The)?;
            k.thing = Arg::Asked;
            Some((Act::AskWh(Wh::What), k))
        }
        // is it winter, is it evening
        (None, "be") if r.yes_no && r.subject.is_some() => {
            let c = r.get(Role::Quality).or_else(|| r.get(Role::Theme))?;
            let w = r.words[c.clone()].last()?;
            // is it far, is the inn near
            if matches!(w.as_str(), "far" | "near" | "close") {
                // "Is it far to the next town?" says more than this reading holds: nothing is dropped
                if r.filled.iter().any(|f| !matches!(f.role, Role::Agent | Role::Quality)) {
                    return None;
                }
                let mut k = Content::new(Concept::Be);
                k.agent = arg_of(r, r.subject.as_ref()?, cx, Det::The)?;
                k.quality = Some(if w == "far" { Quality::Far } else { Quality::Near });
                return Some((Act::AskIf, k));
            }
            if !it_subject(r) || (!SEASON_WORDS.contains(&w.as_str()) && !matches!(w.as_str(), "morning" | "evening" | "night")) {
                return None;
            }
            let mut k = the_it();
            k.thing = arg_of(r, c, cx, Det::Bare)?;
            Some((Act::AskIf, k))
        }
        // will it rain, is it raining
        (None, "rain") if r.yes_no && it_subject(r) => {
            let mut k = the_it();
            k.thing = Arg::Thing { concept: Concept::Rain, det: Det::Bare, referent: None };
            known(cx, Concept::Rain).then_some((Act::AskIf, k))
        }
        _ => None,
    }
}

/// What a question read for its roles lacks to be a reading: the role or concept the legend does
/// not have. None when it has a reading, or when it is not a question of the kinds read here.
pub fn gap(r: &Roles, cx: &LanguageContext) -> Option<&'static str> {
    if content_of(r, cx).is_some() {
        return None;
    }
    Some(match &r.asked {
        Some(Asked::Frequency) => "frequency (how often): MCL has the habit aspect but no way to ask its rate",
        Some(Asked::Selection(_)) => "selection (which, what N): no role of selection in a clause",
        Some(Asked::Count(_)) | Some(Asked::Amount) => "count and amount (how many, how much): read by the older parser",
        Some(Asked::Kind(_)) => "kind (what kind of): no concept of a kind",
        Some(Asked::Owner(_)) => "owner (whose): read only over a thing and \"this\"",
        _ => return None,
    })
}

fn assign_with_obj_pronouns(text: &str) -> Option<Roles> {
    if let Some(r) = assign(text) {
        return Some(r);
    }
    let mut norm = String::new();
    for tok in super::token::tokenize(text) {
        if !norm.is_empty() && matches!(tok.k, super::token::TK::Word | super::token::TK::Num(_)) {
            norm.push(' ');
        }
        match (tok.k, tok.t.as_str()) {
            (super::token::TK::Word, "him") => norm.push_str("he"),
            (super::token::TK::Word, "them" | "those") => norm.push_str("they"),
            _ => norm.push_str(&tok.orig),
        }
    }
    if norm != text {
        if let Some(r) = assign(&norm) {
            return Some(r);
        }
    }
    let trimmed = text.trim_end();
    let (body, mark) = match trimmed.chars().last() {
        Some(m @ ('?' | '.' | '!')) => (&trimmed[..trimmed.len() - m.len_utf8()], &trimmed[trimmed.len() - m.len_utf8()..]),
        _ => (trimmed, ""),
    };
    if let Some(prefix) = body.strip_suffix(" her").or_else(|| body.strip_suffix(" Her")) {
        return assign(&format!("{prefix} she{mark}"));
    }
    None
}

/// The reading of a line that is one question, when roles give one.
pub fn read_question(text: &str, cx: &LanguageContext) -> Option<Reading> {
    if let Some(r) = super::topics::read(text, cx) { return Some(r); } // 5L3c: news, board, naming (topics.rs)
    let r = assign_with_obj_pronouns(text)?;
    content_of(&r, cx).map(question_reading)
}

/// The argument a few words are, for the one who said something or the holder of a belief: a
/// pronoun, a name or a noun with "the" or "a".
pub fn arg_of_text(words: &[String], cx: &LanguageContext) -> Option<Arg> {
    let lc: Vec<String> = words.iter().map(|w| w.to_lowercase()).collect();
    if let [w] = lc.as_slice() {
        match w.as_str() {
            "i" => return Some(Arg::Speaker),
            "you" => return Some(Arg::Addressee),
            "he" => return Some(Arg::Third(0)),
            "she" => return Some(Arg::Third(1)),
            "it" => return Some(Arg::Third(2)),
            "they" => return Some(Arg::Third(3)),
            "we" => return Some(Arg::Third(4)),
            "someone" | "somebody" | "people" => return Some(Arg::Unknown),
            _ => {}
        }
    }
    let first = words.first()?;
    if words.len() == 1 && first.chars().next().is_some_and(char::is_uppercase) {
        let same = |o: &Option<String>| o.as_ref().is_some_and(|n| n.to_lowercase() == lc[0]);
        return Some(if same(&cx.speaker_name) {
            Arg::Speaker
        } else if same(&cx.addressee_name) {
            Arg::Addressee
        } else {
            Arg::Name(first.clone())
        });
    }
    let concept = noun_concept(lc.last()?).filter(|c| known(cx, *c))?;
    let det = match lc[0].as_str() {
        "the" => Det::The,
        "a" | "an" => Det::A,
        _ if lc.len() == 1 => Det::Bare,
        _ => return None,
    };
    Some(Arg::Thing { concept, det, referent: None })
}

/// The analysis of a line by the older parser, with the reading of roles in its place where the
/// parser has none, an unknown word or unsupported syntax: all but the constructions.
pub fn base(text: &str, cx: &LanguageContext) -> Analysis {
    let mut a = super::analyze::analyze(text, cx);
    // "What do you think about the mayor?" asks what is thought of him
    if a.readings.is_empty() && text.to_lowercase().contains("think about") {
        return base(&text.replace("think about", "think of").replace("Think about", "Think of"), cx);
    }
    let bogus_unknown_pred = a
        .readings
        .first()
        .and_then(|r| r.utt.content.as_ref())
        .is_some_and(|c| c.pred == Concept::Be && c.quality.is_some() && c.thing == Arg::Unknown);
    if a.readings.is_empty() || !a.unknown.is_empty() || a.unsupported.is_some() || bogus_unknown_pred {
        if let Some(r) = read_question(text, cx) {
            a = Analysis {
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
            };
        }
    }
    a
}

/// The words of the names a line may be spoken to or by: the speaker's and the addressee's.
fn names_in_reach(cx: &LanguageContext) -> Vec<&str> {
    [&cx.speaker_name, &cx.addressee_name].into_iter().flatten().flat_map(|n| n.split_whitespace()).collect()
}

/// The line with each word that is, in lower case, a word of the speaker's or the addressee's name written as the name is
/// (a word the lexicon knows, as "baker" for a Baker, is left as it is), or none when no word changes.
fn with_names_written(text: &str, cx: &LanguageContext) -> Option<String> {
    let names = names_in_reach(cx);
    if names.is_empty() {
        return None;
    }
    let mut out = String::with_capacity(text.len());
    let mut changed = false;
    let mut word = String::new();
    let flush = |word: &mut String, out: &mut String, changed: &mut bool| {
        if word.is_empty() {
            return;
        }
        let known = lex::lookup(word);
        let written = names.iter().find(|n| n.to_lowercase() == *word && n.len() == word.len());
        match written {
            Some(n) if word.chars().next().is_some_and(char::is_lowercase) && known.noun.is_none() && known.verb.is_none() && !lex::is_function(word) => {
                out.push_str(n);
                *changed = true;
            }
            _ => out.push_str(word),
        }
        word.clear();
    };
    for c in text.chars() {
        if c.is_alphabetic() {
            word.push(c);
        } else {
            flush(&mut word, &mut out, &mut changed);
            out.push(c);
        }
    }
    flush(&mut word, &mut out, &mut changed);
    changed.then_some(out)
}

/// The analysis of a line: [`base`], and where it gives no reading, an unsupported construction or
/// unknown words that a construction reads without (packet 5L4), the reading of the construction
/// ([`super::constructions::read`]).
pub fn analyze(text: &str, cx: &LanguageContext) -> Analysis {
    // A line with more content words than the chart reads is not read in part (docs/lingua.md 22.19): no reader runs,
    // and the words past the limit are the unsupported span, so the listener asks for the line in parts.
    if let Some(span) = super::graph::over_limit(text) {
        return Analysis { unsupported: Some(span), ..Analysis::default() };
    }
    // A self-repair inside the line ("I want two loaves, sorry, three.") is read as the clause with its one slot mended.
    if let Some(repaired) = super::composition::repaired_line(text, cx) {
        return repaired;
    }
    let a = match parts::by_sentences(text, cx) {
        Some(a) => return super::constructions::introduced::introduced(text, a, cx),
        None => super::constructions::introduced::introduced(text, parts::lead_in(text, analyze_line(text, cx), cx), cx),
    };
    let Some((why, bare)) = super::recall::why_reading(text) else { return a };
    // A bare "Why?" keeps the reading it has when that asks why, and gains the message of the cause asked; the other
    // lines of the question are read whole.
    let mut a = a;
    let message = why.utt.content.as_ref().and_then(|c| c.frame.as_ref()).and_then(|f| f.message.clone());
    if bare && a.readings.first().is_some_and(|r| r.utt.act == Act::AskWh(Wh::Why)) && message.is_some() {
        let first = &mut a.readings[0];
        let content = first.utt.content.get_or_insert_with(|| why.utt.content.clone().unwrap_or_else(|| Content::new(Concept::Refuse)));
        match &mut content.frame {
            Some(f) => f.message = message,
            None => content.frame = Some(Frame { tense: None, aspect: None, modality: crate::mcl::Modality::None, act: None, message }),
        }
        let first = first.clone();
        if a.sentences.len() <= 1 {
            a.sentences = vec![first];
        }
    } else {
        a = Analysis::from_reading(why);
    }
    a.seq = super::sequence::read(text, &a, cx);
    a
}

fn analyze_line(text: &str, cx: &LanguageContext) -> Analysis {
    read_line(text, cx).0
}

/// The name of the reader that gives the analysis of a line (for the lab: where lines get lost).
pub fn reader_of(text: &str, cx: &LanguageContext) -> &'static str {
    // The same gate as [`analyze`]: a line over the limit is read by no reader, so none is named for it.
    if super::graph::over_limit(text).is_some() {
        return "limit";
    }
    read_line(with_names_written(text, cx).as_deref().unwrap_or(text), cx).1
}

/// Whether a reader read the whole line: a reading, no unknown word, no construction it does not support.
fn clean(a: &Analysis) -> bool {
    !a.readings.is_empty() && a.unknown.is_empty() && a.unsupported.is_none()
}

/// An optional past recall question in which the current listener is the unspoken recipient.
pub fn implicit_recall(text: &str, cx: &LanguageContext) -> Option<Analysis> {
    let fixed = with_names_written(text, cx);
    let line = fixed.as_deref().unwrap_or(text);
    if let Some(mut analysis) = super::recall::implicit_recall(line) {
        analysis.seq = super::sequence::read(text, &analysis, cx);
        return Some(analysis);
    }
    // The same question with words of talk around it: "So what did I ask yesterday then?"
    let p = if super::peel::peel_enabled() { super::peel::peel(line, &names_in_reach(cx)) } else { None };
    let p = p.filter(|p| !p.has(Kind::Often) && !p.has(Kind::Tag))?;
    let mut analysis = super::recall::implicit_recall(&p.core)?;
    analysis.seq = super::sequence::read(&p.core, &analysis, cx);
    stand_for(text, &mut analysis);
    apply(&p, &mut analysis);
    Some(analysis)
}

/// The line read with no class: the reading of a line as typed.
pub(crate) fn analyze_plain(text: &str, cx: &LanguageContext) -> Analysis {
    let mut a = analyze_piece(text, cx);
    super::frame::improve(text, &mut a, cx);
    a.seq = super::sequence::read(text, &a, cx);
    adopt(&mut a);
    a
}
