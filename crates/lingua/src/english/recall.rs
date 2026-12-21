//! Questions and statements about a talk and about what one has seen and been told (packet L1, docs/lingua.md
//! sections 18 and 19, decision 59): "Did we talk yesterday?", "What did I ask you?", "Have you seen me before?",
//! "Do you remember me?", "Do I owe you anything?".
//!
//! Each shape is a whole line: every word of it is read, and a line with a word more is not read here, so
//! nothing said is dropped. The message is built here, in MCL, and stands as the line's own message
//! ([`Frame::message`]); the older parser's fields of [`Content`] are filled as far as they go.
//!
//! * The verbs: talk (also speak, spoke, spoken), meet, quarrel, see, ask, tell and owe, in the past ("did", "have",
//!   or the plain past), and "do you remember" before a question word or before a person.
//! * "we" is the speaker with the addressee for a talk and a meeting only (`Talk(agent: speaker,
//!   recipient: addressee)`, `Meet(agent: speaker, patient: addressee)`); for any other verb the line is not read.
//! * "Do you remember when ..." and "Do you remember what ..." are the question of the clause itself: what is asked
//!   is the time or the thing, as "When did we talk?" asks it.
//! * "Who was at the market this morning?": the past of the day part that is now.
//! * Round 2 (docs/lingua.md 19.6): say, sell, buy, pay and hear; a person by name ("Have you seen Alta today?",
//!   "I sold Alta bread today."); "Who did you talk to today?"; "Do you know who I am?"; "Did anyone come in today?"
//!   and "Who came in this morning?" (a coming to the place of the talk, `cx.here`); "Have I been here before?",
//!   "Was I here before?" and "When was I last here?".

use super::lexicon as lex;
use super::token::{tokenize, TK};
use super::*;
use crate::mcl::legend;
use crate::mcl::{self, Attrs, Ent, Node, NodeId, Role as MRole, Tense};

mod build;
use self::build::message_of;
mod persons;
pub(super) use self::persons::why_reading;
#[cfg(test)]
pub use self::persons::read;
#[cfg(test)]
pub use self::persons::read_in;
pub(super) use self::persons::implicit_recall;
pub use self::persons::analysis_in;
pub(super) use self::persons::open_buy_needs_recall;

/// The line as lower-case words with the words as typed (for a name), and its end mark.
struct Line {
    w: Vec<String>,
    orig: Vec<String>,
    mark: char,
}

fn line_of(text: &str) -> Option<Line> {
    let mut l = Line { w: Vec::new(), orig: Vec::new(), mark: '.' };
    let mut ended = false;
    for t in tokenize(text) {
        if ended {
            return None;
        }
        match t.k {
            TK::Word => {
                l.w.push(t.t);
                l.orig.push(t.orig);
            }
            TK::Punct(p @ ('.' | '?')) => {
                l.mark = p;
                ended = true;
            }
            _ => return None,
        }
    }
    (!l.w.is_empty()).then_some(l)
}

/// The verbs of this file.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum V {
    Talk,
    Meet,
    Quarrel,
    See,
    Ask,
    Tell,
    Owe,
    Say,
    Sell,
    Buy,
    Give,
    Pay,
    Hear,
}

impl V {
    fn name(self) -> &'static str {
        match self {
            V::Talk => "Talk",
            V::Meet => "Meet",
            V::Quarrel => "Quarrel",
            V::See => "See",
            V::Ask => "Ask",
            V::Tell => "Tell",
            V::Owe => "Owe",
            V::Say => "Say",
            V::Sell => "Sell",
            V::Buy => "Buy",
            V::Give => "Give",
            V::Pay => "Pay",
            V::Hear => "Hear",
        }
    }

    fn concept(self) -> Concept {
        match self {
            V::Talk => Concept::Talk,
            V::Meet => Concept::Meet,
            V::Quarrel => Concept::Quarrel,
            V::See => Concept::See,
            V::Ask => Concept::Ask,
            V::Tell => Concept::Tell,
            V::Owe => Concept::Do,
            V::Say => Concept::Say,
            V::Sell => Concept::Sell,
            V::Buy => Concept::Buy,
            V::Give => Concept::Give,
            V::Pay => Concept::Pay,
            V::Hear => Concept::Hear,
        }
    }

    /// Whether a person may stand in the line by name ("Have you seen Alta?", "I sold Alta bread", "I gave bread to Alta").
    fn names_persons(self) -> bool {
        matches!(self, V::See | V::Sell | V::Buy | V::Give | V::Pay | V::Hear)
    }
}

