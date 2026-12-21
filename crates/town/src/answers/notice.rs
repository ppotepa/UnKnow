//! The notice board as anyone may be pointed to it (RAPORT A5; contract C3 of the playtest work): a posting is public, so
//! what is posted is told with no acquaintance asked for, to one who seeks work and to one who asks what is on the board.
//! Said by the same line the book gives a request (`news::work_line`), never by a string.

use super::news::{work_line, Ask};
use crate::request::Request;
use crate::speech::Ground;
use lingua::say::{Np, Say};
use lingua::acts::Act;
use lingua::concepts::Concept;
use lingua::marks::Certainty;
use lingua::speech_plan::SpeechPlan;
use crate::Life;

impl Life {
    /// The id of the first open request anyone may be pointed to: a posting is public, so no acquaintance is asked for. It is
    /// open and its beast, if it names one, is not yet dead: the same filter as [`posted`].
    pub fn notice_hint(&self, sim: &sim::Sim) -> Option<u32> {
        self.requests.iter().find(|r| r.open() && !r.beast_gone(sim)).map(|r| r.id)
    }
}

/// The first posted request that `asker` neither wrote, backs, nor has taken up: one they may still be pointed to.
pub(crate) fn posted_for<'a>(g: &Ground<'a>, asker: kernel::PersonId) -> Option<&'a Request> {
    g.requests.iter().find(|r| r.open() && !r.beast_gone(g.sim) && !r.backs(asker) && r.author != asker && r.terms_of(asker).is_none())
}

/// What the board holds as the listener tells it to `a.asker`: the deed of the first request they may be pointed to ("Someone
/// should kill the boar."), whoever tells.
pub(crate) fn board_line(a: &Ask) -> Option<SpeechPlan> {
    posted_for(a.g, a.asker).map(|r| work_line(a, r))
}

/// The second part of the line `board_line` says: what the job pays ("The job pays 13 coins."), only after that very line.
pub(crate) fn board_pay(a: &Ask, said: &SpeechPlan) -> Option<SpeechPlan> {
    let r = posted_for(a.g, a.asker)?;
    if work_line(a, r) != *said || r.reward() == 0 {
        return None;
    }
    Some(Say::new(Act::Assert, Concept::Pay).agent(Np::The(Concept::Job)).coins(u32::from(r.reward())).certainty(Certainty::Sure).register(a.reg).plan())
}

/// The third part of the board line: where it stands ("The notice board is <the square>."), said only by one who knows a square
/// (`place::known_places`), after that very line. Built as the place answers build it.
pub(crate) fn board_where(a: &Ask, said: &SpeechPlan) -> Option<SpeechPlan> {
    let r = posted_for(a.g, a.asker)?;
    if work_line(a, r) != *said {
        return None;
    }
    let pa = super::place::Ask { me: a.me, asker: a.asker, now: a.now, reg: a.reg, g: a.g };
    let known = super::place::known_places(&pa);
    let square = a.g.sim.world().places.iter().find(|p| p.kind == world::PlaceKind::Square && known.contains(&p.id))?;
    Some(Say::new(Act::Assert, Concept::Be).agent(Np::The(Concept::NoticeBoard)).thing(Np::Name(square.name.clone())).certainty(Certainty::Sure).register(a.reg).plan())
}

#[cfg(test)]
#[path = "notice_tests.rs"]
mod tests;
