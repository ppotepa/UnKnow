//! The order of an English clause (packet 4L5, docs/lingua.md section 8.1). The output is a list of
//! words with no capital letter, no punctuation and no contraction; packet 4L6 composes the text.
//! The words of the verb group come from [`super::verbgroup::verb_words`], the words of a noun group
//! from [`super::noungroup::noun_words`].
//!
//! Parts. A clause is cut into parts, each with a [`Slot`]: the question word, the auxiliary of a
//! question, the subject, the verb group, the complements (object, second object, complement, a
//! prepositional complement with its preposition, a clause complement) and the adjuncts by kind.
//! A part is never cut further.
//!
//! The asked argument. A wh-clause marks the argument it asks about with a placeholder: a complement
//! or an adjunct whose filler is `Arg::Noun` with the head `NounHead::Noun("?")`. Its role is the one
//! that `ClauseType::Wh` names. The question word follows the role:
//! * who: Agent, Patient, Recipient, in every position: villagers speak, and spoken English says
//!   "who did you see", not "whom".
//! * what: Theme, Topic. where: Place, Goal, Source. when: Time. why: Cause, Purpose.
//! * how much: Amount. how: Instrument, Quality.
//!
//! The placeholder is dropped from its place and the question word goes first. When the subject is
//! asked, the question word is the subject and there is no auxiliary ("who knows the way"). The
//! preposition of an asked prepositional complement stays at the end ("who did you give it to").
//!
//! Ordering. [`RULES`] gives the order of pairs of slots in three strengths. A required rule always
//! holds. A preferred rule holds unless it would contradict a required rule or close a cycle with
//! the rules already in force; a context rule is the weakest and holds only where nothing stronger
//! decides. Parts that no rule relates keep the order in which the clause lists them: question word,
//! auxiliary, subject, verb group, arguments, then adjuncts.
//!
//! Not written here: joined clauses (packet 4L8), embedded clauses with "to", "-ing" or a bare verb,
//! exclamations (packet 4L7), and an adjunct's preposition, which the plan does not hold.

use super::noungroup::noun_words;
use super::irregular::UNCOUNTABLE;
use super::plan::{Arg, Clause, ClauseType, Embed, Function, NounGroup, NounHead, Number, Person, Prep};
use super::verbgroup::{verb_words, Refused};
use crate::mcl::Role;

/// How firmly an ordering rule holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Strength {
    /// Always holds: a clause that breaks it is not English.
    Required,
    /// The usual order: dropped where it would contradict a required rule or close a cycle.
    Preferred,
    /// The weakest: holds only where nothing stronger decides.
    Context,
}

/// The grammatical slot of a part of a clause.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Slot {
    QuestionWord,
    Aux,
    Subject,
    Verb,
    Object,
    SecondObject,
    Complement,
    Prep(super::plan::Prep),
    Adjunct(super::plan::AdjunctKind),
    Embedded,
}

/// An ordering rule: `before` comes before `after` in a clause where both are present.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rule {
    pub before: Slot,
    pub after: Slot,
    pub strength: Strength,
    pub note: &'static str,
}

