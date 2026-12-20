//! Lines about oneself that the other readers do not take (lingua.md 22.20, decision 307): work, birth and
//! upbringing, arrival, age, skill, family and state. Filled by card H8; the caller is wired by the coordinator.

use super::Reading;

/// The readings of `words` (the line's words, as typed, without the final mark), one per fact, in order;
/// `None` when the line is not one of these.
pub fn read(words: &[&str]) -> Option<Vec<Reading>> {
    let _ = words;
    None
}

#[cfg(test)]
mod tests {
    use super::*;
}
