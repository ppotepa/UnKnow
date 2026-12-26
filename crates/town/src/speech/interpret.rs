//! Resolve a player's turn once, in the listener's context before learning it.
use super::*;
use lingua::asked as dialogue;
use lingua::asked::{Form, Goods, Kin, Notice, Payment, Personal, Route};
use reply::{Dialogue, Family, Known};

mod carried;
mod completed;
mod exchange;
mod further;
mod goods;
mod history;
mod lift;
mod one;
mod order;
mod outcome;
mod place;
mod select;
mod taken;
mod topic;

#[cfg(test)]
use select::{same_answer_issue, same_questions, select_questions};
use one::OneTurn;
#[allow(unused_imports)] // the switch of the message route: read by tests and the lead's wiring
pub(crate) use lift::{message_route, set_message_route};
use exchange::ExchangeView;
pub(super) use exchange::current_quote;

/// A location that the completed reply licenses a follow-up to ask about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum LocationTopic {
    OwnWork(kernel::PlaceId),
}

impl LocationTopic {
    pub(super) fn delivered(message: &lingua::mcl::Message, person: &world::Person, at: GameTime) -> Option<Self> {
        use lingua::mcl::{legend, Act, Aspect, Ent, Modality, Node, Role, Tense};
        let Node::Ev { concept, roles, attrs } = message.nodes.first()? else { return None };
        let role = |want| message.nodes.get(usize::from(roles.iter().find(|(role, _)| *role == want)?.1.0));
        if message.act != Act::Assert || attrs.negative || attrs.aspect != Some(Aspect::Ongoing)
            || attrs.tense.is_some_and(|(tense, _)| tense != Tense::Now)
            || attrs.modality != Modality::None || legend::name_of(*concept) != "Go"
            || role(Role::Agent) != Some(&Node::En(Ent::Speaker)) {
            return None;
        }
        let goal = match role(Role::Goal) {
            None | Some(Node::En(Ent::Unknown)) => role(Role::Place),
            goal => goal,
        };
        let Node::En(Ent::Desc { concept, .. }) = goal? else { return None };
        if legend::name_of(*concept) != "Work" || person.routine.is_empty() {
            return None;
        }
        let minute = (at.hour() * 60 + at.minute()) as u16;
        let slot = person.slot_at(minute);
        (slot.activity == world::Activity::Work && slot.place == person.work).then_some(Self::OwnWork(slot.place))
    }

    pub(super) fn place(self) -> kernel::PlaceId {
        match self { Self::OwnWork(place) => place }
    }
}

/// What the player can point back to in the next turn. Never filled by a
/// planned, cancelled, overheard or inaudible reply.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Anchor {
    #[default]
    None,
    Price { stack: u32, qty: u32, coins: u32 },
    Loan { item: Concept, ground: reply::LoanGround },
    Buyer { item: Concept, qty: Option<u32>, interested: bool },
    NoStock { item: Concept, lied: bool },
    NoWares,
    News,
    Place { destination: Concept, query: Route, id: Option<u32> },
    Work(dialogue::Work, Option<u32>),
    Address(Concept),
    Family(Concept),
    AbsentKin(Concept),
    Correction(dialogue::Detail),
    Dispute,
    Referral(Concept),
    /// The resident asked what is offered to it. No goods are in focus.
    Offering,
    Words,
}

/// Who can challenge what the speaker actually said. Keeping this trace
/// cannot revive a referent or a price from a previous exchange.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Claim {
    pub proposition: Option<Box<lingua::mcl::Message>>,
    pub by: PersonId,
    pub to: PersonId,
    pub question: Option<u64>,
    pub lied: bool,
    pub interrupted: bool,
    pub reminded: bool,
}

impl Claim {
    pub(super) fn shared(&self, by: PersonId, to: PersonId) -> bool {
        self.by == by && self.to == to
    }

    pub(super) fn after(self, turn: Dialogue, recalled: Option<u64>, disputing: bool) -> Option<Self> {
        match turn {
            Dialogue::Challenge { lied: Some(_), .. } => Some(self),
            Dialogue::Rephrase | Dialogue::All { claims: Some(true) } if disputing => Some(self),
            Dialogue::Referral { matched: false, .. } if !self.interrupted =>
                Some(Self { interrupted: true, ..self }),
            _ if recalled.is_some() && self.question == recalled && !self.reminded => Some(Self { reminded: true, ..self }),
            _ => None,
        }
    }
}

