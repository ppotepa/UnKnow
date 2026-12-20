//! What a listener answers to a line they understood: only from what they
//! know. Every answer is a speech plan (what to mean); the words come from
//! `lingua` with the speaker's own productive vocabulary. A deed is only
//! proposed here; the chat applies it through the ledger or the handling rules
//! when the reply is spoken. See docs/overmind.md, wave 5.

use kernel::{Fx, GameTime, PersonId, PlaceId, Unit};
use know::context::{Context, RefKind};
use lingua::english::say::{Np, Say};
use lingua::english::{
    Act, Analysis, Arg, Certainty, Concept, Content, Det, Reading, Register, SpeechPlan, Time, Wh,
};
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

/// A thing done as the reply is spoken, through the ledger or the handling rules.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Deed {
    Sell { thing: ThingId, qty: u16, coins: u32 },
    Gift { thing: ThingId, qty: u16 },
    Lend { thing: ThingId, until_day: u32 },
    Promise { what: Content, due_day: u32 },
    Support(ProjectId),
    Leave,
    /// The asker took up request `id` for `ask` coins in talk; `answer` and `reward` are what was said back.
    TakeUp { id: u32, ask: u16, answer: crate::report::Answer, reward: u16 },
    /// The asker accepts the sum this resident countered with on request `id`.
    Accept { id: u32 },
    /// The asker gives this resident the cut of meat they carry: the game reports the transfer through `Life::settle_meat_gift`.
    TakeMeat,
    /// The resident gave its own name back to one who told theirs: the bond grows once (`Chat::apply`).
    Named,
}

/// A question of the families of events that no message can carry: a degree, a reason or a way (docs/lingua.md#turn-path).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Family {
    /// How well the listener knows a person it has met.
    Close(PersonId),
    /// Whether the listener waits for that person, or for anyone.
    Waiting(Option<PersonId>),
    WhyLeft,
    /// How goods could be had, by the asker (`mine`) or by the listener.
    Way { mine: bool, goods: Concept },
    /// How the listener knows what it said last, and who else says it.
    Known(Known),
    /// What a dispute was about: that of a person, or the one just told of.
    Matter { event: Concept, whom: Option<PersonId> },
}

impl Family {
    fn answer_family(self) -> AnswerFamily {
        match self {
            Self::Close(_) => AnswerFamily::Owing,
            Self::Waiting(_) | Self::WhyLeft => AnswerFamily::Going,
            Self::Way { .. } => AnswerFamily::Ways,
            Self::Known(_) => AnswerFamily::Sources,
            Self::Matter { .. } => AnswerFamily::Quarrels,
        }
    }
}

/// What is asked about a claim just told.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Known {
    HowKnow,
    WhoSays,
    SameSay(PersonId),
    WhoElse,
}

/// What a construction refers to, fixed at hearing. Only the decision at
/// delivery can use the current stock, mood or willingness.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum Dialogue {
    #[default]
    Ordinary,
    Take(Quote),
    Select(Quote),
    Unquoted,
    QuoteSize { offer: Quote, requested: u32 },
    CheckPrice { offer: Quote, proposed: u32 },
    Payment(lingua::english::dialogue::Payment),
    DeclineItem(Concept),
    DeliveryOffer { item: Concept, interested: bool },
    WhichItem,
    WhichPeople,
    CheckWord(lingua::english::dialogue::Detail),
    DropWord,
    StockReason(Concept),
    Condition(lingua::english::dialogue::Condition),
    WhichReason,
    WaresReason,
    AbsentKin(Concept),
    WhichPlace,
    Route { destination: Concept, query: lingua::english::dialogue::Route },
    /// One place, bound by its name when the line was heard.
    Site { id: u32, kind: Concept, query: lingua::english::dialogue::Route },
    Kin(lingua::english::dialogue::Kin, Concept),
    Work(lingua::english::dialogue::Work, Option<u32>),
    Residence(Option<u32>),
    Notice(lingua::english::dialogue::Notice),
    DayAccount(Option<u64>),
    /// More of the account of that day.
    DayMore(u64),
    /// A question about one thing of the account.
    Story(lingua::english::dialogue::Story),
    /// One thing of the account, by the memory it rests on.
    StoryOf(u64),
    Family(Family),
    /// Ask whether the proposition in the reading is held.
    Truth,
    /// The visitor takes back what it told last.
    Withdraw,
    Personal(lingua::english::dialogue::Personal, Option<Concept>),
    Invite { barter: bool },
    /// Asked whether this resident would buy, with the goods left open.
    AskedToBuy,
    Challenge { why: bool, lied: Option<bool>, topic: Option<u64> },
    RefusalReason(LoanGround),
    Referral { trade: Concept, matched: bool },
    All { claims: Option<bool> },
    Rephrase,
    UnresolvedRecall,
    WhichQuestion,
    Unclear,
}

/// What the chat adds to a reply: whether speech is organic, and every offer still open.
#[derive(Clone, Copy, Debug)]
pub struct Trade<'a> {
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
    /// Those of them said in the last reply about the story.
    pub recent: &'a [u64],
    /// When the talk now going on began (with `memory`).
    pub since: Option<GameTime>,
    /// Memory fingerprint of the question in this conversation's last exchange.
    pub last_question: Option<u64>,
    /// What the two who talk owe each other.
    pub(crate) debts: &'a [answers::families::Debt],
    /// The orders and tasks of the town, and what residents remember of their talks, for answers about them.
    pub(crate) chain: Option<&'a crate::chain::Chain>,
    pub(crate) episodes: Option<&'a crate::episodes::Episodes>,
    /// What this listener heard the speaker assert, when still challengeable.
    pub assertion: Option<&'a lingua::mcl::Message>,
    /// Fingerprints of reports heard in this conversation.
    pub reports: &'a [u64],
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
    /// The switches of docs/lingua.md#contracts-of-reading.
    pub canon: bool,
    pub norms: bool,
    pub learning: bool,
    pub basis: bool,
    /// What is told is weighed against the graph of the world's concepts as well (`Organic.worldgraph`, `plausible::plausible_with`).
    pub worldgraph: bool,
    /// A habit ("usually", "every day") and "Who are you?" have answers of their own (`Organic.peel`, docs/lingua.md#words-of-talk).
    pub peel: bool,
    /// Where the stages of the pipeline are written down for the lab (`trace.rs`).
    pub(crate) trace: Option<&'a std::cell::RefCell<crate::trace::Trace>>,
}

impl Trade<'_> {
    /// The old mode: nothing but the one quote the ground carries.
    pub const OLD: Trade<'static> = Trade { guard_sales: false, organic: false, infer: false, og: crate::deceit::Og::OFF, open: &[], suspicion: 0, known: None, facts: &[], again: None, ladder: false, repair: false, wide_memory: false, focus_on: false, listening: None, memory: None, heard: None, told: &[], recent: &[], since: None, last_question: None, debts: &[], chain: None, episodes: None, assertion: None, reports: &[], recalled: None, aside: false, beside: None, modes: Modes::SELECTED, family_trace: None, dispute: None, intent: false, canon: false, norms: false, learning: false, basis: false, worldgraph: false, peel: false, trace: None };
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
    pub said: Said,
    pub(crate) response: Option<ExplicitResponse>,
    pub(crate) deed: Option<Deed>,
    /// The memory this part tells, by fingerprint (the account of a day).
    pub(crate) source: Option<u64>,
    /// What the part is to the one before it, given by the decision, never guessed from the order.
    pub(crate) link: Link,
    role: Role,
    /// What the part rests on (docs/lingua.md#contracts-of-reading).
    pub(crate) basis: crate::basis::Basis,
    /// The reason of a refusal or a choice, as a message with world ids; it is remembered as a decision at delivery.
    pub(crate) why: Option<lingua::mcl::Message>,
}

#[derive(Clone, Debug)]
pub(crate) struct ExplicitResponse {
    pub text: String,
    pub complete: bool,
    pub revises_price: bool,
}

impl From<lingua::english::lead::Response> for ExplicitResponse {
    fn from(response: lingua::english::lead::Response) -> Self {
        use lingua::english::lead::Response;
        Self {
            complete: matches!(response, Response::Route { .. } | Response::Schedule { .. }),
            revises_price: matches!(response, Response::PriceCheck { .. }),
            text: response.words(),
        }
    }
}

