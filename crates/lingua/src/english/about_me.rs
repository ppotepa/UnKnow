//! Lines about oneself that the other readers do not take (lingua.md 22.20, decision 307): work, birth and
//! upbringing, arrival, age, skill, family and state. Filled by card H8; the caller is wired by the coordinator.
//!
//! The words are read through the tokens of [`super::token`], so "im", "i'm" and "u" are the words they stand for.
//! Each form is one clause of the speaker, with the tense or the modality its words give.

use super::lexicon::{self, Form};
use super::token::{self, Tok, TK};
use super::{Act, Arg, Certainty, Concept, Content, Det, Frame, Quality, Reading, Time, Utterance};
use crate::mcl::{Modality, Tense};

/// The readings of `words` (the line's words, as typed, without the final mark), one per fact, in order;
/// `None` when the line is not one of these.
pub fn read(words: &[&str]) -> Option<Vec<Reading>> {
    Some(read_text(&words.join(" "))?.into_iter().map(|(reading, _)| reading).collect())
}

/// The facts of a line as typed, in the order said, each with the byte span of its words in the line (the marks and a joining
/// "and" are outside it): one fact for a clause that is one of the forms, several for a line that joins such clauses.
/// `None` when the line is none of these.
pub fn read_text(text: &str) -> Option<Vec<(Reading, (usize, usize))>> {
    let toks = word_tokens(text);
    if let Some(all) = joined(&toks) {
        return Some(all);
    }
    let w: Vec<&str> = toks.iter().map(|t| t.t.as_str()).collect();
    let (first, last) = (toks.first()?, toks.last()?);
    Some(vec![(fact(&w)?, (first.s, last.e))])
}

/// The one fact a clause of the speaker says, by the form it has.
fn fact(w: &[&str]) -> Option<Reading> {
    work(w).or_else(|| origin(w)).or_else(|| arrival(w)).or_else(|| age(w)).or_else(|| skill(w)).or_else(|| kin(w)).or_else(|| state(w))
}

/// The facts of a line that joins clauses of the speaker, in the order said: "I work as a baker and I come from varn" is two.
/// Every clause must be one of the forms of [`fact`]; a line with a clause that is none, or with only one clause, gives nothing,
/// so that no fact is taken from part of a line and the rest dropped. A clause starts at an "I" and may end in "and". Each fact
/// has the span of its own words in the line.
fn joined(toks: &[Tok]) -> Option<Vec<(Reading, (usize, usize))>> {
    let w: Vec<&str> = toks.iter().map(|t| t.t.as_str()).collect();
    let ends: Vec<usize> = (1..w.len()).filter(|&k| w[k] == "i").chain(std::iter::once(w.len())).collect();
    let clause = |from: usize, to: usize| {
        let all = &w[from..to];
        let words = all.strip_suffix(&["and"]).unwrap_or(all);
        (!words.is_empty()).then_some(())?;
        Some((fact(words)?, (toks[from].s, toks[from + words.len() - 1].e)))
    };
    let (mut out, mut from) = (Vec::new(), 0);
    while from < w.len() {
        let to = ends.iter().copied().find(|&to| to > from && clause(from, to).is_some())?;
        out.push(clause(from, to)?);
        from = to;
    }
    (out.len() > 1).then_some(out)
}

/// The name a line gives after an introduction ("my name is anna", "i am anna", "im mira", "call me anna"): the
/// first word after the phrase, when the lexicon does not know it, capitalised ("Anna"). None when the line has no
/// such phrase, or the word after it is one the lexicon knows ("I am tired", "im from varn").
pub fn name_after_intro(words: &[&str]) -> Option<String> {
    let toks = tokens(words);
    let w: Vec<&str> = toks.iter().map(|t| t.t.as_str()).collect();
    // every introduction of the line is tried in order: "I am a baker and I am Anna" gives the name of the second
    (0..w.len()).filter_map(|i| intro_len(&w[i..]).map(|n| i + n)).find_map(|at| {
        let tok = toks.get(at)?;
        (tok.k == TK::Word && !known(&tok.t) && tok.orig.chars().all(char::is_alphabetic)).then(|| capital(&tok.orig))
    })
}

/// The words of the line as tokens: the words and the numbers, contractions expanded.
fn tokens(words: &[&str]) -> Vec<Tok> {
    word_tokens(&words.join(" "))
}

