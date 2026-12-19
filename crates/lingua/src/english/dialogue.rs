//! Context-sensitive dialogue forms. The caller supplies any conversational referents.

use super::{graph::{self, classes::{classify, Word}}, lexicon, token::tokenize, Act, Concept};
use crate::mcl::legend::{self, Class};
use crate::mcl::Aspect;
use grammar::{Grammar, Parse};
use std::sync::OnceLock;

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
    Acquaintance { name: String, when: super::Time },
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
    TakeSelected,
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
    DisputeMatter { event: super::Concept, listener: bool, name: Option<String> },
    /// "How can I get bread?", "How could you get flour?": the ways to come by goods. `mine` is true when the
    /// asker is the one who wants them, `possible` when the question says "could".
    Way { mine: bool, goods: Concept, possible: bool },
}

impl Form {
    /// The form depends on a prior turn, even when a listener has a guess
    /// for the missing argument. Do not start a new conversation with it.
    pub fn needs_context(&self) -> bool {
        matches!(self,
            Self::Topic(_) | Self::Nominal(_) | Self::Continue | Self::ReportAnswer |
            Self::Repeat | Self::Why | Self::Where | Self::WhyTrade(_) | Self::All | Self::Rephrase |
            Self::TakeSelected | Self::TakeSingle | Self::TakeCount(_) | Self::HighPrice | Self::CheckPrice(_) |
            Self::Route { destination: None, .. } | Self::Route { query: Route::Continue, .. } |
            Self::SiteHours(_) | Self::SiteOwner | Self::Residence(Residence::There) | Self::Goods { item: None, .. } |
            Self::Goods { action: Goods::CheckQuantity, .. } |
            Self::Notice(Notice::More | Notice::OtherHelp) | Self::LotBid { .. } |
            Self::Challenge { .. } | Self::Kin(Kin::Residence) | Self::Confirmation(_) | Self::Roles { .. } | Self::Story(_) | Self::Withdraw | Self::Held(_))
    }
}

/// What a question about a claim just talked of asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Held {
    /// "How do you know?"
    HowKnow,
    /// "Who says so?"
    WhoSays,
    /// "Does Tom say the same?"
    SameSay { name: String },
    /// "Who else knows?"
    WhoElse,
}

/// What a short question about a story asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Story {
    /// "And then?", "What happened next?", "Go on.", "What else?": the next part.
    Next,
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

impl Alias {
    pub fn surface(self) -> &'static str {
        match self {
            Self::Detail(detail) => detail.question(),
            Self::PreviousAnswer => "What did you say?",
            Self::Thanks => "Thank you.",
            Self::Tired => "Are you tired?",
            Self::Help => "Who needs help?",
            Self::Clock => "What time is it?",
            Self::Calendar => "What day is it?",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Condition { General, Feeling, Well, Better }

impl Detail {
    pub fn word(self) -> &'static str {
        match self {
            Self::Name => "name", Self::Age => "age",
            Self::Profession => "profession", Self::Occupation => "occupation",
        }
    }

    pub fn question(self) -> &'static str {
        match self {
            Self::Name => "What is your name?",
            Self::Age => "How old are you?",
            Self::Profession | Self::Occupation => "What is your profession?",
        }
    }
}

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
pub enum Hours { Now, Night, Opening }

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

/// The words supporting a move are kept with its interpretation. The parse
/// includes the named children, their token ranges and the chart penalty.
pub struct Candidate {
    pub form: Form,
    pub parse: Parse,
}

impl Candidate {
    pub fn name(&self) -> &str {
        &self.parse.tree.nodes[0].sym
    }
}

pub(super) fn grammar() -> &'static Grammar {
    static TURNS: OnceLock<Grammar> = OnceLock::new();
    TURNS.get_or_init(|| Grammar::compile(include_str!("../../../../languages/en/turns.txt"))
        .expect("checked English dialogue grammar"))
}

