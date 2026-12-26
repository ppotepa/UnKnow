//! What a reply can do and what a question can be about: the deeds, the families of events and the kinds of dialogue.

use super::*;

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
    /// The asker takes up the spoken offer of work `id` (`Opportunities::take`, through `Life::accept_spoken`): the game reports whether it stood.
    TakeOffer { id: u32 },
    /// The asker gives this resident the cut of meat they carry: the game reports the transfer through `Life::settle_meat_gift`.
    TakeMeat,
    /// The resident gave its own name back to one who told theirs: the bond grows once (`Chat::apply`).
    Named,
}

/// A question of the families of events that no message can carry: a degree, a reason or a way (docs/lingua.md 22).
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
    /// Where the errand for a good stands, as the one asked knows it (`Form::TaskOutcome`).
    TaskOutcome(Concept),
}

impl Family {
    pub(in crate::reply) fn answer_family(self) -> AnswerFamily {
        match self {
            Self::Close(_) => AnswerFamily::Owing,
            Self::Waiting(_) | Self::WhyLeft => AnswerFamily::Going,
            Self::Way { .. } => AnswerFamily::Ways,
            Self::Known(_) => AnswerFamily::Sources,
            Self::Matter { .. } => AnswerFamily::Quarrels,
            Self::TaskOutcome(_) => AnswerFamily::Common,
        }
    }
}

/// What is asked about a claim just told.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Known {
    HowKnow,
    /// "Is it true?"
    True,
    WhoSays,
    SameSay(PersonId),
    WhoElse,
    /// "Did you see it?"
    Saw,
    /// "Where did you hear that?"
    Heard,
}

/// Progress of one legend shared between two people. A bit is set only for a complete
/// delivery of that episode. Generated tales currently have two or three episodes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct TaleCursor {
    pub(crate) narrator: kernel::PersonId,
    pub(crate) audience: kernel::PersonId,
    pub(crate) legend: u32,
    pub(crate) heard: u64,
    pub(crate) unknown_end: bool,
}

impl TaleCursor {
    pub(crate) fn shared(self, narrator: kernel::PersonId, audience: kernel::PersonId) -> bool {
        self.narrator == narrator && self.audience == audience
    }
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
    /// A bare count requests a new price on this lot, with no agreement to buy it.
    Requote { offer: Quote, requested: u32 },
    /// A question about terms already given, never a request to price a new lot.
    QuoteDetail { offer: Quote, scope: lingua::asked::QuoteAsk },
    CheckPrice { offer: Quote, proposed: u32 },
    Payment(lingua::asked::Payment),
    DeclineItem(Concept),
    DeliveryOffer { item: Concept, interested: bool },
    WhichItem,
    /// A price asked with several wares and none meant: the prices of the counter.
    Prices,
    WhichPeople,
    WhichRelative(Concept),
    CheckWord(lingua::asked::Detail),
    DropWord,
    StockReason(Concept),
    Condition(lingua::asked::Condition),
    WhichReason,
    WaresReason,
    AbsentKin(Concept),
    WhichPlace,
    Route { destination: Concept, query: lingua::asked::Route },
    /// One place, bound by its name when the line was heard.
    Site { id: u32, kind: Concept, query: lingua::asked::Route },
    Kin(lingua::asked::Kin, Concept),
    Work(lingua::asked::Work, Option<u32>),
    Residence(Option<u32>),
    Notice(lingua::asked::Notice),
    DayAccount(Option<u64>),
    /// More of the account of that day.
    DayMore(u64),
    /// "Go on." after something other than a day was told.
    ToldMore,
    /// Stay with a legend, or ask its narrator for a different one.
    Legend { cursor: TaleCursor, another: bool },
    /// A question about one thing of the account.
    Story(lingua::asked::Story),
    /// One thing of the account, by the memory it rests on.
    StoryOf(u64),
    Family(Family),
    /// Ask whether the proposition in the reading is held.
    Truth,
    /// The visitor takes back what it told last.
    Withdraw,
    Personal(lingua::asked::Personal, Option<Concept>),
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
    /// A line points back to a question of the resident's own that lapsed (`expect::Resumed::Expired`): the resident says it was
    /// asked some time ago, from a typed plan. Nothing it rested on is held or offered again.
    Lapsed,
    /// A bare common noun was said to a question for a name ("Name." to "What is your name?"): it is not a name, and the
    /// question is asked again (`naming.rs`).
    NotAName,
    Unclear,
    /// A request to go on after a list that was told whole (what is sold): there is nothing more.
    Whole,
}
