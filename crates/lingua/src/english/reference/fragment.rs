//! A part of a sentence that goes on from the last question or request: "And a candle.", "What about tomorrow?",
//! "No, sorry, I meant three." The question is read again with that one part replaced.

use super::*;
use super::super::lexicon;

/// The one part a fragment puts in the place of another.
enum Part {
    Thing(Arg, Option<u32>),
    Count(u32),
    Person(Arg),
    Place(Arg),
    Time(Time),
}

struct Fragment {
    /// One part, or two things joined by "and".
    parts: Vec<Part>,
    /// The part corrects what was said before and does not add to it.
    replaces: bool,
}

pub(super) fn resolve_fragment(text: &str, cx: &LanguageContext) -> Option<Analysis> {
    let mut frag = fragment(text, cx)?;
    let second = if frag.parts.len() == 2 { frag.parts.pop() } else { None };
    let first = frag.parts.pop()?;
    let (act, mut c) = asked_before(cx, &first, frag.replaces)?;
    c.coins = None;
    c.link = None;
    c.frame = None;
    c.reason = None;
    c.replaces = frag.replaces;
    let mut other = c.clone();
    if !put(&mut c, act, first) {
        return None;
    }
    if let Some(part) = second {
        if !put(&mut other, act, part) {
            return None;
        }
        c.link = Some(Box::new(Link { op: crate::mcl::Op::And, others: vec![other], holder: Arg::None }));
    }
    let mut a = reading(act, Some(c), 85);
    // "What about him?": the pronoun takes its record
    fill(&mut a, cx);
    Some(a)
}

/// What the fragment goes on from: the last question or request of the one who speaks, else a question that was the last
/// line. A price just told makes a bare thing ask for its own price.
fn asked_before(cx: &LanguageContext, part: &Part, replaces: bool) -> Option<(Act, Content)> {
    let told_price = cx.last.as_ref().filter(|u| u.act == Act::Assert).and_then(|u| u.content.as_ref()).is_some_and(|c| c.pred == Concept::Cost);
    if told_price && !replaces && matches!(part, Part::Thing(..)) {
        return Some((Act::AskWh(Wh::HowMuch), Content::new(Concept::Cost)));
    }
    let kept = cx.mentions.iter().find(|m| m.kind == Kind::Asked).and_then(|m| m.said.as_deref());
    match kept {
        Some(u) => Some((u.act, borrowed(u.content.clone()?))),
        // The line before was the other's: its "you" is the one who now speaks, and a part it left open is no part
        // of a question of one's own.
        None => {
            let (act, c) = last_question(cx)?;
            let c = c.turned();
            (![&c.agent, &c.patient, &c.thing, &c.place, &c.owner].contains(&&Arg::Asked)).then_some((act, c))
        }
    }
}

fn number(word: &str) -> Option<u32> {
    word.parse().ok().or_else(|| lexicon::number_word(word))
}

/// The words of a fragment without what leads it in ("and", "what about", "no, sorry, I meant") or trails it.
fn fragment(text: &str, cx: &LanguageContext) -> Option<Fragment> {
    let orig = orig_words(text);
    let low: Vec<String> = orig.iter().map(|w| w.to_lowercase()).collect();
    let at = |i: usize| low.get(i).map_or("", String::as_str);
    let (mut i, mut led, mut replaces) = (0, false, false);
    loop {
        match (at(i), at(i + 1)) {
            ("no" | "sorry" | "actually" | "well" | "oh" | "so", _) => i += 1,
            ("i", "meant" | "mean" | "said") | ("make", "that" | "it") => {
                replaces = true;
                i += 2;
            }
            ("and" | "or", _) => {
                led = true;
                i += 1;
            }
            ("what" | "how", "about") => {
                led = true;
                i += 2;
            }
            _ => break,
        }
    }
    // a bare part with no lead goes on only as a question: said flat it answers one
    if !led && !replaces && !text.trim_end().ends_with('?') {
        return None;
    }
    let mut end = low.len();
    if replaces {
        // "... three loaves, not two."
        end = low[i..].iter().position(|w| w == "not").map_or(end, |p| i + p);
    }
    while end > i && matches!(low[end - 1].as_str(), "please" | "then" | "instead" | "too" | "also") {
        end -= 1;
    }
    if i >= end || end - i > 7 {
        return None;
    }
    let (orig, low) = (&orig[i..end], &low[i..end]);
    let parts = match low.iter().position(|w| w == "and") {
        Some(p) => {
            let (x, y) = (part(&orig[..p], &low[..p], cx)?, part(&orig[p + 1..], &low[p + 1..], cx)?);
            if !matches!((&x, &y), (Part::Thing(..), Part::Thing(..))) {
                return None;
            }
            vec![x, y]
        }
        None => vec![part(orig, low, cx)?],
    };
    // a lone capitalised word with no lead is a name only when the talk knows it: "Really?" is nobody
    let known = |n: &str| {
        cx.mentions.iter().filter_map(|m| m.name.as_deref()).chain(cx.referents.iter().filter_map(|r| r.name.as_deref())).any(|x| x.split_whitespace().next().is_some_and(|f| f.eq_ignore_ascii_case(n)))
    };
    if !led && !replaces && parts.iter().any(|p| matches!(p, Part::Person(Arg::Name(n)) if !known(n))) {
        return None;
    }
    Some(Fragment { parts, replaces })
}

