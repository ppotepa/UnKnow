//! Which changes of what stands still are remembered: what each piece that has come may still lack.

use super::view::{meet, Id, Ids};
use super::CHANGES;
use std::collections::VecDeque;

/// The changes of what stands still.
#[derive(Default)]
pub struct Changes {
    /// Counts them.
    pub version: u64,
    /// Which pieces each of the last ones touched.
    pub log: VecDeque<(u64, Ids)>,
    /// Pieces older than this may lack a change that is forgotten.
    pub oldest: u64,
    /// The last change of what throws shadows on those who walk, or of the lamps: their light is made anew for it.
    pub shaded: u64,
}
impl Changes {
    /// Something has changed and nobody knows where: all that has come is old.
    pub fn everywhere(&mut self) {
        self.version += 1;
        (self.oldest, self.shaded) = (self.version, self.version);
    }
    /// The same, and nothing is left to remember.
    pub fn anew(&mut self) {
        self.everywhere();
        self.log.clear();
    }
    /// The street is seen from another side: the pieces have other numbers.
    pub fn turned(&mut self) {
        self.commit();
        self.oldest = self.version;
        self.log.clear();
    }
    /// A change of these pieces, part of the next version. `shades`: it changes what throws shadows on those who walk
    /// there, or a lamp.
    pub fn record(&mut self, ids: Ids, shades: bool) {
        if self.log.back().is_none_or(|c| c.0 != self.version + 1) && self.log.len() >= CHANGES {
            self.oldest = self.log.pop_front().map_or(self.oldest, |c| c.0);
        }
        self.log.push_back((self.version + 1, ids));
        if shades {
            self.shaded = self.version + 1;
        }
    }
    /// The changes said since the last time count as one.
    pub fn commit(&mut self) {
        if self.log.back().is_some_and(|c| c.0 > self.version) {
            self.version += 1;
        }
    }
    /// Whether nothing has changed in a piece since this version, but the light.
    pub fn knows(&self, id: Id, version: u64) -> bool {
        version >= self.oldest && !self.log.iter().any(|(later, ids)| *later > version && meet(ids, &[id[0], id[1], id[0], id[1]]))
    }
    /// Whether a piece has not changed between two versions, the older one first.
    pub fn same(&self, id: Id, old: u64, new: u64) -> bool {
        old == new || old >= self.oldest && !self.log.iter().any(|(at, ids)| *at > old && *at <= new && meet(ids, &[id[0], id[1], id[0], id[1]]))
    }
}