impl Anchor {
    fn site(self) -> Option<Concept> {
        match self {
            Self::Place { destination, .. } => Some(destination),
            Self::Work(work, _) => work.site(),
            Self::Address(Concept::Work) => Some(Concept::Work),
            _ => None,
        }
    }

    fn site_id(self) -> Option<u32> {
        match self {
            Self::Place { id, .. } | Self::Work(_, id) => id,
            _ => None,
        }
    }

    pub(super) fn delivered(previous: Self, dialogue: Dialogue, plan: &SpeechPlan, lied: bool, loan: Option<reply::LoanGround>) -> Self {
        match dialogue {
            Dialogue::CheckWord(d) if plan.utt.act == Act::Clarify => return Self::Correction(d),
            // The terms still in focus are those of the whole lot, even after a question about a single unit.
            Dialogue::QuoteDetail { offer, scope } if plan.utt.act == Act::Assert => {
                let price = Self::Price { stack: offer.thing.0, qty: u32::from(offer.qty), coins: offer.coins };
                let matches = offer.detail(scope).is_some_and(|(_, qty, coins)| {
                    plan.utt.content.as_ref().is_some_and(|c| c.pred == Concept::Cost && !c.neg && c.qty == Some(qty) && c.coins == Some(coins))
                });
                return if matches && (previous == price || previous == Self::Words) { previous } else { Self::None };
            }
            // Confirming the size of an existing lot does not issue a price.
            // The speaker and recipient were checked again in reply::conversation.
            Dialogue::QuoteSize { offer, .. } if plan.utt.act == Act::Assert => {
                let expected = Self::Price { stack: offer.thing.0, qty: u32::from(offer.qty), coins: offer.coins };
                return if previous == expected && plan.utt.content.as_ref().is_some_and(|c|
                    c.pred == Concept::Cost && !c.neg && c.qty == Some(u32::from(offer.qty)) && c.coins == Some(offer.coins)
                ) { previous } else { Self::None };
            }
            Dialogue::Route { destination, query } if plan.utt.act == Act::Assert => {
                let id = plan.utt.content.as_ref().and_then(|c| c.frame.as_ref())
                    .and_then(|frame| frame.message.as_ref()).and_then(|m| m.nodes.iter().find_map(|node| match node {
                        lingua::mcl::Node::En(lingua::mcl::Ent::Place(id)) => Some(*id),
                        _ => None,
                    }));
                return Self::Place { destination, query, id };
            }
            Dialogue::Site { id, kind, query } if plan.utt.act == Act::Assert =>
                return Self::Place { destination: kind, query, id: Some(id) },
            Dialogue::Work(query, site) if plan.utt.act == Act::Assert && query.site().is_some() =>
                return Self::Work(query, site),
            Dialogue::Residence(_) if plan.utt.act == Act::Assert && plan.utt.content.is_some() =>
                return Self::Address(Concept::Home),
            Dialogue::Kin(Kin::Housemates, _) => return Self::None,
            Dialogue::Kin(_, subject) if plan.utt.act == Act::Assert => {
                if plan.utt.content.as_ref().is_some_and(|c| c.pred == Concept::Have && c.neg) {
                    return Self::AbsentKin(subject);
                }
                return Self::Family(subject);
            }
            Dialogue::Whole => return previous,
            Dialogue::Challenge { .. } => return Self::Dispute,
            Dialogue::Notice(Notice::News | Notice::More | Notice::Today) if plan.utt.act == Act::Assert => return Self::News,
            Dialogue::Rephrase | Dialogue::All { claims: Some(true) } if previous == Self::Dispute => return previous,
            Dialogue::Referral { matched: false, .. } => return Self::None,
            Dialogue::WaresReason => return Self::None,
            Dialogue::Rephrase | Dialogue::All { .. } | Dialogue::UnresolvedRecall => return Self::None,
            Dialogue::Payment(Payment::Repay) if matches!(previous, Self::Loan { .. }) => return previous,
            _ => {}
        }
        if let Some(c) = &plan.utt.content {
            if !lied && plan.utt.act == Act::Assert && !c.neg && c.agent == Arg::Speaker && matches!(c.place, Arg::Name(_)) {
                if c.pred == Concept::WorkV { return Self::Address(Concept::Work); }
                if c.pred == Concept::Live { return Self::Address(Concept::Home); }
            }
            if let Some(ground) = loan.filter(|_| plan.utt.act == Act::Refuse && c.pred == Concept::Lend) {
                if c.coins.is_some() { return Self::Loan { item: Concept::Coin, ground }; }
                if let Arg::Thing { concept: item, .. } = c.thing { return Self::Loan { item, ground }; }
            }
            if !lied && plan.utt.act == Act::Assert && c.pred == Concept::Sell && c.neg && c.agent == Arg::Speaker && c.place == Arg::None
                && matches!(c.thing, Arg::Thing { concept: Concept::Thing, referent: None, .. }) {
                return Self::NoWares;
            }
            // "I don't have bread." and "I don't sell baskets.": a ware named that is not to be had here.
            if plan.utt.act == Act::Assert && matches!(c.pred, Concept::Have | Concept::Sell) && c.neg && c.agent == Arg::Speaker {
                if let Arg::Thing { concept, .. } = c.thing {
                    if reply::kind_of(concept).is_some() { return Self::NoStock { item: concept, lied }; }
                }
            }
            if matches!(plan.utt.act, Act::Assert | Act::Offer) && c.pred == Concept::Buy && c.agent == Arg::Speaker {
                match c.thing {
                    // "I'm not looking to buy anything": no goods are in focus.
                    Arg::Thing { concept: Concept::Thing, .. } => return Self::None,
                    Arg::Thing { concept: item, .. } => return Self::Buyer { item, qty: c.qty, interested: !c.neg },
                    _ => {}
                }
            }
            // "I want to buy flour": the goods are the patient of the wish.
            if plan.utt.act == Act::Assert && c.pred == Concept::Want && c.agent == Arg::Speaker && !c.neg
                && matches!(c.thing, Arg::Thing { concept: Concept::Buy, .. }) {
                if let Arg::Thing { concept: item, .. } = c.patient {
                    return Self::Buyer { item, qty: c.qty, interested: true };
                }
            }
            if matches!(plan.utt.act, Act::AskWh(_)) && c.pred == Concept::Sell && c.agent == Arg::Addressee && c.thing == Arg::Asked {
                return Self::Offering;
            }
            if plan.utt.act == Act::Assert && c.pred == Concept::Cost && !c.neg {
                if let (Arg::Thing { referent: Some(stack), .. }, Some(coins)) = (&c.thing, c.coins) {
                    return Self::Price { stack: *stack, qty: c.qty.unwrap_or(1), coins };
                }
            }
            if plan.utt.act == Act::Request && c.pred == Concept::Ask {
                if let Arg::Thing { concept, .. } = c.patient {
                    return Self::Referral(concept);
                }
            }
        }
        // An answer that names a place (who works there) leaves the place of the talk where it was: "it" and "there" still
        // mean the place asked about before.
        if let (Self::Place { .. }, Some(c)) = (previous, &plan.utt.content) {
            if plan.utt.act == Act::Assert && matches!(c.place, Arg::Name(_) | Arg::Thing { referent: Some(_), .. }) {
                return previous;
            }
        }
        match plan.utt.act {
            Act::Clarify if dialogue == Dialogue::Ordinary => Self::Words,
            _ => Self::None,
        }
    }
}

