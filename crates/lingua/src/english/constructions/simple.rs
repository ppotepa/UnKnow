//! The mapping of one proposition to a clause plan (packet 4L7). See the module notes of
//! [`super`] for the rules; the shapes of the acts are the table [`super::shapes`].

use super::register::{fill, formula, sentence_text, template};
use super::{joined, shapes, Gap, Kind, Piece, Shape, Who};
use crate::english::compose::Style;
use crate::english::entry::ENTRIES;
use crate::english::frames::{valency, Comp};
use crate::english::irregular::UNCOUNTABLE;
use crate::english::morph::Cat;
use crate::english::noungroup::choose_pronoun;
use crate::english::order::clause_words;
use crate::english::plan::{
    AdjunctKind, Arg, Case, Clause, ClauseType, Det, Function, Modal, NounGroup, NounHead, Number, Person, Prep,
    Pronoun, Tense, VerbGroup,
};
use crate::english::Register;
use crate::mcl::legend;
use crate::mcl::{Act, Aspect, Certainty, Concept, Ent, Message, Modality, Node, NodeId, Op, Role, Source, Tense as MTense};

/// The adjectives of needs and feelings, which the lexicon holds without a concept.
const FEELING_WORDS: [(&str, &str); 6] = [
    ("Hunger", "hungry"),
    ("Rest", "tired"),
    ("Joy", "happy"),
    ("Fear", "afraid"),
    ("Sadness", "sad"),
    ("Anger", "angry"),
];

/// A time said in a word or two: the legend's name and the words.
const TIME_WORDS: [(&str, &str); 14] = [
    ("Today", "today"),
    ("Tomorrow", "tomorrow"),
    ("Yesterday", "yesterday"),
    ("Earlier", "earlier"),
    ("Morning", "in the morning"),
    ("Evening", "in the evening"),
    ("Night", "at night"),
    ("Noon", "at noon"),
    ("Spring", "in spring"),
    ("Summer", "in summer"),
    ("Autumn", "in autumn"),
    ("Winter", "in winter"),
    // a frequency (docs/lingua.md#message)
    ("Often", "often"),
    ("Daily", "every day"),
];

/// "on day one" to "on day twelve".
const DAY_WORDS: [&str; 13] = [
    "on day zero",
    "on day one",
    "on day two",
    "on day three",
    "on day four",
    "on day five",
    "on day six",
    "on day seven",
    "on day eight",
    "on day nine",
    "on day ten",
    "on day eleven",
    "on day twelve",
];

/// "Nothing much.": a sure assertion of nothing (a bare `Assert`, its one node unknown, no source), the
/// answer to "What's new?" when nothing is held (4S6). "I don't know." is the same with `DontKnow`.
/// "until tomorrow": the time word with "until" before it, with a life as long as the program (a few are met).
fn until_word(w: &'static str) -> &'static str {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};
    static TABLE: OnceLock<Mutex<HashMap<&'static str, &'static str>>> = OnceLock::new();
    let mut t = TABLE.get_or_init(|| Mutex::new(HashMap::new())).lock().unwrap_or_else(|e| e.into_inner());
    t.entry(w).or_insert_with(|| Box::leak(format!("until {w}").into_boxed_str()))
}

/// A refused purchase can give the available count with the item left implicit.
fn stock_limit(m: &Message) -> Option<u32> {
    if m.act != Act::Refuse || m.certainty != Certainty::Sure || m.source != Source::None {
        return None;
    }
    let Node::Ev { concept, roles, attrs } = m.nodes.first()? else { return None };
    if legend::name_of(*concept) != "Have" || *attrs != crate::mcl::Attrs::NONE {
        return None;
    }
    let mut speaker = false;
    let mut count = None;
    for (role, id) in roles {
        match (role, m.nodes.get(id.0 as usize)?) {
            (Role::Agent, Node::En(Ent::Speaker)) => speaker = true,
            (Role::Theme, Node::En(Ent::Unknown)) => {}
            (Role::Amount, Node::Nu { n, coins: false }) => count = Some(*n),
            _ => return None,
        }
    }
    count.filter(|_| speaker)
}

fn nothing_much(m: &Message) -> bool {
    m.act == Act::Assert && m.certainty == Certainty::Sure && m.source == Source::None && m.nodes.len() == 1 && matches!(m.nodes[0], Node::En(Ent::Unknown))
}

/// "Nobody says much about you.": a sure assertion of a saying with nobody as its agent and the addressee as its topic, the answer
/// to "What do people say about me?" when nothing is held (`town::answers::people`).
fn nobody_says(m: &Message) -> bool {
    if m.act != Act::Assert || m.certainty != Certainty::Sure || m.source != Source::None || m.nodes.len() != 3 {
        return false;
    }
    let Node::Ev { concept, roles, attrs } = &m.nodes[0] else { return false };
    legend::name_of(*concept) == "Say"
        && *attrs == (crate::mcl::Attrs { negative: true, tense: Some((crate::mcl::Tense::Now, None)), ..crate::mcl::Attrs::NONE })
        && roles.len() == 2
        && roles.iter().any(|(role, id)| *role == Role::Agent && m.nodes.get(id.0 as usize) == Some(&Node::En(Ent::Unknown)))
        && roles.iter().any(|(role, id)| *role == Role::Topic && m.nodes.get(id.0 as usize) == Some(&Node::En(Ent::Addressee)))
}

/// The pieces of a message: one proposition here, two or more (or an operator over them) in `joined`.
pub(super) fn construct(m: &Message, who: &Who, style: Style, reg: Register) -> Result<Vec<Piece>, Gap> {
    if joined::applies(m) {
        return joined::construct(m, who, style);
    }
    let shape = shapes().into_iter().find(|s| s.act == m.act).ok_or(Gap::NoConstruction(m.act))?;
    if m.act == Act::Assert && m.certainty == Certainty::DontKnow && matches!(m.nodes.first(), Some(Node::En(Ent::Unknown))) {
        let text = if style.contract && reg != Register::Curt { "I don't know." } else { "I do not know." };
        return Ok(vec![Piece::Text(text.to_string())]);
    }
    if let Some(n) = stock_limit(m) {
        return Ok(vec![Piece::Text(format!("I only have {}.", crate::english::lexicon::say_number(n)))]);
    }
    if nobody_says(m) {
        let text = if reg == Register::Polite { "Nobody says much about you, I'm afraid." } else { "Nobody says much about you." };
        return Ok(vec![Piece::Text(text.to_string())]);
    }
    if nothing_much(m) {
        let text = if reg == Register::Polite { "Nothing much, I'm afraid." } else { "Nothing much." };
        return Ok(vec![Piece::Text(text.to_string())]);
    }
    if let Some(set) = super::voice::current() {
        if let Some(piece) = super::voice::bare(m, reg, &set) {
            return Ok(vec![piece]);
        }
    }
    let prop = proposition(m)?;
    if matches!(m.act, Act::Greet | Act::Farewell) {
        return Ok(vec![formula_piece(m.act, greeting(m, prop.is_some()), reg, style)]);
    }
    let Some(p) = prop else {
        return match shape.bare {
            "" => Err(Gap::NoConstruction(m.act)),
            f => Ok(vec![formula_piece(m.act, f, reg, style)]),
        };
    };
    if shape.kind == Kind::Formula {
        return Ok(vec![formula_piece(m.act, shape.bare, reg, style)]);
    }
    let b = B { m, who };
    if let Some(text) = asserted(&b, &p, style, reg)? {
        return Ok(vec![Piece::Text(text)]);
    }
    check_certainty(m, &shape)?;
    if m.act == Act::AskIf && m.certainty == Certainty::Guess {
        return Ok(vec![Piece::Text(tag_question(&b, &p, style)?)]);
    }
    if let Some(text) = request_or_offer(&b, &p, style, reg)? {
        return Ok(vec![Piece::Text(text)]);
    }
    if let Some(text) = indirect_question(&b, &p, style, reg)? {
        return Ok(vec![Piece::Text(text)]);
    }
    if super::voice::current().is_some() {
        if let Some(text) = need_to(&b, &p, style)? {
            return Ok(vec![Piece::Text(text)]);
        }
        if m.act == Act::Exclaim {
            let c = b.clause(p.id, p.negated, &assert_shape()?)?;
            let t = crate::english::compose::compose(&c, style).map_err(Gap::Unsupported)?;
            let t = t.trim_end_matches('.');
            let t = if t.starts_with("I ") || t.starts_with("I'") { t.to_string() } else { lower_first(t) };
            return Ok(vec![Piece::Text(format!("Oh, {t}!"))]);
        }
    }
    let clause = b.clause(p.id, p.negated, &shape)?;
    let mut out = Vec::new();
    if !shape.lead.is_empty() {
        out.push(Piece::Formula(shape.lead));
    }
    out.push(Piece::Clause(clause));
    Ok(out)
}

