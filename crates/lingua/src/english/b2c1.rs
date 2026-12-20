//! The development corpus of typed English (packet 0L1).
//!
//! Each line is something a player at B2/C1 level of English might type to a
//! villager, with the meaning it must have. The meaning (act and predicate) was
//! written from what the line says before any run, and is never changed to match
//! what the analyser returns. For a clause inside a clause the predicate is the
//! one of the main assertion or question: for "If I had more money, I would rent
//! a room." it is the renting, and for a reported line ("She told me that you
//! were looking for a helper.") it is the reported clause, as the engine records
//! reported speech. A predicate that has no concept yet is written `?word` and
//! always counts as not read. A predicate of `-` is not asserted (a greeting, a
//! bare "yes").
//!
//! The act is the `Debug` name of an `Act` variant. `AskWh` alone means any
//! question word; `AskWh(Where)` means that one. Spelling is correct, except in
//! the casual lines (lower case, missing apostrophe, short forms), which are
//! about one line in twelve.
//!
//! The 120 lines of `languages/en/chat-english-baseline.tsv` are all here, once each: the
//! baseline lists "Do you have any bread?" twice (trade and follow-up), so the
//! follow-up set has a different line in its place. The baseline's "news and
//! opinions" lines are split between `news` and `opinion`; its "about oneself"
//! lines are `self`.
//!
//! Run the report with `cargo test -p lingua b2c1::tests::dev_report -- --nocapture`.

use super::*;
use std::collections::BTreeMap;

/// One line of the corpus with the meaning it must have, written before any run.
pub struct Line {
    pub set: &'static str,
    pub function: &'static str,
    pub construction: &'static str,
    pub text: &'static str,
    pub act: &'static str,
    pub pred: &'static str,
    pub meaning: &'static str,
    pub reply: &'static str,
}

#[allow(clippy::too_many_arguments)]
const fn l(
    set: &'static str,
    function: &'static str,
    construction: &'static str,
    text: &'static str,
    act: &'static str,
    pred: &'static str,
    meaning: &'static str,
    reply: &'static str,
) -> Line {
    Line { set, function, construction, text, act, pred, meaning, reply }
}

/// The sets a line may belong to.
pub const SETS: [&str; 12] = [
    "smalltalk",
    "intro",
    "place",
    "trade",
    "work",
    "news",
    "opinion",
    "self",
    "followup",
    "grammar-b2",
    "grammar-c1",
    "social",
];

/// The reply classes.
pub const REPLIES: [&str; 5] = ["answer", "honest-unknown", "social", "reaction", "repair"];

