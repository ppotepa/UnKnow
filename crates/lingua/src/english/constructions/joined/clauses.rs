//! The joined clauses: attitudes, wonders, wants, reports and results.

use super::*;
use super::super::{AS_IF, CONCESSION, SAY_SO, SAY_THAT};

/// An attitude: the holder as subject, the proposition as a "that" clause. Report puts the reporting
/// verb in the past and backshifts the reported clause; a negation over the attitude negates it.
pub(super) fn attitude(b: &B, op: Op, args: &[NodeId], shape: &Shape, neg: bool) -> Result<Clause, Gap> {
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
            and: None,
        });
        return Ok(Clause {
            kind: ClauseType::Statement,
            verb: VerbGroup { lemma: "tell", tense: Tense::Past, perfect: false, progressive: false, passive: true, modal: None, negative: false },
            args: vec![(Function::Subject, me), (Function::Object, Arg::Clause(Box::new(inner), Embed::That))],
            adjuncts: Vec::new(),
            joined: Vec::new(),
        });
    }
    // one already named as the reporter is a pronoun inside what is reported; no sex is known, so "they"
    if let Some(Node::En(Ent::Name(k))) = b.m.nodes.get(holder.0 as usize) {
        if let Some(said_by) = b.m.names.get(usize::from(*k)) {
            for (f, a) in inner.args.iter_mut() {
                if matches!(a, Arg::Noun(NounGroup { head: NounHead::Name(x), .. }) if x == said_by) {
                    let case = if *f == Function::Subject { Case::Subject } else { Case::Object };
                    *a = Arg::Noun(NounGroup {
                        det: Det::None,
                        adjectives: Vec::new(),
                        head: NounHead::Pronoun(Pronoun { person: Person::Third, number: Number::Plural, case, sex: None }),
                        number: Number::Plural,
                        quantity: None,
                        of: None,
                        relative: None,
                        and: None,
                    });
                }
            }
        }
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
pub(super) fn wonders(b: &B, args: &[NodeId], shape: &Shape, neg: bool) -> Result<Clause, Gap> {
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
pub(super) fn embedded_question(b: &B, role: Role, ask: &[NodeId]) -> Result<Clause, Gap> {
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
pub(super) fn wants(b: &B, args: &[NodeId], shape: &Shape, neg: bool, style: Style) -> Result<Vec<String>, Gap> {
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
pub(super) fn reporting_verb(lemma: &'static str, report: bool, shape: &Shape, neg: bool) -> VerbGroup {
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
pub(super) fn is_habit(m: &Message, id: NodeId) -> bool {
    matches!(m.nodes.get(id.0 as usize), Some(Node::Ev { attrs, .. }) if attrs.aspect == Some(Aspect::Habit))
}

/// Reported speech goes back one step: "can" to "could", "may" to "might", "will" to "would", a
/// present to a past, a present perfect to a past perfect. A simple past stays as it is ("Ilse said Bran
/// took the loaf.", as speech has it; 6L9): the past perfect is not needed to place it before the saying.
pub(super) fn backshift(v: &mut VerbGroup) {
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
pub(super) fn although(b: &B, args: &[NodeId], shape: &Shape, neg: bool, style: Style) -> Result<Vec<String>, Gap> {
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
    let mut words: Vec<String> = CONCESSION.iter().map(|w| w.to_string()).collect();
    words.extend(segment(&c, style)?);
    if let Some(last) = words.last_mut() {
        last.push(',');
    }
    words.extend(segment(&m, style)?);
    Ok(words)
}

/// "He talks as if he knew the mayor." (row "as if"; B2): the event, "as if", the unreal comparison one step back.
pub(super) fn as_if(b: &B, args: &[NodeId], shape: &Shape, neg: bool, style: Style) -> Result<Vec<String>, Gap> {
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
    words.extend(AS_IF.iter().map(|w| w.to_string()));
    words.extend(segment_with(&u, style, true)?);
    Ok(words)
}

/// "The road was so wet that we turned back." (row "so ... that"; B2): the cause clause with "so" before its
/// quality, then "that" and the result.
pub(super) fn result(b: &B, args: &[NodeId], shape: &Shape, neg: bool, style: Style) -> Result<Vec<String>, Gap> {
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
    words.insert(at, SAY_SO.to_string());
    words.push(SAY_THAT.to_string());
    words.extend(segment(&e, style)?);
    Ok(words)
}

/// "I wish I had more coins." (row "wish with the past"; B2): the holder wishes, the proposition one step back.
pub(super) fn wishes(b: &B, args: &[NodeId], shape: &Shape, neg: bool) -> Result<Clause, Gap> {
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
pub(super) fn causes(b: &B, args: &[NodeId], neg: bool, style: Style) -> Result<Vec<String>, Gap> {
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

/// Whether a reason is something in the way (work, sleep, being busy or elsewhere, goods not had) and not one's
/// own will or state.
pub(super) fn in_the_way(b: &B, id: NodeId) -> bool {
    match b.node(id) {
        Some(Node::Op { op: Op::Not, args }) => args.first().is_some_and(|n| matches!(b.node(*n),
            Some(Node::Ev { concept, .. }) if matches!(legend::name_of(*concept), "Have" | "Sell"))),
        Some(Node::Ev { concept, roles, attrs }) => match legend::name_of(*concept) {
            "Have" | "Sell" => attrs.negative,
            "Labour" | "Sleep" | "Go" | "Make" => !attrs.negative,
            "Be" => !attrs.negative && roles.iter().any(|(r, n)| *r == Role::Place || matches!(b.node(*n),
                Some(Node::En(Ent::Desc { concept, .. })) if matches!(legend::name_of(*concept), "Busy" | "Sleepy"))),
            _ => false,
        },
        _ => false,
    }
}
