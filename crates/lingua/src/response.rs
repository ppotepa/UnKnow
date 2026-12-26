//! What a resident says in answer, as data: the kinds of a line said by one who remembers, the reasons for leaving, and the
//! short responses (docs/lingua.md). The English words of a response stay in `english::lead`, as impl blocks on these types.

use crate::acts::{Act, Wh};
use crate::asked::{Condition, Detail, Hours, Route};
use crate::concepts::Concept;

/// How an earlier question is recalled.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Asked {
    /// The same talk, or the same day: "As I said, ...".
    AsSaid,
    /// The listener has just heard the reminder as well.
    LikeSaid,
    /// The day before: "You asked me that yesterday. ...".
    Yesterday,
    /// Some days before: "You asked me that the other day. ...".
    Before,
}

/// How a greeting knows the other.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Known {
    /// Met within the hour: "You again."
    Again,
    /// Met earlier the same day: "Back so soon?"
    Soon,
    /// Met on another day: "Good to see you again." (with the name, when it is known).
    Warm,
}

/// Why a resident ends a talk itself (packet OC).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Leaving {
    /// Work waits.
    Work,
    /// The body wants food.
    Hunger,
    /// The hour is late.
    Late,
    /// A grudge: nothing more to say to this one.
    Grudge,
    /// Lost interest in the talk.
    Bored,
    /// Pressed by work and not listening.
    Busy,
}

/// Short responses whose subject is the exchange itself. The speaker selects
/// one from what was heard and what they meant to say.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Range { Here, Near, Walk, Far }

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Response {
    Well { query: Condition, same: bool },
    StockReason(Concept),
    NoWares { explain: bool },
    NoNeeds,
    /// Asked to buy, with no goods named: no, and no reason.
    NotBuying,
    /// Asked to buy, with no goods named: what is offered?
    AskGoods,
    /// What the one asked sells lies at a place they are not in, or (`mine` false) they sell nothing there.
    GoodsAt { site: String, id: u32, mine: bool },
    WhichReason,
    Wares { items: Vec<Concept>, invitation: bool },
    Bid { item: Concept, qty: Option<u32>, coins: u32 },
    DeclineDelivery(Concept),
    AwaitDelivery,
    NoBid { item: Concept, question: Act, lot: bool },
    NoPrice(Concept),
    SoldOut(Concept),
    LastPrice { coins: u32, counter: bool },
    /// For Unit the town supplies exact coins per item. Otherwise the price covers the entire lot.
    QuoteDetail { scope: crate::asked::QuoteAsk, qty: u32, coins: u32 },
    CheckWord(Detail),
    WhichPeople,
    AbsentKin(Concept),
    WhichPlace,
    UnknownPlace(Concept),
    Housemates(Vec<String>),
    /// Those one works with.
    Fellows(Vec<String>),
    /// Those who come to the place of the one who speaks.
    Regulars(Vec<String>),
    /// What to do is for the one addressed to choose.
    YourChoice,
    /// What was proposed is thought over.
    Consider,
    Relatives { subject: Concept, homes: Vec<(String, u32)> },
    FamilyNear(Range),
    Spouse(String),
    Crop { farmer: bool },
    Workplace { site: String, matches: bool },
    WorkHere { site: String, here: bool, other: Option<Concept> },
    UnknownOwner(Concept),
    CannotOpen(Concept),
    Residence { home: u32, name: String, asked: Option<u32> },
    Schedule { site: String, id: u32, opens: u8, closes: u8, when: Hours,
        daypart: Option<Concept>, open: bool, request: bool },
    KeepShop(String),
    UnknownManager { supervisor: bool },
    OtherWorker(Option<String>),
    UnknownHours(Concept),
    AwayFromWork,
    Route { query: Route, destination: Concept, id: u32, name: String, dx: i32, dy: i32, range: Range },
    WhichItem,
    /// A job is spoken of and none was offered or named in this talk.
    WhichJob,
    CashOnly,
    ComeBack,
    NoLoan,
    Agreed,
    /// A wish for a plan the other has told of: "Good luck.".
    GoodLuck,
    Welcome,
    Appreciate,
    NoMoreNews,
    /// Nothing is owed between the two who talk: by the speaker (`mine`), or by the one who asked.
    NothingOwed { mine: bool },
    /// Whether the speaker trusts the one named.
    Trusts { name: String, yes: bool },
    /// Whether the speaker trusts the one it talks to.
    TrustsYou { yes: bool },
    /// The speaker sends the one it talks to away.
    GoAway,
    /// What the speaker waits for from the one it talks to: an answer, or what was promised.
    AwaitsAnswer,
    AwaitsPromise,
    /// Nobody is waited for.
    AwaitsNobody,
    /// No need to go yet.
    StaysYet,
    /// The speaker saw it or took part in it.
    WasThere,
    /// What was said is known to everyone: it has no teller.
    KnownToAll,
    /// The speaker knows the people or the place spoken of, which is where it has it from.
    KnowsThem,
    /// What a dispute was about: a thing, or somebody.
    Matter(Concept),
    MatterOf(String),
    /// Something offered, promised or asked for on a condition: nothing is agreed.
    WhenItComes,
    /// Nothing is remembered as made today.
    NothingMade,
    /// Empty hands.
    NothingHeld,
    /// The reason of a deed is in no memory of it.
    NoReason,
    /// The account of a day has nothing left in it.
    NothingMore,
    NoNewsToday,
    NoOtherHelp,
    NoJobs,
    NoHiring,
    NoJobHere,
    PriceCheck { coins: u32, acceptable: bool },
    NoHelpNeeded,
    ToolUse(Concept),
    Unfamiliar,
    NotCarrying,
    NoCoinLoans,
    QuoteSize { requested: u32, actual: u32 },
    Suggestion(Concept),
    WhichTrade(Concept),
    WhichClaim,
    Deny { why: bool, about: Option<Box<crate::mcl::Message>> },
    Decline,
    AllClaims,
    AllWords,
    WhichSet,
    WhichQuestion,
    Continue,
    NoBarter,
    NoStock,
    NoRecord,
    Later,
    /// A word was taught as a kind of a known thing (docs/lingua.md 22.16): taken in.
    Learnt,
    /// A line of a new form is asked about by the line it could mean: "Do you mean, do I want a drink?".
    Means(String),
    /// The guess about a new form was refused.
    NoFollow,
    /// What was told is too unlikely to be taken in (`town::plausible`): "I doubt it.".
    Doubtful,
    /// Nothing held that others said of the player (`town::answers::people`): "Nobody says much about you.".
    NobodySays,
    /// A claim the speaker says they saw: "I believe you.".
    Believed,
    /// The visitor's question turned back: "And you?".
    AndYou,
    /// "Neither.": both of two things asked are denied.
    Neither,
    /// "The well? What about it?": the thing caught of a line that was not followed is asked about.
    Caught { asked: String, them: bool },
    /// "What do you want to know about my work?": only a deed of the trade was caught.
    AboutWork,
}

