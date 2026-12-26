//! The five families of questions answered from the evidence the town keeps (packet P32c): movement and reach,
//! obligations and holdings, ways and suppositions now; making and care, common work and people follow with their
//! evidence. The entry reads the MESSAGE of a question (act, root event, who fills which role, tense), never words.
//!
//! `answer` gives `None` for a message that is not a question of these families; the older path goes on then. A
//! question of a family gets an honest answer even when nothing is known ("I can't say."), never `None`.
//!
//! A question about a third person is not a question about the one asked: every matcher reads the roles first, and
//! says in its comment the look-alike it must not take.
#![allow(dead_code)]

use kernel::{GameTime, PersonId};
use lingua::response::Response;
use lingua::say::{Np, Say};
use lingua::acts::Act;
use lingua::marks::Register;
use lingua::speech_plan::SpeechPlan;
use lingua::mcl::{self, legend, Attrs, Concept, Ent, Message, Node, NodeId, Op, Role, Tense};

use super::modes::{Family, Mode, Modes};
use super::Said;
use crate::memory::Memory;
use crate::reply::Trade;
use crate::speech::Ground;

/// What a promise or a loan between the asker and the resident stands at, as `speech/obligations.rs` gives it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum DebtKind {
    /// A promise of goods or coins: said, and kept only when delivered.
    Promise,
    /// A loan: the borrower owes the thing back.
    Loan,
}

/// Where a debt stands.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum DebtState {
    Open,
    Due,
    Overdue,
    Kept,
}

/// A small copy of one debt between the resident and the asker. A debt of a third person is never in the slice.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Debt {
    pub kind: DebtKind,
    /// The legend concept of the thing, when the record names one.
    pub what: Option<Concept>,
    pub by: PersonId,
    pub to: PersonId,
    pub due_day: u32,
    pub state: DebtState,
}

/// What a question of these families is given.
pub(crate) struct Ask<'a> {
    pub me: PersonId,
    pub asker: PersonId,
    pub now: GameTime,
    /// The hour the question was heard.
    pub heard: GameTime,
    pub reg: Register,
    pub g: &'a Ground<'a>,
    pub memory: Option<&'a Memory>,
    pub debts: &'a [Debt],
    /// What `methods::how` needs to price a good (added to the packet's list: the search takes a `Trade`).
    pub tr: &'a Trade<'a>,
    /// The task chain (leader, tasks, decrees): what a resident was told of tasks and orders. `None` where the town has none.
    pub chain: Option<&'a crate::chain::Chain>,
    /// What the residents remember of their talks. `None` where none is kept.
    pub episodes: Option<&'a crate::episodes::Episodes>,
    /// The language the answer is worded and read in.
    pub tongue: &'a dyn lingua::bridge::Tongue,
}

/// The answer: the plan with its full message, and the record it rests on when one does.
pub(crate) struct Reply {
    pub plan: SpeechPlan,
    pub source: Option<u64>,
    /// The fixed words of the answer, when the composer has none for its meaning.
    pub words: Option<Response>,
    /// What the answer rests on.
    pub basis: crate::basis::Basis,
    /// The reason of a refusal, to be remembered at delivery.
    pub why: Option<Message>,
}

/// What an answer leaves beside its plan, for the part of the reply that says it.
#[derive(Clone, Debug, Default)]
pub(crate) struct Beside {
    /// An admitted news event and the optional second event after the main part.
    pub event: Option<super::news::Event>,
    pub extra_event: Option<(usize, super::news::Event)>,
    pub source: Option<u64>,
    pub words: Option<Response>,
    /// What the part rests on, when the answer says (docs/lingua.md 22.16).
    pub basis: crate::basis::Basis,
    /// The reason of a refusal or a choice, to be remembered as a decision at delivery.
    pub why: Option<lingua::mcl::Message>,
    /// Parts of the answer after the main one, each with its ground (a canon answer of two sentences).
    pub more: Vec<(SpeechPlan, crate::basis::Basis)>,
}

impl Reply {
    pub(crate) fn of(say: Say) -> Option<Reply> {
        Some(Reply { plan: say.said(), source: None, words: None, basis: crate::basis::Basis::Unset, why: None })
    }