/// The order of English clause parts as data.
pub const RULES: &[Rule] = &[
    Rule { before: Slot::QuestionWord, after: Slot::Aux, strength: Strength::Required, note: "a wh-question begins with its question word: who did you see" },
    Rule { before: Slot::Aux, after: Slot::Subject, strength: Strength::Required, note: "a question puts its auxiliary before the subject: does she know" },
    Rule { before: Slot::Subject, after: Slot::Verb, strength: Strength::Required, note: "the subject comes before the verb group: she gives" },
    Rule { before: Slot::Verb, after: Slot::Object, strength: Strength::Required, note: "the verb comes before its object" },
    Rule { before: Slot::Verb, after: Slot::SecondObject, strength: Strength::Required, note: "the verb comes before its second object: give me the bread" },
    Rule { before: Slot::Verb, after: Slot::Embedded, strength: Strength::Required, note: "a clause complement follows the verb: I know that she is ill" },
    Rule { before: Slot::SecondObject, after: Slot::Object, strength: Strength::Required, note: "two noun objects: the recipient first, give her bread" },
    Rule { before: Slot::Object, after: Slot::Prep(Prep::To), strength: Strength::Required, note: "the object before a to-complement: give bread to her" },
    Rule { before: Slot::Object, after: Slot::Complement, strength: Strength::Required, note: "a complement of the object follows it: make it open" },
    Rule { before: Slot::Object, after: Slot::Adjunct(super::plan::AdjunctKind::Manner), strength: Strength::Preferred, note: "a manner adverb after the object: she ate the bread quickly" },
    Rule { before: Slot::Adjunct(super::plan::AdjunctKind::Manner), after: Slot::Adjunct(super::plan::AdjunctKind::Place), strength: Strength::Preferred, note: "manner before place: went quickly there" },
    Rule { before: Slot::Adjunct(super::plan::AdjunctKind::Place), after: Slot::Adjunct(super::plan::AdjunctKind::Time), strength: Strength::Preferred, note: "place before time: the smith made an axe there yesterday" },
    Rule { before: Slot::Object, after: Slot::Adjunct(super::plan::AdjunctKind::Time), strength: Strength::Preferred, note: "time last: she made an axe yesterday" },
    Rule { before: Slot::SecondObject, after: Slot::Adjunct(super::plan::AdjunctKind::Time), strength: Strength::Preferred, note: "time last after a second object" },
    Rule { before: Slot::Complement, after: Slot::Adjunct(super::plan::AdjunctKind::Time), strength: Strength::Preferred, note: "time last after a complement" },
    Rule { before: Slot::Prep(Prep::To), after: Slot::Adjunct(super::plan::AdjunctKind::Time), strength: Strength::Preferred, note: "time last after a to-complement" },
    Rule { before: Slot::Adjunct(super::plan::AdjunctKind::Time), after: Slot::Adjunct(super::plan::AdjunctKind::Reason), strength: Strength::Preferred, note: "a reason last: I came yesterday because she called" },
    Rule { before: Slot::Object, after: Slot::Adjunct(super::plan::AdjunctKind::Place), strength: Strength::Context, note: "a short object before a place: put it there; a long object may follow the place" },
];

/// A part of a clause: its slot and its words.
struct Part {
    slot: Slot,
    words: Vec<String>,
}

/// The words of a clause in order: subject, verb group, complements and adjuncts by the rules; for a
/// yes-no question the auxiliary first ("does she know the smith"); for a wh-question the question
/// word, then the auxiliary, then the subject, except when the subject is asked ("who knows the
/// way"); for a command no subject ("give me the bread"). The clause must have a subject unless it
/// is a command or its subject is asked.
pub fn clause_words(c: &Clause) -> Result<Vec<String>, &'static str> {
    ordered(c, false, None)
}

/// The words of a statement that has no subject of its own and shares the subject of the clause
/// before it ("she baked bread and did not sell it"): the verb group agrees with the person and
/// number of that subject, which the caller takes from [`subject_agreement`]. A clause with a subject
/// of its own keeps it, and a question or a command takes no shared subject.
pub fn shared_subject_words(c: &Clause, person: &Person, number: &Number) -> Result<Vec<String>, &'static str> {
    ordered(c, false, Some((person.clone(), number.clone())))
}

/// The person and number that the subject of a clause gives its verb, or `None` where the clause has
/// no subject (or an asked one) to share.
pub fn subject_agreement(c: &Clause) -> Option<(Person, Number)> {
    let subject = c.args.iter().find(|(f, a)| *f == Function::Subject && !is_placeholder(a))?;
    agreement(&subject.1).ok()
}

