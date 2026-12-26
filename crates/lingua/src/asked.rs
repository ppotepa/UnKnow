//! The kinds of question a resident is asked, as data: the forms of a dialogue turn and what each asks for. The English
//! words of a form (`Condition::word`, `Detail::word`, `Alias::surface`) stay in `english::dialogue`, as impl blocks on these types.

use crate::acts::Act;
use crate::concepts::Concept;
use crate::marks::Time;
use crate::mcl::Aspect;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Form {
    Detail(Detail),
    Alias(Alias),
    Nominal(Concept),
    Confirmation(bool),
    Courtesy(Act),
    Memory { event: Concept, item: Option<Concept> },
    ReportAnswer,
    Repeat,
    DayAccount { yesterday: bool },
    Knowledge(Concept),
    Condition { query: Condition, today: bool },
    Meal(Option<Concept>),
    SleepTonight,
    Acquaintance { name: String, when: Time },
    NamedWork { label: String, query: Work },
    Wares,
    Counter(u32),
    CheckPrice(u32),
    GiveCoins(u32),
    LotBid { qty: u32, coins: u32 },
    BringLot,
    CanPayLater(u32),
    Decline { item: Concept, today: bool },
    TakeSingle,
    TakeNamed { item: Concept, count: Option<u32> },
    TakeCount(u32),
    /// A count without an instruction to take the goods.
    QuantityOnly(u32),
    TakeSelected,
    /// "How much is the second one?": the price of one of the things spoken of, picked by its place or its price.
    PriceSelected,
    /// Read one field of a live quote. No offer or consent follows from the question.
    QuoteAsk(QuoteAsk),
    HighPrice,
    Trade { barter: bool },
    Challenge { why: bool, past: bool, aspect: Option<Aspect> },
    WhyTrade(Concept),
    Why,
    Where,
    Topic(Concept),
    All,
    Rephrase,
    LocalSeller { ware: Vec<String>, completion: String },
    Goods { action: Goods, item: Option<Concept>, count: Option<u32> },
    Payment(Payment),
    Notice(Notice),
    Personal(Personal),
    Daypart(Concept),
    Route { query: Route, destination: Option<Concept> },
    Kin(Kin),
    Work(Work),
    SiteHours(Hours),
    SiteOwner,
    TradeRole(Concept),
    Origin,
    Residence(Residence),
    Continue,
    /// "You, not me.", "Me, not you.": who is meant in the question before it. It has no meaning of its own:
    /// with no question to repair, the listener asks. `agent_is_listener` is true when the listener is the one meant.
    Roles { agent_is_listener: bool },
    /// A short question about the story the talk has told so far. It has no meaning without that story.
    Story(Story),
    /// "How well do you know Yora?": how close the listener is to the named person.
    Closeness { name: String },
    /// "Are you waiting for someone?": whether the listener waits for anyone; "Are you waiting for Yora?" keeps the name.
    Waiting { name: Option<String> },
    /// "Why did you walk away?": why the listener left the talk or the place.
    WhyLeft,
    /// "I was wrong about that.": the visitor takes back what it said last. It means nothing without that.
    Withdraw,
    /// A question about a claim just talked of: how the listener knows it, who says it, whether another says the
    /// same, who else knows it. It means nothing without that claim.
    Held(Held),
    /// "What did you quarrel about?", "What did they fight over?": what a dispute was about. `fight` is true for an
    /// attack, `listener` when the one asked is the one who quarrelled; `name` is another person named.
    DisputeMatter { event: Concept, listener: bool, name: Option<String> },
    /// "How can I get bread?", "How could you get flour?": the ways to come by goods. `mine` is true when the
    /// asker is the one who wants them, `possible` when the question says "could".
    Way { mine: bool, goods: Concept, possible: bool },
    /// "What happened to the bread?", "What became of the bread?": how the errand for a good stands, as the one asked
    /// knows it. The good is named, so this needs no talk before it; a bare "What happened?" is not this.
    TaskOutcome { good: Concept },
}

