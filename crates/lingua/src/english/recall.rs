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
//! * Round 2 (docs/lingua.md#message): say, sell, buy, pay and hear; a person by name ("Have you seen Alta today?",
//!   "I sold Alta bread today."); "Who did you talk to today?"; "Do you know who I am?"; "Did anyone come in today?"
//!   and "Who came in this morning?" (a coming to the place of the talk, `cx.here`); "Have I been here before?",
//!   "Was I here before?" and "When was I last here?".

use super::lexicon as lex;
use super::token::{tokenize, TK};
use super::*;
use crate::mcl::legend;
use crate::mcl::{self, Attrs, Ent, Node, NodeId, Role as MRole, Tense};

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

impl Build {
    fn new() -> Build {
        Build { nodes: vec![Node::Nx { start: 0, len: 0 }], roles: Vec::new(), names: Vec::new() }
    }

    fn leaf(&mut self, e: Ent) -> NodeId {
        self.nodes.push(Node::En(e));
        NodeId((self.nodes.len() - 1) as u8)
    }

    fn put(&mut self, role: MRole, e: Ent) {
        let id = self.leaf(e);
        self.roles.push((role, id));
    }

    fn person(&mut self, p: P, role: MRole, other: MRole) {
        match p {
            P::Speaker => self.put(role, Ent::Speaker),
            P::Addressee => self.put(role, Ent::Addressee),
            P::Both => {
                self.put(role, Ent::Speaker);
                self.put(other, Ent::Addressee);
            }
        }
    }

    /// The name in word range `span`, put in the message's names as one entity.
    fn name(&mut self, l: &Line, span: NameSpan) -> Option<(Ent, String)> {
        let name = l.orig.get(span.0..span.1)?.join(" ");
        if !crate::mcl::good_name(&name) {
            return None;
        }
        let k = match self.names.iter().position(|n| *n == name) {
            Some(k) => k,
            None => {
                self.names.push(name.clone());
                self.names.len() - 1
            }
        };
        Some((Ent::Name(k as u8), name))
    }

    fn desc(&mut self, name: &str, count: Option<u16>, given: bool) -> Option<Ent> {
        Some(Ent::Desc { concept: legend::concept(name)?, count, qualities: Vec::new(), of: None, given })
    }

    /// A noun group of the words `idx` of the line: "my name", "the baker", "apples", or a name.
    fn group(&mut self, l: &Line, idx: &[usize]) -> Option<(Ent, Arg)> {
        let words: Vec<&str> = idx.iter().map(|i| l.w[*i].as_str()).collect();
        let (det, quantity, noun) = match words.as_slice() {
            [n] => (Det::Bare, None, *n),
            [q, n] if quantity_word(q).is_some() => (Det::Bare, quantity_word(q), *n),
            [d, n] => (det_of(d)?, None, *n),
            [d, q, n] => (det_of(d)?, Some(quantity_word(q)?), *n),
            _ => return None,
        };
        let (concept, _) = lex::lookup(noun).noun?;
        if concept.is_verb() {
            return None;
        }
        let legend_concept = super::adapt::to_legend(concept)?;
        if legend::get(legend_concept).map(|e| e.class) == Some(legend::Class::Event) {
            return None;
        }
        // "my name", "your name": the name of the one
        let of = match det {
            Det::My => Some(self.leaf(Ent::Speaker)),
            Det::Your => Some(self.leaf(Ent::Addressee)),
            _ => None,
        };
        let given = matches!(det, Det::The | Det::My | Det::Your);
        let count = quantity.map(u16::try_from).transpose().ok()?;
        let e = Ent::Desc { concept: legend_concept, count, qualities: Vec::new(), of, given };
        Some((e, Arg::Thing { concept, det, referent: None }))
    }

    fn day(&mut self, d: Day) -> Option<Time> {
        Some(match d {
            Day::Yesterday => {
                let e = self.desc("Yesterday", None, false)?;
                self.put(MRole::Time, e);
                Time::Yesterday
            }
            Day::Today => {
                let e = self.desc("Today", None, false)?;
                self.put(MRole::Time, e);
                Time::Today
            }
            Day::This(part) => {
                let e = self.desc(part, Some(1), true)?;
                self.put(MRole::Time, e);
                Time::Today
            }
        })
    }

    fn finish(self, act: mcl::Act, verb: &str) -> Option<mcl::Message> {
        self.finish_with_negation(act, verb, false)
    }

    /// As [`Build::finish`], the event with no tense said: a state of now.
    fn finish_untensed(mut self, act: mcl::Act, verb: &str) -> Option<mcl::Message> {
        let concept = legend::concept(verb)?;
        self.nodes[0] = Node::Ev { concept, roles: std::mem::take(&mut self.roles), attrs: Attrs::NONE };
        let m = mcl::Message {
            act,
            speaker: Ent::Speaker,
            addressee: Ent::Addressee,
            certainty: mcl::Certainty::Sure,
            source: mcl::Source::None,
            nodes: self.nodes,
            names: self.names,
        }
        .canonical();
        m.validate().ok().map(|_| m)
    }

    /// As [`Build::finish`], with the attributes given.
    fn finish_with(mut self, act: mcl::Act, verb: &str, attrs: Attrs) -> Option<mcl::Message> {
        let concept = legend::concept(verb)?;
        self.nodes[0] = Node::Ev { concept, roles: std::mem::take(&mut self.roles), attrs };
        let m = mcl::Message {
            act,
            speaker: Ent::Speaker,
            addressee: Ent::Addressee,
            certainty: mcl::Certainty::Sure,
            source: mcl::Source::None,
            nodes: self.nodes,
            names: self.names,
        }
        .canonical();
        m.validate().ok().map(|_| m)
    }