/// The verb of a plain past ("talked", "spoke", "met").
fn past_verb(w: &str) -> Option<V> {
    Some(match w {
        "talked" | "spoke" => V::Talk,
        "met" => V::Meet,
        "quarrelled" | "quarreled" => V::Quarrel,
        "saw" | "noticed" => V::See,
        "asked" => V::Ask,
        "told" => V::Tell,
        "said" => V::Say,
        "sold" => V::Sell,
        "bought" => V::Buy,
        "gave" => V::Give,
        "paid" => V::Pay,
        "heard" => V::Hear,
        _ => return None,
    })
}

/// The verb of a past participle ("have you seen").
fn participle_verb(w: &str) -> Option<V> {
    Some(match w {
        "talked" | "spoken" => V::Talk,
        "met" => V::Meet,
        "quarrelled" | "quarreled" => V::Quarrel,
        "seen" | "noticed" => V::See,
        "asked" => V::Ask,
        "told" => V::Tell,
        "said" => V::Say,
        "sold" => V::Sell,
        "bought" => V::Buy,
        "given" => V::Give,
        "paid" => V::Pay,
        "heard" => V::Hear,
        _ => return None,
    })
}

/// The verb of a base form ("did we talk").
fn base_verb(w: &str) -> Option<V> {
    Some(match w {
        "talk" | "speak" => V::Talk,
        "meet" => V::Meet,
        "quarrel" => V::Quarrel,
        "see" | "notice" => V::See,
        "ask" => V::Ask,
        "tell" => V::Tell,
        "owe" => V::Owe,
        "say" => V::Say,
        "sell" => V::Sell,
        "buy" => V::Buy,
        "give" => V::Give,
        "pay" => V::Pay,
        "hear" => V::Hear,
        _ => return None,
    })
}

/// Who a subject or an object is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum P {
    Speaker,
    Addressee,
    /// "we": the two who speak.
    Both,
}

fn subject(w: &str) -> Option<P> {
    Some(match w {
        "i" => P::Speaker,
        "you" => P::Addressee,
        "we" => P::Both,
        _ => return None,
    })
}

fn object(w: &str) -> Option<P> {
    Some(match w {
        "me" => P::Speaker,
        "you" => P::Addressee,
        "us" => P::Both,
        _ => return None,
    })
}

/// The day or part of a day a line names.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Day {
    Yesterday,
    Today,
    /// "this morning", "this afternoon", "this evening": the part of the day that is now.
    This(&'static str),
}

type NameSpan = (usize, usize);

/// What the words after the verb (and the subject) say.
#[derive(Default, Debug)]
struct Rest {
    day: Option<Day>,
    /// A person as an object ("you", "me").
    object: Option<P>,
    /// "to you", "with me".
    with: Option<P>,
    /// A recipient introduced by "to", distinct from "with" for giving.
    to: Option<P>,
    /// "to Alta" (the words of the name), for the verbs that name a person.
    with_name: Option<NameSpan>,
    /// "from you", "from Alta".
    from: Option<P>,
    from_name: Option<NameSpan>,
    /// A person's name as an object ("Alta" in "seen Alta", "sold Alta bread").
    name: Option<NameSpan>,
    /// "to" with nothing after it ("Who did you talk to today?").
    dangling_to: bool,
    /// The words of "about X", or of an object that is a thing ("my name").
    about: Vec<usize>,
    /// "about" with nothing after it ("What did we talk about?").
    dangling_about: bool,
    /// An indefinite item such as "anything" or "something".
    anything: bool,
    /// Only the exact word "anything" leaves the item of a Buy unrestricted.
    unrestricted: bool,
    /// Bare "any", which this reader accepts only with an explicit Buy source.
    bare_any: bool,
    /// A time or aspect modifier this reader cannot preserve exactly.
    unmodelled: bool,
    /// A thing as the object ("my name", "bread").
    thing: Vec<usize>,
}