/// "I need to sleep.": an assertion of a duty is worded with "need to" and the same subject (the town's
/// voice; the modal "must" of the clause plan says it too, but a villager says what it needs).
fn need_to(b: &B, p: &Prop, style: Style) -> Result<Option<String>, Gap> {
    if b.m.act != Act::Assert || b.m.certainty != Certainty::Sure {
        return Ok(None);
    }
    let Some(Node::Ev { attrs, .. }) = b.node(p.id) else { return Ok(None) };
    if attrs.modality != Modality::Must {
        return Ok(None);
    }
    let mut inner = b.clause(p.id, p.negated, &assert_shape()?)?;
    if inner.verb.tense != Tense::Present || inner.verb.perfect || inner.verb.progressive {
        return Ok(None);
    }
    let Some(at) = inner.args.iter().position(|(f, _)| *f == Function::Subject) else { return Ok(None) };
    let subject = inner.args.remove(at);
    let negative = inner.verb.negative;
    inner.verb.negative = false;
    inner.verb.modal = None;
    inner.kind = ClauseType::Command;
    let outer = Clause {
        kind: ClauseType::Statement,
        verb: VerbGroup { lemma: "need", tense: Tense::Present, perfect: false, progressive: false, passive: false, modal: None, negative },
        args: vec![subject],
        adjuncts: Vec::new(),
        joined: Vec::new(),
    };
    outer.check().map_err(Gap::Unsupported)?;
    let mut words = clause_words(&outer).map_err(Gap::Unsupported)?;
    words.push("to".to_string());
    words.extend(clause_words(&inner).map_err(Gap::Unsupported)?);
    Ok(Some(sentence_text(&words.join(" "), style.contract)))
}

/// The one proposition of a message: its event, and whether a `Not` stands over it.
struct Prop {
    id: NodeId,
    negated: bool,
}

/// The proposition of the root, if there is one; more than one, or an attitude, is a gap.
fn proposition(m: &Message) -> Result<Option<Prop>, Gap> {
    match m.nodes.first() {
        None | Some(Node::En(_) | Node::Nx { .. } | Node::Nu { .. }) => Ok(None),
        Some(Node::Ev { .. }) => Ok(Some(Prop { id: NodeId(0), negated: false })),
        Some(Node::Op { op, args }) => match op {
            Op::Not => match args.first().and_then(|a| m.nodes.get(a.0 as usize).map(|n| (*a, n))) {
                Some((a, Node::Ev { .. })) => Ok(Some(Prop { id: a, negated: true })),
                _ => Err(Gap::Unsupported("a negation of something that is not an event")),
            },
            Op::And | Op::Or | Op::If(_) | Op::Because | Op::SoThat | Op::Before | Op::After | Op::While => {
                Err(Gap::TwoPropositions)
            }
            _ => Err(Gap::Unsupported("an attitude of the speaker or of someone else (packet 4L9)")),
        },
    }
}

/// How sure the speaker is: sure and think everywhere; not knowing in a question; hearing in a
/// report; a guess in a doubt.
pub(super) fn check_certainty(m: &Message, shape: &Shape) -> Result<(), Gap> {
    use crate::mcl::Certainty as C;
    let ok = match m.certainty {
        C::Sure | C::Think => true,
        C::DontKnow => matches!(shape.kind, Kind::YesNo | Kind::Wh) || denies_knowing(m),
        C::Heard => m.act == Act::Report,
        C::Guess => matches!(m.act, Act::Doubt | Act::AskIf),
    };
    if ok {
        Ok(())
    } else {
        Err(Gap::Unsupported("a certainty other than sure or think"))
    }
}

/// Whether the message says that its speaker does not know something ("I don't know where the smith
/// is."): the not knowing is then in the words, and the certainty adds nothing to them.
fn denies_knowing(m: &Message) -> bool {
    let Some(Node::Op { op: Op::Not, args }) = m.nodes.first() else { return false };
    match args.first().and_then(|a| m.nodes.get(a.0 as usize)) {
        Some(Node::Op { op: Op::Knows, args }) => {
            matches!(args.first().and_then(|h| m.nodes.get(h.0 as usize)), Some(Node::En(e)) if *e == m.speaker || *e == Ent::Speaker)
        }
        _ => false,
    }
}

/// The shape of an assertion: the act's own, a statement with no modal or negation of its own.
fn assert_shape() -> Result<Shape, Gap> {
    shapes().into_iter().find(|s| s.act == Act::Assert).ok_or(Gap::NoConstruction(Act::Assert))
}

/// The first letter of a word, made lower case.
fn lower_first(s: &str) -> String {
    let mut cs = s.chars();
    match cs.next() {
        Some(c0) => c0.to_lowercase().chain(cs).collect(),
        None => String::new(),
    }
}

/// The words of a clause as the slot of a template: the first letter lower case, since a word
/// comes before it, unless the clause begins with "I" or with a name.
fn slot(c: &Clause) -> Result<String, Gap> {
    let mut words = clause_words(c).map_err(Gap::Unsupported)?;
    let named = c.args.iter().any(|(f, a)| {
        *f == Function::Subject && matches!(a, Arg::Noun(NounGroup { head: NounHead::Name(_), .. }))
    });
    if let Some(first) = words.first_mut() {
        if !named && first.as_str() != "I" && !first.starts_with("I'") {
            *first = lower_first(first);
        }
    }
    Ok(words.join(" "))
}

/// Who a told source is, as the template says it ("Mara", "he", "someone", "you"). The speaker
/// is no source, so a message that the speaker told themself has no wording.
fn told_by(b: &B, e: &Ent) -> Option<String> {
    if *e == Ent::Speaker || e == b.who.speaker {
        return None;
    }
    if *e == Ent::Addressee || e == b.who.addressee {
        return Some("you".to_string());
    }
    match e {
        Ent::Name(k) => b.m.names.get(*k as usize).cloned(),
        Ent::Unknown => Some("someone".to_string()),
        other => Some(
            match (b.who.sex)(other) {
                Some(true) => "he",
                Some(false) => "she",
                None => "someone",
            }
            .to_string(),
        ),
    }
}

/// The key, the template and the "who" of the message's source (packet 4L9): a saw, a told (by
/// whom), a rumour or an inference. The speaker's own doing and no source give none.
fn source_wording(b: &B) -> Option<(&'static str, &'static str, String)> {
    let (key, who) = match &b.m.source {
        Source::Saw => ("saw", String::new()),
        // "I was told that ...": a teller nobody names is left out, in the passive (6L1)
        Source::Told(Ent::Unknown) => ("told-unknown", String::new()),
        Source::Told(e) => ("told", told_by(b, e)?),
        Source::Inferred => ("inferred", String::new()),
        Source::Rumour => ("rumour", String::new()),
        Source::Did | Source::None | Source::Legend => return None,
    };
    Some((key, template("source", key, Register::Plain)?, who))
}

/// A simple assertion whose message says how sure the speaker is, or where it is from (packet
/// 4L9). The rule, by the source of the message and its certainty:
/// * a sure assertion with no source is None: it is composed as a clause;
/// * no source, and a certainty other than sure: the clause inside its hedge ("I think the bread
///   is ready.", "I'm not certain whether ..."), in the register;
/// * "It seems that" and "They say that" (inferred, rumour) are the hedge themselves: the clause
///   inside the source, and no further hedge;
/// * "I saw that" and "X told me that" say how the speaker knows, so the hedge comes after the
///   clause as a tail: "Mara told me that the bread is ready, I think." The heard certainty adds
///   nothing to a saw or a told source, so it has no tail.
/// A speaker who hedges as "I believe" (an idiom of the voice) words the plain hedge as the polite one.
fn hedge_register(reg: Register) -> Register {
    if reg == Register::Plain && super::voice::current().is_some_and(|s| s.idiom.hedge == 1) {
        Register::Polite
    } else {
        reg
    }
}

