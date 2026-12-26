//! What a listener answers to a line they understood: only from what they
//! know. Every answer is a speech plan (what to mean); the words come from
//! `lingua` with the speaker's own productive vocabulary. A deed is only
//! proposed here; the chat applies it through the ledger or the handling rules
//! when the reply is spoken. See docs/overmind.md, wave 5.

use kernel::{Fx, GameTime, PersonId, PlaceId, Unit};
use know::context::{Context, RefKind};
use lingua::say::{Np, Say};
use lingua::acts::{Act, Wh};
use lingua::concepts::Concept;
use lingua::marks::{Certainty, Det, Register, Time};
use lingua::say::Arg;
use lingua::speech_plan::{Analysis, Content, Reading, SpeechPlan};
use lingua::plan::Link;
use overmind::affect::Relation;
use overmind::ask;
use world::items::Item;
use world::things::{Kind, Owner, ThingId};
use world::Activity;

use crate::answer::Said;
use crate::answers;
use crate::answers::{families, modes::{Family as AnswerFamily, Mode, Modes}};
use crate::handle::{self, Stand};
use crate::project::{self, ProjectId};
use crate::speech::{Ground, Quote};

mod pricing;
mod lending;
pub(crate) mod reaction;
mod stock_claim;
mod conversing;
pub(crate) mod naming;
mod types;
mod goods;
mod halves;
mod mood;
mod stock;
mod work_needs;
mod told;
mod buy_from_player;
mod compare;
pub(crate) mod compose;
pub(crate) mod covering;
pub(crate) mod own_move;
mod respond;
mod accounting;

pub use accounting::*;
pub(crate) use pricing::*;
pub use lending::*;
use reaction::*;
pub(crate) use conversing::*;
pub use types::*;
pub use goods::*;
pub use mood::*;
pub use stock::*;
pub use work_needs::*;
use told::*;
pub(crate) use buy_from_player::*;
pub use respond::*;

