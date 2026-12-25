//! `lingua-bench --read-lines FILE`: the whole analysis of every line of a file, as text, under three listeners.
//!
//! It is the yardstick of a change to the reader that must change no reading (decision 486): two builds read the
//! same file and their outputs are compared byte for byte, and the run is timed from outside, in processor seconds.
//! One listener knows every word, one knows every second word and has two names in reach, one knows none.

use lingua::english::{Concept as English, Engine, LanguageContext, LanguageEngine, Referent};

/// The listeners a line is read under, each with its label.
fn listeners() -> Vec<(&'static str, LanguageContext)> {
    let all = LanguageContext::everything();
    let mut half = LanguageContext::everything();
    half.knows = all.knows.iter().copied().step_by(2).collect();
    half.says = half.knows.clone();
    half.referents = vec![
        Referent { id: 1, concept: English::Axe, person: false, name: None },
        Referent { id: 2, concept: English::Man, person: true, name: None },
    ];
    half.speaker_name = Some("Yodre Quill".into());
    half.addressee_name = Some("Yora Harlley".into());
    half.here = Some(3);
    let mut none = LanguageContext::everything();
    none.knows = Vec::new();
    none.says = Vec::new();
    vec![("all", all), ("half", half), ("none", none)]
}

/// Every line of `text` that is not empty, read under each listener: the label, the line and the analysis, with tabs
/// between them.
pub fn read_lines(text: &str) -> String {
    let listeners = listeners();
    let mut out = String::new();
    for line in text.lines().map(str::trim_end).filter(|l| !l.is_empty()) {
        for (label, cx) in &listeners {
            out.push_str(&format!("{label}\t{line}\t{:?}\n", Engine.analyze(line, cx)));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_line_has_a_row_for_each_listener_and_a_second_reading_is_the_same() {
        let text = "Do you have bread?\n\nI need an axe.\n";
        let first = read_lines(text);
        assert_eq!(first.lines().count(), 6);
        assert!(first.starts_with("all\tDo you have bread?\t"), "{first}");
        assert_eq!(first, read_lines(text));
    }
}