fn asserted(b: &B, p: &Prop, style: Style, reg: Register) -> Result<Option<String>, Gap> {
    if b.m.act != Act::Assert {
        return Ok(None);
    }
    let source = source_wording(b);
    let certainty = b.m.certainty;
    let (hedge, tail) = match (&source, certainty) {
        (_, Certainty::Sure) => (None, None),
        (Some(("inferred" | "rumour", _, _)), _) => (None, None),
        (Some(_), Certainty::Heard) => (None, None),
        (Some(_), c) => (None, template("tail", c.name(), reg)),
        (None, c) => (template("certainty", c.name(), hedge_register(reg)), None),
    };
    if source.is_none() && hedge.is_none() {
        return Ok(None);
    }
    let clause = b.clause(p.id, p.negated, &assert_shape()?)?;
    let mut text = slot(&clause)?;
    if let Some(t) = hedge {
        text = fill(t, &text, "");
    }
    if let Some((_, t, who)) = &source {
        text = fill(t, &text, who);
    }
    if let Some(t) = tail {
        text = format!("{text}, {t}");
    }
    Ok(Some(sentence_text(&text, style.contract)))
}

/// The piece of a bare act in a register (packet 4L9): the family's wording, contracted as the
/// rest of compose does where the style asks and the register is not polite ("I'm so sorry.",
/// "I'm afraid not."); a polite formula keeps its full forms.
fn formula_piece(act: Act, plain: &'static str, reg: Register, style: Style) -> Piece {
    let text = formula(act, plain, reg);
    if !style.contract || reg == Register::Polite {
        return Piece::Formula(text);
    }
    let contracted = sentence_text(text, true);
    if contracted == text {
        Piece::Formula(text)
    } else {
        Piece::Text(contracted)
    }
}

/// A request or an offer in a register other than plain (packet 4L9): the verb phrase of the event,
/// without its subject, put into the act's template ("Could you please give me bread?", "Give me
/// bread."). The request's agent is the addressee and the offer's the speaker; an event with
/// another modal, a negation, or a tense other than the present is composed as a clause instead.
fn request_or_offer(b: &B, p: &Prop, style: Style, reg: Register) -> Result<Option<String>, Gap> {
    let act = b.m.act;
    if reg == Register::Plain || !matches!(act, Act::Request | Act::Offer) {
        return Ok(None);
    }
    let Some(t) = template("act", act.name(), reg) else {
        return Ok(None);
    };
    let Some(Node::Ev { roles, attrs, .. }) = b.node(p.id) else {
        return Ok(None);
    };
    let agent = roles.iter().find(|(r, _)| *r == Role::Agent).map(|(_, n)| *n);
    let right_agent = agent.is_some_and(|n| match b.node(n) {
        Some(Node::En(e)) if act == Act::Offer => *e == Ent::Speaker || e == b.who.speaker,
        Some(Node::En(e)) => *e == Ent::Addressee || e == b.who.addressee,
        _ => false,
    });
    if !right_agent || !matches!(attrs.modality, Modality::None | Modality::Can) {
        return Ok(None);
    }
    let mut c = b.clause(p.id, p.negated, &assert_shape()?)?;
    if c.verb.negative || c.verb.perfect || c.verb.progressive || c.verb.tense != Tense::Present {
        return Ok(None);
    }
    c.verb.modal = None;
    c.args.retain(|(f, _)| *f != Function::Subject);
    c.kind = ClauseType::Command;
    let vp = clause_words(&c).map_err(Gap::Unsupported)?.join(" ");
    Ok(Some(sentence_text(&fill(t, &vp, ""), style.contract)))
}

/// A question in the polite register asked indirectly (packet 6L1): "Could you tell me where the inn is?",
/// "Could you tell me whether the shop is ready?". The question's own clause goes into a statement
/// order after the asking, which is what an embedded clause is. A question the plain way is a direct one.
fn indirect_question(b: &B, p: &Prop, style: Style, reg: Register) -> Result<Option<String>, Gap> {
    if reg != Register::Polite || !matches!(b.m.act, Act::AskWh | Act::AskIf) || p.negated {
        return Ok(None);
    }
    let Some(shape) = shapes().into_iter().find(|s| s.act == b.m.act) else { return Ok(None) };
    let inner = b.clause(p.id, p.negated, &shape)?;
    let embed = match &inner.kind {
        ClauseType::Wh(role) => crate::english::plan::Embed::Wh(*role),
        ClauseType::YesNo => crate::english::plan::Embed::Whether,
        _ => return Ok(None),
    };
    if inner.verb.modal.is_some() {
        return Ok(None);
    }
    let pronoun = |person: Person, case: Case| {
        Arg::Noun(NounGroup {
            det: Det::None,
            adjectives: Vec::new(),
            head: NounHead::Pronoun(Pronoun { person, number: Number::Singular, case, sex: None }),
            number: Number::Singular,
            quantity: None,
            of: None,
            relative: None,
        })
    };
    let outer = Clause {
        kind: ClauseType::YesNo,
        verb: VerbGroup { lemma: "tell", tense: Tense::Present, perfect: false, progressive: false, passive: false, modal: Some(Modal::Could), negative: false },
        args: vec![
            (Function::Subject, pronoun(Person::Second, Case::Subject)),
            (Function::Object, pronoun(Person::First, Case::Object)),
            (Function::SecondObject, Arg::Clause(Box::new(inner), embed)),
        ],
        adjuncts: Vec::new(),
        joined: Vec::new(),
    };
    outer.check().map_err(Gap::Unsupported)?;
    let words = clause_words(&outer).map_err(Gap::Unsupported)?;
    let mut text = sentence_text(&words.join(" "), style.contract);
    if !text.ends_with('?') {
        text = format!("{}?", text.trim_end_matches('.'));
    }
    Ok(Some(text))
}

/// The formula of a greeting or a farewell: by the part of the day when the message names it.
fn greeting(m: &Message, has_event: bool) -> &'static str {
    let part = match m.nodes.first() {
        Some(Node::En(Ent::Desc { concept, .. })) => legend::name_of(*concept),
        _ => "",
    };
    match (m.act, part) {
        (Act::Greet, _) if has_event => "Nice to meet you.",
        (Act::Greet, "Morning") => "Good morning.",
        (Act::Greet, "Day") => "Good day.",
        (Act::Greet | Act::Farewell, "Evening") => "Good evening.",
        (Act::Greet | Act::Farewell, "Night") => "Good night.",
        (Act::Farewell, _) => "Goodbye.",
        _ => "Hello.",
    }
}

/// What a node gives a role.
pub(super) enum Got {
    /// Nothing is said of it.
    Skip,
    /// The role asks for it.
    Asked,
    /// A noun group or pronoun.
    Arg(Arg),
}

/// The building of one clause from a message.
pub(super) struct B<'a> {
    pub(super) m: &'a Message,
    pub(super) who: &'a Who<'a>,
}

fn placeholder() -> Arg {
    Arg::Noun(NounGroup {
        det: Det::None,
        adjectives: Vec::new(),
        head: NounHead::Noun("?"),
        number: Number::Singular,
        quantity: None,
        of: None,
        relative: None,
    })
}

fn bare_noun(lemma: &'static str) -> Arg {
    Arg::Noun(NounGroup {
        det: Det::None,
        adjectives: Vec::new(),
        head: NounHead::Noun(lemma),
        number: Number::Singular,
        quantity: None,
        of: None,
        relative: None,
    })
}

/// The asked argument with a word that goes with the question word: "how far", "how long".
fn placeholder_word(word: &'static str) -> Arg {
    Arg::Noun(NounGroup {
        det: Det::None,
        adjectives: Vec::new(),
        head: NounHead::Noun(word),
        number: Number::Singular,
        quantity: None,
        of: None,
        relative: None,
    })
}

fn named_arg(name: String) -> Arg {
    Arg::Noun(NounGroup {
        det: Det::None, adjectives: Vec::new(), head: NounHead::Name(name),
        number: Number::Singular, quantity: None, of: None, relative: None,
    })
}

fn pronoun_arg(p: Pronoun) -> Arg {
    Arg::Noun(NounGroup {
        det: Det::None,
        adjectives: Vec::new(),
        head: NounHead::Pronoun(p),
        number: Number::Singular,
        quantity: None,
        of: None,
        relative: None,
    })
}

/// The lemma of a verb concept: the first verb of the lexicon that has it.
fn verb_lemma(c: Concept) -> Option<&'static str> {
    ENTRIES.iter().find(|e| e.cat == Cat::Verb && e.concept == Some(c)).map(|e| e.lemma)
}

