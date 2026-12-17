//! Joined and embedded propositions (packet 4L8, docs/lingua.md sections 7.2 and 7.4): a message
//! whose root is an operator over propositions. [`applies`] says which messages these are; the
//! messages of one proposition are in [`super::simple`].
//!
//! How each is written:
//! * And, Or over two propositions: a plan join (`Join::And`, `Join::Or`), which compose writes: a comma
//!   before the conjunction only when the second clause has its own subject and the first is longer
//!   than four words. Over three or four, written here as words with commas and a final conjunction:
//!   "I have bread, I have flour, and I have an axe."
//! * Because, SoThat, Before, After, While: the main clause first, then the subordinate clause joined
//!   by its word (`Join::Sub`). These are plan joins, which compose writes.
//! * If, in its three kinds: the if clause first, then a comma, then the main clause. compose writes
//!   joined clauses after the main clause only, so a fronted clause is written here as words.
//!   The tense comes from the kind, not from the tense the nodes give (the table is [`set_tenses`]):
//!   open, the if clause present and the main clause "will" (or the main clause's own modal, present);
//!   unlikely, the if clause past and the main clause "would"; counterfactual, the if clause past
//!   perfect and the main clause "would have".
//! * Says, Believes, Knows: the holder as subject and the proposition as a "that" clause, a plan
//!   embedding that order.rs writes. Report is the act that reports what a source said, so its
//!   reporting verb is past and the reported clause goes back one step ([`backshift`]).
//! * Wants: "She wants to go." when the holder is the agent of the event, else "She wants you to go.".
//!   order.rs does not write the infinitive, so it is written here as words.
//! * Not over a subordinate clause or an attitude negates the main or the reporting clause ("The
//!   bakery is not open because the baker is ill."). Not over a list or a condition is not written.
//!
//! The act's shape (its lead formula, modal, future and negation) applies to the main clause, or to
//! the reporting clause; the propositions inside take the statement's shape. Only acts whose shape is
//! a statement are written here; a question or a command over two propositions is not.
//!
//! Not here: a proposition inside another operator's proposition (a joined clause inside a list), an
//! event that asks for a role, and a negated event that is wanted.

use super::simple::{check_certainty, Got, B};
use super::{shapes, Gap, Kind, Piece, Shape, Who};
use crate::english::compose::{contract, Style};
use crate::english::order::clause_words;
use crate::english::plan::{
    Arg, Case, Clause, ClauseType, Det, Embed, Function, Join, Modal, NounGroup, NounHead, Number, Person, Pronoun,
    Tense, VerbGroup,
};
use crate::mcl::legend;
use crate::mcl::{Act, Aspect, Ent, IfKind, Message, Node, NodeId, Op, Role};

/// Whether the message is one of these: its root is an operator over propositions, or a negation of one.
pub(super) fn applies(m: &Message) -> bool {
    root(m).is_ok()
}