pub const DEV: &[Line] = &[
    // ---- smalltalk (baseline 12) ----
    l("smalltalk", "greet", "greeting", "Good morning!", "Greet", "-", "greet(morning)", "social"),
    l("smalltalk", "greet-ask-wellbeing", "greeting-plus-wh-question", "Hello there, how are you doing today?", "AskWh", "-", "greet; ask(how the listener is today)", "social"),
    l("smalltalk", "greet", "fixed-phrase", "Nice to meet you.", "Greet", "-", "greet(first meeting)", "social"),
    l("smalltalk", "ask-wellbeing", "wh-question", "How's it going?", "AskWh", "-", "ask(how things are going)", "social"),
    l("smalltalk", "remark-weather", "tag-question", "Lovely weather today, isn't it?", "Assert", "Be", "say(weather, lovely, today); invite agreement", "social"),
    l("smalltalk", "remark-day", "present-perfect", "It's been a long day.", "Assert", "Be", "say(the day has been long)", "reaction"),
    l("smalltalk", "hedge-politeness", "complement-clause", "I hope I'm not bothering you.", "Assert", "?Hope", "say(speaker hopes not to bother)", "social"),
    l("smalltalk", "ask-attention", "yes-no-question", "Sorry to interrupt, do you have a minute?", "AskIf", "Have", "apologise; ask(listener has a minute)", "answer"),
    l("smalltalk", "react", "predicate-adjective", "That's good to hear.", "Exclaim", "Be", "react(it is good news)", "reaction"),
    l("smalltalk", "remark-listener", "perception-verb", "You look busy.", "Assert", "Look", "say(listener looks busy)", "reaction"),
    l("smalltalk", "thank", "thanks-plus-compliment", "Thank you, that's very kind of you.", "Thank", "-", "thank; say(listener is kind)", "social"),
    l("smalltalk", "farewell", "fixed-phrase", "See you later!", "Farewell", "See", "farewell(see again later)", "social"),
    // smalltalk, new
    l("smalltalk", "greet", "greeting", "Hi!", "Greet", "-", "greet", "social"),
    l("smalltalk", "greet", "greeting-casual", "hey there", "Greet", "-", "greet", "social"),
    l("smalltalk", "greet", "greeting", "Good evening to you.", "Greet", "-", "greet(evening)", "social"),
    l("smalltalk", "greet", "greeting-casual", "morning!", "Greet", "-", "greet(morning)", "social"),
    l("smalltalk", "ask-wellbeing", "wh-question", "How are you?", "AskWh", "-", "ask(how the listener is)", "social"),
    l("smalltalk", "ask-wellbeing", "wh-question-casual", "hows it going mate", "AskWh", "-", "ask(how things are going)", "social"),
    l("smalltalk", "answer-wellbeing", "elliptical-question", "I'm fine, thanks. And you?", "Assert", "Be", "say(speaker is fine); ask(how the listener is)", "social"),
    l("smalltalk", "remark-weather", "exclamative", "What a lovely day!", "Exclaim", "Be", "exclaim(the day is lovely)", "reaction"),
    l("smalltalk", "remark-weather", "tag-question", "It's cold today, isn't it?", "Assert", "Be", "say(it is cold today); invite agreement", "reaction"),
    l("smalltalk", "farewell", "wish", "Have a good day!", "Farewell", "-", "farewell; wish(good day)", "social"),
    l("smalltalk", "farewell", "imperative", "Take care.", "Farewell", "-", "farewell; wish(safe)", "social"),
    l("smalltalk", "remark-weather", "continuous-aspect", "Nice weather we're having.", "Assert", "Be", "say(the weather is nice)", "reaction"),
    l("smalltalk", "greet", "ellipsis", "Long time no see!", "Greet", "See", "greet(not seen for a long time)", "social"),
    l("smalltalk", "ask-town", "yes-no-question", "Is it always this quiet here?", "AskIf", "Be", "ask(the town is always quiet)", "answer"),
    l("smalltalk", "ask-wellbeing", "yes-no-question", "Did you sleep well?", "AskIf", "Sleep", "ask(listener slept well)", "answer"),
    l("smalltalk", "ask-wellbeing", "ellipsis-casual", "busy day?", "AskIf", "Be", "ask(the day is busy)", "answer"),
    // ---- intro (baseline 12) ----
    l("intro", "ask-name", "wh-question", "What's your name?", "AskWh(What)", "Name", "ask(name of listener)", "answer"),
    l("intro", "tell-name", "copular", "My name is Pawel.", "Assert", "Name", "say(speaker's name is Pawel)", "social"),
    l("intro", "tell-arrival", "compound-sentence", "I'm new here, I arrived this morning.", "Assert", "Be", "say(speaker is new); say(arrived this morning)", "reaction"),
    l("intro", "ask-origin", "wh-question", "Where are you from?", "AskWh(Where)", "Be", "ask(origin of listener)", "answer"),
    l("intro", "ask-job", "wh-question-idiom", "What do you do for a living?", "AskWh(What)", "Do", "ask(listener's occupation)", "answer"),
    l("intro", "ask-duration", "present-perfect-question", "How long have you lived in this town?", "AskWh", "Live", "ask(duration of living in town)", "answer"),
    l("intro", "ask-family", "yes-no-question", "Do you have a family?", "AskIf", "Have", "ask(listener has family)", "answer"),
    l("intro", "tell-origin", "present-simple", "I come from a village in the north.", "Assert", "Come", "say(speaker comes from northern village)", "reaction"),
    l("intro", "tell-past-job", "used-to", "I used to be a carpenter before I came here.", "Assert", "Be", "say(speaker was a carpenter before)", "reaction"),
    l("intro", "ask-memory", "yes-no-question", "Do you remember my name?", "AskIf", "?Remember", "ask(listener remembers speaker's name)", "answer"),
    l("intro", "ask-identity", "wh-question", "Who is the man in red?", "AskWh(Who)", "Be", "ask(identity of man in red)", "answer"),
    l("intro", "ask-acquaintance", "yes-no-question", "Do you know the baker?", "AskIf", "Know", "ask(listener knows the baker)", "answer"),
    // intro, new
    l("intro", "tell-name", "copular-casual", "im Tom", "Assert", "Name", "say(speaker's name is Tom)", "social"),
    l("intro", "tell-name", "imperative-casual", "call me rook", "Assert", "Name", "say(speaker's name is Rook)", "social"),
    l("intro", "tell-name", "two-clauses", "My name is Anna and I'm a weaver.", "Assert", "Name", "say(name is Anna); say(speaker is weaver)", "social"),
    l("intro", "introduce", "greeting-plus-statement", "Pleased to meet you, I'm Tom.", "Greet", "-", "greet; say(speaker is Tom)", "social"),
    l("intro", "ask-acquaintance", "present-perfect-question", "Have we met before?", "AskIf", "Meet", "ask(speaker and listener have met)", "answer"),
    l("intro", "ask-role", "yes-no-question", "Are you the owner of this inn?", "AskIf", "Own", "ask(listener owns the inn)", "answer"),
    l("intro", "ask-identity", "wh-question", "Who are you?", "AskWh(Who)", "Be", "ask(identity of listener)", "answer"),
    l("intro", "tell-job", "copular", "I'm a traveller from the coast.", "Assert", "Be", "say(speaker is traveller from coast)", "reaction"),
    l("intro", "tell-purpose", "infinitive-purpose", "I'm here to find work.", "Assert", "Be", "say(speaker is here to find work)", "reaction"),
    l("intro", "ask-age", "wh-question", "How old are you?", "AskWh", "Be", "ask(age of listener)", "answer"),
    l("intro", "introduce", "demonstrative", "This is my brother.", "Assert", "Be", "say(this person is speaker's brother)", "social"),
    l("intro", "tell-home", "present-simple", "I live in the next village.", "Assert", "Live", "say(speaker lives in next village)", "reaction"),
    l("intro", "tell-experience", "present-perfect", "I've never been here before.", "Assert", "Be", "say(speaker has never been here)", "reaction"),
    l("intro", "ask-home", "yes-no-question-casual", "do you live here", "AskIf", "Live", "ask(listener lives here)", "answer"),
    // ---- place (baseline 12) ----
    l("place", "ask-where", "wh-question", "Where am I?", "AskWh(Where)", "Be", "ask(where is the speaker)", "answer"),
    l("place", "ask-name-place", "wh-question-passive", "What is this place called?", "AskWh(What)", "Name", "ask(name of this place)", "answer"),
    l("place", "ask-where", "modal-wh-question", "Where can I find the smith?", "AskWh(Where)", "Find", "ask(where, smith)", "answer"),
    l("place", "ask-route", "wh-question", "How do I get to the well?", "AskWh", "Go", "ask(way to the well)", "answer"),
    l("place", "ask-existence", "there-is-question", "Is there a shop nearby?", "AskIf", "Be", "ask(a shop exists nearby)", "answer"),
    l("place", "ask-where", "modal-wh-question", "Where could I sleep tonight?", "AskWh(Where)", "Sleep", "ask(where, sleep, tonight)", "answer"),
    l("place", "ask-where", "indirect-question", "Could you tell me where the nearest farm is?", "AskWh(Where)", "Be", "ask(where, nearest farm)", "answer"),
    l("place", "ask-who", "wh-subject-question", "Who runs this inn?", "AskWh(Who)", "?Run", "ask(who runs the inn)", "answer"),
    l("place", "ask-time", "wh-question", "What time is it?", "AskWh", "Be", "ask(the time)", "answer"),
    l("place", "ask-activity", "there-is-infinitive", "What is there to do around here?", "AskWh(What)", "Do", "ask(what can be done here)", "answer"),
    l("place", "ask-distance", "yes-no-question", "Is the forest far from here?", "AskIf", "Be", "ask(forest is far)", "answer"),
    l("place", "ask-route", "wh-question", "Which way is the river?", "AskWh(Where)", "Be", "ask(direction of river)", "answer"),
    // place, new
    l("place", "ask-where", "wh-question", "Where is the inn?", "AskWh(Where)", "Be", "ask(where, inn)", "answer"),
    l("place", "ask-where", "wh-question-casual", "wheres the smith", "AskWh(Where)", "Be", "ask(where, smith)", "answer"),
    l("place", "ask-safety", "yes-no-question", "Is the bridge safe?", "AskIf", "Be", "ask(bridge is safe)", "answer"),
    l("place", "ask-lodging", "there-is-question", "Is there a room free tonight?", "AskIf", "Be", "ask(a room is free tonight)", "answer"),
    l("place", "ask-where", "modal-wh-question", "Where can I buy a rope?", "AskWh(Where)", "Buy", "ask(where, buy rope)", "answer"),
    l("place", "ask-route", "polite-request", "Can you show me the way to the farm?", "Request", "?Show", "request(show the way to the farm)", "answer"),
    l("place", "ask-distance", "wh-question", "How far is the river?", "AskWh", "Be", "ask(distance to river)", "answer"),
    l("place", "ask-distance", "yes-no-question", "Is it far to the next town?", "AskIf", "Be", "ask(next town is far)", "answer"),
    l("place", "ask-route", "wh-question", "Which road leads to the mill?", "AskWh", "?Lead", "ask(which road leads to mill)", "answer"),
    l("place", "ask-route", "yes-no-question", "Does this road go to the farm?", "AskIf", "Go", "ask(road goes to farm)", "answer"),
    l("place", "ask-where", "wh-question", "Where does the river start?", "AskWh(Where)", "?Start", "ask(where, river starts)", "honest-unknown"),
    l("place", "ask-facility", "existential-relative", "Is there anywhere I can wash?", "AskIf", "Be", "ask(a place to wash exists)", "answer"),
    l("place", "ask-where", "polite-opening", "Excuse me, where is the nearest well?", "AskWh(Where)", "Be", "ask(where, nearest well)", "answer"),
    l("place", "ask-where", "embedded-question", "Do you know where I can find a bed for the night?", "AskWh(Where)", "Find", "ask(where, bed for the night)", "answer"),
    l("place", "ask-where", "ellipsis-casual", "any inn near here", "AskIf", "Be", "ask(an inn exists near here)", "answer"),
    // ---- trade (baseline 12; "Do you have any bread?" is here and not in followup) ----
    l("trade", "ask-stock", "yes-no-question", "Do you have any bread?", "AskIf", "Have", "ask(listener has bread)", "answer"),
    l("trade", "ask-price", "wh-question", "How much is a loaf of bread?", "AskWh(HowMuch)", "Cost", "ask(price of loaf of bread)", "answer"),
    l("trade", "refuse-price", "predicate-adjective", "That's too expensive.", "Refuse", "Buy", "refuse(buy at this price)", "reaction"),
    l("trade", "counter-offer", "polite-request", "Could you sell it to me for three coins?", "Request", "Sell", "request(sell it to speaker for 3 coins)", "reaction"),
    l("trade", "buy", "polite-want", "I'd like to buy two loaves, please.", "Request", "Buy", "request(buy 2 loaves)", "answer"),
    l("trade", "ask-stock", "wh-question", "What else do you sell?", "AskWh(What)", "Sell", "ask(what else is sold)", "answer"),
    l("trade", "tell-funds", "present-simple", "I only have ten coins on me.", "Assert", "Have", "say(speaker has 10 coins)", "reaction"),
    l("trade", "ask-credit", "modal-question", "Can I pay you tomorrow?", "Request", "Pay", "request(pay tomorrow)", "answer"),
    l("trade", "offer-goods", "offer-plus-question", "I have some hides, would you buy them?", "Offer", "Sell", "offer(sell hides)", "answer"),
    l("trade", "ask-price", "conditional-question", "How much would you give me for a hide?", "AskWh(HowMuch)", "Give", "ask(price offered for hide)", "answer"),
    l("trade", "change-order", "discourse-marker", "Never mind, I'll take just one loaf.", "Request", "Take", "request(take 1 loaf)", "answer"),
    l("trade", "hand-over", "formula", "Here you are.", "Offer", "Give", "give(coins)", "reaction"),
    // trade, new
    l("trade", "ask-price", "wh-question", "How much for the bread?", "AskWh(HowMuch)", "Cost", "ask(price of bread)", "answer"),
    l("trade", "ask-price", "wh-question", "What does a loaf cost?", "AskWh(HowMuch)", "Cost", "ask(price of loaf)", "answer"),
    l("trade", "ask-price", "wh-question-casual", "how much for 2 eggs", "AskWh(HowMuch)", "Cost", "ask(price of 2 eggs)", "answer"),
    l("trade", "counter-offer", "future-offer", "I'll give you two coins for it.", "Propose", "Pay", "propose(pay 2 coins)", "answer"),
    l("trade", "counter-offer", "modal-question", "Can you do it for one coin?", "Propose", "Sell", "propose(sell for 1 coin)", "answer"),
    l("trade", "counter-offer", "conditional-question", "Would you take five coins for the saw?", "Propose", "Pay", "propose(pay 5 coins for saw)", "answer"),
    l("trade", "accept-deal", "future-decision", "I'll take it.", "Accept", "-", "accept(the offer)", "reaction"),
    l("trade", "accept-deal", "single-word", "Deal.", "Accept", "-", "accept(the deal)", "reaction"),
    l("trade", "accept-deal", "future-decision-casual", "ill take it", "Accept", "-", "accept(the offer)", "reaction"),
    l("trade", "refuse-price", "excuse", "No thanks, too much for me.", "Refuse", "Buy", "refuse(buy at this price)", "reaction"),
    l("trade", "refuse-price", "ellipsis-casual", "too pricey", "Refuse", "Buy", "refuse(buy at this price)", "reaction"),
    l("trade", "refuse-price", "hedged-inability", "I'm afraid I can't afford it.", "Refuse", "Buy", "refuse(buy; speaker lacks money)", "reaction"),
    l("trade", "ask-buying", "yes-no-question", "Do you buy hides?", "AskIf", "Buy", "ask(listener buys hides)", "answer"),
    l("trade", "offer-goods", "infinitive-want", "I want to sell this knife.", "Offer", "Sell", "offer(sell knife)", "answer"),
    l("trade", "buy", "polite-want", "I'd like two eggs and some milk.", "Request", "Give", "request(give 2 eggs and milk)", "answer"),
    l("trade", "ask-stock", "have-got", "Have you got any salt?", "AskIf", "Have", "ask(listener has salt)", "answer"),
    l("trade", "ask-stock", "ellipsis-casual", "got any bread", "AskIf", "Have", "ask(listener has bread)", "answer"),
    l("trade", "buy", "imperative", "Give me a loaf of bread.", "Request", "Give", "request(give 1 loaf)", "answer"),
    l("trade", "ask-inspect", "modal-question", "Can I see the knife?", "Request", "See", "request(see the knife)", "answer"),
    l("trade", "ask-price", "yes-no-question", "Is that your best price?", "AskIf", "Be", "ask(this is the lowest price)", "answer"),
    l("trade", "thank", "abbreviation-casual", "thx", "Thank", "-", "thank", "social"),
    // ---- work (baseline 12) ----
    l("work", "seek-work", "present-continuous", "I'm looking for work.", "Assert", "Look", "say(speaker seeks work)", "answer"),
    l("work", "offer-help", "relative-there-is", "Is there anything I could help you with?", "Offer", "HelpV", "offer(help)", "answer"),
    l("work", "ask-work", "relative-clause", "Do you know anyone who needs a hand?", "AskIf", "Know", "ask(listener knows who needs help)", "answer"),
    l("work", "offer-skill", "conditional-1", "I can chop wood if you need some.", "Offer", "Cut", "offer(cut wood, if needed)", "answer"),
    l("work", "ask-pay", "conditional-question", "How much would you pay me for a day's work?", "AskWh(HowMuch)", "Pay", "ask(pay for a day's work)", "answer"),
    l("work", "borrow", "polite-request", "Could I borrow an axe?", "Request", "Borrow", "request(borrow axe)", "answer"),
    l("work", "promise", "promise-plus-future", "I'll bring it back tomorrow, I promise.", "Promise", "Bring", "promise(bring back tomorrow)", "reaction"),
    l("work", "ask-tasks", "infinitive-passive", "What needs to be done in this town?", "AskWh(What)", "Need", "ask(what needs doing in town)", "answer"),
    l("work", "report-done", "present-perfect", "I've finished the job.", "Assert", "?Finish", "say(speaker has finished the job)", "reaction"),
    l("work", "ask-favour", "polite-request", "Could you do me a favour?", "Request", "Do", "request(do speaker a favour)", "answer"),
    l("work", "tell-need", "coordination", "I need a place to stay and something to eat.", "Assert", "Need", "say(speaker needs lodging and food)", "answer"),
    l("work", "ask-loan", "polite-gerund", "Would you mind lending me a few coins?", "Request", "Lend", "request(lend a few coins)", "answer"),
    // work, new
    l("work", "ask-work", "yes-no-question", "Do you have any work for me?", "AskIf", "Have", "ask(listener has work for speaker)", "answer"),
    l("work", "ask-work", "ellipsis-casual", "any work going", "AskIf", "Have", "ask(work is available)", "answer"),
    l("work", "ask-need", "yes-no-question", "Can you use some help?", "AskIf", "Need", "ask(listener needs help)", "answer"),
    l("work", "offer-skill", "modal-statement", "I can build a wall.", "Offer", "Build", "offer(build wall)", "answer"),
    l("work", "offer-skill", "modal-casual", "i can chop wood", "Offer", "Cut", "offer(cut wood)", "answer"),
    l("work", "tell-skill", "copular", "I'm a good builder.", "Assert", "Be", "say(speaker is a good builder)", "reaction"),
    l("work", "ask-start", "wh-question", "When do I start?", "AskWh(When)", "?Start", "ask(when to start)", "answer"),
    l("work", "ask-pay", "wh-question", "What does the job pay?", "AskWh(HowMuch)", "Pay", "ask(pay of the job)", "answer"),
    l("work", "offer-price", "future-offer", "I'll do it for ten coins.", "Offer", "Do", "offer(do the job for 10 coins)", "answer"),
    l("work", "take-up", "promise-plus-future", "I will kill the boar.", "Promise", "?Kill", "promise(kill the boar)", "reaction"),
    l("work", "take-up", "modal-casual", "i can kill the boar", "Offer", "?Kill", "offer(kill the boar)", "answer"),
    l("work", "take-up", "opener-statement", "Yes, I will kill the boar for 15 coins.", "Promise", "?Kill", "promise(kill the boar for 15 coins)", "reaction"),
    l("work", "ask-contact", "wh-question", "Who do I talk to about the farm work?", "AskWh(Who)", "?Talk", "ask(whom to talk to about farm work)", "answer"),
    l("work", "report-done", "past-simple", "I finished the wall this morning.", "Assert", "Build", "say(wall was built this morning)", "reaction"),
    l("work", "offer-skill", "modal-statement", "I can start tomorrow.", "Offer", "?Start", "offer(start tomorrow)", "answer"),
    l("work", "offer-help", "offer-question", "Do you need a hand with the harvest?", "Offer", "HelpV", "offer(help with harvest)", "answer"),
    l("work", "ask-permission", "modal-question", "Can I work here for a few days?", "Request", "WorkV", "request(work here some days)", "answer"),
    l("work", "offer-price", "future-offer", "I'll work for food and a bed.", "Offer", "WorkV", "offer(work for food and bed)", "answer"),
    // ---- news (baseline 8) ----
    l("news", "ask-news", "wh-question", "What's new in town?", "AskWh(What)", "Be", "ask(what is new)", "answer"),
    l("news", "ask-news", "present-perfect-question", "Has anything interesting happened lately?", "AskIf", "?Happen", "ask(something interesting happened lately)", "answer"),
    l("news", "ask-who", "wh-question", "Who is in charge here?", "AskWh(Who)", "Be", "ask(who is in charge)", "answer"),
    l("news", "report-heard", "reported-speech", "I heard there was some trouble at the farm.", "Assert", "Be", "say(trouble at the farm; heard)", "reaction"),
    l("news", "ask-gossip", "present-continuous-question", "What are people talking about these days?", "AskWh(What)", "?Talk", "ask(topic of talk)", "answer"),
    l("news", "ask-weather", "yes-no-question", "Is winter hard here?", "AskIf", "Be", "ask(winter is hard)", "answer"),
    l("news", "ask-notices", "wh-question", "What is on the notice board?", "AskWh(What)", "Be", "ask(what is on notice board)", "answer"),
    l("news", "ask-safety", "yes-no-question", "Is it safe here at night?", "AskIf", "Be", "ask(it is safe at night)", "answer"),
    // news, new
    l("news", "ask-news", "yes-no-question", "Is there any news from the north?", "AskIf", "Be", "ask(there is news from north)", "answer"),
    l("news", "ask-events", "wh-question", "What happened at the farm?", "AskWh(What)", "?Happen", "ask(what happened at farm)", "answer"),
    l("news", "ask-who", "wh-question", "Who is the mayor?", "AskWh(Who)", "Be", "ask(identity of mayor)", "answer"),
    l("news", "ask-events", "yes-no-question", "Did anyone get hurt?", "AskIf", "?Hurt", "ask(anyone was hurt)", "honest-unknown"),
    l("news", "report-heard", "reported-speech", "I heard the bridge is broken.", "Assert", "Be", "say(bridge is broken; heard)", "reaction"),
    l("news", "report-heard", "reported-speech", "They say the mayor is leaving.", "Assert", "?Leave", "say(mayor is leaving; heard)", "reaction"),
    l("news", "ask-rumour", "embedded-question", "Is it true that the baker is leaving town?", "AskIf", "?Leave", "ask(baker is leaving town)", "honest-unknown"),
    l("news", "ask-events", "wh-question", "When is the next market?", "AskWh(When)", "Be", "ask(when is next market)", "answer"),
    l("news", "ask-events", "present-perfect-question", "Has the harvest started?", "AskIf", "?Start", "ask(harvest has started)", "answer"),
    l("news", "ask-notices", "wh-question", "What's on the board today?", "AskWh(What)", "Be", "ask(what is on board today)", "answer"),
    l("news", "ask-guards", "there-are-question", "Are there any guards in town?", "AskIf", "Be", "ask(guards exist in town)", "answer"),
    l("news", "ask-events", "yes-no-question", "Was there a fire last night?", "AskIf", "Be", "ask(a fire last night)", "answer"),
    l("news", "report-heard", "reported-speech", "Someone told me the mill burned down.", "Assert", "?Burn", "say(mill burned; heard)", "reaction"),
    l("news", "ask-building", "passive-progressive", "Is anything being built?", "AskIf", "Build", "ask(something is being built)", "answer"),
    l("news", "ask-news", "ellipsis-casual", "anything new", "AskIf", "Be", "ask(there is anything new)", "answer"),
    // ---- opinion (baseline 4) ----
    l("opinion", "ask-opinion", "wh-question", "What do you think about the mayor?", "AskWh(What)", "?Think", "ask(listener's view of mayor)", "honest-unknown"),
    l("opinion", "ask-preference", "gerund-question", "Do you like living here?", "AskIf", "?Like", "ask(listener likes living here)", "answer"),
    l("opinion", "ask-opinion", "reciprocal", "Do people here get along with each other?", "AskIf", "?Agree", "ask(people get along)", "answer"),
    l("opinion", "ask-advice", "modal-wh-conditional", "Who should I talk to if I want to settle here?", "AskWh(Who)", "?Talk", "ask(whom to talk to for settling)", "answer"),
    // opinion, new
    l("opinion", "ask-forecast", "embedded-question", "Do you think it will rain tomorrow?", "AskIf", "?Rain", "ask(it will rain tomorrow)", "honest-unknown"),
    l("opinion", "give-opinion", "opinion-verb", "I think the bread is good.", "Assert", "Be", "say(bread is good; think)", "reaction"),
    l("opinion", "ask-opinion", "wh-question", "What do you think of this place?", "AskWh(What)", "?Think", "ask(listener's view of place)", "answer"),
    l("opinion", "ask-preference", "yes-no-question", "Do you like your work?", "AskIf", "?Like", "ask(listener likes work)", "answer"),
    l("opinion", "give-opinion", "negated-verb", "I don't like the mayor.", "Assert", "?Like", "say(speaker dislikes mayor)", "reaction"),
    l("opinion", "ask-quality", "idiom", "Is the bread any good?", "AskIf", "Be", "ask(bread is good)", "answer"),
    l("opinion", "give-opinion", "fronted-adverbial", "In my opinion, the bridge is dangerous.", "Assert", "Be", "say(bridge is dangerous)", "reaction"),
    l("opinion", "give-opinion", "hedged-clause", "I'm not sure the baker is right.", "Assert", "Be", "say(doubt that baker is right)", "reaction"),
    l("opinion", "ask-preference", "alternative-question", "Which do you prefer, bread or fish?", "AskWh(What)", "?Prefer", "ask(bread or fish preferred)", "answer"),
    l("opinion", "give-opinion", "comparative", "The inn is better than the farm.", "Assert", "Be", "say(inn is better than farm)", "reaction"),
    l("opinion", "agree", "verb-with-preposition", "I agree with you.", "Assert", "?Agree", "agree", "reaction"),
    l("opinion", "agree", "predicate-adjective", "That's a good idea.", "Assert", "Be", "say(that is a good idea)", "reaction"),
    l("opinion", "give-opinion", "raising-verb", "It seems quiet here.", "Assert", "?Seem", "say(it seems quiet)", "reaction"),
    l("opinion", "give-opinion", "superlative-relative", "This town is the best place I've ever lived in.", "Assert", "Be", "say(town is the best place lived in)", "reaction"),
    l("opinion", "ask-safety", "infinitive-adjective", "Is the water safe to drink?", "AskIf", "Be", "ask(water is safe to drink)", "answer"),
    l("opinion", "seek-agreement", "negative-question", "Don't you think it's too expensive?", "AskIf", "Be", "ask(listener thinks it is too expensive)", "reaction"),
    l("opinion", "give-opinion", "clipped-casual", "dunno about the mayor", "Assert", "Know", "say(speaker does not know about mayor)", "reaction"),
    l("opinion", "give-opinion", "clipped-casual", "nice place tho", "Assert", "Be", "say(place is nice)", "reaction"),
    // ---- self (baseline 12) ----
    l("self", "tell-state", "predicate-adjective", "I'm hungry.", "Assert", "Be", "say(speaker is hungry)", "reaction"),
    l("self", "tell-state", "coordination", "I'm tired and I need to rest.", "Assert", "Be", "say(speaker is tired); say(needs rest)", "reaction"),
    l("self", "tell-loss", "past-simple", "I lost my axe in the forest.", "Assert", "?Lose", "say(speaker lost axe in forest)", "reaction"),
    l("self", "tell-knowledge", "negated-verb", "I don't know anyone here.", "Assert", "Know", "say(speaker knows nobody)", "reaction"),
    l("self", "tell-inability", "hedged-modal", "I'm afraid I can't pay you right now.", "Assert", "Pay", "say(speaker cannot pay now)", "reaction"),
    l("self", "tell-state", "opinion-verb", "I think I'm lost.", "Assert", "Be", "say(speaker is lost; think)", "reaction"),
    l("self", "tell-feeling", "present-simple", "I like this place.", "Assert", "?Like", "say(speaker likes this place)", "reaction"),
    l("self", "tell-feeling", "noun-clause", "I don't like the way he looked at me.", "Assert", "?Like", "say(speaker dislikes how he looked)", "reaction"),
    l("self", "apologise", "apology-plus-reason", "I'm sorry, I didn't mean to be rude.", "Apologize", "-", "apologise; say(did not mean rudeness)", "social"),
    l("self", "agree", "predicate-adjective", "You're right.", "Assert", "Be", "say(listener is right)", "reaction"),
    l("self", "disagree", "present-simple", "I disagree.", "Assert", "?Disagree", "say(speaker disagrees)", "reaction"),
    l("self", "repair", "cleft-negated", "That's not what I meant.", "Assert", "?Mean", "say(not what speaker meant)", "repair"),
    // self, new
    l("self", "tell-funds", "negated-verb", "I have no money.", "Assert", "Have", "say(speaker has no money)", "reaction"),
    l("self", "tell-funds", "ellipsis-casual", "cant pay rn", "Assert", "Pay", "say(speaker cannot pay now)", "reaction"),
    l("self", "tell-need", "present-simple", "I need a bed for the night.", "Assert", "Need", "say(speaker needs bed for night)", "answer"),
    l("self", "tell-state", "predicate-adjective", "I'm cold.", "Assert", "Be", "say(speaker is cold)", "reaction"),
    l("self", "tell-state", "ellipsis-casual", "im starving", "Assert", "Be", "say(speaker is very hungry)", "reaction"),
    l("self", "tell-loss", "modal-negated", "I can't find my key.", "Assert", "Find", "say(speaker cannot find key)", "reaction"),
    l("self", "tell-knowledge", "negated-verb", "I don't understand.", "Assert", "?Understand", "say(speaker does not understand)", "repair"),
    l("self", "tell-search", "present-continuous", "I'm looking for my brother.", "Assert", "Look", "say(speaker looks for brother)", "answer"),
    l("self", "tell-wish", "infinitive-want", "I want to go home.", "Assert", "Want", "say(speaker wants to go home)", "reaction"),
    l("self", "tell-state", "perception-verb", "I feel sick.", "Assert", "?Feel", "say(speaker feels sick)", "reaction"),
    l("self", "tell-loss", "present-perfect", "I have lost my bag.", "Assert", "?Lose", "say(speaker lost bag)", "reaction"),
    l("self", "tell-event", "passive-past", "I was robbed on the road.", "Assert", "?Rob", "say(speaker was robbed)", "reaction"),
    l("self", "tell-state", "past-negated", "I didn't sleep last night.", "Assert", "Sleep", "say(speaker did not sleep last night)", "reaction"),
    l("self", "tell-origin", "negated-copular", "I'm not from around here.", "Assert", "Be", "say(speaker is not local)", "reaction"),
    l("self", "tell-journey", "present-perfect-continuous", "I've been travelling for three days.", "Assert", "?Travel", "say(speaker has travelled 3 days)", "reaction"),
    // ---- followup (baseline 11 + one replacing the duplicate) ----
    l("followup", "ask-price", "elliptical-question", "And how much is it?", "AskWh(HowMuch)", "Cost", "ask(price of it)", "answer"),
    l("followup", "ask-reason", "one-word-question", "Why?", "AskWh(Why)", "-", "ask(why)", "answer"),
    l("followup", "ask-confirm", "one-word-question", "Really?", "AskIf", "-", "ask(is it true)", "answer"),
    l("followup", "ask-clarify", "wh-question", "What do you mean?", "Clarify", "-", "ask(meaning of last line)", "repair"),
    l("followup", "ask-repeat", "modal-question", "Can you say that again?", "Request", "Say", "request(say again)", "repair"),
    l("followup", "ask-confirm", "yes-no-question", "Are you sure?", "AskIf", "Be", "ask(listener is sure)", "answer"),
    l("followup", "accept", "one-word", "Yes.", "Accept", "-", "accept", "reaction"),
    l("followup", "refuse", "polite-refusal", "No, thank you.", "Refuse", "-", "refuse", "reaction"),
    l("followup", "defer", "ellipsis", "Maybe later.", "Propose", "-", "defer(later)", "reaction"),
    l("followup", "return-question", "ellipsis", "And you?", "AskWh", "-", "ask(same of listener)", "answer"),
    l("followup", "withdraw", "discourse-marker", "Never mind.", "Exclaim", "-", "withdraw(last request)", "reaction"),
    l("followup", "ask-stock", "yes-no-question", "Do you have any eggs then?", "AskIf", "Have", "ask(listener has eggs)", "answer"),
    // followup, new
    l("followup", "ask-more", "ellipsis-wh", "What about the eggs?", "AskWh", "-", "ask(about eggs)", "answer"),
    l("followup", "ask-more", "ellipsis", "And the milk?", "AskIf", "-", "ask(about milk)", "answer"),
    l("followup", "ask-clarify", "apology-plus-statement", "Sorry, I didn't catch that.", "Clarify", "-", "ask(say again)", "repair"),
    l("followup", "ask-repeat", "polite-request", "Could you repeat that, please?", "Request", "Say", "request(repeat)", "repair"),
    l("followup", "accept", "polite-acceptance", "Yes, please.", "Accept", "-", "accept", "reaction"),
    l("followup", "refuse", "excuse", "No, not today.", "Refuse", "-", "refuse(today)", "reaction"),
    l("followup", "accept", "decision", "OK, I'll take it.", "Accept", "-", "accept(offer)", "reaction"),
    l("followup", "ask-repeat", "wh-question", "What did you say?", "AskWh(What)", "Say", "ask(what listener said)", "repair"),
    l("followup", "ask-clarify", "elliptical-question", "Which one?", "Clarify", "-", "ask(which one is meant)", "repair"),
    l("followup", "ask-reason", "idiom", "How come?", "AskWh(Why)", "-", "ask(why)", "answer"),
    l("followup", "ask-confirm", "tag-ellipsis", "Is that so?", "AskIf", "-", "ask(is it so)", "answer"),
    l("followup", "continue", "imperative", "Go on.", "Request", "Say", "request(continue speaking)", "answer"),
    l("followup", "ask-clarify", "one-word-casual", "huh?", "Clarify", "-", "ask(say again)", "repair"),
    l("followup", "accept", "one-word-casual", "yep", "Accept", "-", "accept", "reaction"),
    l("followup", "refuse", "one-word-casual", "nope", "Refuse", "-", "refuse", "reaction"),
    // ---- grammar-b2 (baseline 12) ----
    l("grammar-b2", "tell-journey", "present-perfect-continuous", "I have been walking since dawn.", "Assert", "?Walk", "say(speaker has walked since dawn)", "reaction"),
    l("grammar-b2", "report-heard", "passive-reporting", "I was told that the inn serves hot meals.", "Assert", "?Serve", "say(inn serves hot meals; heard)", "reaction"),
    l("grammar-b2", "tell-plan", "conditional-2", "If I had more money, I would rent a room.", "Assert", "?Rent", "say(speaker would rent room if richer)", "reaction"),
    l("grammar-b2", "tell-plan", "conditional-1", "If it rains tomorrow, I will stay here.", "Assert", "Stay", "say(speaker will stay if it rains)", "reaction"),
    l("grammar-b2", "report-heard", "relative-clause-reported", "The man who sold me this bread said you could help me.", "Assert", "HelpV", "say(listener could help speaker; heard from the man)", "reaction"),
    l("grammar-b2", "ask-status", "indirect-question", "I wonder whether the shop is still open.", "AskIf", "Open", "ask(shop is still open)", "answer"),
    l("grammar-b2", "ask-status", "embedded-question", "Do you know if the smith is working today?", "AskIf", "WorkV", "ask(smith is working today)", "answer"),
    l("grammar-b2", "tell-regret", "modal-perfect", "I should have come earlier.", "Assert", "Come", "say(speaker should have come earlier)", "reaction"),
    l("grammar-b2", "ask-confirm", "tag-question-passive", "The bridge was built last year, wasn't it?", "AskIf", "Build", "ask(bridge was built last year)", "answer"),
    l("grammar-b2", "tell-plan", "going-to-future", "I am going to look for a job tomorrow.", "Assert", "Look", "say(speaker will look for job tomorrow)", "reaction"),
    l("grammar-b2", "report-heard", "reported-speech", "She told me that you were looking for a helper.", "Assert", "Look", "say(listener was looking for helper; heard from her)", "reaction"),
    l("grammar-b2", "tell-state", "present-perfect-negated", "I haven't eaten anything since yesterday.", "Assert", "Eat", "say(speaker has not eaten since yesterday)", "reaction"),
    // grammar-b2, new
    l("grammar-b2", "promise", "conditional-1", "If I find the key, I'll give it to you.", "Promise", "Give", "promise(give key if found)", "reaction"),
    l("grammar-b2", "advise", "conditional-2", "If I were you, I would ask the smith.", "Assert", "Ask", "advise(ask the smith)", "reaction"),
    l("grammar-b2", "tell-regret", "conditional-3", "If you had told me, I would have come.", "Assert", "Come", "say(speaker would have come if told)", "reaction"),
    l("grammar-b2", "tell-regret", "mixed-conditional", "If I had left earlier, I would be at home now.", "Assert", "Be", "say(speaker would be home if left earlier)", "reaction"),
    l("grammar-b2", "tell-plan", "unless-clause", "Unless it rains, we will start tomorrow.", "Assert", "?Start", "say(we start tomorrow unless rain)", "reaction"),
    l("grammar-b2", "deduce", "modal-deduction", "You must be tired after the road.", "Assert", "Be", "infer(listener is tired)", "reaction"),
    l("grammar-b2", "deduce", "modal-deduction-negative", "He can't be the mayor, he is too young.", "Assert", "Be", "infer(he is not the mayor)", "reaction"),
    l("grammar-b2", "deduce", "modal-possibility", "That might be the smith.", "Assert", "Be", "guess(that is the smith)", "reaction"),
    l("grammar-b2", "deduce", "modal-perfect-deduction", "She must have left already.", "Assert", "?Leave", "infer(she has left)", "reaction"),
    l("grammar-b2", "report-heard", "reported-speech-backshift", "The baker said that he would be here tomorrow.", "Assert", "Be", "say(baker will be here tomorrow; heard)", "reaction"),
    l("grammar-b2", "report-heard", "reported-question", "He asked me where I was going.", "Assert", "Ask", "say(he asked where speaker was going)", "reaction"),
    l("grammar-b2", "report-heard", "reported-command", "She told me not to go to the forest.", "Assert", "Tell", "say(she told speaker not to go to forest)", "reaction"),
    l("grammar-b2", "ask-time", "indirect-question", "Could you tell me what time the shop opens?", "AskWh(When)", "Open", "ask(when shop opens)", "answer"),
    l("grammar-b2", "tell-knowledge", "negated-embedded-question", "I don't know where he lives.", "Assert", "Know", "say(speaker does not know where he lives)", "reaction"),
    l("grammar-b2", "ask-memory", "embedded-question", "Do you remember who sold you the axe?", "AskWh(Who)", "Sell", "ask(who sold the axe)", "answer"),
    l("grammar-b2", "tell-fact", "non-defining-relative", "The smith, who lives by the river, is away.", "Assert", "Be", "say(smith is away; smith lives by river)", "reaction"),
    l("grammar-b2", "tell-fact", "defining-relative", "This is the road that leads to the farm.", "Assert", "?Lead", "say(this road leads to farm)", "reaction"),
    l("grammar-b2", "tell-fact", "passive-past", "The wall was repaired last week.", "Assert", "?Repair", "say(wall was repaired last week)", "reaction"),
    l("grammar-b2", "tell-fact", "passive-present", "Bread is baked every morning.", "Assert", "?Bake", "say(bread is baked every morning)", "reaction"),
    l("grammar-b2", "tell-fact", "present-perfect-passive", "The bridge has been closed since the storm.", "Assert", "?Close", "say(bridge has been closed since storm)", "reaction"),
    l("grammar-b2", "tell-duration", "present-perfect-for", "I've lived here for ten years.", "Assert", "Live", "say(speaker has lived here 10 years)", "reaction"),
    l("grammar-b2", "tell-past-habit", "used-to", "I used to work on a farm.", "Assert", "WorkV", "say(speaker worked on a farm formerly)", "reaction"),
    l("grammar-b2", "suggest", "negative-question", "Why don't you ask the baker?", "Propose", "Ask", "propose(ask the baker)", "reaction"),
    l("grammar-b2", "tell-preference", "would-rather", "I'd rather stay here tonight.", "Assert", "Stay", "say(speaker prefers to stay tonight)", "reaction"),
    l("grammar-b2", "tell-knowledge", "neither-nor", "Neither the baker nor the smith knows him.", "Assert", "Know", "say(neither baker nor smith knows him)", "reaction"),
    l("grammar-b2", "tell-event", "past-continuous", "I was about to leave when you came.", "Assert", "?Leave", "say(speaker was about to leave)", "reaction"),
    l("grammar-b2", "tell-plan", "future-perfect", "By tomorrow I will have finished the work.", "Assert", "?Finish", "say(speaker will have finished by tomorrow)", "reaction"),
    // ---- grammar-c1 (baseline 12) ----
    l("grammar-c1", "request-favour", "hedged-past-continuous", "I was wondering if you could possibly spare some bread.", "Request", "Give", "request(spare some bread), hedged", "answer"),
    l("grammar-c1", "tell-regret", "inverted-conditional-3", "Had I known the prices, I would have brought more coins.", "Assert", "Bring", "say(speaker would have brought more coins)", "reaction"),
    l("grammar-c1", "tell-state", "hedged-discourse-marker", "To be honest, I'm not quite sure what I'm looking for.", "Assert", "Know", "say(speaker is unsure what he seeks)", "reaction"),
    l("grammar-c1", "tell-opinion", "hedged-qualifier", "As far as I can tell, nobody here trusts strangers.", "Assert", "?Trust", "say(nobody trusts strangers; hedged)", "reaction"),
    l("grammar-c1", "decline-topic", "would-rather-negated", "I'd rather not talk about it, if you don't mind.", "Refuse", "?Talk", "refuse(talk about it)", "reaction"),
    l("grammar-c1", "promise", "it-extraposition", "It goes without saying that I'll pay you back.", "Promise", "Pay", "promise(pay back)", "reaction"),
    l("grammar-c1", "tell-state", "negative-inversion", "Not only am I hungry, but I'm also exhausted.", "Assert", "Be", "say(speaker is hungry and exhausted)", "reaction"),
    l("grammar-c1", "tell-need", "pseudo-cleft", "What I really need is a warm bed and a decent meal.", "Assert", "Need", "say(speaker needs warm bed and decent meal)", "answer"),
    l("grammar-c1", "tell-regret", "can't-help-gerund", "I can't help thinking that I've made a mistake coming here.", "Assert", "?Regret", "say(speaker regrets coming)", "reaction"),
    l("grammar-c1", "ask-permission", "conditional-polite", "Would it be all right if I waited here until the rain stops?", "Request", "Stay", "request(wait here until rain stops)", "answer"),
    l("grammar-c1", "tell-inference", "hedged-inference", "I gather you've been running this place for quite a while.", "Assert", "?Run", "infer(listener has run the place long)", "reaction"),
    l("grammar-c1", "ask-price", "idiom-plus-question", "Let's cut to the chase: what's your best price?", "AskWh(HowMuch)", "Cost", "ask(best price)", "answer"),
    // grammar-c1, new
    l("grammar-c1", "tell-event", "negative-inversion", "Hardly had I arrived when it began to rain.", "Assert", "?Arrive", "say(rain began as speaker arrived)", "reaction"),
    l("grammar-c1", "tell-experience", "negative-inversion", "Never have I seen such a crowd.", "Assert", "See", "say(speaker has never seen such a crowd)", "reaction"),
    l("grammar-c1", "refuse", "negative-inversion-modal", "Under no circumstances would I sell the field.", "Refuse", "Sell", "refuse(sell the field)", "reaction"),
    l("grammar-c1", "tell-ignorance", "negative-inversion", "Little did I know that the road was closed.", "Assert", "Know", "say(speaker did not know road was closed)", "reaction"),
    l("grammar-c1", "correct", "it-cleft", "It was the baker who told me, not the smith.", "Assert", "Tell", "say(baker told speaker, not smith)", "reaction"),
    l("grammar-c1", "complain", "it-cleft", "It is the price that bothers me, not the bread.", "Assert", "?Bother", "say(price bothers speaker)", "reaction"),
    l("grammar-c1", "tell-impression", "wh-cleft", "What surprised me was how quiet the town is.", "Assert", "?Surprise", "say(quiet town surprised speaker)", "reaction"),
    l("grammar-c1", "bargain", "inverted-conditional-2", "Were you to lower the price, I would buy two.", "Assert", "Buy", "say(speaker would buy 2 if price lower)", "answer"),
    l("grammar-c1", "offer-help", "inverted-conditional-1", "Should you need anything, just ask.", "Offer", "HelpV", "offer(help if needed)", "reaction"),
    l("grammar-c1", "ask-permission", "hedged-request", "Not that I mind, but could we sit down?", "Request", "?Sit", "request(sit down)", "answer"),
    l("grammar-c1", "tell-surprise", "hedged-past-modal", "I would have thought the road would be busier.", "Assert", "Be", "say(speaker expected road busier)", "reaction"),
    l("grammar-c1", "ask-hypothetical", "hypothetical-wh-question", "Supposing the bridge were closed, how would we get across?", "AskWh", "?Cross", "ask(how to cross if bridge closed)", "answer"),
    l("grammar-c1", "tell-fact", "participle-clause", "The harvest having failed, many left the town.", "Assert", "?Leave", "say(many left because harvest failed)", "reaction"),
    l("grammar-c1", "tell-event", "perfect-participle-clause", "Having spent all my coins, I had to walk home.", "Assert", "?Walk", "say(speaker walked home having no coins)", "reaction"),
    l("grammar-c1", "tell-opinion", "negative-inversion", "Seldom does one meet such an honest trader.", "Assert", "Meet", "say(honest traders are rare)", "reaction"),
    l("grammar-c1", "tell-trust", "contrast-cleft", "It's not that I don't trust you, it's just that I'm cautious.", "Assert", "?Trust", "say(speaker trusts but is cautious)", "reaction"),
    l("grammar-c1", "ask-info", "hedged-question", "Might I ask what you are building?", "AskWh(What)", "Build", "ask(what is being built)", "answer"),
    l("grammar-c1", "tell-opinion", "counterfactual-it-weren't-for", "If it weren't for the baker, we would all be hungry.", "Assert", "Be", "say(all would be hungry without baker)", "reaction"),
    l("grammar-c1", "request-favour", "conditional-politeness", "I'd be grateful if you could keep my bag for a while.", "Request", "?Keep", "request(keep speaker's bag)", "answer"),
    l("grammar-c1", "tell-rumour", "passive-reporting", "It is said that the mayor is not to be trusted.", "Assert", "?Trust", "say(mayor not to be trusted; heard)", "reaction"),
    l("grammar-c1", "concede", "fixed-concession", "Be that as it may, the price is too high.", "Assert", "Be", "say(price is too high)", "reaction"),
    l("grammar-c1", "tell-state", "comparative-correlative", "The longer I wait, the hungrier I get.", "Assert", "?Wait", "say(hunger grows with waiting)", "reaction"),
    // ---- social ----
    l("social", "thank", "thanks", "Thank you very much!", "Thank", "-", "thank", "social"),
    l("social", "thank", "thanks", "Thanks a lot.", "Thank", "-", "thank", "social"),
    l("social", "thank", "thanks-for-noun", "Thanks for your help.", "Thank", "-", "thank(for help)", "social"),
    l("social", "thank", "thanks", "Many thanks.", "Thank", "-", "thank", "social"),
    l("social", "thank", "appreciation", "I really appreciate it.", "Thank", "-", "thank(appreciate)", "social"),
    l("social", "thank", "abbreviation-casual", "ty!", "Thank", "-", "thank", "social"),
    l("social", "thank", "thanks-with-refusal", "Thanks, but I'm fine.", "Refuse", "-", "decline politely", "social"),
    l("social", "reply-thanks", "formula", "You're welcome.", "Exclaim", "-", "reply to thanks", "social"),
    l("social", "reply-thanks", "formula", "No problem.", "Exclaim", "-", "reply to thanks", "social"),
    l("social", "reply-thanks", "adjective-phrase", "Happy to help.", "Exclaim", "-", "reply to thanks", "social"),
    l("social", "apologise", "adjective-phrase", "I'm sorry about that.", "Apologize", "-", "apologise", "social"),
    l("social", "apologise", "one-word", "Sorry!", "Apologize", "-", "apologise", "social"),
    l("social", "apologise", "abbreviation-casual", "sry", "Apologize", "-", "apologise", "social"),
    l("social", "apologise", "imperative", "Please forgive me.", "Apologize", "-", "apologise; ask forgiveness", "social"),
    l("social", "apologise", "apology-plus-reason", "My apologies, I didn't see you.", "Apologize", "-", "apologise; did not see listener", "social"),
    l("social", "apologise", "formula", "Excuse me.", "Apologize", "-", "excuse oneself", "social"),
    l("social", "apologise", "formula-plus-negation", "Pardon me, I did not mean that.", "Apologize", "-", "apologise; did not mean it", "social"),
    l("social", "congratulate", "formula", "Congratulations!", "Exclaim", "-", "congratulate", "social"),
    l("social", "wish-luck", "formula", "Good luck!", "Exclaim", "-", "wish(luck)", "social"),
    l("social", "praise", "formula", "Well done!", "Exclaim", "-", "praise", "social"),
    l("social", "toast", "formula", "Cheers!", "Exclaim", "-", "toast", "social"),
    l("social", "bless", "formula", "Bless you.", "Exclaim", "-", "bless", "social"),
    l("social", "welcome", "formula", "Welcome to the inn.", "Greet", "-", "greet(welcome to inn)", "social"),
    l("social", "farewell", "formula", "Safe travels.", "Farewell", "-", "farewell; wish(safe journey)", "social"),
    l("social", "farewell", "fixed-phrase", "Goodnight.", "Farewell", "-", "farewell(night)", "social"),
    l("social", "farewell", "fixed-phrase", "Goodbye!", "Farewell", "-", "farewell", "social"),
    l("social", "farewell", "casual", "bye for now", "Farewell", "-", "farewell", "social"),
    l("social", "farewell", "future-reference", "See you tomorrow.", "Farewell", "See", "farewell(see tomorrow)", "social"),
    l("social", "farewell", "casual", "cya", "Farewell", "See", "farewell(see again)", "social"),
    l("social", "warn", "imperative", "Be careful on the bridge.", "Warn", "Be", "warn(bridge)", "reaction"),
    l("social", "warn", "imperative", "Watch out!", "Warn", "-", "warn", "reaction"),
];

