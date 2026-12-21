//! The social lines of the analyser: greetings, thanks, apologies and the other set phrases, and the roles a plan lacks.

use super::*;

/// Whether a concept is one of the seven days of the week.
pub(in super::super) fn is_weekday(c: Concept) -> bool {
    matches!(c, Concept::Monday | Concept::Tuesday | Concept::Wednesday | Concept::Thursday | Concept::Friday | Concept::Saturday | Concept::Sunday)
}

pub(super) fn see_you(words: &[&str]) -> Option<Content> {
    if words.len() == 3 && words[0] == "see" && words[1] == "you" {
        let t = match words[2] {
            "tomorrow" => Time::Tomorrow,
            "later" | "soon" => Time::Later,
            "today" => Time::Today,
            _ => return None,
        };
        let mut c = Content::new(Concept::See);
        c.agent = Arg::Speaker;
        c.patient = Arg::Addressee;
        c.time = t;
        return Some(c);
    }
    None
}

/// A social utterance with no content.
pub(super) fn bare(act: Act) -> Utterance {
    Utterance { act, content: None, cue: None }
}

pub(super) fn with(act: Act, c: Content) -> Utterance {
    Utterance { act, content: Some(c), cue: None }
}

/// "How are you?": a question about the state of the addressee. The convention
/// is `AskWh(What)` over `Be`, agent the addressee, quality `Fine`.
pub(in super::super) fn wellbeing() -> Content {
    let mut c = Content::new(Concept::Be);
    c.agent = Arg::Addressee;
    c.quality = Some(Quality::Fine);
    c
}

/// "How is it going?": `AskWh(What)` over `Go`, agent "it".
pub(in super::super) fn going() -> Content {
    let mut c = Content::new(Concept::Go);
    c.agent = Arg::Third(2);
    c
}

/// "Nice to meet you": a `Greet` over `Meet` (speaker meets addressee).
pub(in super::super) fn meeting() -> Content {
    let mut c = Content::new(Concept::Meet);
    c.agent = Arg::Speaker;
    c.patient = Arg::Addressee;
    c
}

/// "Long time no see", "good to see you": a `Greet` over `See`.
pub(in super::super) fn seeing() -> Content {
    let mut c = Content::new(Concept::See);
    c.agent = Arg::Speaker;
    c.patient = Arg::Addressee;
    c
}

/// "You're welcome", "no problem", "happy to help": an `Exclaim` over `HelpV` (speaker helps addressee).
pub(in super::super) fn welcome() -> Content {
    let mut c = Content::new(Concept::HelpV);
    c.agent = Arg::Speaker;
    c.patient = Arg::Addressee;
    c
}

/// "Never mind", "no harm done", "it's fine": an `Exclaim` over `Be`, agent "it", quality `Fine`.
pub(in super::super) fn reassurance() -> Content {
    let mut c = Content::new(Concept::Be);
    c.agent = Arg::Third(2);
    c.quality = Some(Quality::Fine);
    c
}

/// "I am sorry to hear that", "that is too bad": an `Exclaim` over `Be`, agent "it", quality `Bad`.
pub(in super::super) fn pity() -> Content {
    let mut c = Content::new(Concept::Be);
    c.agent = Arg::Third(2);
    c.quality = Some(Quality::Bad);
    c
}

/// "I am glad", "that is good": an `Exclaim` over `Be`, agent "it", quality `Good`.
pub(in super::super) fn gladness() -> Content {
    let mut c = Content::new(Concept::Be);
    c.agent = Arg::Third(2);
    c.quality = Some(Quality::Good);
    c
}

/// "I see": an `Exclaim` over `See`, the speaker seeing "it".
pub(in super::super) fn understanding() -> Content {
    let mut c = Content::new(Concept::See);
    c.agent = Arg::Speaker;
    c.thing = Arg::Third(2);
    c
}

/// "Are you sure?": `AskIf` over `Be`, agent the addressee, quality `Sure`.
pub(in super::super) fn sure_question() -> Content {
    let mut c = Content::new(Concept::Be);
    c.agent = Arg::Addressee;
    c.quality = Some(Quality::Sure);
    c
}