impl ReplyPart {
    pub(crate) fn main(said: Said) -> Self {
        Self { said, response: None, deed: None, source: None, link: Link::First, role: Role::Main, basis: Default::default(), why: None }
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
            link: if index == 0 { Link::First } else { Link::Next },
            role: if index == main { Role::Main } else { Role::Extra },
            basis: Default::default(),
            why: None,
        }).collect();
        Turn { parts, main, latency, print: 0, lies: Vec::new(), recalled: None, loan_ground: None }
    }

    fn one(plan: SpeechPlan, deed: Option<Deed>, latency: u32) -> Turn {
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

    fn retain_parts(&mut self, spare: &mut usize) {
        let mut original = 0;
        let mut kept = 0;
        let mut main = 0;
        self.parts.retain(|part| {
            let required = part.required();
            let keep = required || *spare != 0;
            if keep {
                if !required { *spare -= 1; }
                let fallback = part.role == Role::Stock && original + 1 == self.main;
                if original == self.main || fallback { main = kept; }
                kept += 1;
            }
            original += 1;
            keep
        });
        self.main = main;
    }

    pub(crate) fn bound_pair(first: &mut Self, second: &mut Self) {
        let stock_and_price = |turn: &Self| {
            matches!(turn.parts.as_slice(), [ReplyPart { role: Role::Stock, .. }, ReplyPart { role: Role::Price, .. }])
        };
        // Two named lots retain both complete offers so either can be selected by name.
        let capacity = PLAN_CAP + usize::from(stock_and_price(first) && stock_and_price(second));
        let mut spare = capacity.saturating_sub(first.required_parts() + second.required_parts());
        first.retain_parts(&mut spare);
        second.retain_parts(&mut spare);
    }

    pub(crate) fn prepend_answers(&mut self, earlier: &mut [Self]) {
        if let [first] = earlier {
            Self::bound_pair(first, self);
        } else {
            let required = self.required_parts() + earlier.iter().map(Self::required_parts).sum::<usize>();
            let mut spare = PLAN_CAP.saturating_sub(required);
            for answer in earlier.iter_mut() {
                answer.retain_parts(&mut spare);
            }
            self.retain_parts(&mut spare);
        }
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

/// The number of the record of the person spoken to in the context of a decision: the record of
/// the speaker is 0, and the one faced follows it (3S6 never drops either).
pub const FACING_RECORD: u8 = 1;

/// Coins one measure of grain is asked for (organic mode: grain has no item of its own).
pub const GRAIN_UNIT: u32 = 3;

/// Coins one measure of flour is asked for (organic mode): from someone the seller likes, and from
/// anyone else.
pub const FLOUR_NEIGHBOUR: u32 = 3;
pub const FLOUR_OTHER: u32 = 4;
/// Liking and familiarity from which a seller gives what is asked for nothing.
pub const GIFT_LIKING: i8 = 70;
pub const GIFT_FAMILIAR: u8 = 60;
/// How many a seller offers when the request names no number ("some wheat").
pub const LOT: u32 = 2;
/// The most coins one unit of a needed thing is worth to a buyer who is short of it.
pub const CEILING: u32 = 5;

/// The lowest total a seller takes for an asked total: two thirds, rounded up.
pub fn floor_of(ask: u32) -> u32 {
    (ask - ask / 3).max(1)
}

/// How far a seller comes down at one "too much": a fifth of the standing price, at least one
/// coin, and never below the floor.
pub fn lowered(standing: u32, ask: u32) -> u32 {
    standing.saturating_sub((standing / 5).max(1)).max(floor_of(ask)).min(standing)
}

/// The open offers as the language names them, by the id of the thing offered.
pub fn open_offers(open: &[Quote], g: &Ground) -> Vec<lingua::english::OpenOffer> {
    open.iter()
        .filter_map(|q| {
            let t = g.living?.things.get(q.thing)?;
            Some(lingua::english::OpenOffer { id: q.thing.0, item: concept_of(t.kind)?, qty: u32::from(q.qty), coins: q.coins })
        })
        .collect()
}

/// The concept of a kind of thing, when the language has a word for it.
pub fn concept_of(k: Kind) -> Option<Concept> {
    Some(match k {
        Kind::Loaf => Concept::Bread,
        Kind::Stew => Concept::Meal,
        Kind::Axe => Concept::Axe,
        Kind::Saw => Concept::Saw,
        Kind::Hammer => Concept::Hammer,
        Kind::Wood => Concept::Wood,
        Kind::Plank => Concept::Plank,
        Kind::Notebook => Concept::Notebook,
        Kind::Table => Concept::Table,
        Kind::Bowl => Concept::Bowl,
        Kind::Cup => Concept::Cup,
        Kind::Key => Concept::Key,
        Kind::Lamp => Concept::Candle,
        Kind::Basket => Concept::Basket,
        Kind::Grain => Concept::Grain,
        Kind::Flour => Concept::Flour,
        _ => return None,
    })
}

/// The identity of a good is independent of which stock happens to be available.
pub fn kind_for(c: Concept, _me: PersonId, _g: &Ground, _organic: bool) -> Option<Kind> {
    kind_of(c)
}

pub(crate) const GOODS: [Kind; 16] = [
    Kind::Loaf, Kind::Stew, Kind::Axe, Kind::Saw, Kind::Hammer, Kind::Wood, Kind::Plank, Kind::Notebook,
    Kind::Table, Kind::Bowl, Kind::Cup, Kind::Key, Kind::Lamp, Kind::Basket, Kind::Grain, Kind::Flour,
];

/// The kind of thing a concept names, when there is one.
pub fn kind_of(c: Concept) -> Option<Kind> {
    if c == Concept::Wheat { return Some(Kind::Grain); }
    GOODS.into_iter().find(|&k| concept_of(k) == Some(c))
}

pub(crate) fn item_of(k: Kind) -> Option<Item> {
    match k {
        Kind::Loaf => Some(Item::Bread),
        _ => None,
    }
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
/// on, delivery remembers it as a decision (docs/lingua.md#contracts-of-reading). Nothing is left when the switch is off or no reason is held.
fn decided_because(tr: &Trade, why: Option<lingua::mcl::Message>) {
    if let (true, Some(out), Some(why)) = (tr.basis, tr.beside, why) {
        out.borrow_mut().get_or_insert_with(Default::default).why = Some(why);
    }
}

/// What the part now decided rests on, left beside the plan for the part that says it (docs/lingua.md#contracts-of-reading); nothing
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

fn tiles(a: &Stand, b: &Stand) -> i32 {
    (a.tile.x - b.tile.x).abs().max((a.tile.y - b.tile.y).abs())
}

/// How ready `me` is to talk, 0 to 100; steady at 60 while the affect model is off.
pub fn willing(me: PersonId, g: &Ground) -> u8 {
    g.soc.willing_to_talk(me, g.sim.tension(me)).unwrap_or(60)
}

/// Willingness points per 100 points of liking: a liked asker is easier to talk to, a disliked one harder.
pub const WILL_LIKING: i32 = 20;
/// Points per 100 of dependency on the asker (food, work or coin): one does not turn away a supplier.
pub const WILL_DEPENDENCY: i32 = 15;
/// The most points shared events add, reached at `SHARED_FULL` events lived together.
pub const WILL_SHARED: i32 = 10;
/// Shared events at which `WILL_SHARED` is whole.
pub const SHARED_FULL: i32 = 20;
/// Points taken per 100 of fear of the asker: one afraid of someone avoids them.
pub const WILL_FEAR: i32 = 25;
/// Points taken per 100 of hostility toward the asker.
pub const WILL_HOSTILITY: i32 = 40;
/// Points taken per 100 of resentment toward the asker.
pub const WILL_RESENTMENT: i32 = 30;

fn percent(u: Unit) -> i32 {
    u.0 as i32 * 100 / 65_535
}

fn points(f: Fx) -> i32 {
    f.0 * 100 / 65_536
}

/// What the relation adds to or takes from willingness to talk to its other (docs/overmind.md#feelings-in-speech).
pub fn relation_shift(r: &Relation) -> i32 {
    points(r.liking) * WILL_LIKING / 100 + percent(r.dependency) * WILL_DEPENDENCY / 100
        + i32::from(r.shared).min(SHARED_FULL) * WILL_SHARED / SHARED_FULL
        - percent(r.fear) * WILL_FEAR / 100
        - percent(r.hostility) * WILL_HOSTILITY / 100
        - percent(r.resentment) * WILL_RESENTMENT / 100
}

/// How ready `me` is to talk to `asker`, 0 to 100: the willingness of the moment moved by what
/// `me` holds toward `asker` (`relation_shift`). As `willing` while the affect model is off.
pub fn willing_toward(me: PersonId, asker: PersonId, g: &Ground) -> u8 {
    let base = i32::from(willing(me, g));
    match g.soc.relation_view(me, asker) {
        Some(r) => (base + relation_shift(&r)).clamp(0, 100) as u8,
        None => base as u8,
    }
}

/// Resentment (percent) from which `me` bears a grudge against the asker.
pub const GRUDGE_RESENTMENT: i32 = 60;
/// Hostility (percent) from which `me` bears a grudge against the asker.
pub const GRUDGE_HOSTILITY: i32 = 50;
/// Suspicion of the asker (0 to 100, `Trade::suspicion`) from which `me` bears a grudge.
pub const GRUDGE_SUSPICION: i32 = 60;
/// Anger or fear (percent) from which `me` is heated and answers shortly.
pub const HEATED_AT: u8 = 60;

/// Whether `me` bears a grudge against `asker` (a request is refused, a question answered curtly)
/// and whether `me` is heated by anger or fear (an answer is short).
pub fn stance(me: PersonId, asker: PersonId, g: &Ground, suspicion: i32) -> (bool, bool) {
    let grudge = suspicion >= GRUDGE_SUSPICION
        || g.soc.relation_view(me, asker).is_some_and(|r| percent(r.resentment) >= GRUDGE_RESENTMENT || percent(r.hostility) >= GRUDGE_HOSTILITY);
    let heated = g.soc.affect_of(me, g.sim.tension(me)).is_some_and(|a| a.percent(overmind::affect::Channel::Anger) >= HEATED_AT || a.percent(overmind::affect::Channel::Fear) >= HEATED_AT);
    (grudge, heated)
}

/// A feeling (percent) from which it shows in the manner: a short line, or a broken one.
pub const MANNER_AT: u8 = 60;
/// Anxiety (percent) from which the speech is broken by itself.
pub const BROKEN_AT: u8 = 80;
/// The points a trait moves the bar by: a short-tempered person (patience 30 or less) is short a
/// little sooner, a talkative one (gossip 70 or more) a little later.
pub const MANNER_TRAIT: u8 = 10;

/// What of a speaker's state shapes how a line is said (docs/overmind.md#feelings-in-speech, packet 4S10): the
/// feelings that break or shorten speech, a body that is hungry, and the two traits of character
/// that lean the bar. Integers only, read from the state; it never changes what is meant.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Mood {
    pub anxiety: u8,
    pub fear: u8,
    pub anger: u8,
    pub sadness: u8,
    pub shame: u8,
    pub guilt: u8,
    pub hungry: bool,
    pub patience: u8,
    pub gossip: u8,
}

impl Mood {
    /// A speaker in no state: whole speech (affect off gives this too).
    pub const CALM: Mood = Mood { anxiety: 0, fear: 0, anger: 0, sadness: 0, shame: 0, guilt: 0, hungry: false, patience: 50, gossip: 50 };

    /// The mood of `me` now; calm when the affect model is off.
    pub fn of(me: PersonId, g: &Ground) -> Mood {
        use overmind::affect::Channel;
        let Some(a) = g.soc.affect_of(me, g.sim.tension(me)) else { return Mood::CALM };
        let c = g.sim.world().people.get(me.index()).map_or(world::character::Character::default(), |p| p.character);
        Mood {
            anxiety: a.percent(Channel::Anxiety),
            fear: a.percent(Channel::Fear),
            anger: a.percent(Channel::Anger),
            sadness: a.percent(Channel::Sadness),
            shame: a.percent(Channel::Shame),
            guilt: a.percent(Channel::Guilt),
            hungry: g.living.is_some_and(|l| l.hunger(me) > 70),
            patience: c.patience,
            gossip: c.gossip,
        }
    }

    /// The bar a feeling must reach to shorten speech, moved by the two traits.
    fn bar(&self) -> u8 {
        let mut bar = MANNER_AT;
        if self.patience <= 30 {
            bar -= MANNER_TRAIT;
        }
        if self.gossip >= 70 {
            bar += MANNER_TRAIT;
        }
        bar
    }

    /// The manner of this mood, in `register`: short (brevity is the number of causes, at most 3)
    /// when anxiety, fear, anger, sadness, shame or guilt reach the bar or the body is hungry, and
    /// broken when anxiety is 80 or more, or fear and anxiety are both at the bar. Calm gives the
    /// whole manner.
    pub fn manner(&self, register: Register) -> lingua::mcl::Manner {
        let bar = self.bar();
        let causes = [self.anxiety, self.fear, self.anger, self.sadness, self.shame.max(self.guilt)].iter().filter(|&&v| v >= bar).count() + usize::from(self.hungry);
        let broken = self.anxiety >= BROKEN_AT || (self.fear >= bar && self.anxiety >= bar);
        lingua::mcl::Manner { register: crate::answer::manner_register(register), brevity: causes.min(3) as u8, broken, cut_off: false }
    }
}

/// Patience points per 100 of liking and of obligation to the asker.
pub const PATIENCE_LIKING: i32 = 15;
pub const PATIENCE_OBLIGATION: i32 = 15;
/// Patience points lost per 100 of hostility, of resentment and of fear.
pub const PATIENCE_HOSTILITY: i32 = 30;
pub const PATIENCE_RESENTMENT: i32 = 25;
pub const PATIENCE_FEAR: i32 = 10;
/// Seconds of delay added per 100 of fear: one who fears postpones the answer.
pub const FEAR_DELAY_SECS: i32 = 4;
/// The most seconds patience moves a delay either way: the patient wait for the end of a line.
pub const PATIENCE_SECS: i32 = 2;
/// A line of at least this many words is long enough to be cut into.
pub const LONG_LINE: usize = 6;
/// Below this readiness (0 to 100) to cut in, a listener cuts into a long line.
pub const CUT_IN_BELOW: i32 = 45;
/// Interruption readiness points lost per 100 of hostility and of resentment, and gained per 100 of fear.
pub const CUT_HOSTILITY: i32 = 20;
pub const CUT_RESENTMENT: i32 = 15;
pub const CUT_FEAR: i32 = 30;

/// How `me` paces an answer to `asker`'s line: seconds more or less before it, and whether `me`
/// cuts into the line before it is done.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pace {
    pub delay: i32,
    pub cut_in: bool,
}

/// How patient `me` is with `asker`, 0 to 100 (steady at 70 with affect off).
pub fn patience_toward(me: PersonId, asker: PersonId, g: &Ground) -> i32 {
    let base = g.soc.patience(me, g.sim.tension(me)).map_or(70, i32::from);
    let Some(r) = g.soc.relation_view(me, asker) else { return base };
    (base + points(r.liking) * PATIENCE_LIKING / 100 + points(r.obligation) * PATIENCE_OBLIGATION / 100
        - percent(r.hostility) * PATIENCE_HOSTILITY / 100
        - percent(r.resentment) * PATIENCE_RESENTMENT / 100
        - percent(r.fear) * PATIENCE_FEAR / 100)
        .clamp(0, 100)
}

/// The pace of `me`'s answer to a line of `words` words from `asker` (docs/overmind.md#feelings-in-speech): a patient
/// listener waits out the line, an impatient one answers at once, one who fears postpones, and
/// one who is ready to cut in (anger, frustration, hostility, resentment) does so on a long line.
pub fn pace(me: PersonId, asker: PersonId, g: &Ground, words: usize) -> Pace {
    let Some(a) = g.soc.affect_of(me, g.sim.tension(me)) else { return Pace { delay: 0, cut_in: false } };
    let r = g.soc.relation_view(me, asker).unwrap_or_else(Relation::stranger);
    let patience = patience_toward(me, asker, g);
    let delay = (patience - 50) * PATIENCE_SECS / 50 + percent(r.fear) * FEAR_DELAY_SECS / 100;
    let ready = i32::from(a.interrupt_threshold()) - percent(r.hostility) * CUT_HOSTILITY / 100 - percent(r.resentment) * CUT_RESENTMENT / 100
        + percent(r.fear) * CUT_FEAR / 100;
    Pace { delay, cut_in: words >= LONG_LINE && ready < CUT_IN_BELOW }
}

fn register_for(me: PersonId, asker: PersonId, g: &Ground) -> Register {
    let w = willing_toward(me, asker, g);
    let r = g.soc.minds.relation(me, asker);
    let base = base_register(w, r.familiarity, r.liking);
    g.projects.norms().tune_register(me, base, w, r.familiarity)
}

/// A resident wary of the one who asks answers more coolly: warm turns plain, and a strong
/// suspicion turns any register curt.
fn cooler(reg: Register, suspicion: i32) -> Register {
    match (reg, suspicion) {
        (_, s) if s >= 40 => Register::Curt,
        (Register::Warm, s) if s >= 15 => Register::Plain,
        (Register::Plain | Register::Polite, s) if s >= 25 => Register::Curt,
        _ => reg,
    }
}

fn base_register(w: u8, familiarity: u8, liking: i8) -> Register {
    if w < 45 {
        Register::Curt
    } else if w >= 60 && familiarity >= 40 && liking >= 10 {
        Register::Warm
    } else if familiarity < 15 {
        Register::Polite
    } else {
        Register::Plain
    }
}

/// Seconds added by a stirred mind or an empty stomach.
fn slowness(me: PersonId, g: &Ground) -> u32 {
    let stir = g.soc.affect_of(me, g.sim.tension(me)).map_or(0, |a| (a.arousal.0.max(0) * 2 / 65_536) as u32);
    let hungry = g.living.is_some_and(|l| l.hunger(me) > 70) as u32;
    stir + hungry
}

/// The place `me` works at, when they stand inside it now: what the place owns is theirs to
/// quote and sell for as long as they are there.
pub fn workplace(world: &world::World, stands: &[Stand], me: PersonId) -> Option<PlaceId> {
    let at = stands.iter().find(|s| s.who == me)?.place?;
    (world.people.get(me.index())?.work == at).then_some(at)
}

/// True when `t` is the workplace's stock for a resident there: kept in the place's room and
/// owned by the place, or laid out on a surface of the room by someone else who works there.
fn place_stock(l: &crate::living::Living, world: &world::World, work: PlaceId, t: &world::things::Thing) -> bool {
    use world::things::At;
    if !matches!(l.things.root(t.id), At::Room(r, _) if r == work) {
        return false;
    }
    match t.owner {
        Owner::Place(p) => p == work,
        Owner::Person(o) => matches!(t.at, At::On(_)) && world.people.get(o.index()).is_some_and(|p| p.work == work),
        Owner::Nobody => false,
    }
}

/// Who sells a thing when `me` sells it: its owner when that is a coworker, else `me`.
pub fn seller_of_stock(l: &crate::living::Living, thing: ThingId, me: PersonId) -> PersonId {
    match l.things.get(thing) {
        Some(t) if t.at != world::things::At::Held(me) => match t.owner {
            Owner::Person(o) => o,
            _ => me,
        },
        _ => me,
    }
}

fn available(g: &Ground, l: &crate::living::Living, me: PersonId, work: Option<PlaceId>, t: &world::things::Thing) -> bool {
    t.at == world::things::At::Held(me) || t.owner == Owner::Person(me)
        || work.is_some_and(|w| place_stock(l, g.sim.world(), w, t))
}

/// A price refers to one lot. Stock elsewhere may affect its price, never fulfil it.
pub(crate) fn in_stock(g: &Ground, me: PersonId, id: ThingId, qty: u16) -> bool {
    use world::things::{At, Lot, Operation};
    let Some(l) = g.living else { return false };
    let Some(t) = l.things.get(id) else { return false };
    let world = g.sim.world();
    if !available(g, l, me, workplace(world, &g.stands, me), t) { return false; }
    // Match the respective delivery paths in sell_from_place and Ledger::sell.
    let stand = match t.owner {
        Owner::Place(place) => {
            if workplace(world, &g.stands, me) != Some(place) || !matches!(l.things.root(id), At::Room(p, _) if p == place) {
                return false;
            }
            let Some(stand) = g.stands.iter().find(|s| s.who == me) else { return false };
            *stand
        }
        Owner::Person(owner) if owner != me && t.at == At::Held(me) => return false,
        _ => handle::at_lot(&l.things, seller_of_stock(l, id, me), id),
    };
    handle::vet(world, &l.things, stand, &[], Operation::Take(Lot::Thing(id, qty))).is_ok()
}

fn sale_lots(g: &Ground, me: PersonId, kind: Kind) -> Vec<(ThingId, u16)> {
    let mut lots = own_things(g, me, kind);
    lots.retain(|&(id, qty)| in_stock(g, me, id, qty));
    lots
}

fn sale_stock(g: &Ground, me: PersonId, kind: Kind) -> u32 {
    sale_lots(g, me, kind).into_iter().map(|(_, quantity)| u32::from(quantity)).sum()
}

/// What `me` holds or owns of a kind, with the quantities, in id order. A resident at their
/// own workplace also counts what the place owns and keeps in its room.
pub fn own_things(g: &Ground, me: PersonId, kind: Kind) -> Vec<(ThingId, u16)> {
    let Some(l) = g.living else { return Vec::new() };
    let work = workplace(g.sim.world(), &g.stands, me);
    l.things
        .ids()
        .into_iter()
        .filter_map(|id| l.things.get(id))
        .filter(|t| t.kind == kind && available(g, l, me, work, t))
        .map(|t| (t.id, t.qty))
        .collect()
}

/// A sale of goods the place owns, by a resident working there and standing inside: the goods go
/// to the buyer and the coins to the place's own account, not to the worker. All or nothing.
#[allow(clippy::too_many_arguments)]
pub fn sell_from_place(l: &mut crate::living::Living, world: &world::World, stands: &[Stand], thing: ThingId, qty: u16, me: PersonId, buyer: PersonId, coins: u32, why: u32) -> bool {
    use crate::ledger::Account;
    use world::things::{At, Lot, Operation};
    let Some(t) = l.things.get(thing).copied() else { return false };
    let (Owner::Place(place), Some(work)) = (t.owner, workplace(world, stands, me)) else { return false };
    if place != work || !matches!(l.things.root(thing), At::Room(r, _) if r == work) || qty == 0 || qty > t.qty {
        return false;
    }
    // The lot is checked first, by the one validator, as a take by the seller where they stand.
    let Some(stand) = stands.iter().copied().find(|s| s.who == me) else { return false };
    if handle::vet(world, &l.things, stand, &[], Operation::Take(Lot::Thing(thing, qty))).is_err() {
        return false;
    }
    let (from, to) = (Account::Person(buyer), Account::Place(place));
    if l.ledger.coins(from) < coins {
        return false;
    }
    let snap = l.things.clone();
    let moved = if qty == t.qty { l.things.move_to(thing, At::Held(buyer)).map(|_| thing) } else { l.things.split(thing, qty, At::Held(buyer)) };
    let ok = moved.and_then(|id| l.things.set_owner(id, Owner::Person(buyer))).is_ok() && l.ledger.pay(from, to, coins, why).is_ok();
    if !ok {
        l.things = snap;
    }
    ok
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
/// The kinds of thing spoken of in this talk, for the article of a thing named in the reply (docs/lingua.md#contracts-of-reading): only for
/// the player's talk (`intent`), else none, and the articles stay as they were. The talk keeps them with `focus`
/// (`Context::ingest_message`), from what either side said.
fn mentioned_kinds(ctx: &Context, tr: &Trade) -> Vec<lingua::mcl::Concept> {
    if tr.intent { ctx.focus_concepts() } else { Vec::new() }
}

pub fn respond(me: PersonId, heard: &Analysis, ctx: &mut Context, g: &Ground, now: GameTime, bias: i8, tr: &Trade) -> Option<Turn> {
    respond_to(Dialogue::Ordinary, me, heard, ctx, g, now, bias, tr)
}

pub(crate) fn respond_to(dialogue: Dialogue, me: PersonId, heard: &Analysis, ctx: &mut Context, g: &Ground, now: GameTime, bias: i8, tr: &Trade) -> Option<Turn> {
    // The context of this decision, built and fingerprinted; the decision does not read it yet (3S6).
    let print = {
        let facing = ctx.owner.filter(|&a| a != me);
        let mut quotes = tr.open.to_vec();
        if let Some(q) = g.quote.filter(|q| !quotes.contains(q)) {
            quotes.push(q);
        }
        let suspicion = |o: PersonId| if Some(o) == facing { tr.suspicion } else { 0 };
        let input = crate::context::Input::of_ground(g, me, now, facing, crate::context::readings_of(heard), &quotes, &suspicion);
        crate::context::decide(&input)
    };
    let to = ctx.owner.filter(|&a| a != me).map(|_| FACING_RECORD);
    // A lie told in this decision is carried by the turn (packet OG); with the switch off nothing is collected.
    let told = std::cell::RefCell::new(Vec::new());
    let line = std::cell::RefCell::new(None);
    let beside = std::cell::RefCell::new(None);
    let wrapped = Trade { og: crate::deceit::Og { out: tr.og.deceit.then_some(&told), ..tr.og }, recalled: tr.memory.map(|_| &line), beside: Some(&beside), ..*tr };
    let selected = match dialogue {
        Dialogue::Take(q) if g.quote == Some(q) && tr.open == [q] => Some(q),
        Dialogue::Select(q) if tr.open.contains(&q) => Some(q),
        _ => None,
    }.filter(|q| ctx.owner == Some(q.asker) && q.me == me && in_stock(g, me, q.thing, q.qty));
    let family = match dialogue {
        Dialogue::Family(question) => Some(question.answer_family()),
        Dialogue::AskedToBuy => Some(AnswerFamily::Exchange),
        _ => None,
    };
    let by_family = family.is_some();
    let mut turn = if let Some(q) = selected {
        respond_inner(me, heard, ctx, &g.with_quote(Some(q)), now, bias, &wrapped)
    } else if dialogue == Dialogue::Unquoted {
        respond_inner(me, heard, ctx, &g.with_quote(None), now, bias, &wrapped)
    } else if dialogue == Dialogue::Ordinary {
        respond_inner(me, heard, ctx, g, now, bias, &wrapped)
    } else if dialogue == Dialogue::Truth {
        let asker = ctx.owner.filter(|&a| a != me)?;
        let reg = direct(register_for(me, asker, g));
        let hearing_at = tr.heard.unwrap_or(now);
        let ask = families::Ask { me, asker, now, heard: hearing_at, reg, g, memory: tr.memory,
            debts: tr.debts, tr, chain: tr.chain, episodes: tr.episodes };
        let known = crate::hear::met(&g.sim.world().people, &g.soc.minds, me);
        let hearing = crate::hear::Hearing { listener: me, speaker: asker,
            trust: g.soc.minds.relation(me, asker).trust, now: hearing_at, known: &known, likely: None };
        let answer = families::choose(AnswerFamily::Sources, &tr.modes, tr.family_trace, || {
            let claim = crate::hear::proposition(heard.readings.first()?, &hearing, tr.wide_memory)?;
            answers::sources::is_it_true(&ask, &claim)
        });
        let latency = 2 + slowness(me, g);
        Some(match answer {
            Some(answer) => {
                let mut turn = Turn::one(answer.plan, None, latency);
                turn.parts[0].source = answer.source;
                turn.parts[0].response = answer.words.map(Into::into);
                turn
            }
            None => Turn::one(plan(Act::Assert, None, Certainty::DontKnow, reg), None, latency),
        })
    } else if family.is_some() && (!heard.unknown.is_empty() || !heard.class_only.is_empty() || heard.unsupported.is_some()) {
        Some(Turn::one(Say::bare(Act::Clarify).plan(), None, 2 + slowness(me, g)))
    } else if family.is_some_and(|family| tr.modes.get(family) != Mode::Selected) {
        let asker = ctx.owner.filter(|&a| a != me)?;
        conversation(dialogue, me, asker, ctx, g, now, bias, &wrapped);
        // An older route for a question can supply wording, but cannot open a bargain or perform an operation.
        respond_inner(me, heard, ctx, &g.with_quote(None), now, bias, &Trade { modes: Modes::LEGACY, family_trace: None, ..wrapped })
            .filter(|turn| turn.deed().is_none() && turn.parts.iter().all(|part|
                matches!(part.said.plan.utt.act, Act::Assert | Act::Clarify | Act::Refuse)))
    } else {
        let asker = ctx.owner.filter(|&a| a != me)?;
        ctx.mention(RefKind::Person(asker));
        Some(conversation(dialogue, me, asker, ctx, g, now, bias, &wrapped))
    };
    if let Some(t) = turn.as_mut() {
        if tr.guard_sales {
            if let Some(Deed::Sell { thing, .. }) = t.deed() {
                if selected.is_none_or(|q| q.thing != *thing) {
                    // This covers ordinary readings and multi-clause turns too.
                    *t = conversation(Dialogue::WhichItem, me, ctx.owner?, ctx, g, now, bias, &wrapped);
                }
            }
        }
        // What is said on a condition binds nobody: no sale, loan, debt or pledge comes of it.
        if supposed(heard) && t.deed().is_some_and(|d| !matches!(d, Deed::Leave)) {
            let response = lingua::english::lead::Response::WhenItComes;
            let reg = t.plan().register;
            let mut open = Turn::one(response.plan(reg), None, t.latency);
            open.parts[open.main].response = Some(response.into());
            *t = open;
        }
        if let Some(asker) = ctx.owner.filter(|&a| a != me) {
            t.loan_ground = loan_ground(t.plan(), me, asker, g);
        }
        t.lies = told.into_inner();
        t.recalled = line.into_inner();
        // Only for the reply of one part: of several sentences it is not known here which one it belongs to.
        if let (Some(extra), [part]) = (beside.into_inner(), t.parts.as_mut_slice()) {
            part.source = extra.source;
            part.response = extra.words.map(Into::into);
            if extra.basis != crate::basis::Basis::Unset {
                part.basis = extra.basis;
            }
            part.why = extra.why;
            // The parts after the main one, built as `Turn::of` builds them; with none, the turn is as it was.
            if !extra.more.is_empty() {
                let (plans, bases): (Vec<_>, Vec<_>) = extra.more.into_iter().unzip();
                let mut tail = Turn::of(plans, usize::MAX, None, 0);
                for (part, basis) in tail.parts.iter_mut().zip(bases) {
                    part.basis = basis;
                    part.link = Link::Next;
                }
                t.parts.append(&mut tail.parts);
            }
        }
        // An answer made from the memory says what it rests on in its line (`answers::recall::Line`).
        if let Some(basis) = t.recalled.as_ref().map(|line| line.basis).filter(|b| *b != crate::basis::Basis::Unset) {
            let main = t.main;
            t.parts[main].basis = basis;
        }
        // Every part says what it rests on (docs/lingua.md#contracts-of-reading). What states nothing (a greeting, a refusal, a question, an
        // "I don't know.") rests on `Formula`; what the engine did (a deed, a fixed answer of the trade) on the engine; a
        // statement beyond these has to name its ground in its arm. A lie is a lie whatever the arm says it rests on.
        if tr.basis {
            for part in &mut t.parts {
                if !t.lies.is_empty() && matches!(part.role, Role::Main) {
                    part.basis = crate::basis::Basis::Lie("deceit");
                }
                if part.basis != crate::basis::Basis::Unset {
                    continue;
                }
                let plan = &part.said.plan;
                part.basis = if part.deed.is_some() {
                    crate::basis::Basis::World("deed")
                } else if part.response.is_some() {
                    crate::basis::Basis::World("trade")
                } else if plan.utt.act != Act::Assert || plan.certainty == Certainty::DontKnow {
                    crate::basis::Basis::Formula
                } else {
                    continue;
                };
            }
            // A missing ground never stops the game: the statement stays `Unset` and the `source` stage of the trace shows it.
        }
        if tr.guard_sales && t.parts[t.main].response.is_none() && t.parts.len() == 1 && t.deed().is_none()
            && t.lies.is_empty() && t.recalled.is_none() {
            t.parts[t.main].response = trade_response(dialogue, heard, t.plan(), g, tr).map(Into::into);
        }
        t.print = print;
        for part in &mut t.parts {
            if let lingua::mcl::Operation::Say { to: addressee, .. } = &mut part.said.op {
                *addressee = to;
            }
        }
        #[cfg(test)]
        TURNS.with(|c| c.borrow_mut().push((t.clone(), to.is_some())));
    }
    if let (Some(cell), Some(t)) = (tr.trace, turn.as_ref()) {
        let by = if t.recalled.is_some() { "recalled" } else if by_family { "family" } else { "arm" };
        write_stages(&mut cell.borrow_mut(), dialogue, me, heard, ctx.owner, g, t, by, tr);
    }
    turn
}

/// Writes the stages of one decision for the lab (`trace.rs`): the message the line was read as, what it was taken to mean,
/// the kind of dialogue, what the first part of the reply rests on and how it was reached, and the plan.
#[allow(clippy::too_many_arguments)]
fn write_stages(t: &mut crate::trace::Trace, dialogue: Dialogue, me: PersonId, heard: &Analysis, asker: Option<PersonId>, g: &Ground, turn: &Turn, by: &str, tr: &Trade) {
    let first = heard.readings.first();
    t.push("message", first.map_or_else(|| "none".to_string(), |r| lingua::english::speech::heard(r).0.spell()));
    let meant = match (tr.intent, first, asker.filter(|&a| a != me)) {
        (true, Some(r), Some(a)) if a.index() >= g.sim.bodies().len() => crate::intention::meant(r, me, a, g, tr),
        _ => None,
    };
    t.push("intention", meant.map_or_else(|| "none".to_string(), |r| lingua::english::speech::heard(&r).0.spell()));
    t.push("dialogue", format!("{dialogue:?}"));
    let basis = turn.parts.first().map_or("unset", |part| part.basis.name());
    t.push("source", format!("basis={basis} by={by}"));
    let plan = turn.plan();
    t.push("plan", format!("{:?} {:?}", plan.utt.act, plan.utt.content.as_ref().map(|c| c.pred)));
}

/// Whether a sentence of the line stands under a condition ("If you pay me, I'll bring you bread.").
fn supposed(heard: &Analysis) -> bool {
    let conditional = |r: &Reading| r.utt.content.as_ref().and_then(|c| c.link.as_ref())
        .is_some_and(|l| matches!(l.op, lingua::mcl::Op::If(_)));
    heard.sentences.iter().any(conditional) || heard.readings.first().is_some_and(conditional)
}

/// A surface variation never creates a price, commitment or stock report.
/// Use only the actual plan and a standing offer between the two speakers.
fn trade_response(dialogue: Dialogue, heard: &Analysis, plan: &SpeechPlan, g: &Ground, tr: &Trade)
    -> Option<lingua::english::lead::Response> {
    use lingua::english::lead::Response as R;
    let c = plan.utt.content.as_ref()?;
    let [r] = heard.sentences.as_slice() else { return None };
    match (plan.utt.act, c.pred) {
        (Act::Offer, Concept::Buy) if c.agent == Arg::Speaker && !c.neg => {
            let Arg::Thing { concept: item, .. } = c.thing else { return None };
            Some(R::Bid { item, qty: c.qty, coins: c.coins? })
        }
        (Act::AskWh(Wh::What), Concept::Sell) if c.agent == Arg::Addressee && c.thing == Arg::Asked => Some(R::AskGoods),
        (Act::Assert, Concept::Buy) if c.agent == Arg::Speaker && c.neg && is_thing(&c.thing, Concept::Thing) => Some(R::NotBuying),
        (Act::Assert, Concept::Sell) if c.agent == Arg::Speaker && is_thing(&c.thing, Concept::Thing) && matches!(c.place, Arg::Name(_)) => {
            let Arg::Name(site) = &c.place else { return None };
            let id = g.sim.world().places.iter().find(|p| p.name == *site)?.id.0;
            Some(R::GoodsAt { site: site.clone(), id, mine: !c.neg })
        }
        (Act::Assert, Concept::Buy) if c.agent == Arg::Speaker && c.neg
            && matches!(r.utt.act, Act::Offer | Act::AskIf | Act::AskWh(Wh::HowMuch)) => {
            let Arg::Thing { concept, .. } = c.thing else { return None };
            Some(R::NoBid { item: concept, question: r.utt.act, lot: r.utt.content.as_ref()?.coins.is_some() })
        }
        (Act::Assert, Concept::Have) if c.agent == Arg::Speaker && c.neg => {
            let Arg::Thing { concept, .. } = c.thing else { return None };
            if kind_of(concept).is_none() { return None; }
            match (r.utt.act, r.utt.content.as_ref()?.pred) {
                (Act::AskWh(Wh::HowMuch), Concept::Cost) => Some(R::NoPrice(concept)),
                (Act::AskIf, Concept::Sell) => Some(R::SoldOut(concept)),
                _ => None,
            }
        }
        (Act::Assert, Concept::Sell) if c.agent == Arg::Speaker && c.neg &&
            matches!(c.thing, Arg::Thing { concept: Concept::Thing, referent: None, .. }) =>
            Some(R::NoWares { explain: false }),
        (Act::Assert, Concept::Sell) if !c.neg && c.link.as_ref()?.op == lingua::mcl::Op::And => {
            let link = c.link.as_ref()?;
            let items = std::iter::once(c).chain(&link.others).map(|part| {
                if part.pred != Concept::Sell || part.agent != Arg::Speaker || part.neg
                    || part.qty.is_some() || part.coins.is_some() { return None; }
                match part.thing { Arg::Thing { concept, det: Det::Bare, .. } => Some(concept), _ => None }
            }).collect::<Option<Vec<_>>>()?;
            Some(R::Wares { items, invitation: matches!(dialogue, Dialogue::Invite { .. }) })
        }
        (Act::Assert, Concept::Cost) if !c.neg => {
            let counter = r.utt.act == Act::Propose && r.utt.content.as_ref()?.pred == Concept::Pay;
            if !counter && !(r.utt.act == Act::Refuse && r.utt.content.as_ref()?.pred == Concept::Buy) { return None; }
            let q = g.quote?;
            let Arg::Thing { referent: Some(id), .. } = c.thing else { return None };
            if q.thing.0 != id || u32::from(q.qty) != c.qty.unwrap_or(1) || q.coins != c.coins? { return None; }
            let ask = standing(q.me, q.asker, &q, g, tr)?.2?;
            (q.coins == floor_of(ask)).then_some(R::LastPrice { coins: q.coins, counter })
        }
        _ => None,
    }
}

/// What the reply to a kind of talk rests on, when the whole group shares one ground (docs/lingua.md#contracts-of-reading). A part that an
/// arm or an answer function grounded more exactly keeps its own (`Turn::with_basis` fills only the unset ones).
fn dialogue_ground(dialogue: Dialogue) -> crate::basis::Basis {
    use crate::basis::Basis as B;
    match dialogue {
        Dialogue::Ordinary => B::Unset,
        Dialogue::Take(_) | Dialogue::Select(_) | Dialogue::Unquoted | Dialogue::QuoteSize { .. } | Dialogue::CheckPrice { .. }
        | Dialogue::Payment(_) | Dialogue::DeclineItem(_) | Dialogue::DeliveryOffer { .. } | Dialogue::WhichItem
        | Dialogue::Withdraw | Dialogue::AskedToBuy | Dialogue::Referral { .. } => B::World("trade"),
        Dialogue::StockReason(_) | Dialogue::WaresReason | Dialogue::Invite { .. } => B::World("stock"),
        Dialogue::RefusalReason(_) | Dialogue::Condition(_) | Dialogue::Personal(..) => B::SelfModel,
        Dialogue::AbsentKin(_) | Dialogue::Kin(..) | Dialogue::Residence(_) => B::World("household"),
        Dialogue::WhichPlace | Dialogue::Route { .. } | Dialogue::Site { .. } => B::World("places"),
        Dialogue::Work(..) => B::World("routine"),
        Dialogue::Notice(_) => B::World("requests"),
        Dialogue::Family(_) => B::Inferred("family"),
        Dialogue::Truth => B::Inferred("truth"),
        Dialogue::Challenge { topic: Some(topic), .. } => B::Held(topic),
        // A set phrase, a question back or a repair states nothing of the world; the day account and the story name the
        // memory they come from in their own arms.
        Dialogue::WhichPeople | Dialogue::CheckWord(_) | Dialogue::DropWord | Dialogue::WhichReason | Dialogue::Rephrase
        | Dialogue::UnresolvedRecall | Dialogue::WhichQuestion | Dialogue::Unclear | Dialogue::All { .. }
        | Dialogue::Challenge { .. } => B::Formula,
        Dialogue::DayAccount(_) | Dialogue::DayMore(_) | Dialogue::Story(_) | Dialogue::StoryOf(_) => B::Unset,
    }
}

/// An invitation, an objection and a repair are all non-committing.
#[allow(clippy::too_many_arguments)]
fn conversation(dialogue: Dialogue, me: PersonId, asker: PersonId, ctx: &Context, g: &Ground, now: GameTime, bias: i8, tr: &Trade) -> Turn {
    conversation_turn(dialogue, me, asker, ctx, g, now, bias, tr).with_basis(dialogue_ground(dialogue))
}

#[allow(clippy::too_many_arguments)]
fn conversation_turn(dialogue: Dialogue, me: PersonId, asker: PersonId, ctx: &Context, g: &Ground, now: GameTime, bias: i8, tr: &Trade) -> Turn {
    use lingua::english::dialogue::{Kin, Notice, Payment, Personal, Route};
    use lingua::english::lead::Response as R;
    let (grudge, heated) = stance(me, asker, g, tr.suspicion);
    let willing = i16::from(willing_toward(me, asker, g)) + i16::from(bias) - tr.suspicion.clamp(0, 100) as i16 / 2;
    let reg = if heated || grudge || tr.listening.is_some_and(|l| l < 30) { Register::Curt } else { register_for(me, asker, g) };
    let latency = 2 + slowness(me, g);
    let response = match dialogue {
        Dialogue::Ordinary => unreachable!(),
        Dialogue::RefusalReason(LoanGround::Trust) => R::Unfamiliar,
        Dialogue::RefusalReason(LoanGround::Stored) => R::NotCarrying,
        Dialogue::RefusalReason(LoanGround::CoinPolicy) => R::NoCoinLoans,
        Dialogue::RefusalReason(LoanGround::Needed(item)) => {
            let plan = Say::new(Act::Assert, Concept::Need).agent(Np::Speaker).thing(Np::The(item)).register(reg).plan();
            return Turn::one(plan, None, latency);
        }
        Dialogue::RefusalReason(LoanGround::Stated) => {
            if let Some(cause) = stated_cause(tr.again) {
                return Turn::one(Say::of_content(Act::Assert, cause).register(reg).plan(), None, latency);
            }
            R::NoRecord
        }
        _ if grudge => R::Decline,
        Dialogue::WhichPeople => R::WhichPeople,
        Dialogue::CheckWord(d) => R::CheckWord(d),
        Dialogue::DropWord => R::Continue,
        Dialogue::WhichReason => R::WhichReason,
        Dialogue::WaresReason if !GOODS.into_iter().any(|k| would_sell(k, me, asker, g, tr)) =>
            R::NoWares { explain: true },
        Dialogue::WaresReason => R::NoRecord,
        Dialogue::StockReason(c) => R::StockReason(c),
        Dialogue::Condition(query) => {
            use lingua::english::{dialogue::Condition, Quality};
            let well = |p: &SpeechPlan| p.utt.act == Act::Assert && p.utt.content.as_ref().is_some_and(|c|
                c.agent == Arg::Speaker && c.pred == Concept::Be && !c.neg &&
                matches!(c.quality, Some(Quality::Well | Quality::Fine | Quality::Good)));
            let plan = if answers::me::Me::of(me, asker, now, g).is_some_and(|state| state.health < 60) {
                Say::new(Act::Assert, Concept::Be).agent(Np::Speaker).quality(Quality::Hurt).register(reg).plan()
            } else { how_i_am(me, g, now, reg) };
            let same = tr.again.is_some_and(well);
            let wording = well(&plan) && query != Condition::General;
            let mut answer = Turn::one(plan, None, latency);
            if wording { answer.parts[answer.main].response = Some(R::Well { query, same }.into()); }
            return answer;
        }
        Dialogue::AbsentKin(subject) => R::AbsentKin(subject),
        Dialogue::Residence(asked) => {
            let world = g.sim.world();
            match world.people.get(me.index()).and_then(|p| world.places.get(p.home.index())) {
                Some(home) => R::Residence { home: home.id.0, name: home.name.clone(), asked },
                None => R::NoRecord,
            }
        }
        Dialogue::Work(question, site) => {
            let a = answers::own::Ask { me, asker, now, reg, g, intent: tr.intent && asker.index() >= g.sim.bodies().len() };
            answers::work::answer(&a, question, site).unwrap_or(R::Decline)
        }
        Dialogue::WhichPlace => R::WhichPlace,
        Dialogue::Route { query, .. } | Dialogue::Site { query, .. } => {
            use answers::place::{self, NEAR, WALK};
            use lingua::english::lead::Range;
            let a = place::Ask { me, asker, now, reg, g };
            let from_home = query == Route::FromHome;
            let (destination, found) = match dialogue {
                Dialogue::Site { id, kind, .. } => (kind, place::route_to(&a, PlaceId(id), from_home)),
                Dialogue::Route { destination, .. } => (destination, place::route(&a, destination, from_home)),
                _ => unreachable!("only a question about a place comes here"),
            };
            if let Some(place) = found {
                let tiles = place.dx.abs().max(place.dy.abs());
                let range = if place.here || tiles == 0 { Range::Here }
                    else if tiles <= NEAR { Range::Near }
                    else if tiles <= WALK { Range::Walk }
                    else { Range::Far };
                R::Route { query, destination, id: place.id.0, name: place.name, dx: place.dx, dy: place.dy, range }
            } else { R::UnknownPlace(destination) }
        }
        Dialogue::Kin(topic, subject) => {
            use answers::own::{self, Household};
            let a = own::Ask { me, asker, now, reg, g, intent: tr.intent && asker.index() >= g.sim.bodies().len() };
            let scope = match subject {
                Concept::Spouse => Household::Spouse,
                Concept::Child => Household::Children,
                _ => Household::Family,
            };
            let detail = match topic {
                Kin::Housemates => Some(own::housemates(&a).map_or(R::Decline, R::Housemates)),
                Kin::Partner => own::relative_names(&a, scope).and_then(|names| names.into_iter().next()).map(R::Spouse),
                Kin::FamilyNear => own::family_distance(&a, scope).map(|tiles| {
                    use lingua::english::lead::Range;
                    let range = if tiles <= answers::place::NEAR { Range::Near }
                        else if tiles <= answers::place::WALK { Range::Walk } else { Range::Far };
                    R::FamilyNear(range)
                }),
                Kin::Residence => own::family_homes(&a, scope)
                    .filter(|homes| !homes.is_empty()).map(|homes| R::Relatives { subject, homes }),
                _ => None,
            };
            if let Some(detail) = detail {
                detail
            } else if let Some(plan) = own::household(&a, scope) {
                return Turn::one(plan, None, latency);
            } else { R::Decline }
        }
        Dialogue::CheckPrice { offer, proposed } if Some(offer) == open_quote(g, me, asker) && tr.open == [offer] => {
            if let Some((_, concept, Some(ask))) = standing(me, asker, &offer, g, tr) {
                let (coins, acceptable) = counter_price(proposed, offer.coins, ask);
                let mut turn = Turn::one(cost_plan(concept, offer.thing, offer.qty, coins, reg), None, latency);
                turn.parts[turn.main].response = Some(R::PriceCheck { coins, acceptable }.into());
                return turn;
            }
            R::Decline
        }
        Dialogue::QuoteSize { offer, requested } if Some(offer) == open_quote(g, me, asker) && tr.open.contains(&offer) => {
            let item = g.living.and_then(|l| l.things.get(offer.thing)).and_then(|t| concept_of(t.kind));
            if let Some(item) = item {
                let actual = u32::from(offer.qty);
                let plan = Say::new(Act::Assert, Concept::Cost).thing(Np::The(item)).qty(actual)
                    .coins(offer.coins).register(reg).plan();
                let mut turn = Turn::one(plan, None, latency);
                turn.parts[turn.main].response = Some(R::QuoteSize { requested, actual }.into());
                return turn;
            }
            R::WhichItem
        }
        Dialogue::WhichItem | Dialogue::QuoteSize { .. } | Dialogue::CheckPrice { .. } |
        Dialogue::Take(_) | Dialogue::Select(_) | Dialogue::Unquoted => R::WhichItem,
        Dialogue::Payment(Payment::Withdraw) | Dialogue::DeclineItem(_) | Dialogue::Withdraw => R::Agreed,
        Dialogue::DeliveryOffer { interested: true, .. } => R::AwaitDelivery,
        Dialogue::DeliveryOffer { item, interested: false } => R::DeclineDelivery(item),
        Dialogue::Payment(Payment::Repay) => R::NoLoan,
        Dialogue::Payment(Payment::Credit | Payment::Later) => R::CashOnly,
        Dialogue::Payment(Payment::CannotPay) => R::ComeBack,
        Dialogue::DayAccount(_) | Dialogue::DayMore(_) => {
            let ask = answers::own::Ask { me, asker, now, reg, g, intent: tr.intent && asker.index() >= g.sim.bodies().len() };
            // Asked to go on, the resident tells what it has not told yet; asked again, it begins again.
            let (day, told) = match dialogue {
                Dialogue::DayMore(day) => (Some(day), tr.told),
                Dialogue::DayAccount(day) => (day, &[][..]),
                _ => unreachable!("only an account of a day comes here"),
            };
            if let (Some(day), Some(memory)) = (day, tr.memory) {
                let mut rows = answers::day::account_with_sources(&ask, memory, day);
                rows.retain(|row| !told.contains(&row.source));
                rows.truncate(PLAN_CAP);
                if !rows.is_empty() {
                    let sources: Vec<u64> = rows.iter().map(|row| row.source).collect();
                    let mut turn = Turn::of(rows.into_iter().map(|row| row.plan).collect(), 0, None, latency);
                    for (part, source) in turn.parts.iter_mut().zip(sources) {
                        part.source = Some(source);
                        part.basis = crate::basis::Basis::Mem(source);
                    }
                    if tr.aside && matches!(dialogue, Dialogue::DayMore(_)) {
                        turn.parts[0].link = Link::Resume;
                    }
                    return turn;
                }
            }
            if told.is_empty() { R::NoRecord } else { R::NothingMore }
        }
        Dialogue::Story(lingua::english::dialogue::Story::Stop) => R::Agreed,
        Dialogue::Story(_) | Dialogue::StoryOf(_) => {
            use answers::telling::{about, Answer, Point};
            use lingua::english::dialogue::Story;
            let ask = answers::own::Ask { me, asker, now, reg, g, intent: tr.intent && asker.index() >= g.sim.bodies().len() };
            let (question, named) = match dialogue {
                Dialogue::Story(question) => (question, None),
                Dialogue::StoryOf(source) => (Story::First, Some(source)),
                _ => unreachable!("only a question about an account comes here"),
            };
            let point = match question {
                Story::Who => Point::Who,
                Story::Why => Point::Why,
                Story::When => Point::When,
                Story::Where => Point::Where,
                Story::First | Story::Last | Story::Next | Story::Again | Story::Stop | Story::About(_) => Point::What,
            };
            let mut kept_back = false;
            let found = tr.memory.and_then(|memory| {
                // "That" is the last thing said that has an answer to this; the first and the last are of the whole story.
                let one = match question {
                    _ if named.is_some() => named,
                    Story::First => tr.told.first().copied(),
                    Story::Last => tr.told.last().copied(),
                    _ => None,
                };
                let these: Vec<u64> = one.map_or_else(|| tr.recent.iter().rev().copied().collect(), |source| vec![source]);
                these.into_iter().find_map(|source| match about(&ask, memory, source, point) {
                    Answer::Told(plan) => Some((source, plan)),
                    Answer::NotTold(_) => { kept_back = true; None }
                    Answer::NotKept | Answer::Gone => None,
                })
            });
            if let Some((source, plan)) = found {
                let mut turn = Turn::one(plan, None, latency);
                turn.parts[turn.main].source = Some(source);
                turn.parts[turn.main].basis = crate::basis::Basis::Mem(source);
                return turn;
            }
            match question {
                _ if kept_back => R::Decline,
                Story::Why => R::NoReason,
                _ => R::NoRecord,
            }
        }
        Dialogue::Family(question) => {
            use answers::families as family;
            let ask = family::Ask { me, asker, now, heard: tr.heard.unwrap_or(now), reg: direct(reg), g, memory: tr.memory, debts: tr.debts, tr, chain: tr.chain, episodes: tr.episodes };
            let found = family::choose(question.answer_family(), &tr.modes, tr.family_trace, || match question {
                Family::Close(whom) => family::acquaintance(&ask, whom),
                Family::Waiting(whom) => family::waiting(&ask, whom),
                Family::WhyLeft => family::why_left(&ask),
                Family::Way { mine, goods } => family::ways(&ask, mine, goods),
                Family::Known(question) => answers::sources::about_last(&ask, question),
                Family::Matter { event, whom } => answers::quarrels::matter(&ask, event, whom),
            });
            match found {
                Some(answer) => {
                    let mut turn = Turn::one(answer.plan, None, latency);
                    turn.parts[turn.main].source = answer.source;
                    turn.parts[turn.main].response = answer.words.map(Into::into);
                    return turn;
                }
                None if matches!(question, Family::Known(_)) => R::WhichClaim,
                None => return Turn::one(plan(Act::Assert, None, Certainty::DontKnow, reg), None, latency),
            }
        }
        Dialogue::Notice(topic) => {
            let seen = mentioned_kinds(ctx, tr);
            let ask = answers::news::Ask { me, asker, now, reg: direct(reg), g, mentioned: &seen };
            if let Some(plan) = answers::news::another(&ask, topic, tr.reports) {
                return Turn::one(plan, None, latency);
            }
            match topic {
                Notice::Today => R::NoNewsToday,
                Notice::News if tr.reports.is_empty() => return Turn::one(answers::news::tell(&ask, answers::news::Want::News), None, latency),
                Notice::News | Notice::More => R::NoMoreNews,
                Notice::OtherHelp => R::NoOtherHelp,
                Notice::Jobs | Notice::NeedWork => R::NoJobs,
                Notice::Hiring => R::NoHiring,
                Notice::HiringHere => R::NoJobHere,
            }
        }
        Dialogue::Personal(Personal::Newcomer, _) => R::Welcome,
        Dialogue::Personal(Personal::Glad, _) => R::Appreciate,
        Dialogue::Personal(Personal::Purpose, Some(item)) => {
            let used = kind_of(item).is_some_and(|kind| !own_things(g, me, kind).is_empty()
                && (needs_tool(me, kind, g) || (kind == Kind::Hammer &&
                    g.sim.world().people.get(me.index()).is_some_and(|p| matches!(p.trade.as_str(), "smith" | "carpenter")))));
            if used { R::ToolUse(item) } else { R::NoRecord }
        }
        Dialogue::Personal(Personal::Purpose, None) => R::WhichItem,
        Dialogue::Personal(topic @ (Personal::Need(_) | Personal::Help), _) => {
            let requested = match topic { Personal::Need(item) => item, _ => None };
            let need = |item| crate::motive::needed_kind(me, item, g, now).is_some() ||
                crate::motive::hungry_for(me, item, g).is_some() ||
                kind_of(item).is_some_and(|k| needs_tool(me, k, g));
            let found = requested.filter(|&item| need(item)).or_else(||
                requested.is_none().then(|| GOODS.into_iter()
                    .filter_map(concept_of).find(|&item| need(item))).flatten());
            if topic == Personal::Help && found.is_none() {
                if let Some(plan) = answers::news::request_work(&answers::news::Ask { me, asker, now, reg: direct(reg), g, mentioned: &mentioned_kinds(ctx, tr) }) {
                    return Turn::one(plan, None, latency);
                }
                R::NoHelpNeeded
            } else if let Some(item) = found.or(requested) {
                let thing = Np::Bare(item);
                let plan = Say::new(Act::Assert, Concept::Need).agent(Np::Speaker).thing(thing)
                    .negated(found.is_none()).register(direct(reg)).plan();
                return Turn::one(plan, None, latency);
            } else { R::NoNeeds }
        }
        Dialogue::AskedToBuy => {
            let keeper = workplace(g.sim.world(), &g.stands, me).is_some_and(|p| g.stands.iter().any(|s| s.who == asker && s.place == Some(p)));
            return Turn::one(families::choose(AnswerFamily::Exchange, &tr.modes, tr.family_trace, ||
                Some(answers::buying::answer(me, g, now, direct(reg), willing >= 25 || keeper)))
                .unwrap_or_else(|| plan(Act::Assert, None, Certainty::DontKnow, reg)), None, latency);
        }
        Dialogue::Invite { .. } if willing < 25 => R::Later,
        Dialogue::Invite { barter: false } => return Turn::one(wares(me, asker, None, g, reg, tr), None, latency),
        Dialogue::Invite { barter: true } => {
            if GOODS.into_iter().any(|k| would_sell(k, me, asker, g, tr)) { R::NoBarter } else { R::NoStock }
        }
        Dialogue::Challenge { lied: None, .. } => R::WhichClaim,
        Dialogue::Challenge { lied: Some(true), .. } => R::Decline,
        Dialogue::Challenge { lied: Some(false), topic, .. } if topic != tr.assertion.map(|m| m.fingerprint()) => R::WhichClaim,
        Dialogue::Challenge { lied: Some(false), why, .. } =>
            R::Deny { why, about: tr.assertion.cloned().map(Box::new) },
        Dialogue::Referral { trade, matched: true } => R::Suggestion(trade),
        Dialogue::Referral { trade, matched: false } => R::WhichTrade(trade),
        Dialogue::All { claims: Some(true) } => R::AllClaims,
        Dialogue::All { claims: Some(false) } => R::AllWords,
        Dialogue::All { claims: None } => R::WhichSet,
        Dialogue::Rephrase => R::Continue,
        Dialogue::UnresolvedRecall => R::NoRecord,
        Dialogue::WhichQuestion => R::WhichQuestion,
        Dialogue::Unclear | Dialogue::Truth => return Turn::one(Say::bare(Act::Clarify).plan(), None, latency),
    };
    let mut turn = Turn::one(response.plan(reg), None, latency);
    turn.parts[turn.main].response = Some(response.into());
    turn
}

fn respond_inner(me: PersonId, heard: &Analysis, ctx: &mut Context, g: &Ground, now: GameTime, bias: i8, tr: &Trade) -> Option<Turn> {
    if tr.organic && heard.sentences.len() >= 2 {
        let mut parts: Vec<Turn> = Vec::new();
        for r in heard.sentences.iter().take(PARTS) {
            let Some(part) = reply_to(me, heard, Some(r), false, ctx, g, now, bias, tr) else { continue };
            // One deed to a turn: a part that would do a second thing is left unsaid.
            if part.deed().is_some() && parts.iter().any(|p| p.deed().is_some()) {
                continue;
            }
            parts.push(part);
        }
        return join_sentence_answers(parts);
    }
    reply_to(me, heard, heard.readings.first(), true, ctx, g, now, bias, tr)
}

/// Keep one answer per accepted sentence before spending space on extras.
fn join_sentence_answers(parts: Vec<Turn>) -> Option<Turn> {
    let required = parts.iter().map(Turn::required_parts).sum::<usize>();
    let mut spare = PLAN_CAP.saturating_sub(required);
    let mut turn = Turn::of(Vec::new(), 0, None, 0);
    let mut carries_deed = None;
    for mut part in parts {
        part.retain_parts(&mut spare);
        turn.latency = turn.latency.max(part.latency);
        if part.deed().is_some() {
            carries_deed = Some(turn.parts.len() + part.main);
        }
        turn.parts.append(&mut part.parts);
    }
    turn.main = carries_deed.or_else(|| turn.parts.iter().position(|p| p.said.plan.utt.act != Act::Greet)).unwrap_or(0);
    (!turn.parts.is_empty()).then_some(turn)
}

/// The answer to one reading: the plan of `respond_one`, or for a statement of the player's that
/// the rules above leave unanswered, a reaction.
#[allow(clippy::too_many_arguments)]
fn reply_to(me: PersonId, heard: &Analysis, reading: Option<&Reading>, whole: bool, ctx: &mut Context, g: &Ground, now: GameTime, bias: i8, tr: &Trade) -> Option<Turn> {
    // What is meant, by a rule over what was said (intention.rs, docs/lingua.md#chart-reader): the answer is to the intention.
    // For the player's lines only; what residents say to one another is answered as said.
    let history = tr.intent && tr.memory.is_some() && reading.is_some_and(|r|
        matches!(r.utt.act, Act::AskIf | Act::AskWh(_)) && ctx.owner.is_some_and(|asker|
            answers::recall::asks(g.sim.world(), me, asker, &lingua::english::speech::heard(r).0)));
    let meant = match (tr.intent && !history, reading, ctx.owner.filter(|&a| a != me)) {
        (true, Some(r), Some(asker)) if asker.index() >= g.sim.bodies().len() => crate::intention::meant(r, me, asker, g, tr),
        _ => None,
    };
    let known_words = if whole {
        heard.unknown.is_empty() && heard.class_only.is_empty() && heard.unsupported.is_none()
    } else {
        heard.seq.messages.iter().filter(|part| part.reading.as_ref() == reading).all(|part| {
            part.clear() && !heard.class_only.iter().any(|&(from, to)| from < part.span.1 && part.span.0 < to)
        }) && heard.seq.messages.iter().any(|part| part.reading.as_ref() == reading)
    };
    let reading = meant.as_ref().or(reading);
    let said = respond_one(me, heard, reading, whole, known_words, ctx, g, now, bias, tr);
    // The work line of a request is two parts: the deed, then what the job pays (answers/news.rs `job_pay`).
    if let (Some((have, None, latency)), Some(asker)) = (&said, ctx.owner.filter(|&a| a != me)) {
        let seen = mentioned_kinds(ctx, tr);
        let ask = answers::news::Ask { me, asker, now, reg: have.register, g, mentioned: &seen };
        if let Some(pay) = answers::news::job_pay(&ask, have) {
            return Some(Turn::of(vec![have.clone(), pay], 0, None, *latency));
        }
    }
    // "I am Tom.": greeted by that name, and the resident's own name after it.
    if let Some((name, Some(Deed::Named), latency)) = &said {
        let greet = plan(Act::Greet, None, Certainty::Sure, name.register);
        return Some(Turn::of(vec![greet, name.clone()], 1, Some(Deed::Named), *latency));
    }
    if let Some((have, None, latency)) = &said {
        if let Some(cost) = price_after_stock(me, reading, have, ctx, g, tr) {
            return Some(Turn::stock_and_price(have.clone(), cost, *latency));
        }
    }
    if said.is_some() || !tr.organic {
        return said.map(|(p, d, l)| Turn::one(p, d, l));
    }
    let asker = ctx.owner.filter(|&a| a != me)?;
    // A promise of the player's that no rule takes ("I will go to the mill.") is heard as a thing told.
    let told = |r: &Reading| r.utt.act == Act::Assert
        || (tr.intent && r.utt.act == Act::Promise && r.utt.content.as_ref().is_some_and(|c| c.agent == Arg::Speaker));
    let r = reading.filter(|r| told(r) && r.confidence >= 50)?;
    let clear = !whole || (heard.unknown.is_empty() && heard.unsupported.is_none() && heard.missing.is_empty() && !heard.ambiguous_ref);
    let unknown = r.utt.content.as_ref().is_some_and(|c| [&c.agent, &c.patient, &c.thing, &c.owner, &c.place].iter().any(|x| **x == Arg::Unknown));
    if !clear || unknown {
        return None;
    }
    let low_listening = tr.listening.is_some_and(|l| l < 30);
    let reg = if low_listening { Register::Curt } else { cooler(register_for(me, asker, g), tr.suspicion) };
    // "I killed the boar.": thanked, and paid by the terms, to one who took the request up (answers/takeup.rs).
    // Only a told past: "I will kill the boar." is an offer to do it, "Did I kill the boar?" a question.
    let told_past = || matches!(lingua::english::speech::heard(r).0.nodes.first(), Some(lingua::mcl::Node::Ev { attrs, .. }) if matches!(attrs.tense, Some((lingua::mcl::Tense::Past, _))));
    if tr.intent && r.utt.act == Act::Assert && asker.index() >= g.sim.bodies().len() && told_past() {
        if let Some(c) = r.utt.content.as_ref() {
            let ask = answers::takeup::Ask { me, asker, now, reg: direct(reg), g, again: tr.again };
            match answers::takeup::reported(&ask, c, tr.norms) {
                Some(answers::takeup::Report::Said(plans)) => {
                    let main = plans.len() - 1;
                    resting_on(tr, crate::basis::Basis::World("requests"));
                    return Some(Turn::of(plans, main, None, 2 + slowness(me, g)));
                }
                Some(answers::takeup::Report::Doubt) => {
                    if let Some(p) = crate::listening::doubt_reply(me, asker, r, 100, tr.wide_memory, g, now, reg) {
                        resting_on(tr, crate::basis::Basis::Inferred("doubt"));
                        return Some(Turn::one(p, None, 2 + slowness(me, g)));
                    }
                }
                None => {}
            }
        }
    }
    if r.utt.act == Act::Assert && tr.listening.is_some_and(|l| l >= 60) {
        if let Some(doubt_plan) = crate::listening::doubt_reply(me, asker, r, tr.listening.unwrap_or(100), tr.wide_memory, g, now, reg) {
            resting_on(tr, crate::basis::Basis::Inferred("doubt"));
            return Some(Turn::one(doubt_plan, None, 2 + slowness(me, g)));
        }
    }
    // A reaction is for the player only: residents do not acknowledge one another's statements.
    if asker.index() < g.sim.bodies().len() {
        return None;
    }
    // What is told is weighed for how likely it is (`plausible.rs`); under a fifth it is doubted aloud and not taken in.
    if (tr.canon || tr.norms) && r.utt.act == Act::Assert {
        let known = crate::hear::met(&g.sim.world().people, &g.soc.minds, me);
        let h = crate::hear::Hearing { listener: me, speaker: asker, trust: 0, now, known: &known, likely: None };
        if let Ok(heard_line) = crate::hear::normalise_with(r, &h, tr.wide_memory, 100) {
            let (percent, rule) = crate::plausible::plausible_with(&heard_line.held.claim, me, asker, g, tr.worldgraph);
            if percent < crate::plausible::DOUBTED_BELOW {
                let latency = 2 + slowness(me, g);
                let contrary = g.soc.minds.contradicting_held(me, &heard_line.held.claim)
                    .filter(|held| rule == crate::plausible::CONTRADICTS_OWN && held.evidence >= world::Evidence::Witnessed);
                let (doubt, words) = match contrary {
                    Some(held) => (crate::listening::plan_for_contrary_held(held, me, asker, g, reg), None),
                    None => (lingua::english::lead::Response::Doubtful.plan(reg), Some(lingua::english::lead::Response::Doubtful)),
                };
                if let Some(out) = tr.beside {
                    *out.borrow_mut() = Some(answers::families::Beside { words, basis: crate::basis::Basis::Inferred(rule), ..Default::default() });
                }
                return Some(Turn::one(doubt, None, latency));
            }
        }
    }
    if tr.wide_memory {
        let (msg, _) = lingua::english::speech::heard(r);
        let asks_tool = msg.nodes.iter().any(|n| matches!(n, lingua::mcl::Node::En(lingua::mcl::Ent::Desc { concept, .. }) if lingua::mcl::legend::name_of(*concept) == "Tool"));
        if asks_tool {
            if let Some(p) = answers::combine::reply(me, asker, r, ctx, g, now, direct(reg)) {
                resting_on(tr, crate::basis::Basis::Inferred("combined"));
                return Some(Turn::one(p, None, 3 + slowness(me, g)));
            }
        }
    }
    let w = (i16::from(willing_toward(me, asker, g)) + i16::from(bias) - tr.suspicion.clamp(0, 100) as i16 / 2).clamp(0, 100) as u8;
    let keeper = workplace(g.sim.world(), &g.stands, me).is_some_and(|p| g.stands.iter().any(|s| s.who == asker && s.place == Some(p)));
    let (grudge, heated) = stance(me, asker, g, tr.suspicion);
    // Never silence for an understood statement: one unwilling, with a grudge, heated or barely listening answers curtly.
    if (w < 25 && !keeper) || grudge || heated || low_listening {
        let work = tr.intent && r.utt.content.as_ref().is_some_and(seeks_work);
        let said = if work { work_step(me, asker, g, tr, Register::Curt) } else { None };
        return Some(Turn::one(said.unwrap_or_else(|| acknowledgement(r.utt.content.as_ref(), Register::Curt)), None, 2 + slowness(me, g)));
    }
    Some(react(me, asker, r.utt.content.as_ref(), ctx, g, reg, 2 + slowness(me, g), tr))
}

fn price_after_stock(
    me: PersonId, reading: Option<&Reading>, have: &SpeechPlan, ctx: &mut Context, g: &Ground, tr: &Trade,
) -> Option<SpeechPlan> {
    // Decision 62: a seller answering a stock question also names a price.
    let asker = ctx.owner.filter(|&a| tr.organic && tr.intent && a.index() >= g.sim.bodies().len())?;
    let r = reading.filter(|r| r.utt.act == Act::AskIf)?;
    let c = r.utt.content.as_ref().filter(|c| c.pred == Concept::Have && c.agent == Arg::Addressee && !c.neg)?;
    let Arg::Thing { concept, det, .. } = c.thing else { return None };
    if have.utt.act != Act::Assert || !have.utt.content.as_ref().is_some_and(|c| c.pred == Concept::Have && !c.neg) {
        return None;
    }
    let kind = kind_for(concept, me, g, true)?;
    if !would_sell(kind, me, asker, g, tr) {
        return None;
    }
    let reg = cooler(register_for(me, asker, g), tr.suspicion);
    let mut offer = Content::new(Concept::Cost);
    offer.thing = Arg::Thing { concept, det, referent: None };
    if c.qty.is_some_and(|count| count > 99 || count > own_things(g, me, kind).iter().map(|&(_, n)| u32::from(n)).sum()) {
        return None;
    }
    offer.qty = c.qty;
    let (cost, _, _) = price(me, asker, &offer, ctx, g, reg, slowness(me, g), &Trade { focus_on: false, ..*tr })?;
    (cost.utt.act == Act::Assert && cost.utt.content.as_ref().is_some_and(|c| c.pred == Concept::Cost)).then_some(cost)
}

#[allow(clippy::too_many_arguments)]
fn respond_one(
    me: PersonId,
    heard: &Analysis,
    reading: Option<&Reading>,
    whole: bool,
    known_words: bool,
    ctx: &mut Context,
    g: &Ground,
    now: GameTime,
    bias: i8,
    tr: &Trade,
) -> Option<(SpeechPlan, Option<Deed>, u32)> {
    let asker = ctx.owner.filter(|&a| a != me)?;
    let wary = tr.suspicion.clamp(0, 100) as i16;
    let w = (i16::from(willing_toward(me, asker, g)) + i16::from(bias) - wary / 2).clamp(0, 100) as u8;
    let (grudge, heated) = stance(me, asker, g, tr.suspicion);
    let low_listening = tr.listening.is_some_and(|l| l < 30);
    // A grudge, high-arousal anger or fear, or low listening (< 30) makes the answer short (register Curt).
    let reg = if grudge || heated || low_listening { Register::Curt } else { cooler(register_for(me, asker, g), tr.suspicion) };
    let slow = slowness(me, g);
    let today = now.day() as u32;
    let rel = g.soc.minds.relation(me, asker);
    // A line of several sentences is read by parts: what is unclear in another sentence does not unsettle this one.
    // The reader puts the place sought by "Where can I find the smith?" in the patient and reports the thing missing:
    // for that question of the place, the missing thing is no gap.
    let player = tr.organic && tr.intent && asker.index() >= g.sim.bodies().len();
    let finds = tr.organic && reading.is_some_and(|r| {
        let c = r.utt.content.as_ref();
        answers::place::asks(r.utt.act, c) || (player && answers::own::asks(r.utt.act, c))
    });
    let closes = player && open_quote(g, me, asker).is_some() && reading.is_some_and(|r| {
        r.utt.act == Act::Promise && r.utt.content.as_ref().is_some_and(|c| c.pred == Concept::Take && !c.neg && c.qty.is_some() && matches!(c.thing, Arg::None | Arg::Unknown))
    });
    // "Do you want to buy something?": goods left open are no gap, the answer asks for them or names its own.
    let message = reading.map(|r| lingua::english::speech::heard(r).0);
    let offered = message.as_ref().filter(|_| player)
        .and_then(|m| answers::buying::asked(m, !heard.unknown.is_empty() || !heard.class_only.is_empty()));
    let missing = |m: &[lingua::english::Role]| {
        use lingua::english::Role::{Patient, Thing};
        m.is_empty() || ((finds || closes) && m.iter().all(|r| *r == Thing)) || (offered.is_some() && m.iter().all(|r| matches!(r, Thing | Patient)))
    };
    let clear = reading.is_some_and(|r| r.confidence >= 50)
        && (!whole
            || (heard.unknown.is_empty() && heard.unsupported.is_none() && missing(&heard.missing) && !heard.ambiguous_ref))
        && (whole || offered.is_some()
            || !reading.and_then(|r| r.utt.content.as_ref()).is_some_and(|c| [&c.agent, &c.patient, &c.thing, &c.owner, &c.place].iter().any(|x| **x == Arg::Unknown)));
    // A reading that rests on a word known only by its class, or that has a role of no known thing, never
    // leads to a reply that commits (an acceptance, a refusal, a promise, a fact): it is asked about.
    let committing = |a: Act| matches!(a, Act::Assert | Act::Request | Act::Offer | Act::Propose | Act::Promise | Act::Accept | Act::Refuse | Act::Exclaim | Act::Warn);
    let guessed = reading.is_some_and(|r| {
        let unknown_role = r.utt.content.as_ref().is_some_and(|c| [&c.agent, &c.patient, &c.thing, &c.owner, &c.place].iter().any(|x| **x == Arg::Unknown));
        (whole && !heard.class_only.is_empty() && lingua::english::rests_on_class(r.utt.act)) || (unknown_role && !closes && committing(r.utt.act))
    });
    // A question about what was seen, said, sold or talked of: answered from the memory when it is on. The reading of such a
    // question may leave a role unsaid ("How much did I pay?"): the memory does not need it said, so that is no gap.
    let recalled = match (tr.organic, tr.memory, message.as_ref()) {
        (true, Some(memory), Some(message)) => {
            let ask = answers::recall::Ask { me, asker, now, heard: tr.heard.unwrap_or(now), reg, g, memory, since: tr.since, last_question: tr.last_question, basis: tr.basis };
            answers::recall::answer(&ask, message)
        }
        _ => None,
    };
    // A question of the families of events is answered from the evidence of its family, before any older answer. A role
    // left open is the family's to judge; a word the resident does not know is asked about first.
    // What it will do tomorrow (answers/plans.rs): from its agreed requests, its loans and its routine, before the families.
    let plans = message.as_ref().filter(|_| player && tr.intent && !grudge && known_words && recalled.is_none() && offered.is_none()).and_then(|m| {
        answers::plans::reply(&answers::plans::Ask { me, asker, reg: direct(reg), g, tr }, m)
    });
    // A habit of the one asked ("Do you work at the farm every day?", answers/habit.rs), with `peel` on: from its routine and
    // its trade, before the families too.
    let habit = message.as_ref().filter(|_| player && tr.intent && tr.peel && !grudge && known_words && recalled.is_none() && offered.is_none() && plans.is_none()).filter(|m| answers::habit::asks(m)).and_then(|m| {
        answers::habit::answer(&answers::habit::Ask { me, asker, reg: direct(reg), g, tr }, m)
    });
    let family = message.as_ref().filter(|_| player && !grudge && known_words && recalled.is_none() && offered.is_none() && plans.is_none() && habit.is_none()).and_then(|m| {
        let ask = answers::families::Ask { me, asker, now, heard: tr.heard.unwrap_or(now), reg: direct(reg), g, memory: tr.memory, debts: tr.debts, tr, chain: tr.chain, episodes: tr.episodes };
        families::answer_traced(&ask, m, &tr.modes, tr.family_trace)
    });
    let clear = (clear && !guessed) || ((recalled.is_some() || family.is_some() || plans.is_some() || habit.is_some()) && reading.is_some_and(|r| r.confidence >= 50));
    ctx.mention(RefKind::Person(asker));
    // A keeper in their own shop, with the asker standing there, is addressed: they always answer.
    let keeper = tr.organic && workplace(g.sim.world(), &g.stands, me).is_some_and(|p| g.stands.iter().any(|s| s.who == asker && s.place == Some(p)));
    if tr.listening.is_some_and(|l| l < 50) && !heard.unknown.is_empty() {
        if w < 25 && !keeper {
            return None;
        }
        return Some((plan(Act::Clarify, None, Certainty::Sure, reg), None, 2 + slow));
    }
    if !clear {
        // Of several sentences, one that cannot be read is passed over: the others are answered.
        if !whole || (w < 25 && !keeper) {
            return None;
        }
        return Some((plan(Act::Clarify, None, Certainty::Sure, reg), None, 2 + slow));
    }
    // Both sides of a past transaction can have the same roles as a
    // present bid. A supported event reading has already resolved them.
    if let Some((answer, line)) = recalled {
        if let Some(out) = tr.recalled { *out.borrow_mut() = Some(line); }
        return Some((answer, None, 2 + slow));
    }
    if let Some(answer) = plans {
        return Some((answer, None, 2 + slow));
    }
    if let Some(answer) = habit {
        let basis = answer.basis.unwrap_or(crate::basis::Basis::Formula);
        if answer.basis.is_some() {
            resting_on(tr, basis);
        }
        // The sentence after a no (where they are instead) goes beside the plan.
        if let (Some(out), false) = (tr.beside, answer.more.is_empty()) {
            let more = answer.more.into_iter().map(|plan| (plan, basis)).collect();
            out.borrow_mut().get_or_insert_with(Default::default).more = more;
        }
        return Some((answer.plan, None, 2 + slow));
    }
    if let Some(answer) = family {
        if let Some(out) = tr.beside { *out.borrow_mut() = Some(answers::families::Beside { source: answer.source, words: answer.words, ..Default::default() }); }
        return Some((answer.plan, None, 2 + slow));
    }
    // One query over what the resident holds (answers/query.rs): questions about the one asked and about people. With `basis`
    // off the modes `Own` and `People` are as `Legacy`; `Selected` answers only when the query finds something, else the
    // older arms below say the line. A question an older arm decides by character (the name, the home, the kin, another
    // person) stays with that arm: it may refuse, and the query cannot.
    // What lies beyond the town (answers/canon.rs): from the beliefs of the canon only, said as a tale or as held; nobody's
    // character decides it (a belief is not private), and one who holds nothing leaves the line to the ladder.
    if let (Some(m), true) = (message.as_ref(), player && tr.basis && tr.canon && !grudge
        && tr.modes.get(AnswerFamily::Canon) == Mode::Selected
        && reading.is_some_and(|r| answers::canon::asks(r.utt.act, r.utt.content.as_ref())))
    {
        let q = answers::query::Query { me, asker, now, g, tr };
        if let Some(turn) = answers::canon::reply(&q, m, direct(reg)) {
            resting_on(tr, turn.parts[turn.main].basis);
            // What the canon says after its main sentence ("My grandfather saw a dragon.") goes beside the plan.
            if let Some(out) = tr.beside {
                let more: Vec<_> = turn.parts.iter().skip(turn.main + 1).map(|part| (part.said.plan.clone(), part.basis)).collect();
                if !more.is_empty() {
                    out.borrow_mut().get_or_insert_with(Default::default).more = more;
                }
            }
            return Some((turn.plan().clone(), None, 3 + slow));
        }
    }
    let decided = reading.is_some_and(|r| {
        let c = r.utt.content.as_ref();
        c.is_some_and(|c| c.pred == Concept::Name) || answers::own::asks(r.utt.act, c) || answers::people::asks(r.utt.act, c)
    });
    let query_family = message.as_ref().filter(|_| player && tr.basis && !grudge && !decided)
        .and_then(answers::query::family_of).filter(|family| tr.modes.get(*family) == Mode::Selected);
    if let (Some(m), Some(_)) = (message.as_ref(), query_family) {
        let q = answers::query::Query { me, asker, now, g, tr };
        if let Some(turn) = answers::query::answer(&q, m, direct(reg)) {
            resting_on(tr, turn.parts[turn.main].basis);
            return Some((turn.plan().clone(), None, 2 + slow));
        }
    }
    let utt = &reading?.utt;
    let c = utt.content.as_ref();
    if matches!(utt.act, Act::AskIf | Act::AskWh(Wh::What)) && offered.is_some() {
        let answer = families::choose(AnswerFamily::Exchange, &tr.modes, tr.family_trace, || {
            if let Some(goods) = c.and_then(answers::buying::for_bid).filter(|_| offered == Some(answers::buying::Offered::Named)) {
                return bid_for(me, &goods, g, now, reg, slow);
            }
            let willing = (w >= 25 || keeper) && !grudge && offered == Some(answers::buying::Offered::Unsaid);
            Some((answers::buying::answer(me, g, now, direct(reg), willing), None, 3 + slow))
        });
        if tr.modes.get(AnswerFamily::Exchange) == Mode::Selected {
            return answer;
        }
    }
    let sure = |act, content| plan(act, content, Certainty::Sure, reg);
    let dont_know = |reg| plan(Act::Assert, None, Certainty::DontKnow, reg);
    // Packet OF: a question with no ready answer climbs the ladder (answers/fallback.rs); off, it is "I don't know."
    let no_answer = |old: SpeechPlan| if tr.ladder {
        let lad = answers::fallback::Lad { me, asker, now, reg, g, again: tr.again };
        // Packet O6: a yes-or-no question about an event is "I don't know.", not a referral to a trade.
        match tr.intent.then(|| answers::fallback::unknown_event(&lad, utt.act, c)).flatten() {
            Some(p) => { resting_on(tr, crate::basis::Basis::Formula); p }
            None => match tr.canon.then(|| c.and_then(|c| answers::fallback::far_referral(&lad, c))).flatten() {
                Some(p) => { resting_on(tr, crate::basis::Basis::Inferred("referral")); p }
                None => { resting_on(tr, crate::basis::Basis::Formula); answers::fallback::ladder(&lad, utt.act, c) }
            },
        }
    } else { old };
    match utt.act {
        // "I will kill the boar for 15 coins.": taken up, weighed and answered as the menu would (answers/takeup.rs).
        Act::Promise | Act::Offer if player && c.is_some_and(|c| answers::takeup::asks(utt.act, c)) => {
            let ask = answers::takeup::Ask { me, asker, now, reg: direct(reg), g, again: tr.again };
            let (said, deed) = answers::takeup::reply(&ask, utt.act, c?)?;
            resting_on(tr, crate::basis::Basis::World("requests"));
            decided_because(tr, answers::takeup::decline_reason(&ask, &said, deed.as_ref()));
            Some((said, deed, 3 + slow))
        }
        // Only a gift from someone carrying the meat can propose a transfer.
        Act::Offer | Act::Assert | Act::Propose | Act::Request
            if player && c.is_some_and(|c| answers::takeup::meat_gift(utt.act, c)) && g.soc.goods.get(asker.index()).is_some_and(|h| h.count(Item::Meat) > 0) =>
        {
            let said = sure(Act::Thank, None);
            Some((said, Some(Deed::TakeMeat), 2 + slow))
        }
        // "Did you post a notice?", "What is the reward?": from the request book (answers/takeup.rs).
        Act::AskIf | Act::AskWh(Wh::What) if player && c.is_some_and(|c| answers::takeup::asks_posted(utt.act, c)) => {
            let ask = answers::takeup::Ask { me, asker, now, reg: direct(reg), g, again: tr.again };
            resting_on(tr, crate::basis::Basis::World("requests"));
            Some((answers::takeup::reply_posted(&ask, utt.act, c?)?, None, 3 + slow))
        }
        // "Yes." to the sum a request was countered with: the terms are agreed.
        Act::Accept if player && c.is_none() && open_quote(g, me, asker).is_none() && answers::takeup::counter_in_talk(me, asker, g.requests, tr.again).is_some() => {
            let ask = answers::takeup::Ask { me, asker, now, reg: direct(reg), g, again: tr.again };
            let (said, deed) = answers::takeup::accept(&ask)?;
            resting_on(tr, crate::basis::Basis::World("requests"));
            Some((said, Some(deed), 2 + slow))
        }
        // A grudge refuses what is asked or offered, outright and curtly. The refusal is an answer: a keeper at
        // the counter who bears a grudge still says it to the face of the one who stands there.
        Act::Request | Act::Offer | Act::Propose if grudge => Some((plan(Act::Refuse, None, Certainty::Sure, Register::Curt), None, 2 + slow)),
        Act::AskIf | Act::Offer if player && tr.organic && c.is_some_and(|c| !c.neg &&
            matches!((&c.agent, &c.patient, c.pred, utt.act),
                (Arg::Addressee, Arg::Speaker, Concept::Buy, Act::AskIf) |
                (Arg::Speaker, Arg::Addressee, Concept::Sell, Act::Offer))) => {
            resting_on(tr, crate::basis::Basis::World("stock"));
            bid_for(me, c?, g, now, reg, slow)
        }
        Act::Greet => {
            if w < 25 {
                return None;
            }
            // A plain greeting is "hello" or "good day", by a draw from who, whom and when.
            let draw = (u64::from(me.0) * 31 + u64::from(asker.0) * 17 + now.0 / 3600) % 2;
            let greet_reg = if reg == Register::Plain && draw == 1 { Register::Polite } else { reg };
            let mut p = plan(Act::Greet, None, Certainty::Sure, greet_reg);
            p.emoji = utt.cue.is_some() && reg == Register::Warm;
            Some((p, None, 1 + slow))
        }
        Act::Farewell => Some((sure(Act::Farewell, None), Some(Deed::Leave), 1 + slow)),
        // Organic: thanks is met with "You're welcome", an apology with "No harm done", and "How are you?"
        // is answered from the person's needs and mood.
        Act::Thank if tr.organic => Some((welcome(reg), None, 1 + slow)),
        Act::Apologize if tr.organic => Some((forgive(reg), None, 1 + slow)),
        // Organic: the talk about the talk, "Repeat that.", "Are you sure?": from the last line said (answers/talk.rs).
        _ if tr.organic && answers::talk::asks(utt.act, c) && answers::talk::reply_with(&answers::talk::Ask { me, asker, now, reg, g, again: tr.again }, utt.act, c, tr.ladder).is_some() => {
            let ask = answers::talk::Ask { me, asker, now, reg, g, again: tr.again };
            resting_on(tr, crate::basis::Basis::Inferred("last-line"));
            Some((answers::talk::reply_with(&ask, utt.act, c, tr.ladder)?, None, 2 + slow))
        }
        // Organic: requests and commands decided from the state of the one asked, with a reason (answers/requests.rs).
        Act::Request if tr.organic && answers::requests::asks(utt.act, c) => {
            let ask = answers::requests::Ask { me, asker, now, reg: direct(reg), g, willing: w };
            let (said, deed) = answers::requests::reply(&ask, utt.act, c?)?;
            resting_on(tr, crate::basis::Basis::World("request"));
            decided_because(tr, answers::requests::reason_of(&ask, &said));
            Some((said, deed, 3 + slow))
        }
        Act::AskWh(Wh::What)
            if tr.organic && c.is_some_and(|c| c.pred == Concept::Be && c.agent == Arg::Addressee && c.quality.is_some() && c.thing == Arg::None) =>
        {
            if w < 25 {
                return None;
            }
            resting_on(tr, crate::basis::Basis::SelfModel);
            Some((how_i_am(me, g, now, reg), None, 2 + slow))
        }
        // Organic: where a place or a person is, where to sleep or eat, what this place is called: from what the
        // listener knows (answers/place.rs); the other families of questions get their own arms beside it.
        Act::AskWh(Wh::Where | Wh::What) | Act::AskIf if tr.organic && answers::place::asks(utt.act, c) => {
            let ask = answers::place::Ask { me, asker, now, reg, g };
            if tr.wide_memory && answers::place::reply(&ask, utt.act, c?).is_none_or(|p| p.certainty == Certainty::DontKnow) {
                if let Some(p) = reading.and_then(|rd| answers::combine::reply(me, asker, rd, ctx, g, now, direct(reg))) {
                    resting_on(tr, crate::basis::Basis::Inferred("combined"));
                    return Some((p, None, 3 + slow));
                }
            }
            let mut said = answers::place::reply_with(&ask, utt.act, c?, tr.ladder)?;
            said.register = direct(reg);
            resting_on(tr, if said.certainty == Certainty::DontKnow { crate::basis::Basis::Formula } else { crate::basis::Basis::Inferred("place") });
            Some((said, None, 3 + slow))
        }
        // Organic: who someone is, whether they are known, what is thought of them (answers/people.rs).
        Act::AskWh(Wh::Who | Wh::What) | Act::AskIf | Act::Request if tr.organic && answers::people::asks(utt.act, c) => {
            let ask = answers::people::Ask { me, asker, now, reg, g };
            if tr.wide_memory && answers::people::reply(&ask, utt.act, c?).is_none_or(|p| p.certainty == Certainty::DontKnow) {
                if let Some(p) = reading.and_then(|rd| answers::combine::reply(me, asker, rd, ctx, g, now, direct(reg))) {
                    resting_on(tr, crate::basis::Basis::Inferred("combined"));
                    return Some((p, None, 3 + slow));
                }
            }
            let mut said = answers::people::reply_with(&ask, utt.act, c?, tr.ladder.then_some(tr.again))?;
            said.register = direct(reg);
            // What the old arm says of people rests on what the one asked holds of them: told, else not known at all.
            let nothing_held = c.is_some_and(|k| answers::people::gossip_empty(&ask, utt.act, k));
            resting_on(tr, if nothing_held {
                crate::basis::Basis::Inferred("nothing-held")
            } else if said.certainty == Certainty::DontKnow {
                crate::basis::Basis::Formula
            } else {
                crate::basis::Basis::Inferred("people")
            });
            Some((said, None, 3 + slow))
        }
        // Organic: the time, the day, whether it is late, the season and the weather, from what the world models (answers/time.rs).
        Act::AskWh(Wh::What | Wh::When) | Act::AskIf if tr.organic && answers::time::asks(utt.act, c, tr.intent) => {
            let ask = answers::time::Ask { now, reg, calendar: tr.intent };
            let mut said = answers::time::reply_in(g.sim.world().params.seed, &ask, utt.act, c?)?;
            said.register = direct(reg);
            resting_on(tr, crate::basis::Basis::World("calendar"));
            Some((said, None, 3 + slow))
        }
        // Organic: the one asked, about themselves: trade, home, workplace, kin (answers/own.rs).
        Act::AskWh(Wh::What | Wh::Where | Wh::HowMuch | Wh::HowMany | Wh::Why) | Act::AskIf if tr.organic && answers::own::asks(utt.act, c) => {
            let ask = answers::own::Ask { me, asker, now, reg, g, intent: tr.intent && asker.index() >= g.sim.bodies().len() };
            let mut said = answers::own::reply(&ask, utt.act, c?)?;
            said.register = direct(reg);
            resting_on(tr, crate::basis::Basis::SelfModel);
            if answers::own::refused(&said) {
                decided_because(tr, answers::own::refusal_reason(me, asker, g, true));
            }
            // With `peel`: the routine of the day is told in two sentences ("What do you usually do?"); the second goes beside.
            if let (true, Some(out)) = (tr.peel, tr.beside) {
                let more: Vec<_> = answers::own::routine_more(&ask, utt.act, c?).into_iter().map(|mut p| {
                    p.register = direct(reg);
                    (p, crate::basis::Basis::SelfModel)
                }).collect();
                if !more.is_empty() {
                    out.borrow_mut().get_or_insert_with(Default::default).more = more;
                }
            }
            Some((said, None, 3 + slow))
        }
        // Organic: what happened, who needs help, what there is to do: from what the listener holds (answers/news.rs).
        Act::AskWh(Wh::What | Wh::Who) | Act::AskIf if tr.organic && answers::news::asks(utt.act, c) => {
            let content = c?;
            if player && matches!(answers::news::want(utt.act, content), Some(answers::news::Want::Help | answers::news::Want::Work)) {
                if let Some(said) = posted_hands(me, asker, g, tr, reg) {
                    resting_on(tr, crate::basis::Basis::World("board"));
                    return Some((said, None, 3 + slow));
                }
                if let Some(who) = needs_a_hand(me, asker, g, tr) {
                    let said = Say::new(Act::Assert, Concept::Need).agent(who).thing(Np::Bare(Concept::Help)).register(direct(reg)).plan();
                    resting_on(tr, crate::basis::Basis::World("needs"));
                    return Some((said, None, 3 + slow));
                }
            }
            let seen = mentioned_kinds(ctx, tr);
            let ask = answers::news::Ask { me, asker, now, reg, g, mentioned: &seen };
            let mut said = answers::news::reply(&ask, utt.act, content)?;
            // Work asked of one who knows of none is said so, not left a bare "I don't know.".
            if said.certainty == Certainty::DontKnow && answers::news::want(utt.act, content) == Some(answers::news::Want::Work) {
                said = lingua::english::lead::Response::NoJobs.plan(reg);
            }
            if tr.ladder && said.certainty == Certainty::DontKnow && content.pred == Concept::Need {
                said = answers::fallback::nobody_needs(reg);
            }
            said.register = direct(reg);
            resting_on(tr, if said.certainty == Certainty::DontKnow { crate::basis::Basis::Formula } else { crate::basis::Basis::Inferred("news") });
            Some((said, None, 3 + slow))
        }
        // "What is my name?": from what the asker told this resident (PlayerFacts or wide memory), never invented.
        Act::AskWh(Wh::What | Wh::Who) if tr.organic && c.is_some_and(|c| c.pred == Concept::Name && c.owner == Arg::Speaker) => {
            if tr.wide_memory {
                if let Some(p) = reading.and_then(|rd| answers::combine::reply(me, asker, rd, ctx, g, now, direct(reg))) {
                    resting_on(tr, crate::basis::Basis::Inferred("combined"));
                    return Some((p, None, 2 + slow));
                }
            }
            let said = told_name(tr.facts, reg, dont_know);
            told_ground(tr, &said, asker);
            Some((said, None, 2 + slow))
        }
        // "Do you know my name?" / "Do you remember my name?": the name the asker told, if held (the name is the thing).
        Act::AskIf if tr.organic && c.is_some_and(|c| matches!(c.pred, Concept::Know | Concept::Remember) && c.agent == Arg::Addressee && matches!(c.thing, Arg::Thing { concept: Concept::Name, .. })) => {
            if tr.wide_memory {
                if let Some(p) = reading.and_then(|rd| answers::combine::reply(me, asker, rd, ctx, g, now, direct(reg))) {
                    resting_on(tr, crate::basis::Basis::Inferred("combined"));
                    return Some((p, None, 2 + slow));
                }
            }
            let said = told_name(tr.facts, reg, dont_know);
            told_ground(tr, &said, asker);
            Some((said, None, 2 + slow))
        }
        // "What do I do for a living?": the trade the asker told.
        Act::AskWh(Wh::What) if tr.organic && c.is_some_and(|c| c.pred == Concept::Do && c.agent == Arg::Speaker && c.thing == Arg::Asked) => {
            if tr.wide_memory {
                if let Some(p) = reading.and_then(|rd| answers::combine::reply(me, asker, rd, ctx, g, now, direct(reg))) {
                    resting_on(tr, crate::basis::Basis::Inferred("combined"));
                    return Some((p, None, 2 + slow));
                }
            }
            let said = told_trade(tr.facts, reg, dont_know);
            told_ground(tr, &said, asker);
            Some((said, None, 2 + slow))
        }
        Act::Thank | Act::Apologize => Some((sure(Act::Accept, None), None, 1 + slow)),
        Act::AskWh(Wh::What | Wh::Who) if c.is_some_and(|c| c.pred == Concept::Name && c.owner == Arg::Addressee) => {
            let who = g.sim.world().people.get(me.index())?;
            resting_on(tr, crate::basis::Basis::SelfModel);
            let sociable = u32::from(who.temperament.sociability.0) * 100 / 65_535 >= 35;
            let tells = w >= 45 && (rel.familiarity >= 10 || sociable);
            // "Who are you?" (with `peel`): the trade or the workplace first, always; then the name, or why not, beside it.
            if let (true, true, Act::AskWh(Wh::Who), Some(out)) = (tr.peel, tr.intent, utt.act, tr.beside) {
                let first = answers::own::trade(&answers::own::Ask { me, asker, now, reg: direct(reg), g, intent: true });
                let second = if tells {
                    let said = Say::new(Act::Assert, Concept::Name).owner(Np::Speaker).thing(Np::Name(who.name.clone())).register(direct(reg));
                    answers::Said::said(said)
                } else {
                    decided_because(tr, answers::own::refusal_reason(me, asker, g, false));
                    if tr.organic {
                        answers::own::refusal(&answers::own::Ask { me, asker, now, reg: Register::Polite, g, intent: true })
                    } else {
                        plan(Act::Refuse, None, Certainty::Sure, Register::Curt)
                    }
                };
                out.borrow_mut().get_or_insert_with(Default::default).more = vec![(second, crate::basis::Basis::SelfModel)];
                return Some((first, None, 2 + slow));
            }
            if tells {
                let said = Say::new(Act::Assert, Concept::Name).owner(Np::Speaker).thing(Np::Name(who.name.clone())).register(direct(reg));
                Some((answers::Said::said(said), None, 2 + slow))
            } else if tr.organic && tr.intent {
                // Packet O4a: the refusal says why (a stranger: "I don't know you."), by what decides it.
                decided_because(tr, answers::own::refusal_reason(me, asker, g, false));
                Some((answers::own::refusal(&answers::own::Ask { me, asker, now, reg: Register::Polite, g, intent: true }), None, 2 + slow))
            } else {
                decided_because(tr, answers::own::refusal_reason(me, asker, g, false));
                Some((plan(Act::Refuse, None, Certainty::Sure, Register::Curt), None, 2 + slow))
            }
        }
        Act::AskWh(Wh::Whose) => {
            resting_on(tr, crate::basis::Basis::World("ownership"));
            whose(me, c?, ctx, g, reg, slow)
        }
        Act::AskIf if c.is_some_and(|c| c.pred == Concept::Have) => {
            resting_on(tr, crate::basis::Basis::World("stock"));
            have(me, asker, now, c?, ctx, g, reg, slow, tr)
        }
        Act::AskWh(Wh::HowMuch) | Act::Request
            if c.is_some_and(|c| matches!(c.pred, Concept::Cost | Concept::Buy | Concept::Give | Concept::Take) || (c.pred == Concept::Sell && !c.neg && c.agent == Arg::Addressee && matches!(c.thing, Arg::Thing { concept, .. } if kind_for(concept, me, g, tr.organic).is_some()))) =>
        {
            resting_on(tr, crate::basis::Basis::World("prices"));
            // "How much would you give me for a hide?": the asker offers to sell (packets OG): what the resident would pay.
            if (tr.guard_sales || tr.og.on()) && utt.act == Act::AskWh(Wh::HowMuch) {
                if let Some(said) = sell_offer(me, c?, g, now, reg, slow) {
                    return Some(said);
                }
            }
            price(me, asker, c?, ctx, g, reg, slow, tr)
        }
        Act::AskIf if player && c.is_some_and(|c| c.pred == Concept::Sell && c.agent == Arg::Addressee
            && matches!(c.thing, Arg::Thing { .. }) && (!c.neg || matches!(c.time, Time::None | Time::Now))) => {
            resting_on(tr, crate::basis::Basis::World("prices"));
            price(me, asker, c?, ctx, g, reg, slow, tr)
        }
        Act::AskWh(Wh::What) if player && c.is_some_and(|c| c.pred == Concept::Sell && !c.neg && c.agent == Arg::Addressee && (c.thing == Arg::Asked || c.patient == Arg::Asked)) => {
            resting_on(tr, crate::basis::Basis::World("stock"));
            let asked_place = &c?.place;
            let place = answers::place::meant(&answers::place::Ask { me, asker, now, reg, g }, asked_place);
            if *asked_place != Arg::None && place.is_none() {
                return Some((plan(Act::Assert, None, Certainty::DontKnow, reg), None, 3 + slow));
            }
            Some((wares(me, asker, place, g, reg, tr), None, 3 + slow))
        }
        Act::Promise if c.is_some_and(|c| c.pred == Concept::Take) => {
            let wanted = c.and_then(|c| c.qty);
            resting_on(tr, crate::basis::Basis::World("stock"));
            if tr.organic && open_quote(g, me, asker).is_none() {
                return unquoted(me, asker, c?, ctx, g, reg, slow, tr);
            }
            // "I'll take the cheaper one": the reader has named the thing, and its price is the one open
            let named = c.and_then(|c| match c.thing {
                Arg::Thing { referent: Some(r), .. } => tr.open.iter().find(|q| q.thing.0 == r && q.me == me && q.asker == asker).copied(),
                _ => None,
            });
            match named {
                Some(q) if g.quote != Some(q) => buy(me, asker, wanted, ctx, &g.with_quote(Some(q)), reg, slow, tr),
                _ => buy(me, asker, wanted, ctx, g, reg, slow, tr),
            }
        }
        // "Here you are." or "Yes" with no price open (the deal is done, or none was asked): a word to the
        // player, never silence; the villagers do not thank one another.
        // Packet OF: "Yes." or "No." to the question back of the ladder is its answer, never "I see.".
        Act::Accept | Act::Refuse if tr.ladder && c.is_none() && answers::fallback::asked_question_back(tr.again) && open_quote(g, me, asker).is_none() => {
            let lad = answers::fallback::Lad { me, asker, now, reg, g, again: tr.again };
            Some((answers::fallback::answer_back(&lad, utt.act == Act::Accept)?, None, 2 + slow))
        }
        Act::Accept => buy(me, asker, None, ctx, g, reg, slow, tr).inspect(|_| resting_on(tr, crate::basis::Basis::World("stock"))).or_else(|| {
            // "Here you are." closes a deal, and is thanked; an "Ok." with nothing open is a short acknowledgement, or no word.
            let dealt = tr.again.is_some_and(|p| {
                matches!(p.utt.act, Act::Accept | Act::Offer | Act::Thank)
                    || crate::line::has_pred(p, &[Concept::Sell, Concept::Cost, Concept::Give, Concept::Bring, Concept::Lend, Concept::Pay])
            });
            if tr.organic && !dealt {
                let ask = answers::talk::Ask { me, asker, now, reg, g, again: tr.again };
                return answers::talk::acknowledge(&ask, false).map(|p| (p, None, 1 + slow));
            }
            (asker.index() >= g.sim.bodies().len()).then(|| (sure(Act::Thank, None), None, 2 + slow))
        }),
        Act::Refuse if tr.organic && c.is_none() && open_quote(g, me, asker).is_none() => {
            let ask = answers::talk::Ask { me, asker, now, reg, g, again: tr.again };
            answers::talk::acknowledge(&ask, true).map(|p| (p, None, 1 + slow))
        }
        // "Too much": the seller comes down by a bounded step, or holds. Nothing changes hands.
        Act::Refuse if c.is_some_and(|c| c.pred == Concept::Buy) && open_quote(g, me, asker).is_some() => {
            resting_on(tr, crate::basis::Basis::World("prices"));
            come_down(me, asker, ctx, g, reg, slow, tr)
        }
        // "How about four": taken at or above the floor, else met halfway or held.
        Act::Propose if c.is_some_and(|c| c.pred == Concept::Pay && c.coins.is_some()) && open_quote(g, me, asker).is_some() => {
            resting_on(tr, crate::basis::Basis::World("prices"));
            counter(me, asker, c?.coins?, ctx, g, reg, slow, tr)
        }
        // "How much wheat do you have?": the believed quantity, never the world's.
        Act::AskWh(w @ (Wh::HowMuch | Wh::HowMany)) if tr.organic && (player || w == Wh::HowMuch) && c.is_some_and(|c| c.pred == Concept::Have && c.agent == Arg::Addressee) => {
            let count = stock_answer(me, c?, ctx, g, now, reg, slow)?;
            resting_on(tr, crate::basis::Basis::World("stock"));
            if player && count.0.certainty == Certainty::DontKnow {
                have(me, asker, now, c?, ctx, g, reg, slow, tr)
            } else {
                Some(count)
            }
        }
        // "Lend me ten coins.": a refusal that says why (what is held is the ledger's, not invented).
        Act::Request if c.is_some_and(|c| c.pred == Concept::Lend && c.coins.is_some()) => {
            resting_on(tr, crate::basis::Basis::World("ledger"));
            Some((lend_refusal(me, c?, g, reg), None, 3 + slow))
        }
        Act::Request if c.is_some_and(|c| c.pred == Concept::Borrow || (c.pred == Concept::Lend && c.coins.is_none() && matches!(c.thing, Arg::Thing { .. }))) => {
            resting_on(tr, crate::basis::Basis::World("ledger"));
            borrow(me, asker, c?, ctx, g, reg, slow, today, player)
        }
        Act::Propose if c.is_some_and(|c| c.pred == Concept::Build) => {
            resting_on(tr, crate::basis::Basis::World("works"));
            road(me, c?, g, reg, slow, player)
        }
        Act::Promise if player && open_quote(g, me, asker).is_some() && c.is_some_and(|c| c.agent == Arg::Speaker && c.pred == Concept::Give && !c.neg && c.coins.is_some() && matches!(c.time, Time::None | Time::Now) && matches!(c.patient, Arg::None | Arg::Addressee)) => {
            resting_on(tr, crate::basis::Basis::World("prices"));
            counter(me, asker, c?.coins?, ctx, g, reg, slow, tr)
        }
        // With norms a promise of any verb the speaker does themselves is taken (it makes a duty, `norms.rs`); an offer to do
        // a posted request is `answers::takeup`'s, above.
        Act::Promise if c.is_some_and(|c| c.agent == Arg::Speaker && (matches!(c.pred, Concept::Bring | Concept::Give) || (tr.norms && player && !c.neg && c.link.is_none()))) => {
            let k = c?.clone();
            let due = day_of(&k.time, today);
            // Thanks for goods to be brought; any other promise is only taken in ("I see.").
            let said = if matches!(k.pred, Concept::Bring | Concept::Give) { sure(Act::Thank, None) } else { understood(reg) };
            Some((said, Some(Deed::Promise { what: k, due_day: due }), 3 + slow))
        }
        Act::AskWh(Wh::What) if c.is_some_and(|c| c.pred == Concept::Build && c.patient == Arg::Asked) => {
            resting_on(tr, crate::basis::Basis::World("works"));
            Some((status(me, c?, g, reg), None, 3 + slow))
        }
        // Organic: a yes-or-no question about what the listener was told is answered from their memory (docs/lingua.md
        // 13.7, section 4); nothing held that covers it is "I don't know", as before.
        Act::AskIf if tr.organic => {
            let known = crate::hear::met(&g.sim.world().people, &g.soc.minds, me);
            let h = crate::hear::Hearing { listener: me, speaker: asker, trust: rel.trust, now, known: &known, likely: None };
            if let Some((content, certainty)) = reading.and_then(|r| crate::hear::recall_plan(r, &h, &g.soc.minds)) {
                resting_on(tr, crate::basis::Basis::Inferred("held"));
                return Some((plan(Act::Assert, Some(content), certainty, reg), None, 3 + slow));
            }
            if tr.wide_memory {
                if let Some(p) = reading.and_then(|rd| answers::combine::reply(me, asker, rd, ctx, g, now, direct(reg))) {
                    resting_on(tr, crate::basis::Basis::Inferred("combined"));
                    return Some((p, None, 3 + slow));
                }
            }
            if let Some(p) = last_resort(me, asker, now, reg, g, tr, message.as_ref(), player && tr.intent) {
                resting_on(tr, crate::basis::Basis::Formula);
                return Some((p, None, 3 + slow));
            }
            Some((no_answer(dont_know(reg)), None, 3 + slow))
        }
        Act::AskWh(_) | Act::AskIf => {
            if tr.wide_memory {
                if let Some(p) = reading.and_then(|rd| answers::combine::reply(me, asker, rd, ctx, g, now, direct(reg))) {
                    resting_on(tr, crate::basis::Basis::Inferred("combined"));
                    return Some((p, None, 3 + slow));
                }
            }
            if let Some(p) = last_resort(me, asker, now, reg, g, tr, message.as_ref(), player && tr.intent) {
                resting_on(tr, crate::basis::Basis::Formula);
                return Some((p, None, 3 + slow));
            }
            // With `worldgraph`: who does a work, what it needs, where a thing comes from, from the frames of the graph
            // (`answers/frames_q.rs`), after the families and the query, before the ladder.
            if tr.worldgraph && tr.organic && asker.index() >= g.sim.bodies().len() {
                if let Some((p, basis)) = message.as_ref().and_then(|m| answers::frames_q::read_reply(m, me, g, direct(reg))) {
                    resting_on(tr, basis);
                    return Some((p, None, 3 + slow));
                }
            }
            Some((no_answer(dont_know(reg)), None, 3 + slow))
        }
        // Organic: a request to bring a thing is answered with an offer, a gift or the reason it cannot be met.
        Act::Request if tr.organic && c.is_some_and(|c| c.pred == Concept::Bring && c.patient == Arg::Speaker) => {
            resting_on(tr, crate::basis::Basis::World("stock"));
            bring(me, asker, c?, ctx, g, reg, slow, tr)
        }
        // Organic: a price said to one who is short of the thing is taken or called too much; what another says it holds
        // is taken in, and a buyer asks its price. An understood statement is never answered with "Pardon?".
        Act::Assert if tr.organic && c.is_some_and(|c| c.pred == Concept::Cost && c.coins.is_some()) => {
            resting_on(tr, crate::basis::Basis::World("prices"));
            weigh_price(me, c?, g, now, reg, slow)
        }
        Act::Assert if tr.organic && c.is_some_and(|c| c.pred == Concept::Have && c.agent == Arg::Speaker && !c.neg) => ask_price(me, c?, g, now, reg, slow),
        // "Can I have bread?": a request to have a thing is the buyer's question of the price (as "Give me bread.").
        Act::Request if tr.organic && c.is_some_and(|c| c.pred == Concept::Have && c.agent == Arg::Speaker && matches!(c.thing, Arg::Thing { .. })) => {
            price(me, asker, c?, ctx, g, reg, slow, tr)
        }
        // A request that parsed but nothing grounds is refused with the reason the hour or the body gives; with none, the
        // resident says they did not understand it (F5c step 3): nothing is refused for no reason.
        Act::Request if tr.organic && w >= 25 => {
            let ask = answers::requests::Ask { me, asker, now, reg: direct(reg), g, willing: w };
            match c.and_then(|c| answers::requests::generic_refusal(&ask, c)) {
                Some(p) => { resting_on(tr, crate::basis::Basis::World("hours")); Some((p, None, 3 + slow)) }
                // A request to part with goods is refused as before; any other that nothing grounds is not understood.
                None if c.is_some_and(|c| matches!(c.pred, Concept::Sell | Concept::Lend | Concept::Give)) => Some((plan(Act::Refuse, None, Certainty::Sure, reg), None, 3 + slow)),
                None => Some((plan(Act::Clarify, None, Certainty::Sure, reg), None, 3 + slow)),
            }
        }
        Act::Request if w >= 25 => Some((plan(Act::Refuse, None, Certainty::Sure, reg), None, 3 + slow)),
        Act::Assert if c.is_some_and(|c| c.pred == Concept::Name) => {
            // Packet O4b: told a name for the first time, the resident gives its own and the bond grows once (`Deed::Named`).
            let given = c.filter(|c| c.owner == Arg::Speaker).and_then(|c| match &c.thing { Arg::Name(n) => Some(n.trim()), _ => None });
            // Only to one hardly met: the same name said again renews the fact, and must not move the bond again.
            let fresh = rel.familiarity < 10 && given.is_some_and(|n| tr.facts.iter().any(|f| f.said.kind == crate::player_facts::Kind::Name && f.said.text == n));
            match g.sim.world().people.get(me.index()) {
                Some(who) if player && tr.intent && fresh => {
                    let said = Say::new(Act::Assert, Concept::Name).owner(Np::Speaker).thing(Np::Name(who.name.clone())).register(direct(reg));
                    Some((answers::Said::said(said), Some(Deed::Named), 2 + slow))
                }
                _ => Some((sure(Act::Greet, None), None, 2 + slow)),
            }
        }
        Act::Assert | Act::Exclaim | Act::Warn if tr.organic => None,
        // Packet O7: a promise of the speaker that nothing above takes ("I will go to the mill.") is heard as any told thing.
        Act::Promise if tr.organic && tr.intent && c.is_some_and(|c| c.agent == Arg::Speaker) => None,
        Act::Assert | Act::Exclaim | Act::Warn | Act::Offer | Act::Request | Act::Propose | Act::Promise | Act::Clarify | Act::Refuse => {
            if w < 25 {
                None
            } else {
                Some((sure(Act::Clarify, None), None, 2 + slow))
            }
        }
    }
}

/// The things of a kind `me` sees, in id order.
fn seen_of(me: PersonId, kind: Kind, g: &Ground) -> Vec<ThingId> {
    let (Some(l), Some(s)) = (g.living, g.stands.iter().find(|s| s.who == me)) else { return Vec::new() };
    let others: Vec<Stand> = g.stands.iter().filter(|o| o.who != me).copied().collect();
    handle::visible(&l.things, s, &others)
        .into_iter()
        .filter(|(id, _)| l.things.get(*id).is_some_and(|t| t.kind == kind))
        .map(|(id, _)| id)
        .collect()
}

fn whose(me: PersonId, c: &Content, ctx: &mut Context, g: &Ground, reg: Register, slow: u32) -> Option<(SpeechPlan, Option<Deed>, u32)> {
    let unsure = |reg| plan(Act::Assert, None, Certainty::DontKnow, reg);
    let Arg::Thing { concept, .. } = c.agent else { return Some((unsure(reg), None, 3 + slow)) };
    let found = kind_of(concept).and_then(|k| seen_of(me, k, g).first().copied());
    let (Some(id), Some(l)) = (found, g.living) else { return Some((unsure(reg), None, 3 + slow)) };
    ctx.mention(RefKind::Thing(id.0));
    let t = l.things.get(id)?;
    let mut say = Say::new(Act::Assert, Concept::Own).thing(the(concept, Some(id)));
    match t.owner {
        Owner::Person(p) if p == me => say = say.agent(Np::Speaker),
        Owner::Person(p) if household(g, me, p) => {
            let name = g.sim.world().people.get(p.index())?.name.clone();
            say = say.agent(Np::Name(name));
        }
        // Whose a thing is, is not shown to anyone outside the owner's household.
        _ => return Some((unsure(reg), None, 3 + slow)),
    }
    Some((answers::Said::said(say.register(direct(reg))), None, 3 + slow))
}

#[allow(clippy::too_many_arguments)]
fn have(me: PersonId, asker: PersonId, now: GameTime, c: &Content, ctx: &mut Context, g: &Ground, reg: Register, slow: u32, tr: &Trade) -> Option<(SpeechPlan, Option<Deed>, u32)> {
    let organic = tr.organic;
    let Arg::Thing { concept, .. } = c.thing else { return Some((plan(Act::Clarify, None, Certainty::Sure, reg), None, 2 + slow)) };
    let Some(kind) = kind_for(concept, me, g, organic) else { return Some((no_have(concept, reg), None, 3 + slow)) };
    if g.living.is_none() {
        return Some((plan(Act::Assert, None, Certainty::DontKnow, reg), None, 3 + slow));
    }
    let mine = own_things(g, me, kind);
    if let Some(p) = crate::deceit::lie(me, asker, now, g, &tr.og, kind, concept, &mine, reg) {
        return Some((p, None, 3 + slow));
    }
    let stock: u32 = mine.iter().map(|m| u32::from(m.1)).sum();
    let mut say = Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).thing(Np::Bare(concept));
    if let Some(&(id, _)) = mine.first() {
        ctx.mention(RefKind::Thing(id.0));
        say = say.thing(Np::Det(concept, Det::Bare, Some(id.0))).qty(stock);
    } else {
        say = say.no();
    }
    Some((say.register(direct(reg)).plan(), None, 3 + slow))
}

/// The thing a price is asked of: named, or the last thing spoken of.
fn priced(me: PersonId, c: &Content, ctx: &Context, g: &Ground, organic: bool, focus_on: bool) -> Option<(ThingId, Kind, Concept)> {
    let l = g.living?;
    let count = c.qty.unwrap_or(1).clamp(1, 99) as u16;
    let by_id = |id: u32| l.things.get(ThingId(id)).filter(|t| in_stock(g, me, t.id, count)).map(|t| (t.id, t.kind));
    let lot = |kind| sale_lots(g, me, kind).into_iter().find(|&(_, qty)| qty >= count).map(|(id, _)| (id, kind));
    let (id, kind) = match &c.thing {
        Arg::Thing { referent: Some(id), .. } => by_id(*id)?,
        Arg::Thing { concept, .. } => {
            let kind = kind_for(*concept, me, g, organic)?;
            lot(kind)?
        }
        _ if focus_on => match ctx.resolve_scored(know::context::RefFilter::ThingOrKind) {
            know::context::Resolve::One(RefKind::Thing(id)) => by_id(id)?,
            know::context::Resolve::One(RefKind::Kind(kc)) => {
                let kind = *crate::concepts::things_of_mcl(kc)
                    .iter()
                    .find(|&&k| !own_things(g, me, k).is_empty())?;
                lot(kind)?
            }
            know::context::Resolve::Ambiguous(_) => return None,
            _ => match ctx.resolve(Some(false)) {
                know::context::Resolve::One(RefKind::Thing(id)) => by_id(id)?,
                _ => return None,
            },
        },
        _ => match ctx.resolve(Some(false)) {
            know::context::Resolve::One(RefKind::Thing(id)) => by_id(id)?,
            _ => return None,
        },
    };
    Some((id, kind, concept_of(kind)?))
}

fn is_thing_in_focus(c: &Content, id: ThingId, concept: Concept, ctx: &Context) -> bool {
    use know::context::Givenness;
    if matches!(c.thing, Arg::Third(2) | Arg::None | Arg::Thing { referent: Some(_), .. }) {
        return true;
    }
    if ctx.turn < 2 {
        return false;
    }
    let mcl_c = concept.mcl();
    if ctx.givenness(RefKind::Thing(id.0)) == Givenness::InFocus
        || ctx.givenness(RefKind::Kind(mcl_c)) == Givenness::InFocus
    {
        return true;
    }
    let has_self = ctx
        .referents()
        .iter()
        .any(|r| r.kind == RefKind::Thing(id.0) && ctx.turn.saturating_sub(r.turn) <= 1);
    let has_other_recent = ctx.referents().iter().any(|r| {
        ctx.turn.saturating_sub(r.turn) <= 2
            && match r.kind {
                RefKind::Thing(other) => other != id.0,
                RefKind::Kind(kc) => {
                    kc != mcl_c
                        && matches!(
                            lingua::mcl::legend::get(kc).map(|e| e.class),
                            Some(
                                lingua::mcl::legend::Class::Thing
                                    | lingua::mcl::legend::Class::Material
                                    | lingua::mcl::legend::Class::Animal
                            )
                        )
                }
                RefKind::Person(_) | RefKind::Place(_) => false,
            }
    });
    has_self && !has_other_recent
}

#[allow(clippy::too_many_arguments)]
fn price(me: PersonId, asker: PersonId, c: &Content, ctx: &mut Context, g: &Ground, reg: Register, slow: u32, tr: &Trade) -> Option<(SpeechPlan, Option<Deed>, u32)> {
    let dk = |reg| Some((plan(Act::Assert, None, Certainty::DontKnow, reg), None, 3 + slow));
    let Some((id, kind, concept)) = priced(me, c, ctx, g, tr.organic, tr.focus_on) else {
        // A thing the language names and a seller who holds none: "I don't have bread.", as `have` says it.
        if let Arg::Thing { concept, referent: None, .. } = c.thing {
            if let Some(kind) = kind_for(concept, me, g, tr.organic) {
                if g.living.is_some() && own_things(g, me, kind).is_empty() {
                    return Some((no_have(concept, reg), None, 3 + slow));
                }
            }
        }
        // A thing the town keeps no stock of ("water"): the seller says they have none, not that they do not know.
        if let Arg::Thing { concept, referent: None, .. } = c.thing {
            if tr.organic && g.living.is_some() && kind_for(concept, me, g, tr.organic).is_none() && concept != Concept::Thing && !(c.pred == Concept::Buy && c.agent == Arg::Addressee) {
                return Some((no_have(concept, reg), None, 3 + slow));
            }
        }
        return dk(reg);
    };
    // Packet OG: a request that rests on what the asker could not know is challenged; an asker may be lied to.
    if tr.og.on() && g.quote.is_none_or(|q| !(q.me == me && q.asker == asker)) {
        let now = g.sim.now();
        let named = !matches!(c.thing, Arg::Thing { referent: None, .. });
        if let Some(p) = crate::presume::challenge(me, asker, now, g, &tr.og, id, kind, concept, named, reg) {
            return Some((p, None, 3 + slow));
        }
        if let Some(p) = crate::deceit::lie(me, asker, now, g, &tr.og, kind, concept, &own_things(g, me, kind), reg) {
            return Some((p, None, 4 + slow));
        }
    }
    let stock: u32 = sale_stock(g, me, kind);
    let count = c.qty.unwrap_or(1).clamp(1, 99) as u16;
    let in_focus = tr.focus_on && count == 1 && is_thing_in_focus(c, id, concept, ctx);
    ctx.mention(RefKind::Thing(id.0));
    let quote = ask_for(kind, count, stock, me, asker, g, tr);
    let Some(coins) = quote else {
        let said = Say::new(Act::Assert, Concept::Sell).agent(Np::Speaker).thing(the(concept, Some(id))).no().register(direct(reg)).plan();
        return Some((said, None, 4 + slow));
    };
    Some((cost_plan_with(concept, id, count, coins, reg, in_focus), None, 4 + slow))
}

/// The total a seller asks for `count` of a kind: the trade rule for what has an item, a flat
/// unit price for grain in organic mode, and nothing for what is not for sale.
fn ask_for(kind: Kind, count: u16, stock: u32, me: PersonId, asker: PersonId, g: &Ground, tr: &Trade) -> Option<u32> {
    let have = u16::try_from(stock).unwrap_or(u16::MAX);
    match item_of(kind) {
        Some(item) => ask(item, count, have, g.soc.minds.relation(me, asker), g.sim.tension(me)),
        None if tr.organic && kind == Kind::Grain && count > 0 && have >= count => Some(GRAIN_UNIT * u32::from(count)),
        None if tr.organic && kind == Kind::Flour && count > 0 && have >= count => {
            let unit = if g.soc.minds.relation(me, asker).liking >= 10 { FLOUR_NEIGHBOUR } else { FLOUR_OTHER };
            Some(unit * u32::from(count))
        }
        None => None,
    }
}

/// Whether `me` would name a price to `asker` for one of a kind: they hold some and it is a thing they sell.
pub(crate) fn would_sell(kind: Kind, me: PersonId, asker: PersonId, g: &Ground, tr: &Trade) -> bool {
    would_sell_at(kind, me, asker, None, g, tr)
}

/// A localized stock question counts only authorized lots in that workplace.
pub(crate) fn would_sell_at(kind: Kind, me: PersonId, asker: PersonId, at: Option<PlaceId>, g: &Ground, tr: &Trade) -> bool {
    let stock = match at {
        None => sale_stock(g, me, kind),
        Some(place) => {
            let Some(l) = g.living else { return false };
            if workplace(g.sim.world(), &g.stands, me) != Some(place) { return false; }
            sale_lots(g, me, kind).into_iter()
                .filter(|(id, _)| l.things.get(*id).is_some_and(|t| place_stock(l, g.sim.world(), place, t)))
                .map(|(_, qty)| u32::from(qty)).sum()
        }
    };
    stock > 0 && ask_for(kind, 1, stock, me, asker, g, tr).is_some()
}

/// The price now open between the two, when it is the seller's own.
fn open_quote(g: &Ground, me: PersonId, asker: PersonId) -> Option<Quote> {
    g.quote.filter(|q| q.me == me && q.asker == asker && in_stock(g, me, q.thing, q.qty))
}

fn cost_plan(concept: Concept, thing: ThingId, qty: u16, coins: u32, reg: Register) -> SpeechPlan {
    cost_plan_with(concept, thing, qty, coins, reg, false)
}

fn cost_plan_with(concept: Concept, thing: ThingId, qty: u16, coins: u32, reg: Register, as_it: bool) -> SpeechPlan {
    let item_np = if as_it && qty == 1 {
        Np::It(concept, thing.0)
    } else {
        the(concept, Some(thing))
    };
    Say::new(Act::Assert, Concept::Cost).thing(item_np).coins(coins).qty_if((qty > 1).then_some(u32::from(qty))).register(direct(reg)).plan()
}

/// What the seller asks now for the open offer, with the thing's kind and word.
fn standing(me: PersonId, asker: PersonId, q: &Quote, g: &Ground, tr: &Trade) -> Option<(Kind, Concept, Option<u32>)> {
    let t = g.living?.things.get(q.thing)?;
    let stock: u32 = sale_stock(g, me, t.kind);
    Some((t.kind, concept_of(t.kind)?, ask_for(t.kind, q.qty, stock, me, asker, g, tr)))
}

/// "Too much": the rule is one fifth of the standing price off (at least a coin), never below
/// two thirds of what the seller asks for it now. At the floor the seller holds and says so.
fn come_down(me: PersonId, asker: PersonId, ctx: &mut Context, g: &Ground, reg: Register, slow: u32, tr: &Trade) -> Option<(SpeechPlan, Option<Deed>, u32)> {
    let q = open_quote(g, me, asker)?;
    let (_, concept, ask_now) = standing(me, asker, &q, g, tr)?;
    ctx.mention(RefKind::Thing(q.thing.0));
    let Some(ask_now) = ask_now else { return Some((plan(Act::Refuse, None, Certainty::Sure, reg), None, 3 + slow)) };
    let coins = lowered(q.coins, ask_now);
    Some((cost_plan(concept, q.thing, q.qty, coins, reg), None, 4 + slow))
}

/// The same calculation for a proposed purchase and a non-binding price check.
fn counter_price(offered: u32, standing: u32, ask_now: u32) -> (u32, bool) {
    let floor = floor_of(ask_now);
    if offered >= floor { (offered.min(standing).max(floor), true) }
    else {
        let half = (u64::from(offered) + u64::from(standing)).div_ceil(2) as u32;
        (half.max(floor).min(standing), false)
    }
}

/// "How about four": at or above the floor the seller says yes at that price (the sale is the
/// deed of this reply, stock and coins checked together); below it they meet halfway, never
/// under the floor, or hold at their own price.
#[allow(clippy::too_many_arguments)]
fn counter(me: PersonId, asker: PersonId, offered: u32, ctx: &mut Context, g: &Ground, reg: Register, slow: u32, tr: &Trade) -> Option<(SpeechPlan, Option<Deed>, u32)> {
    let q = open_quote(g, me, asker)?;
    let l = g.living?;
    let (_, concept, ask_now) = standing(me, asker, &q, g, tr)?;
    ctx.mention(RefKind::Thing(q.thing.0));
    let Some(ask_now) = ask_now else { return Some((plan(Act::Refuse, None, Certainty::Sure, reg), None, 3 + slow)) };
    let (price, acceptable) = counter_price(offered, q.coins, ask_now);
    if acceptable {
        let funds = l.ledger.coins(crate::ledger::Account::Person(asker)) >= price;
        return if funds {
            let said = if tr.organic {
                Say::new(Act::Accept, Concept::Sell).agent(Np::Speaker).thing(the(concept, Some(q.thing))).register(reg).plan()
            } else {
                plan(Act::Accept, None, Certainty::Sure, reg)
            };
            Some((said, Some(Deed::Sell { thing: q.thing, qty: q.qty, coins: price }), 2 + slow))
        } else {
            Some((plan(Act::Refuse, None, Certainty::Sure, reg), None, 3 + slow))
        };
    }
    Some((cost_plan(concept, q.thing, q.qty, price, reg), None, 4 + slow))
}

/// What `me` sells, at the place asked about when one was named: the goods at hand, or where they lie, or
/// that there are none.
fn wares(me: PersonId, asker: PersonId, place: Option<PlaceId>, g: &Ground, reg: Register, tr: &Trade) -> SpeechPlan {
    use answers::exchange::Wares;
    use lingua::english::lead::Response as R;
    let sells = |thing| Say::new(Act::Assert, Concept::Sell).agent(Np::Speaker).thing(thing).register(direct(reg));
    let none = || R::NoWares { explain: false }.plan(direct(reg));
    let site = |id: PlaceId, mine: bool| g.sim.world().places.get(id.index())
        .map(|p| R::GoodsAt { site: p.name.clone(), id: id.0, mine }.plan(direct(reg)));
    match answers::exchange::wares(me, asker, place, g, tr) {
        Wares::Goods(goods) => match goods.split_first() {
            Some((&first, [])) => sells(Np::Bare(first)).plan(),
            Some((&first, others)) => sells(Np::Bare(first))
                .link(lingua::mcl::Op::And, others.iter().map(|&c| sells(Np::Bare(c))).collect(), None)
                .plan(),
            None => none(),
        },
        Wares::Elsewhere(id) => site(id, true).unwrap_or_else(none),
        Wares::NotASeller => place.and_then(|id| site(id, false)).unwrap_or_else(none),
        Wares::Empty => none(),
    }
}

/// "How much wheat do you have?": what the resident believes it holds, said even when the belief
/// is old; nothing believed, "I don't know". The line goes through admission first.
fn stock_answer(me: PersonId, c: &Content, ctx: &mut Context, g: &Ground, now: GameTime, reg: Register, slow: u32) -> Option<(SpeechPlan, Option<Deed>, u32)> {
    use crate::admit::{admit, stock_key, Admission, Claim, Intent, SpeakerView};
    let dk = || Some((plan(Act::Assert, None, Certainty::DontKnow, reg), None, 3 + slow));
    let Arg::Thing { concept, .. } = c.thing else { return dk() };
    let Some(kind) = kind_for(concept, me, g, true) else { return Some((no_have(concept, reg), None, 3 + slow)) };
    let key = stock_key(kind, me.0);
    let Some(n) = g.soc.minds.state(me, key, now).and_then(|v| v.value) else { return dk() };
    let held = |certainty| {
        let s = Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).thing(Np::Bare(concept)).certainty(certainty).register(direct(reg));
        if n > 0 { s.qty(n as u32) } else { s.no() }.plan()
    };
    let mut said = held(Certainty::Sure);
    let view = SpeakerView { minds: &g.soc.minds, who: me, now };
    match admit(&said, Some(Claim { key, value: Some(n) }), &view, &Intent::Sincere) {
        Admission::Refused(_) => dk(),
        adm => {
            // A figure told by a source not to be trusted is held as heard, not asserted.
            said = held(crate::admit::held_certainty(&said, &adm, &g.soc.minds, me));
            ctx.mention(RefKind::Person(me));
            Some((said, None, 3 + slow))
        }
    }
}

