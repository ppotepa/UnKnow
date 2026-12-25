//! `Town::fork`: the copy of a town, for the prepared town of a scenario (decision 497).

use crate::journal::Journal;
use crate::Town;

/// Why a town is not copied.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Refused {
    /// It writes a file: a journal, choices, events or training rows.
    WritesFile,
    /// Something of the run watches it (timing, metrics, the state watch, the person reward), which is not copied.
    Watched,
    /// Its leader has a council.
    Council,
}

impl Town {
    /// A copy of the town as it stands; refused for a town that writes a file (journal, choices, events, ...), and for
    /// one with a watcher or a council this copy does not carry.
    pub fn fork(&self) -> Result<Town, Refused> {
        let writes = self.journal.on || self.file.is_some() || self.choices.is_some() || self.run_choices.is_some() || self.events.is_some() || self.train.is_some();
        if writes {
            return Err(Refused::WritesFile);
        }
        if self.timing.is_some() || self.metrics.is_some() || self.state.is_some() || self.person.is_some() {
            return Err(Refused::Watched);
        }
        let leader = match &self.leader {
            None => None,
            Some(run) => Some(run.fork().ok_or(Refused::Council)?),
        };
        // A journal that keeps nothing still knows the names of the people.
        let mut journal = Journal::off();
        journal.begin(self.sim.world(), self.sim.now());
        journal.at = self.journal.at;
        Ok(Town { sim: self.sim.clone(), soc: self.soc.clone(), board: self.board.clone(), life: self.life.clone(), journal, file: None, choices: None, run_choices: None, capture_choices: self.capture_choices, captured_choices: self.captured_choices.clone(), timing: None, metrics: None, ledger_seen: self.ledger_seen, events: None, state: None, person: None, leader, train: None })
    }
}
