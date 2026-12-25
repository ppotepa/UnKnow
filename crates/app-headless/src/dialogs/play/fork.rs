//! `Town::fork`: the copy of a town, for the prepared town of a scenario (decision 485).

use crate::journal::Journal;
use crate::Town;

impl Town {
    /// A copy of the town as it stands; refused for a town that writes a file (journal, choices, events, ...), and for
    /// one with a watcher or a council this copy does not carry.
    pub fn fork(&self) -> Result<Town, String> {
        let writes = self.journal.on || self.file.is_some() || self.choices.is_some() || self.run_choices.is_some() || self.events.is_some() || self.train.is_some();
        if writes {
            return Err("a town that writes a file is not copied".into());
        }
        if self.timing.is_some() || self.metrics.is_some() || self.state.is_some() || self.person.is_some() {
            return Err("a town that is watched is not copied".into());
        }
        let leader = match &self.leader {
            None => None,
            // A change of leader on a counted morning needs the count, and a council is not carried.
            Some(run) if run.change_on.is_some() || run.council.is_some() => return Err("a town with a leader change or a council is not copied".into()),
            Some(run) => {
                let mut copy = crate::leader_run::Run::new(run.chain.clone(), run.kind, None);
                copy.chain = run.chain.clone();
                copy.changed_to = run.changed_to;
                copy.last = run.last.clone();
                Some(copy)
            }
        };
        // A journal that keeps nothing still knows the names of the people.
        let mut journal = Journal::off();
        journal.begin(self.sim.world(), self.sim.now());
        journal.at = self.journal.at;
        Ok(Town { sim: self.sim.clone(), soc: self.soc.clone(), board: self.board.clone(), life: self.life.clone(), journal, file: None, choices: None, run_choices: None, capture_choices: self.capture_choices, captured_choices: self.captured_choices.clone(), timing: None, metrics: None, ledger_seen: self.ledger_seen, events: None, state: None, person: None, leader, train: None })
    }
}
