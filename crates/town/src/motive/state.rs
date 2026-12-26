//! What the motive rules remember: the methods of `Motives` (A11).

use super::*;

impl Motives {
    /// True while the clock is between two whole minutes: a driver that steps a second at a time
    /// while the chat is waiting then lands on the minute, where every look happens, so that a run
    /// and its replay look at the same instants whatever the driver's step.
    pub fn off_grid(&self) -> bool {
        self.off_grid
    }

    pub fn tally(&self) -> Tally {
        self.tally
    }

    /// The pending lines of the residents and what became of them.
    pub fn scheduler(&self) -> &Scheduler {
        &self.sched
    }

    /// Counts a line of a resident that was emitted (called by the chat for every emission).
    pub fn count(&mut self, resident: bool, motive: Option<Motive>) {
        if !resident {
            return;
        }
        self.tally.lines += 1;
        if let Some(m) = motive {
            self.tally.motived += 1;
            self.tally.by_motive[m.slot() as usize] += 1;
        }
    }

    /// A promise or a loan of `about` came due and `holder` saw it kept or broken.
    pub(crate) fn note_kept(&mut self, holder: PersonId, about: PersonId, kept: bool) {
        self.learn.push(Learn::Kept { holder, about, kept });
    }

    /// A gift of `giver` was read by `receiver`: the changes it made, in percent.
    pub(crate) fn note_gift(&mut self, receiver: PersonId, giver: PersonId, liking: i32, suspicion: i32, now: GameTime) {
        self.learn.push(Learn::Gift { receiver, giver, liking, suspicion, at: now });
    }

    /// The promises and loans said so far.
    pub fn spoken(&self) -> &crate::commitment::Promises {
        &self.spoken
    }

    /// Where a promise or a lend admitted in speech becomes a commitment with a deadline.
    pub(crate) fn spoken_mut(&mut self) -> &mut crate::commitment::Promises {
        &mut self.spoken
    }

    /// Feeds the suspicions into a hash (organic speech only).
    pub(crate) fn hash_suspicion(&self, h: &mut kernel::Hash64) {
        self.spoken.hash_into(h);
        h.u64(self.suspicion.len() as u64);
        for (&(a, b), &(v, at)) in &self.suspicion {
            h.u32(a).u32(b).u32(v as u32).u64(at.0);
        }
        // Lines chosen and not yet said: they block a second proposal and say when the first goes out (S07).
        self.sched.hash_active(h);
    }

    /// How wary `holder` is of `of`, 0 to 100: raised by a gift read as a motive, one point less
    /// for every half hour since.
    pub fn suspicion(&self, holder: PersonId, of: PersonId, now: GameTime) -> i32 {
        self.suspicion.get(&(holder.0, of.0)).map_or(0, |&(v, at)| (v - (now.since(at) / (30 * GameTime::MINUTE)) as i32).max(0))
    }

    /// `who` has asked `to` for something that is still unanswered today.
    pub(crate) fn open_request(&self, who: PersonId, to: PersonId, now: GameTime) -> bool {
        self.asked.range((who.0, to.0, 0)..=(who.0, to.0, u16::MAX)).any(|(_, a)| a.answer.is_none() && a.at.day() == now.day())
    }

    /// A price between the two was refused, either way, within a day.
    pub(crate) fn recent_refusal(&self, a: PersonId, b: PersonId, now: GameTime) -> bool {
        self.outcomes.iter().any(|o| o.ending == Ending::Declined && now.since(o.at) <= GameTime::DAY && ((o.who == a && o.to == b) || (o.who == b && o.to == a)))
    }

    /// What requests ended in, oldest first (bounded).
    pub fn outcomes(&self) -> &[Outcome] {
        &self.outcomes
    }

    /// What `who` asked of whom for what, still unanswered today (for the context of a decision).
    pub(crate) fn asks_by(&self, who: PersonId, now: GameTime) -> Vec<(PersonId, Stuff, GameTime)> {
        self.asked
            .range((who.0, 0, 0)..=(who.0, u32::MAX, u16::MAX))
            .filter(|(_, a)| a.answer.is_none() && a.at.day() == now.day())
            .map(|(&(_, to, _), a)| (PersonId(to), a.kind, a.at))
            .collect()
    }

