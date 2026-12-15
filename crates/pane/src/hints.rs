//! Hints of the teaching mode: prompt, key strip, cards shown once. Counted in frames.

use std::collections::VecDeque;

/// Frames a card stays up (five seconds at 60 frames a second).
pub const CARD_FRAMES: u32 = 300;
/// Frames in half a second; a pulse switches this often.
const HALF_SECOND: u64 = 30;

/// A first, which brings a hint.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Trigger {
    GreyBubble,
    Stranger,
    Board,
    Request,
    Night,
    Target,
    JournalEntry,
}

/// A hint card.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Hint {
    pub id: &'static str,
    pub trigger: Trigger,
    pub text: &'static str,
    /// The widget that pulses while the card is up.
    pub about: Option<&'static str>,
}

/// One hint per trigger.
pub const HINTS: &[Hint] = &[
    Hint { id: "grey-bubble", trigger: Trigger::GreyBubble, text: "A grey bubble means someone is saying something you cannot make out yet. Stand closer.", about: None },
    Hint { id: "stranger", trigger: Trigger::Stranger, text: "You have not met this person. Press T to chat.", about: Some("people") },
    Hint { id: "board", trigger: Trigger::Board, text: "This is the town board. Press E to read what is posted.", about: Some("chat") },
    Hint { id: "request", trigger: Trigger::Request, text: "Someone asked you for something. It is kept under Requests (R).", about: Some("requests") },
    Hint { id: "night", trigger: Trigger::Night, text: "It is night. People keep their own hours, and not everyone is about.", about: None },
    Hint { id: "target", trigger: Trigger::Target, text: "The ring shows what you can act on. Press E to act.", about: None },
    Hint { id: "journal-entry", trigger: Trigger::JournalEntry, text: "A new entry was written. Press J to read your journal.", about: Some("journal") },
];

/// The state of the hints: on or off, which were shown, the card now up.
#[derive(Clone, Debug)]
pub struct Hints {
    on: bool,
    shown: Vec<Trigger>,
    queue: VecDeque<&'static Hint>,
    card: Option<(&'static Hint, u32)>,
}

impl Default for Hints {
    fn default() -> Self {
        Hints::new()
    }
}

impl Hints {
    /// Hints are on.
    pub fn new() -> Hints {
        Hints { on: true, shown: Vec::new(), queue: VecDeque::new(), card: None }
    }

    /// Whether hints are on.
    pub fn is_on(&self) -> bool {
        self.on
    }

    /// Turns hints on or off. The caller decides, in one place, whether the
    /// player asked for hints; this only keeps the state.
    /// Off drops the card now up (it was shown and stays shown); a hint still waiting in the
    /// queue is kept and comes up when hints are turned on again.
    pub fn set_on(&mut self, on: bool) {
        self.on = on;
        if !on {
            self.card = None;
        } else if self.card.is_none() {
            self.next();
        }
    }

    /// The hint, when its trigger fires for the first time while hints are on: it is
    /// returned whether it comes up now or waits in the queue behind a card, so the caller
    /// can write it to the Hints thread. A hint enters `shown` only when its card comes up.
    /// A hint already shown or already waiting gives none.
    pub fn fire(&mut self, t: Trigger) -> Option<&'static Hint> {
        if !self.on || self.shown.contains(&t) || self.queue.iter().any(|h| h.trigger == t) {
            return None;
        }
        if self.card.is_some_and(|(h, _)| h.trigger == t) {
            return None;
        }
        let h = HINTS.iter().find(|h| h.trigger == t)?;
        if self.card.is_none() {
            self.show(h);
        } else {
            self.queue.push_back(h);
        }
        Some(h)
    }

    fn show(&mut self, h: &'static Hint) {
        self.shown.push(h.trigger);
        self.card = Some((h, CARD_FRAMES));
    }

    fn next(&mut self) {
        self.card = None;
        if self.on {
            if let Some(h) = self.queue.pop_front() {
                self.show(h);
            }
        }
    }

    /// One frame passes. A card stays CARD_FRAMES frames.
    pub fn tick(&mut self) {
        if let Some((_, left)) = &mut self.card {
            *left = left.saturating_sub(1);
            if *left == 0 {
                self.next();
            }
        }
    }

    /// Closes the card now; the next one in the queue comes up.
    pub fn dismiss(&mut self) {
        if self.card.is_some() {
            self.next();
        }
    }

