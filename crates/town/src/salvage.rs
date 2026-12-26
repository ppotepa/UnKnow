//! What is made of a line with no reading (switch `salvage`): at most one answer that exists already, about what was caught of the
//! line, said as a guess. It never does a deed.
use kernel::{GameTime, PersonId};
use know::context::Context;
use lingua::acts::{Act, Wh};
use lingua::concepts::Concept;
use lingua::marks::{Certainty, Det, Quality, Register};
use lingua::mcl::legend::{self, Class};
use lingua::plan::Partial;
use lingua::say::Arg;
use lingua::speech_plan::{Analysis, Content, Reading, SpeechPlan, Utterance};

use crate::answers;
use crate::basis::Basis;
use crate::reply::{self, Trade, Turn};
use crate::speech::Ground;

pub(crate) fn answer(partial: &Partial, line: &str, me: PersonId, asker: PersonId, ctx: &mut Context, g: &Ground, now: GameTime, tr: &Trade) -> Option<Turn> {
    let turn = about_the_one_asked(partial, line, me, asker, g, now)
        .or_else(|| about_one_named(partial, me, asker, g, now))
        .or_else(|| about_a_good(partial, me, ctx, g, now, tr))?;
    guess(turn)
}

/// What stands before a quality that is said of the one asked.
const OF_YOU: [&[&str]; 5] = [&["you", "are"], &["you're"], &["are", "you"], &["you", "look"], &["you", "seem"]];

/// Whether the words right before byte `at` of the line say that what follows is said of the one asked.
fn said_of_you(line: &str, at: usize) -> bool {
    let before: Vec<String> = line.get(..at).unwrap_or("").split_whitespace().map(|w| w.to_lowercase().replace('\u{2019}', "'")).collect();
    OF_YOU.iter().any(|words| before.len() >= words.len() && before[before.len() - words.len()..].iter().zip(words.iter()).all(|(a, b)| a == b))
}

fn class_of(c: Concept) -> Option<Class> {
    legend::get(c.mcl()).map(|e| e.class)
}

/// Whether a caught concept names something: not a deed and not a quality.
fn is_noun(c: Concept) -> bool {
    !matches!(class_of(c), Some(Class::Event | Class::Quality))
}

/// A quality or a trade said of the one asked: the yes-or-no question of that quality, then the trade it has.
fn about_the_one_asked(partial: &Partial, line: &str, me: PersonId, asker: PersonId, g: &Ground, now: GameTime) -> Option<Turn> {
    if !partial.about_addressee {
        return None;
    }
    let ask = answers::own::Ask { me, asker, now, reg: Register::Plain, g };
    let asked = partial.qualities.iter().filter(|(_, span)| said_of_you(line, span.start)).find_map(|(quality, _)| {
        let mut c = Content::new(Concept::Be);
        c.agent = Arg::Addressee;
        c.quality = Some(*quality);
        answers::own::reply(&ask, Act::AskIf, &c)
    });
    let trade = || {
        let only_trades = !partial.concepts.is_empty() && partial.concepts.iter().all(|(c, _)| class_of(*c) == Some(Class::Trade));
        only_trades.then(|| answers::own::trade(&ask))
    };
    asked.or_else(trade).map(one)
}

