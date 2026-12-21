//! The pause before a resident's reply to the player shows. The town answers within a few game
//! seconds, and the world runs a game second a frame while the player types, so an answer would
//! come in about a tenth of a second and the dots would never be seen. The view keeps the reply
//! back 60 to 120 frames, longer for longer words, and shows the dots over the speaker meanwhile.
//! The engine is not touched; the frame counter is the only clock and the hold is a pure
//! function of the speaker and the words.

use super::*;

/// The fewest frames a reply is held.
pub(crate) const HOLD_MIN: u64 = 60;
/// The most frames a reply is held.
pub(crate) const HOLD_MAX: u64 = 120;

/// How long a reply of these words from `who` is held: two frames a letter on top of the least,
/// a little apart for each speaker, never more than the most.
pub(crate) fn hold_for(who: PersonId, text: &str) -> u64 {
    let len = text.chars().count() as u64;
    HOLD_MIN + (len * 2 + u64::from(who.0) % 8).min(HOLD_MAX - HOLD_MIN)
}

/// The frame a reply is due when the same speaker has another held that falls due at `before`: at
/// least `HOLD_MIN` frames later, so that the first bubble is read before the second replaces it
/// ("one head, one bubble"). Other speakers are not coupled.
pub(crate) fn spaced(due: u64, before: Option<u64>) -> u64 {
    before.map_or(due, |b| due.max(b + HOLD_MIN))
}

impl SpeechView {
    /// The frame from which the reply `id` of `who` may show, fixed when it is first met. One
    /// speaker's replies keep their order and are spaced (`spaced`); another's are not delayed by
    /// them.
    pub(crate) fn due_of(&mut self, id: SpeechId, who: PersonId, text: &str, age: u64) -> u64 {
        if let Some(h) = self.held.iter().find(|h| h.0 == id) {
            return h.2;
        }
        let last = self.held.iter().filter(|h| h.1 == who).map(|h| h.2).max();
        let due = spaced(age + hold_for(who, text), last);
        self.held.push((id, who, due));
        due
    }

    /// The reply `id` has shown.
    pub(crate) fn release(&mut self, id: SpeechId) {
        self.held.retain(|h| h.0 != id);
    }

    /// Who a reply is held for now: their dots show.
    pub(crate) fn holding(&self) -> Vec<PersonId> {
        self.held.iter().map(|h| h.1).collect()
    }

    /// Drops the holds of emissions the town no longer keeps.
    pub(crate) fn keep_held(&mut self, live: &[SpeechId]) {
        self.held.retain(|h| live.contains(&h.0));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hold_is_sixty_to_one_twenty_frames_and_grows_with_the_words() {
        let who = PersonId(3);
        let short = hold_for(who, "Hi.");
        let long = hold_for(who, "Good day to you, and what brings you to the inn this morning?");
        assert!((HOLD_MIN..=HOLD_MAX).contains(&short) && (HOLD_MIN..=HOLD_MAX).contains(&long));
        assert!(short < long);
        assert_eq!(long, HOLD_MAX);
        assert_eq!(hold_for(who, "Hi."), short, "the same words are held the same");
    }

    #[test]
    fn one_speakers_replies_keep_order_and_are_spaced_and_another_is_not_delayed() {
        let mut v = SpeechView::default();
        let (a, b, c) = (SpeechId(1), SpeechId(2), SpeechId(3));
        let first = v.due_of(a, PersonId(1), "A rather long answer indeed, as it goes.", 100);
        let second = v.due_of(b, PersonId(1), "Hm.", 101);
        assert!(second >= first + HOLD_MIN, "the second bubble would replace the first at once");
        let other = v.due_of(c, PersonId(2), "Hm.", 101);
        assert!(other < first, "a long reply of one speaker delayed another's short one");
        assert_eq!(v.due_of(a, PersonId(1), "ignored now", 500), first);
        assert_eq!(v.holding().len(), 3);
        v.release(a);
        v.keep_held(&[]);
        assert!(v.holding().is_empty());
    }
}