/// Whether a name is an `Act` variant as `Debug` prints it, or `AskWh` for any question word.
pub fn known_act(name: &str) -> bool {
    let mut acts: Vec<Act> = vec![
        Act::Greet,
        Act::Farewell,
        Act::Thank,
        Act::Apologize,
        Act::Assert,
        Act::AskIf,
        Act::Request,
        Act::Offer,
        Act::Promise,
        Act::Propose,
        Act::Accept,
        Act::Refuse,
        Act::Clarify,
        Act::Exclaim,
        Act::Warn,
    ];
    for w in [Wh::Who, Wh::What, Wh::Whose, Wh::Where, Wh::When, Wh::Why, Wh::HowMuch, Wh::HowMany] {
        acts.push(Act::AskWh(w));
    }
    name == "AskWh" || acts.iter().any(|a| format!("{a:?}") == name)
}

/// Whether a predicate is `-`, a real `Concept` name, or `?word` for a concept that does not exist.
pub fn known_pred(name: &str) -> bool {
    let real = |w: &str| Concept::ALL.iter().any(|c| format!("{c:?}") == w);
    name == "-" || real(name) || name.strip_prefix('?').is_some_and(|w| !w.is_empty() && !real(w))
}

/// Lowest count of DEV lines read; the score may not fall below it.
pub const FLOOR: usize = 149;

