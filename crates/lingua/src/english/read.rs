//! The reader's use of roles (packet 5L3): a question read for its roles ([`super::roles`]) is given
//! the reading the town's answers expect, or the name of the concept the legend lacks.
//!
//! Wired in [`super::Engine::analyze`]: when the line is one question and the older parser of
//! `analyze.rs` gives no reading, an unknown word or unsupported syntax, the reading here is taken
//! in its place. A question that is read for its roles but has no place in a [`Content`] (a
//! duration, a distance, a frequency, a selection, a kind) is not given a reading; [`gap`] says
//! which role or concept is missing, so that nothing is made up.
//!
//! The shapes follow what the answers of `town/src/answers` ask for: the time of day is
//! `AskWh(When)` over "it is"; "What day is it?" is `AskWh(What)` of the day; "Is it winter?" is
//! `AskIf` of "it is" and the season; the weather is the same over the weather or the rain; what
//! is thought of a person is a request to tell the opinion, as "Tell me about X."; "Which way is
//! the well?" asks where the well is.

use super::lexicon as lex;
use super::roles::{assign, Asked, Role, Roles, SEASON_WORDS};
use super::*;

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
            "you" => return Some(Arg::Addressee),
            "i" => return Some(Arg::Speaker),
            "it" => return Some(Arg::Third(2)),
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

/// Whether the subject is the empty "it".
fn it_subject(r: &Roles) -> bool {
    r.subject.as_ref().is_some_and(|s| s.len() == 1 && r.words[s.start] == "it")
}

fn is_you(r: &Roles, role: Role) -> bool {
    r.get(role).is_some_and(|s| s.len() == 1 && r.words[s.start] == "you")
}

/// The opinion asked of the one spoken to about a name: "Tell me about X.", as `people.rs` takes it.
fn opinion(r: &Roles, topic: &std::ops::Range<usize>, cx: &LanguageContext) -> Option<(Act, Content)> {
    if !r.is_name(topic) {
        return None;
    }
    let mut k = Content::new(Concept::Tell);
    k.agent = Arg::Addressee;
    k.patient = Arg::Speaker;
    k.thing = arg_of(r, topic, cx, Det::Bare)?;
    if !matches!(k.thing, Arg::Name(_)) {
        return None;
    }
    Some((Act::Request, k))
}

/// The act and content of a question's roles, when the legend and the frame can carry them.
pub fn content_of(r: &Roles, cx: &LanguageContext) -> Option<(Act, Content)> {
    let lemma = r.lemma.as_deref()?;
    match (&r.asked, lemma) {
        // what time is it
        (Some(Asked::TimePoint), "be") if it_subject(r) => Some((Act::AskWh(Wh::When), the_it())),
        // what day is it
        (Some(Asked::Selection(n)), "be") if it_subject(r) && r.words[n.start] == "day" => {
            let mut k = Content::new(Concept::Be);
            k.agent = arg_of(r, n, cx, Det::The)?;
            k.thing = Arg::Asked;
            Some((Act::AskWh(Wh::What), k))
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
        // what do you think of X
        (Some(Asked::Opinion), "think") if is_you(r, Role::Agent) => opinion(r, r.get(Role::Topic)?, cx),
        // what is X like
        (Some(Asked::Like), _) => opinion(r, r.get(Role::Theme)?, cx),
        // do you like X
        (None, "like") if r.yes_no && is_you(r, Role::Agent) => opinion(r, r.get(Role::Patient)?, cx),
        // is it winter, is it evening
        (None, "be") if r.yes_no && it_subject(r) => {
            let c = r.get(Role::Quality).or_else(|| r.get(Role::Theme))?;
            let w = r.words[c.clone()].last()?;
            if !SEASON_WORDS.contains(&w.as_str()) && !matches!(w.as_str(), "morning" | "evening" | "night") {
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
        Some(Asked::Duration) => "duration (how long): MCL has no concept of a length of time",
        Some(Asked::Distance) => "distance (how far): MCL has no concept of distance",
        Some(Asked::Frequency) => "frequency (how often): MCL has the habit aspect but no way to ask its rate",
        Some(Asked::Selection(n)) if r.words[n.start] == "season" => "season (what season): the legend names the four seasons but has no concept for the word",
        Some(Asked::Selection(_)) => "selection (which, what N): no role of selection in a clause",
        Some(Asked::Count(_)) | Some(Asked::Amount) => "count and amount (how many, how much): read by the older parser",
        Some(Asked::Kind(_)) => "kind (what kind of): no concept of a kind",
        Some(Asked::Owner(_)) => "owner (whose): read only over a thing and \"this\"",
        None if r.lemma.as_deref() == Some("like") => "the verb like: no concept (the legend has Liking, a feeling)",
        None if r.lemma.as_deref() == Some("have") => "family: no concept (the legend has Child, no kin)",
        None if r.lemma.as_deref() == Some("be") => "far: no concept of distance",
        Some(Asked::Role(Role::Theme)) if r.group.as_ref().is_some_and(|g| g.progressive) => {
            "what someone is doing: the frame has no progressive aspect, so it would read as the trade"
        }
        Some(Asked::Role(Role::Theme)) if r.lemma.as_deref() == Some("like") => "the verb like: no concept (the legend has Liking, a feeling)",
        _ => return None,
    })
}

/// The reading of a line that is one question, when roles give one.
pub fn read_question(text: &str, cx: &LanguageContext) -> Option<Reading> {
    let r = assign(text)?;
    let (act, content) = content_of(&r, cx)?;
    Some(Reading { utt: Utterance { act, content: Some(content), cue: None }, confidence: 80, certainty: Certainty::Sure })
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
    if a.readings.is_empty() || !a.unknown.is_empty() || a.unsupported.is_some() {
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
            };
        }
    }
    a
}

