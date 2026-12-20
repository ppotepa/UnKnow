//! Stub of the chart reader for the fixture: the include line is the one the tool reads.
const GRAMMAR: &str = include_str!("../../../../../languages/en/grammar.txt");

/// Stub of the lab override.
pub fn load(src: &str) -> usize {
    src.len()
}
