//! Lead-ins of a line said by one who remembers (packet OB): what a resident puts before or in place
//! of a line when it knows the other from an earlier talk. The message of the line is never changed;
//! the lead-in is a sentence of its own or a short opener, and a line read back from it carries the
//! same act and content as the line without it (tested below). No state, no clock, no chance.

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

fn lower_first(s: &str) -> String {
    // Only a word that is capital for starting the sentence; a name stays as it is.
    const PLAIN: [&str; 32] = ["The", "A", "An", "This", "That", "There", "It", "He", "She", "We", "They", "You", "No", "Yes", "Not", "Nobody", "Nothing", "Sorry", "Well", "Head", "Here", "Some", "My", "Your", "Our", "His", "Her", "Their", "Many", "Good", "Hello", "Hi"];
    let first = s.split(|c: char| !c.is_alphabetic()).next().unwrap_or("");
    let mut cs = s.chars();
    match cs.next() {
        Some(a) if PLAIN.contains(&first) => a.to_lowercase().chain(cs).collect(),
        _ => s.to_string(),
    }
}

/// `text`, a question's answer, with the lead-in of an earlier asking. `v` picks the wording (`v % n`, n the
/// wordings of `how`); wording 0 is the first wording of each state. Every wording reads back as the line.
pub fn asked_before(how: Asked, text: &str, v: u8) -> String {
    match how {
        Asked::AsSaid => match v % 3 {
            0 => format!("As I said, {}", lower_first(text)),
            1 => format!("As I told you, {}", lower_first(text)),
            _ => format!("I told you already: {}", lower_first(text)),
        },
        Asked::LikeSaid => match v % 2 {
            0 => format!("Like I said, {}", lower_first(text)),
            _ => format!("As you heard, {}", lower_first(text)),
        },
        Asked::Yesterday => match v % 2 {
            0 => format!("You asked me that yesterday. {text}"),
            _ => format!("You asked the same yesterday. {text}"),
        },
        Asked::Before => match v % 2 {
            0 => format!("You asked me that the other day. {text}"),
            _ => format!("You asked me that before. {text}"),
        },
    }
}

/// Report a past answer without presenting it as a new assertion or offer.
pub fn report_plan(answer: &crate::mcl::Message) -> Option<super::SpeechPlan> {
    super::response::report(answer)
}

pub fn reported_answer(words: &str) -> String {
    format!("I said, \"{words}\"")
}

/// A greeting from one who has met the other before. `v` picks the wording (`v % n`); wording 0 is the first
/// wording of each state. Every wording reads back as a greeting.
pub fn greeting_known(how: Known, name: Option<&str>, v: u8) -> String {
    let who = name.map(|n| format!(", {n}")).unwrap_or_default();
    match how {
        Known::Again => ["You again.", "Hello again.", "Back already?"][usize::from(v % 3)].to_string(),
        Known::Soon => ["Back so soon?", "Hello again.", "So we meet again."][usize::from(v % 3)].to_string(),
        Known::Warm => match v % 3 {
            0 => format!("Good to see you again{who}."),
            1 => format!("Welcome back{who}."),
            _ => format!("Nice to see you again{who}."),
        },
    }
}

/// A promise recalled from the line the composer words for it ("I will bring bread."): "You said you would bring
/// bread." when the other made it, "I said I would bring bread." when this speaker did.
pub fn promise_recalled(by_other: bool, promise: &str) -> Option<String> {
    let rest = promise.strip_prefix("I will ")?;
    Some(if by_other { format!("You said you would {rest}") } else { format!("I said I would {rest}") })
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

/// The line that ends a talk, with its reason.
pub fn leaving(why: Leaving) -> &'static str {
    match why {
        Leaving::Work => "I should get back to work.",
        Leaving::Hunger => "I must get something to eat.",
        Leaving::Late => "It is late. I must be going.",
        Leaving::Grudge => "I have nothing more to say to you.",
        Leaving::Bored => "Excuse me, I have other things to do.",
        Leaving::Busy => "I am busy right now.",
    }
}

/// A question of the resident left unanswered: first a prompt, then a closing.
pub fn prompt() -> &'static str {
    "Well?"
}

/// The closing of a question that stays unanswered.
pub fn closing() -> &'static str {
    "Never mind."
}