fn meaning(spec: &str, p: &Parse, words: &[Word]) -> Option<Form> {
    let t = &p.tree;
    let has = |role| t.find(role).is_some();
    let word = |role: &str| {
        let n = &t.nodes[t.find(role)?];
        (n.to == n.from + 1).then(|| words[n.from].text.as_str())
    };
    let noun = |role| {
        let (c, _) = lexicon::lookup(word(role)?).noun?;
        Some((c, legend::get(c.mcl())?.class))
    };
    let number = |role| {
        let raw = word(role)?;
        lexicon::number_word(raw).or_else(|| raw.parse().ok()).filter(|n| *n > 0)
    };
    let count = || number("count");
    let label = |role: &str| {
        let n = &t.nodes[t.find(role)?];
        let span = words.get(n.from..n.to)?;
        let label = span.iter().map(|w| w.orig.as_str()).collect::<Vec<_>>().join(" ");
        crate::mcl::good_name(&label).then_some(label)
    };
    Some(match spec {
        "day-account" => Form::DayAccount { yesterday: word("day")? == "yesterday" },
        "met-person" => Form::Acquaintance {
            name: label("patient")?,
            when: if has("today") { super::Time::Today } else if has("yesterday") { super::Time::Yesterday } else { super::Time::Earlier },
        },
        "named-hours" | "named-opens" | "named-owner" | "named-manager" => Form::NamedWork {
            label: label("label")?,
            query: match spec {
                "named-owner" => Work::Owner(Concept::Place),
                "named-manager" => Work::Manager(Concept::Place),
                _ => Work::Hours { place: Some(Concept::Place),
                    when: if spec == "named-opens" { Hours::Opening } else if has("night") { Hours::Night } else { Hours::Now } },
            },
        },
        "manager-here" | "manager-you" => Form::Work(Work::ManagerHere { addressed: spec == "manager-you" }),
        "supervisor" => Form::Work(Work::Supervisor),
        "detail" => Form::Detail(match word("detail")? {
            "age" => Detail::Age,
            "name" => Detail::Name,
            "occupation" => Detail::Occupation,
            "profession" => Detail::Profession,
            _ => return None,
        }),
        "ask-name" => Form::Alias(Alias::Detail(Detail::Name)),
        "ask-occupation" => Form::Alias(Alias::Detail(Detail::Profession)),
        "ask-previous-answer" => Form::Alias(Alias::PreviousAnswer),
        "give-thanks" => Form::Alias(Alias::Thanks),
        "ask-tired" => Form::Alias(Alias::Tired),
        "ask-who-needs-help" => Form::Alias(Alias::Help),
        "ask-clock" => Form::Alias(Alias::Clock),
        "ask-calendar" => Form::Alias(Alias::Calendar),
        "yes" | "no" => Form::Confirmation(spec == "yes"),
        "nominal" => {
            let (item, Class::Place | Class::Thing | Class::Material | Class::Animal) = noun("item")? else { return None };
            Form::Nominal(item)
        }
        "greet" => Form::Courtesy(Act::Greet),
        "farewell" => Form::Courtesy(Act::Farewell),
        "thank" => Form::Courtesy(Act::Thank),
        "past-ask" | "past-give" | "past-pay" | "past-meeting" | "past-loan" => {
            let event = match spec {
                "past-ask" => Concept::Ask,
                "past-give" => Concept::Give,
                "past-pay" => Concept::Pay,
                "past-loan" => Concept::Lend,
                _ => Concept::Meet,
            };
            let item = if has("item") { Some(noun("item")?.0) } else { None };
            Form::Memory { event, item }
        }
        "said" => Form::ReportAnswer,
        "repeat" => Form::Repeat,
        "knowledge" => Form::Knowledge(noun("item")?.0),
        "condition" => {
            let query = if has("comparison") { Condition::Better }
                else if !has("state") { Condition::General }
                else if word("state")? == "well" { Condition::Well }
                else { Condition::Feeling };
            Form::Condition { query, today: has("time") }
        }
        "meal" => Form::Meal(if has("site") {
            let (place, Class::Place) = noun("place")? else { return None };
            if !matches!(place, Concept::Inn | Concept::Shop) { return None; }
            Some(place)
        } else { None }),
        "sleep-tonight" => Form::SleepTonight,
        "wares" => Form::Wares,
        "counter" => Form::Counter(count()?),
        "check-price" => Form::CheckPrice(count()?),
        "give-coins" => Form::GiveCoins(count()?),
        "lot-bid" => Form::LotBid { qty: count()?, coins: number("sum")? },
        "bring-lot" => Form::BringLot,
        "can-pay-later" => Form::CanPayLater(number("sum")?),
        "refuse-item" => {
            let (item, Class::Thing | Class::Material | Class::Animal) = noun("item")? else { return None };
            Form::Decline { item, today: has("time") }
        }
        "take-single" => Form::TakeSingle,
        "take-count" => Form::TakeCount(count()?),
        "take-selected" => Form::TakeSelected,
        "take-named" => {
            let (item, Class::Thing | Class::Material | Class::Animal) = noun("item")? else { return None };
            let count = if has("pair") { Some(2) } else if has("count") { Some(count()?) } else { None };
            Form::TakeNamed { item, count }
        }
        "high-price" => Form::HighPrice,
        "trade" => Form::Trade { barter: word("action")? == "barter" },
        "challenge" => Form::Challenge {
            why: has("reason"),
            past: has("past") || has("earlier") || has("done"),
            aspect: if has("habit") { Some(Aspect::Habit) }
                else if has("ongoing") || has("earlier") { Some(Aspect::Ongoing) }
                else if has("done") { Some(Aspect::Done) } else { None },
        },
        "why" => Form::Why,
        "closeness" => Form::Closeness { name: label("name")? },
        "waiting" => Form::Waiting { name: if has("name") { Some(label("name")?) } else { None } },
        "withdraw-said" => Form::Withdraw,
        "held-how" => Form::Held(Held::HowKnow),
        "held-who" => Form::Held(Held::WhoSays),
        "held-same" => Form::Held(Held::SameSay { name: label("name")? }),
        "held-else" => Form::Held(Held::WhoElse),
        "dispute-matter" => {
            // the verb must be one whose view is of the family Conflict (fight, attack, quarrel, argue)
            let table = super::families::families();
            let verb = word("v")?;
            let view = super::morph::analyse(verb).into_iter().find_map(|r| {
                (r.cat == super::morph::Cat::Verb).then(|| table.view_of(r.lemma)).flatten().filter(|v| table.family_name(*v) == "Conflict")
            })?;
            let who = word("who").unwrap_or("");
            Form::DisputeMatter {
                event: crate::concepts::from_mcl(table.concept(view))?,
                listener: who == "you",
                name: if has("name") { Some(label("name")?) } else { None },
            }
        }
        "why-left" => Form::WhyLeft,
        "way" => {
            let (goods, Class::Thing | Class::Material | Class::Animal) = noun("item")? else { return None };
            Form::Way { mine: word("who")? == "i", goods, possible: word("modal")? == "could" }
        }
        "story-next" => Form::Story(Story::Next),
        "story-first" => Form::Story(Story::First),
        "story-last" => Form::Story(Story::Last),
        "story-who" => Form::Story(Story::Who),
        "story-why" => Form::Story(Story::Why),
        "story-when" => Form::Story(Story::When),
        "story-where" => Form::Story(Story::Where),
        "story-again" => Form::Story(Story::Again),
        "story-stop" => Form::Story(Story::Stop),
        "story-about" => Form::Story(Story::About(noun("item")?.0)),
        "where" => Form::Where,
        "referral" => {
            let (c, Class::Trade) = noun("trade")? else { return None };
            Form::WhyTrade(c)
        }
        "topic" => {
            match noun("topic")? {
                (c, Class::Thing | Class::Material | Class::Animal) => Form::Topic(c),
                (c, Class::Place) => Form::Route { query: Route::Continue, destination: Some(c) },
                (c, Class::Trade) => Form::TradeRole(c),
                _ => return None,
            }
        }
        "location" | "bearing" | "near" | "near-home" | "distance" | "duration" => {
            let query = match spec {
                "location" => Route::Location,
                "bearing" => Route::Bearing,
                "near" => Route::Near,
                "near-home" => Route::FromHome,
                "distance" => Route::Distance,
                _ => Route::Duration,
            };
            let destination = if has("place") {
                let (c, Class::Place) = noun("place")? else { return None };
                Some(c)
            } else { None };
            Form::Route { query, destination }
        }
        "spouse" => Form::Kin(Kin::Spouse),
        "partner" => Form::Kin(Kin::Partner),
        "children" => Form::Kin(Kin::Children),
        "family-near" => Form::Kin(Kin::FamilyNear),
        "residence" => Form::Kin(Kin::Residence),
        "housemates" => Form::Kin(Kin::Housemates),
        "crop" => Form::Work(Work::Crop),
        "coworkers" => Form::Work(Work::Others),
        "open-up" => Form::Work(Work::Open(None)),
        "hours-there" => Form::SiteHours(if has("night") { Hours::Night } else { Hours::Now }),
        "opens-when" if has("pronoun") => Form::SiteHours(Hours::Opening),
        "owner" if has("pronoun") => Form::SiteOwner,
        "hours" | "opens-when" | "start-of-work" | "manager" | "own-place" | "owner" | "work-at" => {
            let place = if has("place") {
                let (c, Class::Place) = noun("place")? else { return None };
                Some(c)
            } else { None };
            Form::Work(match spec {
                "manager" => Work::Manager(place?),
                "owner" => Work::Owner(place?),
                "own-place" => Work::Own(place.unwrap_or(Concept::Place)),
                "work-at" => Work::At(place?),
                "opens-when" | "start-of-work" => Work::Hours { place, when: Hours::Opening },
                _ => Work::Hours { place, when: if has("night") { Hours::Night } else { Hours::Now } },
            })
        }
        "all" => Form::All,
        "rephrase" => Form::Rephrase,
        "withdraw" => Form::Payment(Payment::Withdraw),
        "credit" => Form::Payment(if word("time")? == "later" { Payment::Later } else { Payment::Credit }),
        "cannot-pay" => Form::Payment(Payment::CannotPay),
        "repay" => Form::Payment(Payment::Repay),
        "news" => Form::Notice(Notice::News),
        "more-news" => Form::Notice(Notice::More),
        "today" => Form::Notice(Notice::Today),
        "other-needs" => Form::Notice(Notice::OtherHelp),
        "jobs" => Form::Notice(Notice::Jobs),
        "need-work" => Form::Notice(Notice::NeedWork),
        "hiring" => Form::Notice(Notice::Hiring),
        "hiring-here" => Form::Notice(Notice::HiringHere),
        "continue" => Form::Continue,
        "roles-listener" | "roles-speaker" => Form::Roles { agent_is_listener: spec == "roles-listener" },
        "daypart" => Form::Daypart(noun("part")?.0),
        "origin" => Form::Origin,
        "home" => Form::Residence(Residence::Where),
        "live-at" => Form::Residence(match word("place")? {
            "here" => Residence::Here,
            "there" => Residence::There,
            _ => return None,
        }),
        "newcomer" => Form::Personal(Personal::Newcomer),
        "glad" => Form::Personal(Personal::Glad),
        "help" => Form::Personal(Personal::Help),
        "need" => Form::Personal(Personal::Need(None)),
        "need-item" => {
            let (item, Class::Thing | Class::Material) = noun("item")? else { return None };
            if item == Concept::Help { Form::Personal(Personal::Help) }
            else { Form::Personal(Personal::Need(Some(item))) }
        }
        "purpose" => Form::Personal(Personal::Purpose),
        "ask-local-seller" => {
            let goods = &t.nodes[t.find("goods")?];
            let ware = words.get(goods.from..goods.to)?.iter().map(|w| w.text.clone()).collect();
            let completion = graph::fill_line("Who sells {goods}?", t, words)?;
            Form::LocalSeller { ware, completion }
        }
        _ => {
            let action = match spec {
                "price" => Goods::Price,
                "check-quantity" => Goods::CheckQuantity,
                "stock" => Goods::Stock,
                "available" => Goods::Available,
                "request" => Goods::Request,
                "want" => Goods::Want,
                "for-sale" => Goods::ForSale,
                "take-plural" => Goods::Take { pair: words[t.nodes[t.find("scope")?].from].text == "both" },
                "borrow" => Goods::Borrow { yours: has("owner") },
                "short-loan" => Goods::ShortLoan,
                "revise-sum" => Goods::ReviseSum,
                "bid" => Goods::Bid,
                "bid-owned" => Goods::BidOwned,
                "offer-sale" => Goods::OfferSale,
                "bid-amount" => Goods::BidAmount,
                _ => return None,
            };
            let item = if has("item") {
                let (c, Class::Thing | Class::Material | Class::Animal) = noun("item")? else { return None };
                Some(c)
            } else { None };
            let count = if has("count") { Some(count()?) } else { None };
            Form::Goods { action, item, count }
        }
    })
}

