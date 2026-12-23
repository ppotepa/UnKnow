//! A name overheard, the name held of someone, and the clause told of the speaker's own.
use kernel::{GameTime, PersonId};
use world::Evidence;

use super::{plain, Kind, PlayerFacts, Said};

impl PlayerFacts {
    /// A name `listener` heard `subject` give to another: held as witnessed, at the strength of a telling.
    pub fn overhear_name(&mut self, listener: PersonId, subject: PersonId, name: &str, now: GameTime) {
        if self.of(listener, subject).iter().any(|f| f.said.kind == Kind::Name && f.said.text == name) {
            return;
        }
        self.keep(listener, subject, plain(Kind::Name, name.to_string()), 0, now);
        if let Some(f) = self.held.entry((listener.0, subject.0)).or_default().iter_mut().find(|f| f.said.kind == Kind::Name) {
            f.evidence = Evidence::Witnessed;
        }
    }

    /// The name `listener` holds of `subject` at `bar` per cent or more, the newest.
    pub fn name_of(&self, listener: PersonId, subject: PersonId, bar: u8) -> Option<&str> {
        self.of(listener, subject).iter().filter(|f| f.said.kind == Kind::Name && f.percent >= bar)
            .max_by_key(|f| f.acquired).map(|f| f.said.text.as_str())
    }
}

/// The clause of the line that was kept about someone or something of the speaker's ("My brother lives in the capital.").
pub fn about_told(said: &[Said]) -> Option<&Said> {
    said.iter().find(|s| s.kind == Kind::About)
}
