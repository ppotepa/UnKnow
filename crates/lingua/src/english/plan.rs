//! The English clause plan (docs/lingua.md section 8.1): the abstract syntax that MCL maps to and
//! from. Determiners, pronoun codes and prepositions live here and nowhere else.

/// A clause's type: statement, yes-no question, wh-question with the role asked, command, exclamation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ClauseType {
    Statement,
    YesNo,
    Wh(crate::mcl::Role),
    Command,
    Exclamation,
}

/// A complement's grammatical function: subject, object, second object, complement, or a
/// prepositional complement with its preposition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Function {
    Subject,
    Object,
    SecondObject,
    Complement,
    Prep(Prep),
}

/// The preposition of a prepositional complement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Prep {
    To,
    For,
    About,
    Near,
    From,
    With,
    OnTheSideOf,
    At,
    In,
    On,
    Of,
    By,
    Into,
    Before,
    After,
    Until,
    Since,
}

/// Past, present or future (the last by "will").
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Tense {
    Past,
    Present,
    Future,
}

/// A modal of the verb group: can, could, may, might, must, should, would.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Modal {
    Can,
    Could,
    May,
    Might,
    Must,
    Should,
    Would,
}

/// The verb group, from the event's attributes and modality: tense, perfect, progressive, passive,
/// a modal, negation; "do" is composed where a question or negation needs it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerbGroup {
    pub lemma: &'static str,
    pub tense: Tense,
    pub perfect: bool,
    pub progressive: bool,
    pub passive: bool,
    pub modal: Option<Modal>,
    pub negative: bool,
}

/// A determiner of a noun group; the possessive carries the person of its owner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Det {
    None,
    A,
    The,
    This,
    That,
    These,
    Those,
    Some,
    Any,
    No,
    Every,
    Each,
    /// The owner as a pronoun (its case is ignored): "my", "her", "their".
    Possessive(Pronoun),
    /// The owner as a name: "Ilka's".
    Genitive(String),
}

/// The grammatical person of a pronoun or a possessive.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Person {
    First,
    Second,
    Third,
}

/// The grammatical number of a noun group or a pronoun.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Number {
    Singular,
    Plural,
}

/// The case of a pronoun, chosen from the context.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Case {
    Subject,
    Object,
    Possessive,
    Reflexive,
}

/// A pronoun chosen from the context: person, number, case, and sex where the referent has one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pronoun {
    pub person: Person,
    pub number: Number,
    pub case: Case,
    pub sex: Option<bool>,
}

/// The head of a noun group: a noun, a name, or a pronoun.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NounHead {
    Noun(&'static str),
    Name(String),
    Pronoun(Pronoun),
}

/// A noun group: determiner, up to three adjectives, the noun, an "of" phrase or a possessive,
/// number, a quantity, a relative clause, and a coordinated second head.
///
/// `and` is the group joined to this one by "and": "Mira and Tom", "you and I", "the smith and
/// the baker". Two heads joined by "and" are plural for the verb, whatever the number of each, and
/// take the first person before the second and the second before the third ("you and I are"). Three
/// heads in a chain ("bread, stew and ale") are all that one group holds; the plan check refuses a fourth.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NounGroup {
    pub det: Det,
    pub adjectives: Vec<&'static str>,
    pub head: NounHead,
    pub number: Number,
    pub quantity: Option<u32>,
    pub of: Option<Box<NounGroup>>,
    pub relative: Option<Box<Clause>>,
    pub and: Option<Box<NounGroup>>,
}

/// A complement or adjunct filler: a noun group, a clause, or an adjective.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Arg {
    Noun(NounGroup),
    Clause(Box<Clause>, Embed),
    Adj(&'static str),
    ClockHour { hour: u8, until: bool },
}

/// How an embedded clause is introduced: that, whether, a question word, "to", "-ing", or bare.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Embed {
    That,
    Whether,
    Wh(crate::mcl::Role),
    ToInf,
    Ing,
    /// A statement with no word before it ("I wish I had an axe.").
    Bare,
}

/// An adjunct's kind: time, place, manner or reason.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AdjunctKind {
    Time,
    Place,
    Manner,
    Reason,
}

/// A joining word: and, but, or, so, or a subordinator (when, because, if, and the like).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Join {
    And,
    But,
    Or,
    So,
    Sub(&'static str),
}

/// A clause: a type, a verb group, complements by grammatical function, adjuncts, and joined
/// or embedded clauses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Clause {
    pub kind: ClauseType,
    pub verb: VerbGroup,
    pub args: Vec<(Function, Arg)>,
    pub adjuncts: Vec<(AdjunctKind, Arg)>,
    pub joined: Vec<(Join, Clause)>,
}

/// The most adjectives a noun group holds.
const MAX_ADJECTIVES: usize = 3;
/// The deepest nesting of clauses, counting every nested clause, joined ones included.
const MAX_CLAUSE_DEPTH: usize = 6;

impl Clause {
    /// Checks the structural rules only: one subject at most (a subject made of two heads joined by
    /// "and" is one subject, the second head being the first one's `and`; two separate subject
    /// arguments are still refused, and so is a subject that is an adjective or a clock hour); at most three adjectives in a noun
    /// group; a wh clause has a place for its question word; nesting at most six clauses deep; a
    /// number is never put straight on a mass noun (it needs a unit, "two bags of flour"); and a
    /// day word of an adjunct does not contradict the tense ("yesterday" with a future, "tomorrow"
    /// with a plain past).
    pub fn check(&self) -> Result<(), &'static str> {
        if depth(self) > MAX_CLAUSE_DEPTH {
            return Err("clauses nest deeper than six");
        }
        check_clause(self)
    }
}

