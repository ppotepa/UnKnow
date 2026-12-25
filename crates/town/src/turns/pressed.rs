//! A talk held open by one who has said it must go (the switch `turns`): the leave is said once, a visitor still gets a
//! few short answers, and then comes the farewell and the walk. A visitor who says nothing more gets the farewell after
//! the quiet that ends a run of replies.

use super::*;

/// How many replies one who said it must go still gives before its farewell.
pub const PRESSED_LINES: u8 = 4;
/// The quiet after which the farewell is said though lines are left.
const PRESSED_WAIT: u64 = RUN_GAP;

#[derive(Clone, Copy, Debug)]
pub(super) struct Pressed {
    pub(super) me: PersonId,
    pub(super) to: PersonId,
    pub(super) why: Leaving,
    /// The replies still to be given.
    pub(super) left: u8,
}

impl Turns {
    /// `me` has told `to` that it must go for `why`, and stays for `PRESSED_LINES` replies.
    pub fn press(&mut self, me: PersonId, to: PersonId, why: Leaving, now: GameTime, because: u64) {
        self.pressed.retain(|p| (p.me, p.to) != (me, to));
        self.pressed.push(Pressed { me, to, why, left: PRESSED_LINES });
        self.push(Item { me, to, kind: Kind::Farewell(why), due: now.plus(PRESSED_WAIT), because, text: String::new(), topic: None, qty: None, expectation: None, open: Vec::new() });
    }

    /// Whether `me` has told `to` that it must go and still answers a few lines, shortly.
    pub fn pressed(&self, me: PersonId, to: PersonId) -> bool {
        self.pressed.iter().any(|p| (p.me, p.to) == (me, to))
    }

    /// Why `me`, pressed, is going from `to`.
    pub fn pressed_why(&self, me: PersonId, to: PersonId) -> Option<Leaving> {
        self.pressed.iter().find(|p| (p.me, p.to) == (me, to)).map(|p| p.why)
    }

    /// A reply of `me` to `to` was said: one line fewer is left, and after the last the farewell follows at once.
    pub fn pressed_reply(&mut self, me: PersonId, to: PersonId, now: GameTime, because: u64) {
        let Some(p) = self.pressed.iter_mut().find(|p| (p.me, p.to) == (me, to)) else { return };
        p.left = p.left.saturating_sub(1);
        let due = now.plus(if p.left == 0 { WOKEN_AFTER } else { PRESSED_WAIT });
        for i in self.items.iter_mut().filter(|i| i.me == me && i.to == to && matches!(i.kind, Kind::Farewell(_))) {
            i.due = due;
            i.because = because;
        }
    }

    /// `to` has told `me` of a wrong today.
    pub fn note_wronged(&mut self, me: PersonId, to: PersonId, day: u64) {
        if !self.wronged(me, to, day) {
            self.wronged.push((me, to, day));
        }
    }

    pub fn wronged(&self, me: PersonId, to: PersonId, day: u64) -> bool {
        self.wronged.contains(&(me, to, day))
    }

    /// Whether a question of `me` to `to` still waits for its answer.
    pub fn waits_answer(&self, me: PersonId, to: PersonId) -> bool {
        self.items.iter().any(|i| i.me == me && i.to == to && !i.open.is_empty())
    }
}