/// Carried as far as delivery. A later change of focus cannot rebind the
/// original question or turn a fragment into an instruction.
#[derive(Default)]
pub(super) struct Reading {
    pub before: Before,
    pub graph: Option<String>,
    pub reader: Option<&'static str>,
    pub relative: Option<super::relatives::Input>,
    pub dialogue: Dialogue,
    /// A complete question can be deferred even after the speaker has
    /// left. Do not recover a fragment from the last conversation.
    pub independent: bool,
    pub gap: Option<Trouble>,
    pub completed: Option<String>,
    pub level: Option<u8>,
}

/// Keep the final issue in the normal focus position. Any earlier
/// question retains its own binding from before this turn was heard.
#[derive(Clone, Copy)]
#[repr(u8)]
pub(super) enum Binding { Quote, Lender, Destination, Job, Farewell, Introduction, Gift }

impl Binding {
    pub(super) fn permits(self, deed: &Deed, sale: Option<(ThingId, u16, u32)>) -> bool {
        match (self, deed) {
            (Self::Quote, Deed::Sell { thing, qty, coins }) => sale == Some((*thing, *qty, *coins)),
            (Self::Lender, Deed::Lend { .. }) | (Self::Destination, Deed::Promise { .. })
            | (Self::Job, Deed::TakeUp { .. } | Deed::TakeOffer { .. }) | (Self::Farewell, Deed::Leave)
            | (Self::Introduction, Deed::Named) | (Self::Gift, Deed::TakeMeat) => true,
            _ => false,
        }
    }
}