/// The words of a clause. An embedded clause (`embedded`) keeps statement order: no inversion, the
/// question word of a wh-clause still first. `shared` is the agreement of a subject taken from the
/// clause before, used only by a statement with no subject of its own.
fn ordered(c: &Clause, embedded: bool, shared: Option<(Person, Number)>) -> Result<Vec<String>, &'static str> {
    if !c.joined.is_empty() {
        return Err("joined clauses are not ordered here (packet 4L8)");
    }
    let kind = &c.kind;
    match kind {
        ClauseType::Exclamation => return Err("an exclamation is not ordered here (packet 4L7)"),
        ClauseType::Command if embedded => return Err("a command cannot be embedded"),
        _ => {}
    }
    let asked = asked_place(c)?;
    let wh = match kind {
        ClauseType::Wh(role) => Some(role),
        _ => None,
    };
    match (wh, &asked) {
        (Some(_), None) => return Err("a wh-clause has no asked argument"),
        (None, Some(_)) => return Err("an asked argument outside a wh-clause"),
        _ => {}
    }
    // "I don't know who the miller is.": within a clause the one spoken of is the subject of "be", and what is asked
    // of it stands first, as a question word.
    let turned = (embedded && c.verb.lemma == "be" && matches!(asked, Some(Some(Function::Subject))))
        .then(|| c.args.iter().position(|(f, a)| *f == Function::Complement && matches!(a, Arg::Noun(g) if !matches!(g.det, super::plan::Det::A | super::plan::Det::Some))))
        .flatten();
    let swapped;
    let (c, asked) = match turned {
        Some(i) => {
            let mut t = c.clone();
            let known = t.args[i].1.clone();
            t.args.remove(i);
            t.args.retain(|(f, _)| *f != Function::Subject);
            t.args.push((Function::Subject, known));
            swapped = t;
            (&swapped, Some(None))
        }
        None => (c, asked),
    };
    let kind = &c.kind;
    let asked_subject = matches!(asked, Some(Some(Function::Subject)));
    let bare_object = matches!(asked, Some(Some(Function::Object | Function::SecondObject)));
    let subjects: Vec<&Arg> = c.args.iter().filter(|(f, _)| *f == Function::Subject).map(|(_, a)| a).collect();
    if subjects.len() > 1 {
        return Err("two subjects");
    }
    let command = *kind == ClauseType::Command;
    let question = !embedded && !asked_subject && matches!(kind, ClauseType::YesNo | ClauseType::Wh(_));
    let (person, number) = if asked_subject {
        (Person::Third, Number::Singular)
    } else if let Some(s) = subjects.first() {
        agreement(s)?
    } else if command {
        (Person::Third, Number::Singular)
    } else if let (Some(agree), ClauseType::Statement, false) = (shared, kind, embedded) {
        agree
    } else {
        return Err("a clause has no subject");
    };
    let verb_kind = if command {
        ClauseType::Command
    } else if question {
        kind.clone()
    } else {
        ClauseType::Statement
    };
    let words = verb_words(&c.verb, person, number, &verb_kind).map_err(refusal)?;
    let (aux, verb) = words.words.split_at(words.subject_after);

    let mut qwords = wh.map(|role| question_words(role, bare_object)).unwrap_or_default();
    // "what season", "how far", "how long": the asked word names the thing asked.
    let named = c.args.iter().map(|(_, a)| a).chain(c.adjuncts.iter().map(|(_, a)| a)).find_map(|a| match a {
        Arg::Noun(NounGroup { head: NounHead::Noun(w), .. }) if w.len() > 1 && w.starts_with('?') => Some(*w),
        _ => None,
    });
    // "What is a smith?": what a kind named with an indefinite article is, is asked with "what"; "how" asks its state.
    if matches!(wh, Some(Role::Quality)) && c.verb.lemma == "be" && matches!(subjects.first(), Some(Arg::Noun(NounGroup { det: super::plan::Det::A, head: NounHead::Noun(w), .. })) if !w.starts_with('?')) {
        qwords = vec!["what".to_string()];
    }
    match named {
        Some("?season") => qwords = vec!["what".to_string(), "season".to_string()],
        Some("?far") => qwords = vec!["how".to_string(), "far".to_string()],
        Some("?long") => qwords = vec!["how".to_string(), "long".to_string()],
        Some("?often") => qwords = vec!["how".to_string(), "often".to_string()],
        _ => {}
    }
    let mut parts: Vec<Part> = Vec::new();
    if wh.is_some() && !asked_subject {
        parts.push(Part { slot: Slot::QuestionWord, words: qwords.clone() });
    }
    if !aux.is_empty() {
        parts.push(Part { slot: Slot::Aux, words: aux.to_vec() });
    }
    if asked_subject {
        parts.push(Part { slot: Slot::Subject, words: qwords });
    } else if let Some(s) = subjects.first() {
        parts.push(Part { slot: Slot::Subject, words: arg_words(s)? });
    }
    if !verb.is_empty() {
        parts.push(Part { slot: Slot::Verb, words: verb.to_vec() });
    }

    let mut tail: Vec<String> = Vec::new();
    for (f, a) in &c.args {
        if *f == Function::Subject {
            continue;
        }
        if is_placeholder(a) {
            if let Function::Prep(p) = f {
                tail.push(prep_word(p).to_string());
            }
            continue;
        }
        let mut words = match f {
            Function::Prep(p) => vec![prep_word(p).to_string()],
            _ => Vec::new(),
        };
        words.extend(arg_words(a)?);
        parts.push(Part { slot: complement_slot(f, a), words });
    }
    for (kind, a) in &c.adjuncts {
        if is_placeholder(a) {
            continue;
        }
        parts.push(Part { slot: Slot::Adjunct(kind.clone()), words: arg_words(a)? });
    }

    let seq = arrange(&parts)?;
    // The stranded preposition follows the last part that is no adjunct: "who did you talk to today", not "talk today to".
    let after = seq.iter().rposition(|i| !matches!(parts[*i].slot, Slot::Adjunct(_))).map_or(seq.len(), |k| k + 1);
    let mut out: Vec<String> = Vec::new();
    for (k, i) in seq.iter().enumerate() {
        if k == after {
            out.extend(std::mem::take(&mut tail));
        }
        out.extend(parts[*i].words.clone());
    }
    out.extend(tail);
    Ok(out)
}