/// The pieces of a message whose root is an operator over propositions.
pub(super) fn construct(m: &Message, who: &Who, style: Style) -> Result<Vec<Piece>, Gap> {
    let shape = shapes().into_iter().find(|s| s.act == m.act).ok_or(Gap::NoConstruction(m.act))?;
    match shape.kind {
        Kind::Statement => {}
        Kind::Formula => return Err(Gap::Unsupported("a formula act over two propositions")),
        Kind::YesNo | Kind::Wh | Kind::Command => {
            return Err(Gap::Unsupported("a question or a command over two propositions (not written yet)"))
        }
    }
    check_certainty(m, &shape)?;
    let b = B { m, who };
    let (op, args, neg) = root(m)?;
    let body = match op {
        Op::And | Op::Or => {
            let (word, text) = if op == Op::And { (Join::And, "and") } else { (Join::Or, "or") };
            if args.len() == 2 {
                Piece::Clause(pair(&b, &args, word, &shape, neg)?)
            } else {
                Piece::Text(sentence(&listed(&b, &args, text, &shape, neg, style)?))
            }
        }
        Op::If(kind) => Piece::Text(sentence(&conditional(&b, &args, kind, &shape, neg, style)?)),
        Op::Because => Piece::Clause(subordinate(&b, &args, "because", &shape, neg)?),
        Op::SoThat => Piece::Clause(subordinate(&b, &args, "so that", &shape, neg)?),
        Op::Before => Piece::Clause(subordinate(&b, &args, "before", &shape, neg)?),
        Op::After => Piece::Clause(subordinate(&b, &args, "after", &shape, neg)?),
        Op::While => Piece::Clause(subordinate(&b, &args, "while", &shape, neg)?),
        Op::Says | Op::Believes | Op::Knows => Piece::Clause(attitude(&b, op, &args, &shape, neg)?),
        Op::Wants => Piece::Text(sentence(&wants(&b, &args, &shape, neg, style)?)),
        Op::Not => return Err(Gap::Unsupported("a negation of a negation")),
        Op::AsksWhether => Piece::Clause(wonders(&b, &args, &shape, neg)?),
        Op::Although => Piece::Text(sentence(&although(&b, &args, &shape, neg, style)?)),
        Op::InCase => Piece::Clause(subordinate(&b, &args, "in case", &shape, neg)?),
        Op::AsIf => Piece::Text(sentence(&as_if(&b, &args, &shape, neg, style)?)),
        Op::Result => Piece::Text(sentence(&result(&b, &args, &shape, neg, style)?)),
        Op::Wishes => Piece::Clause(wishes(&b, &args, &shape, neg)?),
        Op::Causes => Piece::Text(sentence(&causes(&b, &args, neg, style)?)),
        Op::Rel => return Err(Gap::Unsupported("a relative clause (not written yet)")),
        Op::AsksFor(_) => return Err(Gap::Unsupported("a question about a proposition (not written yet)")),
    };
    let mut out = Vec::new();
    if !shape.lead.is_empty() {
        out.push(Piece::Formula(shape.lead));
    }
    out.push(body);
    Ok(out)
}

/// The operator at the root and its arguments, and whether a `Not` stands over it.
fn root(m: &Message) -> Result<(Op, Vec<NodeId>, bool), Gap> {
    let Some(Node::Op { op, args }) = m.nodes.first() else {
        return Err(Gap::Unsupported("the root is not an operator"));
    };
    if *op != Op::Not {
        return Ok((*op, args.clone(), false));
    }
    match args.first().and_then(|a| m.nodes.get(a.0 as usize)) {
        Some(Node::Op { op: inner, args: inner_args }) if *inner != Op::Not => Ok((*inner, inner_args.clone(), true)),
        _ => Err(Gap::Unsupported("a negation of something that is not an operator")),
    }
}

/// A proposition of an argument: an event, or a negation of one (the event's id, and whether negated).
fn prop(m: &Message, id: NodeId) -> Result<(NodeId, bool), Gap> {
    match m.nodes.get(id.0 as usize) {
        Some(Node::Ev { .. }) => Ok((id, false)),
        Some(Node::Op { op: Op::Not, args }) => match args.first() {
            Some(a) if matches!(m.nodes.get(a.0 as usize), Some(Node::Ev { .. })) => Ok((*a, true)),
            _ => Err(Gap::Unsupported("a negation of something that is not an event")),
        },
        Some(Node::Op { .. }) => Err(Gap::Unsupported("a proposition under an operator that is not written yet")),
        Some(Node::Nx { .. }) => Err(Gap::Unsupported("a part not understood")),
        _ => Err(Gap::Unsupported("a proposition that is not an event")),
    }
}

/// The shape of a statement, which the propositions inside a joined message take.
fn statement_shape() -> Result<Shape, Gap> {
    shapes().into_iter().find(|s| s.act == Act::Assert).ok_or(Gap::NoConstruction(Act::Assert))
}

/// The words of a clause as they stand in a sentence: its order, then contractions where the style
/// asks, then a capital "I".
fn segment(c: &Clause, style: Style) -> Result<Vec<String>, Gap> {
    segment_with(c, style, false)
}