/// Parse a whole addressed turn. A quoted or coordinated sentence cannot
/// masquerade as an invitation or commitment when punctuation is discarded.
pub fn candidates(text: &str) -> Vec<Candidate> {
    let text = text.trim();
    let unfinished = text.strip_suffix("...").or_else(|| text.strip_suffix('…'));
    let line = unfinished.unwrap_or(text);
    let words = classify(line);
    if words.len() > graph::MAX_WORDS + 1 || !single_turn(line, &words) {
        return Vec::new();
    }
    candidates_of(&words, unfinished.is_some())
}

pub(super) fn candidates_of(words: &[Word], unfinished: bool) -> Vec<Candidate> {
    let g = grammar();
    candidates_from_parses(g, words, g.parse(&graph::tokens(g, words)).parses, unfinished)
}

pub(super) fn child_candidates(words: &[Word]) -> Option<Vec<Candidate>> {
    let g = grammar();
    let alternatives = g.parse_alternatives(&graph::tokens(g, words));
    (!alternatives.incomplete).then(|| candidates_from_parses(g, words, alternatives.parses, false))
}

fn candidates_from_parses(g: &Grammar, words: &[Word], parses: Vec<Parse>, unfinished: bool) -> Vec<Candidate> {
    parses.into_iter().filter_map(|parse| {
        let spec = &g.constructions()[parse.construction].means;
        if unfinished && spec != "rephrase" { return None; }
        let form = meaning(spec, &parse, words)?;
        Some(Candidate { form, parse })
    }).collect()
}