/// The words and the numbers of a text with their byte spans in it (a contraction's words share the span).
fn word_tokens(text: &str) -> Vec<Tok> {
    token::tokenize(text).into_iter().filter(|t| matches!(t.k, TK::Word | TK::Num(_))).collect()
}

/// How many words an introduction phrase takes at the start of `w`.
fn intro_len(w: &[&str]) -> Option<usize> {
    match w {
        ["my", "name", "is" | "'s", ..] => Some(3),
        ["i", "am", ..] | ["call", "me", ..] | ["name", "'s", ..] => Some(2),
        _ => None,
    }
}

/// Whether the lexicon knows a word: a function word, a number, a quality, or a noun or verb of the table.
fn known(w: &str) -> bool {
    if lexicon::is_function(w) || lexicon::quality_word(w).is_some() {
        return true;
    }
    let hit = lexicon::lookup(w);
    hit.noun.is_some() || hit.verb.is_some()
}

fn capital(s: &str) -> String {
    let mut cs = s.chars();
    cs.next().map_or(String::new(), |f| f.to_uppercase().chain(cs).collect())
}

fn num(s: &str) -> Option<u32> {
    s.parse::<u32>().ok().or_else(|| lexicon::number_word(s))
}

/// The concept of a trade word, for the trades the lexicon has a concept for.
fn trade_of(word: &str) -> Option<Concept> {
    Some(match word {
        "baker" => Concept::Baker,
        "smith" => Concept::Smith,
        "farmer" => Concept::Farmer,
        "builder" | "mason" => Concept::Builder,
        "guard" | "soldier" => Concept::Guard,
        "trader" => Concept::Trader,
        "mayor" => Concept::Mayor,
        "cook" => Concept::Cook,
        "weaver" => Concept::Weaver,
        "potter" => Concept::Potter,
        "tailor" => Concept::Tailor,
        "cooper" => Concept::Cooper,
        "host" => Concept::Host,
        "keeper" => Concept::Keeper,
        "clerk" => Concept::Clerk,
        "acolyte" => Concept::Acolyte,
        "basketmaker" => Concept::Basketmaker,
        _ => return None,
    })
}

/// A clause of the speaker with nothing else said.
fn about_speaker(pred: Concept) -> Content {
    Content { agent: Arg::Speaker, ..Content::new(pred) }
}

fn thing(concept: Concept, det: Det) -> Arg {
    Arg::Thing { concept, det, referent: None }
}

/// The reading of a statement: the frame carries the tense or the modality when the form gives one.
fn statement(mut c: Content, tense: Option<Tense>, modality: Modality) -> Reading {
    if tense.is_some() || modality != Modality::None {
        c.frame = Some(Frame { tense, aspect: None, modality, act: None, message: None });
    }
    Reading { utt: Utterance { act: Act::Assert, content: Some(c), cue: None }, confidence: 80, certainty: Certainty::Sure }
}

/// "I work as a baker", "By trade I am a farmer", "I used to be a smith", "I was a farmer before".
fn work(w: &[&str]) -> Option<Reading> {
    let (tense, trade) = match w {
        ["i", "work", "as", "a" | "an", t] => (None, *t),
        ["by", "trade", "i", "am", "a" | "an", t] => (None, *t),
        ["i", "used", "to", "be", "a" | "an", t] => (Some(Tense::Past), *t),
        ["i", "was", "a" | "an", t, "before"] => (Some(Tense::Past), *t),
        _ => return None,
    };
    let c = Content { thing: thing(trade_of(trade)?, Det::A), ..about_speaker(Concept::Be) };
    Some(statement(c, tense, Modality::None))
}

/// "I was born in Varn", "I grew up in Varn", "I grew up by the river", "My village is Varn".
fn origin(w: &[&str]) -> Option<Reading> {
    let (pred, tense, rest) = match w {
        ["i", "was", "born", "in", rest @ ..] => (Concept::Come, Some(Tense::Past), rest),
        ["i", "grew", "up", "in" | "by", rest @ ..] => (Concept::Live, Some(Tense::Past), rest),
        ["my", "village", "is", rest @ ..] => (Concept::Live, None, rest),
        _ => return None,
    };
    let place = place_of(rest)?;
    Some(statement(Content { place, ..about_speaker(pred) }, tense, Modality::None))
}

/// A place given by one word the lexicon does not know (a name), or by "the" and a noun the lexicon knows.
fn place_of(rest: &[&str]) -> Option<Arg> {
    match rest {
        [name] if !known(name) && name.chars().all(char::is_alphabetic) => Some(Arg::Name(capital(name))),
        ["the", noun] => Some(thing(lexicon::lookup(noun).noun?.0, Det::The)),
        _ => None,
    }
}

