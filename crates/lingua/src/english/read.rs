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

/// The concept of a noun word of a question: the lexicon's, or one of the legend's that the
/// lexicon does not carry yet.
fn noun_concept(w: &str) -> Option<Concept> {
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
    let a = analyze_line(text, cx);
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

/// The readers of a line in their order, and which of them read it.
fn read_line(text: &str, cx: &LanguageContext) -> (Analysis, &'static str) {
    // A name the listener knows (the speaker's or the addressee's) is the name however it is typed: "hello wina".
    // The line is read with the name written as it is held; the length of every word stays, so the places stay.
    if let Some(fixed) = with_names_written(text, cx) {
        return (analyze(&fixed, cx), "names");
    }
    // A question or a statement about a talk, a sight or a debt (packet L1, decision 59) is read whole, by its words.
    if let Some(mut a) = super::recall::analysis_in(text, cx.here) {
        a.seq = super::sequence::read(text, &a, cx);
        return (a, "recall");
    }
    if super::recall::open_buy_needs_recall(text) {
        return (Analysis { unsupported: Some((0, text.len())), ..Analysis::default() }, "recall");
    }
    // The line without its words of talk (peel.rs, docs/lingua.md 22.18), with the switch on. The same reader of recall
    // questions reads its core first: "So what did I ask?" is the question "What did I ask?".
    let peeled = if super::peel::peel_enabled() { super::peel::peel(text, &names_in_reach(cx)) } else { None };
    if let Some(p) = peeled.as_ref().filter(|p| !p.has(Kind::Often) && !p.has(Kind::Tag)) {
        if let Some(mut a) = super::recall::analysis_in(&p.core, cx.here) {
            a.seq = super::sequence::read(&p.core, &a, cx);
            if clean(&a) && a.class_only.is_empty() {
                stand_for(text, &mut a);
                apply(p, &mut a);
                return (a, "recall");
            }
        }
        if super::recall::open_buy_needs_recall(&p.core) {
            return (Analysis { unsupported: Some((0, text.len())), marks: p.marks.clone(), ..Analysis::default() }, "recall");
        }
    }
    // A follow-up that points back (packet 5L5) is read against the records first, then the rest.
    if let Some(a) = super::reference::resolve(text, cx) {
        return (a, "reference");
    }
    // A lead-in that repeats what was said ("As I said, ...") is dropped; the rest is read, and its places moved back.
    if let Some(rest) = super::intents::lead_rest(text) {
        let skip = text.len() - rest.len();
        let mut a = analyze(&rest, cx);
        let shift = |s: &mut (usize, usize)| *s = (s.0 + skip, s.1 + skip);
        a.unknown.iter_mut().for_each(shift);
        a.class_only.iter_mut().for_each(shift);
        a.unsupported.iter_mut().for_each(shift);
        a.marks.iter_mut().for_each(|m| shift(&mut m.span));
        for m in &mut a.seq.messages {
            shift(&mut m.span);
            m.unknown.iter_mut().for_each(shift);
        }
        a.seq.choices.retain(|c| c.alternatives.iter().all(|x| matches!(x.feature, super::sequence::Feature::Force(_))));
        return (a, "lead");
    }
    let direct = analyze_plain(text, cx);
    // The paraphrase classes (`data/intents.txt`): a line of a class is read as the class's own line,
    // and the line as typed stays the one that is quoted. A line of no class reads as it did, except
    // that a line the reader could not read is tried once more with its casual spellings written out.
    let class = super::intents::canonical(text);
    if let Some(m) = &class {
        if !m.soft || !clean(&direct) {
            if let Some(a) = analyze_canonical(text, &m.line, cx) {
                // a courtesy the reader already reads as the same courtesy keeps its own reading
                // ("Good morning." is a greeting with its time of day)
                let act = |a: &Analysis| a.readings.first().map(|r| r.utt.act);
                let courtesy = matches!(act(&a), Some(Act::Greet | Act::Farewell | Act::Thank | Act::Apologize));
                if !(courtesy && clean(&direct) && act(&direct) == act(&a)) {
                    return (a, "class");
                }
            }
        }
    }
    // The line of no class: its core, by the class of the core or as it stands.
    if class.is_none() {
        // A stock gap that is not read whole ("There is no bread.", "We are out of bread.") is read as the negated Have
        // it says, the line that says it in full (`stock_line`); the places of the typed line stay.
        let whole = clean(&direct) && direct.readings.first().is_some_and(|r| r.confidence >= 50);
        if !whole {
            if let Some(line) = stock_line(text) {
                if let Some(a) = analyze_canonical(text, &line, cx) {
                    return (a, "stock");
                }
            }
        }
        // a line of several sentences is peeled one by one
        let each = if peeled.is_none() && super::peel::peel_enabled() { super::peel::peel_each(text, &names_in_reach(cx)) } else { None };
        if let Some(a) = peeled.as_ref().or(each.as_ref()).and_then(|p| read_core(text, p, &direct, cx)) {
            return (a, "peel");
        }
        if !clean(&direct) {
            if let Some(line) = super::intents::respelled(text) {
                if let Some(a) = analyze_canonical(text, &line, cx) {
                    return (a, "respelled");
                }
            }
        }
    }
    // The rules this person has learnt come after the file's own: the line is read as the canonical line of the first that fits.
    if !cx.learned.is_empty() && !clean(&direct) {
        if let Some(line) = super::intents::match_extra(text, &cx.learned) {
            if let Some(a) = analyze_canonical(text, &line, cx) {
                return (a, "learned");
            }
        }
    }
    // The chart reader (docs/lingua.md 20.7) is the last reader: a line none of the others reads whole.
    let usable = clean(&direct) && direct.readings.first().is_some_and(|r| r.confidence >= 50);
    // Only an entry interpreted by its full relation can fill a lexical gap.
    // A genuinely unknown word remains available for repair.
    if !usable {
        if let Some(mut a) = super::graph::read_with_gaps(text, cx, &direct.unknown) {
            a.seq = super::sequence::read(text, &a, cx);
            return (a, "graph");
        }
    }
    // The graph of the world's concepts (worldread.rs) reads last, and only with its switch on: a line no reader read at all.
    if direct.readings.is_empty() {
        if let Some((mut a, asked)) = super::worldread::whole_line(text) {
            if !asked {
                a.seq = super::sequence::read(text, &a, cx);
            }
            return (a, "worldread");
        }
    }
    (direct, "plain")
}

/// The line read as its core ([`super::peel`]), or none when the reading it has stands: a line read whole keeps its reading,
/// unless the core is of a class that replaces readings (`always`), or the line asks how often and the reading lost it,
/// or it is a tag ("..., right?") and the reading is a statement.
fn read_core(text: &str, p: &Peeled, direct: &Analysis, cx: &LanguageContext) -> Option<Analysis> {
    let class = super::intents::canonical(&p.core);
    let first = direct.readings.first().map(|r| r.utt.act);
    let asks = matches!(first, Some(Act::AskIf | Act::AskWh(_)));
    let lost_habit = p.has(Kind::Often) && asks && !is_habit(direct);
    let lost_tag = p.has(Kind::Tag) && first == Some(Act::Assert);
    let by_class = class.as_ref().is_some_and(|m| !m.soft);
    let wrapped_question = p.core.trim_end().ends_with('?') && !p.has(Kind::Often);
    if clean(direct) && !by_class && !lost_habit && !lost_tag && !wrapped_question {
        return None;
    }
    let mut lines: Vec<String> = class.map(|m| m.line).into_iter().collect();
    lines.push(p.core.clone());
    lines.extend(super::intents::respelled(&p.core));
    // A greeting said before the rest is a sentence of its own, first; it is left out where the two do not read together.
    if let Some(m) = p.marks.iter().find(|m| m.kind == Kind::Greet) {
        let said = if m.text.to_lowercase().starts_with("good ") { m.text.as_str() } else { "Hello" };
        let greeted: Vec<String> = lines.iter().map(|l| format!("{said}. {l}")).collect();
        lines = greeted.into_iter().zip(lines).flat_map(|(a, b)| [a, b]).collect();
    }
    let mut a = lines.iter().find_map(|l| analyze_canonical(text, l, cx))?;
    apply(p, &mut a);
    Some(a)
}

/// Whether the best reading tells of a habit: its aspect, or the time "often" or "every day" (frame.rs).
pub fn is_habit(a: &Analysis) -> bool {
    let Some(r) = a.readings.first() else { return false };
    let m = super::speech::heard(r).0;
    m.nodes.iter().any(|n| match n {
        MNode::Ev { attrs, .. } => attrs.aspect == Some(Aspect::Habit),
        MNode::En(Ent::Desc { concept, .. }) => matches!(legend::name_of(*concept), "Often" | "Daily"),
        _ => false,
    })
}

/// Puts what the words of talk say on the readings of the core: "usually" makes the event a habit, and a tag makes a
/// statement a question. The greeting is in the line already, and "again" is for the one who answers (`Analysis::marks`).
fn apply(p: &Peeled, a: &mut Analysis) {
    let (habit, tag) = (p.has(Kind::Often), p.has(Kind::Tag));
    if habit || tag {
        let listed = a.readings.iter_mut().chain(a.sentences.iter_mut()).chain(a.alternatives.iter_mut());
        for r in listed.chain(a.seq.messages.iter_mut().filter_map(|m| m.reading.as_mut())) {
            let Some(c) = r.utt.content.as_mut() else { continue };
            if habit && !matches!(r.utt.act, Act::Greet | Act::Farewell) {
                let f = c.frame.get_or_insert(Frame { tense: None, aspect: None, modality: crate::mcl::Modality::None, act: None, message: None });
                f.aspect = Some(Aspect::Habit);
                let event = f.message.as_mut().and_then(|m| m.nodes.iter_mut().find_map(|n| match n {
                    MNode::Ev { attrs, .. } => Some(attrs),
                    _ => None,
                }));
                if let Some(attrs) = event {
                    attrs.aspect = Some(Aspect::Habit);
                }
            }
            if tag && r.utt.act == Act::Assert {
                r.utt.act = Act::AskIf;
                if let Some(f) = c.frame.as_mut() {
                    f.act = f.act.map(|_| crate::mcl::Act::AskIf);
                    if let Some(m) = f.message.as_mut() {
                        m.act = crate::mcl::Act::AskIf;
                    }
                }
            }
        }
    }
    a.marks = p.marks.clone();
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

/// The reading of `line` standing for `text`, when it is clean; the places in it are those of `text`
/// (the whole line), because every reader of them cuts the line the player typed.
pub(super) fn analyze_canonical(text: &str, line: &str, cx: &LanguageContext) -> Option<Analysis> {
    if line == text {
        return None;
    }
    let mut a = match super::reference::resolve(line, cx) {
        Some(a) => a,
        None => analyze_plain(line, cx),
    };
    if a.readings.is_empty() || !a.unknown.is_empty() || a.unsupported.is_some() || !a.class_only.is_empty() || !a.seq.unread().is_empty() {
        return None;
    }
    stand_for(text, &mut a);
    Some(a)
}

/// The gaps of stock, and the line each stands for: the opening words, then one item word. "There is no bread."
/// and "We are out of bread." say that a town has no bread, as "We have no bread." says it (docs/lingua.md).
const STOCK_GAPS: [(&str, &str); 15] = [
    ("there is no", "We have no"),
    ("there's no", "We have no"),
    ("there are no", "We have no"),
    ("there isn't any", "We have no"),
    ("there aren't any", "We have no"),
    ("we are out of", "We have no"),
    ("we're out of", "We have no"),
    ("we have run out of", "We have no"),
    ("i am out of", "I have no"),
    ("i'm out of", "I have no"),
    ("the town is out of", "The town has no"),
    ("the town's out of", "The town has no"),
    ("we ran out of", "We didn't have"),
    ("i ran out of", "I didn't have"),
    ("the town ran out of", "The town didn't have"),
];

/// The places a stock gap may end with, which the line read keeps out ("There is no bread in the town." is read as
/// "We have no bread.").
const STOCK_PLACES: [&str; 6] = ["here", "there", "anywhere", "around here", "in town", "in the town"];

/// The line that says a stock gap in full, or none: one item word after the opening, and at most one place after it.
/// A line of another shape is none, so no other line is changed by it.
pub(super) fn stock_line(text: &str) -> Option<String> {
    let body = text.trim_end().strip_suffix('.')?;
    let words: Vec<&str> = body.split(' ').collect();
    let lc: Vec<String> = words.iter().map(|w| w.to_lowercase()).collect();
    for (gap, have) in STOCK_GAPS {
        let n = gap.split(' ').count();
        if lc.len() <= n || lc[..n].join(" ") != gap {
            continue;
        }
        let item = words[n];
        let place = lc[n + 1..].join(" ");
        if item.is_empty() || !item.chars().all(char::is_alphabetic) || !(place.is_empty() || STOCK_PLACES.contains(&place.as_str())) {
            return None;
        }
        return Some(format!("{have} {item}."));
    }
    None
}

/// Makes a whole reading of another line stand for `text`: its places are the whole line.
fn stand_for(text: &str, a: &mut Analysis) {
    let whole = (0, text.len());
    for m in &mut a.seq.messages {
        m.span = whole;
    }
    a.seq.choices.retain(|c| c.alternatives.iter().all(|x| matches!(x.feature, super::sequence::Feature::Force(_))));
    a.unknown.clear();
    a.unsupported = None;
}

/// A part of a line read by itself: [`analyze_lines`] and the records, with no sequence.
pub fn analyze_piece(text: &str, cx: &LanguageContext) -> Analysis {
    if let Some(a) = super::recall::analysis_in(text, cx.here) {
        return a;
    }
    let mut a = if cx.mentions.is_empty() {
        analyze_lines(text, cx)
    } else {
        let mut cx_parse = cx.clone();
        cx_parse.referents.clear();
        let lower = text.to_lowercase();
        let about = lower.trim_start().starts_with("what about ") || lower.trim_start().starts_with("how about ");
        let has_it = super::token::tokenize(text).iter().any(|t| matches!(t.t.as_str(), "it" | "that" | "this"));
        let linked_last = cx.last.as_ref().and_then(|u| u.content.as_ref()).is_some_and(|c| c.link.is_some());
        if linked_last || (has_it && !about) {
            cx_parse.last = None;
        }
        analyze_lines(text, &cx_parse)
    };
    super::reference::fill(&mut a, cx);
    a
}

/// A line of one sentence that reads two ways takes its best alternative as its reading, so that
/// nothing waits for the answer to the question: the older parser's reading of "with a telescope"
/// as one more thing is not kept over the two that tell the phrase's place. A choice of a pronoun or
/// of force keeps the reading it has.
fn adopt(a: &mut Analysis) {
    use super::sequence::Feature;
    if a.seq.messages.len() != 1 {
        return;
    }
    let Some(best) = a.seq.choices.first().filter(|c| matches!(c.alternatives[0].feature, Feature::Attach { .. } | Feature::Sense { .. })).map(|c| c.alternatives[0].reading.clone()) else { return };
    // The same message as the older parser read keeps the older confidence: only the place of the
    // phrase was open, not what was said.
    let mut best = best;
    if let Some(old) = a.readings.first() {
        if old.utt.act == best.utt.act && old.certainty == best.certainty && old.confidence > best.confidence && a.seq.choices[0].alternatives.iter().any(|x| x.reading.utt == old.utt) {
            best.confidence = old.confidence;
        }
    }
    a.readings = vec![best.clone()];
    a.sentences = vec![best];
    a.unsupported = None;
    a.missing = Vec::new();
}

fn analyze_lines(text: &str, cx: &LanguageContext) -> Analysis {
    let a = base(text, cx);
    if !a.readings.is_empty() && a.unknown.is_empty() && a.unsupported.is_none() {
        return a;
    }
    // A construction reads its parts as lines, and a part may hold a construction; the depth is bounded.
    thread_local! {
        static DEPTH: std::cell::Cell<u8> = const { std::cell::Cell::new(0) };
    }
    if DEPTH.with(|d| d.get()) >= 2 {
        return a;
    }
    DEPTH.with(|d| d.set(d.get() + 1));
    let built = super::constructions::read::read(text, cx);
    DEPTH.with(|d| d.set(d.get() - 1));
    let Some(b) = built else { return a };
    // A construction's reading stands in the place of one the line did not give, or gave with a
    // construction it does not read, or with words not understood that the construction's parts understand.
    if a.readings.is_empty() || a.unsupported.is_some() || (b.unknown.len() < a.unknown.len()) {
        return Analysis {
            class_only: b.class_only.clone(),
            readings: vec![b.reading.clone()],
            unknown: b.unknown.clone(),
            missing: Vec::new(),
            unsupported: None,
            ambiguous_ref: false,
            sentences: vec![b.reading],
            alternatives: Vec::new(),
            seq: Default::default(),
            marks: Vec::new(),
        };
    }
    a
}

/// Whether the "it" of a clause is the empty "it" of time, weather and the hour ("What time is it?",
/// "Is it winter?", "Will it rain?", "Is it late?"), which refers to nothing and so is no referent to
/// ask about. The hour is a quality of the clause, not a thing, so it is read from `quality`.
pub fn expletive_it(act: Act, c: &Content) -> bool {
    if c.pred != Concept::Be || c.agent != Arg::Third(2) {
        return false;
    }
    match act {
        Act::AskWh(Wh::When) => true,
        Act::AskIf => {
            matches!(
                c.thing,
                Arg::Thing { concept: Concept::Winter | Concept::Spring | Concept::Summer | Concept::Autumn
                    | Concept::Rain | Concept::Weather | Concept::Morning | Concept::Evening | Concept::Night, .. }
            ) || c.quality == Some(Quality::Late)
        }
        _ => false,
    }
}
