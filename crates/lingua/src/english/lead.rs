//! Lead-ins of a line said by one who remembers (packet OB): what a resident puts before or in place
//! of a line when it knows the other from an earlier talk. The message of the line is never changed;
//! the lead-in is a sentence of its own or a short opener, and a line read back from it carries the
//! same act and content as the line without it (tested below). No state, no clock, no chance.

mod response;

pub use crate::response::{Asked, Known, Leaving, Range, Recall, Response};

/// `text` as it goes on after an opener ("As I said, ...", "Well, ...") or inside a longer sentence: only a common word
/// loses its capital. "I", "I'm", "I'll", "I'd" and a name keep theirs. The one rule of every composer of English.
pub(super) fn lower_first(text: &str) -> String {
    let first = text.split(|c: char| !c.is_alphabetic() && c != '\'').next().unwrap_or("");
    // A word of the lexicon or a function word is a common word and loses its capital after the filler; "I" and any word the
    // lexicon does not hold (a name) keep it.
    // a contraction goes by the word it begins with ("It's")
    let lower = first.split('\'').next().unwrap_or("").to_lowercase();
    let known = super::lexicon::lookup(&lower);
    // A word the language gives a class in lower case is a common word. A second word with a capital that is not "I" makes the
    // start a name of several words ("The Ember Plow", "Kana Brantham"), which keeps its capital.
    let classed = super::graph::classes::classify(&lower).first().is_some_and(|w| !w.text.is_empty() && !w.cls.is_empty());
    let second = text.split_whitespace().nth(1).unwrap_or("");
    let named = second.chars().next().is_some_and(char::is_uppercase) && second != "I" && !second.starts_with("I'");
    let plain = first != "I" && !first.starts_with("I'") && !named && (classed || known.noun.is_some() || known.verb.is_some() || super::lexicon::is_function(&lower));
    let mut chars = text.chars();
    if !plain {
        return text.to_string();
    }
    chars.next().map(|f| f.to_lowercase().chain(chars).collect()).unwrap_or_default()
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

/// A promise recalled from the line the composer words for it ("I will bring bread.", "I'll bring bread."): "You said you would bring
/// bread." when the other made it, "I said I would bring bread." when this speaker did.
pub fn promise_recalled(by_other: bool, promise: &str) -> Option<String> {
    let rest = promise.strip_prefix("I will ").or_else(|| promise.strip_prefix("I'll "))?;
    Some(if by_other { format!("You said you would {rest}") } else { format!("I said I would {rest}") })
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

/// The way to a place offset by `dx`, `dy`, as a word of the compass.
fn bearing_of(dx: i32, dy: i32) -> String {
    // The map's y axis increases to the south. Avoid a diagonal
    // instruction for a door only a step off the main axis.
    let vertical = if dy.abs() * 2 < dx.abs() || dy == 0 { "" } else if dy < 0 { "north" } else { "south" };
    let horizontal = if dx.abs() * 2 < dy.abs() || dx == 0 { "" } else if dx < 0 { "west" } else { "east" };
    format!("{vertical}{horizontal}")
}

/// A route answered by the bearing alone ("West of here."), where the question was where the place is.
fn directions_short(query: super::dialogue::Route, dx: i32, dy: i32, range: Range) -> Option<String> {
    use super::dialogue::Route;
    let bearing = bearing_of(dx, dy);
    match (query, range) {
        (_, Range::Here) => None,
        (Route::Location, _) if !bearing.is_empty() => Some(format!("{} of here.", super::compose::capitalise(&bearing))),
        _ => None,
    }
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
            Route::Bearing => format!("You're already at the {}.", noun(place)),
            _ => format!("{subject} is right here."),
        };
    }
    let bearing = bearing_of(dx, dy);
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