/// "Say that again": a `Clarify` or a `Request` over `Say`, agent the addressee, "it" the thing.
pub(super) fn repeat_it() -> Content {
    let mut c = Content::new(Concept::Say);
    c.agent = Arg::Addressee;
    c.thing = Arg::Third(2);
    c
}

pub(super) const APOLOGY_HEADS: [&[&str]; 9] = [
    &["i", "am", "so", "sorry"],
    &["i", "am", "very", "sorry"],
    &["i", "am", "sorry"],
    &["my", "apologies"],
    &["please", "forgive", "me"],
    &["forgive", "me"],
    &["apologies"],
    &["sorry"],
    &["excuse", "me"],
];

/// A line that is only a social act (or a social act with a short tail), as a reading.
pub(super) fn social(words: &[&str], end: char) -> Option<Utterance> {
    let line = words.join(" ");
    let question = end == '?';
    // an apology followed by a clause: "Sorry, I didn't catch that." asks to hear it again
    for head in APOLOGY_HEADS {
        let rest = words.get(head.len()..).unwrap_or(&[]);
        let about_me = matches!(rest, ["i", "did", "not", ..] | ["i", "was" | "forgot" | "am" | "should" | "could" | "made" | "broke", ..]);
        if words.len() > head.len() && words[..head.len()] == *head && about_me {
            let heard = rest.len() >= 4
                && rest[1] == "did"
                && rest[2] == "not"
                && matches!(rest[3], "catch" | "hear" | "understand" | "get" | "follow");
            return Some(bare(if heard { Act::Clarify } else { Act::Apologize }));
        }
    }
    // thanks that refuse: "Thanks, but I'm fine."
    if matches!(words.first(), Some(&"thanks")) && words.get(1) == Some(&"but") && words.len() > 2 {
        return Some(bare(Act::Refuse));
    }
    if (words.starts_with(&["thanks", "for"]) || words.starts_with(&["thank", "you", "for"])) && words.len() > 3 {
        return Some(bare(Act::Thank));
    }
    if words.starts_with(&["welcome", "to"]) && words.len() <= 5 {
        return Some(bare(Act::Greet));
    }
    // "could you repeat that", "can you say that again, please"
    if matches!(words.first(), Some(&("could" | "can" | "would" | "will"))) && words.get(1) == Some(&"you") {
        let rest: Vec<&str> = words[2..].iter().copied().filter(|w| *w != "please").collect();
        if matches!(rest.as_slice(), ["repeat", "that" | "it"] | ["say", "that" | "it", "again"] | ["say", "again"] | ["repeat"]) {
            return Some(with(Act::Request, repeat_it()));
        }
    }
    let go_on = matches!(line.as_str(), "go on" | "carry on" | "keep going" | "tell me more" | "continue" | "go ahead");
    if go_on {
        let mut c = Content::new(Concept::Say);
        c.agent = Arg::Addressee;
        return Some(with(Act::Request, c));
    }
    for head in [&["nice", "to", "meet", "you"][..], &["pleased", "to", "meet", "you"], &["good", "to", "meet", "you"], &["glad", "to", "meet", "you"]] {
        if words.len() > head.len() && words.starts_with(head) && matches!(words[head.len()], "i" | "my") {
            return Some(with(Act::Greet, meeting()));
        }
    }
    if matches!(line.as_str(), "that is good to hear" | "good to hear" | "glad to hear it" | "that is good news" | "that is great to hear" | "i am glad to hear that" | "glad to hear that") {
        let mut c = Content::new(Concept::Be);
        c.agent = Arg::Third(2);
        c.quality = Some(Quality::Good);
        return Some(with(Act::Exclaim, c));
    }
    Some(match line.as_str() {
        "nice to meet you" | "pleased to meet you" | "good to meet you" | "glad to meet you" | "nice meeting you"
        | "pleased to meet you too" | "nice to meet you too" | "it is nice to meet you" | "it is a pleasure"
        | "a pleasure to meet you" | "pleasure to meet you" => with(Act::Greet, meeting()),
        "long time no see" | "good to see you" | "nice to see you" | "good to see you again" | "nice to see you again"
        | "it is good to see you" => with(Act::Greet, seeing()),
        "how are you" | "how are you doing" | "how are you doing today" | "how are you today" | "how do you do"
        | "how have you been" | "how is your day" | "how is your day going" | "how are you feeling"
        | "and you" | "and how are you" | "what about you" | "how about you" | "how are you doing this morning" => {
            with(Act::AskWh(Wh::What), wellbeing())
        }
        "how is it going" | "how is it going today" | "how are things" | "how is life" | "how is everything"
        | "how is everything going" | "how are things going" | "what is up" | "what is new" | "what is going on"
        | "how is business" => with(Act::AskWh(Wh::What), going()),
        "how come" => bare(Act::AskWh(Wh::Why)),
        "really" | "is that so" | "is that right" | "is that true" | "oh really" | "seriously" | "are you serious"
        | "you do not say" | "truly" => bare(Act::AskIf),
        "are you sure" | "are you certain" | "are you quite sure" | "are you really sure" => {
            with(Act::AskIf, sure_question())
        }
        "no problem" | "not at all" | "you are welcome" | "you are very welcome" | "happy to help" | "glad to help"
        | "my pleasure" | "with pleasure" | "any time" | "no worries" | "anytime" | "do not mention it"
        | "it was nothing" | "pleased to help" | "glad i could help" => with(Act::Exclaim, welcome()),
        "never mind" | "forget it" | "it does not matter" | "no harm done" | "it is fine" | "that is fine"
        | "it is all right" | "that is all right" | "it is okay" | "that is okay" | "it is nothing"
        | "do not worry about it" | "do not worry" | "it is alright" | "that is alright" => {
            with(Act::Exclaim, reassurance())
        }
        "i am sorry to hear that" | "i am sorry to hear it" | "i am so sorry to hear that" | "i am very sorry to hear that" | "that is too bad" | "what a shame" | "that is a pity" | "too bad" => {
            with(Act::Exclaim, pity())
        }
        "i am glad" | "i am so glad" | "i am very glad" | "i am glad to hear that" => {
            with(Act::Exclaim, gladness())
        }
        "i see" | "oh i see" => with(Act::Exclaim, understanding()),
        "congratulations" | "good luck" | "well done" | "cheers" | "bless you" | "well met" | "hooray" | "bravo"
        | "nice one" | "good for you" | "all the best" | "best of luck" => bare(Act::Exclaim),
        "maybe later" | "maybe another time" | "not now" | "another time" | "perhaps later" | "some other time" => {
            bare(Act::Propose)
        }
        "hello" | "hi" | "hey" | "greetings" | "good morning" | "good day" | "good evening" | "good afternoon"
        | "hello there" | "hi there" | "hey there" | "welcome" | "hello everyone" | "hi everyone" | "morning"
        | "afternoon" | "evening" | "howdy" | "yo" | "hiya" | "well hello" | "well hello there" => bare(Act::Greet),
        "bye" | "goodbye" | "good bye" | "farewell" | "see you" | "see you later" | "see you soon" | "see you tomorrow"
        | "good night" | "goodnight" | "take care" | "bye bye" | "bye for now" | "bye now" | "have a good day"
        | "have a nice day" | "have a good one" | "have a good evening" | "have a good night" | "safe travels"
        | "safe journey" | "see you around" | "so long" | "until next time" | "until later" | "later" | "cheerio"
        | "fare well" | "have a safe trip" | "take it easy" => bare(Act::Farewell),
        "thanks" | "thank you" | "thanks a lot" | "thank you very much" | "thank you so much" | "thanks so much"
        | "many thanks" | "thanks very much" | "i really appreciate it" | "i appreciate it" | "much appreciated"
        | "thank you kindly" | "i am grateful" | "i am very grateful" | "thanks again" | "thank you again"
        | "thanks a million" | "i appreciate that" | "i really appreciate that" => bare(Act::Thank),
        "good job" | "great job" | "good work" | "nicely done" | "congrats" => bare(Act::Praise),
        "sorry" | "pardon" | "pardon me" | "what" | "excuse me" if question => bare(Act::Clarify),
        "sorry" | "i am sorry" | "i am very sorry" | "i am so sorry" | "excuse me" | "pardon me" | "my apologies"
        | "i apologize" | "i apologise" | "sorry about that" | "i am sorry about that" | "i am sorry for that"
        | "sorry for that" | "please forgive me" | "forgive me" | "apologies" | "oops" | "my bad" | "my fault"
        | "i am so sorry about that" | "sorry about this" | "i am sorry about this" | "sorry for the trouble" => {
            bare(Act::Apologize)
        }
        "yes" | "ok" | "okay" | "sure" | "of course" | "certainly" | "agreed" | "deal" | "all right" | "alright"
        | "gladly" | "yes please" | "yes of course" | "yes sure" | "i accept" | "fine" | "yes gladly" | "sure thing"
        | "done" | "here you are" | "right" | "exactly" | "indeed" | "definitely" | "absolutely" | "i agree"
        | "that is right" | "that is true" | "true" | "quite so" | "good idea" | "sounds good" | "why not"
        | "very well" | "all right then" | "okay then" | "sure why not" | "by all means" | "naturally"
        | "that sounds good" | "that works" => bare(Act::Accept),
        "no" | "nope" | "no thanks" | "no thank you" | "i refuse" | "never" | "no way" | "certainly not"
        | "of course not" | "not really" | "i do not think so" | "absolutely not" => bare(Act::Refuse),
        "what do you mean" | "i do not understand" | "say that again" | "say again" | "what was that"
        | "which one" | "which" | "what" | "huh" | "pardon" | "come again" | "again" | "i do not get it"
        | "i beg your pardon" | "could you say that again" | "say it again"
        | "i did not catch that" | "i did not hear that" | "what was that again" | "can you say that again"
        | "repeat that" | "please repeat that" | "say that again please" | "sorry what" => bare(Act::Clarify),
        "oh" | "wow" | "ah" | "oh no" | "oh dear" | "goodness" | "my goodness" | "oh my" | "hmm" | "uh oh" => {
            bare(Act::Exclaim)
        }
        _ => return None,
    })
}