/// The lemma of a noun concept; with a count, a countable noun is preferred ("loaf" for "bread").
fn noun_lemma(c: Concept, counted: bool) -> Option<&'static str> {
    let mut nouns = ENTRIES.iter().filter(|e| e.cat == Cat::Noun && e.concept == Some(c));
    if counted {
        if let Some(e) = ENTRIES.iter().find(|e| e.cat == Cat::Noun && e.concept == Some(c) && !UNCOUNTABLE.contains(&e.lemma)) {
            return Some(e.lemma);
        }
    }
    nouns.next().map(|e| e.lemma)
}

/// A kind spoken of as a kind: the bare plural ("dragons"), or one of them ("a dragon").
fn kind_group(c: Concept, one: bool) -> Result<NounGroup, Gap> {
    let lemma = noun_lemma(c, true).ok_or(Gap::NoWord(c))?;
    Ok(NounGroup {
        det: if one { Det::A } else { Det::None },
        adjectives: Vec::new(),
        head: NounHead::Noun(lemma),
        number: if one { Number::Singular } else { Number::Plural },
        quantity: None,
        of: None,
        relative: None,
    })
}

/// The adjective of a quality, need or feeling.
fn adjective(c: Concept) -> Option<&'static str> {
    if let Some(e) = ENTRIES.iter().find(|e| e.cat == Cat::Adj && e.concept == Some(c)) {
        return Some(e.lemma);
    }
    let name = legend::name_of(c);
    FEELING_WORDS.iter().find(|(n, _)| *n == name).map(|(_, w)| *w)
}

/// The preposition of a place: "on the table", "in the town", "at the inn".
fn place_prep(c: Concept) -> Prep {
    match legend::name_of(c) {
        "Table" | "Shelf" | "Counter" | "Bench" | "Altar" | "Anvil" | "Coast" => Prep::On,
        "Chest" | "Barrel" | "Basket" | "Bowl" | "Cup" | "Bag" | "Crate" | "Town" | "Forest" | "Field" | "Room"
        | "Square" | "River" | "Home" | "North" => Prep::In,
        _ => Prep::At,
    }
}

/// Whether the verb has a pattern with no complement at all ("eat", "go").
fn intransitive(lemma: &str) -> bool {
    valency(lemma).is_some_and(|v| v.patterns.iter().any(|p| p.comps.is_empty()))
}

