//! A checklist of English constructions by level, A1 to C2 (packet 0L5).
//!
//! The rows are written in our own words, from what a player might type, and
//! are not a copy of any published profile. Each row has an example, the act and
//! predicate the example must be read as (written from its meaning, as in
//! `b2c1`), and whether the realizer can produce the construction today.
//!
//! `written` is true only where `realize.rs` was read and found able to say the
//! construction. The functions that decide it, by area:
//!
//! * acts with a fixed wording (greeting, farewell, thanks, apology, acceptance,
//!   refusal, warning, "do you mean ..."): `clause_text`;
//! * statements with a present, past (`Time::Yesterday` only), negated or modal
//!   verb ("can" for an offer, "will" for a promise, "won't" for a refusal):
//!   `decl`, called from `clause_text`;
//! * questions that turn the auxiliary round, with "do" or "be" and a negation:
//!   `polar`; wh-questions (who, what, whose, where, when, why, how much, how
//!   many): `wh_clause`;
//! * requests and suggestions ("can I", "could you ... please", "may I", "let's",
//!   "why don't we", "shall I"): the `Request`, `Propose` and `Offer` arms of
//!   `clause_text`;
//! * "I think", "I heard that", "maybe", "I don't know if": `certain`;
//! * determiners, numbers, loaf and measure words, possessives: `np`;
//! * a place (at, in, on, to), a time (today, tomorrow, yesterday, until, on day
//!   N) and a reason ("because ..."): `tail`; the objects of a verb, including
//!   "to" plus a verb after want and need, "from" a source and "for" a price:
//!   `objects`.
//!
//! Nothing realizes a perfect or progressive tense, a passive, a conditional, a
//! relative clause, a tag question, a comparative or a clause inside a clause,
//! so every row of that kind is `written: false`.
//!
//! Run `cargo test -p lingua checklist::checklist_tsv -- --nocapture`.

use super::b2c1::{is_read, Line};
use std::collections::BTreeMap;

/// One construction.
pub struct Row {
    pub level: &'static str,
    pub area: &'static str,
    pub construction: &'static str,
    pub example: &'static str,
    pub act: &'static str,
    pub pred: &'static str,
    pub written: bool,
}

const fn r(
    level: &'static str,
    area: &'static str,
    construction: &'static str,
    example: &'static str,
    act: &'static str,
    pred: &'static str,
    written: bool,
) -> Row {
    Row { level, area, construction, example, act, pred, written }
}

pub const LEVELS: [&str; 6] = ["A1", "A2", "B1", "B2", "C1", "C2"];