/// "I'll take two loaves" with no price open: a keeper who has none says so, one who does not
/// sell it says that, and one who sells it names the price first.
#[allow(clippy::too_many_arguments)]
fn unquoted(me: PersonId, asker: PersonId, c: &Content, ctx: &mut Context, g: &Ground, reg: Register, slow: u32, tr: &Trade) -> Option<(SpeechPlan, Option<Deed>, u32)> {
    let Arg::Thing { concept, .. } = c.thing else {
        return Some((Say::new(Act::Clarify, Concept::Be).thing(Np::Asked).register(reg).plan(), None, 2 + slow));
    };
    let Some(kind) = kind_for(concept, me, g, true) else {
        return Some((no_have(concept, reg), None, 3 + slow));
    };
    if own_things(g, me, kind).is_empty() {
        return Some((no_have(concept, reg), None, 3 + slow));
    }
    price(me, asker, c, ctx, g, reg, slow, tr)
}

/// "I'll take it" or "yes" after a price: the sale, if the price still stands. `wanted` is the
/// count the buyer names ("two loaves"); the unit price of the quote is kept.
#[allow(clippy::too_many_arguments)]
fn buy(me: PersonId, asker: PersonId, wanted: Option<u32>, ctx: &mut Context, g: &Ground, reg: Register, slow: u32, tr: &Trade) -> Option<(SpeechPlan, Option<Deed>, u32)> {
    let Some(q) = open_quote(g, me, asker) else {
        // "Yes" to nothing asked of them: nothing to say.
        return None;
    };
    let l = g.living?;
    let t = l.things.get(q.thing)?;
    let stock: u32 = sale_stock(g, me, t.kind);
    let now_price = ask_for(t.kind, q.qty, stock, me, asker, g, tr);
    ctx.mention(RefKind::Thing(q.thing.0));
    let concept = concept_of(t.kind)?;
    let sell = |act| Say::new(act, Concept::Sell).agent(Np::Speaker).thing(the(concept, Some(q.thing))).register(reg);
    // The count the buyer names, at the unit price of the quote; coins move once, for the lot.
    if tr.organic && wanted.is_some_and(|w| w == 0 || w > 99) {
        return Some((plan(Act::Clarify, None, Certainty::Sure, reg), None, 2 + slow));
    }
    let n = if tr.organic { wanted.map_or(q.qty, |w| w as u16) } else { q.qty };
    if tr.organic && t.qty < n {
        return Some((Say::new(Act::Refuse, Concept::Have).agent(Np::Speaker).qty(u32::from(t.qty)).register(reg).plan(), None, 3 + slow));
    }
    if n != q.qty && !q.coins.is_multiple_of(u32::from(q.qty.max(1))) {
        let coins = ask_for(t.kind, n, stock, me, asker, g, tr)?;
        return Some((cost_plan(concept, q.thing, n, coins, reg), None, 3 + slow));
    }
    let total = if n == q.qty { q.coins } else { q.coins / u32::from(q.qty.max(1)) * u32::from(n) };
    match now_price {
        None => {
            Some((sell(Act::Refuse).no().plan(), None, 3 + slow))
        }
        // A price the seller came down to stands (organic mode), if it is within the floor and the ask.
        Some(p) if if tr.organic { q.coins > p || q.coins < floor_of(p) } else { p != q.coins } => {
            Some((cost_plan(concept, q.thing, q.qty, p, reg), None, 3 + slow))
        }
        Some(_) if l.ledger.coins(crate::ledger::Account::Person(asker)) < total => {
            Some((plan(Act::Refuse, None, Certainty::Sure, reg), None, 3 + slow))
        }
        // The seller closes the deal ("Here you are."), never repeating the buyer's acceptance.
        Some(_) if tr.organic => {
            Some((sell(Act::Accept).plan(), Some(Deed::Sell { thing: q.thing, qty: n, coins: total }), 2 + slow))
        }
        Some(_) => Some((plan(Act::Accept, None, Certainty::Sure, reg), Some(Deed::Sell { thing: q.thing, qty: q.qty, coins: q.coins }), 2 + slow)),
    }
}