/// Normalisations shared by every clause.
pub(super) fn finalize(c: &mut Content) {
    if c.pred == Concept::Cost && c.thing == Arg::None && c.agent != Arg::None {
        c.thing = std::mem::replace(&mut c.agent, Arg::None);
    }
    if c.pred == Concept::Be && c.coins.is_some() && c.thing == Arg::None {
        c.pred = Concept::Cost;
        c.thing = std::mem::replace(&mut c.agent, Arg::None);
    }
    if c.pred == Concept::Be {
        if matches!(c.agent, Arg::Thing { concept: Concept::Name, .. }) {
            c.pred = Concept::Name;
            c.agent = Arg::None;
        } else if matches!(c.thing, Arg::Name(_)) && is_person_arg(&c.agent) {
            c.pred = Concept::Name;
            c.owner = std::mem::replace(&mut c.agent, Arg::None);
        }
    }
}

pub(super) fn roles_missing(u: &Utterance, cx: &LanguageContext) -> Vec<Role> {
    let Some(c) = &u.content else { return Vec::new() };
    let mut out = Vec::new();
    // A noun answering "which one" fills a theme without asserting an actor.
    let item_answer = u.act == Act::Assert && c.pred == Concept::Be && matches!(c.thing, Arg::Thing { .. })
        && cx.last.as_ref().is_some_and(|last| last.act == Act::Clarify && last.content.as_ref()
            .is_some_and(|q| q.pred == Concept::Be && q.thing == Arg::Asked && q.agent == Arg::None));
    if !item_answer && !matches!(c.pred, Concept::Cost | Concept::Name) && c.agent == Arg::None && c.reason.is_none() && !(u.act == Act::Clarify && c.thing == Arg::Asked) && !(c.pred == Concept::Build && c.patient == Arg::Asked) {
        out.push(Role::Agent);
    }
    let needs_thing = matches!(
        c.pred,
        Concept::Want
            | Concept::Need
            | Concept::Have
            | Concept::Own
            | Concept::Give
            | Concept::Take
            | Concept::Steal
            | Concept::Bring
            | Concept::Borrow
            | Concept::Lend
            | Concept::Buy
            | Concept::Sell
            | Concept::Cost
            | Concept::Build
            | Concept::Cut
            | Concept::Make
            | Concept::Find
            | Concept::Eat
            | Concept::Pay
    );
    if needs_thing && c.thing == Arg::None && c.coins.is_none() {
        out.push(Role::Thing);
    }
    out
}