/// What the chat adds to a reply: whether speech is organic, and every offer still open.
#[derive(Clone, Copy, Debug)]
pub struct Trade<'a> {
    /// The resolved question word for the current addressed clause.
    pub(crate) expected_wh: Option<lingua::acts::Wh>,
    /// Player turns read by the conversational chart need a selected
    /// offer even if an older sentence reader can already resolve a stack.
    pub guard_sales: bool,
    pub organic: bool,
    /// Organic: a state the speaker says of themself leads to an offer (`Organic.infer`, `infer.rs`).
    pub infer: bool,
    /// Lying and challenge (`Organic.deceit`, `Organic.presume`, `deceit.rs`, `presume.rs`).
    pub og: crate::deceit::Og<'a>,
    pub open: &'a [Quote],
    /// How wary the one who answers is of the one asking, 0 to 100 (organic mode; zero otherwise).
    pub suspicion: i32,
    /// Whose names the one asking knows (sorted ids); `None` when it is not tracked and every name may be said.
    pub known: Option<&'a [u32]>,
    /// What the one who answers holds of the one asking (a name, a trade, ...): `PlayerFacts::of(me, asker)`.
    pub facts: &'a [crate::player_facts::Fact],
    /// The name the visitor gave before, when this line replaced it (decision 307).
    pub prev_name: Option<&'a str>,
    /// The last line the one who answers said in this talk, as the plan that was worded: what "Repeat that." goes back to.
    pub again: Option<&'a SpeechPlan>,
    /// Packet OF: the ladder for a question with no answer, and repair that names the trouble.
    pub ladder: bool,
    pub repair: bool,
    /// Stage 9 organic flags: wider MCL memory, focus/givenness, and dynamic listening level.
    pub wide_memory: bool,
    pub focus_on: bool,
    pub listening: Option<u8>,
    /// What residents remember of events, when `organic.memory` is on: the ground of the answers to questions about a talk, a sight or a sale (answers/recall.rs).
    pub memory: Option<&'a crate::memory::Memory>,
    /// When the line was heard: a day named in it is counted from here, however late the answer comes.
    pub heard: Option<GameTime>,
    /// The memories already told in the account of a day now being given, by fingerprint.
    pub told: &'a [u64],
    /// The line that asked for what "Go on." continues.
    pub telling: Option<&'a lingua::mcl::Message>,
    /// The visitor's own claim is the last one of this talk.
    pub claimed: bool,
    /// Those of them said in the last reply about the story.
    pub recent: &'a [u64],
    /// The claims the one who answers promised to keep to itself (`speech::Chat::secrets`); empty outside a talk.
    pub hushed: &'a [know::claim::Claim],
    /// This line filled an open part of the wrong its speaker told last (`hear/fill.rs`).
    pub filled: bool,
    /// When the talk now going on began (with `memory`).
    pub since: Option<GameTime>,
    /// Memory fingerprint of the question in this conversation's last exchange.
    pub last_question: Option<u64>,
    /// The last statement and the last line of the asker's that the resident heard.
    pub last_told: Option<u64>,
    pub last_heard: Option<u64>,
    /// What the two who talk owe each other.
    pub(crate) debts: &'a [answers::families::Debt],
    /// The orders and tasks of the town, and what residents remember of their talks, for answers about them.
    pub(crate) chain: Option<&'a crate::chain::Chain>,
    pub(crate) episodes: Option<&'a crate::episodes::Episodes>,
    /// What this listener heard the speaker assert, when still challengeable.
    pub assertion: Option<&'a lingua::mcl::Message>,
    /// Fingerprints of reports heard in this conversation.
    pub reports: &'a [u64],
    pub(crate) delivered_news: &'a [crate::answers::news::Event],
    /// What the last part the resident said in this talk rests on, with the memory it was told from.
    pub said_on: Option<(crate::basis::Basis, Option<u64>)>,
    /// The news this resident told last in this talk, as the plan that was worded.
    pub news: Option<&'a SpeechPlan>,
    /// Where an answer made from the memory leaves the line it says; the turn carries it to the delivery.
    pub recalled: Option<&'a std::cell::RefCell<Option<answers::recall::Line>>>,
    /// The account of a day was left for something else since it was last told.
    pub(crate) aside: bool,
    /// Where an answer of the families leaves its source and its fixed words, for the part that says it.
    pub(crate) beside: Option<&'a std::cell::RefCell<Option<answers::families::Beside>>>,
    pub(crate) modes: Modes,
    pub(crate) family_trace: families::Trace<'a>,
    pub(crate) dispute: Option<u64>,
    /// A line of the player's is answered for what it means (intention.rs).
    pub intent: bool,
    /// The switches of docs/lingua.md section 22.16.
    pub canon: bool,
    pub norms: bool,
    pub learning: bool,
    pub basis: bool,
    /// What is told is weighed against the graph of the world's concepts as well (`Organic.worldgraph`, `plausible::plausible_with`).
    pub worldgraph: bool,
    /// A habit ("usually", "every day") and "Who are you?" have answers of their own (`Organic.peel`, docs/lingua.md 22.18).
    pub peel: bool,
    /// The reply follows from the appraisal of the line (`Organic.appraise`, `appraise.rs`).
    pub appraise: bool,
    /// No part is said twice in a turn, nor one of the last reply beside another (`Organic.idiolect`).
    pub idiolect: bool,
    /// One move of the resident's own may end the reply (`Organic.initiative`, `reply/own_move.rs`).
    pub initiative: bool,
    /// An order is held through the talk (`Organic.orders`, `sale_order.rs`).
    pub orders: bool,
    /// The resident has said that it must go and answers a few more lines, shortly (`Turns::pressed`).
    pub pressed: bool,
    /// The work the town offers, as the game listed it: what a resident may tell of work (`answers/offers.rs`); empty when none is shown.
    pub offers: &'a [crate::opportunity::Opportunity],
    /// Where the stages of the pipeline are written down for the lab (`trace.rs`).
    pub(crate) trace: Option<&'a std::cell::RefCell<crate::trace::Trace>>,
}

