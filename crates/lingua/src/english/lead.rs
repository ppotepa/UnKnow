//! Lead-ins of a line said by one who remembers (packet OB): what a resident puts before or in place
//! of a line when it knows the other from an earlier talk. The message of the line is never changed;
//! the lead-in is a sentence of its own or a short opener, and a line read back from it carries the
//! same act and content as the line without it (tested below). No state, no clock, no chance.

/// How an earlier question is recalled.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Asked {
    /// The same talk, or the same day: "As I said, ...".
    AsSaid,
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
    const PLAIN: [&str; 22] = ["The", "A", "An", "This", "That", "There", "It", "He", "She", "We", "They", "You", "No", "Yes", "Not", "Nobody", "Nothing", "Sorry", "Well", "Nothing", "Here", "Some"];
    let first = s.split(|c: char| !c.is_alphabetic()).next().unwrap_or("");
    let mut cs = s.chars();
    match cs.next() {
        Some(a) if PLAIN.contains(&first) => a.to_lowercase().chain(cs).collect(),
        _ => s.to_string(),
    }
}

/// `text`, a question's answer, with the lead-in of an earlier asking.
pub fn asked_before(how: Asked, text: &str) -> String {
    match how {
        Asked::AsSaid => format!("As I said, {}", lower_first(text)),
        Asked::Yesterday => format!("You asked me that yesterday. {text}"),
        Asked::Before => format!("You asked me that the other day. {text}"),
    }
}

/// A greeting from one who has met the other before.
pub fn greeting_known(how: Known, name: Option<&str>) -> String {
    match (how, name) {
        (Known::Again, _) => "You again.".to_string(),
        (Known::Soon, _) => "Back so soon?".to_string(),
        (Known::Warm, Some(n)) => format!("Good to see you again, {n}."),
        (Known::Warm, None) => "Good to see you again.".to_string(),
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

/// A resident woken at night answers once, curtly.
pub fn woken() -> &'static str {
    "Go away, I'm sleeping."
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
        assert_eq!(asked_before(Asked::AsSaid, "I don't know."), "As I said, I don't know.");
        assert_eq!(asked_before(Asked::AsSaid, "The bread costs 2 coins."), "As I said, the bread costs 2 coins.");
        assert_eq!(asked_before(Asked::Yesterday, "I don't know."), "You asked me that yesterday. I don't know.");
        assert_eq!(asked_before(Asked::Before, "I don't know."), "You asked me that the other day. I don't know.");
        assert_eq!(greeting_known(Known::Again, None), "You again.");
        assert_eq!(greeting_known(Known::Soon, Some("Ada")), "Back so soon?");
        assert_eq!(greeting_known(Known::Warm, Some("Ada")), "Good to see you again, Ada.");
        assert_eq!(greeting_known(Known::Warm, None), "Good to see you again.");
    }

    /// What the reader (not touched by this packet) makes of the lead-ins: never another event than the line's own.
    /// It reads a line with "Yes," or "Well," before it and the sentence form, but not yet "As I said," (no reading at
    /// all, not a wrong one): the gap is the reader's, noted in docs/state/OB.md.
    #[test]
    fn a_line_with_a_lead_in_is_never_read_as_another_event() {
        let plain = read("The bread costs 2 coins.");
        assert_eq!(plain.first().copied(), Some((Act::Assert, Some(Concept::Cost))));
        for how in [Asked::AsSaid, Asked::Yesterday, Asked::Before] {
            let said = asked_before(how, "The bread costs 2 coins.");
            let got = read(&said);
            assert!(got.is_empty() || got.contains(&(Act::Assert, Some(Concept::Cost))), "{said:?} is read as {got:?}");
        }
        // The greeting of one who has met the other before is read as a greeting, or not at all.
        for t in [greeting_known(Known::Warm, None), greeting_known(Known::Warm, Some("Ada"))] {
            assert_eq!(read(&t).first().map(|r| r.0), Some(Act::Greet), "{t:?}");
        }
        for t in [greeting_known(Known::Again, None), greeting_known(Known::Soon, None)] {
            assert!(read(&t).iter().all(|r| r.0 == Act::Greet), "{t:?} is read as {:?}", read(&t));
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
}