pub(super) fn single_turn(text: &str, words: &[Word]) -> bool {
    let mut end = 0;
    for w in words {
        let (s, e) = w.span;
        // Expanded contractions share a source span.
        if s >= end && !text[end..s].chars().all(|c| c.is_whitespace() || c == ',') {
            return false;
        }
        end = e;
    }
    text[end..].chars().all(char::is_whitespace)
}

pub fn construction(text: &str) -> Option<Form> {
    choose(candidates(text)).map(|c| c.form)
}

/// One unknown word, precisely at a predicted slot. Reparse each possible
/// extension so a word expected by a different path cannot license a repair.
pub fn suggest(text: &str, span: (usize, usize)) -> Option<Detail> {
    let words = classify(text);
    let [prefix @ .., w, end] = words.as_slice() else { return None };
    if w.span != span || !graph::classes::has(end, "END") || words.len() > graph::MAX_WORDS + 1
        || !single_turn(text, &words) { return None; }
    let g = grammar();
    let chart = g.parse(&graph::tokens(g, prefix));
    if chart.furthest != prefix.len() || !chart.open.iter().any(|o| o.label.as_deref() == Some("detail")) {
        return None;
    }
    let mut found = None;
    for symbol in chart.expected {
        let Some(word) = symbol.strip_prefix('"').and_then(|s| s.strip_suffix('"')) else { continue };
        if !graph::near(&w.text, word) { continue; }
        let fixed = format!("{}{word}{}", text.get(..span.0)?, text.get(span.1..)?);
        if let Some(Form::Detail(d)) = construction(&fixed) {
            if found.replace(d).is_some() { return None; }
        }
    }
    found
}