/// "I got here yesterday", "This is my first day here", "I'm only passing through", "I'm traveling north".
fn arrival(w: &[&str]) -> Option<Reading> {
    match w {
        ["i", "got", "here", "yesterday"] => {
            Some(statement(Content { time: Time::Yesterday, ..about_speaker(Concept::Arrive) }, None, Modality::None))
        }
        ["this", "is", "my", "first", "day", "here"] => {
            Some(statement(Content { time: Time::Today, ..about_speaker(Concept::Arrive) }, None, Modality::None))
        }
        ["i", "am", "only", "passing", "through"] => {
            Some(statement(Content { neg: true, ..about_speaker(Concept::Stay) }, None, Modality::None))
        }
        ["i", "am", "travelling" | "traveling", dir] => {
            let concept = match *dir {
                "north" => Concept::North,
                "south" => Concept::South,
                "east" => Concept::East,
                "west" => Concept::West,
                _ => return None,
            };
            Some(statement(Content { ongoing: true, place: thing(concept, Det::Bare), ..about_speaker(Concept::Go) }, None, Modality::None))
        }
        _ => None,
    }
}

/// "I am thirty years old", "I'm twenty": the age as years, the short wording for the second.
fn age(w: &[&str]) -> Option<Reading> {
    let (years, brief) = match w {
        ["i", "am", n, "years", "old"] => (num(n)?, false),
        ["i", "am", n] => (num(n)?, true),
        _ => return None,
    };
    if years == 0 || years > 120 {
        return None;
    }
    let c = Content { qty: Some(years), brief_age: brief, thing: thing(Concept::Year, Det::Bare), ..about_speaker(Concept::Have) };
    Some(statement(c, None, Modality::None))
}

/// "I can pay", "I know how to build": the verb of the skill, held as ability.
fn skill(w: &[&str]) -> Option<Reading> {
    let verb = match w {
        ["i", "can", v] => *v,
        ["i", "know", "how", "to", v] => *v,
        _ => return None,
    };
    let (concept, form) = lexicon::lookup(verb).verb?;
    if form != Form::Base {
        return None;
    }
    Some(statement(about_speaker(concept), None, Modality::Can))
}

/// "I'm married", "I'm not married", "I have a wife", "I have two children".
fn kin(w: &[&str]) -> Option<Reading> {
    let spouse = |neg: bool| Content { neg, thing: thing(Concept::Spouse, Det::A), ..about_speaker(Concept::Have) };
    match w {
        ["i", "am", "married"] => Some(statement(spouse(false), None, Modality::None)),
        ["i", "am", "not", "married"] => Some(statement(spouse(true), None, Modality::None)),
        ["i", "have", "a" | "an", "wife" | "husband"] => Some(statement(spouse(false), None, Modality::None)),
        ["i", "have", n, "children" | "child"] => {
            let c = Content { qty: Some(num(n)?), thing: thing(Concept::Child, Det::Bare), ..about_speaker(Concept::Have) };
            Some(statement(c, None, Modality::None))
        }
        _ => None,
    }
}

