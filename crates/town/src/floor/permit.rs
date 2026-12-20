//! Who may speak in a group of three or more, and when.

use super::*;

impl Floor {
    /// Decides whether `me` may start a line now. `near` counts the awake people within hearing of
    /// `me` besides itself; the floor governs groups of at least three. `answer` marks a reply to
    /// the line just said to `me`: it is the floor's own next turn.
    ///
    /// A check is not a line: it grants `me` no membership and charges no credit (credit is spent in `note_turn`, by a
    /// line actually said). A permit is a reservation of the caller's own turn: the caller says the line at once, which
    /// takes the floor, so a second bid in the same instant meets `Overlap`. Callers visit residents by ascending
    /// person id, which breaks a tie of equal new bids; a bid held back queues by (time, person id).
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
                    push_bounded(&mut self.interruptions, Interruption { by: me.who, over: t.speaker, group: gid, at: now, over_speech: t.speech }, LOG_MAX);
                    // Only what the broken line had not said yet waits; a line said to its end is left alone.
                    Self::suspend_in(&mut self.threads, t.speech, t.at, t.ends, now);
                    self.tally.interrupted += 1;
                    Permit::Interrupt
                }
                None => {
                    self.tally.allowed += 1;
                    Permit::Allow
                }
            };
        }
        // One who is not a member yet holds a full purse; asking does not make it a member.
        let credit = match g.members.iter_mut().find(|m| m.who == me.who) {
            Some(m) => {
                Self::refill(m, now);
                m.credit
            }
            None => CREDIT_MAX,
        };
        let theirs = turn.is_some_and(|t| t.to == Some(me.who) && now < t.ends.plus(BEAT));
        // Two voices that have answered each other `RUN_MAX` times running let the floor fall quiet for a spell.
        let tired = answer && g.run >= RUN_MAX && g.last.is_some_and(|t| now.since(t.at) < QUIET);
        let why = if overlap {
            Some(Why::Overlap)
        } else if tired {
            Some(Why::Run)
        } else if turn.is_some_and(|t| now < t.ends.plus(BEAT)) && !theirs && !answer {
            Some(Why::TheirTurn)
        } else if value == Value::Low && !answer && g.last.is_some_and(|t| now.since(t.at) < QUIET) {
            Some(Why::Quiet)
        } else if credit == 0 && !answer && !theirs {
            Some(Why::NoCredit)
        } else if !answer && !theirs && value != Value::Low {
            // Served in order: the first still waiting that could speak goes first.
            let spare = |w: PersonId| g.members.iter().find(|m| m.who == w).is_none_or(|m| m.credit > 0);
            let head = g.queue.iter().find(|&&(w, _)| spare(w));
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
                // Small talk, the spent and the tired do not queue.
                if value != Value::Low && !matches!(why, Why::NoCredit | Why::Run) && !g.queue.iter().any(|&(w, _)| w == me.who) {
                    push_bounded(&mut g.queue, (me.who, now), QUEUE_MAX);
                    // Equal new bids wait in the order of their person ids, whichever was asked first.
                    g.queue.sort_by_key(|&(w, at)| (at.0, w.0));
                }
                let gid = g.id;
                // One entry per wait of one person: the person's own last entry decides, whoever else was held back in between,
                // and the person's own line, or a line addressed to them, since (the member's `last`) ends the wait that entry recorded.
                let spoke_since = |d: &Deferral| g.members.iter().find(|m| m.who == me.who).is_some_and(|m| m.last > d.at);
                let same_wait = self.deferrals.iter().rev().find(|d| d.who == me.who).is_some_and(|d| d.group == gid && d.why == why && !spoke_since(d));
                if !same_wait {
                    push_bounded(&mut self.deferrals, Deferral { who: me.who, group: gid, at: now, why }, LOG_MAX);
                }
                match why {
                    Why::Overlap => self.tally.overlap += 1,
                    Why::TheirTurn => self.tally.their_turn += 1,
                    Why::Quiet => self.tally.quiet += 1,
                    Why::NoCredit => self.tally.no_credit += 1,
                    Why::Queue => self.tally.queue += 1,
                    Why::Run => self.tally.run += 1,
                }
                Permit::Defer(why)
            }
        }
    }
}