/// Words that add nothing to the meaning of these lines.
fn is_filler(w: &str) -> bool {
    matches!(w, "before" | "ever" | "last" | "already" | "again" | "around" | "earlier" | "yet")
}

fn part_of_day(w: &str) -> Option<&'static str> {
    Some(match w {
        "morning" => "Morning",
        "afternoon" => "Afternoon",
        "evening" => "Evening",
        _ => return None,
    })
}

/// A word that is a person's name in the line: capitalised, not the first word, not a word of the lexicon.
fn is_name_word(l: &Line, i: usize) -> bool {
    i > 0
        && l.orig[i].chars().next().is_some_and(char::is_uppercase)
        && subject(&l.w[i]).is_none()
        && object(&l.w[i]).is_none()
        && lex::lookup(&l.w[i]).verb.is_none()
        && lex::lookup(&l.w[i]).noun.is_none()
}

/// A contiguous capitalised name, limited by the same rules as an MCL name.
fn name_span(l: &Line, start: usize, to: usize) -> Option<NameSpan> {
    if start >= to || !is_name_word(l, start) {
        return None;
    }
    let mut end = start + 1;
    while end < to && is_name_word(l, end) {
        end += 1;
    }
    crate::mcl::good_name(&l.orig[start..end].join(" ")).then_some((start, end))
}

fn rest_of(l: &Line, from: usize, to: usize, persons: bool, stranded_about: bool) -> Option<Rest> {
    let mut r = Rest::default();
    let mut i = from;
    while i < to {
        let w = l.w[i].as_str();
        match w {
            "yesterday" if r.day.is_none() => r.day = Some(Day::Yesterday),
            "today" if r.day.is_none() => r.day = Some(Day::Today),
            "this" if r.day.is_none() && i + 1 < to && part_of_day(&l.w[i + 1]).is_some() => {
                r.day = Some(Day::This(part_of_day(&l.w[i + 1])?));
                i += 1;
            }
            "anything" => {
                r.anything = true;
                r.unrestricted = true;
            }
            "something" => r.anything = true,
            "any" if i + 1 < to && l.w[i + 1] == "from" => r.bare_any = true,
            "to" if !r.dangling_to && (i + 1 == to || matches!(l.w[i + 1].as_str(), "yesterday" | "today" | "this")) => r.dangling_to = true,
            "to" | "with" if r.with.is_none() && r.with_name.is_none() && i + 1 < to && object(&l.w[i + 1]).is_some() => {
                r.with = object(&l.w[i + 1]);
                if w == "to" {
                    r.to = r.with;
                }
                i += 1;
            }
            "to" if persons && r.with.is_none() && r.with_name.is_none() && i + 1 < to && is_name_word(l, i + 1) => {
                let span = name_span(l, i + 1, to)?;
                r.with_name = Some(span);
                i = span.1 - 1;
            }
            "from" if r.from.is_none() && r.from_name.is_none() && i + 1 < to && object(&l.w[i + 1]).is_some() => {
                r.from = object(&l.w[i + 1]);
                i += 1;
            }
            "from" if persons && r.from.is_none() && r.from_name.is_none() && i + 1 < to && is_name_word(l, i + 1) => {
                let span = name_span(l, i + 1, to)?;
                r.from_name = Some(span);
                i = span.1 - 1;
            }
            _ if persons && r.name.is_none() && is_name_word(l, i) => {
                let span = name_span(l, i, to)?;
                r.name = Some(span);
                i = span.1 - 1;
            }
            "about" if r.about.is_empty() => {
                // up to the next word that is not of a noun group
                let start = i + 1;
                let mut j = start;
                while j < to && is_group_word(l, j, j == start) {
                    j += 1;
                }
                if j == start {
                    if start == to || (stranded_about && matches!(l.w[start].as_str(), "today" | "yesterday" | "this")) {
                        r.dangling_about = true;
                    } else {
                        return None;
                    }
                } else {
                    r.about = (start..j).collect();
                }
                i = j - 1;
            }
            "before" | "last" | "again" | "around" | "earlier" => r.unmodelled = true,
            _ if is_filler(w) => {}
            _ if object(w).is_some() && r.object.is_none() => r.object = object(w),
            _ if is_group_word(l, i, true) && r.thing.is_empty() => {
                let start = i;
                let mut j = start;
                while j < to && is_group_word(l, j, j == start) {
                    j += 1;
                }
                r.thing = (start..j).collect();
                i = j - 1;
            }
            _ => return None,
        }
        i += 1;
    }
    Some(r)
}

