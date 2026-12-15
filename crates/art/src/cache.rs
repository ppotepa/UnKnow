//! A cache of drawn assets: a key is drawn once, and every later ask returns the same cell.
//! The store is a `BTreeMap` keyed by `Key`, so its contents never depend on hashing.

use crate::asset::{self, Key};
use crate::Cell;
use std::collections::BTreeMap;

/// The drawn cells by key, and how many draws were made to fill them.
#[derive(Default)]
pub struct Cache {
    cells: BTreeMap<Key, Cell>,
    draws: usize,
}

impl Cache {
    /// An empty cache.
    pub fn new() -> Cache {
        Cache::default()
    }

    /// The cell of a key: drawn by `asset::draw` on the first ask, the stored cell after. An error
    /// from the draw is returned and nothing is stored.
    pub fn get(&mut self, key: &Key) -> Result<&Cell, String> {
        if !self.cells.contains_key(key) {
            let cell = asset::draw(key)?;
            self.draws += 1;
            self.cells.insert(key.clone(), cell);
        }
        Ok(&self.cells[key])
    }

    /// How many keys are stored.
    pub fn len(&self) -> usize {
        self.cells.len()
    }

    /// Whether no key is stored yet.
    pub fn is_empty(&self) -> bool {
        self.cells.is_empty()
    }

    /// How many times the cache has drawn: one for each stored key, never more.
    pub fn draws(&self) -> usize {
        self.draws
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Category;

    #[test]
    fn the_cache_draws_once() {
        let key = Key::new(Category::Items, "crate", 3, 32);
        let mut cache = Cache::new();
        assert!(cache.is_empty());
        let first = cache.get(&key).unwrap().clone();
        for _ in 0..4 {
            assert_eq!(cache.get(&key).unwrap(), &first, "the cache returned other pixels");
        }
        assert_eq!(cache.draws(), 1, "the key was drawn more than once");
        assert_eq!(cache.len(), 1);
        assert_eq!(first, asset::draw(&key).unwrap(), "the cached cell is not the drawn one");
    }

    #[test]
    fn a_failed_draw_is_not_stored() {
        let bad = Key::new(Category::Items, "no-such-thing", 1, 32);
        let mut cache = Cache::new();
        assert!(cache.get(&bad).is_err());
        assert!(cache.is_empty());
        assert_eq!(cache.draws(), 0);
    }
}