fn check_clause(c: &Clause) -> Result<(), &'static str> {
    if c.args.iter().filter(|(f, _)| *f == Function::Subject).count() > 1 {
        return Err("two subjects");
    }
    // A subject is a noun group or a clause: refused here, before generation, as the order would refuse it later.
    if c.args.iter().any(|(f, a)| *f == Function::Subject && matches!(a, Arg::Adj(_) | Arg::ClockHour { .. })) {
        return Err("an adjective or a clock hour is not a subject");
    }
    if matches!(c.kind, ClauseType::Wh(_)) && c.args.is_empty() && c.adjuncts.is_empty() {
        return Err("a wh clause has no place for its question word");
    }
    check_day_words(c)?;
    for (_, a) in &c.args {
        check_arg(a)?;
    }
    for (_, a) in &c.adjuncts {
        check_arg(a)?;
    }
    for (_, j) in &c.joined {
        check_clause(j)?;
    }
    Ok(())
}

/// The day word of a time adjunct, taken from the lexicon's concept of the spelling, must fit the
/// tense of the verb group: "yesterday" is no time of a future, and "tomorrow" none of a past with no
/// modal ("would come tomorrow" is the past of a report and stays).
fn check_day_words(c: &Clause) -> Result<(), &'static str> {
    use crate::concepts::Concept;
    for (kind, a) in &c.adjuncts {
        let word = match a {
            Arg::Adj(w) if *kind == AdjunctKind::Time => *w,
            Arg::Noun(NounGroup { head: NounHead::Noun(w), .. }) if *kind == AdjunctKind::Time => *w,
            _ => continue,
        };
        let Some((concept, _)) = super::lexicon::lookup(word).noun else { continue };
        match concept {
            Concept::Yesterday if c.verb.tense == Tense::Future => return Err("a future tense with yesterday"),
            Concept::Tomorrow if c.verb.tense == Tense::Past && c.verb.modal.is_none() => {
                return Err("a past tense with tomorrow")
            }
            _ => {}
        }
    }
    Ok(())
}

fn check_arg(a: &Arg) -> Result<(), &'static str> {
    match a {
        Arg::Noun(n) => check_noun(n),
        Arg::Clause(c, _) => check_clause(c),
        Arg::Adj(_) | Arg::ClockHour { .. } => Ok(()),
    }
}

fn check_noun(n: &NounGroup) -> Result<(), &'static str> {
    if n.adjectives.len() > MAX_ADJECTIVES {
        return Err("more than three adjectives in a noun group");
    }
    if let (NounHead::Noun(lemma), Some(_)) = (&n.head, n.quantity) {
        if super::irregular::UNCOUNTABLE.contains(lemma) {
            return Err("a number on a mass noun needs a unit");
        }
    }
    if let Some(o) = n.of.as_deref() {
        check_noun(o)?;
    }
    if let Some(r) = n.relative.as_deref() {
        check_clause(r)?;
    }
    if let Some(a) = n.and.as_deref() {
        if super::order::is_placeholder_group(a) {
            return Err("the asked argument cannot be joined with \"and\"");
        }
        // three heads at most: "bread, stew and ale"
        if a.and.as_deref().is_some_and(|b| b.and.is_some()) {
            return Err("a noun group joins three heads at most");
        }
        check_noun(a)?;
    }
    Ok(())
}

/// The number of clauses on the longest path from this one, this one included.
fn depth(c: &Clause) -> usize {
    let in_args = c.args.iter().map(|(_, a)| arg_depth(a));
    let in_adjuncts = c.adjuncts.iter().map(|(_, a)| arg_depth(a));
    let joined = c.joined.iter().map(|(_, j)| depth(j));
    let nested = in_args.chain(in_adjuncts).chain(joined).max().unwrap_or(0);
    1 + nested
}

fn arg_depth(a: &Arg) -> usize {
    match a {
        Arg::Noun(n) => noun_depth(n),
        Arg::Clause(c, _) => depth(c),
        Arg::Adj(_) | Arg::ClockHour { .. } => 0,
    }
}

fn noun_depth(n: &NounGroup) -> usize {
    let of = n.of.as_deref().map_or(0, noun_depth);
    let relative = n.relative.as_deref().map_or(0, depth);
    let and = n.and.as_deref().map_or(0, noun_depth);
    of.max(relative).max(and)
}

/// A trivial language for tests: its plan is the message itself, and its text is the message's
/// canonical text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EchoLanguage;

impl crate::plan::Language for EchoLanguage {
    type Plan = crate::mcl::Message;

    fn plan(
        &self,
        m: &crate::mcl::Message,
        _cx: &crate::mcl::Context,
        _manner: crate::mcl::Manner,
    ) -> Option<crate::mcl::Message> {
        Some(m.clone())
    }

    fn words(&self, p: &crate::mcl::Message) -> String {
        p.spell()
    }

    fn read(&self, text: &str, _cx: &crate::mcl::Context) -> Vec<(crate::mcl::Message, crate::plan::Span)> {
        match crate::mcl::Message::parse(text) {
            Ok(m) => {
                let len = u16::try_from(text.len()).unwrap_or(u16::MAX);
                vec![(m, crate::plan::Span { start: 0, len })]
            }
            Err(_) => Vec::new(),
        }
    }

    fn meaning(&self, p: &crate::mcl::Message, _cx: &crate::mcl::Context) -> crate::mcl::Message {
        p.clone()
    }
}