/// Whether a turn is the one move of putting forward `sum` coins.
fn bids(turn: &lingua::plan::turn::Turn, sum: u32) -> bool {
    use lingua::mcl::{legend, Act as M, Node};
    let [m] = turn.moves.as_slice() else { return false };
    // "Would you take three coins?" puts the sum forward in the form of a question
    matches!(m.scope, lingua::plan::turn::Scope::Direct | lingua::plan::turn::Scope::Asked) && m.meaning.act == M::Propose
        && matches!(m.meaning.nodes.first(), Some(Node::Ev { concept, attrs, .. }) if legend::name_of(*concept) == "Pay" && !attrs.negative)
        && m.meaning.nodes.iter().all(|n| !matches!(n, Node::Nu { n, coins } if !coins || *n != sum))
}

/// A departure is a complete direct move. A courtesy or a local refusal may accompany
/// it, but a question, a proposed transaction or another reading cannot authorize it.
fn says_goodbye(graph: &lingua::plan::TurnReadings, a: &Analysis, text: &str) -> bool {
    use lingua::mcl::Act as M;
    use lingua::plan::turn::Scope;
    if !a.readings.first().into_iter().chain(&a.sentences).any(|r| r.utt.act == Act::Farewell && r.confidence >= 50) {
        return false;
    }
    let turn = match graph.only() {
        Some(turn) => turn,
        // A courtesy ("Thanks. I'll see you around.") can leave a gap from a
        // discarded parse on precisely the farewell both readers did recover.
        None => {
            let [turn] = graph.turns.as_slice() else { return false };
            let [thanks, bye] = turn.moves.as_slice() else { return false };
            if graph.truncated || thanks.meaning.act != M::Thank || bye.meaning.act != M::Farewell
                || !matches!(graph.gaps.as_slice(), [lingua::plan::Gap::Unsupported(span)] if *span == bye.source)
                || !matches!(a.sentences.as_slice(), [t, b] if t.utt.act == Act::Thank && b.utt.act == Act::Farewell
                    && t.confidence >= 50 && b.confidence >= 50)
            {
                return false;
            }
            turn
        }
    };
    let line = text.trim();
    // The compatibility reader can silently skip a sentence and still give
    // the whole line to a social formula. Do not treat that as a complete turn.
    let clauses = line.split(['.', '!']).filter(|s| s.chars().any(char::is_alphanumeric)).count();
    if clauses > turn.moves.len() || line.contains(['?', '…', ':']) || line.contains("...")
        || line.trim_end_matches(['.', '!']).ends_with(['\'', '’', '"', '”'])
        || a.unsupported.is_some() || a.ambiguous_ref || a.seq.tie().is_some()
        || !a.unknown.is_empty() || !a.class_only.is_empty() || !a.missing.is_empty()
    {
        return false;
    }
    turn.moves.iter().any(|m| m.meaning.act == M::Farewell)
        && turn.moves.iter().all(|m| m.scope == Scope::Direct && m.meaning.validate().is_ok()
            && matches!(m.meaning.act, M::Thank | M::Refuse | M::Deny | M::Farewell))
}

pub(super) fn binding(graph: &lingua::plan::TurnReadings, a: &Analysis, dialogue: &Dialogue, text: &str) -> Option<Binding> {
    if says_goodbye(graph, a, text) { return Some(Binding::Farewell); }
    bound_move(graph, a, dialogue, text)
}

