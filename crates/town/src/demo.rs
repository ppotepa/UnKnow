//! A single deadline for the rehearsal and the full week. The calendar
//! belongs to the domain. The window and the key script only present it.
use kernel::{GameTime, Hash64};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Span {
    Evening,
    Week,
}

impl Span {
    pub fn days(self) -> u64 {
        match self {
            Self::Evening => 1,
            Self::Week => 7,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    Open,
    Dinner,
    Overnight,
    Morning,
    Finished,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Clock {
    pub start: GameTime,
    pub bell: GameTime,
    pub span: Span,
    phase: Phase,
}

impl Clock {
    pub fn new(start: GameTime, span: Span) -> Self {
        let last = start.day() + span.days() - 1;
        Self { start, bell: GameTime(last * GameTime::DAY + 20 * GameTime::HOUR), span, phase: Phase::Open }
    }

    pub fn phase(self) -> Phase { self.phase }

    pub fn open(self, now: GameTime) -> bool {
        self.phase == Phase::Open && now >= self.start && now < self.bell
    }

    pub fn dawn(self) -> GameTime { self.bell.plus(11 * GameTime::HOUR) }

    pub fn day(self, now: GameTime) -> u64 {
        (1 + now.day().saturating_sub(self.start.day())).min(self.span.days())
    }

    /// Resolve at the end of the timestamp, after pending effects. The
    /// result is emitted once, even when a caller retries the same instant.
    pub fn advance(&mut self, now: GameTime) -> Option<Phase> {
        self.phase = match self.phase {
            Phase::Open if now >= self.bell => Phase::Dinner,
            Phase::Overnight if now >= self.dawn() => Phase::Morning,
            _ => return None,
        };
        Some(self.phase)
    }

    pub fn acknowledge(&mut self) {
        self.phase = match self.phase {
            Phase::Dinner => Phase::Overnight,
            Phase::Morning => Phase::Finished,
            other => other,
        };
    }

    pub fn hash_into(self, h: &mut Hash64) {
        h.u64(self.start.0).u64(self.bell.0).u64(self.span.days()).u8(self.phase as u8);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_lengths_one_bell_and_one_morning() {
        for span in [Span::Evening, Span::Week] {
            let noon = GameTime(60 * GameTime::DAY + 12 * GameTime::HOUR);
            let mut clock = Clock::new(noon, span);
            let bell = clock.bell;
            assert_eq!(bell.day(), 59 + span.days());
            assert_eq!(bell.hour(), 20);
            assert!(clock.open(GameTime(bell.0 - 1)));
            assert!(!clock.open(bell));
            assert_eq!(clock.advance(GameTime(bell.0 - 1)), None);
            assert_eq!(clock.advance(bell), Some(Phase::Dinner));
            assert_eq!(clock.advance(bell.plus(1)), None);
            assert_eq!(clock.advance(clock.dawn()), None);
            clock.acknowledge();
            assert_eq!(clock.advance(clock.dawn()), Some(Phase::Morning));
            clock.acknowledge();
            assert_eq!(clock.advance(clock.dawn().plus(GameTime::DAY)), None);
            assert_eq!(clock.phase(), Phase::Finished);
        }
    }
}