    pub(crate) fn fixed(a: &Ask, words: Response) -> Option<Reply> {
        Some(Reply { plan: words.plan(a.reg), source: None, words: Some(words), basis: crate::basis::Basis::Unset, why: None })
    }
}

/// Who or what a slot of the question holds, as the town reads it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) enum Who {
    /// The one asked.
    Me,
    /// The one who asks.
    Asker,
    /// Somebody else: a third person.
    Person(PersonId),
    /// What the question asks for.
    Asked,
    Thing(u32),
    Place(u32),
    /// A kind spoken of, no particular one ("the axe").
    Kind(Concept),
    /// Nothing is there, or the message has no word for it.
    Other,
}

/// The root event of a question, with its roles read.
pub(crate) struct Event<'m> {
    pub m: &'m Message,
    pub concept: Concept,
    /// The event stands under a `Not` (row 9: "open" is `Not(Be Shut)`; row 13: "kept" is `Not(BreakPromise)`).
    pub negated: bool,
    roles: &'m [(Role, NodeId)],
    pub attrs: Attrs,
}

impl<'m> Event<'m> {
    /// The event at one node, for a question whose root is an operator (row 45: the condition of an `If`).
    pub(crate) fn at(m: &'m Message, i: usize) -> Option<Event<'m>> {
        match m.nodes.get(i)? {
            Node::Ev { concept, roles, attrs } => Some(Event { m, concept: *concept, negated: false, roles, attrs: *attrs }),
            _ => None,
        }
    }

    pub(crate) fn of(m: &'m Message) -> Option<Event<'m>> {
        let ev = |node: &'m Node, negated: bool| match node {
            Node::Ev { concept, roles, attrs } => Some(Event { m, concept: *concept, negated, roles, attrs: *attrs }),
            _ => None,
        };
        match m.nodes.first()? {
            Node::Op { op: Op::Not, args } => ev(m.nodes.get(usize::from(args.first()?.0))?, true),
            root => ev(root, false),
        }
    }

    /// Whether the event is the legend concept of that name.
    pub(crate) fn is(&self, name: &str) -> bool {
        legend::name_of(self.concept) == name
    }

    pub(crate) fn node(&self, r: Role) -> Option<&'m Node> {
        let (_, id) = self.roles.iter().find(|(role, _)| *role == r)?;
        self.m.nodes.get(usize::from(id.0))
    }

    pub(crate) fn has(&self, r: Role) -> bool {
        self.roles.iter().any(|(role, _)| *role == r)
    }

    /// The slot as `Who`; `Other` when the role is empty.
    pub(crate) fn who(&self, a: &Ask, r: Role) -> Who {
        match self.node(r) {
            Some(Node::En(e)) => who_of(a, self.m, e),
            _ => Who::Other,
        }
    }

    /// Whether any role of the event is what the question asks for.
    pub(crate) fn asks(&self, r: Role) -> bool {
        matches!(self.node(r), Some(Node::En(Ent::Asked)))
    }

    /// Whether a role holds the one asked, as the message says it (`addressee`), without the town: for `mine`.
    pub(crate) fn is_me(&self, r: Role) -> bool {
        matches!(self.node(r), Some(Node::En(Ent::Addressee)))
    }

    pub(crate) fn past(&self) -> bool {
        matches!(self.attrs.tense, Some((Tense::Past, _)))
    }

    pub(crate) fn future(&self) -> bool {
        matches!(self.attrs.tense, Some((Tense::Future, _)))
    }
}

/// The person a name means to the resident: one it has met, or itself. A name of somebody it has never met means
/// nobody to it, so a question about them stays with the older answers ("I don't know ...").
pub(crate) fn person_named(a: &Ask, name: &str) -> Option<PersonId> {
    let people = &a.g.sim.world().people;
    let mine = people.get(a.me.index()).is_some_and(|p| p.name == name || p.name.split_whitespace().next() == Some(name));
    if mine { Some(a.me) } else { crate::hear::met(people, &a.g.soc.minds, a.me)(name) }
}

