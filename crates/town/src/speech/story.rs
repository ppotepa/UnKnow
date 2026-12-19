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
    /// The day told of.
    pub day: u64,
    /// The fingerprints of the memories told, in the order the visitor heard them.
    pub told: Vec<u64>,
    pub at: GameTime,
}

impl Story {
    /// What was told once a reply with these parts was heard. `fresh`: the visitor asked for the day anew.
    pub(super) fn after(last: Option<Self>, day: u64, parts: impl Iterator<Item = u64>, fresh: bool, now: GameTime) -> Option<Self> {
        let mut story = last.filter(|s| !fresh && s.day == day).unwrap_or(Self { day, told: Vec::new(), at: now });
        for source in parts {
            if !story.told.contains(&source) {
                story.told.push(source);
            }
        }
        story.at = now;
        (!story.told.is_empty()).then_some(story)
    }

    pub(super) fn alive(&self, now: GameTime) -> bool {
        now.since(self.at) <= WAITS
    }
}
