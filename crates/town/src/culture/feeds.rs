//! What the culture takes in from talk, projects, reports and company.

use super::*;

impl Culture {
    /// Takes in what the chat did since the last look: each reply spoken to a
    /// resident tells them how they were addressed and whether they were helped
    /// or refused; the counters say which acceptances were deeds, and when a
    /// promise or a loan was settled. The counters name no one, so settlements
    /// go to those waiting longest, oldest first (a known approximation when
    /// several settle in one call). `familiar(a, b)` tells whether two people know each other.
    pub fn feed_chat(&mut self, spoken: &[Spoken], before: Counters, after: Counters, day: u32, familiar: &dyn Fn(PersonId, PersonId) -> bool) {
        use SpeechAct as Act;
        let mut loan_deeds = after.loans.saturating_sub(before.loans);
        let mut other_deeds = (after.sales + after.supports).saturating_sub(before.sales + before.supports);
        for s in spoken {
            let (me, Some(to)) = (s.utter.speaker, s.utter.to) else { continue };
            match s.plan.register {
                Register::Polite | Register::Warm => self.live(to, Lived::PoliteTo, day),
                Register::Curt => self.live(to, Lived::CurtTo, day),
                _ => {}
            }
            let stranger = !familiar(me, to);
            match s.plan.utt.act {
                Act::Refuse => self.live(to, Lived::Refused { by: me, stranger }, day),
                Act::Accept if loan_deeds > 0 => {
                    loan_deeds -= 1;
                    if self.loans.len() < MOST_OWED {
                        self.loans.push(me);
                    }
                    self.live(to, Lived::Helped { by: me, stranger }, day);
                }
                Act::Accept if other_deeds > 0 => {
                    other_deeds -= 1;
                    self.live(to, Lived::Helped { by: me, stranger }, day);
                }
                Act::Thank if self.promises.len() < MOST_OWED => self.promises.push(me),
                _ => {}
            }
        }
        let gone = |a: u32, b: u32| a.saturating_sub(b) as usize;
        for (n, e) in [
            (gone(after.promises_kept, before.promises_kept), Lived::Kept),
            (gone(after.promises_broken, before.promises_broken), Lived::Broken),
        ] {
            for _ in 0..n.min(self.promises.len()) {
                let who = self.promises.remove(0);
                self.live(who, e, day);
            }
        }
        for (n, e) in [
            (gone(after.loans_returned, before.loans_returned), Lived::Returned),
            (gone(after.loans_overdue, before.loans_overdue), Lived::Broken),
        ] {
            for _ in 0..n.min(self.loans.len()) {
                let who = self.loans.remove(0);
                self.live(who, e, day);
            }
        }
    }

    /// Takes in what the shared projects did today.
    pub fn feed_projects(&mut self, events: &[Event], projects: &Projects, day: u32) {
        for e in events {
            match *e {
                Event::Pledged(_, who) => self.live(who, Lived::Joined, day),
                Event::Broke(pid, who) => {
                    if let Some(p) = projects.list().iter().find(|p| p.id == pid) {
                        let mut left: Vec<PersonId> = p.pledges.iter().map(|pl| pl.who).collect();
                        left.push(p.proposer);
                        left.sort();
                        left.dedup();
                        for other in left.into_iter().filter(|&o| o != who) {
                            self.live(other, Lived::Deserted, day);
                        }
                    }
                }
                Event::Lent(_, owner, borrower, _) => {
                    let stranger = self.stranger(borrower, owner);
                    self.live(borrower, Lived::Helped { by: owner, stranger }, day);
                }
                Event::Returned(_, owner, _, _) => self.live(owner, Lived::Returned, day),
                Event::Refused(pid, who) => {
                    if let Some(p) = projects.list().iter().find(|p| p.id == pid) {
                        let stranger = self.stranger(p.proposer, who);
                        self.live(p.proposer, Lived::Refused { by: who, stranger }, day);
                    }
                }
                _ => {}
            }
        }
    }

    /// Takes in one report of the town's life: help offered, a request done
    /// for someone, an offer to take up a request turned down.
    pub fn feed_report(&mut self, what: &What, day: u32) {
        match what {
            What::Act(Act::Offered { who, to, .. }) if who != to => {
                let stranger = self.stranger(*to, *who);
                self.live(*to, Lived::Helped { by: *who, stranger }, day);
            }
            What::Act(Act::Done { by, known, .. }) if by != known => {
                let stranger = self.stranger(*known, *by);
                self.live(*known, Lived::Helped { by: *by, stranger }, day);
            }
            What::Act(Act::Asked { who, of, got: Some(_) }) if who != of => {
                let stranger = self.stranger(*who, *of);
                self.live(*who, Lived::Helped { by: *of, stranger }, day);
            }
            What::Act(Act::Back { who, author, .. }) if who != author => {
                let stranger = self.stranger(*author, *who);
                self.live(*author, Lived::Helped { by: *who, stranger }, day);
            }
            What::Act(Act::Answer { who, to, answer: Answer::Decline, .. }) if who != to => {
                let stranger = self.stranger(*to, *who);
                self.live(*to, Lived::Refused { by: *who, stranger }, day);
            }
            What::Act(Act::Answer { who, to, answer: Answer::Agree, .. }) | What::Act(Act::Accept { who: to, with: who, .. }) if who != to => {
                self.live(*who, Lived::Joined, day);
                self.live(*to, Lived::Joined, day);
            }
            What::Act(Act::FoundOut { who, .. }) => self.live(*who, Lived::Broken, day),
            What::Op { op: Op::Pay { to, .. }, .. } => self.live(*to, Lived::Kept, day),
            _ => {}
        }
    }

    /// Two residents exchanged a word: a quarrel when `heated`, else a civil one. Both lived it.
    pub fn feed_talk(&mut self, a: PersonId, b: PersonId, heated: bool, day: u32) {
        if a == b {
            return;
        }
        let e = if heated { Lived::CurtTo } else { Lived::PoliteTo };
        self.live(a, e, day);
        self.live(b, e, day);
    }
}