    /// What `who` asked of `to` for `kind` today, if anything.
    pub fn asked(&self, who: PersonId, to: PersonId, kind: Stuff) -> Option<&Asked> {
        self.asked.get(&(who.0, to.0, kind as u16))
    }

    /// The same unresolved request can draw attention and subsequently be answered.
    pub(crate) fn awaiting(&self, who: PersonId, to: PersonId, concept: lingua::mcl::Concept, now: GameTime) -> Option<Stuff> {
        let kinds = crate::concepts::things_of_mcl(concept);
        let mut open = kinds.iter().copied().filter(|&k| self.asked(who, to, k).is_some_and(|a| {
            a.answer.is_none() && a.at <= now && a.at.day() == now.day()
                && (kinds.len() == 1 || now.since(a.at) <= HEARD_FOR)
        }));
        let first = open.next()?;
        open.next().is_none().then_some(first)
    }

    /// True while putting the same request to the same person again would only repeat it: it was
    /// put today, was answered (or has been put twice), and the lack is the same. A new day, a
    /// changed lack or another person lifts it.
    pub(super) fn blocked(&self, who: PersonId, to: PersonId, kind: Stuff, lacking: u32, now: GameTime) -> bool {
        self.asked(who, to, kind).is_some_and(|a| a.at.day() == now.day() && a.lacking == lacking && (a.answer.is_some() || a.tries >= 2))
    }

    /// A resident spoke a reply: it has had its say, and its own motives wait their turn.
    pub(crate) fn replied(&mut self, who: PersonId, now: GameTime) {
        self.last_said.insert(who.0, now);
    }

    pub(super) fn push_outcome(&mut self, o: Outcome) {
        self.outcomes.push(o);
        if self.outcomes.len() > KEEP {
            self.outcomes.remove(0);
        }
    }

    /// Everyone near has been asked and the need stands: recorded once a day per kind.
    pub(super) fn note_unmet(&mut self, who: PersonId, to: PersonId, kind: Stuff, now: GameTime) {
        let seen = self.outcomes.iter().any(|o| o.who == who && o.kind == kind && o.ending == Ending::Unmet && o.at.day() == now.day());
        if !seen {
            self.push_outcome(Outcome { who, to, kind, at: now, ending: Ending::Unmet });
        }
    }

