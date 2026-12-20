//! `lingua-bench --slowest N`: where the time goes. For each of three lists the N slowest items by wall
//! time (`Instant`, the tool's only use of the clock): the analysis of each line of the development corpus,
//! the composing of each message of the gate's depth-two set, and the analysis of each text so composed.
//! Not part of the reports, so they stay stable.

use super::gate::{depth_two, gate_context, said};
use super::{dev_corpus, DEV_CORPUS};
use lingua::english::{Engine, LanguageContext, LanguageEngine};
use std::fs;
use std::io;
use std::path::Path;
use std::time::Instant;

/// How many items of each list are shown when `--slowest` has no number.
pub const DEFAULT_SLOWEST: usize = 20;

/// The `n` slowest of `(micros, text)` pairs, slowest first, ties by text; one line each: the
/// microseconds right-aligned in nine columns, then the text.
pub fn top_lines(items: &[(u128, String)], n: usize) -> Vec<String> {
    let mut sorted: Vec<&(u128, String)> = items.iter().collect();
    sorted.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    sorted.into_iter().take(n).map(|(us, text)| format!("{us:>9} us  {}", text.replace('\n', " "))).collect()
}

/// A list: its title and count, then its slowest lines.
fn section(title: &str, items: &[(u128, String)], n: usize) -> String {
    let total: u128 = items.iter().map(|i| i.0).sum();
    let mut out = format!("{title}: {} items, {total} us in all\n", items.len());
    for l in top_lines(items, n) {
        out.push_str(&l);
        out.push('\n');
    }
    out
}

fn timed<T>(f: impl FnOnce() -> T) -> (u128, T) {
    let start = Instant::now();
    let out = f();
    (start.elapsed().as_micros(), out)
}

/// The three lists of the slowest items, as text for stdout. `docs` is the folder `docs/`.
pub fn slowest(docs: &Path, n: usize) -> io::Result<String> {
    let dev = dev_corpus(&fs::read_to_string(docs.join("..").join(DEV_CORPUS))?)?;
    let everything = LanguageContext::everything();
    let analysed: Vec<(u128, String)> = dev.iter().map(|(_, line)| (timed(|| Engine.analyze(line, &everything)).0, line.clone())).collect();
    let mut composed = Vec::new();
    let mut texts = Vec::new();
    for m in depth_two(1, 8) {
        let (us, text) = timed(|| said(&m));
        composed.push((us, m.spell()));
        if let Ok(t) = text {
            texts.push(t);
        }
    }
    let cx = gate_context();
    let read: Vec<(u128, String)> = texts.into_iter().map(|t| (timed(|| Engine.analyze(&t, &cx)).0, t)).collect();
    let mut out = section("analyze, development corpus", &analysed, n);
    out.push_str(&section("say, depth-two messages", &composed, n));
    out.push_str(&section("analyze, said depth-two texts", &read, n));
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_slowest_come_first_and_ties_are_by_text() {
        let items = vec![(5, "b".to_string()), (900, "slow".to_string()), (5, "a".to_string()), (12, "two\nlines".to_string())];
        let top = top_lines(&items, 3);
        assert_eq!(top, vec!["      900 us  slow".to_string(), "       12 us  two lines".to_string(), "        5 us  a".to_string()]);
        assert_eq!(top_lines(&items, 10).len(), 4);
        assert!(top_lines(&[], 5).is_empty());
    }

    #[test]
    fn a_section_names_its_count_and_total() {
        let s = section("t", &[(3, "x".to_string()), (4, "y".to_string())], 1);
        assert_eq!(s, "t: 2 items, 7 us in all\n        4 us  y\n");
    }
}
