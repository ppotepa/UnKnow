//! The floor as the town's `Life` uses it: the value of a line and the look at each group.

use super::*;

/// How much a candidate line is worth saying now, to the floor: a warning that presses breaks
/// it, small talk and lines that matter little wait for a quiet spell.
pub fn value_of(c: &Candidate) -> Value {
    let act = c.plan.as_ref().map(|p| p.utt.act);
    if matches!(act, Some(Act::Warn | Act::Exclaim)) && c.urgency >= URGENT {
        Value::Urgent
    } else if matches!(c.kind, CandKind::Greet | CandKind::Suggest) || i32::from(c.urgency) * i32::from(c.relevance) / 100 < LOW_BELOW {
        Value::Low
    } else {
        Value::Normal
    }
}

/// The urgency from which a warning or an outcry may break the floor.
pub(super) const URGENT: u8 = 90;
/// A line whose urgency times relevance (in percent) is below this is small talk.
pub(super) const LOW_BELOW: i32 = 25;
/// How long a resident who went to join a group keeps walking.
pub(super) const WALK_FOR: u64 = 10 * GameTime::MINUTE;
/// How long a line heard stays a reason to join.
pub(super) const OVERHEARD_FOR: u64 = 2 * GameTime::MINUTE;

impl Life {
    /// The people awake who have a body: townsfolk who are not asleep, and visitors.
    pub(super) fn sounding(&self, sim: &Sim) -> Vec<Stand> {
        self.chat_stands(sim).into_iter().filter(|s| s.who.index() >= self.folk || !asleep(sim, s.who)).collect()
    }

    /// Whether the floor lets `who` say the candidate now (organic mode; a group of three or more). A check grants no
    /// membership and spends no credit; a line that is said spends it (`Floor::note_turn`). A line held back is
    /// logged with who waited and why (`Floor::deferrals`).
    pub(crate) fn floor_allows(&mut self, who: PersonId, me: &Stand, c: &Candidate, cx: &Ctx) -> bool {
        let now = cx.sim.now();
        let stands = self.sounding(cx.sim);
        let sight = Sight::of(cx.sim.world(), &stands);
        let near = stands.iter().filter(|s| s.who != who && close(&sight, s, me)).count();
        let answer = c.kind == CandKind::Answer;
        matches!(self.chat.floor_mut().permit(me, &sight, near, value_of(c), answer, now), Permit::Allow | Permit::Interrupt)
    }

    /// Once a look: residents who walked over have arrived, members whose part is over leave, and
    /// a resident who overheard a topic it cares about joins the ones who are talking of it.
    pub(crate) fn floor_look(&mut self, cx: &mut Ctx) {
        let now = cx.sim.now();
        let stands = self.sounding(cx.sim);
        let arrived = self.chat.floor_mut().arrived(&Sight::of(cx.sim.world(), &stands), now);
        for (who, _) in arrived {
            if matches!(cx.sim.errand(who), Some(e) if matches!(e.goal, Goal::Person(_))) {
                cx.sim.end_errand(who);
            }
        }
        let sight = Sight::of(cx.sim.world(), &stands);
        let folk = self.folk;
        let works = |w: PersonId| w.index() < folk && cx.sim.bodies()[w.index()].activity == Activity::Work;
        let gone = self.chat.floor_mut().review(&sight, now, &works);
        // Whoever went out of the talk takes its threads with it (`Floor::review`), and the replies queued by it or for it are not said (D-R5-3).
        for left in &gone {
            self.chat.drop_replies_of(left.who);
        }
        // Threads of pairs that went out of hearing end; a reply that an interruption cut short is taken up again once
        // the line in the way has ended, when the two are still near, awake and want it (`Floor::tend_threads`).
        {
            let awake = |w: PersonId| !asleep(&*cx.sim, w);
            self.chat.floor_mut().tend_threads(&sight, now, &awake);
        }
        // What residents overheard since the last look, oldest first.
        let heard: Vec<(PersonId, PersonId, String)> = self
            .chat
            .heard_log()
            .iter()
            .rev()
            .take_while(|h| now.since(h.at) <= OVERHEARD_FOR)
            .filter(|h| h.listener.index() < folk && h.perceived_address != PerceivedAddress::ToMe && !h.perceived_surface.contains("..."))
            .filter_map(|h| match h.perceived_speaker {
                PerceivedSpeaker::Known(p) if p != h.listener => Some((h.listener, p, h.perceived_surface.clone())),
                _ => None,
            })
            .collect();
        for (who, from, text) in heard.into_iter().rev() {
            if asleep(cx.sim, who) || self.chat.floor().group_of(who).is_some() {
                continue;
            }
            let Some(topic) = self.cared_topic(who, from, &text, cx) else { continue };
            if self.chat.floor_mut().join(who, from, topic, now).is_none() {
                continue;
            }
            // Come over, when not at work or on the way elsewhere, and the speaker is a townsman to walk to.
            let (me, them) = (stands.iter().find(|s| s.who == who), stands.iter().find(|s| s.who == from));
            let far = matches!((me, them), (Some(a), Some(b)) if !close(&Sight::of(cx.sim.world(), &stands), a, b));
            let free = cx.sim.errand(who).is_none() && !matches!(cx.sim.bodies()[who.index()].activity, Activity::Work | Activity::Errand);
            if far && free && from.index() < folk {
                let until = now.plus(WALK_FOR);
                cx.sim.send(who, Goal::Person(from), until);
                self.chat.floor_mut().walks(who, from, until);
            }
        }
    }
}