/// Short responses whose subject is the exchange itself. The speaker selects
/// one from what was heard and what they meant to say.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Range { Here, Near, Walk, Far }

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Response {
    Well { query: super::dialogue::Condition, same: bool },
    StockReason(super::Concept),
    NoWares { explain: bool },
    NoNeeds,
    /// Asked to buy, with no goods named: no, and no reason.
    NotBuying,
    /// Asked to buy, with no goods named: what is offered?
    AskGoods,
    /// What the one asked sells lies at a place they are not in, or (`mine` false) they sell nothing there.
    GoodsAt { site: String, id: u32, mine: bool },
    WhichReason,
    Wares { items: Vec<super::Concept>, invitation: bool },
    Bid { item: super::Concept, qty: Option<u32>, coins: u32 },
    DeclineDelivery(super::Concept),
    AwaitDelivery,
    NoBid { item: super::Concept, question: super::Act, lot: bool },
    NoPrice(super::Concept),
    SoldOut(super::Concept),
    LastPrice { coins: u32, counter: bool },
    CheckWord(super::dialogue::Detail),
    WhichPeople,
    AbsentKin(super::Concept),
    WhichPlace,
    UnknownPlace(super::Concept),
    Housemates(Vec<String>),
    Relatives { subject: super::Concept, homes: Vec<(String, u32)> },
    FamilyNear(Range),
    Spouse(String),
    Crop { farmer: bool },
    Workplace { site: String, matches: bool },
    WorkHere { site: String, here: bool, other: Option<super::Concept> },
    UnknownOwner(super::Concept),
    CannotOpen(super::Concept),
    Residence { home: u32, name: String, asked: Option<u32> },
    Schedule { site: String, id: u32, opens: u8, closes: u8, when: super::dialogue::Hours,
        daypart: Option<super::Concept>, open: bool, request: bool },
    KeepShop(String),
    UnknownManager { supervisor: bool },
    OtherWorker(Option<String>),
    UnknownHours(super::Concept),
    AwayFromWork,
    Route { query: super::dialogue::Route, destination: super::Concept, id: u32, name: String, dx: i32, dy: i32, range: Range },
    WhichItem,
    CashOnly,
    ComeBack,
    NoLoan,
    Agreed,
    Welcome,
    Appreciate,
    NoMoreNews,
    /// Nothing is owed between the two who talk: by the speaker (`mine`), or by the one who asked.
    NothingOwed { mine: bool },
    /// Whether the speaker trusts the one named.
    Trusts { name: String, yes: bool },
    /// What the speaker waits for from the one it talks to: an answer, or what was promised.
    AwaitsAnswer,
    AwaitsPromise,
    /// Nobody is waited for.
    AwaitsNobody,
    /// No need to go yet.
    StaysYet,
    /// The speaker saw it or took part in it.
    WasThere,
    /// What a dispute was about: a thing, or somebody.
    Matter(super::Concept),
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
    ToolUse(super::Concept),
    Unfamiliar,
    NotCarrying,
    NoCoinLoans,
    QuoteSize { requested: u32, actual: u32 },
    Suggestion(super::Concept),
    WhichTrade(super::Concept),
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
    /// A word was taught as a kind of a known thing (docs/lingua.md#contracts-of-reading): taken in.
    Learnt,
    /// A line of a new form is asked about by the line it could mean: "Do you mean, do I want a drink?".
    Means(String),
    /// The guess about a new form was refused.
    NoFollow,
    /// What was told is too unlikely to be taken in (`town::plausible`): "I doubt it.".
    Doubtful,
    /// Nothing held that others said of the player (`town::answers::people`): "Nobody says much about you.".
    NobodySays,
}

fn directions(query: super::dialogue::Route, place: super::Concept, name: &str, dx: i32, dy: i32, range: Range) -> String {
    use super::dialogue::Route;
    let subject = if place == super::Concept::Well || name.is_empty() {
        format!("The {}", noun(place))
    } else {
        name.to_owned()
    };
    if range == Range::Here {
        return match query {
            Route::Distance | Route::Duration => "There's no walk. You're already here.".into(),
            Route::Bearing => format!("You're already at the {}.", noun(place)),
            _ => format!("{subject} is right here."),
        };
    }
    // The map's y axis increases to the south. Avoid a diagonal
    // instruction for a door only a step off the main axis.
    let vertical = if dy.abs() * 2 < dx.abs() || dy == 0 { "" } else if dy < 0 { "north" } else { "south" };
    let horizontal = if dx.abs() * 2 < dy.abs() || dx == 0 { "" } else if dx < 0 { "west" } else { "east" };
    let bearing = format!("{vertical}{horizontal}");
    let distance = match range {
        Range::Here => "right here",
        Range::Near => "nearby",
        Range::Walk => "a short walk away",
        Range::Far => "quite far away",
    };
    match query {
        Route::FromHome => format!("{subject} is {distance}, {bearing} of my house."),
        Route::Location => format!("{subject} is {bearing} of here."),
        Route::Bearing => format!("Head {bearing} from here to the {}.", noun(place)),
        Route::Near => format!("{subject} is {distance}."),
        Route::Distance => format!("The {} is {distance}, to the {bearing}.", noun(place)),
        Route::Duration => match range {
            Range::Near => "It's only a few steps.".into(),
            Range::Walk => "It's a short walk.".into(),
            _ => "It's a long walk. I couldn't say how long.".into(),
        },
        Route::Continue => unreachable!("a continuation is bound before planning"),
    }
}