/// Whether an argument is the placeholder of the asked argument.
fn is_placeholder(a: &Arg) -> bool {
    matches!(a, Arg::Noun(n) if is_placeholder_group(n))
}

/// Whether a noun group is the placeholder of the asked argument.
pub(super) fn is_placeholder_group(n: &NounGroup) -> bool {
    matches!(n.head, NounHead::Noun("?" | "?season" | "?far" | "?long" | "?often"))
}

/// The place of the asked argument: `Some(function)` for a complement, `Some(None)` for an adjunct,
/// and `None` when the clause asks nothing. More than one is an error.
fn asked_place(c: &Clause) -> Result<Option<Option<Function>>, &'static str> {
    let mut found: Vec<Option<Function>> = Vec::new();
    for (f, a) in &c.args {
        if is_placeholder(a) {
            found.push(Some(f.clone()));
        }
    }
    for (_, a) in &c.adjuncts {
        if is_placeholder(a) {
            found.push(None);
        }
    }
    match found.len() {
        0 => Ok(None),
        1 => Ok(found.pop()),
        _ => Err("more than one asked argument"),
    }
}

/// The question word or words of a role.
fn question_words(role: &Role, _bare_object: bool) -> Vec<String> {
    let word = match role {
        Role::Side | Role::Beneficiary | Role::Agent | Role::Patient | Role::Recipient => "who",
        Role::Theme | Role::Topic => "what",
        Role::Source | Role::Goal | Role::Place => "where",
        Role::Time | Role::Until => "when",
        Role::Cause | Role::Purpose => "why",
        Role::Amount => return vec!["how".to_string(), "much".to_string()],
        Role::Instrument | Role::Quality => "how",
    };
    vec![word.to_string()]
}

