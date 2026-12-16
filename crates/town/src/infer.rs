//! Inference from what is said (packet OH, docs/dialogs/organic.md): a state the speaker says of themself ("Today
//! I'm exhausted.") is a need, and the one who hears it offers what it knows of. The table is `data/infer.txt`
//! (words, what the reader gives, the offer); an offer is the answer of an existing builder (`answers/place.rs`,
//! `answers/own.rs`, `reply.rs` `work_step`) to the question the need stands for, so nothing is said that the
//! resident does not hold. With nothing to offer the resident sympathises. Only `Organic.infer` reaches this.
use kernel::PersonId;
use lingua::english::say::Say;
use lingua::english::{Act, Arg, Certainty, Concept, Content, Det, Quality, Register, SpeechPlan, Wh};

use crate::answers;
use crate::reply::Trade;
use crate::speech::Ground;

/// What is offered.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Offer {
    /// Where to sleep: the inn, by name.
    Sleep,
    /// Where to eat: the inn, else the shop.
    Eat,
    /// The way: where the speaker is, and the square.
    Way,
    /// Work: who needs a hand, else who may know of work.
    Work,
    /// Shelter and a fire: the inn.
    Shelter,
    /// Who can help: the acolyte's place, else the shrine.
    Help,
    /// Who is who: who the resident is.
    Who,
}

/// What of the speaker's words the reader gives.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Sign {
    Quality(Quality),
    /// "I have no coins."
    NoCoins,
}

/// One row of the table.
pub(crate) struct Row {
    pub words: Vec<&'static str>,
    signs: Vec<Sign>,
    pub offer: Offer,
}

const TABLE: &str = include_str!("../data/infer.txt");

fn quality(name: &str) -> Quality {
    match name {
        "Tired" => Quality::Tired,
        "Hungry" => Quality::Hungry,
        "Lost" => Quality::Lost,
        "Poor" => Quality::Poor,
        "Cold" => Quality::Cold,
        "Wet" => Quality::Wet,
        "Hurt" => Quality::Hurt,
        "Ill" => Quality::Ill,
        "New" => Quality::New,
        other => panic!("infer.txt: no quality {other}"),
    }
}

fn offer_named(name: &str) -> Offer {
    match name {
        "sleep" => Offer::Sleep,
        "eat" => Offer::Eat,
        "way" => Offer::Way,
        "work" => Offer::Work,
        "shelter" => Offer::Shelter,
        "help" => Offer::Help,
        "who" => Offer::Who,
        other => panic!("infer.txt: no offer {other}"),
    }
}

/// The rows of the table, in file order.
pub(crate) fn rows() -> Vec<Row> {
    TABLE
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| {
            let mut cols = l.split('|').map(str::trim);
            let words = cols.next().unwrap_or("").split(',').map(str::trim).collect();
            let signs = cols.next().unwrap_or("").split(',').map(str::trim).map(|s| if s == "no-coins" { Sign::NoCoins } else { Sign::Quality(quality(s)) }).collect();
            Row { words, signs, offer: offer_named(cols.next().unwrap_or("")) }
        })
        .collect()
}

/// The sign a clause of the speaker's gives: a quality said of themself, or having no coins.
fn sign(k: &Content) -> Option<Sign> {
    if k.agent != Arg::Speaker {
        return None;
    }
    if k.pred == Concept::Be && !k.neg {
        return k.quality.map(Sign::Quality);
    }
    // "I have no coins.": a negative of having coins (or a purse of none).
    if k.pred == Concept::Have && (k.neg && matches!(k.thing, Arg::Thing { concept: Concept::Coin, .. }) || k.coins == Some(0) && !k.neg) {
        return Some(Sign::NoCoins);
    }
    None
}

/// The offer a line of the speaker's leads to: from the line, or from the first of the clauses joined to it that has a sign.
pub(crate) fn offer_for(c: &Content) -> Option<Offer> {
    let table = rows();
    let signs = std::iter::once(c).chain(c.link.iter().flat_map(|l| l.others.iter())).filter_map(sign);
    signs.into_iter().find_map(|s| table.iter().find(|r| r.signs.contains(&s)).map(|r| r.offer))
}

fn the(concept: Concept) -> Arg {
    Arg::Thing { concept, det: Det::The, referent: None }
}

/// "Where is the X?"
fn where_is(concept: Concept) -> Content {
    let mut k = Content::new(Concept::Be);
    k.agent = the(concept);
    k.place = Arg::Asked;
    k
}

fn place_of(ask: &answers::place::Ask, k: &Content) -> Option<SpeechPlan> {
    answers::place::reply(ask, Act::AskWh(Wh::Where), k).filter(|p| p.certainty != Certainty::DontKnow)
}

/// "That sounds hard.": what is said when there is nothing to offer.
fn sympathise(reg: Register) -> SpeechPlan {
    Say::new(Act::Exclaim, Concept::Be).agent(lingua::english::say::Np::Dummy).quality(Quality::Hard).register(reg).plan()
}

/// What the resident says to a state the speaker names: the offer of the row, else sympathy. None when the line says no state of the table.
pub(crate) fn meet(me: PersonId, asker: PersonId, c: &Content, g: &Ground, reg: Register, tr: &Trade) -> Option<SpeechPlan> {
    let offer = offer_for(c)?;
    let ask = answers::place::Ask { me, asker, now: g.sim.now(), reg, g };
    let said = match offer {
        Offer::Sleep => {
            let mut k = Content::new(Concept::Sleep);
            k.agent = Arg::Speaker;
            k.place = Arg::Asked;
            place_of(&ask, &k)
        }
        Offer::Eat => {
            let mut k = Content::new(Concept::Eat);
            k.agent = Arg::Speaker;
            k.place = Arg::Asked;
            place_of(&ask, &k)
        }
        Offer::Way => {
            let mut k = Content::new(Concept::Be);
            k.agent = Arg::Speaker;
            k.place = Arg::Asked;
            place_of(&ask, &k).or_else(|| place_of(&ask, &where_is(Concept::Square)))
        }
        Offer::Work => crate::reply::work_step(me, asker, g, tr, reg),
        Offer::Shelter => place_of(&ask, &where_is(Concept::Inn)),
        Offer::Help => place_of(&ask, &where_is(Concept::Acolyte)).or_else(|| place_of(&ask, &where_is(Concept::Shrine))),
        Offer::Who => {
            let a = answers::own::Ask { me, asker, now: g.sim.now(), reg, g };
            let mut k = Content::new(Concept::Do);
            k.agent = Arg::Addressee;
            k.thing = Arg::Asked;
            answers::own::reply(&a, Act::AskWh(Wh::What), &k)
        }
    };
    Some(said.unwrap_or_else(|| sympathise(reg)))
}