/// "I feel sick", "I feel better", "I feel well": how the speaker is, as a quality of the speaker.
fn state(w: &[&str]) -> Option<Reading> {
    let quality = match w {
        ["i", "feel", "sick" | "ill"] => Quality::Ill,
        ["i", "feel", "better"] => Quality::Better,
        ["i", "feel", "well"] => Quality::Well,
        _ => return None,
    };
    Some(statement(Content { quality: Some(quality), ..about_speaker(Concept::Be) }, None, Modality::None))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The clause of the one reading `read` gives for `line`.
    fn clause(line: &str) -> Content {
        let words: Vec<&str> = line.split_whitespace().collect();
        let mut readings = read(&words).unwrap_or_else(|| panic!("no reading for {line:?}"));
        assert_eq!(readings.len(), 1, "{line:?}");
        readings.remove(0).utt.content.expect("a clause")
    }

    fn frame_tense(c: &Content) -> Option<Tense> {
        c.frame.as_ref().and_then(|f| f.tense)
    }

    fn is_can(c: &Content) -> bool {
        c.frame.as_ref().is_some_and(|f| matches!(f.modality, Modality::Can))
    }

    #[test]
    fn work_forms() {
        let c = clause("I work as a baker");
        assert_eq!((c.pred, c.agent.clone(), c.thing.clone()), (Concept::Be, Arg::Speaker, thing(Concept::Baker, Det::A)));
        assert_eq!(clause("By trade I am a farmer").thing, thing(Concept::Farmer, Det::A));
        let c = clause("I used to be a smith");
        assert_eq!(c.thing, thing(Concept::Smith, Det::A));
        assert_eq!(frame_tense(&c), Some(Tense::Past));
        let c = clause("I was a farmer before");
        assert_eq!(c.thing, thing(Concept::Farmer, Det::A));
        assert_eq!(frame_tense(&c), Some(Tense::Past));
        assert!(read(&["i", "work", "as", "a", "miller"]).is_none());
    }

    #[test]
    fn origin_forms() {
        let c = clause("I was born in Varn");
        assert_eq!((c.pred, c.agent.clone(), c.place.clone()), (Concept::Come, Arg::Speaker, Arg::Name("Varn".into())));
        assert_eq!(frame_tense(&c), Some(Tense::Past));
        let c = clause("I grew up in varn");
        assert_eq!((c.pred, c.place.clone()), (Concept::Live, Arg::Name("Varn".into())));
        let c = clause("I grew up by the river");
        assert_eq!(c.place, thing(Concept::River, Det::The));
        let c = clause("My village is Varn");
        assert_eq!((c.pred, c.place.clone()), (Concept::Live, Arg::Name("Varn".into())));
        assert!(read(&["my", "village", "is", "two", "days", "away"]).is_none());
    }

    #[test]
    fn arrival_forms() {
        let c = clause("I got here yesterday");
        assert_eq!((c.pred, c.time.clone()), (Concept::Arrive, Time::Yesterday));
        let c = clause("This is my first day here");
        assert_eq!((c.pred, c.time.clone()), (Concept::Arrive, Time::Today));
        let c = clause("I'm only passing through");
        assert_eq!((c.pred, c.neg), (Concept::Stay, true));
        let c = clause("I'm traveling north");
        assert_eq!((c.pred, c.place.clone(), c.ongoing), (Concept::Go, thing(Concept::North, Det::Bare), true));
    }

    #[test]
    fn age_forms() {
        let c = clause("I am thirty years old");
        assert_eq!((c.pred, c.qty, c.brief_age), (Concept::Have, Some(30), false));
        assert_eq!(c.thing, thing(Concept::Year, Det::Bare));
        let c = clause("I'm twenty");
        assert_eq!((c.qty, c.brief_age), (Some(20), true));
        assert!(read(&["i", "am", "tired"]).is_none());
    }

    #[test]
    fn skill_forms() {
        let c = clause("I can pay");
        assert_eq!((c.pred, c.agent.clone()), (Concept::Pay, Arg::Speaker));
        assert!(is_can(&c));
        let c = clause("I know how to build");
        assert_eq!(c.pred, Concept::Build);
        assert!(is_can(&c));
    }

    #[test]
    fn kin_forms() {
        let c = clause("I'm married");
        assert_eq!((c.pred, c.neg, c.thing.clone()), (Concept::Have, false, thing(Concept::Spouse, Det::A)));
        assert!(clause("I'm not married").neg);
        assert_eq!(clause("I have a wife").thing, thing(Concept::Spouse, Det::A));
        let c = clause("I have two children");
        assert_eq!((c.pred, c.qty), (Concept::Have, Some(2)));
        assert_eq!(c.thing, thing(Concept::Child, Det::Bare));
    }

    #[test]
    fn state_forms() {
        let c = clause("I feel sick");
        assert_eq!((c.pred, c.quality), (Concept::Be, Some(Quality::Ill)));
        assert_eq!(clause("I feel better").quality, Some(Quality::Better));
    }

    #[test]
    fn a_name_after_an_introduction_is_capitalised() {
        assert_eq!(name_after_intro(&["i", "am", "anna"]), Some("Anna".to_string()));
        assert_eq!(name_after_intro(&["my", "name", "is", "anna"]), Some("Anna".to_string()));
        assert_eq!(name_after_intro(&["hello", "im", "mira"]), Some("Mira".to_string()));
        assert_eq!(name_after_intro(&["call", "me", "anna"]), Some("Anna".to_string()));
        assert_eq!(name_after_intro(&["my", "names", "anna"]), Some("Anna".to_string()));
    }

    #[test]
    fn a_name_is_found_in_a_later_introduction_and_in_a_joined_line() {
        assert_eq!(name_after_intro(&["i", "am", "anna", "and", "i", "work", "as", "a", "baker"]), Some("Anna".to_string()));
        assert_eq!(name_after_intro(&["i", "am", "a", "baker", "and", "i", "am", "anna"]), Some("Anna".to_string()));
        assert_eq!(name_after_intro(&["i", "am", "tired", "and", "i", "am", "from", "varn"]), None);
    }

    #[test]
    fn joined_facts_come_in_the_order_said_and_never_from_part_of_a_line() {
        let both = read(&["I", "work", "as", "a", "baker", "and", "I", "was", "born", "in", "Varn"]).expect("two facts");
        assert_eq!(both.len(), 2);
        let (first, second) = (both[0].utt.content.as_ref().unwrap(), both[1].utt.content.as_ref().unwrap());
        assert_eq!((first.pred, first.thing.clone()), (Concept::Be, thing(Concept::Baker, Det::A)));
        assert_eq!((second.pred, second.place.clone()), (Concept::Come, Arg::Name("Varn".into())));
        // a clause that is none of the forms gives no fact at all: nothing is taken and the rest dropped
        assert!(read(&["I", "work", "as", "a", "baker", "and", "I", "love", "this", "town"]).is_none());
        // one clause is one fact, and a form with an inner "I" is one clause
        assert_eq!(read(&["I", "work", "as", "a", "baker"]).expect("one fact").len(), 1);
        let long = read(&["By", "trade", "I", "am", "a", "farmer", "and", "I", "feel", "well"]).expect("two facts");
        assert_eq!(long.len(), 2);
        assert_eq!(long[0].utt.content.as_ref().unwrap().thing, thing(Concept::Farmer, Det::A));
        assert_eq!(long[1].utt.content.as_ref().unwrap().quality, Some(Quality::Well));
    }

    #[test]
    fn each_joined_fact_has_the_span_of_its_own_words_in_the_line() {
        let line = "I work as a baker and I was born in Varn.";
        let found = read_text(line).expect("two facts");
        assert_eq!(found.len(), 2);
        // the joining "and" and the final mark belong to no fact
        assert_eq!(&line[found[0].1 .0..found[0].1 .1], "I work as a baker");
        assert_eq!(&line[found[1].1 .0..found[1].1 .1], "I was born in Varn");
        let one = read_text("I'm twenty.").expect("one fact");
        assert_eq!(one.len(), 1);
        assert_eq!(one[0].1, (0, "I'm twenty".len()));
    }

    #[test]
    fn a_known_word_after_an_introduction_is_no_name() {
        assert_eq!(name_after_intro(&["i", "am", "tired"]), None);
        assert_eq!(name_after_intro(&["im", "from", "varn"]), None);
        assert_eq!(name_after_intro(&["i", "am", "a", "trader"]), None);
        assert_eq!(name_after_intro(&["varn", "is", "nice"]), None);
    }

    #[test]
    fn identity_condition_and_profession_of_a_joined_introduction_are_read_apart() {
        // identity is a name the introduction gives, never a fact of the joined list
        let said = ["I", "am", "Anna", "and", "I", "work", "as", "a", "baker"];
        assert_eq!(name_after_intro(&said), Some("Anna".to_string()));
        assert!(read(&said).is_none(), "a clause that gives only a name is no fact: nothing is taken from part of the line");
        // condition and profession are two facts, in the order said, each with its own typed field
        let facts = read(&["I", "feel", "sick", "and", "I", "work", "as", "a", "baker"]).expect("two facts");
        assert_eq!(facts.len(), 2);
        let (first, second) = (facts[0].utt.content.as_ref().unwrap(), facts[1].utt.content.as_ref().unwrap());
        assert_eq!(first.quality, Some(Quality::Ill));
        assert_eq!(first.thing, Arg::None);
        assert_eq!(second.quality, None);
        assert_eq!(second.thing, thing(Concept::Baker, Det::A));
        // the reverse order keeps the reverse order
        let back = read(&["I", "work", "as", "a", "baker", "and", "I", "feel", "sick"]).expect("two facts");
        assert_eq!(back[0].utt.content.as_ref().unwrap().thing, thing(Concept::Baker, Det::A));
        assert_eq!(back[1].utt.content.as_ref().unwrap().quality, Some(Quality::Ill));
    }
}
