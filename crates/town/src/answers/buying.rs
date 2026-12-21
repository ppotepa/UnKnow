//! "Do you want to buy something?": whether the one asked would buy, decided from what this resident
//! believes it lacks and whether it can pay (packet P15, docs/lingua.md section 22).
//!
//! The question is read from its message, so every wording with the same buyer and the same open goods
//! is one question. It is a question only: nothing here quotes a price, opens an offer or moves a coin.
//! What was spoken of before never fills goods the speaker left open.
use kernel::{GameTime, PersonId};
use lingua::concepts::Concept;
use lingua::marks::Register;
use lingua::speech_plan::SpeechPlan;
use lingua::english::lead::Response;
use lingua::say::{Np, Say};
use lingua::acts::Act;
use lingua::say::Arg;
use lingua::speech_plan::Content;
use lingua::mcl::Message;

use super::exchange;
use super::projection::{self, Theme};
use crate::speech::Ground;

/// What the question offers the one asked.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Offered {
    /// "something", "anything", or nothing named.
    Unsaid,
    /// A kind that was named, as the plan of the line holds it.
    Named,
}

/// Whether the line asks the one spoken to if they would buy from the one who speaks. `unread`: some word of the line
/// is not known, so goods nobody can name are a word to ask about, not goods left open. The reading is
/// `projection::purchase`, the one core; this keeps its older name and answer.
pub(crate) fn asked(m: &Message, unread: bool) -> Option<Offered> {
    Some(match projection::purchase(m, unread)?.theme {
        Theme::Open => Offered::Unsaid,
        Theme::Named(_) => Offered::Named,
    })
}

/// The named goods as a question for a bid, with the owner and the number that were said.
pub(crate) fn for_bid(c: &Content) -> Option<Content> {
    let what = if c.pred == Concept::Want { &c.patient } else { &c.thing };
    let Arg::Thing { concept, .. } = what else { return None };
    crate::reply::kind_of(*concept)?;
    let mut k = Content::new(Concept::Buy);
    k.agent = Arg::Addressee;
    k.patient = Arg::Speaker;
    k.thing = what.clone();
    k.owner = c.owner.clone();
    k.qty = c.qty;
    Some(k)
}

/// The answer when no goods were named. A resident that believes it lacks something and can pay names
/// the thing; one that lacks nothing it knows of asks what is offered; one that cannot pay or does not
/// care to deal declines with the same words, so that the words never tell which of the two it was.
pub(crate) fn answer(me: PersonId, g: &Ground, now: GameTime, reg: Register, willing: bool) -> SpeechPlan {
    if !willing || !exchange::can_pay(me, g) {
        return Response::NotBuying.plan(reg);
    }
    match exchange::needs(me, g, now).first() {
        Some(need) => Say::new(Act::Assert, Concept::Want).agent(Np::Speaker)
            .thing(Np::Bare(Concept::Buy)).patient(Np::Bare(need.concept)).register(reg).plan(),
        None => Response::AskGoods.plan(reg),
    }
}