impl<'a> B<'a> {
    fn node(&self, id: NodeId) -> Option<&'a Node> {
        self.m.nodes.get(id.0 as usize)
    }

    /// The pronoun of an entity that has one, as the subject or the object.
    fn pronoun_of(&self, e: &Ent, case: Case, we: bool) -> Option<Pronoun> {
        let speaker = *e == Ent::Speaker || e == self.who.speaker;
        let addressee = *e == Ent::Addressee || e == self.who.addressee;
        if speaker {
            let number = if we { Number::Plural } else { Number::Singular };
            return Some(choose_pronoun(true, false, None, number, case));
        }
        if addressee {
            return Some(choose_pronoun(false, true, None, Number::Singular, case));
        }
        match e {
            Ent::Person(_) => Some(choose_pronoun(false, false, (self.who.sex)(e), Number::Singular, case)),
            Ent::Record(_) => match (self.who.sex)(e) {
                Some(s) => Some(choose_pronoun(false, false, Some(s), Number::Singular, case)),
                None => Some(Pronoun { person: Person::Third, number: Number::Singular, case, sex: None }),
            },
            Ent::Thing(_) | Ent::Place(_) => {
                Some(Pronoun { person: Person::Third, number: Number::Singular, case, sex: None })
            }
            _ => None,
        }
    }

    /// What a node is, as an argument of a clause in this case.
    pub(super) fn got(&self, id: NodeId, case: Case, depth: u8) -> Result<Got, Gap> {
        match self.node(id) {
            None => Err(Gap::Unsupported("a node that is not there")),
            Some(Node::Ev { .. } | Node::Op { .. }) => Err(Gap::TwoPropositions),
            Some(Node::Nx { .. }) => Ok(Got::Skip),
            Some(Node::Nu { n, coins: true }) => Ok(Got::Arg(Arg::Noun(NounGroup {
                det: Det::None,
                // The town writes a price in digits: "3 coins".
                adjectives: if super::voice::current().is_some() { vec![super::voice::digits(*n)] } else { Vec::new() },
                head: NounHead::Noun("coin"),
                number: if *n == 1 { Number::Singular } else { Number::Plural },
                quantity: if super::voice::current().is_some() { None } else { Some(*n) },
                of: None,
                relative: None,
            }))),
            // A number of nothing named ("I need 2."): the number alone (6L8).
            Some(Node::Nu { n, coins: false }) => Ok(Got::Arg(Arg::Noun(NounGroup {
                det: Det::None,
                adjectives: Vec::new(),
                head: NounHead::Name(n.to_string()),
                number: if *n == 1 { Number::Singular } else { Number::Plural },
                quantity: None,
                of: None,
                relative: None,
            }))),
            Some(Node::En(e)) => match e {
                Ent::Unknown => Ok(Got::Skip),
                Ent::Asked => Ok(Got::Asked),
                Ent::Name(k) => match self.m.names.get(*k as usize) {
                    Some(n) => Ok(Got::Arg(named_arg(n.clone()))),
                    None => Err(Gap::Unsupported("a name that the message does not carry")),
                },
                Ent::Desc { concept, count: Some(2), qualities, of: None, given: true }
                    if qualities.is_empty() && legend::name_of(*concept) == "Person" && super::voice::current().is_some() =>
                {
                    // The reading of "they": two people, known.
                    Ok(Got::Arg(pronoun_arg(choose_pronoun(false, false, None, Number::Plural, case))))
                }
                Ent::Desc { concept, count: Some(1), qualities, of: None, given: true }
                    if qualities.is_empty() && legend::name_of(*concept) == "Thing" && super::voice::current().is_some() =>
                {
                    // "it": the one thing the line itself is about (the weather, the time, a distance).
                    Ok(Got::Arg(pronoun_arg(Pronoun { person: Person::Third, number: Number::Singular, case, sex: None })))
                }
                Ent::Desc { concept, count, qualities, of, given } => {
                    Ok(Got::Arg(Arg::Noun(self.desc(*concept, *count, qualities, *of, *given, depth)?)))
                }
                Ent::Kind(c) => Ok(Got::Arg(Arg::Noun(kind_group(*c, false)?))),
                Ent::Canon(_) => Err(Gap::Unsupported("an entry of the canon has no wording")),
                // An entry of the graph of the world: its word, or what it is, for a speaker who lacks the word (worldread.rs).
                Ent::Entry(k) => Ok(Got::Arg(Arg::Noun(crate::english::worldread::entry_group(*k)?))),
                other => match self.pronoun_of(other, case, false) {
                    Some(p) => Ok(Got::Arg(pronoun_arg(p))),
                    None => Err(Gap::Unsupported("an entity with no pronoun")),
                },
            },
        }
    }

    /// A description as a noun group.
    fn desc(
        &self,
        concept: Concept,
        count: Option<u16>,
        qualities: &[Concept],
        of: Option<NodeId>,
        given: bool,
        depth: u8,
    ) -> Result<NounGroup, Gap> {
        if depth > 3 {
            return Err(Gap::Unsupported("descriptions nested too deep"));
        }
        let set = super::voice::current();
        // A thing counted that has no plural of its own is counted in a unit: "six pieces of wood",
        // "ten measures of wheat" (the town's lexicon says which things are mass).
        let unit_of: Option<(&'static str, &'static str)> = match (count, crate::english::adapt::from_legend(concept)) {
            (Some(_), Some(e)) if set.is_some() && crate::english::lexicon::entry(e).mass && e != crate::concepts::Concept::Bread => {
                let mass_word = crate::english::lexicon::noun_word(e, false);
                use crate::concepts::Concept::{Flour, Grain, Wheat};
                Some((if matches!(e, Wheat | Flour | Grain) { "measure" } else { "piece" }, mass_word))
            }
            _ => None,
        };
        let mut lemma = match unit_of {
            Some((_, w)) => w,
            None => noun_lemma(concept, count.is_some()).ok_or(Gap::NoWord(concept))?,
        };
        let mass_lemma = lemma;
        if let Some(s) = set.as_ref() {
            lemma = super::voice::speaker_word(lemma, s);
        }
        // `Plural`: more than one with no number said (docs/lingua.md#message), worded as a bare plural, or "some" for a request
        let plural = count.is_none() && qualities.iter().any(|q| legend::name_of(*q) == "Plural");
        let mut adjectives = Vec::new();
        for q in qualities.iter().filter(|q| legend::name_of(**q) != "Plural") {
            adjectives.push(adjective(*q).ok_or(Gap::NoWord(*q))?);
        }
        let mut det = if given {
            Det::The
        } else if count.is_some() || UNCOUNTABLE.contains(&mass_lemma) {
            Det::None
        } else {
            Det::A
        };
        let mut quantity = None;
        let mut number = Number::Singular;
        if let Some(n) = count {
            if n == 1 && !given {
                if set.is_some() {
                    // A count of one that was said ("one loaf") is not the article.
                    det = Det::None;
                    quantity = Some(1);
                } else {
                    det = Det::A;
                }
            } else if n == 1 && given && set.is_some() {
                // One singled out and known: "this morning".
                det = Det::This;
            } else if n != 1 {
                quantity = Some(u32::from(n));
                number = Number::Plural;
            }
        }
        if plural {
            det = if given { Det::The } else { Det::None };
            number = Number::Plural;
        }
        if set.is_some() && !given && count.is_none() && self.m.act == Act::Request && det == Det::None && depth == 0 {
            det = Det::Some;
        }
        let mut of_group = None;
        if let Some((unit, word)) = unit_of {
            of_group = Some(Box::new(NounGroup {
                det: Det::None,
                adjectives: Vec::new(),
                head: NounHead::Noun(if let Some(s) = set.as_ref() { super::voice::speaker_word(word, s) } else { word }),
                number: Number::Singular,
                quantity: None,
                of: None,
                relative: None,
            }));
            lemma = unit;
        }
        if let Some(o) = of {
            match self.node(o) {
                // "the baker's workshop": a noun owner of one word, with no owner of its own (6L8).
                Some(Node::En(Ent::Desc { concept, given, of: None, count: None | Some(1), .. })) => {
                    let word = ENTRIES.iter().find(|e| e.cat == Cat::Noun && e.concept == Some(*concept)).map(|e| e.lemma).ok_or(Gap::Unsupported("an owner with no noun"))?;
                    det = Det::Genitive(format!("{} {word}", if *given { "the" } else { "a" }));
                }
                Some(Node::En(Ent::Desc { .. })) => {
                    return Err(Gap::Unsupported("an owner that is a noun with an owner or a number"));
                }
                Some(Node::En(Ent::Name(k))) => {
                    let name = self.m.names.get(*k as usize).ok_or(Gap::Unsupported("a name that is not carried"))?;
                    det = Det::Genitive(name.clone());
                }
                Some(Node::En(e)) => match self.pronoun_of(e, Case::Possessive, false) {
                    Some(p) => det = Det::Possessive(p),
                    None => return Err(Gap::Unsupported("an owner that cannot be named")),
                },
                _ => return Err(Gap::Unsupported("an owner that is not an entity")),
            }
        }
        Ok(NounGroup { det, adjectives, head: NounHead::Noun(lemma), number, quantity, of: of_group, relative: None })
    }

    /// The time of a clause as an adjunct, if it says anything.
    fn time(&self, id: NodeId) -> Result<Option<Arg>, Gap> {
        match self.node(id) {
            Some(Node::En(Ent::Asked)) => Ok(Some(placeholder())),
            Some(Node::En(Ent::Unknown) | Node::Nx { .. }) => Ok(None),
            Some(Node::En(Ent::Desc { concept, count, given, .. })) => {
                let name = legend::name_of(*concept);
                if name == "ClockHour" {
                    let Some(hour @ 0..=24) = count else { return Err(Gap::Unsupported("an invalid clock hour")); };
                    return Ok(Some(Arg::ClockHour { hour: *hour as u8, until: false }));
                }
                // "this morning": the one part of the day that is now
                if *count == Some(1) && *given {
                    let now = match name {
                        "Morning" => Some("this morning"),
                        "Evening" => Some("this evening"),
                        "Night" => Some("tonight"),
                        _ => None,
                    };
                    if let Some(w) = now {
                        return Ok(Some(Arg::Adj(w)));
                    }
                }
                Ok(TIME_WORDS.iter().find(|(n, _)| *n == name).map(|(_, w)| Arg::Adj(w)))
            }
            Some(Node::Nu { n, coins: false }) => match DAY_WORDS.get(n.saturating_add(1) as usize) {
                Some(w) => Ok(Some(Arg::Adj(w))),
                // The town counts the days in digits: "on day 60".
                None => Ok(Some(Arg::Adj(super::voice::day_in_digits(u64::from(*n) + 1)))),
            },
            _ => Err(Gap::Unsupported("a time that is not a day or a part of the day")),
        }
    }

    /// The clause of an event.
    pub(super) fn clause(&self, id: NodeId, negated: bool, shape: &Shape) -> Result<Clause, Gap> {
        let Some(Node::Ev { concept, roles, attrs }) = self.node(id) else {
            return Err(Gap::Unsupported("the proposition is not an event"));
        };
        let get = |r: Role| roles.iter().find(|(k, _)| *k == r).map(|(_, n)| *n);
        let is_asked = |n: NodeId| matches!(self.node(n), Some(Node::En(Ent::Asked)));
        let asked: Vec<Role> = roles.iter().filter(|(_, n)| is_asked(*n)).map(|(r, _)| *r).collect();
        match (shape.kind, asked.len()) {
            (Kind::Wh, 1) => {}
            (Kind::Wh, _) => return Err(Gap::Unsupported("a question that does not ask exactly one thing")),
            (_, 0) => {}
            _ => return Err(Gap::Unsupported("an asked role outside a wh-question")),
        }
        let concept_name = legend::name_of(*concept);
        let theme_node = get(Role::Theme);
        // 5L3b: "What season is it?", "How far is the inn?" (the thing asked is the quality of a season or a
        // distance) and "How long have you lived here?" (an amount of a duration): the asked word is
        // "?season", "?far" or "?long", which the question word takes up ("what season", "how far", "how long").
        let describes = |n: Option<NodeId>, names: &[&str]| {
            n.is_some_and(|n| matches!(self.node(n), Some(Node::En(Ent::Desc { concept, .. })) if names.contains(&legend::name_of(*concept))))
        };
        let season = asked == [Role::Quality] && describes(theme_node, &["Season"]);
        let distance = asked == [Role::Quality] && describes(theme_node, &["Distance"]);
        let duration = asked == [Role::Amount] && describes(get(Role::Time), &["Duration"]);
        let asked_word: &'static str = if season {
            "?season"
        } else if distance {
            "?far"
        } else if duration {
            "?long"
        } else {
            "?"
        };
        let name_theme = concept_name == "Have"
            && theme_node.is_some_and(|t| match self.node(t) {
                Some(Node::En(Ent::Desc { concept: c, .. })) => legend::name_of(*c) == "Name",
                Some(Node::En(Ent::Name(_))) => true,
                Some(Node::En(Ent::Asked)) => shape.kind == Kind::Wh,
                _ => false,
            });
        // A feeling is a state ("I'm tired"); "bad" is a quality felt, so "I feel bad", not "I'm bad".
        let feel_be = concept_name == "Feel"
            && get(Role::Quality).is_some_and(|q| {
                !matches!(self.node(q), Some(Node::En(Ent::Desc { concept, .. })) if legend::name_of(*concept) == "Bad")
            });
        let cost_be = concept_name == "Cost" && get(Role::Amount).is_some_and(is_asked);
 if feel_be && get(Role::Patient).is_some() {
            return Err(Gap::Unsupported("a feeling about someone"));
        }
        let be_like = concept_name == "Be" || name_theme || feel_be || cost_be;
        let lemma: &'static str = if be_like {
            "be"
        } else {
            verb_lemma(*concept).ok_or(Gap::NoWord(*concept))?
        };
        let negative = attrs.negative || negated || shape.negate;
        // The passive (6L1): a statement whose doer is not known and whose thing is known ("The bread was
        // stolen.", "Mara was attacked."): the thing is the subject and the unknown doer is not said.
        // What somebody should or must do is not told in the passive: "Someone should kill the boar."
        let passive = shape.kind == Kind::Statement
            && !matches!(attrs.modality, Modality::Should | Modality::Must)
            && !be_like
            && !intransitive(lemma)
            && get(Role::Agent).is_some_and(|a| matches!(self.node(a), Some(Node::En(Ent::Unknown))))
            && get(Role::Patient).or(theme_node).is_some_and(|t| matches!(self.node(t), Some(Node::En(Ent::Desc { given: true, .. } | Ent::Name(_) | Ent::Person(_) | Ent::Speaker | Ent::Addressee))));
        let mut args: Vec<(Function, Arg)> = Vec::new();
        let mut adjuncts: Vec<(AdjunctKind, Arg)> = Vec::new();

        // The subject.
        let command = shape.kind == Kind::Command
            && get(Role::Agent).is_some_and(|a| matches!(self.node(a), Some(Node::En(e)) if *e == Ent::Addressee || e == self.who.addressee));
        let subject_role = if distance {
            Role::Place
        } else if passive {
            if get(Role::Patient).is_some() { Role::Patient } else { Role::Theme }
        } else if matches!(concept_name, "Be" | "Cost") {
            Role::Theme
        } else {
            Role::Agent
        };
        if name_theme {
            let holder = get(Role::Agent).ok_or(Gap::Unsupported("a name of no one"))?;
            let owner = match self.node(holder) {
                Some(Node::En(e)) => self.pronoun_of(e, Case::Possessive, false).ok_or(Gap::Unsupported("the owner of a name"))?,
                _ => return Err(Gap::Unsupported("the owner of a name")),
            };
            args.push((
                Function::Subject,
                Arg::Noun(NounGroup {
                    det: Det::Possessive(owner),
                    adjectives: Vec::new(),
                    head: NounHead::Noun("name"),
                    number: Number::Singular,
                    quantity: None,
                    of: None,
                    relative: None,
                }),
            ));
            let t = theme_node.ok_or(Gap::Unsupported("a name that is not there"))?;
            match self.node(t) {
                Some(Node::En(Ent::Asked)) => args.push((Function::Complement, placeholder())),
                Some(Node::En(Ent::Name(_))) => match self.got(t, Case::Subject, 0)? {
                    Got::Arg(a) => args.push((Function::Complement, a)),
                    _ => return Err(Gap::Unsupported("a name that is not there")),
                },
                // "the name of X": the message gives the holder, the world gives the name.
                Some(Node::En(Ent::Desc { of: Some(h), .. })) => {
                    let known = match self.node(*h) {
                        Some(Node::En(e)) => (self.who.name)(e),
                        _ => None,
                    };
                    let name = known.ok_or(Gap::Unsupported("the name of the speaker is not known to the message"))?;
                    args.push((Function::Complement, named_arg(name)));
                }
                _ => return Err(Gap::Unsupported("the name of the speaker is not known to the message")),
            }
        } else if let Some(sn) = get(subject_role) {
            let we = shape.we && matches!(self.node(sn), Some(Node::En(e)) if *e == Ent::Speaker || *e == Ent::Addressee || e == self.who.speaker || e == self.who.addressee);
            let subject = match self.node(sn) {
                Some(Node::En(e)) if we => pronoun_arg(
                    self.pronoun_of(e, Case::Subject, true).ok_or(Gap::Unsupported("a subject with no pronoun"))?,
                ),
                _ if season => pronoun_arg(Pronoun { person: Person::Third, number: Number::Singular, case: Case::Subject, sex: None }),
                _ => match self.got(sn, Case::Subject, 0)? {
                    Got::Arg(a) => a,
                    Got::Asked => placeholder(),
                    Got::Skip => bare_noun(if subject_role == Role::Theme { "something" } else { "someone" }),
                },
            };
            if !command {
                args.push((Function::Subject, subject));
            }
        }

        // The complements and adjuncts, by role.
        let theme_pronoun = theme_node.is_some_and(|t| {
            matches!(self.node(t), Some(Node::En(Ent::Speaker | Ent::Addressee | Ent::Person(_) | Ent::Thing(_) | Ent::Place(_) | Ent::Record(_))))
        });
        let mut recipient: Option<Arg> = None;
        let mut has_second_noun = false;
        for r in Role::ALL {
            let Some(n) = get(r) else { continue };
            if r == subject_role || (name_theme && matches!(r, Role::Agent | Role::Theme)) || ((season || distance) && r == Role::Theme) || (passive && r == Role::Agent) {
                continue;
            }
            let got = if matches!(r, Role::Quality | Role::Time | Role::Until) { Got::Skip } else { self.got(n, Case::Object, 0)? };
            // What one sees or kills is one of the kind: "I have never seen a dragon."
            let got = match (got, self.node(n)) {
                (Got::Arg(_), Some(Node::En(Ent::Kind(c)))) if matches!(lemma, "see" | "kill") && matches!(r, Role::Theme | Role::Patient) => {
                    Got::Arg(Arg::Noun(kind_group(*c, true)?))
                }
                (g, _) => g,
            };
            let unknown = matches!(self.node(n), Some(Node::En(Ent::Unknown)));
            if r == Role::Theme && matches!(self.node(n), Some(Node::Nx { .. })) {
                return Err(Gap::Unsupported("a part not understood"));
            }
            match r {
                Role::Agent | Role::Patient | Role::Theme | Role::Topic => {
                    // "What did you say?": what is said, when it is the thing asked, is the object
                    let object_like = r != Role::Topic || matches!(lemma, "know" | "remember" | "believe" | "learn") || (lemma == "say" && matches!(got, Got::Asked));
                    let f = match (r, lemma) {
                        (Role::Patient, "quarrel") => Function::Prep(Prep::With),
                        (Role::Theme, "look") => Function::Prep(Prep::For),
                        // "I don't know of a road.": a kind one knows of, not a thing one knows
                        (Role::Topic, "know") if matches!(self.node(n), Some(Node::En(Ent::Desc { given: false, .. }))) => Function::Prep(Prep::Of),
                        _ if object_like => Function::Object,
                        _ => Function::Prep(Prep::About),
                    };
                    match got {
                        Got::Arg(a) => {
                            if r == Role::Theme || r == Role::Patient {
                                has_second_noun = true;
                            }
                            args.push((f, a));
                        }
                        Got::Asked => {
                            if r == Role::Theme || r == Role::Patient {
                                has_second_noun = true;
                            }
                            args.push((f, placeholder()));
                        }
                        Got::Skip if unknown && r != Role::Topic && !intransitive(lemma) && !be_like => {
                            has_second_noun = true;
                            args.push((f, bare_noun(if negative { "anything" } else { "something" })));
                        }
                        Got::Skip => {}
                    }
                }
                Role::Beneficiary | Role::Side => {
                    let prep = if r == Role::Side { Prep::OnTheSideOf } else { Prep::For };
                    match got {
                        Got::Arg(Arg::Noun(mut group)) if r == Role::Side && matches!(group.head, NounHead::Pronoun(_)) => {
                            if let NounHead::Pronoun(owner) = group.head {
                                group.det = Det::Possessive(owner);
                                group.head = NounHead::Noun("side");
                                group.number = Number::Singular;
                            }
                            args.push((Function::Prep(Prep::On), Arg::Noun(group)));
                        }
                        Got::Arg(a) => args.push((Function::Prep(prep), a)),
                        Got::Asked => args.push((Function::Prep(prep), placeholder())),
                        Got::Skip => return Err(Gap::Unsupported("unknown participant")),
                    }
                }
                Role::Recipient => match got {
                    Got::Arg(a) => recipient = Some(a),
                    Got::Asked => recipient = Some(placeholder()),
                    _ => {}
                },
                Role::Source => match got {
                    Got::Arg(a) => args.push((Function::Prep(Prep::From), a)),
                    Got::Asked => args.push((Function::Prep(Prep::From), placeholder())),
                    Got::Skip => {}
                },
                Role::Goal | Role::Place => {
                    let nd = self.node(n);
                    match nd {
                        Some(Node::En(Ent::Record(_) | Ent::Place(_))) if asked.contains(&Role::Source) => {}
                        Some(Node::En(Ent::Record(_))) => adjuncts.push((AdjunctKind::Place, Arg::Adj("here"))),
                        Some(Node::En(e @ Ent::Place(p))) => {
                            if let Some(label) = (self.who.name)(e) {
                                let prep = if r == Role::Goal || matches!(lemma, "go" | "come") { Prep::To } else { Prep::At };
                                args.push((Function::Prep(prep), named_arg(label)));
                            } else {
                                let here = super::voice::current().is_some_and(|s| s.here == Some(*p));
                                adjuncts.push((AdjunctKind::Place, Arg::Adj(if here { "here" } else { "there" })));
                            }
                        }
                        _ => match got {
                            Got::Asked => adjuncts.push((AdjunctKind::Place, placeholder())),
                            Got::Arg(a) => {
                                let prep = match nd {
                                    // "I am going to work": a place of a verb of going is where one goes to
                                    Some(Node::En(Ent::Desc { .. } | Ent::Name(_))) if matches!(lemma, "go" | "come") => Prep::To,
                                    Some(Node::En(Ent::Desc { concept: pc, .. })) if r == Role::Place || lemma == "arrive" => place_prep(*pc),
                                    _ if r == Role::Goal => Prep::To,
                                    _ => Prep::At,
                                };
                                args.push((Function::Prep(prep), a));
                            }
                            Got::Skip => {}
                        },
                    }
                }
                Role::Time => {
                    // "How often do I come here?": the time asked of a habit is its frequency (docs/lingua.md#message)
                    if is_asked(n) && attrs.aspect == Some(Aspect::Habit) {
                        adjuncts.push((AdjunctKind::Time, placeholder_word("?often")));
                    } else if let Some(a) = self.time(n)? {
                        adjuncts.push((AdjunctKind::Time, a));
                    }
                }
                // "until tomorrow" (6L8)
                Role::Until => match self.time(n)? {
                    Some(Arg::Adj(w)) => adjuncts.push((AdjunctKind::Time, Arg::Adj(until_word(w)))),
                    Some(Arg::ClockHour { hour, .. }) =>
                        adjuncts.push((AdjunctKind::Time, Arg::ClockHour { hour, until: true })),
                    Some(a) => adjuncts.push((AdjunctKind::Time, a)),
                    None => {}
                },
                Role::Instrument => match got {
                    Got::Arg(a) => args.push((Function::Prep(Prep::With), a)),
                    Got::Asked => adjuncts.push((AdjunctKind::Manner, placeholder())),
                    _ => {}
                },
                Role::Cause | Role::Purpose => match got {
                    Got::Arg(a) if r == Role::Purpose => args.push((Function::Prep(Prep::For), a)),
                    Got::Asked => adjuncts.push((AdjunctKind::Reason, placeholder())),
                    Got::Skip => {}
                    _ => return Err(Gap::Unsupported("a cause")),
                },
                Role::Amount => {
                    // "I've lived here for 17 years.": a number of a duration counts years (5L3b, 4S4)
                    let got = match (&got, self.node(n), describes(get(Role::Time), &["Duration"])) {
                        (Got::Arg(_), Some(Node::Nu { n: k, coins: false }), true) => Got::Arg(Arg::Noun(NounGroup {
                            det: Det::None,
                            adjectives: Vec::new(),
                            head: NounHead::Name(if *k == 1 { "a year".to_string() } else { format!("{k} years") }),
                            number: if *k == 1 { Number::Singular } else { Number::Plural },
                            quantity: None,
                            of: None,
                            relative: None,
                        })),
                        _ => got,
                    };
                    let f = if be_like || duration {
                        Function::Complement
                    } else if matches!(lemma, "cost" | "pay" | "owe") {
                        Function::Object
                    } else {
                        Function::Prep(Prep::For)
                    };
                    match got {
                        Got::Arg(a) => {
                            has_second_noun |= f == Function::Object;
                            args.push((f, a));
                        }
                        Got::Asked => {
                            has_second_noun |= f == Function::Object;
                            args.push((f, if duration { placeholder_word(asked_word) } else { placeholder() }));
                        }
                        _ => {}
                    }
                }
                Role::Quality => {
                    // The town's speaker says of its own state "I am well" (the message's Good is both).
                    let well = concept_name == "Feel"
                        || (concept_name == "Be" && super::voice::current().is_some() && theme_node.is_some_and(|t| matches!(self.node(t), Some(Node::En(Ent::Speaker)))));
                    // "I am Ada." is a name told, not a quality: only a place or a kind is said to be a name.
                    if matches!(self.node(n), Some(Node::En(Ent::Name(_)))) && !theme_node.is_some_and(|t| matches!(self.node(t), Some(Node::En(Ent::Desc { .. })))) {
                        return Err(Gap::Unsupported("a quality that is not a description"));
                    }
                    if season || distance {
                        args.push((Function::Complement, placeholder_word(asked_word)));
                    } else if let Some(a) = self.quality(n, well, asked.contains(&Role::Theme))? {
                        args.push((Function::Complement, a));
                    }
                }
            }
        }
        // A present that is said of this moment and of no state: "They don't bring me wood now."
        if super::voice::current().is_some() && matches!(attrs.tense, Some((MTense::Now, _))) && attrs.aspect.is_none() && get(Role::Time).is_none() && !command {
            adjuncts.push((AdjunctKind::Time, Arg::Adj("now")));
        }
        if let Some(a) = recipient {
            let asked_recipient = matches!(&a, Arg::Noun(NounGroup { head: NounHead::Noun("?"), .. }));
            let f = self.recipient_function(lemma, has_second_noun, theme_pronoun, asked_recipient);
            // Before the other prepositional complements: "sell it to me for three coins".
            let at = args.iter().position(|(g, _)| matches!(g, Function::Prep(_))).unwrap_or(args.len());
            args.insert(at, (f, a));
        }
        // A family or a spouse stays singular even under negation.
        let kin_whole = describes(theme_node, &["Family", "Spouse"]);
        // A deed that was not done ("I did not post a notice.") is no lack: only what is lacked now is said in the plural.
        let was = matches!(attrs.tense, Some((MTense::Past, _)));
        if negative && super::voice::current().is_some() && !kin_whole && !was {
            for (f, a) in args.iter_mut() {
                if let (Function::Object, Arg::Noun(g)) = (f, a) {
                    if g.det == Det::A && g.quantity.is_none() && matches!(g.head, NounHead::Noun(_)) && g.of.is_none() {
                        g.det = Det::None;
                        g.number = Number::Plural;
                    }
                }
            }
        }
        // Objects and complements before prepositional complements; the order rules do the rest.
        args.sort_by_key(|(f, _)| match f {
            Function::Subject => 0,
            Function::SecondObject => 1,
            Function::Object => 2,
            Function::Complement => 3,
            Function::Prep(_) => 4,
        });

        // The verb group.
        let mut verb = self.verb_group(lemma, attrs, negative, shape, command)?;
        verb.passive = passive;
        if duration {
            // "How long have you lived in this town?"
            if verb.tense == Tense::Present {
                verb.perfect = true;
            }
            for (f, a) in args.iter_mut() {
                if let (Function::Prep(_), Arg::Noun(g)) = (f, a) {
                    if g.det == Det::The {
                        g.det = Det::This;
                    }
                }
            }
        }
        let kind = match shape.kind {
            // "Who is the mayor?": the thing asked is a person, said of a person.
            Kind::Wh if asked[0] == Role::Theme && who_is_asked(self, get(Role::Quality)) => ClauseType::Wh(Role::Agent),
            Kind::Wh => ClauseType::Wh(asked[0]),
            Kind::YesNo => ClauseType::YesNo,
            Kind::Command if command => ClauseType::Command,
            _ => ClauseType::Statement,
        };
        Ok(Clause { kind, verb, args, adjuncts, joined: Vec::new() })
    }

    /// The function of the recipient: by the pattern of the verb in the lexicon.
    fn recipient_function(&self, lemma: &str, has_other_noun: bool, other_is_pronoun: bool, asked: bool) -> Function {
        if asked {
            return Function::Prep(Prep::To);
        }
        let patterns = valency(lemma).map(|v| v.patterns).unwrap_or(&[]);
        if patterns.iter().any(|p| p.comps == [Comp::Np] && p.roles == [Role::Recipient]) {
            return Function::Object;
        }
        let double = patterns.iter().any(|p| p.comps == [Comp::Np, Comp::Np2] && p.roles.first() == Some(&Role::Recipient));
        if double && !has_other_noun {
            Function::Object
        } else if double && !other_is_pronoun {
            Function::SecondObject
        } else {
            Function::Prep(Prep::To)
        }
    }

    /// A quality of the subject, as a complement.
    fn quality(&self, id: NodeId, feel: bool, definite: bool) -> Result<Option<Arg>, Gap> {
        match self.node(id) {
            Some(Node::En(Ent::Asked)) => Ok(Some(placeholder())),
            Some(Node::En(Ent::Unknown)) | Some(Node::Nx { .. }) => Ok(None),
            // "The inn is The Ember Plow.": what a place is called.
            Some(Node::En(Ent::Name(k))) => {
                let name = self.m.names.get(*k as usize).ok_or(Gap::Unsupported("a name that the message does not carry"))?;
                Ok(Some(Arg::Noun(NounGroup {
                    det: Det::None,
                    adjectives: Vec::new(),
                    head: NounHead::Name(name.clone()),
                    number: Number::Singular,
                    quantity: None,
                    of: None,
                    relative: None,
                })))
            }
            Some(Node::En(Ent::Desc { concept, count, qualities, of, given })) => {
                if feel && legend::name_of(*concept) == "Good" {
                    return Ok(Some(Arg::Adj("well")));
                }
                if let Some(w) = adjective(*concept) {
                    return Ok(Some(Arg::Adj(w)));
                }
                if noun_lemma(*concept, false).is_some() {
                    let mut g = self.desc(*concept, *count, qualities, *of, *given, 0)?;
                    if definite {
                        g.det = Det::The;
                    }
                    return Ok(Some(Arg::Noun(g)));
                }
                Err(Gap::NoWord(*concept))
            }
            _ => Err(Gap::Unsupported("a quality that is not a description")),
        }
    }

    /// The verb group from the attributes of the event and the act.
    fn verb_group(
        &self,
        lemma: &'static str,
        attrs: &crate::mcl::Attrs,
        negative: bool,
        shape: &Shape,
        command: bool,
    ) -> Result<VerbGroup, Gap> {
        if command {
            return Ok(VerbGroup {
                lemma,
                tense: Tense::Present,
                perfect: false,
                progressive: false,
                passive: false,
                modal: None,
                negative,
            });
        }
        let given = attrs.tense.map(|(t, _)| t);
        let mut tense = match given {
            Some(MTense::Past) => Tense::Past,
            Some(MTense::Future) => Tense::Future,
            Some(MTense::Now) | None => Tense::Present,
        };
        if shape.future && tense == Tense::Present {
            tense = Tense::Future;
        }
        let modal = match attrs.modality {
            Modality::None => shape.modal.clone(),
            Modality::May => Some(Modal::May),
            Modality::Can => Some(Modal::Can),
            Modality::Must => Some(Modal::Must),
            Modality::Should => Some(Modal::Should),
            Modality::Intend => {
                if tense == Tense::Present {
                    tense = Tense::Future;
                }
                None
            }
        };
        let mut perfect = false;
        if modal.is_some() {
            match (tense.clone(), modal.clone()) {
                (Tense::Future, _) => tense = Tense::Present,
                (Tense::Past, Some(Modal::Should | Modal::Must | Modal::May)) => {
                    tense = Tense::Present;
                    perfect = true;
                }
                _ => {}
            }
        }
        let progressive = matches!(attrs.aspect, Some(Aspect::Ongoing | Aspect::DoneOngoing));
        // a done event in the present is the present perfect; in the past it is the simple past, by the convention of
        // the worked lines ("I arrived here in the morning." is past and done), so the plain past perfect has no form
        // yet; done and ongoing is the perfect in both ("I had been waiting.", 6L1)
        if attrs.aspect == Some(Aspect::DoneOngoing) || (attrs.aspect == Some(Aspect::Done) && tense != Tense::Past) {
            perfect = true;
        }
        Ok(VerbGroup { lemma, tense, perfect, progressive, passive: false, modal, negative })
    }
}

