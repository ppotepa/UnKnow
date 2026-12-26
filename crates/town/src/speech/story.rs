//! The account of a day in the telling (packets P23 and P26, docs/lingua.md section 22).
//!
//! An account says a few things at a time. The talk keeps which memories were told, in the order they were
//! said, so that "Go on." takes up the next ones and a question about one of them finds its record. What is
//! left is never kept: it is chosen again from the memory, and may have changed or been forgotten since.

use kernel::GameTime;

/// How long after the last telling the visitor can still ask to go on (seconds).
const WAITS: u64 = 5 * GameTime::MINUTE;

#[derive(Clone, PartialEq, Eq, Debug)]
pub(super) struct Story {
    pub tale: Option<crate::reply::TaleCursor>,
    /// The day told of; 0 for a tale.
    pub day: u64,
    /// The line that asked for what is being told, when it is no account of a day.
    pub topic: Option<lingua::mcl::Message>,
    /// The fingerprints of the memories told, in the order the visitor heard them.
    pub told: Vec<u64>,
    /// Those of the last reply about the story: what "that" can mean.
    pub recent: Vec<u64>,
    pub at: GameTime,
    /// The resident has said something else since.
    pub aside: bool,
}

impl Story {
    /// What was told once a reply with these parts was heard. `fresh`: the visitor asked for the day anew.
    pub(super) fn after(last: Option<Self>, day: u64, parts: impl Iterator<Item = u64>, fresh: bool,
        topic: Option<lingua::mcl::Message>, now: GameTime) -> Option<Self> {
        let mut story = last.filter(|s| !fresh && s.tale.is_none() && s.day == day && s.topic == topic)
            .unwrap_or(Self { tale: None, day, topic, told: Vec::new(), recent: Vec::new(), at: now, aside: false });
        let recent: Vec<u64> = parts.collect();
        for source in &recent {
            if !story.told.contains(source) {
                story.told.push(*source);
            }
        }
        // "That's all I remember." leaves the last things told to ask about.
        if !recent.is_empty() {
            story.recent = recent;
        }
        story.at = now;
        story.aside = false;
        (!story.told.is_empty()).then_some(story)
    }

    /// A proposal alone changes nothing. A listener can miss a part in the middle.
    pub(super) fn hear_tale(last: &mut Option<Self>, narrator: kernel::PersonId, audience: kernel::PersonId,
        resume: Option<crate::reply::TaleCursor>, delivered: impl Iterator<Item = crate::basis::Basis>, now: GameTime) {
        use crate::basis::Basis;
        if let Some(previous) = resume {
            if !previous.shared(narrator, audience) || last.as_ref().and_then(|story| story.tale) != resume {
                return;
            }
        }
        let mut next = resume;
        let mut received = false;
        for basis in delivered {
            let Basis::Tale { legend, episode } = basis else { continue };
            let cursor = next.get_or_insert(crate::reply::TaleCursor {
                narrator, audience, legend, heard: 0, unknown_end: false,
            });
            if legend != cursor.legend { continue; }
            match episode {
                Some(at) if at < 64 => cursor.heard |= 1_u64 << at,
                Some(_) => continue,
                None => cursor.unknown_end = true,
            }
            received = true;
        }
        if let Some(tale) = next.filter(|s| received && s.heard != 0) {
            *last = Some(Self { tale: Some(tale), day: 0, topic: None, told: Vec::new(), recent: Vec::new(), at: now, aside: false });
        }
    }

    /// A question about the story was answered from one of its memories, which "that" then means.
    pub(super) fn asked(&mut self, about: Option<u64>, now: GameTime) {
        if let Some(source) = about {
            self.recent = vec![source];
        }
        self.at = now;
        self.aside = false;
    }

    pub(super) fn alive(&self, now: GameTime) -> bool {
        now.since(self.at) <= WAITS
    }

    /// Whether the last reply was of the story, so that a bare "Why?" or "Who was that?" can mean it.
    pub(super) fn nearest(&self, now: GameTime) -> bool {
        self.alive(now) && !self.aside
    }
}