/// Equivalent paths in an optional subgraph agree. File order cannot
/// turn equally supported but incompatible readings into a commitment.
pub fn choose(candidates: Vec<Candidate>) -> Option<Candidate> {
    let mut candidates = candidates.into_iter();
    let best = candidates.next()?;
    let tie = candidates.take_while(|c| c.parse.penalty == best.parse.penalty).any(|c| c.form != best.form);
    (!tie).then_some(best)
}

/// Open paths after a prefix. A partial construction is never a full reading.
pub fn expect(prefix: &str) -> Vec<String> {
    let mut words = classify(prefix);
    if words.last().is_some_and(|w| w.text.is_empty()) { words.pop(); }
    if words.is_empty() || words.len() > graph::MAX_WORDS || !single_turn(prefix, &words) {
        return Vec::new();
    }
    let g = grammar();
    let chart = g.parse(&graph::tokens(g, &words));
    if chart.furthest != words.len() { return Vec::new(); }
    let mut slots: Vec<_> = chart.open.iter().map(|o| {
        let name = &g.constructions()[o.construction].name;
        match &o.label {
            Some(role) => format!("{name}.{role}={}", o.slot_sym),
            None => format!("{name}={}", o.slot_sym),
        }
    }).collect();
    slots.sort_unstable();
    slots.dedup();
    slots
}