pub(crate) fn who_ent(a: &Ask, m: &Message, e: &Ent) -> Who {
    who_of(a, m, e)
}
fn who_of(a: &Ask, m: &Message, e: &Ent) -> Who {
    let person = |p: PersonId| if p == a.me { Who::Me } else if p == a.asker { Who::Asker } else { Who::Person(p) };
    match e {
        Ent::Addressee => Who::Me,
        Ent::Speaker => Who::Asker,
        Ent::Asked => Who::Asked,
        Ent::Person(p) => person(PersonId(*p)),
        Ent::Name(k) => m.names.get(usize::from(*k)).and_then(|n| person_named(a, n)).map_or(Who::Other, person),
        Ent::Thing(t) => Who::Thing(*t),
        Ent::Place(p) => Who::Place(*p),
        Ent::Desc { concept, .. } => Who::Kind(*concept),
        _ => Who::Other,
    }
}

/// The name a person is told by: "you" for the asker, "I" for the resident, else the name.
pub(crate) fn np_person(a: &Ask, p: PersonId) -> Option<Np> {
    if p == a.me {
        Some(Np::Speaker)
    } else if p == a.asker {
        Some(Np::Addressee)
    } else {
        a.g.sim.world().people.get(p.index()).map(|q| Np::Name(q.name.clone()))
    }
}

pub(crate) fn np_place(a: &Ask, p: kernel::PlaceId) -> Option<Np> {
    a.g.sim.world().places.get(p.index()).map(|q| Np::site(q.name.clone(), p.0))
}

/// A third person's name must be familiar to the resident and available to the visitor.
pub(crate) fn disclosed_person(a: &Ask, p: PersonId) -> Np {
    if p == a.me || p == a.asker {
        return np_person(a, p).unwrap_or(Np::Unknown);
    }
    if a.tr.known.is_some_and(|known| known.binary_search(&p.0).is_err()) {
        return Np::Unknown;
    }
    let own = super::own::Ask { me: a.me, asker: a.asker, now: a.now, reg: a.reg, g: a.g };
    super::day::nameable(&own, p.0).map_or(Np::Unknown, Np::Name)
}

/// The refusal that gives no hint of what is hidden: a bare "I can't say.".
pub(crate) fn cannot_say(a: &Ask) -> Option<Reply> {
    Reply::of(Say::new(Act::Assert, lingua::concepts::Concept::Say).agent(Np::Speaker).negated(true)
        .verb_group(None, None, mcl::Modality::Can).register(a.reg))
}

/// The refusal to tell of another's matter, with the reason the one asked has for it.
pub(crate) fn refuse(a: &Ask) -> Option<Reply> {
    let own = super::own::Ask { me: a.me, asker: a.asker, now: a.now, reg: a.reg, g: a.g };
    Some(Reply { plan: super::own::refuse_kin(&own), source: None, words: None,
        basis: crate::basis::Basis::SelfModel, why: super::own::refusal_reason(a.me, a.asker, a.g, true) })
}

/// The same answer, resting on the given ground.
pub(crate) fn resting(reply: Option<Reply>, basis: crate::basis::Basis) -> Option<Reply> {
    reply.map(|r| Reply { basis, ..r })
}

/// What a family of the registry does with the event it is asked: `Option<Reply>`, `None` for a question that is not its.
type Handler = fn(&Ask, &Event) -> Option<Reply>;

/// One row of the registry of the families `answer_traced` asks itself: the one place that says which module answers an
/// event, which module answers it negated and which module says the event is its. Not a second dispatcher: `run` and
/// `is_mine` read this table, and the order of the rows is the order of asking (`Family::ASKED`).
pub(crate) struct Row {
    pub family: Family,
    /// The answer to the event; `None` when the family has no answer to give it.
    pub answer: Handler,
    /// The answer to the event under a `Not`, for the two families that have rows for it.
    pub negated: Option<Handler>,
    /// Whether the event is of the rows of the family (by the concept and the roles of the message).
    pub mine: fn(&Event) -> bool,
}