/// Whether a word may be in a noun group of these lines: a determiner or a word the lexicon has as a noun or
/// a name. (A word that is a pronoun, a day or a filler is not.)
fn is_group_word(l: &Line, i: usize, first: bool) -> bool {
    let w = l.w[i].as_str();
    if matches!(w, "my" | "your" | "the" | "a" | "an" | "some" | "any") {
        return first;
    }
    if subject(w).is_some() || object(w).is_some() || is_filler(w) || matches!(w, "yesterday" | "today" | "this" | "to" | "with" | "from" | "about" | "anything" | "something") {
        return false;
    }
    quantity_word(w).is_some()
        || lex::lookup(w).noun.is_some()
        || (i > 0 && l.orig[i].chars().next().is_some_and(char::is_uppercase) && lex::lookup(w).verb.is_none())
}

fn quantity_word(w: &str) -> Option<u32> {
    lex::number_word(w).or_else(|| w.parse::<u32>().ok())
}

fn det_of(w: &str) -> Option<Det> {
    Some(match w {
        "my" => Det::My,
        "your" => Det::Your,
        "the" => Det::The,
        "a" | "an" => Det::A,
        "some" | "any" => Det::Some,
        _ => return None,
    })
}

/// The message under construction: the event at node 0 and its roles.
struct Build {
    nodes: Vec<Node>,
    roles: Vec<(MRole, NodeId)>,
    names: Vec<String>,
}

/// What a question word asks.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Wh {
    When,
    What,
    Who,
}

/// The clause: who, which verb, what follows it, and what is asked, if anything.
struct Clause {
    subj: P,
    verb: V,
    from: usize,
    to: usize,
    asked: Option<Wh>,
    negative: bool,
}

fn without_tense(mut m: mcl::Message) -> mcl::Message {
    if let Some(Node::Ev { attrs, .. }) = m.nodes.first_mut() {
        attrs.tense = None;
    }
    m
}

fn arg_of(p: P) -> Arg {
    match p {
        P::Speaker => Arg::Speaker,
        P::Addressee => Arg::Addressee,
        P::Both => Arg::Third(4),
    }
}

fn reading(m: mcl::Message, mut content: Content, act: Act) -> Reading {
    content.frame = Some(Frame { tense: None, aspect: None, modality: mcl::Modality::None, act: None, message: Some(Box::new(m)) });
    Reading { utt: Utterance { act, content: Some(content), cue: None }, confidence: 80, certainty: Certainty::Sure }
}

fn wh_of(w: &str) -> Option<Wh> {
    Some(match w {
        "when" => Wh::When,
        "what" => Wh::What,
        "who" => Wh::Who,
        _ => return None,
    })
}

fn old_wh(w: Wh) -> super::Wh {
    match w {
        Wh::When => super::Wh::When,
        Wh::What => super::Wh::What,
        Wh::Who => super::Wh::Who,
    }
}

#[cfg(test)]
mod tests;