/// The slot of a complement: its preposition's slot, a clause's, or its function's.
fn complement_slot(f: &Function, a: &Arg) -> Slot {
    match (f, a) {
        (Function::Prep(p), _) => Slot::Prep(p.clone()),
        (_, Arg::Clause(..)) => Slot::Embedded,
        (Function::Object, _) => Slot::Object,
        (Function::SecondObject, _) => Slot::SecondObject,
        (Function::Complement, _) => Slot::Complement,
        (Function::Subject, _) => Slot::Subject,
    }
}

/// The person and number a subject gives its verb: a pronoun's own, a name or a noun group's by its
/// number, and a clause's as third singular. A mass noun is singular; a quantity other than one
/// makes the head plural, as in the noun group. Two heads joined by "and" are plural, in the
/// earlier person of the two ("you and I are", "Mira and I were").
fn agreement(a: &Arg) -> Result<(Person, Number), &'static str> {
    match a {
        Arg::Noun(n) => Ok(group_agreement(n)),
        Arg::Clause(..) => Ok((Person::Third, Number::Singular)),
        Arg::Adj(_) => Err("an adjective is not a subject"),
        Arg::ClockHour { .. } => Err("a clock hour is not a subject"),
    }
}

/// The agreement of a noun group, with the heads joined to it by "and".
fn group_agreement(n: &NounGroup) -> (Person, Number) {
    let own = match &n.head {
        NounHead::Pronoun(p) => (p.person.clone(), p.number.clone()),
        NounHead::Name(_) => (Person::Third, Number::Singular),
        NounHead::Noun(lemma) => {
            let plural = !UNCOUNTABLE.contains(lemma)
                && match n.quantity {
                    Some(q) => q != 1,
                    None => n.number == Number::Plural,
                };
            (Person::Third, if plural { Number::Plural } else { Number::Singular })
        }
    };
    match n.and.as_deref() {
        None => own,
        Some(other) => (earlier_person(own.0, group_agreement(other).0), Number::Plural),
    }
}

/// The earlier of two persons: first before second before third.
fn earlier_person(a: Person, b: Person) -> Person {
    match (a, b) {
        (Person::First, _) | (_, Person::First) => Person::First,
        (Person::Second, _) | (_, Person::Second) => Person::Second,
        _ => Person::Third,
    }
}

/// The words of an argument: a noun group, an adjective, or a clause with its introducing word.
fn arg_words(a: &Arg) -> Result<Vec<String>, &'static str> {
    match a {
        Arg::Noun(n) => Ok(noun_words(n)),
        Arg::Adj(w) => Ok(w.split_whitespace().map(str::to_string).collect()),
        Arg::ClockHour { hour, until } => Ok(vec![if *until { "until" } else { "at" }.to_owned(), format!("{hour}:00")]),
        Arg::Clause(c, e) => embedded_words(c, e),
    }
}

/// One complement or adjunct said alone, its preposition first: "a farmer", "at Sarner Goods".
pub(super) fn constituent_words(f: Option<&Function>, a: &Arg) -> Result<Vec<String>, &'static str> {
    let mut words = match f {
        Some(Function::Prep(p)) => vec![prep_word(p).to_string()],
        _ => Vec::new(),
    };
    words.extend(arg_words(a)?);
    Ok(words)
}