impl Response {
    pub fn words(self) -> String {
        match self {
            Self::CheckWord(d) => return format!("Did you mean my {}?", d.word()),
            Self::Well { query, same } => {
                use super::dialogue::Condition;
                match query {
                    Condition::Well => "Yes, I'm fine.",
                    Condition::Feeling if same => "Still feeling fine, thanks.",
                    Condition::Better if same => "About the same. I feel well.",
                    _ => "I feel fine, thanks.",
                }
            }
            Self::StockReason(c) => return format!("I haven't any {} to spare.", noun(c)),
            Self::NoWares { explain: false } => "I have nothing to sell right now.",
            Self::NoWares { explain: true } => "I haven't anything to spare.",
            Self::NoNeeds => "I don't need anything right now.",
            Self::NotBuying => "No, I'm not looking to buy anything right now.",
            Self::AskGoods => "What are you offering?",
            Self::GoodsAt { site, mine: true, .. } => return format!("What I sell is at {site}, not here."),
            Self::GoodsAt { site, mine: false, .. } => return format!("I don't sell anything at {site}."),
            Self::WhichReason => "What are you asking about?",
            Self::Wares { items, invitation } => {
                let mut goods: Vec<_> = items.into_iter().map(noun).collect();
                let last = goods.pop().unwrap_or("nothing");
                let list = if goods.is_empty() { last.into() } else { format!("{} and {last}", goods.join(", ")) };
                return if invitation { format!("I can sell you {list}.") } else { format!("I sell {list}.") };
            }
            Self::Bid { item, qty, coins } => {
                let goods = match qty {
                    None => noun(item).to_owned(),
                    Some(n) => format!("{n} {} of {}", if n == 1 { "measure" } else { "measures" }, noun(item)),
                };
                return format!("I'd pay {coins} {} for {goods}.", if coins == 1 { "coin" } else { "coins" });
            }
            Self::DeclineDelivery(item) => return format!("No need to bring me any {}.", noun(item)),
            Self::AwaitDelivery => "Come back when you have the goods.",
            Self::NoBid { item, question, lot } => {
                let good = noun(item);
                return match question {
                    super::Act::Offer => format!("Thanks, but I'm not looking to buy {good}."),
                    super::Act::AskWh(_) => format!("I can't offer you anything for {good}."),
                    _ if lot => format!("No, I'll pass on the {good} at that price."),
                    _ => format!("No, I'm not buying {good} right now."),
                };
            }
            Self::NoPrice(item) => return format!("I can't quote a price. I have no {}.", noun(item)),
            Self::SoldOut(item) => return format!("I've no {} for sale.", noun(item)),
            Self::LastPrice { coins, counter } => {
                let unit = if coins == 1 { "coin" } else { "coins" };
                return if counter { format!("No, I need {coins} {unit}.") } else { format!("{coins} {unit} is the lowest I can go.") };
            }
            Self::WhichPeople => "Who do you mean?",
            Self::AbsentKin(super::Concept::Child) => "Which children do you mean? I don't have any.",
            Self::AbsentKin(super::Concept::Spouse) => "Who do you mean? I'm not married.",
            Self::AbsentKin(_) => "Whose family do you mean? I don't have one.",
            Self::FamilyNear(Range::Here | Range::Near) => "Yes, I have family living close by.",
            Self::FamilyNear(Range::Walk) => "My nearest relative lives a short walk from here.",
            Self::FamilyNear(Range::Far) => "No, even my nearest relative lives quite far from here.",
            Self::Relatives { subject, homes } => {
                let group = match subject {
                    super::Concept::Spouse => "My spouse lives",
                    super::Concept::Child => "My children live",
                    _ => "My family lives",
                };
                let names: Vec<_> = homes.iter().map(|(name, _)| name.as_str()).collect();
                return format!("{group} at {}.", names.join(" and "));
            }
            Self::Spouse(name) => return format!("I'm married to {name}."),
            Self::Crop { farmer: true } => "I grow grain.",
            Self::Crop { farmer: false } => "I'm not a farmer.",
            Self::Workplace { site, matches } => return format!("{}, I work at {site}.", if matches { "Yes" } else { "No" }),
            Self::WorkHere { site, other: Some(other), .. } =>
                return format!("I work at {site}. I don't know who owns the {}.", noun(other)),
            Self::WorkHere { site, here: true, .. } => return format!("I work here at {site}. I can't say who owns it."),
            Self::WorkHere { site, here: false, .. } => return format!("I work at {site}. I don't know who owns this place."),
            Self::UnknownOwner(site) => return format!("I don't know who owns the {}.", noun(site)),
            Self::CannotOpen(site) => return format!("I can't open the {} for you.", noun(site)),
            Self::Residence { home, name, asked } => {
                let answer = match asked { None => "", Some(p) if p == home => "Yes, ", Some(_) => "No, " };
                return format!("{answer}I live at {name}.");
            }
            Self::Schedule { site, opens, closes, when, open, request, .. } => {
                use super::dialogue::Hours;
                return match (when, open, request) {
                    (Hours::Opening, _, _) => format!("{site} opens at {opens}:00."),
                    (Hours::Night, true, _) => format!("Yes, {site} is open at night until {closes}:00."),
                    (Hours::Night, false, _) => format!("No, {site} is shut at night. We close at {closes}:00."),
                    (_, true, true) => format!("{site} is already open."),
                    (_, false, true) => format!("I can't open up now. {site} opens at {opens}:00."),
                    (_, true, _) => format!("Yes, {site} is open."),
                    (_, false, _) => format!("No, {site} is closed."),
                };
            }
            Self::KeepShop(site) => return format!("I'm the shopkeeper at {site}."),
            Self::UnknownManager { supervisor: true } => "I can't say who my boss is.",
            Self::UnknownManager { supervisor: false } => "I don't know who runs this place.",
            Self::OtherWorker(Some(name)) => return format!("{name} is working here too."),
            Self::OtherWorker(None) => "I don't see anyone else working here.",
            Self::UnknownHours(site) => return format!("I don't know when the {} is open.", noun(site)),
            Self::AwayFromWork => "I'm away from work. I can't open up from here.",
            Self::WhichPlace => "Which place do you mean?",
            Self::UnknownPlace(place) => return format!("I don't know the way to the {}.", noun(place)),
            Self::Housemates(names) => match names.split_last() {
                None => "I live alone.",
                Some((last, [])) => return format!("I live with {last}."),
                Some((last, rest)) => return format!("I live with {} and {last}.", rest.join(", ")),
            },
            Self::Route { query, destination, name, dx, dy, range, .. } =>
                return directions(query, destination, &name, dx, dy, range),
            Self::WhichItem => "Which item do you mean?",
            Self::CashOnly => "You'll need to pay up front.",
            Self::ComeBack => "Come back when you can pay.",
            Self::NoLoan => "Even so, I won't lend you the coins.",
            Self::Agreed => "All right.",
            Self::Welcome => "Welcome to town.",
            Self::Appreciate => "Thank you.",
            Self::NoMoreNews => "I haven't heard any more news.",
            Self::NothingOwed { mine: true } => "I don't owe you anything.",
            Self::NothingOwed { mine: false } => "You don't owe me anything.",
            Self::Trusts { name, yes: true } => return format!("I trust {name}."),
            Self::Trusts { name, yes: false } => return format!("I don't trust {name}."),
            Self::AwaitsAnswer => "I'm waiting for your answer.",
            Self::AwaitsPromise => "I'm waiting for what you promised.",
            Self::AwaitsNobody => "I'm not waiting for anyone.",
            Self::StaysYet => "I don't have to go yet.",
            Self::WasThere => "I was there.",
            Self::Matter(c) => return format!("It was about the {}.", noun(c)),
            Self::MatterOf(name) => return format!("It was about {name}."),
            Self::WhenItComes => "We'll talk about it when it comes to that.",
            Self::NothingMade => "I haven't made anything today.",
            Self::NothingHeld => "I'm not carrying anything.",
            Self::NoReason => "I can't say why.",
            Self::NothingMore => "That's all I remember.",
            Self::NoNewsToday => "I haven't heard any news today.",
            Self::NoOtherHelp => "I haven't heard of any new trouble.",
            Self::NoJobs => "I don't know of any jobs right now.",
            Self::NoHiring => "I haven't heard of anyone hiring.",
            Self::NoJobHere => "I don't have a job for you right now.",
            Self::PriceCheck { coins, acceptable } => {
                let unit = if coins == 1 { "coin" } else { "coins" };
                return if acceptable { format!("Yes, I'll take {coins} {unit}.") }
                    else { format!("No, I'd need {coins} {unit}.") };
            }
            Self::NoHelpNeeded => "No, thank you. I'm managing.",
            Self::ToolUse(tool) => return format!("I use the {} for work.", noun(tool)),
            Self::Unfamiliar => "I don't trust you enough to lend it to you.",
            Self::NotCarrying => "I don't have it with me.",
            Self::NoCoinLoans => "I don't lend money.",
            Self::QuoteSize { requested, actual } => return format!("{}, that's for {}.",
                if requested == actual { "Yes" } else { "No" }, super::lexicon::say_number(actual)),
            Self::Suggestion(t) => return format!("I thought the {} might know.", noun(t)),
            Self::WhichTrade(t) => return format!("What do you mean about the {}?", noun(t)),
            Self::WhichClaim => "Which part of what I said do you mean?",
            Self::Deny { why: false, .. } => "No. I meant what I said.",
            Self::Deny { why: true, .. } => "I wasn't trying to mislead you.",
            Self::Decline => "I'd rather not discuss that.",
            Self::AllClaims => "All of it? Tell me what you think I got wrong.",
            Self::AllWords => "Then could you say the whole thing another way?",
            Self::WhichSet => "All of what?",
            Self::WhichQuestion => "Do you mean what you asked me before?",
            Self::Continue => "Go on. I'm listening.",
            Self::NoBarter => "I only take coins.",
            Self::NoStock => "I have nothing to barter.",
            Self::NoRecord => "I don't remember that.",
            Self::Later => "Another time, perhaps.",
            Self::Learnt => "I did not know that. I will remember it.",
            Self::Means(line) => {
                let mut chars = line.chars();
                let rest = chars.next().map_or(String::new(), |f| f.to_lowercase().collect::<String>() + chars.as_str());
                return format!("Do you mean, {rest}");
            }
            Self::NoFollow => "Then I don't follow.",
            Self::Doubtful => "I doubt it.",
            Self::NobodySays => "Nobody says much about you.",
        }.into()
    }