#[allow(clippy::too_many_arguments)]
#[allow(clippy::too_many_arguments)]
fn borrow(me: PersonId, asker: PersonId, c: &Content, ctx: &mut Context, g: &Ground, reg: Register, slow: u32, today: u32, player: bool) -> Option<(SpeechPlan, Option<Deed>, u32)> {
    let late = 6 + slow;
    let Arg::Thing { concept, .. } = c.thing else { return Some((plan(Act::Clarify, None, Certainty::Sure, reg), None, 2 + slow)) };
    let Some(kind) = kind_of(concept) else { return Some((no_have(concept, reg), None, 3 + slow)) };
    let mine = sale_lots(g, me, kind);
    let lend = Say::new(Act::Refuse, Concept::Lend).agent(Np::Speaker).patient(Np::Addressee).thing(Np::Det(concept, Det::The, mine.first().map(|m| m.0 .0))).register(reg);
    let held = g.living.and_then(|l| mine.iter().find(|m| l.things.get(m.0).is_some_and(|t| t.at == world::things::At::Held(me))).copied());
    let Some((id, _)) = held else {
        if player && !mine.is_empty() {
            return Some((lend.plan(), None, late));
        }
        return Some((no_have(concept, reg), None, 3 + slow));
    };
    ctx.mention(RefKind::Thing(id.0));
    if tool_constraint(me, asker, concept, kind, g).is_some() {
        return Some((lend.plan(), None, late));
    }
    let (Some(me_at), Some(asker_at)) = (g.stands.iter().find(|s| s.who == me), g.stands.iter().find(|s| s.who == asker)) else { return None };
    if me_at.place != asker_at.place || tiles(me_at, asker_at) > 1 {
        return Some((Say::new(Act::Request, Concept::Come).agent(Np::Addressee).register(reg).plan(), None, late));
    }
    let until_day = day_of(&c.time, today);
    Some((plan(Act::Accept, None, Certainty::Sure, reg), Some(Deed::Lend { thing: id, until_day }), late))
}

