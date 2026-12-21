//! A line of more coordinated questions than the composition holds. The grammar has a construction for one, two and
//! three questions; a fourth is not read, and it is never dropped in silence: [`overflow`] finds where it starts, so
//! that the reader of turns names it as a gap (`Gap::Unsupported`) and refuses the line instead of answering the
//! three before it as if they were all.
//!
//! Nothing is matched by words. A question starts where a head class follows a connector of the grammar (or the end of
//! a clause); the line overflows at the first such start whose text before it is, by the composition grammar itself,
//! a complete composition of three questions.

use super::*;

/// The bytes (from the start of the fourth question to the end of the line) that the composition does not hold, when the
/// line is three coordinated questions followed by more. None when the composition holds the line or the line is none of
/// this kind.
pub fn overflow(text: &str) -> Option<(usize, usize)> {
    overflow_with(grammar(), text)
}

/// The fewest words of four questions: each has a head and one more word, and three joins stand between them.
const FEWEST_WORDS: usize = 11;

fn overflow_with(composition: &Composition, text: &str) -> Option<(usize, usize)> {
    // an ordinary line cannot hold four questions: it is not classified at all (still failing closed for a line that can)
    if text.split_whitespace().count() < FEWEST_WORDS {
        return None;
    }
    let words = classify(text);
    if words.len() > graph::MAX_WORDS + 1 {
        return None;
    }
    let head = |word: &Word| ["WH", "DO", "COP", "HAVE", "MOD"].into_iter().any(|class| has(word, class));
    let end = words.iter().rev().find(|word| !has(word, "END"))?.span.1;
    let starts: Vec<usize> = (1..words.len())
        .filter(|&i| head(&words[i]) && (composition.connector(&words[i - 1].text) || has(&words[i - 1], "END")))
        .collect();
    // the fourth question starts at the third start at the earliest: two joins, then the one that opens it
    starts.iter().skip(2).find_map(|&start| {
        let join = words[start - 1].span.0;
        let before = text.get(..join)?.trim_end_matches(|c: char| c.is_whitespace() || matches!(c, ',' | ';' | '?' | '.' | '!'));
        let prefix = format!("{before}?");
        let holds = parses_with(composition, &prefix).iter().any(|turn| !turn.is_incomplete() && turn.questions.len() == 3);
        holds.then_some((words[start].span.0, end))
    })
}