    pub fn act(&self) -> super::Act {
        use super::Act;
        match self {
            Self::CheckWord(_) | Self::WhichItem | Self::WhichPeople | Self::WhichPlace | Self::AbsentKin(_) => Act::Clarify,
            Self::WhichReason => Act::Clarify,
            Self::NoWares { .. } | Self::NoNeeds | Self::NotBuying | Self::GoodsAt { .. } => Act::Assert,
            Self::AskGoods => Act::AskWh(super::Wh::What),
            Self::Well { .. } => Act::Assert,
            Self::Bid { .. } => Act::Offer,
            Self::NoPrice(_) | Self::SoldOut(_) | Self::NoBid { .. } => Act::Assert,
            Self::Wares { .. } | Self::LastPrice { .. } | Self::StockReason(_) => Act::Assert,
            Self::UnknownPlace(_) | Self::Housemates(_) | Self::Route { .. } => Act::Assert,
            Self::Relatives { .. } | Self::FamilyNear(_) | Self::Spouse(_) | Self::Crop { .. } | Self::Workplace { .. } |
            Self::WorkHere { .. } | Self::KeepShop(_) | Self::UnknownManager { .. } | Self::OtherWorker(_) |
            Self::UnknownHours(_) | Self::AwayFromWork | Self::Schedule { .. } => Act::Assert,
            Self::UnknownOwner(_) | Self::Residence { .. } => Act::Assert,
            Self::CannotOpen(_) => Act::Refuse,
            Self::Welcome => Act::Greet,
            Self::Appreciate => Act::Thank,
            Self::Trusts { .. } | Self::AwaitsAnswer | Self::AwaitsPromise | Self::AwaitsNobody | Self::StaysYet | Self::WhenItComes |
            Self::WasThere | Self::Matter(_) | Self::MatterOf(_) |
            Self::NothingOwed { .. } | Self::NothingMade | Self::NothingHeld |
            Self::NoMoreNews | Self::NoReason | Self::NothingMore | Self::NoNewsToday | Self::NoOtherHelp | Self::NoJobs |
            Self::NoHiring | Self::NoJobHere | Self::PriceCheck { .. } | Self::NoHelpNeeded | Self::ToolUse(_) | Self::Unfamiliar |
            Self::NotCarrying | Self::NoCoinLoans => Act::Assert,
            Self::CashOnly | Self::NoLoan | Self::DeclineDelivery(_) => Act::Refuse,
            Self::Agreed => Act::Accept,
            Self::ComeBack | Self::AwaitDelivery | Self::QuoteSize { .. } => Act::Assert,
            Self::WhichTrade(_) | Self::WhichClaim | Self::AllClaims | Self::AllWords | Self::WhichSet | Self::WhichQuestion | Self::Continue => Act::Clarify,
            Self::Decline | Self::Later => Act::Refuse,
            Self::Suggestion(_) | Self::Deny { .. } | Self::NoRecord | Self::NoBarter | Self::NoStock => Act::Assert,
            Self::Learnt | Self::NoFollow | Self::Doubtful | Self::NobodySays => Act::Assert,
            Self::Means(_) => Act::Clarify,
        }
    }
}