/// What `me` has seen of `asker`'s word kept or broken, as points on the willingness to lend: from -20
/// (always broken) to +20 (always kept), nothing without evidence.
pub(crate) fn promise_trust(soc: &overmind::Society, me: PersonId, asker: PersonId) -> i32 {
    let (mean, _) = soc.minds.trust(me, asker, know::other::TrustDomain::Promise).estimate();
    (i64::from(mean.0 - 32768) * 40 / 65536) as i32
}

/// A loan of coins is always refused for now; mention the purse only when it cannot cover the request.
fn lend_refusal(me: PersonId, c: &Content, g: &Ground, reg: Register) -> SpeechPlan {
    let held = g.living.map_or(0, |l| l.ledger.coins(crate::ledger::Account::Person(me)));
    coin_lend_refusal(c.coins.unwrap_or(0), held, reg)
}

/// A coin purse explains a refusal only when it cannot cover the requested loan.
fn coin_lend_refusal(requested: u32, held: u32, reg: Register) -> SpeechPlan {
    let refusal = Say::new(Act::Refuse, Concept::Lend)
        .agent(Np::Speaker)
        .patient(Np::Addressee)
        .coins(requested);
    let refusal = if held < requested {
        refusal.because(Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).coins(held))
    } else {
        refusal
    };
    refusal.register(reg).plan()
}

