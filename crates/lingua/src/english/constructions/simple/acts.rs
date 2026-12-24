//! The wording of the plain acts: assertions, requests, offers, indirect questions and the greeting.

use super::*;
use super::super::{
    FORMULA_GOODBYE, FORMULA_GOOD_DAY, FORMULA_GOOD_EVENING, FORMULA_GOOD_MORNING, FORMULA_GOOD_NIGHT, FORMULA_HELLO,
    FORMULA_NICE_TO_MEET, SAY_DONT_KNOW, SAY_DONT_KNOW_FULL, SAY_NOBODY_SAYS, SAY_NOBODY_SAYS_POLITE, SAY_NOTHING_MUCH,
    SAY_NOTHING_MUCH_POLITE, SAY_OH_CLAUSE, SAY_ONLY_HAVE, SAY_WELCOME_TO, SAY_WHICH_ITEM,
};

/// A refused purchase can give the available count with the item left implicit.
pub(super) fn stock_limit(m: &Message) -> Option<u32> {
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

pub(super) fn nothing_much(m: &Message) -> bool {
    m.act == Act::Assert && m.certainty == Certainty::Sure && m.source == Source::None && m.nodes.len() == 1 && matches!(m.nodes[0], Node::En(Ent::Unknown))
}

/// "Nobody says much about you.": a sure assertion of a saying with nobody as its agent and the addressee as its topic, the answer
/// to "What do people say about me?" when nothing is held (`town::answers::people`).
pub(super) fn nobody_says(m: &Message) -> bool {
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
pub(in super::super) fn construct(m: &Message, who: &Who, style: Style, reg: Register) -> Result<Vec<Piece>, Gap> {
    if joined::applies(m) {
        return joined::construct(m, who, style);
    }
    let shape = shapes().into_iter().find(|s| s.act == m.act).ok_or(Gap::NoConstruction(m.act))?;
    if m.act == Act::Assert && m.certainty == Certainty::DontKnow && matches!(m.nodes.first(), Some(Node::En(Ent::Unknown))) {
        let text = if style.contract && reg != Register::Curt { SAY_DONT_KNOW } else { SAY_DONT_KNOW_FULL };
        return Ok(vec![Piece::Text(text.to_string())]);
    }
    if let Some(n) = stock_limit(m) {
        return Ok(vec![Piece::Text(SAY_ONLY_HAVE.replace("{count}", &crate::english::lexicon::say_number(n).to_string()))]);
    }
    if nobody_says(m) {
        let text = if reg == Register::Polite { SAY_NOBODY_SAYS_POLITE } else { SAY_NOBODY_SAYS };
        return Ok(vec![Piece::Text(text.to_string())]);
    }
    // A greeting that names a place welcomes to it.
    if let (Act::Greet, Some(Node::En(Ent::Name(k)))) = (m.act, m.nodes.first()) {
        if let Some(place) = m.names.get(usize::from(*k)) {
            return Ok(vec![Piece::Text(SAY_WELCOME_TO.replace("{place}", place))]);
        }
    }
    // A question back that carries the thing it is about.
    if let (Act::Clarify, [Node::En(Ent::Desc { concept, .. })]) = (m.act, m.nodes.as_slice()) {
        if *concept == crate::concepts::Concept::Thing.mcl() {
            return Ok(vec![Piece::Text(SAY_WHICH_ITEM.to_string())]);
        }
        // "Which place do you mean?": one of a kind, by the kind's own word
        if let Some(word) = super::noun_lemma(*concept, false) {
            return Ok(vec![Piece::Text(format!("Which {word} do you mean?"))]);
        }
    }
    if nothing_much(m) {
        let text = if reg == Register::Polite { SAY_NOTHING_MUCH_POLITE } else { SAY_NOTHING_MUCH };
        return Ok(vec![Piece::Text(text.to_string())]);
    }
    if let Some(set) = super::super::voice::current() {
        if let Some(piece) = super::super::voice::bare(m, reg, &set) {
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
    if super::super::voice::current().is_some() {
        if let Some(text) = need_to(&b, &p, style)? {
            return Ok(vec![Piece::Text(text)]);
        }
        if m.act == Act::Exclaim {
            let c = b.clause(p.id, p.negated, &assert_shape()?)?;
            let t = crate::english::compose::compose(&c, style).map_err(Gap::Unsupported)?;
            let t = t.trim_end_matches('.');
            let t = if t.starts_with("I ") || t.starts_with("I'") { t.to_string() } else { lower_first(t) };
            return Ok(vec![Piece::Text(SAY_OH_CLAUSE.replace("{clause}", &t))]);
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
pub(super) fn need_to(b: &B, p: &Prop, style: Style) -> Result<Option<String>, Gap> {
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

/// The proposition of the root, if there is one; more than one, or an attitude, is a gap.
pub(super) fn proposition(m: &Message) -> Result<Option<Prop>, Gap> {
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
pub(in super::super) fn check_certainty(m: &Message, shape: &Shape) -> Result<(), Gap> {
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
pub(super) fn denies_knowing(m: &Message) -> bool {
    let Some(Node::Op { op: Op::Not, args }) = m.nodes.first() else { return false };
    match args.first().and_then(|a| m.nodes.get(a.0 as usize)) {
        Some(Node::Op { op: Op::Knows, args }) => {
            matches!(args.first().and_then(|h| m.nodes.get(h.0 as usize)), Some(Node::En(e)) if *e == m.speaker || *e == Ent::Speaker)
        }
        _ => false,
    }
}

/// The shape of an assertion: the act's own, a statement with no modal or negation of its own.
pub(super) fn assert_shape() -> Result<Shape, Gap> {
    shapes().into_iter().find(|s| s.act == Act::Assert).ok_or(Gap::NoConstruction(Act::Assert))
}

/// The first letter of a word, made lower case.
pub(super) fn lower_first(s: &str) -> String {
    let mut cs = s.chars();
    match cs.next() {
        Some(c0) => c0.to_lowercase().chain(cs).collect(),
        None => String::new(),
    }
}

/// The words of a clause as the slot of a template: the first letter lower case, since a word
/// comes before it, unless the clause begins with "I" or with a name.
pub(super) fn slot(c: &Clause) -> Result<String, Gap> {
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
pub(super) fn told_by(b: &B, e: &Ent) -> Option<String> {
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
pub(super) fn source_wording(b: &B) -> Option<(&'static str, &'static str, String)> {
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
pub(super) fn hedge_register(reg: Register) -> Register {
    if reg == Register::Plain && super::super::voice::current().is_some_and(|s| s.idiom.hedge == 1) {
        Register::Polite
    } else {
        reg
    }
}

pub(super) fn asserted(b: &B, p: &Prop, style: Style, reg: Register) -> Result<Option<String>, Gap> {
    if b.m.act != Act::Assert {
        return Ok(None);
    }
    // one does not think that one knows
    if b.m.certainty == Certainty::Think && matches!(b.node(p.id), Some(Node::Ev { concept, roles, .. }) if legend::name_of(*concept) == "Know"
        && roles.iter().any(|(r, n)| *r == Role::Agent && matches!(b.node(*n), Some(Node::En(Ent::Speaker))))) {
        return Ok(None);
    }
    let source = source_wording(b);
    let certainty = b.m.certainty;
    let (hedge, tail) = match (&source, certainty) {
        (_, Certainty::Sure) => (None, None),
        (Some(("inferred" | "rumour", _, _)), _) => (None, None),
        (Some(_), Certainty::Heard) => (None, None),
        (Some(_), c) => (None, template("tail", c.name(), reg)),
        (None, c) => (template("certainty", c.name(), if c == Certainty::Think { hedge_register(reg) } else { reg }), None),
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
pub(super) fn formula_piece(act: Act, plain: &'static str, reg: Register, style: Style) -> Piece {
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
pub(super) fn request_or_offer(b: &B, p: &Prop, style: Style, reg: Register) -> Result<Option<String>, Gap> {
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
pub(super) fn indirect_question(b: &B, p: &Prop, style: Style, reg: Register) -> Result<Option<String>, Gap> {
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
            and: None,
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
pub(super) fn greeting(m: &Message, has_event: bool) -> &'static str {
    let part = match m.nodes.first() {
        Some(Node::En(Ent::Desc { concept, .. })) => legend::name_of(*concept),
        _ => "",
    };
    match (m.act, part) {
        (Act::Greet, _) if has_event => FORMULA_NICE_TO_MEET,
        (Act::Greet, "Morning") => FORMULA_GOOD_MORNING,
        (Act::Greet, "Day") => FORMULA_GOOD_DAY,
        (Act::Greet | Act::Farewell, "Evening") => FORMULA_GOOD_EVENING,
        (Act::Greet | Act::Farewell, "Night") => FORMULA_GOOD_NIGHT,
        (Act::Farewell, _) => FORMULA_GOODBYE,
        _ => FORMULA_HELLO,
    }
}