pub(crate) const REGISTRY: [Row; Family::ASKED_COUNT] = [
    Row { family: Family::Going, answer: super::going::answer, negated: Some(super::going::answer_negated), mine: super::going::mine },
    Row { family: Family::Caring, answer: super::caring::answer, negated: None, mine: super::caring::mine },
    Row { family: Family::Common, answer: super::common::answer, negated: None, mine: super::common::mine },
    Row { family: Family::Social, answer: super::social::answer, negated: None, mine: super::social::mine },
    Row { family: Family::Quarrels, answer: super::quarrels::answer, negated: None, mine: super::quarrels::mine },
    Row { family: Family::Owing, answer: super::owing::answer, negated: Some(super::owing::answer_negated), mine: super::owing::mine },
    Row { family: Family::Ways, answer: super::ways::answer, negated: None, mine: super::ways::mine },
];

/// The row of a family; `None` for the families that are asked by their own entries (`Held`, `DisputeMatter`,
/// `buying::answer`, the query) and so have no row here: the reply reads their mode where it calls them.
pub(crate) fn row(family: Family) -> Option<&'static Row> {
    REGISTRY.iter().find(|r| r.family == family)
}

/// One family asked on one event: the negated rows go to the two families that have them.
fn run(family: Family, a: &Ask, e: &Event) -> Option<Reply> {
    let row = row(family)?;
    if e.negated { row.negated.and_then(|answer| answer(a, e)) } else { (row.answer)(a, e) }
}

/// What a handler's result is, read from the types that already carry it: `None` is no match; a reply whose plan is
/// `Act::Refuse` is a refusal, `Act::Clarify` a request to say it again or more clearly, any other act an answer. A
/// bare "I can't say." is an answer (an assertion of what the resident cannot say), not a refusal.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Verdict {
    NoMatch,
    Refusal,
    Clarification,
    Answer,
}

pub(crate) fn verdict(made: &Option<Reply>) -> Verdict {
    match made.as_ref().map(|r| &r.plan.utt.act) {
        None => Verdict::NoMatch,
        Some(Act::Refuse) => Verdict::Refusal,
        Some(Act::Clarify) => Verdict::Clarification,
        Some(_) => Verdict::Answer,
    }
}

/// What happened to a question in the families, for the lab's `/why`.
/// - `Answered`: a family in mode `Selected` gave the answer that is said.
/// - `Declined`: a family whose rows match the event (its `mine`) gave `None`. A question that is not of the family is
///   not `Declined`: `mine` says by the concept and the roles of the message whether the event is of its rows, and the
///   answer functions say what the evidence gives, so the two are told apart without a change of what they return.
/// - `Observed`: a family in mode `Observe` made an answer that is not said (the older one is).
/// - `Legacy`: the mode skipped a matching family.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Outcome {
    Answered(Family),
    Declined(Family),
    Observed(Family),
    Legacy(Family),
}

impl Outcome {
    pub fn fields(self) -> (&'static str, &'static str) {
        let (family, outcome) = match self {
            Self::Answered(family) => (family, "answered"),
            Self::Declined(family) => (family, "declined"),
            Self::Observed(family) => (family, "observed"),
            Self::Legacy(family) => (family, "legacy"),
        };
        (family.name(), outcome)
    }
}

/// Where the outcomes go: a cell the lab hands in, as `Trade.beside` is. Nothing is kept or computed when it is `None`.
pub(crate) type Trace<'t> = Option<&'t std::cell::RefCell<Vec<Outcome>>>;

fn note(trace: Trace, outcome: Outcome) {
    if let Some(cell) = trace {
        cell.borrow_mut().push(outcome);
    }
}

/// Apply a family's mode to an entry reached through a typed form or a supposition.
pub(crate) fn choose<T>(family: Family, modes: &Modes, trace: Trace, answer: impl FnOnce() -> Option<T>) -> Option<T> {
    match modes.get(family) {
        Mode::Legacy => {
            note(trace, Outcome::Legacy(family));
            None
        }
        mode => match answer() {
            Some(reply) if mode == Mode::Selected => {
                note(trace, Outcome::Answered(family));
                Some(reply)
            }
            Some(_) => {
                note(trace, Outcome::Observed(family));
                None
            }
            None => {
                note(trace, Outcome::Declined(family));
                None
            }
        },
    }
}

fn is_mine(family: Family, e: &Event) -> bool {
    row(family).is_some_and(|row| (row.mine)(e))
}