/// An embedded clause: "that" or "whether" before a clause in statement order (a yes-no clause for
/// "whether"), or a wh-clause in statement order with its question word first. The other ways of
/// embedding a verb are not written yet.
fn embedded_words(c: &Clause, e: &Embed) -> Result<Vec<String>, &'static str> {
    let kind = &c.kind;
    let (lead, fits) = match e {
        Embed::That => (Some("that"), matches!(kind, ClauseType::Statement)),
        Embed::Whether => (Some("whether"), matches!(kind, ClauseType::Statement | ClauseType::YesNo)),
        Embed::Wh(_) => (None, matches!(kind, ClauseType::Wh(_))),
        // a statement with no word before it: "I wish I had an axe." (6L1)
        Embed::Bare => (None, matches!(kind, ClauseType::Statement)),
        Embed::ToInf | Embed::Ing => return Err("this embedding is not written yet (packet 4L8)"),
    };
    if !fits {
        return Err("the clause does not fit its introducing word");
    }
    let mut out: Vec<String> = lead.map(str::to_string).into_iter().collect();
    out.extend(ordered(c, true, None)?);
    Ok(out)
}

/// The word of a preposition.
fn prep_word(p: &Prep) -> &'static str {
    match p {
        Prep::To => "to",
        Prep::For => "for",
        Prep::About => "about",
        Prep::Near => "near",
        Prep::From => "from",
        Prep::With => "with",
        Prep::At => "at",
        Prep::In => "in",
        Prep::On => "on",
        Prep::Of => "of",
        Prep::By => "by",
        Prep::Into => "into",
        Prep::OnTheSideOf => "on the side of",
        Prep::Before => "before",
        Prep::After => "after",
        Prep::Until => "until",
        Prep::Since => "since",
    }
}

/// Why a verb group is not written, in words.
fn refusal(r: Refused) -> &'static str {
    match r {
        Refused::ProgressiveStative => "a progressive of a stative verb",
        Refused::PassiveIntransitive => "a passive of a verb with no object",
        Refused::ModalFuture => "a future with a modal",
        Refused::DoubleModal => "two modals in one verb group",
        Refused::UnknownVerb => "a verb not in the lexicon",
    }
}

/// Orders the parts: the precedence of every pair is taken from the rules, strongest first, and the
/// parts are then placed in the order they were listed wherever the precedence leaves a choice.
/// Returns the indices in order. A required rule that contradicts another is an error.
fn arrange(parts: &[Part]) -> Result<Vec<usize>, &'static str> {
    const CONTRADICT: &str = "the ordering rules contradict";
    let n = parts.len();
    // reach[i][j]: part i comes before part j, directly or through other parts.
    let mut reach = vec![vec![false; n]; n];
    for strength in [Strength::Required, Strength::Preferred, Strength::Context] {
        for rule in RULES.iter().filter(|r| r.strength == strength) {
            for (i, x) in parts.iter().enumerate() {
                for (j, y) in parts.iter().enumerate() {
                    if i == j || reach[i][j] || x.slot != rule.before || y.slot != rule.after {
                        continue;
                    }
                    if reach[j][i] {
                        if strength == Strength::Required {
                            return Err(CONTRADICT);
                        }
                        continue;
                    }
                    add_edge(&mut reach, i, j);
                }
            }
        }
    }
    let mut placed = vec![false; n];
    let mut order = Vec::with_capacity(n);
    while order.len() < n {
        let next = (0..n).find(|&j| !placed[j] && (0..n).all(|i| placed[i] || !reach[i][j]));
        match next {
            Some(j) => {
                placed[j] = true;
                order.push(j);
            }
            None => return Err(CONTRADICT),
        }
    }
    Ok(order)
}

/// Records that part `i` comes before part `j`, and so before everything `j` comes before, and
/// after everything that comes before `i`.
fn add_edge(reach: &mut [Vec<bool>], i: usize, j: usize) {
    let after_j = reach[j].clone();
    for (a, row) in reach.iter_mut().enumerate() {
        if a == i || row[i] {
            for (b, cell) in row.iter_mut().enumerate() {
                if b == j || after_j[b] {
                    *cell = true;
                }
            }
        }
    }
}