/// Whether the quality of a clause is a person or a trade: "the mayor".
fn who_is_asked(b: &B, quality: Option<NodeId>) -> bool {
    match quality.and_then(|q| b.node(q)) {
        Some(Node::En(Ent::Desc { concept, .. })) => {
            matches!(legend::get(*concept).map(|e| e.class), Some(legend::Class::Person | legend::Class::Trade))
        }
        _ => false,
    }
}

/// The pronoun of a tag for the subject node of an event (6L1, the tag question): "I", "you", "he", "she", "it", "they".
fn tag_pronoun(b: &B, id: NodeId) -> Result<&'static str, Gap> {
    let sex = |e: &Ent| match (b.who.sex)(e) {
        Some(true) => Ok("he"),
        Some(false) => Ok("she"),
        None => Err(Gap::Unsupported("a tag for a person of unknown sex")),
    };
    match b.node(id) {
        Some(Node::En(Ent::Speaker)) => Ok("I"),
        Some(Node::En(Ent::Addressee)) => Ok("you"),
        Some(Node::En(e @ (Ent::Person(_) | Ent::Record(_) | Ent::Name(_)))) => sex(e),
        Some(Node::En(Ent::Place(_) | Ent::Thing(_))) => Ok("it"),
        Some(Node::En(Ent::Desc { concept, count, .. })) => {
            if count.is_some_and(|n| n > 1) {
                Ok("they")
            } else if matches!(legend::get(*concept).map(|e| e.class), Some(legend::Class::Person | legend::Class::Trade)) {
                Err(Gap::Unsupported("a tag for a person by description"))
            } else {
                Ok("it")
            }
        }
        _ => Err(Gap::Unsupported("a tag for a subject that is not an entity")),
    }
}

