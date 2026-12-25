//! What a line leaves behind in a talk: who and what it named, whether or not it was read as a whole.

use super::*;
use lingua::mentions::{Kind, Mention};

impl Chat {
    /// Records what a heard line mentions: every sentence read in it, and every person of the town it names.
    pub(super) fn keep_heard(&mut self, at: usize, me: PersonId, speaker: PersonId, line: &str, analysis: &Analysis, reading: Option<&Utterance>, g: &Ground) {
        let said: Vec<&Utterance> = if analysis.sentences.len() > 1 {
            analysis.sentences.iter().map(|r| &r.utt).collect()
        } else {
            reading.into_iter().collect()
        };
        // a line with nothing read still makes every older record one line older
        let empty = Utterance { act: Act::Clarify, content: None, cue: None };
        let records = &mut self.convs[at].mentions;
        if said.is_empty() {
            self.language.note_mentions(records, &empty);
        }
        for u in &said {
            self.language.note_mentions(records, u);
        }
        // the sentences of one line are equally near
        let more = said.len().saturating_sub(1).min(usize::from(u8::MAX)) as u8;
        for m in records.iter_mut() {
            m.ago = m.ago.saturating_sub(more);
        }
        let people: Vec<(u32, &str)> = g.sim.world().people.iter().enumerate().map(|(i, p)| (i as u32, p.name.as_str()))
            .filter(|&(i, _)| i != me.0 && i != speaker.0).collect();
        self.language.note_people(records, line, &people);
    }
}

/// Keeps the speaker's last question through `note`, which records a resident's own line: a question of theirs is not the
/// one the speaker goes on from.
pub(super) fn keeping_asked(records: &mut Vec<Mention>, note: impl FnOnce(&mut Vec<Mention>)) {
    let kept = records.iter().find(|m| m.kind == Kind::Asked).cloned();
    note(records);
    records.retain(|m| m.kind != Kind::Asked);
    records.extend(kept);
}
