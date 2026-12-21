//! Context-sensitive dialogue forms. The caller supplies any conversational referents.

use super::{graph::{self, classes::{classify, Word}}, lexicon, token::tokenize, Act, Concept};
use crate::mcl::legend::{self, Class};
use crate::mcl::Aspect;
use crate::mcl::Message;
use grammar::{Grammar, Parse};
use std::cell::Cell;
use std::sync::OnceLock;

mod meaning;
mod recipes;
use self::meaning::meaning;

thread_local! {
    /// Whether this thread's dialogue read gives the message of a recipe beside the form: off for the town, on in the
    /// tests of this crate.
    static MESSAGES: Cell<bool> = const { Cell::new(cfg!(test)) };
}

/// The switch of this thread: with it on, [`meant`] gives each candidate the message of its recipe
/// (`languages/en/turns-meaning.txt`) and the graph reader takes the dialogue's own reading
/// (`graph::bind::dialogue_read`). The forms are the same either way.
pub fn set_message(on: bool) {
    MESSAGES.with(|m| m.set(on));
}

/// Whether the dialogue read gives messages (it does not, by default, outside the tests of this crate).
pub fn message_on() -> bool {
    MESSAGES.with(|m| m.get())
}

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
    /// "What happened to the bread?", "What became of the bread?": how the errand for a good stands, as the one asked
    /// knows it. The good is named, so this needs no talk before it; a bare "What happened?" is not this.
    TaskOutcome { good: Concept },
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

/// The grammar file in two parts of at most 600 lines each (the line limit); the grammar is compiled from their text one
/// after the other, which is the one file there was.
pub(crate) const TURNS_TEXT: [&str; 2] = [include_str!("../../../../languages/en/turns.txt"), include_str!("../../../../languages/en/turns-2.txt")];

pub(super) fn grammar() -> &'static Grammar {
    static TURNS: OnceLock<Grammar> = OnceLock::new();
    TURNS.get_or_init(|| Grammar::compile(&TURNS_TEXT.concat())
        .expect("checked English dialogue grammar"))
}

/// Parse a whole addressed turn. A quoted or coordinated sentence cannot
/// masquerade as an invitation or commitment when punctuation is discarded.
pub fn candidates(text: &str) -> Vec<Candidate> {
    let Some((words, unfinished)) = prepared(text) else { return Vec::new() };
    candidates_of(&words, unfinished)
}

/// [`candidates`], each with the message of its construction's recipe: none for a construction with no recipe, a tree that
/// is not its shape, or the switch off ([`set_message`]). The forms are those of `candidates`.
pub fn meant(text: &str) -> Vec<(Candidate, Option<Message>)> {
    let Some((words, unfinished)) = prepared(text) else { return Vec::new() };
    let g = grammar();
    let parses = graph::parse_noted(g, &words, &graph::tokens(g, &words)).outcome.parses;
    meant_from_parses(g, &words, parses, unfinished)
}

/// The words of a whole addressed turn, and whether it trails off; none for a line that is not one turn or is too long.
fn prepared(text: &str) -> Option<(Vec<Word>, bool)> {
    let text = text.trim();
    let unfinished = text.strip_suffix("...").or_else(|| text.strip_suffix('…'));
    let line = unfinished.unwrap_or(text);
    let words = classify(line);
    if words.len() > graph::MAX_WORDS + 1 || !single_turn(line, &words) {
        return None;
    }
    Some((words, unfinished.is_some()))
}

pub(super) fn candidates_of(words: &[Word], unfinished: bool) -> Vec<Candidate> {
    let g = grammar();
    let parses = graph::parse_noted(g, words, &graph::tokens(g, words)).outcome.parses;
    candidates_from_parses(g, words, parses, unfinished)
}

pub(super) fn child_candidates(words: &[Word]) -> Option<Vec<Candidate>> {
    let g = grammar();
    let alternatives = graph::alternatives_noted(g, words, &graph::tokens(g, words));
    (!alternatives.incomplete).then(|| candidates_from_parses(g, words, alternatives.parses, false))
}

fn candidates_from_parses(g: &Grammar, words: &[Word], parses: Vec<Parse>, unfinished: bool) -> Vec<Candidate> {
    meant_from_parses(g, words, parses, unfinished).into_iter().map(|(candidate, _)| candidate).collect()
}

fn meant_from_parses(g: &Grammar, words: &[Word], parses: Vec<Parse>, unfinished: bool) -> Vec<(Candidate, Option<Message>)> {
    parses.into_iter().filter_map(|parse| {
        let spec = &g.constructions()[parse.construction].means;
        if unfinished && spec != "rephrase" { return None; }
        let (form, message) = meaning(spec, &parse, words)?;
        Some((Candidate { form, parse }, message))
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
    // A search cut short by the budget gives no suggestion.
    let found = graph::parse_noted(g, prefix, &graph::tokens(g, prefix));
    if found.cause.is_some() { return None; }
    let chart = found.outcome;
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
    // A search cut short by the budget gives no open paths.
    let found = graph::parse_noted(g, &words, &graph::tokens(g, &words));
    if found.cause.is_some() { return Vec::new(); }
    let chart = found.outcome;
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


/// The data files that were split for the line limit still make the stream they made as one file: the same bytes, lines and
/// hash (FNV-1a, 64 bits) as recorded from the single files before the split, each part within 600 lines and ending at a line
/// break, so that the line numbers of the readers do not move.
#[cfg(test)]
mod streams {
    fn fnv(text: &str) -> u64 {
        text.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3))
    }

    fn check(name: &str, parts: &[&str], bytes: usize, lines: usize, hash: u64) {
        for (i, part) in parts.iter().enumerate() {
            assert!(part.lines().count() <= 600, "{name} part {i} is over the line limit");
            assert!(part.ends_with('\n') || i == parts.len() - 1, "{name} part {i} must end at a line break");
        }
        let all = parts.concat();
        assert_eq!((all.len(), all.lines().count(), fnv(&all)), (bytes, lines, hash), "{name}: the stream is not the one of the single file");
    }

    #[test]
    fn the_split_intents_and_turns_files_make_the_stream_of_the_single_files() {
        check("intents", &crate::english::intents::PARTS, 28606, 911, 0x2527_a19a_dc23_183e);
        check("turns", &super::TURNS_TEXT, 30273, 891, 0x70ad_a8ec_3e3a_41d7);
        assert_eq!(crate::english::intents::text(), crate::english::intents::PARTS.concat());
    }
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod meaning_tests;