pub const ROWS: &[Row] = &[
    // ---- A1 ----
    r("A1", "function", "greeting", "Hello.", "Greet", "-", true),
    r("A1", "function", "farewell", "Goodbye.", "Farewell", "-", true),
    r("A1", "function", "thanks", "Thank you.", "Thank", "-", true),
    r("A1", "function", "apology", "Sorry.", "Apologize", "-", true),
    r("A1", "function", "acceptance", "Yes.", "Accept", "-", true),
    r("A1", "function", "refusal", "No.", "Refuse", "-", true),
    r("A1", "function", "saying one's name", "My name is Anna.", "Assert", "Name", true),
    r("A1", "function", "asking how someone is", "How are you?", "AskWh", "-", false),
    r("A1", "verb", "be with a closed adjective", "The bread is good.", "Assert", "Be", true),
    r("A1", "verb", "be with an open adjective", "I am hungry.", "Assert", "Be", false),
    r("A1", "verb", "be with a place", "The axe is at the inn.", "Assert", "Be", true),
    r("A1", "verb", "have", "I have bread.", "Assert", "Have", true),
    r("A1", "verb", "present simple, third person", "He eats bread.", "Assert", "Eat", true),
    r("A1", "verb", "negation with do", "I don't have bread.", "Assert", "Have", true),
    r("A1", "verb", "imperative request", "Give me bread.", "Request", "Give", true),
    r("A1", "verb", "can for ability", "I can sell bread.", "Offer", "Sell", true),
    r("A1", "question", "yes-no question with do", "Do you have bread?", "AskIf", "Have", true),
    r("A1", "question", "where", "Where is the inn?", "AskWh(Where)", "Be", true),
    r("A1", "question", "what is the name", "What is your name?", "AskWh(What)", "Name", true),
    r("A1", "question", "who as subject", "Who has the axe?", "AskWh(Who)", "Have", true),
    r("A1", "question", "how much is the price", "How much is the bread?", "AskWh(HowMuch)", "Cost", true),
    r("A1", "noun", "plural and number word", "I have two loaves.", "Assert", "Have", true),
    r("A1", "noun", "number in digits", "I have 12 eggs.", "Assert", "Have", true),
    r("A1", "noun", "possessive determiner", "I need your help.", "Assert", "Need", true),
    r("A1", "noun", "this and that", "I want this bread.", "Assert", "Want", true),
    r("A1", "noun", "a and an", "I need an axe.", "Assert", "Need", true),
    r("A1", "noun", "two nouns joined with and", "I have bread and milk.", "Assert", "Have", false),
    r("A1", "noun", "there is", "There is bread.", "Assert", "Be", false),
    r("A1", "noun", "adjective before a noun", "I have fresh bread.", "Assert", "Have", false),
    r("A1", "pronoun", "subject pronoun", "She has the key.", "Assert", "Have", true),
    r("A1", "adverb", "a time word", "I go tomorrow.", "Assert", "Go", true),
    // ---- A2 ----
    r("A2", "verb", "past simple", "I went to the farm yesterday.", "Assert", "Go", true),
    r("A2", "verb", "past of be", "The bread was good yesterday.", "Assert", "Be", true),
    r("A2", "verb", "past simple negated", "I didn't eat yesterday.", "Assert", "Eat", true),
    r("A2", "verb", "future with will", "I will bring bread tomorrow.", "Promise", "Bring", true),
    r("A2", "verb", "future with going to", "I am going to buy bread.", "Assert", "Buy", false),
    r("A2", "verb", "present continuous", "I am looking for work.", "Assert", "Look", false),
    r("A2", "verb", "want followed by to", "I want to buy bread.", "Assert", "Want", true),
    r("A2", "verb", "need followed by to", "I need to sleep.", "Assert", "Need", true),
    r("A2", "verb", "refusal with won't", "I won't lend it.", "Refuse", "Lend", true),
    r("A2", "verb", "like and dislike", "I like bread.", "Assert", "?Like", false),
    r("A2", "modal", "can I as a request", "Can I borrow an axe?", "Request", "Borrow", true),
    r("A2", "modal", "could you ... please", "Could you sell it to me, please?", "Request", "Sell", true),
    r("A2", "modal", "may I for permission", "May I come in?", "Request", "Come", true),
    r("A2", "modal", "let's for a suggestion", "Let's build a wall.", "Propose", "Build", true),
    r("A2", "modal", "why don't we", "Why don't we eat?", "Propose", "Eat", true),
    r("A2", "modal", "would you like as an offer", "Would you like some bread?", "Offer", "Give", false),
    r("A2", "question", "when", "When do you open?", "AskWh(When)", "Open", true),
    r("A2", "question", "why", "Why do you need it?", "AskWh(Why)", "Need", true),
    r("A2", "question", "how many", "How many eggs are there?", "AskWh(HowMany)", "Be", true),
    r("A2", "question", "whose", "Whose axe is this?", "AskWh(Whose)", "Be", true),
    r("A2", "question", "yes-no question with be and an adjective", "Is the bread good?", "AskIf", "Be", false),
    r("A2", "noun", "from a source", "I buy bread from the baker.", "Assert", "Buy", true),
    r("A2", "noun", "for a price", "I pay five coins for the axe.", "Assert", "Pay", true),
    r("A2", "noun", "countable and mass", "I need some wood.", "Assert", "Need", true),
    r("A2", "preposition", "place: on, in, at", "The key is on the table.", "Assert", "Be", true),
    r("A2", "preposition", "time: on day N", "I will come on day three.", "Promise", "Come", true),
    r("A2", "connector", "because with a clause", "I need wood because the roof is broken.", "Assert", "Need", true),
    r("A2", "connector", "but", "I have bread but no milk.", "Assert", "Have", false),
    r("A2", "adverb", "frequency adverb", "I always eat here.", "Assert", "Eat", false),
    r("A2", "adjective", "comparative", "This bread is better.", "Assert", "Be", false),
    r("A2", "adjective", "superlative", "This is the best bread.", "Assert", "Be", false),
    r("A2", "pronoun", "object pronoun", "Give it to me.", "Request", "Give", false),
    r("A2", "pronoun", "possessive pronoun", "The axe is mine.", "Assert", "Be", false),
    r("A2", "function", "warning", "Watch out for the river.", "Warn", "Be", true),
    r("A2", "function", "wish for the day", "Have a good day.", "Farewell", "-", false),
    r("A2", "function", "saying a price offer", "I will give you four coins for the bread.", "Propose", "Pay", false),
    // ---- B1 ----
    r("B1", "tense", "present perfect", "I have lost my axe.", "Assert", "?Lose", false),
    r("B1", "tense", "present perfect with for or since", "I have lived here since spring.", "Assert", "Live", false),
    r("B1", "tense", "past continuous", "I was walking home.", "Assert", "?Walk", false),
    r("B1", "tense", "present continuous for the future", "I am meeting the baker tomorrow.", "Assert", "Meet", false),
    r("B1", "tense", "used to", "I used to live in the north.", "Assert", "Live", false),
    r("B1", "conditional", "zero conditional", "If it rains, the road is bad.", "Assert", "Be", false),
    r("B1", "conditional", "first conditional", "If it rains, I will stay here.", "Assert", "Stay", false),
    r("B1", "clause", "defining relative clause", "The man who sold it is away.", "Assert", "Be", false),
    r("B1", "clause", "when and while clause", "I will pay when I have the coins.", "Promise", "Pay", false),
    r("B1", "clause", "so that", "I save coins so that I can buy a room.", "Assert", "?Save", false),
    r("B1", "clause", "although", "Although it is late, I will work.", "Assert", "WorkV", false),
    r("B1", "clause", "that-clause after think", "I think the bread is ready.", "Assert", "Be", true),
    r("B1", "clause", "that-clause after hear", "I heard that the bridge is broken.", "Assert", "Be", true),
    r("B1", "clause", "maybe", "Maybe the bread is ready.", "Assert", "Be", true),
    r("B1", "clause", "not knowing if", "I don't know if the bread is ready.", "Assert", "Be", true),
    r("B1", "clause", "reported statement with said", "She said that she was tired.", "Assert", "Be", false),
    r("B1", "clause", "indirect question with where", "I don't know where he lives.", "Assert", "Know", false),
    r("B1", "passive", "present passive", "Bread is made here.", "Assert", "Make", false),
    r("B1", "passive", "past passive", "The wall was built last year.", "Assert", "Build", false),
    r("B1", "modal", "must for obligation", "You must see the baker.", "Assert", "See", false),
    r("B1", "modal", "have to", "I have to leave.", "Assert", "?Leave", false),
    r("B1", "modal", "should for advice", "You should ask the smith.", "Assert", "Ask", false),
    r("B1", "modal", "might for possibility", "It might rain.", "Assert", "?Rain", false),
    r("B1", "modal", "shall I as an offer", "Shall I carry it?", "Offer", "?Carry", false),
    r("B1", "modal", "I can help you", "I can help you.", "Offer", "HelpV", true),
    r("B1", "modal", "promise to do something", "I promise to bring bread.", "Promise", "Bring", true),
    r("B1", "modal", "promise not to do something", "I promise not to tell anyone.", "Promise", "Tell", true),
    r("B1", "question", "negative yes-no question", "Don't you have bread?", "AskIf", "Have", true),
    r("B1", "question", "polite opening before a question", "Excuse me, where is the inn?", "AskWh(Where)", "Be", true),
    r("B1", "question", "do you mean", "Do you mean the bread?", "Clarify", "-", true),
    r("B1", "question", "which one do you mean", "Which one do you mean?", "Clarify", "-", true),
    r("B1", "question", "which with a noun", "Which road goes to the farm?", "AskWh", "Go", false),
    r("B1", "question", "what time", "What time does the shop open?", "AskWh(When)", "Open", false),
    r("B1", "question", "how with an adjective", "How far is the river?", "AskWh", "Be", false),
    r("B1", "question", "wh-question with a preposition", "Who do I talk to?", "AskWh(Who)", "?Talk", false),
    r("B1", "question", "tag question", "It is cold, isn't it?", "Assert", "Be", false),
    r("B1", "question", "short answer", "Yes, I do.", "Accept", "-", false),
    r("B1", "verb", "verb plus gerund", "I like living here.", "Assert", "?Like", false),
    r("B1", "verb", "verb plus object plus infinitive", "I want you to help me.", "Assert", "Want", false),
    r("B1", "verb", "infinitive of purpose", "I came to buy bread.", "Assert", "Come", false),
    r("B1", "verb", "phrasal verb", "I will pick up the bread.", "Assert", "Take", false),
    r("B1", "noun", "any and a few", "I don't have any bread.", "Assert", "Have", false),
    r("B1", "adjective", "too and enough", "It is too expensive.", "Assert", "Be", false),
    r("B1", "adjective", "as ... as", "The bread is as good as yours.", "Assert", "Be", false),
    r("B1", "time", "until a time", "I will stay until tomorrow.", "Promise", "Stay", true),
    r("B1", "function", "inviting", "Would you like to eat with me?", "Offer", "Eat", false),
    r("B1", "function", "suggesting with how about", "How about some bread?", "Propose", "-", false),
    r("B1", "function", "polite offer with shall I", "Shall I bring the bread?", "Offer", "Bring", true),
    r("B1", "function", "warm opening", "Well, I have bread.", "Assert", "Have", true),
    // ---- B2 ----
    r("B2", "conditional", "second conditional", "If I had more money, I would rent a room.", "Assert", "?Rent", false),
    r("B2", "conditional", "third conditional", "If you had told me, I would have come.", "Assert", "Come", false),
    r("B2", "conditional", "mixed conditional", "If I had left earlier, I would be at home now.", "Assert", "Be", false),
    r("B2", "conditional", "unless", "Unless it rains, we start tomorrow.", "Assert", "?Start", false),
    r("B2", "conditional", "provided that", "I will pay provided that the bread is fresh.", "Promise", "Pay", false),
    r("B2", "conditional", "wish with the past", "I wish I had more coins.", "Assert", "Have", false),
    r("B2", "conditional", "in case", "Take a rope in case the road is wet.", "Request", "Take", false),
    r("B2", "conditional", "as if", "He talks as if he knew the mayor.", "Assert", "?Talk", false),
    r("B2", "tense", "past perfect", "I had already eaten when you came.", "Assert", "Eat", false),
    r("B2", "tense", "past perfect continuous", "I had been waiting for an hour.", "Assert", "?Wait", false),
    r("B2", "tense", "present perfect continuous", "I have been walking since dawn.", "Assert", "?Walk", false),
    r("B2", "tense", "future continuous", "I will be working here next week.", "Assert", "WorkV", false),
    r("B2", "tense", "future perfect", "By tomorrow I will have finished the work.", "Assert", "?Finish", false),
    r("B2", "modal", "must be as deduction", "You must be tired.", "Assert", "Be", false),
    r("B2", "modal", "can't be as deduction", "He can't be the mayor.", "Assert", "Be", false),
    r("B2", "modal", "might be as a guess", "That might be the smith.", "Assert", "Be", false),
    r("B2", "modal", "must have as past deduction", "She must have left already.", "Assert", "?Leave", false),
    r("B2", "modal", "should have as regret", "I should have come earlier.", "Assert", "Come", false),
    r("B2", "modal", "would rather", "I'd rather stay here tonight.", "Assert", "Stay", false),
    r("B2", "modal", "be supposed to", "You are supposed to pay first.", "Assert", "Pay", false),
    r("B2", "modal", "had better", "You had better hurry.", "Assert", "?Hurry", false),
    r("B2", "passive", "passive with a by-agent", "The wall was built by the smith.", "Assert", "Build", false),
    r("B2", "passive", "present perfect passive", "The bridge has been closed since the storm.", "Assert", "?Close", false),
    r("B2", "passive", "passive progressive", "The inn is being repaired.", "Assert", "?Repair", false),
    r("B2", "passive", "causative have", "I had the roof repaired.", "Assert", "?Repair", false),
    r("B2", "report", "reported question with where", "He asked me where I was going.", "Assert", "Ask", false),
    r("B2", "report", "reported command", "She told me not to go to the forest.", "Assert", "Tell", false),
    r("B2", "report", "reported speech with backshift", "The baker said he would be here tomorrow.", "Assert", "Be", false),
    r("B2", "report", "passive reporting with told", "I was told that the inn serves hot meals.", "Assert", "?Serve", false),
    r("B2", "question", "embedded wh-question", "Do you remember who sold you the axe?", "AskWh(Who)", "Sell", false),
    r("B2", "question", "indirect polite question", "Could you tell me what time the shop opens?", "AskWh(When)", "Open", false),
    r("B2", "question", "whether or if after wonder", "I wonder whether the shop is open.", "AskIf", "Open", false),
    r("B2", "question", "tag question with a past passive", "The bridge was built last year, wasn't it?", "AskIf", "Build", false),
    r("B2", "clause", "non-defining relative clause", "The smith, who lives by the river, is away.", "Assert", "Be", false),
    r("B2", "clause", "relative clause with that", "This is the road that leads to the farm.", "Assert", "?Lead", false),
    r("B2", "clause", "relative clause with where", "This is the town where I was born.", "Assert", "Be", false),
    r("B2", "clause", "so ... that", "The road was so wet that we turned back.", "Assert", "Be", false),
    r("B2", "clause", "even though", "Even though it is late, I will work.", "Assert", "WorkV", false),
    r("B2", "clause", "as soon as", "I will pay as soon as I can.", "Promise", "Pay", false),
    r("B2", "noun", "neither ... nor", "Neither the baker nor the smith knows him.", "Assert", "Know", false),
    r("B2", "noun", "both ... and", "Both the baker and the smith know him.", "Assert", "Know", false),
    r("B2", "verb", "get used to", "I am getting used to the quiet.", "Assert", "Be", false),
    r("B2", "verb", "emphatic do", "I do like this place.", "Assert", "?Like", false),
    r("B2", "function", "agreeing with so do I", "So do I.", "Assert", "-", false),
    r("B2", "function", "hedging with I think", "I think I'm lost.", "Assert", "Be", false),
    r("B2", "function", "linking with however", "The bread is fresh. However, it is dear.", "Assert", "Be", false),
    // ---- C1 ----
    r("C1", "emphasis", "it-cleft", "It was the baker who told me, not the smith.", "Assert", "Tell", false),
    r("C1", "emphasis", "wh-cleft", "What I really need is a warm bed.", "Assert", "Need", false),
    r("C1", "emphasis", "all I want is", "All I want is a bed.", "Assert", "Want", false),
    r("C1", "emphasis", "the thing is", "The thing is, I have no coins.", "Assert", "Have", false),
    r("C1", "inversion", "not only ... but also", "Not only am I hungry, but I'm also tired.", "Assert", "Be", false),
    r("C1", "inversion", "hardly ... when", "Hardly had I arrived when it began to rain.", "Assert", "?Arrive", false),
    r("C1", "inversion", "never have I", "Never have I seen such a crowd.", "Assert", "See", false),
    r("C1", "inversion", "little did I", "Little did I know that the road was closed.", "Assert", "Know", false),
    r("C1", "inversion", "under no circumstances", "Under no circumstances would I sell the field.", "Refuse", "Sell", false),
    r("C1", "inversion", "so ... that with inversion", "So hungry was I that I ate it all.", "Assert", "Eat", false),
    r("C1", "inversion", "had I known", "Had I known the prices, I would have brought more.", "Assert", "Bring", false),
    r("C1", "inversion", "were you to", "Were you to lower the price, I would buy two.", "Assert", "Buy", false),
    r("C1", "inversion", "should you need", "Should you need anything, just ask.", "Offer", "HelpV", false),
    r("C1", "mood", "subjunctive after suggest", "I suggest that he leave today.", "Assert", "?Leave", false),
    r("C1", "mood", "if it weren't for", "If it weren't for the baker, we would be hungry.", "Assert", "Be", false),
    r("C1", "mood", "would have thought", "I would have thought the road was busier.", "Assert", "Be", false),
    r("C1", "report", "it is said that", "It is said that the mayor is not to be trusted.", "Assert", "?Trust", false),
    r("C1", "report", "he is said to", "The mayor is said to be away.", "Assert", "Be", false),
    r("C1", "hedge", "I was wondering if", "I was wondering if you could spare some bread.", "Request", "Give", false),
    r("C1", "hedge", "I'd be grateful if", "I'd be grateful if you could keep my bag.", "Request", "?Keep", false),
    r("C1", "hedge", "as far as I can tell", "As far as I can tell, nobody here trusts strangers.", "Assert", "?Trust", false),
    r("C1", "hedge", "it would appear that", "It would appear that the shop is closed.", "Assert", "Be", false),
    r("C1", "hedge", "I gather", "I gather you have run this place for a while.", "Assert", "?Run", false),
    r("C1", "hedge", "to be honest", "To be honest, I am not quite sure.", "Assert", "Know", false),
    r("C1", "hedge", "might I ask", "Might I ask what you are building?", "AskWh(What)", "Build", false),
    r("C1", "clause", "participle clause", "Having spent all my coins, I walked home.", "Assert", "?Walk", false),
    r("C1", "clause", "absolute construction", "The harvest having failed, many left.", "Assert", "?Leave", false),
    r("C1", "clause", "comparative correlative", "The longer I wait, the hungrier I get.", "Assert", "?Wait", false),
    r("C1", "clause", "no matter how", "No matter how hard I try, I cannot find it.", "Assert", "Find", false),
    r("C1", "clause", "much as", "Much as I would like to help, I cannot.", "Assert", "HelpV", false),
    r("C1", "clause", "whatever", "Whatever you decide, I will accept it.", "Promise", "?Accept", false),
    r("C1", "noun", "it extraposition", "It goes without saying that I will pay you back.", "Promise", "Pay", false),
    r("C1", "noun", "gerund after can't help", "I can't help thinking I made a mistake.", "Assert", "?Regret", false),
    r("C1", "noun", "the former and the latter", "The baker and the smith came; the former stayed.", "Assert", "Stay", false),
    r("C1", "register", "discourse marker mind you", "Mind you, the bread is cheap.", "Assert", "Be", false),
    r("C1", "register", "to be fair", "To be fair, the price is low.", "Assert", "Be", false),
    r("C1", "register", "come to think of it", "Come to think of it, I have a spare axe.", "Assert", "Have", false),
    r("C1", "register", "let's cut to the chase", "Let's cut to the chase: what is your price?", "AskWh(HowMuch)", "Cost", false),
    r("C1", "register", "phrasal-prepositional verb", "I look forward to meeting you.", "Assert", "?Expect", false),
    // ---- C2 ----
    r("C2", "inversion", "seldom if ever", "Seldom if ever does one meet such a trader.", "Assert", "Meet", false),
    r("C2", "inversion", "rarely has", "Rarely has the town seen such rain.", "Assert", "See", false),
    r("C2", "inversion", "no sooner ... than", "No sooner had I sat than the rain stopped.", "Assert", "?Stop", false),
    r("C2", "inversion", "so much as", "He did not so much as look at me.", "Assert", "Look", false),
    r("C2", "inversion", "fronted predicate", "Gone are the days of cheap bread.", "Assert", "Be", false),
    r("C2", "mood", "were it to", "Were it to rain, the harvest would be saved.", "Assert", "?Save", false),
    r("C2", "mood", "if need be", "I will walk, if need be.", "Promise", "?Walk", false),
    r("C2", "mood", "so be it", "So be it, I will go.", "Promise", "Go", false),
    r("C2", "mood", "far be it from me", "Far be it from me to tell you your trade.", "Assert", "Tell", false),
    r("C2", "mood", "lest", "Take care lest you fall.", "Warn", "?Fall", false),
    r("C2", "mood", "come what may", "Come what may, I will pay you.", "Promise", "Pay", false),
    r("C2", "clause", "the man to whom", "The man to whom I spoke is away.", "Assert", "Be", false),
    r("C2", "clause", "whomever", "Give it to whomever you trust.", "Request", "Give", false),
    r("C2", "clause", "be it ... or", "Be it bread or fish, I will take it.", "Promise", "Take", false),
    r("C2", "clause", "to the extent that", "I trust him to the extent that he is paid.", "Assert", "?Trust", false),
    r("C2", "clause", "inasmuch as", "He is honest inasmuch as it suits him.", "Assert", "Be", false),
    r("C2", "clause", "for all that", "For all that, I like the place.", "Assert", "?Like", false),
    r("C2", "register", "shall in a rule", "The tenant shall pay on day one.", "Assert", "Pay", false),
    r("C2", "register", "hereby", "I hereby give you my word.", "Promise", "Give", false),
    r("C2", "register", "needless to say", "Needless to say, I will return the axe.", "Promise", "?Return", false),
    r("C2", "register", "suffice it to say", "Suffice it to say, I was not pleased.", "Assert", "Be", false),
    r("C2", "register", "that being said", "That being said, the price is fair.", "Assert", "Be", false),
    r("C2", "register", "I dare say", "I dare say the bread will be ready soon.", "Assert", "Be", false),
    r("C2", "register", "understatement", "The road is not unlike a river today.", "Assert", "Be", false),
    r("C2", "register", "irony", "Oh, what a pleasant surprise, another delay.", "Exclaim", "Be", false),
    r("C2", "register", "idiom with a proverb", "A stitch in time saves nine, they say.", "Assert", "?Save", false),
    r("C2", "register", "ellipsis of a whole clause", "I would, if I could.", "Assert", "-", false),
];