/// How sure a recall of an event is, as its wording takes it (docs/lingua.md 18.3 and 19).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Recall {
    /// "Yes, this morning."
    Sure,
    /// "I think so, yesterday."
    Think,
    /// "Maybe. I'm not sure."
    Unsure,
    /// Nothing comes to mind about something one would know of (one's own deed, a person one met): "No, I don't think so."
    No,
    /// Nothing comes to mind: "I don't remember that."
    Nothing,
}

impl Response {
    pub fn act(&self) -> Act {
        match self {
            Self::CheckWord(_) | Self::WhichItem | Self::WhichJob | Self::WhichPeople | Self::WhichPlace | Self::AbsentKin(_) => Act::Clarify,
            Self::WhichReason => Act::Clarify,
            Self::NoWares { .. } | Self::NoNeeds | Self::NotBuying | Self::GoodsAt { .. } => Act::Assert,
            Self::AskGoods => Act::AskWh(Wh::What),
            Self::Well { .. } => Act::Assert,
            Self::Bid { .. } => Act::Offer,
            Self::NoPrice(_) | Self::SoldOut(_) | Self::NoBid { .. } => Act::Assert,
            Self::Wares { .. } | Self::QuoteDetail { .. } | Self::LastPrice { .. } | Self::StockReason(_) => Act::Assert,
            Self::UnknownPlace(_) | Self::Housemates(_) | Self::Fellows(_) | Self::Regulars(_) | Self::YourChoice | Self::Consider | Self::Route { .. } => Act::Assert,
            Self::Relatives { .. } | Self::FamilyNear(_) | Self::Spouse(_) | Self::Crop { .. } | Self::Workplace { .. } |
            Self::WorkHere { .. } | Self::KeepShop(_) | Self::UnknownManager { .. } | Self::OtherWorker(_) |
            Self::UnknownHours(_) | Self::AwayFromWork | Self::Schedule { .. } => Act::Assert,
            Self::UnknownOwner(_) | Self::Residence { .. } => Act::Assert,
            Self::CannotOpen(_) => Act::Refuse,
            Self::Welcome => Act::Greet,
            Self::Appreciate => Act::Thank,
            Self::Trusts { .. } | Self::TrustsYou { .. } | Self::AwaitsAnswer | Self::AwaitsPromise | Self::AwaitsNobody | Self::StaysYet | Self::WhenItComes |
            Self::WasThere | Self::KnownToAll | Self::KnowsThem | Self::Matter(_) | Self::MatterOf(_) |
            Self::NothingOwed { .. } | Self::NothingMade | Self::NothingHeld |
            Self::NoMoreNews | Self::NoReason | Self::NothingMore | Self::NoNewsToday | Self::NoOtherHelp | Self::NoJobs |
            Self::NoHiring | Self::NoJobHere | Self::PriceCheck { .. } | Self::NoHelpNeeded | Self::ToolUse(_) | Self::Unfamiliar |
            Self::NotCarrying | Self::NoCoinLoans => Act::Assert,
            Self::CashOnly | Self::NoLoan | Self::DeclineDelivery(_) => Act::Refuse,
            Self::Agreed => Act::Accept,
            Self::GoodLuck => Act::Praise,
            Self::ComeBack | Self::AwaitDelivery | Self::QuoteSize { .. } => Act::Assert,
            Self::WhichTrade(_) | Self::WhichClaim | Self::AllClaims | Self::AllWords | Self::WhichSet | Self::WhichQuestion | Self::Continue => Act::Clarify,
            Self::Decline | Self::Later | Self::GoAway => Act::Refuse,
            Self::Suggestion(_) | Self::Deny { .. } | Self::NoRecord | Self::NoBarter | Self::NoStock => Act::Assert,
            Self::Learnt | Self::NoFollow | Self::Doubtful | Self::NobodySays | Self::Believed => Act::Assert,
            Self::Means(_) => Act::Clarify,
            Self::AndYou => Act::AskWh(Wh::What),
            Self::Neither => Act::Refuse,
            Self::Caught { .. } => Act::Clarify,
            Self::AboutWork => Act::AskWh(Wh::What),
        }
    }
}