    /// A sale was made: both sides will look at what they hold, and the buyer's open request ends.
    /// `carried`: the goods were the seller's own, in hand, so the buyer saw all the seller held.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn note_sold(&mut self, buyer: PersonId, seller: PersonId, kind: Stuff, qty: u32, coins: u32, carried: bool, now: GameTime) {
        self.learn.push(Learn::Sold { buyer, seller, kind, qty, carried });
        self.push_outcome(Outcome { who: buyer, to: seller, kind, at: now, ending: Ending::Bought { qty, coins } });
    }

    /// Others can learn about stock, but only the intended listener can count a directed answer.
    pub(crate) fn note_heard(&mut self, listener: PersonId, speaker: PersonId, to: Option<PersonId>, a: &lingua::speech_plan::Analysis, now: GameTime) {
        let Some(r) = a.readings.first().filter(|r| r.confidence >= 50 && !crate::reply::left_unread(a) && a.class_only.is_empty()) else { return };
        let Some(c) = r.utt.content.as_ref() else { return };
        let concept = match &c.thing {
            Arg::Thing { concept, .. } => *concept,
            _ => return,
        };
        let addressed = to.is_none_or(|p| p == listener);
        let pending = if addressed { self.awaiting(listener, speaker, concept.mcl(), now) } else { None };
        let kind = pending.or_else(|| match crate::concepts::things_of_mcl(concept.mcl()) {
            [item] => Some(*item),
            _ => None,
        });
        let Some(kind) = kind else { return };
        let answer = match r.utt.act {
            Act::Assert if c.pred == Concept::Have && c.agent == Arg::Speaker => {
                let value = if c.neg { Some(0) } else { c.qty.map(|q| q as i32) };
                self.learn.push(Learn::Told { who: listener, teller: speaker, key: person_key(kind, speaker), value, at: now });
                if let Some(v) = value {
                    self.learn.push(Learn::Reported { who: listener, reporter: speaker, key: person_key(kind, speaker), value: v, at: now });
                }
                if c.neg {
                    Some(Answer::NoStock)
                } else {
                    c.qty.map(Answer::Has)
                }
            }
            Act::Assert if c.pred == Concept::Cost && c.coins.is_some() => Some(Answer::Quoted { qty: c.qty.unwrap_or(1), coins: c.coins.unwrap_or(0) }),
            _ => None,
        };
        let Some(answer) = answer.filter(|_| addressed) else { return };
        // A price can follow an earlier stock answer about this same item.
        let Some(ask) = self.asked.get_mut(&(listener.0, speaker.0, kind as u16)) else { return };
        let follow_up = matches!(answer, Answer::Quoted { .. }) && ask.at.day() == now.day()
            && matches!(ask.answer, Some(Answer::Has(_) | Answer::Quoted { .. }));
        if pending.is_none() && !follow_up {
            return;
        }
        ask.answer = Some(answer);
        if answer == Answer::NoStock {
            self.push_outcome(Outcome { who: listener, to: speaker, kind, at: now, ending: Ending::NoStock });
        }
    }

    /// The listener refused the price the speaker named: the request ends declined.
    pub(crate) fn note_declined(&mut self, who: PersonId, to: PersonId, concept: Concept, now: GameTime) {
        let kinds = kinds_for(concept);
        let Some(kind) = kinds.iter().copied().find(|&k| self.asked(who, to, k).is_some()).or_else(|| kinds.first().copied()) else { return };
        if let Some(ask) = self.asked.get_mut(&(who.0, to.0, kind as u16)) {
            ask.answer = Some(Answer::Refused);
        }
        self.push_outcome(Outcome { who, to, kind, at: now, ending: Ending::Declined });
    }

    /// A pair greets once a day, whoever begins: `who` may greet `o` when neither has today (packet M5:
    /// a second greeting in the afternoon only repeated the first).
    pub(crate) fn may_greet(&self, who: PersonId, o: PersonId, now: GameTime) -> bool {
        let half = now.day() as u32 + 1;
        self.greeted.get(&(who.0, o.0)).is_none_or(|&h| h < half) && self.greeted.get(&(o.0, who.0)).is_none_or(|&h| h < half)
    }

    /// Whether the pair greeted on the day before.
    pub(crate) fn greeted_yesterday(&self, who: PersonId, o: PersonId, now: GameTime) -> bool {
        let today = now.day() as u32 + 1;
        [(who.0, o.0), (o.0, who.0)].iter().any(|k| self.greeted.get(k).is_some_and(|&h| h + 1 == today))
    }

    /// The outcome of a request `who` put to `to`, ended since `who` last spoke of it, and when.
    pub(super) fn fresh_outcome(&self, who: PersonId, to: PersonId, now: GameTime) -> Option<Outcome> {
        self.outcomes
            .iter()
            .rev()
            .take_while(|o| now.since(o.at) <= 20 * GameTime::MINUTE)
            .find(|o| o.who == who && o.to == to && !matches!(o.ending, Ending::Unmet) && self.reacted.get(&(who.0, to.0, o.kind as u16)).is_none_or(|&t| t < o.at))
            .copied()
    }

    /// Whom the memory of repeats files a candidate under; none for a kind it does not keep.
    fn content_listener(c: &Candidate) -> Option<u32> {
        match (c.kind, c.target) {
            (CandKind::Tell, SpeechTarget::Person(o)) => Some(o.0 + 1),
            (CandKind::Tell | CandKind::Remark | CandKind::Suggest | CandKind::Mutter, _) => Some(0),
            _ => None,
        }
    }

    /// What the content of a candidate is for the memory of repeats: the kinds that M4 added say a
    /// thing about the day or the stock; a fact is told to a person, a remark or a mutter is a
    /// resident's own and goes by day. Greetings, requests and replies have their own rules.
    pub(super) fn content_key(who: PersonId, c: &Candidate) -> Option<(u32, u32, String)> {
        let p = c.plan.as_ref()?;
        let listener = Self::content_listener(c)?;
        let claim = c.claim().map(|x| (x.key.kind, x.key.subject));
        Some((who.0, listener, format!("{:#x} {:?} {:?} {:?}", tag(c), p.utt.act, p.utt.content, claim)))
    }

    /// How many times `who` said this content lately, and whether saying it now would only repeat
    /// it: a fact already told to this listener (same value) today, or a remark or mutter already
    /// said today. A new day or a changed fact lifts it.
    pub(crate) fn repeat_state(&self, who: PersonId, c: &Candidate, now: GameTime) -> (u8, bool) {
        // Nothing kept for this pair: nothing to compare, and the content is not written out.
        let Some(listener) = Self::content_listener(c) else { return (0, false) };
        if self.content.range((who.0, listener, String::new())..).next().is_none_or(|(k, _)| (k.0, k.1) != (who.0, listener)) {
            return (0, false);
        }
        let Some(key) = Self::content_key(who, c) else { return (0, false) };
        let Some(&(day, value, count)) = self.content.get(&key) else { return (0, false) };
        let today = now.day() as u32;
        if today.saturating_sub(day) > 7 {
            return (0, false);
        }
        let same = c.claim().is_none_or(|x| x.value == value);
        (count, day == today && same)
    }

    /// True when `who` said `text` within the last seven days.
    pub(crate) fn said_lately(&self, who: PersonId, text: &str, now: GameTime) -> bool {
        let today = now.day() as u32;
        self.surfaces.get(&who.0).is_some_and(|v| v.iter().any(|(d, t)| t == text && today.saturating_sub(*d) <= 7))
    }

    /// Keeps what a resident said, for `said_lately`.
    pub(crate) fn note_surface(&mut self, who: PersonId, text: &str, now: GameTime) {
        let v = self.surfaces.entry(who.0).or_default();
        v.push((now.day() as u32, text.to_string()));
        if v.len() > 64 {
            v.remove(0);
        }
    }

    pub(super) fn said(&mut self, who: PersonId, c: &Candidate, lacking: u32, now: GameTime) {
        let (m, to) = (c.motive, c.target);
        if let Some(key) = Self::content_key(who, c) {
            let today = now.day() as u32;
            let count = self.content.get(&key).filter(|e| today.saturating_sub(e.0) <= 7).map_or(0, |e| e.2);
            self.content.insert(key, (today, c.claim().and_then(|x| x.value), count.saturating_add(1)));
            if self.content.len() > KEEP {
                self.content.retain(|_, e| today.saturating_sub(e.0) <= 1);
            }
            while self.content.len() > KEEP {
                self.content.pop_first();
            }
        }
        if let Some(class) = Class::of(c) {
            self.tally.by_class[class as usize] += 1;
        }
        if let (Motive::Shortage(k), SpeechTarget::Person(o), CandKind::Thank | CandKind::Remark) = (m, to, c.kind) {
            self.reacted.insert((who.0, o.0, k as u16), now);
            while self.reacted.len() > KEEP {
                self.reacted.pop_first();
            }
        }
        let ask = match (m, to, c.kind) {
            (Motive::Shortage(k), SpeechTarget::Person(o), CandKind::ExpressNeed) => Some((k, o)),
            (Motive::Hunger, SpeechTarget::Person(o), CandKind::ExpressNeed) => Some((Stuff::Loaf, o)),
            _ => None,
        };
        if let Some((k, o)) = ask {
            let e = self.asked.entry((who.0, o.0, k as u16)).or_insert(Asked { kind: k, at: now, lacking, tries: 0, answer: None });
            if e.at.day() != now.day() || e.lacking != lacking {
                *e = Asked { kind: k, at: now, lacking, tries: 0, answer: None };
            }
            e.at = now;
            e.tries = e.tries.saturating_add(1);
            while self.asked.len() > KEEP {
                self.asked.pop_first();
            }
        }
        self.small.note(who, c, now);
        self.last_said.insert(who.0, now);
        self.by_motive.insert((who.0, tag(c)), now);
        if let (CandKind::Greet, SpeechTarget::Person(o)) = (c.kind, to) {
            let half = now.day() as u32 + 1;
            self.greeted.insert((who.0, o.0), half);
            self.greeted.insert((o.0, who.0), half);
            if self.greeted.len() > KEEP {
                self.greeted.retain(|_, &mut h| h + 2 >= half);
            }
            while self.greeted.len() > KEEP {
                self.greeted.pop_first();
            }
        }
    }
}