/// Select an answer and record the outcomes of the families asked.
pub(crate) fn answer_traced(a: &Ask, m: &Message, modes: &Modes, trace: Trace) -> Option<Reply> {
    if !matches!(m.act, mcl::Act::AskWh | mcl::Act::AskIf) {
        return None;
    }
    // A supposition is an `If` over events, the other questions are one event.
    if let Some(Node::Op { op: Op::If(_), .. }) = m.nodes.first() {
        return choose(Family::Ways, modes, trace, || super::ways::supposition(a, m));
    }
    let Some(e) = Event::of(m) else {
        return None;
    };
    walk(&Family::ASKED, modes, trace, |family| is_mine(family, &e), |family| run(family, a, &e))
}

/// Walks the families in order, each by its mode. A family that is `Legacy` is not asked; one that is `Observe` makes its
/// answer for the trace and the walk goes on; one that is `Selected` and gives anything (an answer, a refusal or a
/// request to clarify) ends the walk, so a family that refuses does not pass the question to the next one. Only a family
/// that gives nothing lets the next be asked.
fn walk<R>(families: &[Family], modes: &Modes, trace: Trace, mine: impl Fn(Family) -> bool, mut make: impl FnMut(Family) -> Option<R>) -> Option<R> {
    for &family in families {
        debug_assert!(family.asked(), "{} is not asked by event", family.name());
        let mode = modes.get(family);
        if mode == Mode::Legacy {
            if trace.is_some() && mine(family) {
                note(trace, Outcome::Legacy(family));
            }
            continue;
        }
        let made = make(family);
        match (mode, made) {
            (Mode::Observe, Some(_)) => note(trace, Outcome::Observed(family)),
            (Mode::Selected, Some(reply)) => {
                note(trace, Outcome::Answered(family));
                return Some(reply);
            }
            (_, None) if trace.is_some() && mine(family) => note(trace, Outcome::Declined(family)),
            _ => {}
        }
    }
    None
}

