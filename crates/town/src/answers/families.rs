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
use lingua::english::lead::Response;
use lingua::english::say::{Np, Say};
use lingua::english::{Act, Register, SpeechPlan};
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
}

/// The answer: the plan with its full message, and the record it rests on when one does.
pub(crate) struct Reply {
    pub plan: SpeechPlan,
    pub source: Option<u64>,
    /// The fixed words of the answer, when the composer has none for its meaning.
    pub words: Option<Response>,
}

/// What an answer leaves beside its plan, for the part of the reply that says it.
#[derive(Clone, Debug, Default)]
pub(crate) struct Beside {
    pub source: Option<u64>,
    pub words: Option<Response>,
    /// What the part rests on, when the answer says (docs/lingua.md#contracts-of-reading).
    pub basis: crate::basis::Basis,
    /// The reason of a refusal or a choice, to be remembered as a decision at delivery.
    pub why: Option<lingua::mcl::Message>,
    /// Parts of the answer after the main one, each with its ground (a canon answer of two sentences).
    pub more: Vec<(SpeechPlan, crate::basis::Basis)>,
}

impl Reply {
    pub(crate) fn of(say: Say) -> Option<Reply> {
        Some(Reply { plan: say.said(), source: None, words: None })
    }

    pub(crate) fn fixed(a: &Ask, words: Response) -> Option<Reply> {
        Some(Reply { plan: words.plan(a.reg), source: None, words: Some(words) })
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
    let own = super::own::Ask { me: a.me, asker: a.asker, now: a.now, reg: a.reg, g: a.g, intent: a.tr.intent };
    super::day::nameable(&own, p.0).map_or(Np::Unknown, Np::Name)
}

/// The refusal that gives no hint of what is hidden: a bare "I can't say.".
pub(crate) fn cannot_say(a: &Ask) -> Option<Reply> {
    Reply::of(Say::new(Act::Assert, lingua::english::Concept::Say).agent(Np::Speaker).negated(true)
        .verb_group(None, None, mcl::Modality::Can).register(a.reg))
}

/// One family asked on one event: the negated rows go to the two families that have them.
fn run(family: Family, a: &Ask, e: &Event) -> Option<Reply> {
    if e.negated {
        return match family {
            Family::Going => super::going::answer_negated(a, e),
            Family::Owing => super::owing::answer_negated(a, e),
            _ => None,
        };
    }
    match family {
        Family::Going => super::going::answer(a, e),
        Family::Caring => super::caring::answer(a, e),
        Family::Common => super::common::answer(a, e),
        Family::Social => super::social::answer(a, e),
        Family::Quarrels => super::quarrels::answer(a, e),
        Family::Owing => super::owing::answer(a, e),
        Family::Ways => super::ways::answer(a, e),
        // Asked by their own entries (`Held`, `DisputeMatter`, `buying::answer`), where the reply reads their mode.
        // `Own` and `People` are asked by their own arm of `respond_one` (`answers::query`).
        Family::Sources | Family::Exchange | Family::Own | Family::People | Family::Place | Family::News | Family::Time | Family::Holdings | Family::Plans | Family::Canon => None,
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
    match family {
        Family::Going => super::going::mine(e),
        Family::Caring => super::caring::mine(e),
        Family::Common => super::common::mine(e),
        Family::Social => super::social::mine(e),
        Family::Quarrels => super::quarrels::mine(e),
        Family::Owing => super::owing::mine(e),
        Family::Ways => super::ways::mine(e),
        Family::Sources | Family::Exchange | Family::Own | Family::People | Family::Place | Family::News | Family::Time | Family::Holdings | Family::Plans | Family::Canon => false,
    }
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
    for family in Family::ASKED {
        let mode = modes.get(family);
        if mode == Mode::Legacy {
            if trace.is_some() && is_mine(family, &e) {
                note(trace, Outcome::Legacy(family));
            }
            continue;
        }
        let made = run(family, a, &e);
        match (mode, made) {
            (Mode::Observe, Some(_)) => note(trace, Outcome::Observed(family)),
            (Mode::Selected, Some(reply)) => {
                note(trace, Outcome::Answered(family));
                return Some(reply);
            }
            (_, None) if trace.is_some() && is_mine(family, &e) => note(trace, Outcome::Declined(family)),
            _ => {}
        }
    }
    None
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

/// "How can I get bread?" and "How could you get flour?" (`Form::Way`): `mine` is the asker's own want.
pub(crate) fn ways(a: &Ask, mine: bool, goods: lingua::english::Concept) -> Option<Reply> {
    super::ways::ways(a, mine, goods)
}