/// A resident woken at night answers once, curtly.
pub fn woken() -> &'static str {
    "Go away, I'm sleeping."
}

pub fn parting(thanks: bool) -> &'static str {
    if thanks { "You're welcome." } else { "Goodbye." }
}

/// An afterthought: `rest` is a sentence the resident adds to its own answer.
pub fn afterthought(rest: &str) -> String {
    format!("Oh, and {}", lower_first(rest))
}

/// The noun of a thing, for "about the bread".
pub fn noun(c: crate::english::Concept) -> &'static str {
    crate::english::lexicon::noun_word(c, false)
}

/// A topic cut off by another line is returned to: the question again, led by what it was about.
pub fn returned(question: &str, topic: Option<crate::english::Concept>) -> String {
    let first = question.split(|c: char| !c.is_alphabetic()).next().unwrap_or("");
    let q = if ["Do", "Does", "Did", "Can", "Could", "Will", "Would", "What", "Where", "Who", "Which", "How", "When", "Why", "Is", "Are", "Have", "Shall", "Should"].contains(&first) { question[..1].to_lowercase() + &question[1..] } else { lower_first(question) };
    match topic {
        Some(c) => format!("Anyway, about the {}, {q}", noun(c)),
        None => format!("Anyway, {q}"),
    }
}

/// How sure a recall of an event is, as its wording takes it (docs/lingua.md and 19).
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

/// When something happened, as a memory of it says it: the day part when the memory is clear (`clarity` 50 or more),
/// coarser when it is not, and coarser the older it is. `now_day`/`now_minute` and `day`/`minute` are game days and
/// minutes of the day.
pub fn when_said(now_day: u32, now_minute: u16, day: u32, minute: u16, clarity: u8) -> &'static str {
    let clear = clarity >= 50;
    let part = |m: u16| match m / 60 {
        0..=4 => "night",
        5..=11 => "morning",
        12..=13 => "noon",
        14..=17 => "afternoon",
        _ => "evening",
    };
    match now_day.saturating_sub(day) {
        0 if now_minute.saturating_sub(minute) <= 30 => "a moment ago",
        0 if !clear => "earlier today",
        0 => match part(minute) {
            "morning" => "this morning",
            "noon" => "around noon",
            "afternoon" => "this afternoon",
            "evening" => "this evening",
            _ => "last night",
        },
        1 if !clear => "yesterday",
        1 => match part(minute) {
            "morning" => "yesterday morning",
            "noon" => "yesterday around noon",
            "afternoon" => "yesterday afternoon",
            "evening" => "yesterday evening",
            _ => "the night before last",
        },
        2 if clear => "two days ago",
        3 if clear => "three days ago",
        2..=6 => "the other day",
        7..=13 => "last week",
        _ => "a while ago",
    }
}