fn bound_move(graph: &lingua::plan::TurnReadings, a: &Analysis, dialogue: &Dialogue, text: &str) -> Option<Binding> {
    use lingua::mcl::{Act as M, Ent, Node, Role};
    use lingua::plan::turn::{Open, Scope};
    use lingua::plan::Gap;
    let utt = &a.readings.first()?.utt;
    if graph.truncated || a.ambiguous_ref || a.unsupported.is_some() { return None; }
    // The full dialogue construction has resolved a count, plural or counteroffer
    // against one delivered quote. The isolated sentence reader lacks that lot.
    if matches!(dialogue, Dialogue::Take(_)) || utt.act == Act::Propose {
        let c = utt.content.as_ref()?;
        if c.neg || c.link.is_some() || c.agent != Arg::Speaker { return None; }
        let form = crate::speech::default_tongue().form_of(text);
        // "I'll take two.": the goods of the count are those of the open quote
        let plural = matches!(form, Some(Form::TakeCount(_) | Form::Goods { action: Goods::Take { .. }, .. }));
        let resolved = match (utt.act, c.pred, form) {
            (Act::Propose, Concept::Pay, Some(Form::Counter(n) | Form::Goods { action: Goods::ReviseSum, count: Some(n), .. })) =>
                c.coins == Some(n) && n > 0,
            (Act::Promise, Concept::Take, Some(Form::TakeSingle | Form::TakeCount(_) | Form::Goods { action: Goods::Take { .. }, .. })) =>
                matches!(dialogue, Dialogue::Take(_)),
            _ => false,
        };
        // a reading weaker than the first is no second choice, and what a sum is offered for is the lot of the open quote
        let best: Vec<_> = graph.turns.iter().take_while(|t| t.confidence == graph.turns[0].confidence).collect();
        let offered = utt.act == Act::Propose;
        // "How about 2 coins?": the form covers the whole line and says the sum; the goods it is for are those of the one open
        // quote, so that the line does not name them is no gap.
        if resolved && offered && (matches!(dialogue, Dialogue::Take(_)) || matches!(c.thing, Arg::Thing { referent: Some(_), .. })) && (best.is_empty() || best.iter().any(|t| c.coins.is_some_and(|n| bids(t, n)))) {
            return Some(Binding::Quote);
        }
        if resolved && best.len() <= 1
            && graph.gaps.iter().all(|g| match g {
                Gap::Conversion(_) => graph.turns.is_empty(),
                Gap::Missing(Role::Theme) => plural || graph.turns.is_empty(),
                Gap::Unknown(_) => plural,
                _ => false,
            })
            && best.iter().all(|t| matches!(t.moves.as_slice(), [m] if m.proposes()
                && m.meaning.validate().is_ok() && m.slots.iter().all(|s| s.event.0 == 0 && s.role == Role::Theme
                    && (s.open == Open::Anaphor || (plural || offered) && matches!(s.open, Open::Unknown | Open::Missing))))) {
            return Some(Binding::Quote);
        }
    }
    let turn = graph.only()?;
    // A courtesy or a question beside the one move that acts ("Nice to meet you. My name is Anna.", "I am Anna. Who are you?") binds
    // nothing and takes nothing away: the line binds what its one other move binds.
    // A line of one move keeps it, whatever it is: only a move beside another is set aside.
    let mut acting: Vec<_> = turn.moves.iter().filter(|m| turn.moves.len() == 1 || !(m.scope == Scope::Direct && matches!(m.meaning.act, M::Greet | M::Thank | M::AskIf | M::AskWh))).collect();
    // The same thing said twice is one thing.
    acting.dedup_by(|a, b| a.meaning == b.meaning && a.scope == b.scope);
    let [mv] = acting.as_slice() else { return None };
    let mv = *mv;
    if mv.scope != Scope::Direct || mv.meaning.validate().is_err() { return None; }
    let Node::Ev { concept, attrs, .. } = mv.meaning.nodes.first()? else { return None };
    if attrs.negative { return None; }
    let name = lingua::mcl::legend::name_of(*concept);
    let c = utt.content.as_ref()?;
    if c.neg || c.link.is_some() { return None; }
    let slot = |role, open| matches!(mv.slots.as_slice(), [s] if s.event.0 == 0 && s.role == role && s.open == open);
    // The name the message gives is one of its names: "My name is Anna" (Introduce, Have), "I am Anna" (Assert, Be).
    let says_name = mv.meaning.nodes.iter().any(|n| matches!(n, Node::En(Ent::Name(k)) if mv.meaning.names.get(usize::from(*k)).is_some()));
    match (mv.meaning.act, name, utt.act, c.pred) {
        (M::Promise, "Take", Act::Promise, Concept::Take) if slot(Role::Theme, Open::Anaphor) && c.agent == Arg::Speaker => Some(Binding::Quote),
        // "I will buy a loaf.": the purchase said as a statement orders (`carried::ordered`)
        (M::Assert | M::Promise, "Buy", Act::Promise, Concept::Take) | (M::Request, "Have", Act::Promise, Concept::Take) if c.agent == Arg::Speaker => Some(Binding::Quote),
        (M::Request, "Borrow", Act::Request, Concept::Borrow) if slot(Role::Source, Open::Missing) && c.agent == Arg::Speaker => Some(Binding::Lender),
        // "I will bring you hides." names to whom and what, if not how many
        (M::Promise, "Bring", Act::Promise, Concept::Bring) if (slot(Role::Goal, Open::Missing) || c.patient == Arg::Addressee && matches!(c.thing, Arg::Thing { .. }) && mv.slots.iter().all(|s| s.role == Role::Theme)) && c.agent == Arg::Speaker => Some(Binding::Destination),
        (M::Offer, "Do", Act::Offer, Concept::Do) if slot(Role::Theme, Open::Anaphor) && c.agent == Arg::Speaker => Some(Binding::Job),
        // "I want that job.", "I'll take the job.": the job named takes up the offer that was told (`reply::take_offer`).
        (M::Assert | M::Promise, "Want" | "Take" | "Do", Act::Assert | Act::Promise, Concept::Want | Concept::Take | Concept::Do)
            if mv.slots.is_empty() && c.agent == Arg::Speaker && matches!(c.thing, Arg::Thing { concept: Concept::Job | Concept::Work, .. }) => Some(Binding::Job),
        (M::Assert, "Be", Act::Assert, Concept::Be) if mv.slots.is_empty() => Some(Binding::Introduction),
        (M::Assert, "Have", Act::Assert, Concept::Have) if mv.slots.is_empty() && crate::answers::takeup::meat_gift(utt.act, c) => Some(Binding::Gift),
        // The reader gives the speaker's own name as a name predicate, whatever the words ("My name is", "I am", "I'm called").
        (M::Introduce | M::Assert, _, Act::Assert, Concept::Name) if mv.slots.is_empty() && c.owner == Arg::Speaker && says_name => Some(Binding::Introduction),
        _ => None,
    }
}