#[cfg(test)]
mod registry_tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    #[test]
    fn the_registry_has_one_row_for_each_asked_family_in_the_order_of_asking() {
        let rows: Vec<Family> = REGISTRY.iter().map(|r| r.family).collect();
        assert_eq!(rows, Family::ASKED.to_vec());
        for f in Family::ALL {
            assert_eq!(row(f).is_some(), f.asked(), "{}", f.name());
        }
        // Only the two families that have rows for a negated event say so.
        let negated: Vec<&str> = REGISTRY.iter().filter(|r| r.negated.is_some()).map(|r| r.family.name()).collect();
        assert_eq!(negated, ["going", "owing"]);
    }

    fn asked(modes: &Modes, mine: &[Family], gives: &[(Family, &'static str)]) -> (Option<&'static str>, Vec<Family>, Vec<Outcome>) {
        let cell = RefCell::new(Vec::new());
        let called = RefCell::new(Vec::new());
        let got = walk(
            &Family::ASKED,
            modes,
            Some(&cell),
            |f| mine.contains(&f),
            |f| {
                called.borrow_mut().push(f);
                gives.iter().find(|g| g.0 == f).map(|g| g.1)
            },
        );
        (got, called.into_inner(), cell.into_inner())
    }

    #[test]
    fn a_family_that_gives_nothing_lets_the_next_be_asked() {
        let (got, called, outcomes) = asked(&Modes::default(), &[Family::Going], &[(Family::Quarrels, "quarrel")]);
        assert_eq!(got, Some("quarrel"));
        assert_eq!(called, [Family::Going, Family::Caring, Family::Common, Family::Social, Family::Quarrels]);
        assert_eq!(outcomes, [Outcome::Declined(Family::Going), Outcome::Answered(Family::Quarrels)]);
    }

    #[test]
    fn a_family_that_refuses_openly_does_not_pass_the_question_on() {
        // The first family gives a refusal and the second would give an answer: only the first is asked.
        let (got, called, outcomes) = asked(&Modes::default(), &[], &[(Family::Going, "refusal"), (Family::Caring, "answer")]);
        assert_eq!(got, Some("refusal"));
        assert_eq!(called, [Family::Going]);
        assert_eq!(outcomes, [Outcome::Answered(Family::Going)]);
    }

    #[test]
    fn two_matching_families_with_one_switched_off_leave_the_other_to_answer() {
        let off = Modes::default().with(Family::Going, Mode::Legacy);
        let (got, called, outcomes) = asked(&off, &[Family::Going], &[(Family::Going, "going"), (Family::Caring, "caring")]);
        assert_eq!(got, Some("caring"));
        assert_eq!(called, [Family::Caring], "a family in Legacy is not asked at all");
        assert_eq!(outcomes, [Outcome::Legacy(Family::Going), Outcome::Answered(Family::Caring)]);
    }

    #[test]
    fn an_observed_family_is_recorded_and_the_walk_goes_on() {
        let seen = Modes::default().with(Family::Going, Mode::Observe);
        let (got, called, outcomes) = asked(&seen, &[], &[(Family::Going, "going"), (Family::Social, "social")]);
        assert_eq!(got, Some("social"));
        assert_eq!(called[0], Family::Going);
        assert_eq!(outcomes, [Outcome::Observed(Family::Going), Outcome::Answered(Family::Social)]);
    }

    #[test]
    fn with_nothing_matching_nothing_is_said_and_only_what_is_mine_is_declined() {
        let (got, called, outcomes) = asked(&Modes::default(), &[Family::Owing, Family::Ways], &[]);
        assert_eq!(got, None);
        assert_eq!(called.len(), Family::ASKED_COUNT);
        assert_eq!(outcomes, [Outcome::Declined(Family::Owing), Outcome::Declined(Family::Ways)]);
        let (got, called, outcomes) = asked(&Modes::LEGACY, &[Family::Caring], &[(Family::Caring, "caring")]);
        assert_eq!((got, called.is_empty(), outcomes), (None, true, vec![Outcome::Legacy(Family::Caring)]));
    }

    #[test]
    fn nothing_is_traced_when_no_trace_is_asked_for() {
        let calls = Cell::new(0);
        let got = walk(&Family::ASKED, &Modes::default(), None, |_| panic!("mine is read only for a trace"), |_| {
            calls.set(calls.get() + 1);
            None::<u8>
        });
        assert_eq!((got, calls.get()), (None, Family::ASKED_COUNT));
    }

    fn reply(say: Say) -> Option<Reply> {
        Reply::of(say)
    }

    #[test]
    fn the_verdict_tells_no_match_refusal_clarification_and_answer_apart() {
        use lingua::concepts::Concept;
        assert_eq!(verdict(&None), Verdict::NoMatch);
        assert_eq!(verdict(&reply(Say::bare(Act::Refuse))), Verdict::Refusal);
        assert_eq!(verdict(&reply(Say::bare(Act::Clarify))), Verdict::Clarification);
        assert_eq!(verdict(&reply(Say::new(Act::Assert, Concept::Be).agent(Np::Speaker))), Verdict::Answer);
    }
}


// ---- the forms of the talk (rows 36, 40, 42, 43, 44): the coordinator calls these from `interpret.rs` ----
/// "How well do you know Yora?" (`Form::Closeness`): the resident's own familiarity with that person.
pub(crate) fn acquaintance(a: &Ask, whom: PersonId) -> Option<Reply> {
    super::owing::acquaintance(a, whom)
}
/// "Are you waiting for someone?", or for `whom` (`Form::Waiting`).
pub(crate) fn waiting(a: &Ask, whom: Option<PersonId>) -> Option<Reply> {
    super::going::waiting(a, whom)
}
/// "Why did you walk away?" (`Form::WhyLeft`).
pub(crate) fn why_left(a: &Ask) -> Option<Reply> {
    super::going::why_left(a)
}
/// "What happened to the bread?" (`Form::TaskOutcome`).
pub(crate) fn task_outcome(a: &Ask, good: lingua::concepts::Concept) -> Option<Reply> {
    super::common::task_outcome(a, good)
}
/// "How can I get bread?" and "How could you get flour?" (`Form::Way`): `mine` is the asker's own want.
pub(crate) fn ways(a: &Ask, mine: bool, goods: lingua::concepts::Concept) -> Option<Reply> {
    super::ways::ways(a, mine, goods)
}