/// A decision can have a cause even when the first reply did not state it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LoanGround { Stated, CoinPolicy, Stored, Needed(Concept), Trust }

fn tool_constraint(me: PersonId, asker: PersonId, item: Concept, kind: Kind, g: &Ground) -> Option<LoanGround> {
    if needs_tool(me, kind, g) { return Some(LoanGround::Needed(item)); }
    let r = g.soc.minds.relation(me, asker);
    let trust = i32::from(r.trust) + i32::from(r.liking) / 2 + i32::from(r.familiarity) / 2
        + g.projects.norms().loan_trust(me, asker, r.familiarity < 15) + promise_trust(g.soc, me, asker);
    (trust < 20).then_some(LoanGround::Trust)
}

fn refused_loan(plan: &SpeechPlan) -> Option<&Content> {
    plan.utt.content.as_ref().filter(|c| plan.utt.act == Act::Refuse && c.pred == Concept::Lend)
}

fn stated_cause(previous: Option<&SpeechPlan>) -> Option<&Content> {
    refused_loan(previous?)?.reason.as_deref()
}

/// Snapshot the same constraint used by borrow, before the next turn can alter it.
fn loan_ground(plan: &SpeechPlan, me: PersonId, asker: PersonId, g: &Ground) -> Option<LoanGround> {
    let c = refused_loan(plan)?;
    if c.reason.is_some() { return Some(LoanGround::Stated); }
    if c.coins.is_some() { return Some(LoanGround::CoinPolicy); }
    let Arg::Thing { concept, .. } = c.thing else { return None };
    let kind = kind_of(concept)?;
    let mine = own_things(g, me, kind);
    let living = g.living?;
    if mine.is_empty() { return None; }
    if !mine.iter().any(|m| living.things.get(m.0).is_some_and(|t| t.at == world::things::At::Held(me))) {
        return Some(LoanGround::Stored);
    }
    tool_constraint(me, asker, concept, kind, g)
}

/// "I don't have one": a plain no for a thing of a kind nobody here keeps.
fn no_have(concept: Concept, reg: Register) -> SpeechPlan {
    Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).thing(Np::Bare(concept)).no().register(direct(reg)).plan()
}

/// How the road goes, said from the town's project state by one who knows of it, in lines the composer words
/// from their own message (6L8; the old realizer's status idiom is gone): "I don't know of a road.", "The road
/// has not been started.", "The road has 12 of its 40 tiles.", "The road is ready.", "The road is not ready,
/// because they don't have a hammer."
fn status(me: PersonId, c: &Content, g: &Ground, reg: Register) -> SpeechPlan {
    let kind = match &c.thing {
        Arg::Thing { concept, .. } => *concept,
        _ => Concept::Road,
    };
    let seen = g.projects.list().iter().rev().find(|p| {
        let involved = p.proposer == me || p.pledges.iter().any(|pl| pl.who == me);
        involved || matches!(p.state, project::State::Working | project::State::Done | project::State::Stalled(_))
    });
    let Some(p) = seen else {
        return Say::new(Act::Assert, Concept::Know).agent(Np::Speaker).thing(Np::A(kind)).no().register(direct(reg)).plan();
    };
    let (done, all) = (p.done as u32, p.plan.len() as u32);
    let ready = || Say::new(Act::Assert, Concept::Be).agent(Np::The(kind)).quality(lingua::english::Quality::Ready);
    let say = if let project::State::Stalled(why) = p.state {
        let mut r = Say::new(Act::Assert, Concept::Have).agent(Np::They).no();
        if let project::Stall::NoTool(t) = why {
            if let Some(cn) = concept_of(t) {
                r = r.thing(Np::A(cn));
            }
        }
        ready().no().because(r)
    } else if all > 0 && done >= all {
        ready()
    } else if done == 0 {
        Say::new(Act::Assert, Concept::Start)
            .agent(Np::Unknown)
            .thing(Np::The(kind))
            .verb_group(Some(lingua::mcl::Tense::Now), Some(lingua::mcl::Aspect::Done), lingua::mcl::Modality::None)
            .no()
    } else {
        Say::new(Act::Assert, Concept::Have).agent(Np::The(kind)).thing(Np::Name(format!("{done} of its {all} tiles")))
    };
    say.register(direct(reg)).plan()
}

fn road(me: PersonId, c: &Content, g: &Ground, reg: Register, slow: u32, player: bool) -> Option<(SpeechPlan, Option<Deed>, u32)> {
    let late = 6 + slow;
    let Some(l) = g.living else { return Some((plan(Act::Assert, None, Certainty::DontKnow, reg), None, late)) };
    let world = g.sim.world();
    let p = world.people.get(me.index())?;
    let entry = |id: kernel::PlaceId| world.places.get(id.index()).map(|x| x.entry);
    let trips: Vec<(world::Pos, world::Pos)> =
        if p.home != p.work { entry(p.home).zip(entry(p.work)).into_iter().collect() } else { Vec::new() };
    let needs = project::Projects::needs(&l.terrain, &trips);
    let mut road = Say::new(Act::Assert, Concept::Need).agent(Np::Speaker).register(direct(reg));
    if let Some(n) = np_of(&c.thing) {
        road = road.thing(n);
    }
    // An opinion carries its reason: whether they walk the route themselves.
    let walks = |neg: bool| {
        let mut r = Say::new(Act::Assert, Concept::Go).agent(Np::Speaker).negated(neg);
        let destination = np_of(&c.place).or_else(|| {
            player.then(|| world.places.get(p.work.index()).map(|place| Np::Name(place.name.clone()))).flatten()
        });
        if let Some(n) = destination {
            r = r.place(n);
        }
        r
    };
    let Some(need) = needs.first() else {
        return Some((road.no().because(walks(true)).plan(), None, late));
    };
    let same = |a: world::Pos, b: world::Pos| (a, b) == (need.from, need.to) || (a, b) == (need.to, need.from);
    let open = g.projects.list().iter().find(|pr| {
        let project::Kind::Road { from, to } = pr.kind;
        same(from, to) && !matches!(pr.state, project::State::Done | project::State::Abandoned(_))
    });
    match open {
        Some(_) if !g.projects.norms().cooperates(me) => Some((plan(Act::Refuse, None, Certainty::Sure, reg), None, late)),
        Some(pr) => Some((plan(Act::Accept, None, Certainty::Sure, reg), Some(Deed::Support(pr.id)), late)),
        None => {
            // Agreeing is not pledging: they say they need it, and why.
            Some((road.because(walks(false)).plan(), None, late))
        }
    }
}