/// The analysis of a line: [`base`], and where it gives no reading, an unsupported construction or
/// unknown words that a construction reads without (packet 5L4), the reading of the construction
/// ([`super::constructions::read`]).
pub fn analyze(text: &str, cx: &LanguageContext) -> Analysis {
    let a = base(text, cx);
    if !a.readings.is_empty() && a.unknown.is_empty() && a.unsupported.is_none() {
        return a;
    }
    // A construction reads its parts as lines, and a part may hold a construction; the depth is bounded.
    thread_local! {
        static DEPTH: std::cell::Cell<u8> = const { std::cell::Cell::new(0) };
    }
    if DEPTH.with(|d| d.get()) >= 3 {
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
        };
    }
    a
}

/// Whether the "it" of a clause is the empty "it" of time and weather ("What time is it?", "Is it
/// winter?", "Will it rain?"), which refers to nothing and so is no referent to ask about.
pub fn expletive_it(act: Act, c: &Content) -> bool {
    if c.pred != Concept::Be || c.agent != Arg::Third(2) {
        return false;
    }
    match act {
        Act::AskWh(Wh::When) => true,
        Act::AskIf => matches!(
            c.thing,
            Arg::Thing { concept: Concept::Winter | Concept::Spring | Concept::Summer | Concept::Autumn | Concept::Rain | Concept::Weather, .. }
        ),
        _ => false,
    }
}

#[cfg(test)]
mod probe {
    use super::*;
    #[test]
    #[ignore = "a probe"]
    fn probe_lines() {
        let cx = LanguageContext::everything();
        let text = std::fs::read_to_string(std::env::var("PROBE").unwrap()).unwrap();
        for line in text.lines().filter(|l| !l.is_empty()) {
            let a = analyze(line, &cx);
            let r = a.readings.first();
            let kind = super::super::constructions::read::read(line, &cx).map(|b| (b.kind, b.manner.register));
            let mcl = r.map(|r| super::adapt::reading_to_mcl(r)).map(|(m, l)| format!("{} lost {:?}", m.spell(), l.0));
            let toks = super::super::token::tokenize(line);
            let toks: Vec<&str> = toks.iter().map(|t| if t.cap { t.orig.as_str() } else { t.t.as_str() }).collect();
            if std::env::var("SEG").is_ok() {
                for s in super::super::segment::segment(&toks).iter().take(2) {
                    println!("   seg(words {}): {}", s.words.len(), s.segments.iter().map(|x| format!("[{} {:?} {:?} inv {:?} subj {:?}]", s.text(&x.span), x.link, x.form, x.inversion, x.subject) + &format!("{:?}", x.span)).collect::<Vec<_>>().join(" "));
                }
            }
            println!("{line}\n   read {:?} unk {} uns {:?} kind {:?}\n   mcl {:?}", r.map(|r| (r.utt.act, r.certainty)), a.unknown.len(), a.unsupported, kind, mcl);

        }
    }
}
