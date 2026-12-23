//! The player's typed talk in the journal: each sent line with its reading, and each reply to it.

use crate::game::Game;
use crate::journal::quoted;
use chronicle::Kind;
use kernel::{EventId, PersonId};
use town::speech::{Reach, Spoken, Volume};
use town::trace::{reply_kind, Reading};

impl Game {
    /// Writes a sent line: to whom, how loud, what the listener made of it and how far it got.
    pub(crate) fn jot_typed(&mut self, line: Option<u64>, to: Option<PersonId>, volume: Volume, words: &str, read: Option<&Reading>, reach: Option<Reach>) -> Option<EventId> {
        if !self.journal.on {
            return None;
        }
        let none = || "-".to_string();
        let whom = to.map_or_else(none, |p| self.journal.name(p));
        let volume = format!("{volume:?}").to_lowercase();
        let number = line.map_or_else(none, |l| l.to_string());
        let (reader, graph, act, root, unknown) = read.map_or(("-", "-", "-", "-", "-"), |r| (&r.reader, &r.construction, &r.act, &r.root, &r.unknown));
        let reach = reach.map_or_else(none, |r| format!("{r:?}"));
        let text = format!("you {whom} say vol:{volume} line:{number} read:{reader} graph:{graph} act:{act} root:{root} unknown:{unknown} reach:{reach}{}", quoted(words));
        // A line said after a reply of the one addressed follows from it.
        let cause = to.and_then(|p| self.journal.replied.iter().rev().find(|r| r.0 == p).map(|r| r.1));
        let id = self.jot(Kind::Move, &text, &[cause])?;
        if let Some(l) = line {
            self.journal.typed.push((l, id, read.is_some_and(|r| r.asks)));
        }
        Some(id)
    }

    /// Writes a reply the player heard, caused by the typed line it answers.
    pub(crate) fn jot_reply(&mut self, spoken: &Spoken, heard: &str) -> Option<EventId> {
        if !self.journal.on {
            return None;
        }
        let who = spoken.utter.speaker;
        let none = || "-".to_string();
        let cause = self.journal.typed.iter().rev().find(|t| t.0 == spoken.because).map(|t| t.1);
        let line = cause.map_or_else(none, |_| spoken.because.to_string());
        let attention = self.life.chat().engagement_of(who, self.player).map_or_else(none, |n| n.to_string());
        let kind = reply_kind(&spoken.plan, spoken.basis).word();
        let text = format!("{} you reply kind:{kind} line:{line} basis:{} attention:{attention}{}", self.journal.name(who), spoken.basis.name(), quoted(heard));
        let id = self.jot_at(Kind::Move, self.place_of(who), &text, &[cause])?;
        self.journal.replied.push((who, id));
        Some(id)
    }
}