/// True when the body of a person is asleep.
pub fn asleep(g: &Ground, who: PersonId) -> bool {
    g.sim.bodies().get(who.index()).is_some_and(|b| b.activity == Activity::Sleep)
}

/// "Can you bring me some wheat?" (organic mode): the one asked answers by what they hold.
/// Nothing held: they say so (the reason). Held, and the asker is liked and known well
/// (`GIFT_LIKING`, `GIFT_FAMILIAR`): they give it. Otherwise they offer a lot at the trade rule's
/// price (`ask_for`), and the sale happens only when the asker accepts it.
#[allow(clippy::too_many_arguments)]
fn bring(me: PersonId, asker: PersonId, c: &Content, ctx: &mut Context, g: &Ground, reg: Register, slow: u32, tr: &Trade) -> Option<(SpeechPlan, Option<Deed>, u32)> {
    let Arg::Thing { concept, .. } = c.thing else { return Some((plan(Act::Clarify, None, Certainty::Sure, reg), None, 2 + slow)) };
    let Some(kind) = kind_for(concept, me, g, tr.organic) else { return Some((no_have(concept, reg), None, 3 + slow)) };
    let l = g.living?;
    let mine = own_things(g, me, kind);
    let Some(&(id, lot)) = mine.iter().max_by_key(|m| (m.1, std::cmp::Reverse(m.0 .0))) else {
        return Some((no_have(concept, reg), None, 3 + slow));
    };
    // Packet OG: a dishonest resident may put off or deny one it dislikes who asks for a scarce thing.
    if let Some(p) = crate::deceit::lie(me, asker, g.sim.now(), g, &tr.og, kind, concept, &mine, reg) {
        return Some((p, None, 3 + slow));
    }
    let stock: u32 = mine.iter().map(|m| u32::from(m.1)).sum();
    let count = c.qty.unwrap_or(LOT).clamp(1, u32::from(lot)) as u16;
    ctx.mention(RefKind::Thing(id.0));
    let rel = g.soc.minds.relation(me, asker);
    if rel.liking >= GIFT_LIKING && rel.familiarity >= GIFT_FAMILIAR && l.things.get(id).is_some_and(|t| t.qty >= count && t.owner == Owner::Person(me)) {
        return Some((plan(Act::Accept, None, Certainty::Sure, reg), Some(Deed::Gift { thing: id, qty: count }), 3 + slow));
    }
    match ask_for(kind, count, stock, me, asker, g, tr) {
        Some(coins) => Some((cost_plan(concept, id, count, coins, reg), None, 4 + slow)),
        None => Some((no_have(concept, reg), None, 3 + slow)),
    }
}

/// A price said to the one who is short of the thing (organic mode): taken when it is within
/// `CEILING` a unit and the coins are there, called too much when it is not, refused when the
/// coins are not. A price for a thing one has no use for is not answered.
#[allow(clippy::too_many_arguments)]
fn weigh_price(me: PersonId, c: &Content, g: &Ground, now: GameTime, reg: Register, slow: u32) -> Option<(SpeechPlan, Option<Deed>, u32)> {
    let Arg::Thing { concept, .. } = c.thing else { return None };
    let kind = match crate::motive::needed_kind(me, concept, g, now) {
        Some((kind, _)) => kind,
        None => crate::motive::hungry_for(me, concept, g)?,
    };
    let (coins, qty) = (c.coins?, c.qty.unwrap_or(1));
    let funds = g.living?.ledger.coins(crate::ledger::Account::Person(me));
    if coins > CEILING * qty {
        let said = Say::new(Act::Refuse, Concept::Buy).agent(Np::Speaker).thing(Np::The(concept_of(kind)?)).register(reg).plan();
        return Some((said, None, 3 + slow));
    }
    if funds < coins {
        return Some((plan(Act::Refuse, None, Certainty::Sure, reg), None, 3 + slow));
    }
    Some((plan(Act::Accept, None, Certainty::Sure, reg), None, 2 + slow))
}

/// Told what another holds (organic mode): one who is short of it asks the price of the amount
/// they lack; anyone else takes it in and says nothing.
fn ask_price(me: PersonId, c: &Content, g: &Ground, now: GameTime, reg: Register, slow: u32) -> Option<(SpeechPlan, Option<Deed>, u32)> {
    let Arg::Thing { concept, .. } = c.thing else { return None };
    let (_, lacking) = crate::motive::needed_kind(me, concept, g, now)?;
    let n = lacking.min(c.qty.unwrap_or(lacking)).max(1);
    Some((Say::new(Act::AskWh(Wh::HowMuch), Concept::Cost).thing(Np::Bare(concept)).qty_if((n > 1).then_some(n)).register(reg).plan(), None, 3 + slow))
}


/// "You are welcome": the answer to thanks, warmer or shorter by the register.
fn welcome(reg: Register) -> SpeechPlan {
    Say::new(Act::Exclaim, Concept::HelpV).agent(Np::Speaker).patient(Np::Addressee).register(reg).plan()
}

/// "No harm done": the answer to an apology.
fn forgive(reg: Register) -> SpeechPlan {
    Say::new(Act::Exclaim, Concept::Be).agent(Np::Dummy).quality(lingua::english::Quality::Fine).register(reg).plan()
}

/// How `me` is, said from what is true of them now: an empty stomach first, then the late hour,
/// then a troubled mind; else well.
/// The fact of `kind` the asker told and that is held (30 per cent or more), the newest.
fn held(facts: &[crate::player_facts::Fact], kind: crate::player_facts::Kind) -> Option<&crate::player_facts::Fact> {
    facts.iter().filter(|f| f.said.kind == kind && f.percent >= 30).max_by_key(|f| f.acquired)
}

/// "Your name is Ada.", from the name the asker told; "I don't know." when none was told.
fn told_name(facts: &[crate::player_facts::Fact], reg: Register, dk: impl Fn(Register) -> SpeechPlan) -> SpeechPlan {
    match held(facts, crate::player_facts::Kind::Name) {
        Some(f) => answers::Said::said(Say::new(Act::Assert, Concept::Name).owner(Np::Addressee).thing(Np::Name(f.said.text.clone())).register(direct(reg))),
        None => dk(reg),
    }
}

/// "You are a cook.", from the trade the asker told; "I don't know." when none was told.
fn told_trade(facts: &[crate::player_facts::Fact], reg: Register, dk: impl Fn(Register) -> SpeechPlan) -> SpeechPlan {
    match held(facts, crate::player_facts::Kind::Trade).and_then(|f| f.said.concept) {
        Some(trade) => answers::Said::said(Say::new(Act::Assert, Concept::Be).agent(Np::Addressee).thing(Np::A(trade)).register(direct(reg))),
        None => dk(reg),
    }
}

fn how_i_am(me: PersonId, g: &Ground, now: GameTime, reg: Register) -> SpeechPlan {
    let hour = (now.0 % GameTime::DAY) / GameTime::HOUR;
    let reg = direct(reg);
    let want = |c: Concept| Say::new(Act::Assert, Concept::Want).agent(Np::Speaker).thing(Np::Bare(c)).register(reg).plan();
    if g.living.is_some_and(|l| l.hunger(me) > 70) {
        want(Concept::Eat)
    } else if !(5..22).contains(&hour) {
        want(Concept::Sleep)
    } else if g.sim.tension(me).anxiety.0 >= 32_768 {
        Say::new(Act::Assert, Concept::Need).agent(Np::Speaker).thing(Np::Bare(Concept::Help)).register(reg).plan()
    } else {
        let quality = if reg == Register::Curt { lingua::english::Quality::Fine } else { lingua::english::Quality::Well };
        Say::new(Act::Assert, Concept::Be).agent(Np::Speaker).quality(quality).register(reg).plan()
    }
}

/// The concept of a person's trade, when the language has a word for it.
fn trade_concept(trade: &str) -> Option<Concept> {
    Some(match trade {
        "smith" => Concept::Smith,
        "farmer" => Concept::Farmer,
        "carpenter" => Concept::Builder,
        "cook" => Concept::Cook,
        "warden" => Concept::Guard,
        "keeper" => Concept::Trader,
        _ => return None,
    })
}

/// A person as the player may be told of them: by name when the player knows it, else by trade.
fn person_arg(g: &Ground, tr: &Trade, who: PersonId) -> Option<Np> {
    let p = g.sim.world().people.get(who.index())?;
    if tr.known.is_none_or(|k| k.binary_search(&who.0).is_ok()) {
        return Some(Np::Name(p.name.clone()));
    }
    Some(Np::The(trade_concept(&p.trade)?))
}

/// Who, as the world stands, needs a hand: the one who stays at a place while the other worker keeps
/// away from it, as the board's work section says, else the one who proposed a road still open.
fn needs_a_hand(me: PersonId, asker: PersonId, g: &Ground, tr: &Trade) -> Option<Np> {
    let world = g.sim.world();
    let short = world.people.iter().find_map(|p| {
        let stays = world.people.iter().find(|o| o.work == p.work && o.id != p.id && o.id != me && !g.sim.avoids(o.id, p.work))?;
        (p.id != asker && g.sim.avoids(p.id, p.work)).then_some(stays.id)
    });
    let who = short.or_else(|| {
        g.projects
            .list()
            .iter()
            .find(|pr| !matches!(pr.state, project::State::Done | project::State::Abandoned(_)) && pr.proposer != me && pr.proposer != asker)
            .map(|pr| pr.proposer)
    })?;
    person_arg(g, tr, who)
}

/// The work the board holds for the asker: what this resident backs as a request (answers/news.rs), else a request
/// another resident they know backs: "Alta needs help."
fn posted_hands(me: PersonId, asker: PersonId, g: &Ground, tr: &Trade, reg: Register) -> Option<SpeechPlan> {
    let ask = answers::news::Ask { me, asker, now: g.sim.now(), reg: direct(reg), g, mentioned: &[] };
    if let Some(said) = answers::news::request_work(&ask) {
        return Some(said);
    }
    let backer = g.requests.iter().filter(|r| r.open() && !r.beast_gone(g.sim)).find_map(|r| {
        r.backers.iter().map(|b| b.0).find(|&b| b != me && b != asker && g.soc.minds.relation(me, b).familiarity >= crate::culture::KNOWN)
    })?;
    let who = person_arg(g, tr, backer)?;
    Some(Say::new(Act::Assert, Concept::Need).agent(who).thing(Np::Bare(Concept::Help)).register(direct(reg)).plan())
}

/// The one query before "I don't know.": what the open requests answer to the question (answers/query.rs).
#[allow(clippy::too_many_arguments)]
fn last_resort(me: PersonId, asker: PersonId, now: GameTime, reg: Register, g: &Ground, tr: &Trade, message: Option<&lingua::mcl::Message>, on: bool) -> Option<SpeechPlan> {
    if !on {
        return None;
    }
    let turn = answers::query::answer(&answers::query::Query { me, asker, now, g, tr }, message?, direct(reg))?;
    resting_on(tr, turn.parts[turn.main].basis);
    Some(turn.plan().clone())
}

fn seeks_work(c: &Content) -> bool {
    c.agent == Arg::Speaker && !c.neg
        && matches!(c.pred, Concept::Need | Concept::Want | Concept::Look | Concept::Find)
        && matches!(c.thing, Arg::Thing { concept: Concept::Work | Concept::Job, .. })
}

/// A work-seeker hears who needs a hand, or receives a short answer when no work is known.
pub(crate) fn work_step(me: PersonId, asker: PersonId, g: &Ground, tr: &Trade, reg: Register) -> Option<SpeechPlan> {
    if tr.intent && asker.index() >= g.sim.bodies().len() {
        if let Some(said) = posted_hands(me, asker, g, tr, reg) {
            return Some(said);
        }
    }
    if let Some(who) = needs_a_hand(me, asker, g, tr) {
        return Some(Say::new(Act::Assert, Concept::Need).agent(who).thing(Np::Bare(Concept::Help)).register(direct(reg)).plan());
    }
    if tr.intent && asker.index() >= g.sim.bodies().len() {
        return Some(Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).thing(Np::Bare(Concept::Work)).no().register(direct(reg)).plan());
    }
    let world = g.sim.world();
    let farmer = world.people.iter().find(|p| p.id != me && p.id != asker && trade_concept(&p.trade) == Some(Concept::Farmer))?;
    let who = person_arg(g, tr, farmer.id)?;
    Some(Say::new(Act::Request, Concept::Ask).agent(Np::Addressee).patient(who).register(reg).plan())
}

/// A hungry player is told where the bread is and, when `me` sells it, its price.
fn food_step(me: PersonId, asker: PersonId, ctx: &mut Context, g: &Ground, reg: Register, slow: u32, tr: &Trade) -> Vec<SpeechPlan> {
    let world = g.sim.world();
    let Some(inn) = world.places.iter().find(|p| p.kind == world::PlaceKind::Tavern).map(|p| p.id) else { return Vec::new() };
    let Some(l) = g.living else { return Vec::new() };
    let in_stock = l.things.ids().into_iter().filter_map(|id| l.things.get(id)).any(|t| {
        t.kind == Kind::Loaf && t.qty > 0 && matches!(l.things.root(t.id), world::things::At::Room(r, _) if r == inn)
    });
    if !in_stock {
        return Vec::new();
    }
    let mut out = vec![Say::new(Act::Assert, Concept::Have).agent(Np::The(Concept::Inn)).thing(Np::Bare(Concept::Bread)).register(direct(reg)).plan()];
    let mut ask = Content::new(Concept::Cost);
    ask.thing = Arg::Thing { concept: Concept::Bread, det: Det::Bare, referent: None };
    if !own_things(g, me, Kind::Loaf).is_empty() {
        if let Some((p, _, _)) = price(me, asker, &ask, ctx, g, reg, slow, tr) {
            out.push(p);
        }
    }
    out
}

/// "I am sorry to hear that." (`Bad`) or "I am glad." (`Good`): the acknowledgement of a feeling.
fn acknowledge(quality: lingua::english::Quality, reg: Register) -> SpeechPlan {
    Say::new(Act::Exclaim, Concept::Be).agent(Np::Dummy).quality(quality).register(reg).plan()
}

/// "I see.": the acknowledgement of a plain statement.
fn understood(reg: Register) -> SpeechPlan {
    Say::new(Act::Exclaim, Concept::See).agent(Np::Speaker).thing(Np::Dummy).register(reg).plan()
}

/// "You say that you didn't steal it earlier.": the speaker's own denial of a theft, restated in the listener's words (the
/// speaker's "I" is "you" here). It repeats the denial and adds no judgement of it.
fn denied_theft(reg: Register) -> SpeechPlan {
    Say::new(Act::Assert, Concept::Steal)
        .agent(Np::Addressee)
        .thing(Np::Dummy)
        .time(Time::Earlier)
        .negated(true)
        .link(lingua::mcl::Op::Says, Vec::new(), Some(Np::Addressee))
        .register(reg)
        .plan()
}

/// The acknowledgement of a statement: "I see.", or, for the speaker's own denial of a theft ("I did not steal it."),
/// the denial restated.
fn acknowledgement(c: Option<&Content>, reg: Register) -> SpeechPlan {
    if c.is_some_and(|c| c.pred == Concept::Steal && c.agent == Arg::Speaker && c.neg) {
        denied_theft(reg)
    } else {
        understood(reg)
    }
}

#[cfg(test)]
mod denial_reply_tests {
    use super::*;
    use lingua::english::{Arg, Concept, Content, Engine, LanguageContext, LanguageEngine, Register, SpeechPlan};

    fn said(plan: &SpeechPlan) -> String {
        Engine.realize(plan, &LanguageContext::everything()).text
    }

    fn by_speaker(pred: Concept, neg: bool) -> Content {
        let mut c = Content::new(pred);
        c.agent = Arg::Speaker;
        c.neg = neg;
        c
    }

    #[test]
    fn a_denied_theft_is_answered_by_naming_the_denial() {
        let c = by_speaker(Concept::Steal, true);
        assert_eq!(said(&acknowledgement(Some(&c), Register::Plain)), "You say that you didn't steal it earlier.");
    }

    #[test]
    fn an_asserted_theft_is_still_answered_as_before() {
        let c = by_speaker(Concept::Steal, false);
        assert_eq!(said(&acknowledgement(Some(&c), Register::Plain)), "I see.");
    }
}

/// What is said to an understood statement of the player's: an acknowledgement, and where the world
/// offers a next step, one clause more. Never silence.
#[allow(clippy::too_many_arguments)]
fn react(me: PersonId, asker: PersonId, c: Option<&Content>, ctx: &mut Context, g: &Ground, reg: Register, latency: u32, tr: &Trade) -> Turn {
    // A statement is acknowledged, never accepted (the acceptance answers a request): a loss or a harm
    // to the speaker is met with sympathy, a liking or a good thing with gladness, any other fact with "I see".
    use lingua::english::Quality;
    if let Some(c) = c {
        if let Some((p, d, l)) = meet_wish(me, asker, c, ctx, g, reg, latency, tr) {
            return Turn::one(p, d, l);
        }
    }
    let own = c.filter(|c| c.agent == Arg::Speaker && !c.neg);
    // Agreement with the listener ("You are right.") is answered in kind.
    let agreed = c.is_some_and(|c| c.pred == Concept::Be && c.quality == Some(Quality::Right) && !c.neg);
    let lead = if agreed {
        plan(Act::Accept, None, Certainty::Sure, reg)
    } else if own.is_some_and(|c| c.pred == Concept::Lose || (c.pred == Concept::Be && c.quality == Some(Quality::Bad))) {
        acknowledge(Quality::Bad, reg)
    } else if own.is_some_and(|c| c.pred == Concept::Like || (c.pred == Concept::Be && c.quality == Some(Quality::Good))) {
        acknowledge(Quality::Good, reg)
    } else {
        acknowledgement(c, reg)
    };
    let mut plans = vec![lead];
    // Where the thing was lost is asked, when the speaker did not say.
    if let Some(lost) = own.filter(|c| c.pred == Concept::Lose && c.place == Arg::None) {
        if let Arg::Thing { concept, .. } = lost.thing {
            plans.push(Say::new(Act::AskWh(Wh::Where), Concept::Be).agent(Np::Det(concept, Det::Your, None)).owner(Np::Addressee).place(Np::Asked).register(reg).plan());
        }
    }
    if let Some(c) = c.filter(|c| c.agent == Arg::Speaker && !c.neg && matches!(c.pred, Concept::Need | Concept::Want | Concept::Look | Concept::Find)) {
        let thing = match &c.thing {
            Arg::Thing { concept, .. } => Some(*concept),
            _ => None,
        };
        match thing {
            Some(Concept::Work | Concept::Job) => plans.extend(work_step(me, asker, g, tr, reg)),
            Some(Concept::Bread | Concept::Food | Concept::Meal) => plans.extend(food_step(me, asker, ctx, g, reg, latency, tr)),
            _ => {}
        }
    }
    plans.truncate(PARTS);
    let mut turn = Turn::of(plans, 0, None, latency);
    // The clauses after the acknowledgement come from the work and the food steps: what is posted, needed, kept and priced.
    for part in turn.parts.iter_mut().filter(|part| part.said.plan.utt.act == Act::Assert) {
        part.basis = match part.said.plan.utt.content.as_ref().map(|k| (k.pred, k.agent == Arg::Speaker)) {
            Some((Concept::Need, _)) => crate::basis::Basis::World("needs"),
            Some((Concept::Have, true)) => crate::basis::Basis::World("routine"),
            Some((Concept::Have, false)) => crate::basis::Basis::World("stock"),
            Some((Concept::Cost, _)) => crate::basis::Basis::World("prices"),
            _ => crate::basis::Basis::World("requests"),
        };
    }
    turn
}

/// "What do you need?": the open question to one whose want or need cannot be met from here.
pub(crate) fn ask_need(reg: Register) -> SpeechPlan {
    Say::new(Act::AskWh(Wh::What), Concept::Need).agent(Np::Addressee).thing(Np::Asked).register(reg).plan()
}

fn is_thing(a: &Arg, concept: Concept) -> bool {
    matches!(a, Arg::Thing { concept: c, .. } if *c == concept)
}

/// A need of rest or sleep, alone ("I need to rest") or joined to a feeling ("I am tired and I need to rest").
fn needs_rest(c: &Content) -> bool {
    let own = |k: &Content| k.agent == Arg::Speaker && !k.neg && k.pred == Concept::Need && (is_thing(&k.place, Concept::Rest) || is_thing(&k.thing, Concept::Rest) || is_thing(&k.thing, Concept::Sleep));
    own(c) || c.link.as_ref().is_some_and(|l| l.others.iter().any(own))
}

/// What ten coins buy of what the seller keeps for sale: the most that the coins reach (one, with its price, when
/// they reach none). The kind is the open quote's, else loaves.
fn budget(me: PersonId, asker: PersonId, coins: u32, g: &Ground, reg: Register, tr: &Trade) -> Option<SpeechPlan> {
    let kind = open_quote(g, me, asker).and_then(|q| g.living?.things.get(q.thing).map(|t| t.kind)).unwrap_or(Kind::Loaf);
    let concept = concept_of(kind)?;
    let mine = sale_lots(g, me, kind);
    let max = mine.iter().map(|&(_, qty)| qty).max()?;
    let stock: u32 = mine.iter().map(|m| u32::from(m.1)).sum();
    let n = (1..=max.min(99)).rev().find(|&n| ask_for(kind, n, stock, me, asker, g, tr).is_some_and(|p| p <= coins)).unwrap_or(1);
    let (id, _) = mine.into_iter().find(|&(_, qty)| qty >= n)?;
    let total = ask_for(kind, n, stock, me, asker, g, tr)?;
    Some(cost_plan(concept, id, n, total, reg))
}

/// A wish, a need or a claim the listener can meet is met: "I'd like two loaves" is a purchase (the price, as a
/// request for it is), "I have ten coins" is answered with what they buy, a need of rest is pointed to the inn,
/// "someone said you could help me" and news of a place are asked after. What cannot be met here is not
/// invented: None, and the plain acknowledgement stands.
#[allow(clippy::too_many_arguments)]
fn meet_wish(me: PersonId, asker: PersonId, c: &Content, ctx: &mut Context, g: &Ground, reg: Register, latency: u32, tr: &Trade) -> Option<(SpeechPlan, Option<Deed>, u32)> {
    let slow = latency.saturating_sub(2);
    // "I'd like to buy two loaves": the thing wanted is the patient, and the thing is the act of buying.
    // "I want you to buy bread" is another's purchase, and no order of the speaker's.
    if c.pred == Concept::Want && c.agent == Arg::Speaker && !c.neg && is_thing(&c.thing, Concept::Buy) && matches!(c.patient, Arg::Thing { .. })
        && matches!(c.inner_agent, Arg::None | Arg::Speaker) {
        let mut k = Content::new(Concept::Buy);
        k.thing = c.patient.clone();
        k.qty = c.qty;
        resting_on(tr, crate::basis::Basis::World("stock"));
        return unquoted(me, asker, &k, ctx, g, reg, slow, tr);
    }
    // "I only have ten coins on me."
    if c.pred == Concept::Have && c.agent == Arg::Speaker && !c.neg && c.thing == Arg::None {
        let coins = c.coins?;
        resting_on(tr, crate::basis::Basis::World("stock"));
        return budget(me, asker, coins, g, reg, tr).map(|p| (p, None, latency + 2));
    }
    // "I'm tired and I need to rest.": where one can sleep, as the answer to "Where can I sleep?" gives it.
    if needs_rest(c) {
        let mut k = Content::new(Concept::Sleep);
        k.agent = Arg::Speaker;
        k.place = Arg::Asked;
        let ask = answers::place::Ask { me, asker, now: g.sim.now(), reg, g };
        let said = answers::place::reply(&ask, Act::AskWh(Wh::Where), &k).filter(|p| p.certainty != Certainty::DontKnow);
        resting_on(tr, if said.is_some() { crate::basis::Basis::Inferred("place") } else { crate::basis::Basis::Formula });
        let mut said = said.unwrap_or_else(|| ask_need(reg));
        said.register = direct(reg);
        return Some((said, None, latency + 1));
    }
    // "Today I am exhausted.": the state is a need, and what the resident knows of is offered (`infer.rs`).
    if tr.infer {
        if let Some(mut said) = crate::infer::meet(me, asker, c, g, reg, tr) {
            resting_on(tr, crate::basis::Basis::Inferred("need"));
            said.register = direct(reg);
            return Some((said, None, latency + 1));
        }
    }
    // "The man who sold me this bread said you could help me.": what is needed is asked.
    if c.pred == Concept::HelpV && c.agent == Arg::Addressee && c.patient == Arg::Speaker && !c.neg {
        return Some((ask_need(direct(reg)), None, latency));
    }
    // "I heard there was some trouble at the farm.": told from what is held about that place, else "I don't know."
    if c.pred == Concept::Be && is_thing(&c.agent, Concept::Trouble) && matches!(c.place, Arg::Thing { .. }) {
        let seen = mentioned_kinds(ctx, tr);
        let ask = answers::news::Ask { me, asker, now: g.sim.now(), reg, g, mentioned: &seen };
        let held = answers::news::tell(&ask, answers::news::Want::News);
        let about = held.utt.content.as_ref().is_some_and(|k| k.place == c.place);
        resting_on(tr, if about { crate::basis::Basis::Inferred("news") } else { crate::basis::Basis::Formula });
        let mut said = if about { held } else { plan(Act::Assert, None, Certainty::DontKnow, reg) };
        said.register = direct(reg);
        return Some((said, None, latency + 1));
    }
    None
}