#[derive(Default)]
#[derive(Clone)]
pub(super) struct Before {
    pub binding: Option<Binding>,
    pub sale: Option<(ThingId, u16, u32)>,
    pub greet: bool,
    /// The line mends the last request: what it asks takes the place of what that one held open.
    pub replaces: bool,
    /// The visitor turned down how the last line was taken, and says again what was meant.
    pub denies: bool,
    pub information_only: bool,
    pub question: Option<Box<(Analysis, Dialogue)>>,
    pub extra_questions: Vec<(Analysis, Dialogue)>,
    pub composition: Option<String>,
    pub spans: Vec<(usize, usize)>,
    attention: u8,
}

impl Before {
    /// What a pending reply keeps of this reading. A line not understood keeps nothing of what it would have bound
    /// (a quote, a sale, a question, a composition) but the ban on deeds: `information_only` is set exactly for a
    /// blurred or unclear line of a visitor, and dropping it at the reply would let that line reach a deed (card D02).
    pub(super) fn for_delivery(self, understood: bool) -> Before {
        if understood {
            return self;
        }
        let mut kept = Before::default();
        kept.information_only = self.information_only;
        kept
    }
}

pub(super) struct Choice {
    pub analysis: Analysis,
    pub reading: Reading,
    pub trace: Option<String>,
}

/// An explicit indefinite purchase inquiry needs no lot from the previous turn.
pub(super) fn purchase_inquiry(read: &lingua::plan::TurnReadings, text: &str, profile: Profile) -> Option<Choice> {
    use lingua::mcl::{Act as MAct, Ent, Node, Op, Role};
    let turn = read.only()?;
    let [mv] = turn.moves.as_slice() else { return None };
    let m = &mv.meaning;
    if mv.scope != lingua::plan::turn::Scope::Direct || turn.confidence < 50
        || mv.source != (text.len() - text.trim_start().len()..text.trim_end().len())
        || m.act != MAct::AskIf || m.validate().is_err() || !profile.reads(m) {
        return None;
    }
    let Node::Op { op: Op::Wants, args } = m.nodes.first()? else { return None };
    let [_, event] = args.as_slice() else { return None };
    if !mv.slots.iter().all(|s| s.event == *event && s.role == Role::Theme && s.open == lingua::plan::turn::Open::Indefinite) {
        return None;
    }
    let Node::Ev { roles, .. } = m.nodes.get(usize::from(event.0))? else { return None };
    if roles.len() != 2 || !roles.iter().any(|(role, id)| *role == Role::Agent
        && m.nodes.get(usize::from(id.0)) == Some(&Node::En(Ent::Addressee))) { return None; }
    let (_, theme) = roles.iter().find(|(role, _)| *role == Role::Theme)?;
    let Node::En(Ent::Desc { concept, given: false, count: None, qualities, of: None }) = m.nodes.get(usize::from(theme.0))? else { return None };
    if !qualities.is_empty() || lingua::mcl::legend::name_of(*concept) != "Thing" { return None; }
    use crate::answers::projection::{self, Theme};
    // The one core of the purchase intent: the same reading the ordinary path binds with.
    if !projection::purchase(m, false).is_some_and(|p| p.act == MAct::AskIf && p.theme == Theme::Open) { return None; }
    let analysis = if projection::native() {
        // What the Choice needs comes from the move's message; the message is not worded and read back.
        purchase_analysis(m, turn.confidence)
    } else {
        let plan = crate::speech::default_tongue().plan_of(m, lingua::marks::Register::Plain)?;
        Analysis::from_reading(lingua::speech_plan::Reading { utt: plan.utt, certainty: plan.certainty, confidence: turn.confidence })
    };
    Some(Choice { analysis, reading: Reading { reader: Some("turn"), dialogue: Dialogue::AskedToBuy,
        before: Before { information_only: true, ..Before::default() }, ..Reading::default() }, trace: None })
}