fn as_line(row: &Row) -> Line {
    Line {
        set: "checklist",
        function: row.area,
        construction: row.construction,
        text: row.example,
        act: row.act,
        pred: row.pred,
        meaning: "",
        reply: "answer",
    }
}

/// Whether the engine reads the example of a row as its act and predicate.
pub fn row_is_read(row: &Row) -> bool {
    is_read(&as_line(row))
}

fn yes(b: bool) -> &'static str {
    if b {
        "yes"
    } else {
        "no"
    }
}

/// Prints the table as TSV and the counts per level.
#[test]
fn checklist_tsv() {
    println!("level\tarea\tconstruction\texample\tread\twritten");
    let mut per: BTreeMap<&str, (usize, usize, usize)> = BTreeMap::new();
    for row in ROWS {
        let read = row_is_read(row);
        println!("{}\t{}\t{}\t{}\t{}\t{}", row.level, row.area, row.construction, row.example, yes(read), yes(row.written));
        let e = per.entry(row.level).or_default();
        e.0 += 1;
        e.1 += usize::from(read);
        e.2 += usize::from(row.written);
    }
    let (mut n, mut rd, mut wr) = (0, 0, 0);
    for level in LEVELS {
        let (t, r, w) = per.get(level).copied().unwrap_or_default();
        println!("#\t{level}\trows {t}\tread {r}\twritten {w}");
        n += t;
        rd += r;
        wr += w;
    }
    println!("#\tall\trows {n}\tread {rd}\twritten {wr}");
}

#[test]
fn checklist_is_well_formed() {
    let mut seen = std::collections::BTreeSet::new();
    let mut per: BTreeMap<&str, usize> = BTreeMap::new();
    for row in ROWS {
        assert!(LEVELS.contains(&row.level), "{}: level {}", row.example, row.level);
        assert!(super::b2c1::known_act(row.act), "{}: act {}", row.example, row.act);
        assert!(super::b2c1::known_pred(row.pred), "{}: pred {}", row.example, row.pred);
        assert!(!row.example.contains('\t') && !row.construction.contains('\t') && !row.area.contains('\t'));
        assert!(seen.insert(row.example), "duplicate example {}", row.example);
        *per.entry(row.level).or_default() += 1;
    }
    assert!(ROWS.len() >= 190, "{} rows", ROWS.len());
    for level in LEVELS {
        assert!(per.get(level).copied().unwrap_or(0) >= 20, "level {level}");
    }
}
