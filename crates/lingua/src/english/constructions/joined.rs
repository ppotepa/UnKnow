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
use super::{JOIN_AFTER, JOIN_AND, JOIN_BECAUSE, JOIN_BEFORE, JOIN_IF, JOIN_IN_CASE, JOIN_OR, JOIN_SO_THAT, JOIN_UNLESS, JOIN_WHILE, SAY_SOMEONE};
use crate::english::compose::{capital_i, capitalise, contract, Style};
use crate::english::order::clause_words;
use crate::english::plan::{
    Arg, Case, Clause, ClauseType, Det, Embed, Function, Join, Modal, NounGroup, NounHead, Number, Person, Pronoun,
    Tense, VerbGroup,
};
use crate::mcl::legend;
use crate::mcl::{Act, Aspect, Ent, IfKind, Message, Node, NodeId, Op, Role};

mod clauses;
use self::clauses::attitude;
use self::clauses::wonders;
use self::clauses::wants;
use self::clauses::although;
use self::clauses::as_if;
use self::clauses::result;
use self::clauses::wishes;
use self::clauses::causes;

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
            let (word, text) = if op == Op::And { (Join::And, JOIN_AND) } else { (Join::Or, JOIN_OR) };
            if let Some(c) = merged(&b, op, &args, &shape, neg)? {
                Piece::Clause(c)
            } else if args.len() == 2 {
                Piece::Clause(pair(&b, &args, word, &shape, neg)?)
            } else {
                Piece::Text(sentence(&listed(&b, &args, text, &shape, neg, style)?))
            }
        }
        Op::If(kind) => Piece::Text(sentence(&conditional(&b, &args, kind, &shape, neg, style)?)),
        Op::Because => {
            let mut c = subordinate(&b, &args, JOIN_BECAUSE, &shape, neg)?;
            // "I can't come because I am working.", but "I won't eat because I am not hungry.": unable only when in the way
            if m.act == Act::Refuse && c.verb.negative && c.verb.modal.is_none() && args.get(1).is_some_and(|n| clauses::in_the_way(&b, *n)) {
                c.verb.modal = Some(Modal::Can);
                c.verb.tense = Tense::Present;
            }
            Piece::Clause(c)
        }
        Op::SoThat => Piece::Clause(subordinate(&b, &args, JOIN_SO_THAT, &shape, neg)?),
        Op::Before => Piece::Clause(subordinate(&b, &args, JOIN_BEFORE, &shape, neg)?),
        Op::After => Piece::Clause(subordinate(&b, &args, JOIN_AFTER, &shape, neg)?),
        Op::While => Piece::Clause(subordinate(&b, &args, JOIN_WHILE, &shape, neg)?),
        Op::Says | Op::Believes | Op::Knows => Piece::Clause(attitude(&b, op, &args, &shape, neg)?),
        Op::Wants => Piece::Text(sentence(&wants(&b, &args, &shape, neg, style)?)),
        Op::Not => return Err(Gap::Unsupported("a negation of a negation")),
        Op::AsksWhether => Piece::Clause(wonders(&b, &args, &shape, neg)?),
        Op::Although => Piece::Text(sentence(&although(&b, &args, &shape, neg, style)?)),
        Op::InCase => Piece::Clause(subordinate(&b, &args, JOIN_IN_CASE, &shape, neg)?),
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
        and: None,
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
            and: None,
        })),
        Some(Node::En(_)) => match b.got(id, case, 0)? {
            Got::Arg(a) => Ok(a),
            Got::Skip => Ok(word_noun(SAY_SOMEONE)),
            Got::Asked => Err(Gap::Unsupported("a question about who or what is meant (not written yet)")),
        },
        _ => Err(Gap::Unsupported("the holder or the wanted subject is not an entity")),
    }
}