/// The name of an act as `Debug` prints it, with or without the question word.
pub fn act_matches(want: &str, got: Act) -> bool {
    let got = format!("{got:?}");
    if want.contains('(') {
        want == got
    } else {
        got.split('(').next() == Some(want)
    }
}

/// Whether the first reading of the line is the meaning the line was written with.
pub fn is_read(line: &Line) -> bool {
    let a = Engine.analyze(line.text, &LanguageContext::everything());
    let Some(r) = a.readings.first() else {
        return false;
    };
    if !act_matches(line.act, r.utt.act) {
        return false;
    }
    if line.pred == "-" {
        return true;
    }
    if line.pred.starts_with('?') {
        return false;
    }
    r.utt.content.as_ref().is_some_and(|c| format!("{:?}", c.pred) == line.pred)
}

fn tally(map: &mut BTreeMap<&'static str, (usize, usize)>, key: &'static str, read: bool) {
    let e = map.entry(key).or_default();
    e.1 += 1;
    if read {
        e.0 += 1;
    }
}

/// Scores any slice of lines; returns (read, total). A line is read when the first reading of
/// `Engine.analyze` has the expected act and, unless `pred` is "-", the expected predicate.
pub fn score(lines: &[Line], print: bool) -> (usize, usize) {
    let mut by_set = BTreeMap::new();
    let mut by_function = BTreeMap::new();
    let mut by_construction = BTreeMap::new();
    let mut read = 0;
    for line in lines {
        let ok = is_read(line);
        read += usize::from(ok);
        tally(&mut by_set, line.set, ok);
        tally(&mut by_function, line.function, ok);
        tally(&mut by_construction, line.construction, ok);
        if print {
            println!("LINE\t{}\t{}\t{}\t{}\t{}\t{}", if ok { "read" } else { "not" }, line.set, line.act, line.pred, line.construction, line.text);
        }
    }
    if print {
        for (title, map) in [("set", &by_set), ("function", &by_function), ("construction", &by_construction)] {
            for (k, (r, t)) in map {
                println!("BY-{}\t{}\t{}/{}", title.to_uppercase(), k, r, t);
            }
        }
        println!("TOTAL\t{}/{}", read, lines.len());
    }
    (read, lines.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dev_report() {
        let (read, total) = score(DEV, true);
        assert!(read >= FLOOR, "read {read} of {total}, below the floor {FLOOR}");
    }

    #[test]
    fn dev_is_well_formed() {
        let mut seen = std::collections::BTreeSet::new();
        let mut bad = Vec::new();
        for line in DEV {
            if !known_act(line.act) {
                bad.push(format!("{}: act {}", line.text, line.act));
            }
            if !known_pred(line.pred) {
                bad.push(format!("{}: pred {}", line.text, line.pred));
            }
            if !SETS.contains(&line.set) {
                bad.push(format!("{}: set {}", line.text, line.set));
            }
            if !REPLIES.contains(&line.reply) {
                bad.push(format!("{}: reply {}", line.text, line.reply));
            }
            if line.function.is_empty() || line.construction.is_empty() || line.meaning.is_empty() {
                bad.push(format!("{}: empty field", line.text));
            }
            if !seen.insert(line.text) {
                bad.push(format!("{}: duplicate text", line.text));
            }
        }
        assert!(bad.is_empty(), "malformed lines:\n{}", bad.join("\n"));
    }

    /// Prints every DEV line as TSV for the chat corpus script (run with --nocapture).
    #[test]
    fn dev_tsv() {
        for line in DEV {
            println!(
                "DEVTSV\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                line.set, line.function, line.construction, line.text, line.act, line.pred, line.reply
            );
        }
    }

    #[test]
    fn dev_sets_are_large_enough() {
        let mut n: BTreeMap<&str, usize> = BTreeMap::new();
        for line in DEV {
            *n.entry(line.set).or_default() += 1;
        }
        for s in SETS {
            assert!(n.get(s).copied().unwrap_or(0) >= 20, "set {s} has {:?} lines", n.get(s));
        }
        assert!(n["grammar-b2"] + n["grammar-c1"] >= 60);
        assert!(DEV.len() >= 290, "{} lines", DEV.len());
    }
}