/// What the stock rules read of a [`Trade`]: whether grain and flour sell at their flat unit prices (organic speech).
/// A small borrowed view of the one question "what would the seller ask", so the answer cannot depend on a trace.
#[derive(Clone, Copy, Debug)]
pub(crate) struct StockView {
    pub(crate) organic: bool,
}

/// What naming or checking a price reads of a [`Trade`]: the stock rules, whether the thing in focus is meant, and
/// the lying and challenge of packet OG. Nothing of when the line was heard, and no trace.
#[derive(Clone, Copy, Debug)]
pub(crate) struct QuoteView<'a> {
    pub(crate) organic: bool,
    pub(crate) focus_on: bool,
    pub(crate) orders: bool,
    pub(crate) worldgraph: bool,
    pub(crate) og: crate::deceit::Og<'a>,
    /// Where a second part of the answer is left.
    pub(crate) beside: Option<&'a std::cell::RefCell<Option<answers::families::Beside>>>,
}

impl QuoteView<'_> {
    pub(crate) fn stock(&self) -> StockView {
        StockView { organic: self.organic }
    }
}

impl<'a> Trade<'a> {
    /// The view of the stock rules.
    pub(crate) fn stock(&self) -> StockView {
        StockView { organic: self.organic }
    }

    /// The view of the rules of naming a price.
    pub(crate) fn quote(&self) -> QuoteView<'a> {
        QuoteView { organic: self.organic, focus_on: self.focus_on, orders: self.orders, worldgraph: self.worldgraph, og: self.og, beside: self.beside }
    }

    /// The same trade without the stage trace: the answers owed to earlier questions are not traced, but keep their
    /// family trace and everything else the line was heard with.
    pub(crate) fn without_stage_trace(self) -> Trade<'a> {
        Trade { trace: None, ..self }
    }
}

impl Trade<'_> {
    /// The old mode: nothing but the one quote the ground carries.
    pub const OLD: Trade<'static> = Trade { expected_wh: None, guard_sales: false, organic: false, infer: false, og: crate::deceit::Og::OFF, open: &[], suspicion: 0, known: None, facts: &[], prev_name: None, again: None, ladder: false, repair: false, wide_memory: false, focus_on: false, listening: None, memory: None, heard: None, told: &[], recent: &[], hushed: &[], filled: false, since: None, telling: None, claimed: false, last_question: None, last_told: None, last_heard: None, debts: &[], chain: None, episodes: None, assertion: None, reports: &[], delivered_news: &[], said_on: None, news: None, recalled: None, aside: false, beside: None, modes: Modes::SELECTED, family_trace: None, dispute: None, intent: false, canon: false, norms: false, learning: false, basis: false, worldgraph: false, peel: false, appraise: false, idiolect: false, initiative: false, orders: false, pressed: false, offers: &[], trace: None };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Role {
    Main,
    Extra,
    Stock,
    Price,
}

#[derive(Clone, Debug)]
pub struct ReplyPart {
    pub(crate) event: Option<crate::answers::news::Event>,
    pub said: Said,
    pub(crate) response: Option<ExplicitResponse>,
    pub(crate) deed: Option<Deed>,
    /// The memory this part tells, by fingerprint (the account of a day).
    pub(crate) source: Option<u64>,
    /// What the part is to the one before it, given by the decision, never guessed from the order.
    pub(crate) link: Link,
    role: Role,
    /// What the part rests on (docs/lingua.md section 22.16).
    pub(crate) basis: crate::basis::Basis,
    /// The reason of a refusal or a choice, as a message with world ids; it is remembered as a decision at delivery.
    pub(crate) why: Option<lingua::mcl::Message>,
    /// The sentence this part answers and its place there; it stays with the part through composition and delivery.
    pub(crate) id: PartId,
}