    /// The card now up.
    pub fn card(&self) -> Option<&'static Hint> {
        self.card.map(|(h, _)| h)
    }

    /// True on alternate half-seconds while the card about `widget` is up.
    pub fn pulses(&self, widget: &str, frame: u64) -> bool {
        match self.card {
            Some((h, _)) => h.about == Some(widget) && (frame / HALF_SECOND).is_multiple_of(2),
            None => false,
        }
    }
}

/// The prompt by the ring: each offered action with its key. "Talk" or "Chat" gets T;
/// the first other offer gets E, labelled "+n" when n more remain, for E opens a list.
pub fn prompt(offers: &[&str]) -> Vec<(char, String)> {
    let mut out = Vec::new();
    let talk = offers.iter().position(|o| o.eq_ignore_ascii_case("talk") || o.eq_ignore_ascii_case("chat"));
    if let Some(i) = talk {
        out.push(('T', offers[i].to_string()));
    }
    let rest: Vec<&&str> = offers.iter().enumerate().filter(|(i, _)| Some(*i) != talk).map(|(_, o)| o).collect();
    if let Some(first) = rest.first() {
        let label = if rest.len() > 1 { format!("{} +{}", first, rest.len() - 1) } else { first.to_string() };
        out.push(('E', label));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_fires_once() {
        let mut h = Hints::new();
        let all = [Trigger::GreyBubble, Trigger::Stranger, Trigger::Board, Trigger::Request, Trigger::Night, Trigger::Target, Trigger::JournalEntry];
        for t in all {
            assert!(HINTS.iter().any(|x| x.trigger == t));
            let mut h = Hints::new();
            assert_eq!(h.fire(t).map(|x| x.trigger), Some(t));
            assert!(h.fire(t).is_none());
        }
        assert_eq!(HINTS.len(), all.len());
        assert!(h.fire(Trigger::Night).is_some());
        assert!(h.fire(Trigger::Night).is_none());
    }

    #[test]
    fn nothing_when_off() {
        let mut h = Hints::new();
        h.set_on(false);
        assert!(h.fire(Trigger::Board).is_none());
        assert!(h.card().is_none());
        h.set_on(true);
        assert!(h.fire(Trigger::Board).is_some());
    }

    #[test]
    fn queue_shows_cards_in_turn() {
        let mut h = Hints::new();
        assert!(h.fire(Trigger::Board).is_some());
        assert!(h.fire(Trigger::Night).is_some(), "accepted, queued");
        assert_eq!(h.card().unwrap().trigger, Trigger::Board);
        for _ in 0..CARD_FRAMES - 1 {
            h.tick();
        }
        assert_eq!(h.card().unwrap().trigger, Trigger::Board);
        h.tick();
        assert_eq!(h.card().unwrap().trigger, Trigger::Night);
        h.dismiss();
        assert!(h.card().is_none());
        assert!(h.fire(Trigger::Night).is_none());
    }

    #[test]
    fn a_queued_hint_is_returned_and_survives_off_and_on() {
        let mut h = Hints::new();
        assert!(h.fire(Trigger::Board).is_some());
        // Queued: returned at once, not yet shown.
        assert_eq!(h.fire(Trigger::Night).map(|x| x.trigger), Some(Trigger::Night));
        assert!(!h.shown.contains(&Trigger::Night));
        assert!(h.fire(Trigger::Night).is_none(), "not twice");
        h.set_on(false);
        h.set_on(true);
        assert_eq!(h.card().map(|x| x.trigger), Some(Trigger::Night));
        assert!(h.shown.contains(&Trigger::Night));
        assert!(h.fire(Trigger::Night).is_none());
    }

    #[test]
    fn pulses_alternate() {
        let mut h = Hints::new();
        assert!(!h.pulses("journal", 0));
        h.fire(Trigger::JournalEntry);
        assert!(h.pulses("journal", 0));
        assert!(h.pulses("journal", 29));
        assert!(!h.pulses("journal", 30));
        assert!(h.pulses("journal", 60));
        assert!(!h.pulses("chat", 0));
        h.dismiss();
        assert!(!h.pulses("journal", 0));
    }

    #[test]
    fn prompts() {
        assert_eq!(prompt(&["Talk", "Trade"]), vec![('T', "Talk".to_string()), ('E', "Trade".to_string())]);
        assert_eq!(prompt(&["Chat", "Trade"]), vec![('T', "Chat".to_string()), ('E', "Trade".to_string())]);
        assert_eq!(prompt(&["Read"]), vec![('E', "Read".to_string())]);
        assert_eq!(
            prompt(&["Talk", "Trade", "Give a cut of meat"]),
            vec![('T', "Talk".to_string()), ('E', "Trade +1".to_string())]
        );
        assert!(prompt(&[]).is_empty());
    }
}
