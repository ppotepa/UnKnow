//! Who may speak in a group of three or more, and when.

use super::*;

impl Floor {
    /// Decides whether `me` may start a line now. `near` counts the awake people within hearing of
    /// `me` besides itself; the floor governs groups of at least three. `answer` marks a reply to
    /// the line just said to `me`: it is the floor's own next turn.
    pub fn permit(&mut self, me: &Stand, stands: &[Stand], near: usize, value: Value, answer: bool, now: GameTime) -> Permit {
        if near + 1 < GROUP_MIN {
            return Permit::Allow;
        }
        let Some(gi) = self.locate(me, stands) else {
            self.tally.allowed += 1;
            return Permit::Allow;
        };
        let g = &mut self.groups[gi];
        g.queue.retain(|&(_, at)| now.since(at) <= QUEUE_FOR);
        let turn = g.last.filter(|t| t.speaker != me.who);
        let overlap = turn.is_some_and(|t| now < t.ends);
        // Urgent: breaks the floor, but not every few minutes.
        let may_break = value == Value::Urgent && !g.interrupted.iter().any(|&(w, at)| w == me.who && now.since(at) < INTERRUPT_GAP);
        if may_break {
            g.interrupted.retain(|&(_, at)| now.since(at) < INTERRUPT_GAP);
            g.interrupted.push((me.who, now));
            g.queue.retain(|&(w, _)| w != me.who);
            let gid = g.id;
            return match turn.filter(|t| now < t.ends.plus(BEAT)) {
                Some(t) => {
                    push_bounded(&mut self.interruptions, Interruption { by: me.who, over: t.speaker, group: gid, at: now }, LOG_MAX);
                    self.tally.interrupted += 1;
                    Permit::Interrupt
                }
                None => {
                    self.tally.allowed += 1;
                    Permit::Allow
                }
            };
        }
        let m = Self::member_mut(g, me.who, now);
        Self::refill(m, now);
        let credit = m.credit;
        let theirs = turn.is_some_and(|t| t.to == Some(me.who) && now < t.ends.plus(BEAT));
        let why = if overlap {
            Some(Why::Overlap)
        } else if turn.is_some_and(|t| now < t.ends.plus(BEAT)) && !theirs && !answer {
            Some(Why::TheirTurn)
        } else if value == Value::Low && !answer && g.last.is_some_and(|t| now.since(t.at) < QUIET) {
            Some(Why::Quiet)
        } else if credit == 0 && !answer && !theirs {
            Some(Why::NoCredit)
        } else if !answer && !theirs && value != Value::Low {
            // Served in order: the first still waiting that could speak goes first.
            let head = g.queue.iter().find(|&&(w, _)| g.members.iter().any(|m| m.who == w && m.credit > 0));
            head.filter(|&&(w, _)| w != me.who).map(|_| Why::Queue)
        } else {
            None
        };
        match why {
            None => {
                g.queue.retain(|&(w, _)| w != me.who);
                self.tally.allowed += 1;
                Permit::Allow
            }
            Some(why) => {
                // Small talk and the spent do not queue.
                if value != Value::Low && why != Why::NoCredit && !g.queue.iter().any(|&(w, _)| w == me.who) {
                    push_bounded(&mut g.queue, (me.who, now), QUEUE_MAX);
                }
                match why {
                    Why::Overlap => self.tally.overlap += 1,
                    Why::TheirTurn => self.tally.their_turn += 1,
                    Why::Quiet => self.tally.quiet += 1,
                    Why::NoCredit => self.tally.no_credit += 1,
                    Why::Queue => self.tally.queue += 1,
                }
                Permit::Defer(why)
            }
        }
    }
}