thread_local! {
    /// Whether joined events that differ in one role are said as one clause. Only the town's own line (the realizer's composer)
    /// says them so; the table of constructions keeps its clause for each event ("I have bread, I have flour, and I have an axe.").
    static MERGE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Whether such a join is being said as one clause now.
pub(in crate::english) fn merging() -> bool {
    MERGE.with(std::cell::Cell::get)
}

/// Runs `f` with the events of an `And` that differ in the filler of one role said as one clause.
pub(in crate::english) fn with_merged_values<T>(f: impl FnOnce() -> T) -> T {
    let before = MERGE.with(|c| c.replace(true));
    let out = f();
    MERGE.with(|c| c.set(before));
    out
}

/// Two or three events that say the same but for the filler of one role, as the one clause that joins the fillers: "Wolves hunt
/// sheep and deer.", "Hosts sell bread, stew and ale." The clauses are compared as the clauses they make, so what is said of the
/// event (tense, negation, the other roles, the times) must be the same. None when they differ in more, or in something that is
/// not a noun group.
pub(super) fn merged(b: &B, op: Op, args: &[NodeId], shape: &Shape, neg: bool) -> Result<Option<Clause>, Gap> {
    if op != Op::And || neg || !(2..=3).contains(&args.len()) || !MERGE.with(std::cell::Cell::get) {
        return Ok(None);
    }
    let mut clauses = Vec::with_capacity(args.len());
    for a in args {
        let (id, negated) = prop(b.m, *a)?;
        clauses.push(b.clause(id, negated, shape)?);
    }
    let first = &clauses[0];
    let mut slot: Option<usize> = None;
    for c in &clauses[1..] {
        if c.kind != first.kind || c.verb != first.verb || c.adjuncts != first.adjuncts || !c.joined.is_empty() || !first.joined.is_empty() || c.args.len() != first.args.len() {
            return Ok(None);
        }
        for (i, ((f, a), (g, d))) in first.args.iter().zip(&c.args).enumerate() {
            if f != g {
                return Ok(None);
            }
            if a != d {
                if slot.is_some_and(|s| s != i) {
                    return Ok(None);
                }
                slot = Some(i);
            }
        }
    }
    let Some(i) = slot else { return Ok(None) };
    // each filler is a plain noun group (one head, no head joined to it already, not the asked word)
    let mut groups = Vec::with_capacity(clauses.len());
    for c in &clauses {
        match &c.args[i].1 {
            Arg::Noun(g) if g.and.is_none() && !crate::english::order::is_placeholder_group(g) => groups.push(g.clone()),
            _ => return Ok(None),
        }
    }
    if groups.iter().enumerate().any(|(n, g)| groups[..n].contains(g)) {
        return Ok(None);
    }
    // A statement about a kind speaks of kinds: every filler of the joined role takes the plural ("Wolves hunt deer and sheep."),
    // a mass noun staying as it is. The subject is the kind when the message says a kind, an entry of the files or a description
    // no hearer knows, with no holder or number.
    let kind_subject = args.first().and_then(|a| prop(b.m, *a).ok()).and_then(|(id, _)| match b.m.nodes.get(id.0 as usize) {
        Some(Node::Ev { roles, .. }) => roles.iter().find(|(r, _)| matches!(r, Role::Agent | Role::Theme)).map(|(_, n)| *n),
        _ => None,
    }).is_some_and(|n| matches!(b.m.nodes.get(n.0 as usize), Some(Node::En(Ent::Kind(_) | Ent::Entry(_) | Ent::Desc { count: None, of: None, given: false, .. }))));
    if kind_subject {
        for g in &mut groups {
            if let NounHead::Noun(lemma) = g.head {
                if g.det == Det::A && g.quantity.is_none() && g.number == Number::Singular && !crate::english::irregular::UNCOUNTABLE.contains(&lemma) {
                    g.det = Det::None;
                    g.number = Number::Plural;
                }
            }
        }
    }
    let mut chain: Option<Box<NounGroup>> = None;
    for g in groups.into_iter().rev() {
        chain = Some(Box::new(NounGroup { and: chain, ..g }));
    }
    let Some(head) = chain else { return Ok(None) };
    let mut out = clauses.swap_remove(0);
    out.args[i].1 = Arg::Noun(*head);
    Ok(Some(out))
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
    let mut words = vec![if unless { JOIN_UNLESS } else { JOIN_IF }.to_string()];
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

/// Whether a word is the speaker's: "I", "my", "I'm", "I'll" and the like.
pub(super) fn is_speaker_word(w: &str) -> bool {
    let w = w.to_lowercase();
    w == "i" || w == "my" || w.starts_with("i'")
}

/// Whether a clause of a line about the speaker may open its own line: the speaker's words, a
/// greeting, a courtesy, or a question word.
fn opens_line(w: &str) -> bool {
    is_speaker_word(w) || matches!(w.to_lowercase().as_str(), "hello" | "hi" | "hey" | "good" | "pleased" | "nice" | "what" | "what's" | "whats")
}

fn is_det(w: &str) -> bool {
    matches!(w.to_lowercase().as_str(), "a" | "an" | "the")
}

/// Whether the clause at `k` of a segmentation opens with the speaker's word: a comma-joined clause
/// about the speaker ("My name is Anna, I am a baker.") is joined to the one before it.
pub(super) fn speaker_clause(s: &crate::english::segment::Segmentation, k: usize) -> bool {
    s.segments.get(k).and_then(|g| s.words.get(g.span.start)).is_some_and(|w| is_speaker_word(w))
}

/// The words of an apposition after "I am X" written as clauses: "I am Tomas, a carpenter from Varn"
/// is "I am Tomas" and "I am a carpenter from Varn", which is "I am a carpenter" and "I come from Varn".
/// A clause that is not an apposition is returned as it stands.
fn apposed_self(words: &[String]) -> Vec<String> {
    let whole = words.join(" ");
    let p = match words.first().map(|w| w.to_lowercase()).as_deref() {
        Some("i'm") => 1,
        Some("i") if words.get(1).is_some_and(|w| w.eq_ignore_ascii_case("am")) => 2,
        _ => return vec![whole],
    };
    let pred = &words[p..];
    if !pred.first().is_some_and(|w| is_det(w)) {
        return vec![whole];
    }
    match pred.iter().position(|w| w.eq_ignore_ascii_case("from")) {
        Some(j) if j > 0 => vec![format!("{} {}", words[..p].join(" "), pred[..j].join(" ")), format!("I come {}", pred[j..].join(" "))],
        _ => vec![whole],
    }
}

/// The clauses of a line about the speaker, each as a line of its own with its end mark, in order.
/// A comma, a full stop or "and" / "but" before "I" or "my" ends a clause; an apposition is written
/// out ("I am Tomas, a carpenter from Varn." is "I am Tomas.", "I am a carpenter." and "I come from
/// Varn."). None when a clause opens with a word this reader does not write as a line ("Mira's
/// brother", "And you are").
pub(super) fn self_lines(text: &str) -> Option<Vec<String>> {
    let is_stop = |c: char| matches!(c, ',' | ';' | '.' | '!' | '?');
    let toks: Vec<&str> = text.split_whitespace().collect();
    let mut pieces: Vec<(Vec<String>, char)> = vec![(Vec::new(), '.')];
    for (i, tok) in toks.iter().enumerate() {
        let stop = tok.chars().last().filter(|c| is_stop(*c));
        let word = tok.trim_end_matches(is_stop);
        let joins = matches!(word.to_lowercase().as_str(), "and" | "but")
            && toks.get(i + 1).is_some_and(|n| is_speaker_word(n.trim_end_matches(is_stop)));
        if joins {
            if pieces.last().is_some_and(|p| !p.0.is_empty()) {
                pieces.push((Vec::new(), '.'));
            }
        } else if !word.is_empty() {
            if let Some(p) = pieces.last_mut() {
                p.0.push(word.to_string());
            }
        }
        if let Some(c) = stop {
            if let Some(p) = pieces.last_mut() {
                p.1 = c;
            }
            pieces.push((Vec::new(), '.'));
        }
    }
    let pieces: Vec<(Vec<String>, char)> = pieces.into_iter().filter(|p| !p.0.is_empty()).collect();
    let mut out: Vec<String> = Vec::new();
    let mut prev_speaker = false;
    for (words, stop) in &pieces {
        let first = words[0].as_str();
        let mark = if matches!(*stop, '!' | '?') { *stop } else { '.' };
        let lines: Vec<String> = if is_speaker_word(first) {
            apposed_self(words)
        } else if prev_speaker && is_det(first) {
            // "I am Brann, the new smith": the noun phrase after the name is what the speaker is.
            let mut w = vec!["I".to_string(), "am".to_string()];
            w.extend(words.iter().cloned());
            apposed_self(&w)
        } else if prev_speaker && first.eq_ignore_ascii_case("from") {
            vec![format!("I come {}", words.join(" "))]
        } else if opens_line(first) {
            vec![words.join(" ")]
        } else {
            return None;
        };
        prev_speaker = is_speaker_word(first);
        out.extend(lines.into_iter().map(|l| format!("{l}{mark}")));
    }
    Some(out)
}

/// The reading of each clause of a line about the speaker, in the order said: one reading for each
/// clause ([`self_lines`]), each read as a line of its own (with its fillers left out when the line
/// as it stands is not read). None when there is one clause or when a clause is not read whole.
pub(crate) fn about_self(text: &str, cx: &crate::english::LanguageContext) -> Option<Vec<crate::english::Reading>> {
    let lines = self_lines(text)?;
    if lines.len() < 2 {
        return None;
    }
    lines
        .iter()
        .map(|l| {
            let mut a = crate::english::read::base(l, cx);
            if a.readings.is_empty() {
                a = crate::english::read::base(&super::read::plain(l), cx);
            }
            if a.unsupported.is_some() || !a.unknown.is_empty() {
                return None;
            }
            let r = a.readings.into_iter().next()?;
            // A state whose place is a thing ("I'm tired from the road": "from" is where the feeling comes from,
            // not where the speaker is) is not a frame this reader has: the clause is not read whole.
            let state_at_thing = r.utt.content.as_ref().is_some_and(|c| c.pred == crate::english::Concept::Be && matches!(c.place, crate::english::Arg::Thing { .. }));
            (!state_at_thing).then_some(r)
        })
        .collect()
}