/// The first letter in capital.
fn capital(s: &str) -> String {
    let mut cs = s.chars();
    cs.next().map(|a| a.to_uppercase().chain(cs).collect()).unwrap_or_default()
}

/// The answer to a question whether something happened: "Yes, this morning.", then the detail as a sentence of
/// its own when there is one ("Yes, this morning. Two loaves for 4 coins.").
pub fn recalled(how: Recall, when: &str, detail: Option<&str>) -> String {
    let head = match how {
        Recall::Sure => format!("Yes, {when}."),
        Recall::Think => format!("I think so, {when}."),
        Recall::Unsure => return "Maybe. I'm not sure.".to_string(),
        Recall::No => return "No, I don't think so.".to_string(),
        Recall::Nothing => return "I don't remember that.".to_string(),
    };
    match detail {
        Some(d) if !d.is_empty() => format!("{head} {}", capital(d)),
        _ => head,
    }
}

/// The answer to "When did ...?": "This morning.", "I think it was yesterday.".
pub fn recalled_when(how: Recall, when: &str) -> String {
    match how {
        Recall::Sure => format!("{}.", capital(when)),
        Recall::Think => format!("I think it was {when}."),
        Recall::Unsure => "I'm not sure when.".to_string(),
        Recall::No | Recall::Nothing => "I don't remember.".to_string(),
    }
}

/// The answer to "Where did ...?": "At the well, this morning.", "I think it was at the well, yesterday.". `place` is said
/// as it stands in a sentence ("the well", "Market Square").
pub fn recalled_where(how: Recall, place: &str, when: &str) -> String {
    match how {
        Recall::Sure => format!("At {place}, {when}."),
        Recall::Think => format!("I think it was at {place}, {when}."),
        Recall::Unsure => "I'm not sure where.".to_string(),
        Recall::No | Recall::Nothing => "I don't remember.".to_string(),
    }
}

/// The answer to "Who ...?": "Alta Garr, this morning.", "Alta Garr and Kana Brantham, this morning.", "I think Alta
/// Garr, Kana Brantham and two others."; no one: "Nobody that I remember.". At most three names are said.
pub fn recalled_who(how: Recall, names: &[String], when: &str) -> String {
    if names.is_empty() || matches!(how, Recall::No | Recall::Nothing) {
        return "Nobody that I remember.".to_string();
    }
    if how == Recall::Unsure {
        return "I'm not sure who.".to_string();
    }
    let shown = &names[..names.len().min(3)];
    let rest = names.len() - shown.len();
    let mut list = match shown {
        [a] => a.clone(),
        [a, b] if rest == 0 => format!("{a} and {b}"),
        _ if rest == 0 => format!("{} and {}", shown[..shown.len() - 1].join(", "), shown[shown.len() - 1]),
        _ => shown.join(", "),
    };
    match rest {
        0 => {}
        1 => list.push_str(" and one other"),
        2 => list.push_str(" and two others"),
        _ => list.push_str(" and some others"),
    }
    let tail = if when.is_empty() { String::new() } else { format!(", {when}") };
    match how {
        Recall::Think => format!("I think {list}{tail}."),
        _ => format!("{}{tail}.", capital(&list)),
    }
}

/// The answer to a statement about a past both share ("You sold me bread yesterday."): "Yes, I remember.", "I think
/// so.", "Did I? I don't remember that.", "No, I don't think so.".
pub fn confirmed(how: Recall) -> &'static str {
    match how {
        Recall::Sure => "Yes, I remember.",
        Recall::Think => "I think so.",
        Recall::Unsure => "Maybe. I'm not sure.",
        Recall::No => "No, I don't think so.",
        Recall::Nothing => "Did I? I don't remember that.",
    }
}

/// How often something was seen, from the days it was seen on out of the days looked back over: "every day", "most
/// days", "now and then", "once before", "never".
pub fn frequency(days_seen: u32, days_span: u32) -> &'static str {
    match (days_seen, days_span.max(1)) {
        (0, _) => "never",
        (1, _) => "once before",
        (s, n) if s * 10 >= n * 9 => "every day",
        (s, n) if s * 2 > n => "most days",
        _ => "now and then",
    }
}