/// Whether a past question is about the speaker's own earlier act of asking.
/// This recognises a shape for which a more precise reader may still abstain.
pub fn personal_ask(text: &str) -> bool {
    let text = text.trim();
    let body = text.strip_suffix('?').unwrap_or(text);
    if !body.chars().all(|c| c.is_alphanumeric() || c.is_whitespace() || matches!(c, '\'' | '’' | '-' | ':')) {
        return false;
    }
    let tokens = tokenize(body);
    let words: Vec<_> = tokens.iter().map(|tok| tok.t.as_str()).collect();
    let tail = match words.as_slice() {
        ["what" | "when", "did", "i", "ask", tail @ ..]
        | ["what" | "when", "did", "i", "last", "ask", tail @ ..]
        | ["what" | "when", "have", "i", "asked", tail @ ..]
        | ["did", "i", "ask", tail @ ..]
        | ["did", "i", "last", "ask", tail @ ..]
        | ["have", "i", "asked", tail @ ..] => tail,
        _ => return false,
    };
    // This guard only prevents an unresolved question becoming a request.
    // Leave coordinated questions and reported clauses to their own reader.
    !tail.iter().any(|w| matches!(*w, "but" | "if" | "whether" | "did" | "do" | "does" | "was" | "were" | "is" | "are"))
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn personal_detail_aliases_select_the_typed_question() {
        for (text, detail) in [
            ("Profession?", Detail::Profession),
            ("Is that your real name?", Detail::Name),
            ("What do you do there?", Detail::Profession),
            ("Is that your trade?", Detail::Profession),
            ("Actually what do you do?", Detail::Profession),
            ("And your name?", Detail::Name),
            ("Your name?", Detail::Name),
        ] {
            assert_eq!(construction(text), Some(Form::Alias(Alias::Detail(detail))), "{text}");
        }
    }

    #[test]
    fn a_name_fragment_asks_the_listener_only_as_a_complete_question() {
        for text in [
            "My name?",
            "Your name.",
            "Your name is Rowan.",
            "Your name or your job?",
            "If I ask your name, will you tell me?",
        ] {
            assert!(!candidates(text).iter().any(|candidate| candidate.name() == "another-name"), "{text}");
        }
    }

    #[test]
    fn each_turn_example_has_its_declared_graph_and_no_empty_semantics() {
        for row in grammar().constructions() {
            assert!(!row.examples.is_empty(), "{}", row.name);
            for text in &row.examples {
                assert!(candidates(text).iter().any(|c| c.name() == row.name), "{}: {text}", row.name);
            }
        }
    }

    #[test]
    fn a_repair_must_follow_the_actual_prefix_and_end_at_the_gap() {
        for (text, detail) in [("What is your proffession?", Detail::Profession),
            ("What is your naem?", Detail::Name), ("What is your ocupation?", Detail::Occupation)] {
            assert_eq!(suggest(text, (13, text.len() - 1)), Some(detail));
        }
        for text in ["What is your caat?", "What is your namme today?", "What is your naymme?",
            "What is your proffession? Yes!", "What is your 'proffession'?", "What is your proffession..."] {
            assert_eq!(suggest(text, (13, text.len() - 1)), None);
        }
        assert_eq!(suggest("I want breaad.", (7, 13)), None);
        assert_eq!(construction("The inn."), Some(Form::Nominal(Concept::Inn)));
        assert_eq!(construction("Bread."), Some(Form::Nominal(Concept::Bread)));
    }

    #[test]
    fn scoped_amounts_and_goods_are_not_defaulted() {
        assert_eq!(construction("How much for six?"), Some(Form::Goods { action: Goods::Price, item: None, count: Some(6) }));
        assert_eq!(construction("How many hammers have you got?"), Some(Form::Goods {
            action: Goods::Stock, item: Some(Concept::Hammer), count: None }));
        assert_eq!(construction("How much for zero?"), None);
        assert_eq!(construction("I'll take them tomorrow."), None);
        assert_eq!(construction("I won't take both."), None);
        assert_eq!(construction("He said, 'I'll take both.'"), None);
    }

    #[test]
    fn invitations_leave_the_trade_unspecified() {
        for text in [
            "Do you want to trade?", "Barter?", "Would you like to barter with me?",
            "Can we trade?", "Let’s trade.", "Trade?", "Shall we barter", "Could I trade with you?",
        ] {
            assert_eq!(construction(text), Some(Form::Trade { barter: text.to_ascii_lowercase().contains("barter") }), "{text}");
        }
    }

    #[test]
    fn challenges_keep_the_question_and_time() {
        for (text, why, past, aspect) in [
            ("Did you lie to me?", false, true, None), ("Are you lying?", false, false, Some(Aspect::Ongoing)),
            ("Why do you lie?", true, false, Some(Aspect::Habit)), ("Why did you lie to me?", true, true, None),
            ("Why were you lying?", true, true, Some(Aspect::Ongoing)), ("Have you lied?", false, true, Some(Aspect::Done)),
        ] {
            assert_eq!(construction(text), Some(Form::Challenge { why, past, aspect }), "{text}");
        }
    }

    #[test]
    fn reads_short_trade_labels_quantifiers_and_incomplete_rephrasing() {
        for (text, form) in [
            ("Why clerk?", Form::WhyTrade(Concept::Clerk)),
            ("Why?", Form::Why), ("And wood?", Form::Topic(Concept::Wood)),
            ("How about the bread?", Form::Topic(Concept::Bread)),
            ("Why the smith?", Form::WhyTrade(Concept::Smith)),
            ("Why warden?", Form::WhyTrade(Concept::Guard)),
            ("Why merchant?", Form::WhyTrade(Concept::Trader)),
            ("Every single one.", Form::All), ("All of them.", Form::All),
            ("I mean that...", Form::Rephrase), ("I mean…", Form::Rephrase),
        ] {
            assert_eq!(construction(text), Some(form), "{text}");
        }
    }

    #[test]
    fn finds_only_questions_about_the_speakers_own_past_act_of_asking() {
        for text in [
            "Did I ask about bread?", "Did I ask the smith about bread?",
            "What did I ask Wina about?", "When have I asked you about bread?",
            "What did I last ask you?",
            "Did I ask Wina about bread and wood?", "Did I ask Wina about bread at 9?",
        ] {
            assert!(personal_ask(text), "{text}");
        }
        for text in [
            "Did you ask about bread?", "Did I buy bread?", "Can I ask you about bread?",
            "Did I ask you about bread? Is it stale?", "Did I ask you and did you answer?",
            "“Did I ask you about bread?”", "Did I ask whether bread is fresh?",
        ] {
            assert!(!personal_ask(text), "{text}");
        }
    }

    #[test]
    fn leaves_unrelated_and_more_specific_turns_to_the_general_reader() {
        for text in [
            "Can we trade bread for wood?", "Trade with me for an axe.", "Would she like to trade?",
            "Can you barter with him?", "Don't trade.", "Trade? Go on.", "\"Trade?\"", "“Trade”?",
            "Did you lie to him?", "Did you not lie to me?", "Why did she lie?", "You lied to me.",
            "Why did you lie about bread?", "Why bread?", "Why the man?", "Why the smith and the clerk?",
            "I mean that bread is stale.", "All of them are stale.", "I mean that? Trade?", "All.", "Every one.",
        ] {
            assert_eq!(construction(text), None, "{text}");
        }
    }
}