/// As [`segment`]; with `subjunctive`, the past of "be" is "were" for every subject ("If I were
/// ready"), which the verb group does not write.
fn segment_with(c: &Clause, style: Style, subjunctive: bool) -> Result<Vec<String>, Gap> {
    c.check().map_err(Gap::Unsupported)?;
    let mut words = clause_words(c).map_err(Gap::Unsupported)?;
    if subjunctive {
        for w in &mut words {
            if w == "was" {
                *w = "were".to_string();
            }
        }
    }
    Ok(finish(words, style))
}

/// Contractions where the style asks, and a capital "I" (as compose does for each clause).
fn finish(words: Vec<String>, style: Style) -> Vec<String> {
    let words = if style.contract { contract(&words) } else { words };
    words.into_iter().map(capital_i).collect()
}

/// A sentence of words: the first letter capital, a full stop at the end.
fn sentence(words: &[String]) -> String {
    capitalise(&format!("{}.", words.join(" ")))
}

/// "I" is always a capital, alone or at the start of a contraction ("i'm").
fn capital_i(w: String) -> String {
    if w == "i" {
        "I".to_string()
    } else if let Some(rest) = w.strip_prefix("i'") {
        format!("I'{rest}")
    } else {
        w
    }
}

/// The first letter of the text, made capital.
fn capitalise(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// A noun group of one word, as the simple constructions write "someone" for an unknown agent.
fn word_noun(lemma: &'static str) -> Arg {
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

/// A holder, or the subject of a wanted event, as a noun group or pronoun in the case. A record of
/// unknown sex is "they" (a holder is a person, and "it" would name a thing); a name, a pronoun or
/// a noun group is as the simple constructions write it; an unknown entity is "someone".
fn who_arg(b: &B, id: NodeId, case: Case) -> Result<Arg, Gap> {
    match b.m.nodes.get(id.0 as usize) {
        Some(Node::En(e @ Ent::Record(_))) if (b.who.sex)(e).is_none() => Ok(Arg::Noun(NounGroup {
            det: Det::None,
            adjectives: Vec::new(),
            head: NounHead::Pronoun(Pronoun { person: Person::Third, number: Number::Plural, case, sex: None }),
            number: Number::Singular,
            quantity: None,
            of: None,
            relative: None,
        })),
        Some(Node::En(_)) => match b.got(id, case, 0)? {
            Got::Arg(a) => Ok(a),
            Got::Skip => Ok(word_noun("someone")),
            Got::Asked => Err(Gap::Unsupported("a question about who or what is meant (not written yet)")),
        },
        _ => Err(Gap::Unsupported("the holder or the wanted subject is not an entity")),
    }
}

/// Two propositions joined by And or Or: a plan join, which compose writes (its comma rule: a comma
/// before the conjunction when the second clause has its own subject and the first is longer than four words).
fn pair(b: &B, args: &[NodeId], word: Join, shape: &Shape, neg: bool) -> Result<Clause, Gap> {
    if neg {
        return Err(Gap::Unsupported("a negation of a list of propositions (not written yet)"));
    }
    let [first, second] = args else {
        return Err(Gap::Unsupported("a pair with no second proposition"));
    };
    let (fid, fneg) = prop(b.m, *first)?;
    let (sid, sneg) = prop(b.m, *second)?;
    let mut c = b.clause(fid, fneg, shape)?;
    let next = b.clause(sid, sneg, shape)?;
    c.joined.push((word, next));
    Ok(c)
}

/// A list of three or four propositions joined by And or Or, as words: a comma between every pair,
/// and a comma before the final conjunction ("I have bread, I have flour, and I have an axe."). The
/// words come with their commas already on them.
fn listed(
    b: &B,
    args: &[NodeId],
    word: &'static str,
    shape: &Shape,
    neg: bool,
    style: Style,
) -> Result<Vec<String>, Gap> {
    if neg {
        return Err(Gap::Unsupported("a negation of a list of propositions (not written yet)"));
    }
    let n = args.len();
    if !(3..=4).contains(&n) {
        return Err(Gap::Unsupported("a list of more than four propositions"));
    }
    let mut out: Vec<String> = Vec::new();
    for (i, id) in args.iter().enumerate() {
        let (pid, pneg) = prop(b.m, *id)?;
        let c = b.clause(pid, pneg, shape)?;
        let seg = segment(&c, style)?;
        if i > 0 {
            if let Some(last) = out.last_mut() {
                last.push(',');
            }
            if i == n - 1 {
                out.push(word.to_string());
            }
        }
        out.extend(seg);
    }
    Ok(out)
}

/// The tenses of an if clause and its main clause, by the kind of the if (the tense of the nodes is
/// not used where it conflicts): open, the if clause present and the main "will" (or present with its
/// own modal); unlikely, the if clause past and the main "would"; counterfactual, the if clause past
/// perfect and the main "would have".
fn set_tenses(cond: &mut VerbGroup, main: &mut VerbGroup, kind: IfKind) {
    match kind {
        IfKind::Open => {
            cond.tense = Tense::Present;
            cond.perfect = false;
            main.tense = if main.modal.is_none() { Tense::Future } else { Tense::Present };
            main.perfect = false;
        }
        IfKind::Unlikely => {
            cond.tense = Tense::Past;
            cond.perfect = false;
            would(main, false);
        }
        IfKind::Counter => {
            cond.tense = Tense::Past;
            cond.perfect = true;
            // A consequence that holds now is the mixed conditional (packet 6L1): "If you had come, I would stay."
            let mixed = main.tense == Tense::Present && main.modal.is_none();
            would(main, !mixed);
        }
    }
}

/// The main clause of an unlikely or counterfactual if: "would", with "have" and a participle when perfect.
fn would(main: &mut VerbGroup, perfect: bool) {
    main.modal = Some(Modal::Would);
    main.tense = Tense::Present;
    main.perfect = perfect;
}

/// The words of an if: "If it comes, I will stay." The if clause, a comma, the main clause.
fn conditional(
    b: &B,
    args: &[NodeId],
    kind: IfKind,
    shape: &Shape,
    neg: bool,
    style: Style,
) -> Result<Vec<String>, Gap> {
    if neg {
        return Err(Gap::Unsupported("a negation of a condition (not written yet)"));
    }
    let [cond, main] = args else {
        return Err(Gap::Unsupported("a condition with no consequence"));
    };
    let (cid, cneg) = prop(b.m, *cond)?;
    let (mid, mneg) = prop(b.m, *main)?;
    let mut c = b.clause(cid, cneg, &statement_shape()?)?;
    let mut m = b.clause(mid, mneg, shape)?;
    set_tenses(&mut c.verb, &mut m.verb, kind);
    // "Unless it rains, we will start tomorrow." (6L1, row "unless"): an open if whose condition is negated is said with "unless" and the condition positive.
    let unless = kind == IfKind::Open && c.verb.negative && c.verb.modal.is_none();
    if unless {
        c.verb.negative = false;
    }
    // The unlikely if takes "were" for "be" (the subjunctive); the counterfactual's "had been" needs none.
    let subjunctive = kind == IfKind::Unlikely && c.verb.lemma == "be" && c.verb.modal.is_none();
    let mut words = vec![if unless { "unless" } else { "if" }.to_string()];
    words.extend(segment_with(&c, style, subjunctive)?);
    if let Some(last) = words.last_mut() {
        last.push(',');
    }
    words.extend(segment(&m, style)?);
    Ok(words)
}

/// A main clause and a subordinate clause joined by its word: "I eat bread before I go." The main
/// clause takes the act's shape; a negation over the whole negates the main clause.
fn subordinate(b: &B, args: &[NodeId], word: &'static str, shape: &Shape, neg: bool) -> Result<Clause, Gap> {
    let [main, sub] = args else {
        return Err(Gap::Unsupported("a subordinate clause with no second proposition"));
    };
    let (mid, mneg) = prop(b.m, *main)?;
    let (sid, sneg) = prop(b.m, *sub)?;
    if neg && mneg {
        return Err(Gap::Unsupported("two negations in one clause (not written yet)"));
    }
    let mut clause = b.clause(mid, neg || mneg, shape)?;
    let subclause = b.clause(sid, sneg, &statement_shape()?)?;
    clause.joined.push((Join::Sub(word), subclause));
    Ok(clause)
}

/// An attitude: the holder as subject, the proposition as a "that" clause. Report puts the reporting
/// verb in the past and backshifts the reported clause; a negation over the attitude negates it.
fn attitude(b: &B, op: Op, args: &[NodeId], shape: &Shape, neg: bool) -> Result<Clause, Gap> {
    let [holder, event] = args else {
        return Err(Gap::Unsupported("an attitude with no proposition"));
    };
    let lemma = match op {
        Op::Says => "say",
        Op::Believes => "believe",
        _ => "know",
    };
    let report = b.m.act == Act::Report;
    let verb = reporting_verb(lemma, report, shape, neg);
    // "I don't know where the smith is.": what is known is the answer to a question about one role.
    if let Some(Node::Op { op: Op::AsksFor(role), args: ask }) = b.m.nodes.get(event.0 as usize) {
        let inner = embedded_question(b, *role, ask)?;
        return Ok(Clause {
            kind: ClauseType::Statement,
            verb,
            args: vec![
                (Function::Subject, who_arg(b, *holder, Case::Subject)?),
                (Function::Object, Arg::Clause(Box::new(inner), Embed::Wh(*role))),
            ],
            adjuncts: Vec::new(),
            joined: Vec::new(),
        });
    }
    let (pid, pneg) = prop(b.m, *event)?;
    if report && is_habit(b.m, pid) {
        return Err(Gap::Unsupported("a habit reported in the past: the backshift of a habit is not written yet"));
    }
    let mut inner = b.clause(pid, pneg, &statement_shape()?)?;
    // "I was told that the inn serves hot meals." (6L1, row "passive reporting with told"): a report of what someone
    // nobody names said is told to the speaker, in the passive, and the told clause keeps its own tense
    let told = report && op == Op::Says && !neg && matches!(b.m.nodes.get(holder.0 as usize), Some(Node::En(Ent::Unknown)));
    if told {
        let me = Arg::Noun(NounGroup {
            det: Det::None,
            adjectives: Vec::new(),
            head: NounHead::Pronoun(Pronoun { person: Person::First, number: Number::Singular, case: Case::Subject, sex: None }),
            number: Number::Singular,
            quantity: None,
            of: None,
            relative: None,
        });
        return Ok(Clause {
            kind: ClauseType::Statement,
            verb: VerbGroup { lemma: "tell", tense: Tense::Past, perfect: false, progressive: false, passive: true, modal: None, negative: false },
            args: vec![(Function::Subject, me), (Function::Object, Arg::Clause(Box::new(inner), Embed::That))],
            adjuncts: Vec::new(),
            joined: Vec::new(),
        });
    }
    if report {
        backshift(&mut inner.verb);
    }
    Ok(Clause {
        kind: ClauseType::Statement,
        verb,
        args: vec![
            (Function::Subject, who_arg(b, *holder, Case::Subject)?),
            (Function::Object, Arg::Clause(Box::new(inner), Embed::That)),
        ],
        adjuncts: Vec::new(),
        joined: Vec::new(),
    })
}

/// "I wonder whether the shop is open.": the holder wonders, the proposition is a "whether" clause.
fn wonders(b: &B, args: &[NodeId], shape: &Shape, neg: bool) -> Result<Clause, Gap> {
    let [holder, event] = args else {
        return Err(Gap::Unsupported("a wondering with no proposition"));
    };
    let (pid, pneg) = prop(b.m, *event)?;
    let verb = reporting_verb("wonder", false, shape, neg);
    let mut inner = b.clause(pid, pneg, &statement_shape()?)?;
    inner.kind = ClauseType::Statement;
    Ok(Clause {
        kind: ClauseType::Statement,
        verb,
        args: vec![
            (Function::Subject, who_arg(b, *holder, Case::Subject)?),
            (Function::Object, Arg::Clause(Box::new(inner), Embed::Whether)),
        ],
        adjuncts: Vec::new(),
        joined: Vec::new(),
    })
}

/// The clause of a question about one role of an event ("where the smith is"): the event with that
/// role asked, in the order of a wh-question.
fn embedded_question(b: &B, role: Role, ask: &[NodeId]) -> Result<Clause, Gap> {
    let [_, ev] = ask else {
        return Err(Gap::Unsupported("a question with no event"));
    };
    let mut m = b.m.clone();
    match m.nodes.get_mut(ev.0 as usize) {
        Some(Node::Ev { roles, .. }) => match roles.iter().find(|(r, _)| *r == role).map(|(_, n)| n.0 as usize) {
            Some(n) if matches!(m.nodes.get(n), Some(Node::En(Ent::Unknown | Ent::Asked))) => m.nodes[n] = Node::En(Ent::Asked),
            _ => return Err(Gap::Unsupported("a question about a role that is not open")),
        },
        _ => return Err(Gap::Unsupported("a question about something that is not an event")),
    }
    let wh = shapes().into_iter().find(|s| s.act == Act::AskWh).ok_or(Gap::NoConstruction(Act::AskWh))?;
    B { m: &m, who: b.who }.clause(*ev, false, &wh)
}

/// Wants: the holder as subject, "wants", and the event as an infinitive ("to go"), with the agent of
/// the event as the object ("you to go") unless the holder is that agent.
fn wants(b: &B, args: &[NodeId], shape: &Shape, neg: bool, style: Style) -> Result<Vec<String>, Gap> {
    let [holder, event] = args else {
        return Err(Gap::Unsupported("a wanting with no event"));
    };
    let (pid, pneg) = prop(b.m, *event)?;
    // The subject of the event: its agent, or for "be" and "cost" its theme. Unless it is the holder
    // it is the object of "want": "I want the bread to be ready", "She wants you to go".
    let subject = match b.m.nodes.get(pid.0 as usize) {
        Some(Node::Ev { concept, roles, .. }) => {
            let role = if matches!(legend::name_of(*concept), "Be" | "Cost") { Role::Theme } else { Role::Agent };
            roles.iter().find(|(r, _)| *r == role).map(|(_, n)| *n)
        }
        _ => None,
    };
    let mut inner = b.clause(pid, pneg, &statement_shape()?)?;
    if inner.verb.modal.is_some() {
        return Err(Gap::Unsupported("a modal in an event that is wanted (not written yet)"));
    }
    if inner.verb.negative {
        return Err(Gap::Unsupported("a negated event that is wanted (not written yet)"));
    }
    // The infinitive: the base form of the verb with its complements, and no subject.
    inner.args.retain(|(f, _)| *f != Function::Subject);
    inner.kind = ClauseType::Command;
    inner.verb.tense = Tense::Present;
    let infinitive = clause_words(&inner).map_err(Gap::Unsupported)?;

    let mut outer_args = vec![(Function::Subject, who_arg(b, *holder, Case::Subject)?)];
    if let Some(s) = subject {
        let same = matches!(
            (b.m.nodes.get(holder.0 as usize), b.m.nodes.get(s.0 as usize)),
            (Some(Node::En(x)), Some(Node::En(y))) if x == y
        );
        if !same {
            outer_args.push((Function::Object, who_arg(b, s, Case::Object)?));
        }
    }
    let report = b.m.act == Act::Report;
    let verb = reporting_verb("want", report, shape, neg);
    let outer = Clause { kind: ClauseType::Statement, verb, args: outer_args, adjuncts: Vec::new(), joined: Vec::new() };
    outer.check().map_err(Gap::Unsupported)?;
    let mut words = clause_words(&outer).map_err(Gap::Unsupported)?;
    words.push("to".to_string());
    words.extend(infinitive);
    Ok(finish(words, style))
}

/// The verb of the attitude's main clause: past for a report, the act's modal, future and negation.
fn reporting_verb(lemma: &'static str, report: bool, shape: &Shape, neg: bool) -> VerbGroup {
    let mut verb = VerbGroup {
        lemma,
        tense: if report { Tense::Past } else { Tense::Present },
        perfect: false,
        progressive: false,
        passive: false,
        modal: shape.modal.clone(),
        negative: neg || shape.negate,
    };
    if shape.future && verb.modal.is_none() {
        verb.tense = Tense::Future;
    }
    verb
}

/// Whether an event is a habit ("serves" as a habit of the inn): a habit reported in the past would
/// need a tense the nodes do not give ("sold" would say one occasion).
fn is_habit(m: &Message, id: NodeId) -> bool {
    matches!(m.nodes.get(id.0 as usize), Some(Node::Ev { attrs, .. }) if attrs.aspect == Some(Aspect::Habit))
}

/// Reported speech goes back one step: "can" to "could", "may" to "might", "will" to "would", a
/// present to a past, a present perfect to a past perfect. A simple past stays as it is ("Ilse said Bran
/// took the loaf.", as speech has it; 6L9): the past perfect is not needed to place it before the saying.
fn backshift(v: &mut VerbGroup) {
    match v.modal {
        Some(Modal::Can) => v.modal = Some(Modal::Could),
        Some(Modal::May) => v.modal = Some(Modal::Might),
        Some(_) => {}
        None => {
            if v.tense == Tense::Future {
                v.tense = Tense::Present;
                v.modal = Some(Modal::Would);
            } else if v.tense == Tense::Present {
                v.tense = Tense::Past;
            }
        }
    }
}

/// "Even though it is late, I will work." (6L1, row "although"; B2): the fact, a comma, the fact set against it.
fn although(b: &B, args: &[NodeId], shape: &Shape, neg: bool, style: Style) -> Result<Vec<String>, Gap> {
    if neg {
        return Err(Gap::Unsupported("a negation of a concession (not written yet)"));
    }
    let [fact, against] = args else {
        return Err(Gap::Unsupported("a concession with one side"));
    };
    let (fid, fneg) = prop(b.m, *fact)?;
    let (aid, aneg) = prop(b.m, *against)?;
    let c = b.clause(fid, fneg, &statement_shape()?)?;
    let m = b.clause(aid, aneg, shape)?;
    let mut words = vec!["even".to_string(), "though".to_string()];
    words.extend(segment(&c, style)?);
    if let Some(last) = words.last_mut() {
        last.push(',');
    }
    words.extend(segment(&m, style)?);
    Ok(words)
}

/// "He talks as if he knew the mayor." (row "as if"; B2): the event, "as if", the unreal comparison one step back.
fn as_if(b: &B, args: &[NodeId], shape: &Shape, neg: bool, style: Style) -> Result<Vec<String>, Gap> {
    if neg {
        return Err(Gap::Unsupported("a negation of a comparison (not written yet)"));
    }
    let [main, unreal] = args else {
        return Err(Gap::Unsupported("a comparison with one side"));
    };
    let (mid, mneg) = prop(b.m, *main)?;
    let (uid, uneg) = prop(b.m, *unreal)?;
    let m = b.clause(mid, mneg, shape)?;
    let mut u = b.clause(uid, uneg, &statement_shape()?)?;
    backshift(&mut u.verb);
    let mut words = segment(&m, style)?;
    words.extend(["as".to_string(), "if".to_string()]);
    words.extend(segment_with(&u, style, true)?);
    Ok(words)
}

/// "The road was so wet that we turned back." (row "so ... that"; B2): the cause clause with "so" before its
/// quality, then "that" and the result.
fn result(b: &B, args: &[NodeId], shape: &Shape, neg: bool, style: Style) -> Result<Vec<String>, Gap> {
    if neg {
        return Err(Gap::Unsupported("a negation of a result (not written yet)"));
    }
    let [cause, effect] = args else {
        return Err(Gap::Unsupported("a result with one side"));
    };
    let (cid, cneg) = prop(b.m, *cause)?;
    let (eid, eneg) = prop(b.m, *effect)?;
    let c = b.clause(cid, cneg, shape)?;
    let e = b.clause(eid, eneg, &statement_shape()?)?;
    let quality = c.args.iter().any(|(f, a)| *f == Function::Complement && matches!(a, Arg::Adj(_)))
        || c.args.iter().any(|(f, a)| *f == Function::Complement && matches!(a, Arg::Noun(n) if matches!(n.head, NounHead::Noun(_)) && n.det == Det::None));
    if !quality || !c.adjuncts.is_empty() || !c.joined.is_empty() {
        return Err(Gap::Unsupported("a result whose cause has no quality to be 'so' (not written yet)"));
    }
    let mut words = segment(&c, style)?;
    let at = words.len().saturating_sub(1);
    words.insert(at, "so".to_string());
    words.push("that".to_string());
    words.extend(segment(&e, style)?);
    Ok(words)
}

/// "I wish I had more coins." (row "wish with the past"; B2): the holder wishes, the proposition one step back.
fn wishes(b: &B, args: &[NodeId], shape: &Shape, neg: bool) -> Result<Clause, Gap> {
    let [holder, event] = args else {
        return Err(Gap::Unsupported("a wish with no proposition"));
    };
    let (pid, pneg) = prop(b.m, *event)?;
    let verb = reporting_verb("wish", false, shape, neg);
    let mut inner = b.clause(pid, pneg, &statement_shape()?)?;
    backshift(&mut inner.verb);
    Ok(Clause {
        kind: ClauseType::Statement,
        verb,
        args: vec![
            (Function::Subject, who_arg(b, *holder, Case::Subject)?),
            (Function::Object, Arg::Clause(Box::new(inner), Embed::Bare)),
        ],
        adjuncts: Vec::new(),
        joined: Vec::new(),
    })
}

/// "I had the roof repaired." (row "causative have"; B2): the holder "had" (or "has", "have") and what is done as the
/// participle of the proposition said in the passive, whose agent is not known.
fn causes(b: &B, args: &[NodeId], neg: bool, style: Style) -> Result<Vec<String>, Gap> {
    if neg {
        return Err(Gap::Unsupported("a negation of a causative (not written yet)"));
    }
    let [holder, event] = args else {
        return Err(Gap::Unsupported("a causative with no proposition"));
    };
    let (pid, pneg) = prop(b.m, *event)?;
    if pneg {
        return Err(Gap::Unsupported("a negated event that is caused (not written yet)"));
    }
    let inner = b.clause(pid, false, &statement_shape()?)?;
    let mut words = segment(&inner, style)?;
    let n = words.len();
    if n < 3 || !matches!(words[n - 2].as_str(), "was" | "were" | "is" | "are") {
        return Err(Gap::Unsupported("a caused event that is not said in the passive (not written yet)"));
    }
    let past = matches!(words[n - 2].as_str(), "was" | "were");
    let plural_holder = matches!(who_arg(b, *holder, Case::Subject)?, Arg::Noun(NounGroup { head: NounHead::Pronoun(Pronoun { number: Number::Plural, .. }), .. }));
    words.remove(n - 2);
    let head = Clause {
        kind: ClauseType::Statement,
        verb: VerbGroup { lemma: "have", tense: if past { Tense::Past } else { Tense::Present }, perfect: false, progressive: false, passive: false, modal: None, negative: false },
        args: vec![(Function::Subject, who_arg(b, *holder, Case::Subject)?)],
        adjuncts: Vec::new(),
        joined: Vec::new(),
    };
    let _ = plural_holder;
    let mut out = segment(&head, style)?;
    out.extend(words);
    Ok(out)
}