#[derive(Clone, Debug)]
pub(crate) struct ExplicitResponse {
    pub text: String,
    pub complete: bool,
    pub revises_price: bool,
    /// The asked part alone, for one who says little.
    pub short: Option<String>,
}

impl From<lingua::response::Response> for ExplicitResponse {
    fn from(response: lingua::response::Response) -> Self {
        use lingua::response::Response;
        Self {
            complete: matches!(response, Response::Route { .. } | Response::Schedule { .. }),
            revises_price: matches!(response, Response::PriceCheck { .. }),
            short: response.short_words(),
            text: response.words(),
        }
    }
}

impl ReplyPart {
    pub(crate) fn main(said: Said) -> Self {
        Self { said, response: None, deed: None, source: None, event: None, link: Link::First, role: Role::Main, basis: Default::default(), why: None, id: PartId::default() }
    }

    fn required(&self) -> bool {
        matches!(self.role, Role::Main | Role::Stock)
    }
}

/// What a listener says to one line: the plans of the parts, in the order of the sentences
/// answered (one part for most lines), the part that carries the deed, the deed, and the latency.
#[derive(Clone, Debug)]
pub struct Turn {
    pub(crate) loan_ground: Option<LoanGround>,
    pub parts: Vec<ReplyPart>,
    pub main: usize,
    pub latency: u32,
    /// The fingerprint of the context the reply was decided from; read by 3S9; in no hash.
    pub print: u64,
    /// The lies this turn tells (packet OG); empty with the switch off; in no hash.
    pub lies: Vec<crate::deceit::Lied>,
    /// The line a question about the memory is answered with (answers/recall.rs); it replaces the composer's text at delivery.
    pub recalled: Option<answers::recall::Line>,
    /// What of the line was left out and why (reply/accounting.rs); in no hash.
    pub(crate) coverage: Coverage,
}

impl Turn {
    /// A turn of `plans`, with its answer made for each (said to nobody in particular: `respond`
    /// sets the record spoken to).
    pub fn of(plans: Vec<SpeechPlan>, main: usize, mut deed: Option<Deed>, latency: u32) -> Turn {
        let parts = plans.into_iter().enumerate().map(|(index, plan)| ReplyPart {
            said: Said::of(plan, None),
            response: None,
            deed: if index == main { deed.take() } else { None },
            source: None,
            event: None,
            link: if index == 0 { Link::First } else { Link::Next },
            role: if index == main { Role::Main } else { Role::Extra },
            basis: Default::default(),
            why: None,
            id: PartId::of(0, index),
        }).collect();
        Turn { parts, main, latency, print: 0, lies: Vec::new(), recalled: None, loan_ground: None, coverage: Coverage::default() }
    }

    pub(crate) fn one(plan: SpeechPlan, deed: Option<Deed>, latency: u32) -> Turn {
        Turn::of(vec![plan], 0, deed, latency)
    }

    /// The same turn, its parts that name no ground yet resting on `basis`.
    pub(crate) fn with_basis(mut self, basis: crate::basis::Basis) -> Turn {
        for part in self.parts.iter_mut().filter(|part| part.basis == crate::basis::Basis::Unset) {
            part.basis = basis;
        }
        self
    }

    /// The part that carries the reply: the plan of the turn that the deed and the rules work on.
    pub fn plan(&self) -> &SpeechPlan {
        &self.parts[self.main].said.plan
    }

    /// The operation selected by the main reply part.
    pub fn deed(&self) -> Option<&Deed> {
        self.parts.get(self.main)?.deed.as_ref()
    }

    fn stock_and_price(stock: SpeechPlan, price: SpeechPlan, latency: u32) -> Self {
        let mut turn = Self::of(vec![stock, price], 1, None, latency);
        turn.parts[0].role = Role::Stock;
        turn.parts[1].role = Role::Price;
        turn
    }

    fn required_parts(&self) -> usize {
        self.parts.iter().filter(|part| part.required()).count()
    }

