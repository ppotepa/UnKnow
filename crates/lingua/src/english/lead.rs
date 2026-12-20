
mod response;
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
mod tests;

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