/// What one group of words is.
fn part(orig: &[String], low: &[String], cx: &LanguageContext) -> Option<Part> {
    let first = low.first()?.as_str();
    let tail = |n: usize| part(&orig[n..], &low[n..], cx);
    // "from there to the market", "to the market", "at the inn"
    if first == "from" {
        if let Some(to) = low.iter().position(|w| w == "to") {
            return tail(to + 1).filter(|p| matches!(p, Part::Place(_)));
        }
    }
    if matches!(first, "to" | "at" | "in" | "near" | "from") {
        return tail(1).filter(|p| matches!(p, Part::Place(_)));
    }
    if first == "for" {
        return tail(1);
    }
    if let Some(time) = lexicon::time_unit(first) {
        let rest = low.get(1..).unwrap_or_default();
        let of_day = matches!(rest, [w] if matches!(w.as_str(), "morning" | "noon" | "afternoon" | "evening" | "night"));
        return (rest.is_empty() || of_day).then_some(Part::Time(time));
    }
    if let Some(n) = number(first) {
        return match tail(1) {
            None if low.len() == 1 => Some(Part::Count(n)),
            Some(Part::Thing(arg, _)) => Some(Part::Thing(arg, Some(n))),
            _ => None,
        };
    }
    if let ["something" | "anything", "to", verb] = low.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        let (concept, _) = lexicon::lookup(verb).verb?;
        return Some(Part::Thing(Arg::Thing { concept, det: Det::Open, referent: None }, None));
    }
    if let [w] = low {
        match w.as_str() {
            "him" => return Some(Part::Person(Arg::Third(0))),
            "her" => return Some(Part::Person(Arg::Third(1))),
            "them" => return Some(Part::Person(Arg::Third(3))),
            _ => {}
        }
    }
    // a noun typed with a capital at the start of a line is the noun, not a name
    let noun = low.len() == 1 && super::super::read::noun_concept(first).is_some();
    let arg = super::super::read::arg_of_text(if noun { low } else { orig }, cx)?;
    if matches!(arg, Arg::Third(_)) {
        return Some(Part::Person(arg));
    }
    match kind_of_arg(&arg)? {
        Kind::Person => Some(Part::Person(arg)),
        Kind::Place => Some(Part::Place(arg)),
        _ => Some(Part::Thing(arg, matches!(first, "a" | "an").then_some(1))),
    }
}

/// Puts the part where its kind belongs in the clause; false when the clause has no place for it.
fn put(c: &mut Content, act: Act, part: Part) -> bool {
    // "Tell me about the smith.": what is told of is the thing
    let told = c.pred == Concept::Tell && act == Act::Request && c.agent == Arg::Addressee && c.patient == Arg::Speaker;
    let other = |a: &Arg| !matches!(a, Arg::None | Arg::Speaker | Arg::Addressee | Arg::Asked);
    match part {
        Part::Thing(arg, qty) => {
            let subject = !told && !matches!(c.thing, Arg::Thing { .. } | Arg::Name(_) | Arg::Third(_)) && matches!(c.agent, Arg::Thing { .. });
            if subject {
                c.agent = arg;
            } else {
                c.thing = arg;
            }
            // a count asked before was of the thing replaced
            c.qty = qty.or(c.qty.map(|_| 1));
        }
        Part::Count(n) => {
            if c.qty.is_none() && !matches!(c.thing, Arg::Thing { .. } | Arg::Third(_)) {
                return false;
            }
            c.qty = Some(n);
        }
        Part::Person(arg) => {
            if told {
                c.thing = arg;
            } else if other(&c.patient) {
                c.patient = arg;
            } else if other(&c.agent) {
                c.agent = arg;
            } else if other(&c.owner) {
                c.owner = arg;
            } else if other(&c.thing) {
                c.thing = arg;
            } else {
                c.patient = arg;
            }
        }
        Part::Place(arg) => {
            // "Where is the inn?" "And the market?": the place is what is asked about
            if c.place == Arg::Asked || c.place == Arg::None && c.pred == Concept::Be && other(&c.agent) {
                c.agent = arg;
            } else {
                c.place = arg;
            }
        }
        Part::Time(time) => c.time = time,
    }
    true
}

#[cfg(test)]
mod after_their_question {
    use super::*;

    fn asked(agent: Arg) -> LanguageContext {
        let mut k = Content::new(Concept::Need);
        k.agent = agent;
        k.thing = Arg::Thing { concept: Concept::Bread, det: Det::Bare, referent: None };
        let mut cx = LanguageContext::everything();
        cx.last = Some(Utterance { act: Act::AskIf, content: Some(k), cue: None });
        cx
    }

    #[test]
    fn the_persons_of_their_question_change_places() {
        let (_, c) = asked_before(&asked(Arg::Addressee), &Part::Count(2), false).expect("a question to go on from");
        assert_eq!(c.agent, Arg::Speaker);
    }

    #[test]
    fn a_part_their_question_left_open_makes_no_question_of_ones_own() {
        assert!(asked_before(&asked(Arg::Asked), &Part::Count(2), false).is_none());
    }
}