    pub(crate) fn bound_pair(first: &mut Self, second: &mut Self) {
        let stock_and_price = |turn: &Self| {
            matches!(turn.parts.as_slice(), [ReplyPart { role: Role::Stock, .. }, ReplyPart { role: Role::Price, .. }])
        };
        // Two named lots retain both complete offers so either can be selected by name.
        let capacity = PLAN_CAP + usize::from(stock_and_price(first) && stock_and_price(second));
        let spare = capacity.saturating_sub(first.required_parts() + second.required_parts());
        Self::trim_all(&mut [first, second], spare);
    }

    pub(crate) fn prepend_answers(&mut self, earlier: &mut [Self]) {
        // The sentences of the answers ahead of this one are numbered ahead of its own, so that no part id repeats.
        let mut base = 0u8;
        for answer in earlier.iter_mut() {
            answer.shift_sentences(base);
            base = base.saturating_add(answer.width());
        }
        self.shift_sentences(base);
        if let [first] = earlier {
            Self::bound_pair(first, self);
        } else {
            let required = self.required_parts() + earlier.iter().map(Self::required_parts).sum::<usize>();
            let spare = PLAN_CAP.saturating_sub(required);
            let mut all: Vec<&mut Self> = earlier.iter_mut().collect();
            all.push(&mut *self);
            Self::trim_all(&mut all, spare);
        }
        self.take_coverage_of(earlier);
        let mut parts = Vec::new();
        for answer in earlier {
            parts.append(&mut answer.parts);
            self.lies.append(&mut answer.lies);
        }
        self.main += parts.len();
        parts.append(&mut self.parts);
        self.parts = parts;
    }

}