impl Form {
    /// The form depends on a prior turn, even when a listener has a guess
    /// for the missing argument. Do not start a new conversation with it.
    pub fn needs_context(&self) -> bool {
        matches!(self,
            Self::QuoteAsk(_) | Self::Topic(_) | Self::Nominal(_) | Self::Continue | Self::ReportAnswer |
            Self::Repeat | Self::Why | Self::Where | Self::WhyTrade(_) | Self::All | Self::Rephrase |
            Self::TakeSelected | Self::PriceSelected | Self::TakeSingle | Self::TakeCount(_) | Self::QuantityOnly(_) | Self::HighPrice | Self::CheckPrice(_) |
            Self::Route { destination: None, .. } | Self::Route { query: Route::Continue, .. } |
            Self::SiteHours(_) | Self::SiteOwner | Self::Residence(Residence::There) | Self::Goods { item: None, .. } |
            Self::Goods { action: Goods::CheckQuantity, .. } |
            Self::Notice(Notice::More | Notice::OtherHelp) | Self::LotBid { .. } |
            Self::Challenge { .. } | Self::Kin(Kin::Residence) | Self::Confirmation(_) | Self::Roles { .. } | Self::Story(_) | Self::Withdraw | Self::Held(_))
    }
}

/// The measure asked about the lot the other party quoted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuoteAsk {
    Total,
    Unit,
    Quantity,
}

/// What a question about a claim just talked of asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Held {
    /// "How do you know?"
    HowKnow,
    /// "Is it true?"
    True,
    /// "Who says so?"
    WhoSays,
    /// "Does Tom say the same?"
    SameSay { name: String },
    /// "Who else knows?"
    WhoElse,
    /// "Did you see it?"
    Saw,
    /// "Where did you hear that?"
    Heard,
}

/// What a short question about a story asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Story {
    /// "And then?", "What happened next?", "Go on.", "What else?": the next part.
    Next,
    /// A different legend from the one already being told.
    Another,
    /// "What was the first thing?"
    First,
    /// "What was the last thing?"
    Last,
    /// "Who was that?", "Who was it with?"
    Who,
    /// "Why did you do that?": the reason of what the story says was done. The bare "Why?" stays `Form::Why`.
    Why,
    /// "When was that?"
    When,
    /// "Where was that?"
    Where,
    /// "Start again.", "Tell me from the beginning.": the story from its first part.
    Again,
    /// "That's enough.", "You can stop there.": no more of the story. A bare "Enough." or "Stop." is not this.
    Stop,
    /// "Tell me about the axe.": the part of the story about a thing. "What about the axe?" stays a topic question.
    About(Concept),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Detail { Name, Age, Profession, Occupation }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Alias { Detail(Detail), PreviousAnswer, Thanks, Tired, Help, Clock, Calendar }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Condition { General, Feeling, Well, Better }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route { Location, Bearing, Near, FromHome, Distance, Duration, Continue }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kin { Spouse, Partner, Children, FamilyNear, Residence, Housemates }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Work {
    Others, Crop, At(Concept), Own(Concept), Owner(Concept), Manager(Concept),
    ManagerHere { addressed: bool }, Supervisor,
    Hours { place: Option<Concept>, when: Hours }, Open(Option<Concept>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hours { Now, Night, Opening, Closing }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Residence { Where, Here, There }

impl Work {
    pub fn site(self) -> Option<Concept> {
        match self {
            Self::At(c) | Self::Own(c) if c != Concept::Place => Some(c),
            Self::Owner(c) | Self::Manager(c) => Some(c),
            Self::Hours { place, .. } | Self::Open(place) => place,
            _ => None,
        }
    }

    /// Replace the place in an earlier question, retaining its other arguments.
    pub fn about(self, place: Concept) -> Option<Self> {
        Some(match self {
            Self::At(_) => Self::At(place),
            Self::Own(_) => Self::Own(place),
            Self::Owner(_) => Self::Owner(place),
            Self::Manager(_) => Self::Manager(place),
            Self::Hours { when, .. } => Self::Hours { when, place: Some(place) },
            Self::Open(_) => Self::Open(Some(place)),
            _ => return None,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Notice { News, More, Today, OtherHelp, Jobs, NeedWork, Hiring, HiringHere }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Personal { Help, Need(Option<Concept>), Purpose, Newcomer, Glad }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Payment { Withdraw, Credit, Later, CannotPay, Repay }

/// What the turn asks of the other participant. Missing nouns and counts
/// are constraints for the listener, never inferred by the chart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Goods {
    Price, CheckQuantity, Stock, Available, Request, Want, ForSale,
    Take { pair: bool }, Borrow { yours: bool }, ShortLoan, ReviseSum, Bid, OfferSale, BidAmount,
    /// "Would you buy my grain?": the same question as `Bid` about the listener as buyer, with the speaker's ownership said.
    BidOwned,
}
