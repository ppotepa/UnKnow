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

impl SpeechView {
    /// The frame from which the reply `id` of `who` may show, fixed when it is first met. Replies
    /// keep their order: one is never due before an earlier one.
    pub(crate) fn due_of(&mut self, id: SpeechId, who: PersonId, text: &str, age: u64) -> u64 {
        if let Some(h) = self.held.iter().find(|h| h.0 == id) {
            return h.2;
        }
        let last = self.held.iter().map(|h| h.2).max().unwrap_or(0);
        let due = (age + hold_for(who, text)).max(last);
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
    fn replies_keep_their_order_and_a_hold_is_fixed_once_met() {
        let mut v = SpeechView::default();
        let (a, b) = (SpeechId(1), SpeechId(2));
        let first = v.due_of(a, PersonId(1), "A rather long answer indeed, as it goes.", 100);
        let second = v.due_of(b, PersonId(1), "Hm.", 101);
        assert!(second >= first, "a short reply came before a long one");
        assert_eq!(v.due_of(a, PersonId(1), "ignored now", 500), first);
        assert_eq!(v.holding(), vec![PersonId(1), PersonId(1)]);
        v.release(a);
        v.keep_held(&[]);
        assert!(v.holding().is_empty());
    }
}
