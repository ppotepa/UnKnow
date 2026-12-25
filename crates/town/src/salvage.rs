//! What is made of a line with no reading (switch `salvage`): at most one answer that exists already, about what was caught of the
//! line, said as a guess. It never does a deed.
use kernel::{GameTime, PersonId};
use know::context::Context;
use lingua::acts::{Act, Wh};
use lingua::concepts::Concept;
use lingua::marks::{Certainty, Det, Register};
use lingua::mcl::legend::{self, Class};
use lingua::plan::Partial;
use lingua::say::Arg;
use lingua::speech_plan::{Analysis, Content, Reading, SpeechPlan, Utterance};

use crate::answers;
use crate::basis::Basis;
use crate::reply::{self, Trade, Turn};
use crate::speech::Ground;

pub(crate) fn answer(partial: &Partial, me: PersonId, asker: PersonId, ctx: &mut Context, g: &Ground, now: GameTime, tr: &Trade) -> Option<Turn> {
    let turn = about_the_one_asked(partial, me, asker, g, now)
        .or_else(|| about_one_named(partial, me, asker, g, now))
        .or_else(|| about_a_good(partial, me, ctx, g, now, tr))?;
    guess(turn)
}

/// A quality or a trade said of the one asked: the yes-or-no question of that quality, then the trade it has.
fn about_the_one_asked(partial: &Partial, me: PersonId, asker: PersonId, g: &Ground, now: GameTime) -> Option<Turn> {
    if !partial.about_addressee {
        return None;
    }
    let ask = answers::own::Ask { me, asker, now, reg: Register::Plain, g };
    let asked = partial.qualities.iter().find_map(|(quality, _)| {
        let mut c = Content::new(Concept::Be);
        c.agent = Arg::Addressee;
        c.quality = Some(*quality);
        answers::own::reply(&ask, Act::AskIf, &c)
    });
    let trade = || {
        let is_trade = |c: &Concept| legend::get(c.mcl()).is_some_and(|e| e.class == Class::Trade);
        partial.concepts.iter().any(|(c, _)| is_trade(c)).then(|| answers::own::trade(&ask))
    };
    asked.or_else(trade).map(one)
}

/// A place or a person named in a question: where it is, or who.
fn about_one_named(partial: &Partial, me: PersonId, asker: PersonId, g: &Ground, now: GameTime) -> Option<Turn> {
    if !partial.asks {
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
    let named = partial.names.iter().find_map(|(name, _)| who_is(name).or_else(|| where_is(Arg::Name(name.clone()))));
    let kind = || {
        partial.concepts.iter().filter(|(c, _)| answers::place::is_place_kind(*c))
            .find_map(|(c, _)| where_is(Arg::Thing { concept: *c, det: Det::The, referent: None }))
    };
    named.or_else(kind).map(one)
}

/// A good named that the one asked has: what it has of it, as the question of stock is answered.
fn about_a_good(partial: &Partial, me: PersonId, ctx: &mut Context, g: &Ground, now: GameTime, tr: &Trade) -> Option<Turn> {
    let good = partial.concepts.iter().map(|(c, _)| *c)
        .find(|c| reply::kind_of(*c).is_some_and(|kind| !reply::own_things(g, me, kind).is_empty()))?;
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

fn known(plan: &SpeechPlan) -> bool {
    plan.certainty != Certainty::DontKnow
}

/// The turn as a guess: none when it would do something or knows nothing, else each part it is sure of is said as thought.
fn guess(mut turn: Turn) -> Option<Turn> {
    if turn.parts.iter().any(|part| part.deed.is_some()) || !turn.parts.iter().any(|part| known(&part.said.plan)) {
        return None;
    }
    for part in &mut turn.parts {
        if part.said.plan.certainty == Certainty::Sure {
            part.said.plan.certainty = Certainty::Think;
        }
    }
    for part in &mut turn.parts {
        part.basis = Basis::Inferred("partial");
    }
    Some(turn)
}