#[cfg(test)]
thread_local! {
    /// Every turn `respond` returned, with whether a person was faced (tests only).
    static TURNS: std::cell::RefCell<Vec<(Turn, bool)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// How many parts the last turn `respond` gave has (tests of the whole pipeline).
#[cfg(test)]
pub(crate) fn last_turn_parts() -> Option<usize> {
    TURNS.with(|c| c.borrow().last().map(|(t, _)| t.parts.len()))
}

/// The register of an answer to a direct question: no "well," or "just so you know," in front.
pub(crate) fn direct(reg: Register) -> Register {
    if reg == Register::Curt {
        reg
    } else {
        Register::Plain
    }
}

/// The reason of the part now decided (a refusal, a choice), left beside the plan for the part that says it; with `basis`
/// on, delivery remembers it as a decision (docs/lingua.md 22.16). Nothing is left when the switch is off or no reason is held.
fn decided_because(tr: &Trade, why: Option<lingua::mcl::Message>) {
    if let (true, Some(out), Some(why)) = (tr.basis, tr.beside, why) {
        out.borrow_mut().get_or_insert_with(Default::default).why = Some(why);
    }
}

/// What the part now decided rests on, left beside the plan for the part that says it (docs/lingua.md 22.16); nothing
/// with `basis` off.
fn resting_on(tr: &Trade, basis: crate::basis::Basis) {
    if let (true, Some(out)) = (tr.basis, tr.beside) {
        // The first ground set for a reply stays: an inner function knows it more exactly than the arm around it.
        let mut slot = out.borrow_mut();
        let beside = slot.get_or_insert_with(Default::default);
        if beside.basis == crate::basis::Basis::Unset {
            beside.basis = basis;
        }
    }
}

/// What a statement of what the asker told rests on: the asker's word, unless the plan says only "I don't know.".
fn told_ground(tr: &Trade, said: &SpeechPlan, asker: PersonId) {
    if said.certainty != Certainty::DontKnow {
        resting_on(tr, crate::basis::Basis::Told(asker));
    }
}

fn plan(act: Act, content: Option<Content>, certainty: Certainty, register: Register) -> SpeechPlan {
    // Everything asserted here answers a question or gives an opinion: said straight.
    let register = if act == Act::Assert { direct(register) } else { register };
    // A line that says no event is the native bare line; a clause copied from a reading or from memory is
    // said by `Say`, so that either way the line has its own message (6L5).
    match content {
        None => Say::bare(act),
        Some(c) => Say::of_content(act, &c),
    }
    .certainty(certainty)
    .register(register)
    .plan()
}

/// "the X", with the number of the thing when the town knows it.
fn the(c: Concept, id: Option<ThingId>) -> Np {
    Np::Det(c, Det::The, id.map(|i| i.0))
}

/// A role copied from a reading, as the builder takes it (referents kept); `None` for an empty role.
fn np_of(a: &Arg) -> Option<Np> {
    Some(match a {
        Arg::None => return None,
        Arg::Unknown => Np::Unknown,
        Arg::Speaker => Np::Speaker,
        Arg::Addressee => Np::Addressee,
        Arg::Third(n) => Np::Third(*n),
        Arg::Name(s) => Np::Name(s.clone()),
        Arg::Thing { concept, det, referent } => Np::Det(*concept, *det, *referent),
        Arg::Asked => Np::Asked,
    })
}

fn household(g: &Ground, a: PersonId, b: PersonId) -> bool {
    let w = g.sim.world();
    match (w.people.get(a.index()), w.people.get(b.index())) {
        (Some(x), Some(y)) => x.home == y.home,
        _ => false,
    }
}

fn day_of(t: &Time, today: u32) -> u32 {
    match t {
        Time::Today | Time::Tonight | Time::Now => today,
        Time::Day(d) => *d,
        Time::Until(inner) => day_of(inner, today),
        _ => today + 1,
    }
}

/// True when `me` has own work pressing: a pledge to a project still open.
pub fn pledged(me: PersonId, g: &Ground) -> bool {
    g.projects.list().iter().any(|p| !matches!(p.state, project::State::Done | project::State::Abandoned(_)) && p.pledges.iter().any(|pl| pl.who == me))
}

fn needs_tool(me: PersonId, kind: Kind, g: &Ground) -> bool {
    if kind == Kind::Axe && crate::living::axe_holder(g.sim.world()) == Some(me) {
        return true;
    }
    g.living.is_some_and(|l| g.projects.requires_tool(me, kind, l))
}

/// How many sentences of one line a turn answers.
pub const PARTS: usize = 3;

/// The most plans a turn holds, as many as the realizer words (`lingua::english::realize_many` takes
/// three): every answered sentence keeps its main plan, and the extra plans of a part (a next step
/// after an acknowledgement) fill what is left up to this many, earlier parts first.
pub const PLAN_CAP: usize = 3;

/// Answers a line `me` understood (or did not), as a turn of one plan or more, an optional deed
/// and a latency in game seconds. `ctx.owner` is the asker. `None` is silence.
/// `bias` is what the net adds to the willingness (zero without one).
///
/// In organic mode a line of several sentences is answered sentence by sentence, up to `PARTS`, in
/// the order said ("Hello. The bread costs 2 coins."); a sentence nothing can be said to is passed
/// over. An understood statement from the player is met with a reaction, never with silence.
/// The kinds of thing spoken of in this talk, for the article of a thing named in the reply (docs/lingua.md 22.16): only for
/// the player's talk (`intent`), else none, and the articles stay as they were. The talk keeps them with `focus`
/// (`Context::ingest_message`), from what either side said.
fn mentioned_kinds(ctx: &Context, tr: &Trade) -> Vec<lingua::mcl::Concept> {
    if tr.intent { ctx.focus_concepts() } else { Vec::new() }
}

#[cfg(test)]
mod denial_reply_tests;

#[cfg(test)]
mod said_tests;

#[cfg(test)]
mod sell_tests;

#[cfg(test)]
mod loan_reason_tests;

#[cfg(test)]
mod wish_tests;

#[cfg(test)]
mod intro_tests;

#[cfg(test)]
mod manner_tests;

#[cfg(test)]
mod peel_tests;

#[cfg(test)]
mod accounting_tests;