/// The answer to "How often do I come here?" or "Do I come here often?": "You come here every day.", "Yes, most days.",
/// "Now and then.", "This is the first time I've seen you here.".
pub fn often_said(yes_no: bool, days_seen: u32, days_span: u32) -> String {
    let f = frequency(days_seen, days_span);
    match (f, yes_no) {
        ("never", _) => "This is the first time I've seen you here.".to_string(),
        ("once before", true) => "Not often. Once before, I think.".to_string(),
        ("once before", false) => "Once before, I think.".to_string(),
        ("now and then", true) => "Now and then.".to_string(),
        (f, true) if f == "every day" || f == "most days" => format!("Yes, {f}."),
        (f, _) => format!("You come here {f}."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::english::say::{Np, Say};
    use crate::english::{Act, Concept, Engine, LanguageContext, LanguageEngine};

    /// The acts and events the reader's readings carry, best first.
    fn read(text: &str) -> Vec<(Act, Option<Concept>)> {
        let cx = LanguageContext::everything();
        Engine.analyze(text, &cx).readings.iter().map(|r| (r.utt.act, r.utt.content.as_ref().map(|c| c.pred))).collect()
    }

    #[test]
    fn the_leads_are_worded_as_the_town_says_them() {
        assert_eq!(asked_before(Asked::AsSaid, "I don't know.", 0), "As I said, I don't know.");
        assert_eq!(asked_before(Asked::AsSaid, "The bread costs 2 coins.", 0), "As I said, the bread costs 2 coins.");
        assert_eq!(asked_before(Asked::Yesterday, "I don't know.", 0), "You asked me that yesterday. I don't know.");
        assert_eq!(asked_before(Asked::Before, "I don't know.", 0), "You asked me that the other day. I don't know.");
        assert_eq!(asked_before(Asked::AsSaid, "The bread costs 2 coins.", 1), "As I told you, the bread costs 2 coins.");
        assert_eq!(asked_before(Asked::AsSaid, "The bread costs 2 coins.", 2), "I told you already: the bread costs 2 coins.");
        assert_eq!(asked_before(Asked::LikeSaid, "The bread costs 2 coins.", 1), "As you heard, the bread costs 2 coins.");
        assert_eq!(greeting_known(Known::Again, None, 0), "You again.");
        assert_eq!(greeting_known(Known::Soon, Some("Ada"), 0), "Back so soon?");
        assert_eq!(greeting_known(Known::Warm, Some("Ada"), 0), "Good to see you again, Ada.");
        assert_eq!(greeting_known(Known::Warm, None, 0), "Good to see you again.");
        assert_eq!(greeting_known(Known::Warm, Some("Ada"), 1), "Welcome back, Ada.");
        assert_eq!(greeting_known(Known::Soon, None, 2), "So we meet again.");
        // Every wording of every state is worded, and the wordings of one state differ.
        for how in [Known::Again, Known::Soon, Known::Warm] {
            let words: Vec<String> = (0..12).map(|v| greeting_known(how, Some("Ada"), v)).collect();
            assert!(words.iter().all(|w| !w.is_empty()));
            assert!(words.iter().any(|w| *w != words[0]), "{how:?} has one wording only");
            assert!((0..12).all(|v| greeting_known(how, None, v) == greeting_known(how, None, v % 3)));
        }
    }

    /// What the reader (not touched by this packet) makes of the lead-ins: never another event than the line's own.
    /// It reads a line with "Yes," or "Well," before it and the sentence form, but not yet "As I said," (no reading at
    /// all, not a wrong one): the gap is the reader's, noted in docs/lingua.md#composing-a-sentence.
    #[test]
    fn a_line_with_a_lead_in_is_never_read_as_another_event() {
        let plain = read("The bread costs 2 coins.");
        assert_eq!(plain.first().copied(), Some((Act::Assert, Some(Concept::Cost))));
        for how in [Asked::AsSaid, Asked::LikeSaid, Asked::Yesterday, Asked::Before] {
            for v in 0..12 {
                let said = asked_before(how, "The bread costs 2 coins.", v);
                let got = read(&said);
                assert!(got.is_empty() || got.contains(&(Act::Assert, Some(Concept::Cost))), "{said:?} is read as {got:?}");
            }
        }
        // The greeting of one who has met the other before is read as a greeting, or not at all.
        for v in 0..12 {
            for t in [greeting_known(Known::Warm, None, v), greeting_known(Known::Warm, Some("Ada"), v)] {
                assert_eq!(read(&t).first().map(|r| r.0), Some(Act::Greet), "{t:?}");
            }
            for how in [Known::Again, Known::Soon] {
                let t = greeting_known(how, None, v);
                assert!(read(&t).iter().all(|r| r.0 == Act::Greet), "{t:?} is read as {:?}", read(&t));
            }
        }
    }

    #[test]
    fn a_promise_is_recalled_from_the_line_the_composer_words_for_it_and_read_back() {
        let cx = LanguageContext::everything();
        let plan = Say::new(Act::Promise, Concept::Bring).agent(Np::Speaker).thing(Np::Bare(Concept::Bread)).plan();
        let said = Engine.realize(&plan, &cx).text;
        assert_eq!(said, "I will bring bread.");
        let you = promise_recalled(true, &said).unwrap();
        assert_eq!(you, "You said you would bring bread.");
        assert_eq!(read(&you).first().copied(), Some((Act::Assert, Some(Concept::Bring))));
        assert_eq!(promise_recalled(false, &said).unwrap(), "I said I would bring bread.");
        assert_eq!(promise_recalled(true, "Thanks."), None);
    }

    #[test]
    fn the_lines_of_a_turn_are_read_back_as_no_other_event() {
        assert_eq!(afterthought("I have 5 loaves."), "Oh, and I have 5 loaves.");
        assert_eq!(returned("Do you want bread?", Some(Concept::Bread)), "Anyway, about the bread, do you want bread?");
        assert_eq!(returned("What do you need?", None), "Anyway, what do you need?");
        assert_eq!(leaving(Leaving::Work), "I should get back to work.");
        assert_eq!(leaving(Leaving::Bored), "Excuse me, I have other things to do.");
        assert_eq!(leaving(Leaving::Busy), "I am busy right now.");
        for t in [prompt().to_string(), closing().to_string(), woken().to_string(), afterthought("I have 5 loaves."), returned("Do you want bread?", Some(Concept::Bread))] {
            let got = read(&t);
            assert!(got.iter().all(|r| !matches!(r.0, Act::Greet | Act::Promise)), "{t:?} is read as {got:?}");
        }
        for w in [Leaving::Work, Leaving::Hunger, Leaving::Late, Leaving::Grudge, Leaving::Bored, Leaving::Busy] {
            let got = read(leaving(w));
            assert!(got.iter().all(|r| !matches!(r.0, Act::Greet | Act::Promise)), "{w:?} is read as {got:?}");
        }
        assert_eq!(read("I have 5 loaves.").first().map(|r| r.1), Some(Some(Concept::Have)));
        assert_eq!(read(&afterthought("I have 5 loaves.")).first().map(|r| r.1), Some(Some(Concept::Have)));
    }

    #[test]
    fn a_recall_is_worded_by_how_sure_and_how_long_ago() {
        assert_eq!(when_said(5, 600, 5, 590, 90), "a moment ago");
        assert_eq!(when_said(5, 900, 5, 540, 90), "this morning");
        assert_eq!(when_said(5, 900, 5, 540, 30), "earlier today");
        assert_eq!(when_said(5, 900, 4, 1140, 90), "yesterday evening");
        assert_eq!(when_said(5, 900, 4, 1140, 30), "yesterday");
        assert_eq!(when_said(5, 900, 3, 600, 90), "two days ago");
        assert_eq!(when_said(5, 900, 3, 600, 30), "the other day");
        assert_eq!(when_said(12, 900, 3, 600, 90), "last week");
        assert_eq!(when_said(40, 900, 3, 600, 90), "a while ago");
        assert_eq!(recalled(Recall::Sure, "this morning", None), "Yes, this morning.");
        assert_eq!(recalled(Recall::Sure, "this morning", Some("two loaves for 4 coins.")), "Yes, this morning. Two loaves for 4 coins.");
        assert_eq!(recalled(Recall::Think, "yesterday", None), "I think so, yesterday.");
        assert_eq!(recalled(Recall::Unsure, "yesterday", None), "Maybe. I'm not sure.");
        assert_eq!(recalled(Recall::No, "", None), "No, I don't think so.");
        assert_eq!(recalled(Recall::Nothing, "", None), "I don't remember that.");
        assert_eq!(recalled_when(Recall::Sure, "this morning"), "This morning.");
        assert_eq!(recalled_when(Recall::Think, "yesterday"), "I think it was yesterday.");
        assert_eq!(recalled_when(Recall::Nothing, ""), "I don't remember.");
    }

    #[test]
    fn where_who_confirm_and_how_often_are_worded() {
        assert_eq!(recalled_where(Recall::Sure, "the well", "this morning"), "At the well, this morning.");
        assert_eq!(recalled_where(Recall::Think, "Market Square", "yesterday"), "I think it was at Market Square, yesterday.");
        let n = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(recalled_who(Recall::Sure, &n(&["Alta Garr"]), "this morning"), "Alta Garr, this morning.");
        assert_eq!(recalled_who(Recall::Sure, &n(&["Alta", "Kana"]), "this morning"), "Alta and Kana, this morning.");
        assert_eq!(recalled_who(Recall::Sure, &n(&["Alta", "Kana", "Wis"]), ""), "Alta, Kana and Wis.");
        assert_eq!(recalled_who(Recall::Think, &n(&["Alta", "Kana", "Wis", "Gad", "Fas"]), "today"), "I think Alta, Kana, Wis and two others, today.");
        assert_eq!(recalled_who(Recall::Sure, &[], "today"), "Nobody that I remember.");
        assert_eq!(confirmed(Recall::Sure), "Yes, I remember.");
        assert_eq!(confirmed(Recall::Nothing), "Did I? I don't remember that.");
        assert_eq!(frequency(7, 7), "every day");
        assert_eq!(frequency(5, 7), "most days");
        assert_eq!(frequency(2, 7), "now and then");
        assert_eq!(often_said(false, 7, 7), "You come here every day.");
        assert_eq!(often_said(true, 5, 7), "Yes, most days.");
        assert_eq!(often_said(true, 2, 7), "Now and then.");
        assert_eq!(often_said(true, 0, 7), "This is the first time I've seen you here.");
        assert_eq!(often_said(false, 1, 7), "Once before, I think.");
    }
}

/// Answer the event itself when "No" alone could confirm either polarity.
pub fn no_event(event: &str, by_me: bool, indefinite: bool) -> String {
    let object = if indefinite { "anything" } else { "that" };
    let claim = match (event, by_me) {
        ("Buy", true) => format!("you buying {object} from me"),
        ("Buy", false) => format!("buying {object} from you"),
        ("Sell", true) => format!("selling you {object}"),
        ("Sell", false) => format!("you selling me {object}"),
        ("Pay", true) => "you paying me".into(),
        ("Pay", false) => "paying you".into(),
        ("Give", true) => format!("giving you {object}"),
        ("Give", false) => format!("you giving me {object}"),
        ("Lend", true) => format!("lending you {object}"),
        ("Lend", false) => format!("you lending me {object}"),
        _ => return "I don't recall that happening.".into(),
    };
    format!("I don't remember {claim}.")
}