/// A place or a person asked after. A fact is said of a caught name only when the fragment carries the question the fact
/// answers: the role of a place (or how far) for where it is, the role of a person for who it is. A line that only
/// names one is no question, and is left a miss that asks after the name (`speech/planning.rs`).
fn about_one_named(partial: &Partial, me: PersonId, asker: PersonId, g: &Ground, now: GameTime) -> Option<Turn> {
    let far = partial.qualities.iter().any(|(q, _)| matches!(q, Quality::Far | Quality::Near));
    let (wants_where, wants_who) = (partial.asks && (partial.asks_where || far), partial.asks && partial.asks_who);
    // "How do I get to X?": the manner asked of the speaker's own going is the way to a place
    let way = partial.asks && partial.asks_how && partial.about_speaker;
    if !(wants_where || wants_who || way) {
        return None;
    }
    let place = answers::place::Ask { me, asker, now, reg: Register::Plain, g };
    let where_is = |thing: Arg| {
        let mut c = Content::new(Concept::Be);
        c.agent = thing;
        c.place = Arg::Asked;
        answers::place::reply(&place, Act::AskWh(Wh::Where), &c).filter(known)
    };
    let people = answers::people::Ask { me, asker, now, reg: Register::Plain, g };
    let who_is = |name: &str| {
        let mut c = Content::new(Concept::Be);
        c.agent = Arg::Name(name.to_string());
        c.thing = Arg::Asked;
        answers::people::reply(&people, Act::AskWh(Wh::Who), &c).filter(known)
    };
    let named = partial.names.iter().find_map(|(name, _)| {
        let site = answers::site::named(&place, name) != answers::site::Named::None;
        if wants_where || (way && site) {
            where_is(Arg::Name(name.clone()))
        } else {
            (!site).then(|| who_is(name)).flatten()
        }
    });
    // a kind of place is asked after only when nothing else was caught
    let kind = || {
        if !wants_where || !partial.names.is_empty() || !partial.concepts.iter().all(|(c, _)| answers::place::is_place_kind(*c)) {
            return None;
        }
        partial.concepts.iter().find_map(|(c, _)| where_is(Arg::Thing { concept: *c, det: Det::The, referent: None }))
    };
    named.or_else(kind).map(one)
}

/// A good named that the one asked has: what it has of it, as the question of stock is answered.
fn about_a_good(partial: &Partial, me: PersonId, ctx: &mut Context, g: &Ground, now: GameTime, tr: &Trade) -> Option<Turn> {
    if !partial.asks {
        return None;
    }
    let mut nouns = partial.concepts.iter().map(|(c, _)| *c).filter(|c| is_noun(*c));
    let good = nouns.next().filter(|_| nouns.next().is_none())
        .filter(|c| reply::kind_of(*c).is_some_and(|kind| !reply::own_things(g, me, kind).is_empty()))?;
    let mut c = Content::new(Concept::Have);
    c.agent = Arg::Addressee;
    c.thing = Arg::Thing { concept: good, det: Det::Bare, referent: None };
    let reading = Reading { utt: Utterance { act: Act::AskIf, content: Some(c), cue: None }, confidence: 100, certainty: Certainty::Sure };
    let heard = Analysis { readings: vec![reading], ..Analysis::default() };
    reply::respond_to(reply::Dialogue::Ordinary, me, &heard, ctx, g, now, 0, tr)
}

fn one(plan: SpeechPlan) -> Turn {
    Turn::of(vec![plan], 0, None, 0)
}

/// Whether the plan tells something: "I don't know." and "I don't know Rusk." tell nothing.
fn known(plan: &SpeechPlan) -> bool {
    plan.certainty != Certainty::DontKnow && !plan.utt.content.as_ref().is_some_and(|c| c.pred == Concept::Know && c.neg)
}

/// The turn as a guess: none when it would do something or knows nothing, else each part it is sure of is said as thought.
fn guess(mut turn: Turn) -> Option<Turn> {
    if turn.parts.iter().any(|part| part.deed.is_some()) || !turn.parts.iter().any(|part| known(&part.said.plan)) {
        return None;
    }
    // a refusal is no matter of doubt
    for part in turn.parts.iter_mut().filter(|part| part.said.plan.utt.act != Act::Refuse) {
        if part.said.plan.certainty == Certainty::Sure {
            part.said.plan.certainty = Certainty::Think;
            // the words are made from the message of the plan, when it has one: the doubt stands there too
            let frame = part.said.plan.utt.content.as_mut().and_then(|c| c.frame.as_mut());
            if let Some(message) = frame.and_then(|f| f.message.as_mut()) {
                message.certainty = Certainty::Think;
            }
        }
    }
    for part in &mut turn.parts {
        part.basis = Basis::Inferred("partial");
    }
    Some(turn)
}