/// "The bridge was built last year, wasn't it?" (6L1, row "tag question with a past passive"): the statement, then the
/// auxiliary of its verb group, negated when the statement is positive and the other way round, and the subject's
/// pronoun. An `AskIf` with the certainty `Guess` (the decision table says `Likely`, which the legend does not have).
fn tag_question(b: &B, p: &Prop, style: Style) -> Result<String, Gap> {
    let clause = b.clause(p.id, p.negated, &assert_shape()?)?;
    let Some(Node::Ev { concept, roles, .. }) = b.node(p.id) else {
        return Err(Gap::Unsupported("a tag for something that is not an event"));
    };
    // the subject of a passive (an agent nobody names) is what is done to: "The bridge was built, wasn't it?"
    let passive = roles.iter().any(|(r, id)| *r == Role::Agent && matches!(b.node(*id), Some(Node::En(Ent::Unknown))));
    let role = if matches!(legend::name_of(*concept), "Be" | "Cost") {
        Role::Theme
    } else if passive {
        if roles.iter().any(|(r, _)| *r == Role::Patient) { Role::Patient } else { Role::Theme }
    } else {
        Role::Agent
    };
    let Some((_, subject)) = roles.iter().find(|(r, _)| *r == role) else {
        return Err(Gap::Unsupported("a tag for an event with no subject"));
    };
    let pron = tag_pronoun(b, *subject)?;
    let v = &clause.verb;
    let first = pron == "I";
    let third = matches!(pron, "he" | "she" | "it");
    let past = v.tense == Tense::Past;
    // the auxiliary and whether it takes "not" as it is
    let aux: String = if let Some(m) = &v.modal {
        match m {
            Modal::Can => "can",
            Modal::Could => "could",
            Modal::Must => "must",
            Modal::Should => "should",
            Modal::Would => "would",
            Modal::May | Modal::Might => return Err(Gap::Unsupported("a tag after may or might")),
        }
        .to_string()
    } else if v.tense == Tense::Future {
        "will".to_string()
    } else if v.passive || v.progressive || v.lemma == "be" {
        match (past, first, third, pron) {
            (true, true, _, _) | (true, _, true, _) => "was",
            (true, ..) => "were",
            (false, true, _, _) => "am",
            (false, _, true, _) => "is",
            _ => "are",
        }
        .to_string()
    } else if v.perfect {
        if past { "had" } else if third { "has" } else { "have" }.to_string()
    } else if past {
        "did".to_string()
    } else if third {
        "does".to_string()
    } else {
        "do".to_string()
    };
    let negate = !v.negative;
    let tag = match (negate, style.contract) {
        (false, _) => format!("{aux} {pron}"),
        (true, true) => match aux.as_str() {
            "will" => format!("won't {pron}"),
            "can" => format!("can't {pron}"),
            "am" => format!("aren't {pron}"),
            a => format!("{a}n't {pron}"),
        },
        (true, false) => format!("{aux} {pron} not"),
    };
    let mut words = clause_words(&clause).map_err(Gap::Unsupported)?;
    if let Some(last) = words.last_mut() {
        last.push(',');
    }
    words.push(format!("{tag}?"));
    Ok(sentence_text(&words.join(" "), style.contract))
}
