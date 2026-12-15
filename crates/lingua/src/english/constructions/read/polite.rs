//! Politeness as manner (packet 5L4): a request or question put with "could", "would", "may" or
//! "might" ("Could you tell me ...", "Would you mind ...", "May I ...") is the same act as the
//! direct one said in the polite register. The softener words ("please", "if you don't mind") are
//! peeled by [`super::hedge`]; this module reads the modal.

/// Whether a line opens with a polite modal and "you" (or "I" for "May I"): "could you", "would
/// you", "may I", "might I", "I was wondering", "I wonder".
pub fn opens_polite(words: &[String]) -> bool {
    let lc: Vec<String> = words.iter().take(3).map(|w| w.to_lowercase()).collect();
    let at = |i: usize| lc.get(i).map(String::as_str);
    matches!((at(0), at(1)), (Some("could" | "would"), Some("you")) | (Some("may" | "might"), Some("i")))
        || matches!(at(0), Some("i")) && matches!(at(1), Some("wonder" | "was" | "would" | "am"))
        || matches!((at(0), at(1)), (Some("do"), Some("you")) if at(2) == Some("mind"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn w(s: &str) -> Vec<String> {
        s.split(' ').map(String::from).collect()
    }

    #[test]
    fn polite_openings() {
        assert!(opens_polite(&w("Could you tell me")));
        assert!(opens_polite(&w("Would you mind")));
        assert!(opens_polite(&w("I was wondering if")));
        assert!(!opens_polite(&w("Do you know")));
        assert!(!opens_polite(&w("Can you help")));
    }
}