    fn finish_with_negation(mut self, act: mcl::Act, verb: &str, negative: bool) -> Option<mcl::Message> {
        let concept = legend::concept(verb)?;
        let attrs = Attrs { tense: Some((Tense::Past, None)), negative, ..Attrs::NONE };
        self.nodes[0] = Node::Ev { concept, roles: std::mem::take(&mut self.roles), attrs };
        let m = mcl::Message {
            act,
            speaker: Ent::Speaker,
            addressee: Ent::Addressee,
            certainty: mcl::Certainty::Sure,
            source: mcl::Source::None,
            nodes: self.nodes,
            names: self.names,
        }
        .canonical();
        m.validate().ok().map(|_| m)
    }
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

fn message_of(l: &Line, c: &Clause, act: mcl::Act, rest: Rest) -> Option<(mcl::Message, Content)> {
    if c.negative && !matches!(c.verb, V::Buy | V::Give) {
        return None;
    }
    if matches!(c.verb, V::Buy | V::Give) && rest.unmodelled {
        return None;
    }
    // "to" with nothing after it is the question of a talk only
    if rest.dangling_to && !(c.verb == V::Talk && c.asked == Some(Wh::Who)) {
        return None;
    }
    let mut b = Build::new();
    let mut content = Content::new(c.verb.concept());
    content.time = Time::None;
    let both = c.subj == P::Both;
    let asked_wh = c.asked;
    let other = |p: P| match p {
        P::Speaker => P::Addressee,
        _ => P::Speaker,
    };
    // the topic: an "about" group, an object that is a thing, or what is asked
    let mut topic: Option<(Ent, Arg)> = None;
    let group_words: Vec<usize> = if !rest.about.is_empty() { rest.about.clone() } else { rest.thing.clone() };
    if !group_words.is_empty() {
        // a capitalised single word is a name
        if group_words.len() == 1 && l.orig[group_words[0]].chars().next().is_some_and(char::is_uppercase) && group_words[0] > 0 {
            let name = l.orig[group_words[0]].clone();
            if !crate::mcl::good_name(&name) {
                return None;
            }
            b.names.push(name.clone());
            topic = Some((Ent::Name(0), Arg::Name(name)));
        } else {
            topic = Some(b.group(l, &group_words)?);
        }
    }
    match c.verb {
        V::Talk => {
            // "We talked", "Did I talk to you?", "You talked to me": the talk is between the two who speak
            if both {
                if rest.object.is_some() || rest.with.is_some() {
                    return None;
                }
                b.person(P::Both, MRole::Agent, MRole::Recipient);
                content.agent = Arg::Third(4);
            } else if rest.dangling_to && asked_wh == Some(Wh::Who) {
                // "Who did you talk to today?": the one talked to is what is asked
                if rest.with.is_some() || rest.object.is_some() || topic.is_some() || rest.dangling_about {
                    return None;
                }
                b.person(c.subj, MRole::Agent, MRole::Recipient);
                b.put(MRole::Recipient, Ent::Asked);
                content.agent = arg_of(c.subj);
                content.patient = Arg::Asked;
            } else {
                let who = match (rest.with, rest.object) {
                    (Some(p), None) | (None, Some(p)) => p,
                    (None, None) => other(c.subj),
                    _ => return None,
                };
                if who != other(c.subj) {
                    return None;
                }
                b.person(c.subj, MRole::Agent, MRole::Recipient);
                b.person(who, MRole::Recipient, MRole::Recipient);
                content.agent = arg_of(c.subj);
                content.patient = arg_of(who);
            }
            match (&topic, rest.dangling_about, asked_wh) {
                _ if rest.dangling_to && asked_wh == Some(Wh::Who) => {}
                (Some((e, a)), false, None | Some(Wh::When)) => {
                    let id = b.leaf(e.clone());
                    b.roles.push((MRole::Topic, id));
                    content.thing = a.clone();
                }
                (None, true, Some(Wh::What)) => {
                    b.put(MRole::Topic, Ent::Asked);
                    content.thing = Arg::Asked;
                }
                (None, false, None | Some(Wh::When)) => {}
                _ => return None,
            }
        }
        V::Meet | V::Quarrel => {
            if both {
                if rest.object.is_some() || rest.with.is_some() {
                    return None;
                }
                b.person(P::Both, MRole::Agent, MRole::Patient);
                content.agent = Arg::Third(4);
            } else {
                let who = match (rest.object, rest.with) {
                    (Some(p), None) | (None, Some(p)) => Some(p),
                    (None, None) if asked_wh == Some(Wh::Who) => None,
                    _ => return None,
                };
                b.person(c.subj, MRole::Agent, MRole::Agent);
                content.agent = arg_of(c.subj);
                match who {
                    Some(p) if p == other(c.subj) => {
                        b.person(p, MRole::Patient, MRole::Patient);
                        content.patient = arg_of(p);
                    }
                    None => {
                        b.put(MRole::Patient, Ent::Asked);
                        content.patient = Arg::Asked;
                    }
                    _ => return None,
                }
            }
            if topic.is_some() || rest.dangling_about {
                return None;
            }
        }
        V::See => {
            if both {
                return None;
            }
            b.person(c.subj, MRole::Agent, MRole::Agent);
            content.agent = arg_of(c.subj);
            match (rest.object, &topic, asked_wh) {
                (None, None, Some(Wh::Who | Wh::What)) if rest.name.is_none() => {
                    b.put(MRole::Theme, Ent::Asked);
                    content.thing = Arg::Asked;
                }
                (None, None, None | Some(Wh::When)) if rest.name.is_some() => {
                    let span = rest.name?;
                    let (e, name) = b.name(l, span)?;
                    b.put(MRole::Theme, e);
                    content.thing = Arg::Name(name);
                }
                (Some(p), None, None | Some(Wh::When)) if p == other(c.subj) => {
                    b.person(p, MRole::Theme, MRole::Theme);
                    content.thing = arg_of(p);
                }
                _ => return None,
            }
            if rest.dangling_about || rest.with.is_some() || rest.from.is_some() || rest.dangling_to {
                return None;
            }
        }
        V::Say => {
            // "What did you say?": what is said is the thing asked
            if both || asked_wh != Some(Wh::What) || topic.is_some() || rest.dangling_about || rest.object.is_some() || rest.with.is_some() || rest.anything {
                return None;
            }
            b.person(c.subj, MRole::Agent, MRole::Agent);
            b.put(MRole::Topic, Ent::Asked);
            content.agent = arg_of(c.subj);
            content.thing = Arg::Asked;
        }
        V::Hear => {
            // "Did you hear about the boar?"
            let Some((e, a)) = &topic else { return None };
            // only "about": "Did you hear the news?" is the older reader's, as a question of the news
            if rest.about.is_empty() || both || asked_wh.is_some() || rest.object.is_some() || rest.with.is_some() || rest.name.is_some() || rest.anything {
                return None;
            }
            b.person(c.subj, MRole::Agent, MRole::Agent);
            content.agent = arg_of(c.subj);
            let id = b.leaf(e.clone());
            b.roles.push((MRole::Topic, id));
            content.thing = a.clone();
        }
        V::Sell | V::Buy | V::Give | V::Pay => {
            if both || rest.dangling_about || rest.dangling_to || !rest.about.is_empty() {
                return None;
            }
            b.person(c.subj, MRole::Agent, MRole::Agent);
            content.agent = arg_of(c.subj);
            // the other person: "to you", "Alta", "from you"
            let sell = c.verb == V::Sell;
            let buy = c.verb == V::Buy;
            let give = c.verb == V::Give;
            let mut others: Vec<(Option<P>, Option<NameSpan>)> = Vec::new();
            if sell || c.verb == V::Pay {
                others.push((rest.object, rest.name));
                others.push((rest.with, rest.with_name));
            } else if give {
                others.push((rest.object, None));
                others.push((rest.to, rest.with_name));
                if rest.with.is_some() && rest.to.is_none() {
                    return None;
                }
                if rest.name.is_some() {
                    return None;
                }
            } else if rest.object.is_some() || rest.name.is_some() || rest.with.is_some() || rest.with_name.is_some() {
                return None;
            }
            if buy {
                others.push((rest.from, rest.from_name));
            } else if rest.from.is_some() || rest.from_name.is_some() {
                return None;
            }
            let given: Vec<(Option<P>, Option<NameSpan>)> = others.into_iter().filter(|o| o.0.is_some() || o.1.is_some()).collect();
            if given.len() > 1 || (c.verb == V::Pay && given.is_empty()) || (give && given.len() != 1) {
                return None;
            }
            let role = match c.verb {
                V::Sell => MRole::Recipient,
                V::Buy => MRole::Source,
                V::Give => MRole::Recipient,
                _ => MRole::Recipient,
            };
            match given.first() {
                Some((Some(p), None)) if *p == other(c.subj) => {
                    b.person(*p, role, role);
                    content.patient = arg_of(*p);
                }
                Some((None, Some(span))) => {
                    let (e, name) = b.name(l, *span)?;
                    b.put(role, e);
                    content.patient = Arg::Name(name);
                }
                None => {}
                _ => return None,
            }
            // what is sold, bought, given or paid
            if c.verb == V::Pay {
                if topic.is_some() || rest.anything || asked_wh.is_some_and(|w| w != Wh::When) {
                    return None;
                }
            } else if give {
                if rest.anything || asked_wh.is_some() {
                    return None;
                }
                let Some((e, a)) = &topic else { return None };
                let id = b.leaf(e.clone());
                b.roles.push((MRole::Theme, id));
                content.thing = a.clone();
            } else if buy {
                if rest.bare_any && topic.is_some() {
                    return None;
                }
                match (&topic, rest.unrestricted, asked_wh) {
                    (Some((e, a)), false, None | Some(Wh::When)) if !rest.anything => {
                        let id = b.leaf(e.clone());
                        b.roles.push((MRole::Theme, id));
                        content.thing = a.clone();
                    }
                    (None, true, None | Some(Wh::When)) => {
                        let thing = b.desc("Thing", None, false)?;
                        b.put(MRole::Theme, thing);
                    }
                    (None, false, None | Some(Wh::When))
                        if rest.bare_any && (rest.from.is_some() || rest.from_name.is_some()) =>
                    {
                        let thing = b.desc("Thing", None, false)?;
                        b.put(MRole::Theme, thing);
                    }
                    (None, false, Some(Wh::What)) if !rest.anything => {
                        b.put(MRole::Theme, Ent::Asked);
                        content.thing = Arg::Asked;
                    }
                    _ => return None,
                }
            } else {
                match (&topic, rest.anything, asked_wh) {
                    (Some((e, a)), false, None | Some(Wh::When)) => {
                        let id = b.leaf(e.clone());
                        b.roles.push((MRole::Theme, id));
                        content.thing = a.clone();
                    }
                    (None, true, None | Some(Wh::When)) => b.put(MRole::Theme, Ent::Unknown),
                    (None, false, Some(Wh::What)) => {
                        b.put(MRole::Theme, Ent::Asked);
                        content.thing = Arg::Asked;
                    }
                    _ => return None,
                }
            }
        }
        V::Ask | V::Tell => {
            if both {
                return None;
            }
            // "ask you about apples", "tell you my name", "ask you", "what I told you"
            let to = match (rest.object, rest.with) {
                (Some(p), None) | (None, Some(p)) => p,
                _ => return None,
            };
            if to != other(c.subj) || rest.dangling_about {
                return None;
            }
            b.person(c.subj, MRole::Agent, MRole::Agent);
            b.person(to, MRole::Recipient, MRole::Recipient);
            content.agent = arg_of(c.subj);
            content.patient = arg_of(to);
            match (&topic, asked_wh) {
                (Some((e, a)), None | Some(Wh::When)) => {
                    let id = b.leaf(e.clone());
                    b.roles.push((MRole::Topic, id));
                    content.thing = a.clone();
                }
                (None, Some(Wh::What)) => {
                    b.put(MRole::Topic, Ent::Asked);
                    content.thing = Arg::Asked;
                }
                _ => return None,
            }
        }
        V::Owe => {
            // "Do I owe you anything?": the speaker owes the addressee, or the other way round
            if both || asked_wh.is_some() || topic.is_some() || rest.dangling_about || rest.with.is_some() {
                return None;
            }
            let to = rest.object?;
            if to != other(c.subj) {
                return None;
            }
            b.person(c.subj, MRole::Agent, MRole::Agent);
            b.person(to, MRole::Patient, MRole::Patient);
            content.agent = arg_of(c.subj);
            content.patient = arg_of(to);
            let m = b.finish(act, c.verb.name())?;
            // not a past: "Do I owe you anything?" is about now
            return Some((without_tense(m), content));
        }
    }
    if let Some(d) = rest.day {
        content.time = b.day(d)?;
    }
    if asked_wh == Some(Wh::When) {
        b.put(MRole::Time, Ent::Asked);
        content.time = Time::None;
    }
    let m = b.finish_with_negation(act, c.verb.name(), c.negative)?;
    Some((m, content))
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

/// The line as a clause, asking or not: "Did we talk yesterday?", "What did I ask you?", "We talked yesterday.",
/// or, after "do you remember", "when we talked".
fn clause_of(l: &Line, start: usize, remembering: bool) -> Option<(Clause, mcl::Act, Act)> {
    let w: Vec<&str> = l.w.iter().map(String::as_str).collect();
    let n = w.len();
    let at = |i: usize| w.get(i).copied().unwrap_or("");
    let asking = l.mark == '?';
    // an embedded question: "when we talked", "what I asked you"
    if remembering {
        let wh = wh_of(at(start))?;
        let subj = subject(at(start + 1))?;
        let verb = past_verb(at(start + 2))?;
        let c = Clause { subj, verb, from: start + 3, to: n, asked: Some(wh), negative: false };
        return Some((c, mcl::Act::AskWh, Act::AskWh(old_wh(wh))));
    }
    if !asking {
        let subj = subject(at(start))?;
        let verb = past_verb(at(start + 1))?;
        let c = Clause { subj, verb, from: start + 2, to: n, asked: None, negative: false };
        return Some((c, mcl::Act::Assert, Act::Assert));
    }
    // a question word, then the inverted clause
    if let Some(wh) = wh_of(at(start)) {
        if at(start + 1) == "did" {
            let subj = subject(at(start + 2))?;
            let mut v = start + 3;
            while matches!(at(v), "last" | "just" | "already" | "ever" | "first") {
                v += 1;
            }
            let verb = base_verb(at(v))?;
            // "just now", "a moment ago", "a minute ago", "earlier" at the end say nothing a day could hold
            let mut to = n;
            loop {
                let cut = match w[v + 1..to] {
                    [.., "just", "now"] => 2,
                    [.., "a", "moment" | "minute", "ago"] => 3,
                    [.., "earlier"] => 1,
                    _ => break,
                };
                to -= cut;
            }
            let c = Clause { subj, verb, from: v + 1, to, asked: Some(wh), negative: false };
            return Some((c, mcl::Act::AskWh, Act::AskWh(old_wh(wh))));
        }
        return None;
    }
    match at(start) {
        aux @ ("did" | "have") => {
            let (subj, verb_at, negative) = if at(start + 1) == "not" {
                (subject(at(start + 2))?, start + 3, true)
            } else {
                let subj = subject(at(start + 1))?;
                if at(start + 2) == "not" { (subj, start + 3, true) } else { (subj, start + 2, false) }
            };
            let verb = if aux == "have" { participle_verb(at(verb_at))? } else { base_verb(at(verb_at))? };
            let c = Clause { subj, verb, from: verb_at + 1, to: n, asked: None, negative };
            Some((c, mcl::Act::AskIf, Act::AskIf))
        }
        "do" => {
            let subj = subject(at(start + 1))?;
            let verb = base_verb(at(start + 2))?;
            (verb == V::Owe).then(|| (Clause { subj, verb, from: start + 3, to: n, asked: None, negative: false }, mcl::Act::AskIf, Act::AskIf))
        }
        _ => None,
    }
}

/// "Who was at the market this morning?": who was at a place in the part of the day that is now.
fn who_was_at(l: &Line) -> Option<(mcl::Message, Content)> {
    let w: Vec<&str> = l.w.iter().map(String::as_str).collect();
    let (det, noun, part) = match w.as_slice() {
        ["who", "was", "at" | "in", det, noun, "this", part] => (*det, *noun, *part),
        _ => return None,
    };
    if l.mark != '?' || !matches!(det, "the" | "this") {
        return None;
    }
    let part = part_of_day(part)?;
    let (concept, _) = lex::lookup(noun).noun?;
    let place = super::adapt::to_legend(concept)?;
    if legend::get(place).map(|e| e.class) != Some(legend::Class::Place) {
        return None;
    }
    let mut b = Build::new();
    b.put(MRole::Theme, Ent::Asked);
    b.put(MRole::Place, Ent::Desc { concept: place, count: None, qualities: Vec::new(), of: None, given: true });
    let day = b.desc(part, Some(1), true)?;
    b.put(MRole::Time, day);
    let m = b.finish(mcl::Act::AskWh, "Be")?;
    let mut content = Content::new(Concept::Be);
    content.agent = Arg::Asked;
    content.place = Arg::Thing { concept, det: Det::The, referent: None };
    content.time = Time::Today;
    Some((m, content))
}

/// "Do you remember me?": the one who is remembered is the topic.
fn remember_person(l: &Line) -> Option<(mcl::Message, Content)> {
    let w: Vec<&str> = l.w.iter().map(String::as_str).collect();
    if l.mark != '?' || w.len() < 4 || w[..2] != ["do", "you"] || !matches!(w[2], "remember" | "recall" | "know") {
        return None;
    }
    // "Do you know who I am?" is the same question as "Do you remember me?", of the verb "know"
    let verb = if w[2] == "know" { "Know" } else { "Remember" };
    let mut b = Build::new();
    b.put(MRole::Agent, Ent::Addressee);
    let mut content = Content::new(if verb == "Know" { Concept::Know } else { Concept::Remember });
    content.agent = Arg::Addressee;
    match &w[3..] {
        ["who", "i", "am"] if verb == "Know" => {
            b.put(MRole::Topic, Ent::Speaker);
            content.thing = Arg::Speaker;
        }
        _ if verb == "Know" => return None,
        ["me"] => {
            b.put(MRole::Topic, Ent::Speaker);
            content.thing = Arg::Speaker;
        }
        [one] if l.orig[3].chars().next().is_some_and(char::is_uppercase) => {
            b.names.push(l.orig[3].clone());
            if !crate::mcl::good_name(&l.orig[3]) {
                return None;
            }
            b.put(MRole::Topic, Ent::Name(0));
            content.thing = Arg::Name(one.to_string());
        }
        _ => return None,
    }
    let concept = legend::concept(verb)?;
    b.nodes[0] = Node::Ev { concept, roles: std::mem::take(&mut b.roles), attrs: Attrs::NONE };
    let m = mcl::Message {
        act: mcl::Act::AskIf,
        speaker: Ent::Speaker,
        addressee: Ent::Addressee,
        certainty: mcl::Certainty::Sure,
        source: mcl::Source::None,
        nodes: b.nodes,
        names: b.names,
    }
    .canonical();
    m.validate().ok().map(|_| (m, content))
}

/// Whether the line adds nothing to a day beyond the words these lines take as no meaning.
fn only_day(r: &Rest) -> bool {
    r.object.is_none()
        && r.with.is_none()
        && r.with_name.is_none()
        && r.from.is_none()
        && r.from_name.is_none()
        && r.name.is_none()
        && r.about.is_empty()
        && r.thing.is_empty()
        && !r.anything
        && !r.dangling_about
        && !r.dangling_to
}

fn is_anyone(w: &str) -> bool {
    matches!(w, "anyone" | "someone" | "anybody" | "somebody")
}

/// "Did anyone come in today?" and "Who came in this morning?": a coming to the place of the talk (`here`), by one
/// whom the speaker does not name: a person described as no more than a person (`D Person`), or the one asked.
fn come_in(l: &Line, here: Option<u32>) -> Option<(mcl::Message, Content)> {
    if l.mark != '?' {
        return None;
    }
    let w: Vec<&str> = l.w.iter().map(String::as_str).collect();
    let (act, asked, from) = match w.as_slice() {
        ["did", who, "come", "in" | "here", ..] if is_anyone(who) => (mcl::Act::AskIf, false, 4),
        ["who", "came", "in" | "here", ..] => (mcl::Act::AskWh, true, 3),
        _ => return None,
    };
    let rest = rest_of(l, from, w.len(), false, false)?;
    if !only_day(&rest) {
        return None;
    }
    let mut b = Build::new();
    let mut content = Content::new(Concept::Come);
    if asked {
        b.put(MRole::Agent, Ent::Asked);
        content.agent = Arg::Asked;
    } else {
        let person = b.desc("Person", None, false)?;
        b.put(MRole::Agent, person);
        content.agent = Arg::Unknown;
    }
    b.put(MRole::Goal, here.map_or(Ent::Unknown, Ent::Place));
    if let Some(d) = rest.day {
        content.time = b.day(d)?;
    }
    let m = b.finish(act, "Come")?;
    Some((m, content))
}

/// "Have I been here before?", "Was I here before?", "When was I last here?": the speaker (or the addressee) was at the
/// place of the talk. Read only where the context says the place (`here`).
fn been_here(l: &Line, here: Option<u32>) -> Option<(mcl::Message, Content)> {
    let id = here?;
    if l.mark != '?' {
        return None;
    }
    let w: Vec<&str> = l.w.iter().map(String::as_str).collect();
    let who = |s: &str, be: &str| match (s, be) {
        ("i", "was" | "been") => Some(P::Speaker),
        ("you", "were" | "been") => Some(P::Addressee),
        _ => None,
    };
    let (p, when, from) = match w.as_slice() {
        ["have", s, "been", "here", ..] => (who(s, "been")?, false, 4),
        ["was" | "were", s, "here", ..] => (who(s, w[0])?, false, 3),
        ["when", be @ ("was" | "were"), s, "here"] | ["when", be @ ("was" | "were"), s, "last", "here"] => (who(s, be)?, true, w.len()),
        _ => return None,
    };
    let rest = rest_of(l, from, w.len(), false, false)?;
    if !only_day(&rest) || (when && rest.day.is_some()) {
        return None;
    }
    let mut b = Build::new();
    let mut content = Content::new(Concept::Be);
    b.person(p, MRole::Theme, MRole::Theme);
    content.agent = arg_of(p);
    b.put(MRole::Place, Ent::Place(id));
    if let Some(d) = rest.day {
        content.time = b.day(d)?;
    }
    if when {
        b.put(MRole::Time, Ent::Asked);
    }
    let m = b.finish(if when { mcl::Act::AskWh } else { mcl::Act::AskIf }, "Be")?;
    Some((m, content))
}

/// The lines about dragons and the sea (docs/lingua.md#contracts-of-reading), read whole by their words: "Have you heard of dragons?",
/// "Have you ever seen a dragon?", "I have never seen a dragon." (a kind, as the reader says it of the beasts of the
/// legends only) and "The sea is east of here." / "The sea lies to the east." (the sea is in a direction).
fn kind_line(l: &Line) -> Option<(mcl::Message, Content, Act)> {
    let noun = |word: &str| lex::lookup(word).noun;
    let dragons = |word: &str| noun(word) == Some((Concept::Dragon, true));
    let dragon = |word: &str| noun(word) == Some((Concept::Dragon, false));
    // "ever" says nothing more here
    let w: Vec<&str> = l.w.iter().map(String::as_str).filter(|x| *x != "ever").collect();
    let kind = legend::concept("Dragon")?;
    // (the act, the verb, the role of the kind, who is the agent, whether the line denies, whether the kind is one of them)
    let (act, old, verb, role, agent, negative, one) = match (l.mark, w.as_slice()) {
        ('?', ["have", "you", "heard", "of", n] | ["did", "you", "hear", "of", n]) if dragons(*n) => {
            (mcl::Act::AskIf, Act::AskIf, "Hear", MRole::Topic, P::Addressee, false, false)
        }
        ('?', ["have", "you", "seen", "a" | "an", n] | ["did", "you", "see", "a" | "an", n]) if dragon(*n) => {
            (mcl::Act::AskIf, Act::AskIf, "See", MRole::Theme, P::Addressee, false, true)
        }
        ('.', ["i", "have", "never" | "not", "seen", "a" | "an", n] | ["i", "never", "saw", "a" | "an", n] | ["i", "did", "not", "see", "a" | "an", n])
            if dragon(*n) =>
        {
            (mcl::Act::Assert, Act::Assert, "See", MRole::Theme, P::Speaker, true, true)
        }
        ('.', ["the", "sea", "is" | "lies", rest @ ..]) => return sea_line(rest),
        _ => return None,
    };
    let mut b = Build::new();
    b.person(agent, MRole::Agent, MRole::Agent);
    b.put(role, Ent::Kind(kind));
    let mut content = Content::new(if verb == "Hear" { Concept::Hear } else { Concept::See });
    content.agent = arg_of(agent);
    content.neg = negative;
    content.thing = Arg::Thing { concept: Concept::Dragon, det: if one { Det::A } else { Det::Bare }, referent: None };
    let m = b.finish_with_negation(act, verb, negative)?;
    Some((m, content, old))
}

/// "What do people say about me?" and "What have you heard about me?": what is said or heard of the speaker (docs/lingua.md#contracts-of-reading).
fn people_line(l: &Line) -> Option<(mcl::Message, Content, Act)> {
    if l.mark != '?' {
        return None;
    }
    let w: Vec<&str> = l.w.iter().map(String::as_str).collect();
    let says = match w.as_slice() {
        ["what", "do", "people", "say", "about", "me"] => true,
        ["what", "have", "you", "heard", "about", "me"] => false,
        _ => return None,
    };
    let mut b = Build::new();
    let mut content;
    if says {
        let people = b.desc("Person", None, false)?;
        b.put(MRole::Agent, people);
        content = Content::new(Concept::Say);
    } else {
        b.put(MRole::Agent, Ent::Addressee);
        content = Content::new(Concept::Hear);
        content.agent = Arg::Addressee;
    }
    b.put(MRole::Topic, Ent::Speaker);
    content.thing = Arg::Speaker;
    let tense = if says { Tense::Now } else { Tense::Past };
    let m = b.finish_with(mcl::Act::AskWh, if says { "Say" } else { "Hear" }, Attrs { tense: Some((tense, None)), ..Attrs::NONE })?;
    Some((m, content, Act::AskWh(super::Wh::What)))
}

/// "Why?", "Why not?", "Why did you refuse?", "Why did you say that?" and "Why won't you tell me?" (read as a refusal of the speaker; docs/lingua.md#contracts-of-reading): the
/// reason of the listener's last decision toward the speaker, as `AskWh` of the cause of a `Refuse`, a `Say` or a `Tell` with
/// the listener as the agent. The reading, and whether the line is a bare "Why?" (the caller keeps the reading such a line
/// already has and only adds the message to it).
pub(super) fn why_reading(text: &str) -> Option<(Reading, bool)> {
    let l = line_of(text)?;
    if l.mark != '?' {
        return None;
    }
    let w: Vec<&str> = l.w.iter().map(String::as_str).collect();
    // (the verb, whether it is a bare question, whether the deed is refused for the future)
    let (verb, bare, wont) = match w.as_slice() {
        ["why"] | ["why", "not"] => ("Refuse", true, false),
        ["why", "did", "you", "refuse"] => ("Refuse", false, false),
        ["why", "did", "you", "say", "that"] => ("Say", false, false),
        ["why", "will", "not", "you", "tell", "me"] | ["why", "will", "you", "not", "tell", "me"] => ("Refuse", false, true),
        _ => return None,
    };
    let mut b = Build::new();
    b.put(MRole::Agent, Ent::Addressee);
    if wont {
        b.put(MRole::Recipient, Ent::Speaker);
    }
    b.put(MRole::Cause, Ent::Asked);
    let attrs = if wont {
        Attrs { tense: Some((Tense::Future, None)), negative: true, ..Attrs::NONE }
    } else {
        Attrs { tense: Some((Tense::Past, None)), ..Attrs::NONE }
    };
    let m = b.finish_with(mcl::Act::AskWh, verb, attrs)?;
    let mut content = Content::new(match verb {
        "Say" => Concept::Say,
        _ => Concept::Refuse,
    });
    content.agent = Arg::Addressee;
    if wont {
        content.patient = Arg::Speaker;
    }
    content.neg = wont;
    Some((reading(m, content, Act::AskWh(super::Wh::Why)), bare))
}

/// What follows "The sea is" or "The sea lies": a direction of the map, "east of here" or "to the east".
fn sea_line(rest: &[&str]) -> Option<(mcl::Message, Content, Act)> {
    let direction = match rest {
        [d] | [d, "of", "here"] | ["to", "the", d] | ["to", "the", d, "of", "here"] => *d,
        _ => return None,
    };
    let (concept, false) = lex::lookup(direction).noun? else { return None };
    if !matches!(concept, Concept::North | Concept::East | Concept::South | Concept::West) {
        return None;
    }
    let mut b = Build::new();
    let sea = b.desc("Sea", None, true)?;
    b.put(MRole::Theme, sea);
    let place = b.desc(legend::name_of(super::adapt::to_legend(concept)?), None, false)?;
    b.put(MRole::Place, place);
    let m = b.finish_untensed(mcl::Act::Assert, "Be")?;
    let mut content = Content::new(Concept::Be);
    content.agent = Arg::Thing { concept: Concept::Sea, det: Det::The, referent: None };
    content.place = Arg::Thing { concept, det: Det::Bare, referent: None };
    Some((m, content, Act::Assert))
}

/// As [`read_in`], with no place of the talk known.
#[cfg(test)]
pub fn read(text: &str) -> Option<Reading> {
    read_in(text, None)
}

/// The reading of a line of the shapes of this file, when it is one of them, in a talk held at the place `here`
/// (`LanguageContext::here`).
pub fn read_in(text: &str, here: Option<u32>) -> Option<Reading> {
    let l = line_of(text)?;
    if let Some((m, c)) = who_was_at(&l) {
        return Some(reading(m, c, Act::AskWh(super::Wh::Who)));
    }
    if let Some((m, c)) = remember_person(&l) {
        return Some(reading(m, c, Act::AskIf));
    }
    if let Some((m, c)) = come_in(&l, here) {
        let act = if m.act == mcl::Act::AskWh { Act::AskWh(super::Wh::Who) } else { Act::AskIf };
        return Some(reading(m, c, act));
    }
    if let Some((m, c)) = been_here(&l, here) {
        let act = if m.act == mcl::Act::AskWh { Act::AskWh(super::Wh::When) } else { Act::AskIf };
        return Some(reading(m, c, act));
    }
    if let Some((m, c, act)) = people_line(&l) {
        return Some(reading(m, c, act));
    }
    if let Some((m, c, act)) = kind_line(&l) {
        return Some(reading(m, c, act));
    }
    let remembering = l.w.len() > 3 && l.w[..3] == ["do", "you", "remember"] && l.mark == '?';
    let (clause, act, old) = clause_of(&l, if remembering { 3 } else { 0 }, remembering)?;
    if clause.verb == V::Ask && clause.subj == P::Speaker && l.mark == '?' && !personal_time(&l) {
        return None;
    }
    let rest = rest_of(&l, clause.from, clause.to, clause.verb.names_persons(), false)?;
    let (m, c) = message_of(&l, &clause, act, rest)?;
    Some(reading(m, c, old))
}

/// The generic reader skips these modifiers. In a check of a specific past
/// question we cannot broaden or change the search interval silently.
fn personal_time(l: &Line) -> bool {
    !l.w.iter().any(|w| is_filler(w) && !matches!(w.as_str(), "ever" | "already"))
}

/// A past question about an Ask event with the current listener left implicit.
pub(super) fn implicit_recall(text: &str) -> Option<Analysis> {
    // The word tokenizer alone cannot distinguish a quote from a question.
    let body = text.trim().strip_suffix('?')?;
    if !body.chars().all(|c| c.is_alphanumeric() || c.is_whitespace() || matches!(c, '\'' | '’' | '-')) {
        return None;
    }
    let l = line_of(text)?;
    if !personal_time(&l) {
        return None;
    }
    let (clause, act, old) = clause_of(&l, 0, false)?;
    if l.mark != '?' || clause.verb != V::Ask || clause.subj != P::Speaker
        || !matches!(clause.asked, None | Some(Wh::What | Wh::When))
    {
        return None;
    }
    let mut rest = rest_of(&l, clause.from, clause.to, false, clause.asked == Some(Wh::What))?;
    if rest.object.is_some() || rest.with.is_some() || rest.from.is_some() || rest.dangling_to
        || !rest.thing.is_empty() || rest.anything
        || (rest.dangling_about && clause.asked != Some(Wh::What))
    {
        return None;
    }
    rest.object = Some(P::Addressee);
    rest.dangling_about = false;
    let (message, content) = message_of(&l, &clause, act, rest)?;
    message.validate().ok()?;
    Some(Analysis::from_reading(reading(message, content, old)))
}

/// The analysis of a line of the shapes of this file, when it is one of them, in a talk held at the place `here`.
pub fn analysis_in(text: &str, here: Option<u32>) -> Option<Analysis> {
    read_in(text, here).map(Analysis::from_reading)
}

/// A past Buy with an unspecified good needs the recall reader's complete participant and time rules.
pub(super) fn open_buy_needs_recall(text: &str) -> bool {
    let Some(line) = line_of(text) else { return false };
    line.mark == '?' && line.w.first().is_some_and(|word| word == "did")
        && line.w.windows(2).any(|pair| pair[0] == "buy" && matches!(pair[1].as_str(), "anything" | "something" | "any"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::english::adapt::reading_to_mcl;

    fn cx() -> LanguageContext {
        LanguageContext::everything()
    }

    /// The first reading of a line as the dialogue lab prints it (`read-mcl`), on one line.
    fn spelled(line: &str) -> String {
        let a = Engine.analyze(line, &cx());
        let r = a.readings.first().unwrap_or_else(|| panic!("{line}: no reading"));
        reading_to_mcl(r).0.spell().replace('\n', " ")
    }

    fn spelled_with(line: &str, speaker: Option<&str>, addressee: Option<&str>) -> (Analysis, String) {
        let mut c = cx();
        c.speaker_name = speaker.map(str::to_string);
        c.addressee_name = addressee.map(str::to_string);
        let a = Engine.analyze(line, &c);
        let s = a.readings.first().map(|r| reading_to_mcl(r).0.spell().replace('\n', " ")).unwrap_or_default();
        (a, s)
    }

    #[test]
    fn implicit_recall_matches_the_explicit_question_with_original_spans() {
        let context = cx();
        for (text, explicit) in [
            ("Did i ask about bread?", "Did I ask you about bread?"),
            ("Did I ask about wood yesterday?", "Did I ask you about wood yesterday?"),
            ("Did I ask this morning about bread?", "Did I ask you this morning about bread?"),
            ("Have I asked about bread?", "Have I asked you about bread?"),
            ("What did I ask about?", "What did I ask you?"),
            ("What did I ask?", "What did I ask you?"),
            ("What did I ask about yesterday?", "What did I ask you yesterday?"),
            ("When did I ask about wood?", "When did I ask you about wood?"),
            ("  What did I ask yesterday?  ", "What did I ask you yesterday?"),
        ] {
            let got = super::super::read::implicit_recall(text, &context).unwrap_or_else(|| panic!("{text}"));
            let want = Engine.analyze(explicit, &context);
            assert_eq!(got.readings, want.readings, "{text}");
            assert_eq!(got.sentences, want.sentences, "{text}");
            assert_eq!(got.seq.messages.len(), 1, "{text}");
            let (start, end) = got.seq.messages[0].span;
            assert_eq!(&text[start..end], text.trim(), "{text}");
            let (message, lost) = reading_to_mcl(&got.readings[0]);
            assert!(lost.0.is_empty() && message.validate().is_ok(), "{text}");
            assert!(message.spell().contains("t:past"), "{text}");
        }
    }

    #[test]
    fn implicit_recall_leaves_other_constructions_to_the_regular_reader() {
        for text in ["Did I ask about bread before yesterday?", "Did I ask about bread earlier?",
            "What did I last ask?", "\"Did I ask about bread?\"", "Did I ask about wood again?"] {
            assert!(super::super::read::implicit_recall(text, &cx()).is_none(), "{text}");
        }
        let context = cx();
        for text in [
            "Did I ask you about bread?",
            "Did I ask him about bread?",
            "Did I ask Alta about bread?",
            "Did I ask the clerk about bread?",
            "Did I ask the clerk?",
            "Did I ask bread?",
            "Did I ask to you about bread?",
            "Did I ask from you about bread?",
            "Who did I ask about bread?",
            "My friend asked about bread.",
            "Did you ask about bread?",
            "Do I ask about bread?",
            "Ask about bread!",
            "Did I ask about bread and wood?",
            "Did I ask about bread? Did I ask about wood?",
            "Did I ask about?",
        ] {
            assert!(super::super::read::implicit_recall(text, &context).is_none(), "{text}");
        }
        let implicit = "Did I ask about bread?";
        let regular = Engine.analyze(implicit, &context);
        let candidate = super::super::read::implicit_recall(implicit, &context).unwrap();
        assert_ne!(regular.readings, candidate.readings);
    }

    /// One table: each line of the packet, with the message it must give.
    #[test]
    fn the_lines_about_a_talk_and_memory_are_read_with_their_meaning() {
        const HEAD: &str = "mcl1 ";
        let rows: &[(&str, &str)] = &[
            ("Have we met before?", "AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Meet agent:n1 patient:n2 t:past | n1 En speaker | n2 En addressee"),
            ("Have you seen me before?", "AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev See agent:n1 theme:n2 t:past | n1 En addressee | n2 En speaker"),
            ("When did we last talk?", "AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Talk agent:n1 recipient:n2 time:n3 t:past | n1 En speaker | n2 En addressee | n3 En asked"),
            ("Did we talk yesterday?", "AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Talk agent:n1 recipient:n2 time:n3 t:past | n1 En speaker | n2 En addressee | n3 En D Yesterday"),
            ("We talked yesterday.", "Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Talk agent:n1 recipient:n2 time:n3 t:past | n1 En speaker | n2 En addressee | n3 En D Yesterday"),
            ("We talked about bread.", "Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Talk agent:n1 recipient:n2 topic:n3 t:past | n1 En speaker | n2 En addressee | n3 En D Bread"),
            ("Do you remember when we talked?", "AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Talk agent:n1 recipient:n2 time:n3 t:past | n1 En speaker | n2 En addressee | n3 En asked"),
            ("Do you remember when we spoke?", "AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Talk agent:n1 recipient:n2 time:n3 t:past | n1 En speaker | n2 En addressee | n3 En asked"),
            ("Do you remember me?", "AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Remember agent:n1 topic:n2 | n1 En addressee | n2 En speaker"),
            ("Do you remember what I asked you?", "AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Ask agent:n1 recipient:n2 topic:n3 t:past | n1 En speaker | n2 En addressee | n3 En asked"),
            ("What did I ask you yesterday?", "AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Ask agent:n1 recipient:n2 time:n3 topic:n4 t:past | n1 En speaker | n2 En addressee | n3 En D Yesterday | n4 En asked"),
            ("Did I ask you about apples?", "AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Ask agent:n1 recipient:n2 topic:n3 t:past | n1 En speaker | n2 En addressee | n3 En D Apple"),
            ("Did I ask you today about apples?", "AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Ask agent:n1 recipient:n2 time:n3 topic:n4 t:past | n1 En speaker | n2 En addressee | n3 En D Today | n4 En D Apple"),
            ("What did I tell you?", "AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Tell agent:n1 recipient:n2 topic:n3 t:past | n1 En speaker | n2 En addressee | n3 En asked"),
            ("What did you tell me yesterday?", "AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Tell agent:n1 recipient:n2 time:n3 topic:n4 t:past | n1 En addressee | n2 En speaker | n3 En D Yesterday | n4 En asked"),
            ("Did I tell you my name?", "AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Tell agent:n1 recipient:n2 topic:n3 t:past | n1 En speaker | n2 En addressee | n3 En D Name of:n4 given | n4 En speaker"),
            ("Who did you see today?", "AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev See agent:n1 theme:n2 time:n3 t:past | n1 En addressee | n2 En asked | n3 En D Today"),
            ("Do I owe you anything?", "AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Owe agent:n1 patient:n2 | n1 En speaker | n2 En addressee"),
            ("Who was at the market this morning?", "AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Be theme:n1 place:n2 time:n3 t:past | n1 En asked | n2 En D Market given | n3 En D Morning x1 given"),
            ("Do you remember when you sold me bread?", "AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Sell agent:n1 theme:n2 recipient:n3 time:n4 t:past | n1 En addressee | n2 En D Bread | n3 En speaker | n4 En asked"),
        ];
        let mut wrong = Vec::new();
        for (line, want) in rows {
            let got = spelled(line);
            if got != format!("{HEAD}{want}") {
                wrong.push(format!("{line}\n   got  {got}\n   want {HEAD}{want}"));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    #[test]
    fn past_trade_questions_keep_their_item_participant_and_time() {
        const HEAD: &str = "mcl1 ";
        let rows: &[(&str, &str)] = &[
            ("Did I buy anything from you?", "AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Buy agent:n1 theme:n2 source:n3 t:past | n1 En speaker | n2 En D Thing | n3 En addressee"),
            ("Did I buy anything from Alta?", "AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Buy agent:n1 theme:n2 source:n3 t:past | n1 En speaker | n2 En D Thing | n3 En name:0 | names Alta"),
            ("Did I buy anything from you yesterday?", "AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Buy agent:n1 theme:n2 source:n3 time:n4 t:past | n1 En speaker | n2 En D Thing | n3 En addressee | n4 En D Yesterday"),
            ("Did I buy anything today?", "AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Buy agent:n1 theme:n2 time:n3 t:past | n1 En speaker | n2 En D Thing | n3 En D Today"),
            ("Did I buy any wood from you yesterday?", "AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Buy agent:n1 theme:n2 source:n3 time:n4 t:past | n1 En speaker | n2 En D Wood | n3 En addressee | n4 En D Yesterday"),
            ("Did I buy two loaves from you yesterday?", "AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Buy agent:n1 theme:n2 source:n3 time:n4 t:past | n1 En speaker | n2 En D Bread x2 | n3 En addressee | n4 En D Yesterday"),
            ("Didn't I buy anything yesterday?", "AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Buy agent:n1 theme:n2 time:n3 t:past neg | n1 En speaker | n2 En D Thing | n3 En D Yesterday"),
            ("Did I not buy two loaves from you today?", "AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Buy agent:n1 theme:n2 source:n3 time:n4 t:past neg | n1 En speaker | n2 En D Bread x2 | n3 En addressee | n4 En D Today"),
            ("Did you buy any from me today?", "AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Buy agent:n1 theme:n2 source:n3 time:n4 t:past | n1 En addressee | n2 En D Thing | n3 En speaker | n4 En D Today"),
            ("Have I given you any wood yet?", "AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Give agent:n1 theme:n2 recipient:n3 t:past | n1 En speaker | n2 En D Wood | n3 En addressee"),
            ("Have I given any wood to you yet?", "AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Give agent:n1 theme:n2 recipient:n3 t:past | n1 En speaker | n2 En D Wood | n3 En addressee"),
            ("Haven't I given you any wood yet?", "AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Give agent:n1 theme:n2 recipient:n3 t:past neg | n1 En speaker | n2 En D Wood | n3 En addressee"),
            ("Have I not given you any wood yet?", "AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Give agent:n1 theme:n2 recipient:n3 t:past neg | n1 En speaker | n2 En D Wood | n3 En addressee"),
        ];
        for (line, want) in rows {
            let expected = format!("{HEAD}{want}");
            let direct = read(line).unwrap_or_else(|| panic!("{line}: no recall reading"));
            let (message, lost) = reading_to_mcl(&direct);
            assert!(lost.0.is_empty(), "{line}: {lost:?}");
            assert!(message.validate().is_ok(), "{line}: {}", message.spell());
            assert_eq!(message.spell().replace('\n', " "), expected, "{line}");
            assert_eq!(spelled(line), expected, "{line} through Engine::analyze");
        }
    }

    #[test]
    fn negative_trade_assertions_are_not_questions() {
        for line in ["I didn't buy anything yesterday.", "I haven't given you any wood yet."] {
            assert!(read(line).is_none(), "{line}");
            let analysis = Engine.analyze(line, &cx());
            assert!(analysis.readings.iter().all(|reading| reading.utt.act != Act::AskIf), "{line}");
        }
    }

    #[test]
    fn trade_recall_does_not_broaden_unmodelled_or_unspecified_forms() {
        let buy = legend::concept("Buy").unwrap();
        let thing = legend::concept("Thing").unwrap();
        for line in [
            "Did I buy?",
            "Did I buy something from you?",
            "Did I buy anything from him?",
            "Did I buy anything from you before yesterday?",
            "Did I buy anything earlier today?",
            "Have I given you anything yet?",
            "Did you buy any today?",
            "Did you buy any from him today?",
            "Didn't I buy anything from him yesterday?",
            "Didn't he buy anything from me yesterday?",
            "Have I given wood with you?",
            "Have I given you any wood before yesterday?",
        ] {
            assert!(read(line).is_none(), "{line}");
            let analysis = Engine.analyze(line, &cx());
            for reading in &analysis.readings {
                let (message, _) = reading_to_mcl(reading);
                assert!(
                    !message.nodes.iter().any(|node| match node {
                        Node::Ev { concept, roles, .. } if *concept == buy => roles.iter().any(|(role, id)| {
                            *role == MRole::Theme
                                && matches!(message.nodes.get(id.0 as usize), Some(Node::En(Ent::Desc { concept, count: None, qualities, of: None, given: false })) if *concept == thing && qualities.is_empty())
                        }),
                        _ => false,
                    }),
                    "unsupported form fell through as an unrestricted Buy: {line}: {}",
                    message.spell()
                );
            }
        }
    }

    #[test]
    fn a_talk_has_no_empty_topic_and_the_lines_lose_nothing() {
        for line in ["Did we talk yesterday?", "We talked yesterday.", "When did we last talk?", "Have we met before?", "Do I owe you anything?"] {
            let a = Engine.analyze(line, &cx());
            let (m, lost) = reading_to_mcl(&a.readings[0]);
            assert!(lost.0.is_empty(), "{line}: {lost:?}");
            assert!(!m.spell().contains("Nx"), "{line}: {}", m.spell());
            assert!(m.validate().is_ok(), "{line}");
            assert!(a.unknown.is_empty() && a.unsupported.is_none(), "{line}");
        }
    }

    #[test]
    fn we_is_read_so_only_for_a_talk_and_a_meeting() {
        // elsewhere "we" stays as it was (no speaker and addressee as one doer)
        for line in ["We saw you.", "We asked you about bread.", "We told you my name."] {
            assert!(read(line).is_none(), "{line}");
        }
        assert!(read("We met yesterday.").is_some());
        assert!(read("Did we meet today?").is_some());
        assert!(read("We quarrelled yesterday.").is_some());
    }

    #[test]
    fn a_line_with_a_word_more_is_not_taken_whole() {
        for line in ["Did we talk yesterday at the inn?", "Did I ask you about apples and pears?", "Do you remember me well?", "What did I ask you here?"] {
            assert!(read(line).is_none(), "{line}");
        }
    }

    #[test]
    fn the_four_requests_to_repeat_read_as_before() {
        let before = [
            // (round 2, docs/lingua.md#message: "What did you say?" is the question of the event, the Say of the addressee)
            ("What did you say?", "AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Say agent:n1 topic:n2 t:past | n1 En addressee | n2 En asked"),
            ("Could you repeat that?", "Request sp:speaker ad:addressee c:Sure s:None | n0 Ev Say agent:n1 topic:n2 | n1 En addressee | n2 Nx 0+0"),
            ("Pardon?", "Clarify sp:speaker ad:addressee c:Sure s:None | n0 En unknown"),
            ("Repeat that.", "Clarify sp:speaker ad:addressee c:Sure s:None | n0 En unknown"),
        ];
        for (line, want) in before {
            assert_eq!(spelled(line), format!("mcl1 {want}"), "{line}");
        }
    }

    #[test]
    fn the_new_topics_are_valid_in_the_legend() {
        // an entity as the topic of Remember, Ask, Tell and Talk (decision 59); the others still need a proposition
        let ok = "mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Remember agent:n1 topic:n2 | n1 En addressee | n2 En speaker";
        assert!(crate::mcl::Message::parse(ok).unwrap().validate().is_ok());
        let bad = "mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Buy agent:n1 topic:n2 | n1 En addressee | n2 En speaker";
        assert!(crate::mcl::Message::parse(bad).map(|m| m.validate().is_err()).unwrap_or(true));
    }

    // ---- the three small faults (packet L1)

    #[test]
    fn a_capital_that_began_a_sentence_is_lowered_after_a_lead_in() {
        use crate::english::lead::{asked_before, Asked};
        for (said, want) in [
            ("My name is Wina.", "As I said, my name is Wina."),
            ("Your bread is ready.", "As I said, your bread is ready."),
            ("Our inn is full.", "As I said, our inn is full."),
            ("His name is Bran.", "As I said, his name is Bran."),
            ("Her shop is shut.", "As I said, her shop is shut."),
            ("Their road is long.", "As I said, their road is long."),
            ("Many people live here.", "As I said, many people live here."),
            ("Good bread costs 2 coins.", "As I said, good bread costs 2 coins."),
            ("Hello, friend.", "As I said, hello, friend."),
            ("Hi there.", "As I said, hi there."),
            // never "I", never a name
            ("I have no bread.", "As I said, I have no bread."),
            ("Wina has bread.", "As I said, Wina has bread."),
        ] {
            assert_eq!(asked_before(Asked::AsSaid, said, 0), want);
        }
    }

    #[test]
    fn a_name_typed_in_lower_case_is_the_name() {
        let (a, s) = spelled_with("hello wina", None, Some("Wina"));
        let (b, t) = spelled_with("Hello Wina", None, Some("Wina"));
        assert_eq!((&a.readings, &a.unknown, &a.unsupported), (&b.readings, &b.unknown, &b.unsupported));
        assert!(a.unknown.is_empty() && s.starts_with("mcl1 Greet"), "{s}");
        assert_eq!(s, t);
        // the two parts of a greeting with a question
        let (a, _) = spelled_with("hi wina, how are you?", None, Some("Wina"));
        let (b, _) = spelled_with("Hi Wina, how are you?", None, Some("Wina"));
        assert!(a.unknown.is_empty());
        assert_eq!((&a.readings, &a.unknown, &a.unsupported), (&b.readings, &b.unknown, &b.unsupported));
        let parts = |x: &Analysis| x.seq.messages.iter().map(|m| m.reading.as_ref().map(|r| reading_to_mcl(r).0.spell())).collect::<Vec<_>>();
        assert_eq!(parts(&a), parts(&b));
        assert_eq!(a.seq.messages.len(), 2);
        assert!(a.seq.messages.iter().all(|m| m.clear()));
        // the speaker's name too, and a word of the lexicon is not made a name
        let (a, _) = spelled_with("my name is ilka", Some("Ilka"), None);
        assert!(a.unknown.is_empty());
        let (a, _) = spelled_with("is the baker here?", None, Some("Baker"));
        assert!(a.unknown.is_empty());
    }

    #[test]
    fn i_would_like_is_a_want_never_a_liking() {
        let want = spelled("I want two loaves.");
        assert!(want.contains("Ev Want"), "{want}");
        assert_eq!(spelled("I'd like two loaves please."), want);
        assert_eq!(spelled("I would like two loaves."), want);
        let one = spelled("I want a loaf.");
        assert_eq!(spelled("I would like a loaf."), one);
        for line in ["I'd like two loaves please.", "I would like a loaf."] {
            assert!(!spelled(line).contains("Like"), "{line}");
        }
        // a liking stays a liking
        assert!(spelled("I like bread.").contains("Ev Like"));
    }

    #[test]
    fn full_names_are_one_transfer_participant_and_keep_roles_and_time() {
        const HEAD: &str = "mcl1 ";
        let rows: &[(&str, &str, &str)] = &[
            (
                "Did I buy any from Bedre Harlley?",
                "Bedre Harlley",
                "AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Buy agent:n1 theme:n2 source:n3 t:past | n1 En speaker | n2 En D Thing | n3 En name:0 | names Bedre Harlley",
            ),
            (
                "Did I buy bread from Bedre Brantham yesterday?",
                "Bedre Brantham",
                "AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Buy agent:n1 theme:n2 source:n3 time:n4 t:past | n1 En speaker | n2 En D Bread | n3 En name:0 | n4 En D Yesterday | names Bedre Brantham",
            ),
            (
                "Did I sell bread to Bedre Brantham yesterday?",
                "Bedre Brantham",
                "AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Sell agent:n1 theme:n2 recipient:n3 time:n4 t:past | n1 En speaker | n2 En D Bread | n3 En name:0 | n4 En D Yesterday | names Bedre Brantham",
            ),
            (
                "Did I give bread to Bedre Brantham yesterday?",
                "Bedre Brantham",
                "AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Give agent:n1 theme:n2 recipient:n3 time:n4 t:past | n1 En speaker | n2 En D Bread | n3 En name:0 | n4 En D Yesterday | names Bedre Brantham",
            ),
        ];
        for (line, name, want) in rows {
            let reading = read(line).unwrap_or_else(|| panic!("{line}: no recall reading"));
            let (message, lost) = reading_to_mcl(&reading);
            assert!(lost.0.is_empty(), "{line}: {lost:?}");
            assert!(message.validate().is_ok(), "{line}: {}", message.spell());
            assert_eq!(message.spell().replace('\n', " "), format!("{HEAD}{want}"), "{line}");
            assert!(message.spell().contains(&format!("names {name}")), "{line}: {}", message.spell());
        }
    }

    #[test]
    fn named_transfers_still_require_a_complete_and_valid_source() {
        for line in [
            "Did I buy any yesterday?",
            "Did I buy bread from Bedre Harlley Gaulm Sherv yesterday?",
            "Did I buy bread from Bedre Brantham yesterday at noon?",
            "Did I sell bread to Bedre Brantham maybe yesterday?",
        ] {
            assert!(read(line).is_none(), "{line}");
        }
    }
}