/// The analysis of a bound purchase inquiry, made from the message itself: the buyer is the one asked and the message
/// stands as the frame's, which is what `speech::heard` reads back.
fn purchase_analysis(m: &lingua::mcl::Message, confidence: u8) -> Analysis {
    use crate::answers::projection::Theme;
    use lingua::acts::Act;
    use lingua::say::Arg;
    use lingua::speech_plan::{Content, Frame, Reading, Utterance};
    let mut c = Content::new(Concept::Buy);
    c.agent = Arg::Addressee;
    // What is bought and how many, from the theme of the message when it names them: a reader of the analysis that looks at the
    // content (stock, bid reply, the lab's trace) sees the goods as the plan of the message gave them.
    if let Some((ev, _)) = lingua::mcl::select::root_event(m) {
        if let Some(lingua::mcl::Node::En(lingua::mcl::Ent::Desc { concept, count, .. })) = lingua::mcl::select::role(m, ev, lingua::mcl::Role::Theme) {
            if let Some(Theme::Named(_)) = crate::answers::projection::purchase(m, false).map(|p| p.theme) {
                if let Some(item) = lingua::concepts::from_mcl(*concept) {
                    c.thing = Arg::Thing { concept: item, det: lingua::marks::Det::The, referent: None };
                }
                c.qty = count.map(u32::from);
            }
        }
    }
    c.frame = Some(Frame { tense: None, aspect: None, modality: lingua::mcl::Modality::None, act: None, message: Some(Box::new(m.clone())) });
    let certainty = m.certainty;
    Analysis::from_reading(Reading { utt: Utterance { act: Act::AskIf, content: Some(c), cue: None }, certainty, confidence })
}

pub(super) fn readable(a: &Analysis, profile: Profile) -> bool {
    a.readings.first().and_then(|r| r.utt.content.as_ref()).and_then(|c| c.frame.as_ref())
        .and_then(|f| f.message.as_deref()).is_none_or(|m| profile.reads(m))
}

/// Whether a bare noun can name what somebody sells: a thing, a material or an animal, also one the town has no
/// stock of. A place or a person said alone is no answer to "What are you offering?".
fn goods_word(item: Concept) -> bool {
    use lingua::mcl::legend::{self, Class};
    matches!(legend::entry(item.mcl()).class, Class::Thing | Class::Material | Class::Animal)
}

pub(super) fn message(a: &Analysis) -> Option<lingua::mcl::Message> {
    a.readings.first().map(|r| crate::speech::default_tongue().heard(r).0)
}



/// A tenuous reference can be lost even if each word was easy to hear.
/// This threshold applies only to binding context, never to explicit roles.
const TRACK_REFERENCE: u8 = 15;

pub(super) fn follow_topic(a: &Analysis, reminder: bool) -> Option<(Concept, lingua::mcl::Message)> {
    let [r] = a.sentences.as_slice() else { return None };
    let c = r.utt.content.as_ref()?;
    if r.utt.act != Act::AskIf || !matches!(c.thing, Arg::Thing { .. }) { return None; }
    match c.pred {
        Concept::Ask if reminder => {}
        Concept::Have if !reminder && c.agent == Arg::Addressee && c.qty.is_none() && !c.neg => {}
        _ => return None,
    }
    Some((c.pred, message(a)?))
}