#[cfg(test)]
mod said_tests {
    use super::*;
    use crate::{Board, Ctx, Life};
    use kernel::Unit;
    use lingua::mcl::Operation;
    use overmind::Persona;
    use sim::Sim;
    use world::{Params, Sheet, Skill, Temperament};

    fn persona() -> Persona {
        let h = Unit::HALF;
        Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } }
    }

    /// A town of 16 run for days with organic speech; every turn `respond` gave is kept.
    fn run(seed: u64, days: u32) -> Vec<(Turn, bool)> {
        TURNS.with(|c| c.borrow_mut().clear());
        let world = genesis::generate(&Params { seed, size: 44, people: 16, ..Params::default() });
        let mut board = Board::on_square(&world);
        let mut sim = Sim::new(world);
        let mut soc = overmind::Society::from_world(sim.world(), persona(), sim.now());
        soc.enable_affect();
        let mut life = Life::new(&sim, &mut soc);
        life.set_living(&sim);
        life.set_speech_mode(crate::organic::SpeechMode::Organic);
        for _ in 0..days * 24 * 60 {
            sim.advance(60);
            let mut timed = Vec::new();
            sim.drain_timed(&mut timed);
            let mut cx = Ctx { sim: &mut sim, soc: &mut soc, board: &mut board };
            for t in &timed {
                life.happening(t, None, &mut cx);
            }
            life.tick(&mut cx);
            if cx.sim.now().day() > cx.board.day && cx.sim.now().hour() >= 6 {
                life.morning(&mut cx);
            }
            life.take();
        }
        TURNS.with(|c| c.borrow().clone())
    }

    #[test]
    fn main_is_unchanged() {
        let t = Turn::of(vec![plan(Act::Greet, None, Certainty::Sure, Register::Plain), plan(Act::Accept, None, Certainty::Sure, Register::Plain)], 1, None, 3);
        assert_eq!((t.main, t.latency, t.print, t.parts.len()), (1, 3, 0, 2));
        assert_eq!(t.plan().utt.act, Act::Accept);
    }

    #[test]
    fn sentence_composition_accounts_for_prefixes_and_keeps_the_deeds_main() {
        let p = |act| plan(act, None, Certainty::Sure, Register::Plain);
        let first = Turn::of(vec![p(Act::Greet), p(Act::Assert)], 1, None, 1);
        let second = Turn::of(vec![p(Act::Greet), p(Act::Refuse)], 1, None, 2);
        let third = Turn::of(vec![p(Act::Greet), p(Act::Farewell)], 1, Some(Deed::Leave), 3);
        let joined = join_sentence_answers(vec![first, second, third]).expect("three replies");
        assert_eq!(joined.parts.iter().map(|part| part.said.plan.utt.act).collect::<Vec<_>>(),
            [Act::Assert, Act::Refuse, Act::Farewell]);
        assert_eq!(joined.main, 2);
        assert!(matches!(joined.deed(), Some(Deed::Leave)));
        assert_eq!(joined.latency, 3);

        let first = Turn::of(vec![p(Act::Greet), p(Act::Assert)], 1, None, 1);
        let second = Turn::of(vec![p(Act::Greet), p(Act::Farewell)], 1, Some(Deed::Leave), 2);
        let joined = join_sentence_answers(vec![first, second]).expect("two replies");
        assert_eq!(joined.parts.iter().map(|part| part.said.plan.utt.act).collect::<Vec<_>>(),
            [Act::Greet, Act::Assert, Act::Farewell]);
        assert_eq!(joined.main, 2);
    }

    #[test]
    fn bounded_answers_keep_stock_when_a_price_would_displace_another_answer() {
        let p = |act| plan(act, None, Certainty::Sure, Register::Plain);
        let stock = || Turn::stock_and_price(p(Act::Assert), p(Act::Offer), 0);
        let first = Turn::one(p(Act::Greet), None, 0);
        let third = Turn::one(p(Act::Refuse), None, 0);
        let mut earlier = stock();
        let mut later = join_sentence_answers(vec![first, third]).unwrap();
        Turn::bound_pair(&mut earlier, &mut later);
        assert_eq!(earlier.parts.iter().map(|part| part.role).collect::<Vec<_>>(), [Role::Stock]);
        assert_eq!(earlier.plan().utt.act, Act::Assert);
        assert_eq!(later.parts.len(), 2);

        let mut earlier = stock();
        let mut later = Turn::one(p(Act::Refuse), None, 0);
        Turn::bound_pair(&mut earlier, &mut later);
        assert_eq!(earlier.parts.iter().map(|part| part.role).collect::<Vec<_>>(), [Role::Stock, Role::Price]);
        assert_eq!(earlier.plan().utt.act, Act::Offer);
    }

    #[test]
    fn to_is_the_facing_record() {
        let turns = run(2, 6);
        let mut faced = 0;
        for (t, has) in &turns {
            for s in &t.parts {
                let Operation::Say { to, .. } = &s.said.op else { panic!("not a Say") };
                assert_eq!(*to, has.then_some(FACING_RECORD));
                faced += usize::from(*has);
            }
        }
        assert!(faced > 0, "no reply faced anyone");
    }
}

#[cfg(test)]
mod sell_tests {
    use super::*;
    use crate::ledger::Account;
    use crate::living::Living;
    use kernel::hash::Hash64;
    use world::things::{At, Kind, Lot, Operation, Reason, Things};
    use world::{Params, Pos};

    fn dig(t: &Things) -> u64 {
        let mut h = Hash64::new();
        t.digest(&mut h);
        h.finish()
    }

    /// A worker standing in the room of their own workplace, and a buyer with coins.
    fn fixture() -> (world::World, Living, PersonId, PersonId, PlaceId, Pos) {
        let world = genesis::generate(&Params { seed: 1, size: 44, people: 16, ..Params::default() });
        let l = Living::seed(&world, 1);
        let me = PersonId(0);
        let inn = world.people[me.index()].work;
        (world, l, me, PersonId(1), inn, Pos::new(2, 2))
    }

    #[test]
    fn store_inventory_excludes_the_keepers_pocket_and_includes_the_counter() {
        let mut f = crate::graph_view::fixture::fx();
        let me = f.sim.world().people[0].id;
        let shop = f.sim.world().people[0].work;
        let tile = Pos::new(2, 2);
        let stand = f.stands.iter_mut().find(|s| s.who == me).unwrap();
        stand.place = Some(shop);
        stand.tile = tile;
        let mut l = Living::seed(f.sim.world(), 1);
        l.things = Things::new();
        l.things.spawn(Kind::Loaf, At::Held(me), 1, Owner::Person(me)).unwrap();
        let listed = |living: &Living, at| {
            let g = Ground { living: Some(living), ..f.ground() };
            would_sell_at(Kind::Loaf, me, f.player(), at, &g, &Trade::OLD)
        };
        assert!(listed(&l, None));
        assert!(!listed(&l, Some(shop)));
        let counter = l.things.spawn(Kind::Counter, At::Room(shop, tile), 1, Owner::Place(shop)).unwrap();
        l.things.spawn(Kind::Loaf, At::On(counter), 1, Owner::Place(shop)).unwrap();
        assert!(listed(&l, Some(shop)));
    }

    #[test]
    fn sell_from_place_refuses_stock_of_another_place() {
        let (world, mut l, _keeper, buyer, inn, tile) = fixture();
        // Someone who does not work at the inn, standing in its room beside the inn's barrel.
        let other = (0..world.people.len() as u32).map(PersonId).find(|p| world.people[p.index()].work != inn).unwrap();
        let stands = [Stand { who: other, place: Some(inn), tile }];
        let barrel = l.things.spawn(Kind::Barrel, At::Room(inn, tile), 1, Owner::Place(inn)).unwrap();
        let grain = l.things.spawn(Kind::Grain, At::In(barrel), 2, Owner::Place(inn)).unwrap();
        l.things.set_open(barrel, false).unwrap();
        l.ledger.open(Account::Person(buyer), 10);
        let purse = (l.ledger.coins(Account::Person(buyer)), l.ledger.coins(Account::Place(inn)));
        let before = dig(&l.things);
        assert_eq!(handle::vet(&world, &l.things, stands[0], &[], Operation::Take(Lot::Thing(grain, 2))), Err(Reason::NotYours));
        assert!(!sell_from_place(&mut l, &world, &stands, grain, 2, other, buyer, 2, 0));
        assert_eq!(dig(&l.things), before);
        assert_eq!((l.ledger.coins(Account::Person(buyer)), l.ledger.coins(Account::Place(inn))), purse);
        assert_eq!(l.things.get(grain).map(|t| t.owner), Some(Owner::Place(inn)));
    }

    #[test]
    fn sell_from_place_sells_an_item_on_the_counter_in_reach() {
        let (world, mut l, me, buyer, inn, tile) = fixture();
        let stands = [Stand { who: me, place: Some(inn), tile }];
        let table = l.things.spawn(Kind::Table, At::Room(inn, tile), 1, Owner::Place(inn)).unwrap();
        let loaf = l.things.spawn(Kind::Loaf, At::On(table), 1, Owner::Place(inn)).unwrap();
        l.ledger.open(Account::Person(buyer), 10);
        let (purse, till) = (l.ledger.coins(Account::Person(buyer)), l.ledger.coins(Account::Place(inn)));
        assert!(sell_from_place(&mut l, &world, &stands, loaf, 1, me, buyer, 2, 0));
        assert_eq!((l.ledger.coins(Account::Person(buyer)), l.ledger.coins(Account::Place(inn))), (purse - 2, till + 2));
        assert_eq!(l.things.get(loaf).map(|t| t.owner), Some(Owner::Person(buyer)));
    }
}

#[cfg(test)]
mod loan_reason_tests {
    use super::*;

    fn with_empty_ground<T>(f: impl FnOnce(&Ground<'_>) -> T) -> T {
        let world = genesis::generate(&world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() });
        let sim = sim::Sim::new(world);
        let persona = overmind::Persona {
            sheet: world::Sheet::new([5; 7], [world::Skill::Speak, world::Skill::Read, world::Skill::Charm]),
            temperament: world::Temperament { openness: kernel::Unit::HALF, discipline: kernel::Unit::HALF, sociability: kernel::Unit::HALF, warmth: kernel::Unit::HALF, neuroticism: kernel::Unit::HALF },
        };
        let soc = overmind::Society::from_world(sim.world(), persona, sim.now());
        let projects = crate::project::Projects::new();
        let g = Ground { sim: &sim, soc: &soc, living: None, projects: &projects, stands: Vec::new(), quote: None, requests: &[] };
        f(&g)
    }

    #[test]
    fn a_coin_purse_is_a_reason_only_when_it_is_short_of_the_request() {
        let enough = coin_lend_refusal(10, 37, Register::Plain);
        let refusal = enough.utt.content.as_ref().unwrap();
        assert_eq!(enough.utt.act, Act::Refuse);
        assert_eq!(refusal.pred, Concept::Lend);
        assert_eq!(refusal.coins, Some(10));
        assert!(refusal.reason.is_none(), "a sufficient purse does not explain the refusal");

        let short = coin_lend_refusal(10, 3, Register::Plain);
        let refusal = short.utt.content.as_ref().unwrap();
        let cause = refusal.reason.as_deref().expect("the real short purse explains the refusal");
        assert_eq!(cause.pred, Concept::Have);
        assert_eq!(cause.agent, Arg::Speaker);
        assert_eq!(cause.coins, Some(3));
    }

    #[test]
    fn why_not_reuses_a_stated_cause_of_the_live_lend_refusal() {
        let refusal = Say::new(Act::Refuse, Concept::Lend)
            .agent(Np::Speaker)
            .patient(Np::Addressee)
            .thing(Np::The(Concept::Hammer))
            .because(Say::new(Act::Assert, Concept::Need).agent(Np::Speaker).thing(Np::The(Concept::Hammer)))
            .plan();

        with_empty_ground(|ground| {
            assert_eq!(loan_ground(&refusal, PersonId(0), PersonId(1), ground), Some(LoanGround::Stated));
            let answer = Say::of_content(Act::Assert, stated_cause(Some(&refusal)).unwrap()).plan();
            assert_eq!(answer.utt.act, Act::Assert);
            assert_eq!(answer.utt.content.as_ref(), refusal.utt.content.as_ref().unwrap().reason.as_deref());
        });
    }

    #[test]
    fn a_bare_refusal_without_evidence_does_not_invent_a_reason() {
        let refusal = Say::new(Act::Refuse, Concept::Lend)
            .agent(Np::Speaker)
            .patient(Np::Addressee)
            .thing(Np::The(Concept::Hammer))
            .plan();

        with_empty_ground(|ground| {
            assert_eq!(loan_ground(&refusal, PersonId(0), PersonId(1), ground), None);
        });
    }

    #[test]
    fn why_not_does_not_reuse_an_unrelated_refusal_or_statement() {
        let sale = Say::new(Act::Refuse, Concept::Buy).thing(Np::Bare(Concept::Bread)).plan();
        let statement = Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).coins(37).plan();

        with_empty_ground(|ground| {
            assert!(loan_ground(&sale, PersonId(0), PersonId(1), ground).is_none());
            assert!(loan_ground(&statement, PersonId(0), PersonId(1), ground).is_none());
            assert!(stated_cause(None).is_none());
        });
    }

    #[test]
    fn a_newcomers_smith_refusal_is_explained_by_unfamiliarity_not_a_false_tool_claim() {
        let world = genesis::generate(&world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() });
        let smith = world.people.iter().find(|p| p.trade == "smith").unwrap().id;
        let asker = PersonId(world.people.len() as u32);
        let living = crate::living::Living::seed(&world, 1);
        let sim = sim::Sim::new(world);
        let persona = overmind::Persona {
            sheet: world::Sheet::new([5; 7], [world::Skill::Speak, world::Skill::Read, world::Skill::Charm]),
            temperament: world::Temperament { openness: kernel::Unit::HALF, discipline: kernel::Unit::HALF, sociability: kernel::Unit::HALF, warmth: kernel::Unit::HALF, neuroticism: kernel::Unit::HALF },
        };
        let soc = overmind::Society::from_world(sim.world(), persona, sim.now());
        let projects = crate::project::Projects::new();
        let ground = Ground { sim: &sim, soc: &soc, living: Some(&living), projects: &projects, stands: Vec::new(), quote: None, requests: &[] };
        let hammer = own_things(&ground, smith, Kind::Hammer);
        assert!(hammer.iter().any(|(id, _)| living.things.get(*id).is_some_and(|t| t.at == world::things::At::Held(smith))));
        assert!(!needs_tool(smith, Kind::Hammer, &ground));
        let relation = soc.minds.relation(smith, asker);
        let trust = i32::from(relation.trust)
            + i32::from(relation.liking) / 2
            + i32::from(relation.familiarity) / 2
            + projects.norms().loan_trust(smith, asker, relation.familiarity < 15)
            + promise_trust(&soc, smith, asker);
        assert_eq!(relation.familiarity, 0);
        assert!(trust < 20, "the fresh seed-one borrower must take the low-trust refusal branch: {trust}");

        let refusal = Say::new(Act::Refuse, Concept::Lend).agent(Np::Speaker).patient(Np::Addressee).thing(Np::The(Concept::Hammer)).plan();
        assert_eq!(loan_ground(&refusal, smith, asker, &ground), Some(LoanGround::Trust));
    }
}

#[cfg(test)]
mod wish_tests {
    use super::*;
    use lingua::english::{Engine, LanguageContext, LanguageEngine};

    fn content(line: &str) -> Content {
        let a = Engine.analyze(line, &LanguageContext::everything());
        a.readings.first().and_then(|r| r.utt.content.clone()).unwrap_or_else(|| panic!("no reading of {line:?}"))
    }

    #[test]
    fn a_need_of_rest_is_found_alone_or_joined() {
        assert!(needs_rest(&content("I'm tired and I need to rest.")));
        assert!(!needs_rest(&content("I only have ten coins on me.")));
    }

    #[test]
    fn a_wish_to_buy_has_the_shape_the_purchase_path_takes() {
        let c = content("I'd like to buy two loaves, please.");
        assert!(c.pred == Concept::Want && is_thing(&c.thing, Concept::Buy) && is_thing(&c.patient, Concept::Bread) && c.qty == Some(2));
        let h = content("The man who sold me this bread said you could help me.");
        assert!(h.pred == Concept::HelpV && h.agent == Arg::Addressee && h.patient == Arg::Speaker);
    }
}

#[cfg(test)]
mod manner_tests {
    use super::*;
    use lingua::english::Certainty;
    use lingua::mcl::Operation;

    fn say(act: Act, k: Content) -> SpeechPlan {
        lingua::english::say::Say::of_content(act, &k).plan()
    }

    fn bread(pred: Concept) -> Content {
        let mut c = Content::new(pred);
        c.agent = Arg::Speaker;
        c.thing = Arg::Thing { concept: Concept::Bread, det: Det::Bare, referent: None };
        c
    }

    fn ready() -> Content {
        let mut c = Content::new(Concept::Be);
        c.agent = Arg::Thing { concept: Concept::Bread, det: Det::The, referent: None };
        c.quality = Some(lingua::english::Quality::Ready);
        c
    }

    fn plans() -> Vec<SpeechPlan> {
        vec![say(Act::Assert, bread(Concept::Need)), say(Act::Assert, ready())]
    }

    const RATTLED: Mood = Mood { anxiety: 85, fear: 70, ..Mood::CALM };
    const LOW: Mood = Mood { sadness: 70, ..Mood::CALM };

    #[test]
    fn a_calm_speaker_is_whole_and_says_what_was_said_before() {
        let m = Mood::CALM.manner(Register::Plain);
        assert_eq!((m.brevity, m.broken, m.cut_off), (0, false, false));
        for p in plans() {
            assert_eq!(Said::of(p, None).in_manner(m).mannered(), None, "a whole manner leaves the text to the realizer");
        }
    }

    #[test]
    fn the_same_answer_from_a_calm_and_a_rattled_person_differs_in_manner_only() {
        for p in plans() {
            let calm = Said::of(p.clone(), Some(1)).in_manner(Mood::CALM.manner(p.register));
            let rattled = Said::of(p.clone(), Some(1)).in_manner(RATTLED.manner(p.register));
            let (Operation::Say { message: a, to: ta, delay: da, manner: ma }, Operation::Say { message: b, to: tb, delay: db, manner: mb }) = (&calm.op, &rattled.op) else { panic!() };
            // The content is the same bytes; only the manner differs.
            assert_eq!(a.to_bytes(), b.to_bytes());
            assert_eq!((ta, da, &calm.plan, &calm.lost), (tb, db, &rattled.plan, &rattled.lost));
            assert_ne!(ma, mb);
            assert_eq!(ma.register, mb.register);
            // The wording differs, and it is the whole line in the rattled form: broken restarts.
            let whole = lingua::english::manner::say_manner(
                a,
                &lingua::english::constructions::Who { speaker: &lingua::mcl::Ent::Speaker, addressee: &lingua::mcl::Ent::Addressee, sex: &|_| None, name: &lingua::english::constructions::nobody },
                lingua::english::compose::Style { contract: true },
                *ma,
            )
            .unwrap();
            let broken = rattled.mannered().expect("a rattled speaker has a mannered text");
            assert_ne!(whole, broken);
            assert!(broken.contains(" - "), "{broken}");
            // It says the same: dropping the stammered first word leaves the whole line (the reader
            // does not read a restart yet, 5L10, so the words are compared, not the reading).
            let (_, rest) = broken.split_once(" - ").unwrap();
            assert_eq!(rest.to_lowercase(), whole.to_lowercase(), "{whole} / {broken}");
        }
    }

    #[test]
    fn brevity_and_breaking_follow_the_feelings() {
        let m = |mood: Mood| mood.manner(Register::Plain);
        assert_eq!((m(LOW).brevity, m(LOW).broken), (1, false));
        assert_eq!((m(RATTLED).brevity, m(RATTLED).broken), (2, true));
        assert_eq!((m(Mood { hungry: true, ..Mood::CALM }).brevity, m(Mood::CALM).brevity), (1, 0));
        assert!(m(Mood { fear: 60, anxiety: 60, ..Mood::CALM }).broken);
        assert!(!m(Mood { fear: 60, ..Mood::CALM }).broken);
        let all = Mood { anxiety: 59, fear: 100, anger: 100, sadness: 100, shame: 100, hungry: true, ..Mood::CALM };
        assert_eq!(m(all).brevity, 3);
        let short_lines: Vec<String> = plans().into_iter().filter_map(|p| Said::of(p, None).in_manner(m(LOW)).mannered()).collect();
        assert_eq!(short_lines.len(), 2);
    }

    #[test]
    fn character_leans_the_bar() {
        let edge = Mood { anger: 55, ..Mood::CALM };
        assert_eq!(edge.manner(Register::Plain).brevity, 0);
        assert_eq!(Mood { patience: 20, ..edge }.manner(Register::Plain).brevity, 1, "the short-tempered are short sooner");
        let sad = Mood { sadness: 65, ..Mood::CALM };
        assert_eq!(sad.manner(Register::Plain).brevity, 1);
        assert_eq!(Mood { gossip: 80, ..sad }.manner(Register::Plain).brevity, 0, "the talkative say the whole of it");
    }
}

/// "How much would you give me for a hide?": the asker offers a thing for sale. The resident says what it
/// would pay (up to `CEILING` a unit, from the coins it has, for a thing it is short of), or that it does not
/// buy such things; never that it has none (packet OG, switches on only).
fn sell_offer(me: PersonId, c: &Content, g: &Ground, now: GameTime, reg: Register, slow: u32) -> Option<(SpeechPlan, Option<Deed>, u32)> {
    if !(c.pred == Concept::Give && c.agent == Arg::Addressee && c.patient == Arg::Speaker && c.coins.is_none()) {
        return None;
    }
    bid_for(me, c, g, now, reg, slow)
}

fn bid_for(me: PersonId, c: &Content, g: &Ground, now: GameTime, reg: Register, slow: u32) -> Option<(SpeechPlan, Option<Deed>, u32)> {
    let Arg::Thing { concept, .. } = c.thing else { return None };
    let funds = g.living.map_or(0, |l| l.ledger.coins(crate::ledger::Account::Person(me)));
    let wanted = crate::motive::needed_kind(me, concept, g, now).is_some();
    let reg = direct(reg);
    if wanted && funds > 0 {
        let limit = funds.min(CEILING.saturating_mul(c.qty.unwrap_or(1)));
        let pay = c.coins.map_or(limit, |n| n.min(limit));
        let said = Say::new(Act::Offer, Concept::Buy).agent(Np::Speaker).patient(Np::Addressee)
            .thing(Np::Bare(concept)).qty_if(c.qty).coins(pay).register(reg).plan();
        return Some((said, None, 4 + slow));
    }
    let said = Say::new(Act::Assert, Concept::Buy).agent(Np::Speaker).thing(Np::Bare(concept)).qty_if(c.qty).no().register(reg).plan();
    Some((said, None, 3 + slow))
}

#[cfg(test)]
mod peel_tests {
    use super::*;
    use kernel::Unit;
    use lingua::english::{Engine, LanguageContext, LanguageEngine};
    use overmind::{Persona, Society};
    use world::things::Stand;
    use world::{Params, Pos, Sheet, Skill, Temperament};

    /// What resident 0 says, part by part, to a line of the player, with `peel` on.
    fn says(line: &str) -> Vec<String> {
        let _ = crate::answer::old_composer();
        let world = genesis::generate(&Params { seed: 1, ..Params::default() });
        let asker = PersonId(world.people.len() as u32);
        let sim = sim::Sim::new(world);
        let h = Unit::HALF;
        let persona = Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } };
        let soc = Society::from_world(sim.world(), persona, sim.now());
        let mut stands = crate::speech::resident_stands(&sim);
        stands.push(Stand { who: asker, place: None, tile: Pos::new(0, 0) });
        let projects = crate::project::Projects::new();
        let g = Ground { sim: &sim, soc: &soc, living: None, projects: &projects, stands, quote: None, requests: &[] };
        lingua::english::set_peel(true);
        let analysis = Engine.analyze(line, &LanguageContext::everything());
        let tr = Trade { organic: true, intent: true, peel: true, ..Trade::OLD };
        let mut ctx = know::context::Context::new(1);
        ctx.owner = Some(asker);
        let turn = respond(PersonId(0), &analysis, &mut ctx, &g, sim.now(), 0, &tr);
        lingua::english::set_peel(false);
        turn.expect("an answer").parts.iter().map(|p| Engine.realize(&p.said.plan, &LanguageContext::everything()).text).collect()
    }

    #[test]
    fn who_are_you_names_the_trade_first_and_then_the_name_or_why_not() {
        let said = says("Who are you?");
        assert_eq!(said.len(), 2, "{said:?}");
        assert!(said[0].starts_with("I am ") || said[0].starts_with("I work at "), "{said:?}");
        assert!(!said[1].is_empty(), "{said:?}");
        // the name asked for as a name is one sentence, as before
        assert_eq!(says("What is your name?").len(), 1);
    }

    #[test]
    fn a_question_about_a_habit_is_answered_and_the_routine_is_not_the_trade() {
        for line in ["Do you work every day?", "What do you usually do?", "Do you go to the mill every day?"] {
            let said = says(line);
            assert!(!said.is_empty() && said.iter().all(|s| s != "What?"), "{line}: {said:?}");
        }
        let said = says("What do you usually do?");
        assert!(!said[0].starts_with("I am a"), "{said:?}");
    }
}