fn substitute(c: &Conv, item: Concept) -> Option<Analysis> {
    let topic = lingua::mcl::Ent::Desc {
        concept: item.mcl(), count: None, qualities: Vec::new(), given: false, of: None,
    };
    let (pred, message) = c.follow_topic.as_ref()?;
    crate::speech::default_tongue().move_follow_question(Context::complete_message(message, &topic, true)?, *pred, item)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Source {
    Direct,
    Competing,
    PastEvent,
    UnresolvedPastEvent,
    PastAskForAddressee,
    PrecedingTopic,
    AmbiguousFollowUp,
    Construction,
    UnresolvedSpeechEvent,
    OpenSlot,
    PredictedWord,
}

impl Source {
    fn label(self) -> &'static str {
        match self {
            Self::Direct => "direct",
            Self::Competing => "competing turn meanings",
            Self::PastEvent => "past event",
            Self::UnresolvedPastEvent => "unresolved past event",
            Self::PastAskForAddressee => "past Ask, recipient from addressee",
            Self::PrecedingTopic => "topic of preceding question",
            Self::AmbiguousFollowUp => "ambiguous follow-up",
            Self::Construction => "construction",
            Self::UnresolvedSpeechEvent => "unresolved speech event",
            Self::OpenSlot => "open slot",
            Self::PredictedWord => "predicted word",
        }
    }
}

impl Chat {
    pub(super) fn interpret(
        &mut self, listener: PersonId, u: &Utter, text: &str, cx: &LanguageContext,
        graph: &lingua::plan::TurnReadings, base: Analysis, repair: Option<&Clarification>,
        addressed: bool, profile: Profile, g: &Ground, now: GameTime,
        player: bool, visitor: bool, attention: bool, blurred: bool,
    ) -> Choice {
        // kept from the reader's own reading: a construction that stands in for the line does not carry it
        let replaces = base.readings.first().and_then(|r| r.utt.content.as_ref()).is_some_and(|c| c.replaces);
        let mut choice = if player && self.organic.grammar && self.organic.intent && !blurred
            && (attention || repair.is_some()) {
            self.select_turn(listener, u, text, cx, graph, base, repair, addressed, profile, g, now)
        } else {
            let mut reading = Reading::default();
            let analysis = if let Some((line, a)) = repair.and_then(|q| self.tongue().complete(&q.original, &q.trouble, text, cx)) {
                reading.completed = Some(line);
                a
            } else {
                if player && self.organic.grammar && !blurred {
                    reading.gap = self.tongue().trouble(text, &base);
                }
                base
            };
            Choice { analysis, reading, trace: None }
        };
        if player && self.organic.grammar && self.organic.intent && attention && addressed && !blurred
            && repair.is_none() && choice.reading.completed.is_none() && choice.reading.gap.is_none()
        {
            let input = super::relatives::input(graph, &choice.analysis, self.tongue());
            if matches!(choice.reading.dialogue, Dialogue::Ordinary | Dialogue::WhichPeople)
                || matches!(input, Some(super::relatives::Input::Unrelated)) {
                choice.reading.relative = input;
            }
        }
        choice.reading.before.replaces = replaces;
        let completed = choice.reading.completed.clone();
        let before = &mut choice.reading.before;
        if visitor && !before.information_only {
            if blurred {
                before.information_only = true;
            } else if graph.protects_deeds() {
                before.binding = binding(graph, &choice.analysis, &choice.reading.dialogue, text);
                // "My name is" and then "Tom": the line the repair completed is the introduction (RAPORT A3, `completed.rs`).
                if before.binding.is_none() {
                    before.binding = completed.as_deref().and_then(|line| self.completed_introduction(line, cx, &choice.analysis, &choice.reading.dialogue));
                }
                before.information_only = before.binding.is_none();
            }
        }
        if player && !blurred && self.organic.orders {
            self.order_turn(listener, u.speaker, text, graph, &mut choice, g);
        }
        // A departure cannot come from an overheard line, an earlier question
        // or the words supplied by the pending repair. A fresh direct one can.
        let before = &mut choice.reading.before;
        if visitor && matches!(before.binding, Some(Binding::Farewell)) && (!addressed
            || choice.reading.gap.is_some() || completed.is_some()
            || before.question.is_some() || !before.extra_questions.is_empty())
        {
            before.binding = None;
            before.information_only = true;
        }
        choice
    }
}

#[cfg(test)]
mod tests;
