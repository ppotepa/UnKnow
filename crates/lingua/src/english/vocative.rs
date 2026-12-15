//! Vocatives: who a line is addressed to, as the words say it. A name or a description at the
//! start of a sentence (after "Hey", "Excuse me", or before a comma) or at its end (after the
//! last comma) is a candidate address. The text alone cannot say whether the phrase is a
//! person ("Hello, how are you?"), so this only lists candidates; the game decides which one
//! names somebody within reach. Pure: no state, no draws.

/// Words that call someone's attention, said before the address.
const CALLS: [&str; 16] = [
    "excuse me", "pardon me", "good morning", "good afternoon", "good evening", "good day", "greetings", "hello", "hey", "hi", "oi",
    "psst", "ho", "sorry", "ah", "oh",
];

/// Most words of an address.
const MAX_WORDS: usize = 5;

/// One candidate address found in a line.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Vocative {
    /// The name or description as written, without the call or the punctuation.
    pub phrase: String,
    /// At the start of its sentence (else at the end).
    pub at_start: bool,
}

fn words_of(s: &str) -> Vec<&str> {
    s.split_whitespace().map(|w| w.trim_matches(|c: char| !(c.is_alphanumeric() || c == '-' || c == '\''))).filter(|w| !w.is_empty()).collect()
}

fn phrase(seg: &str) -> Option<String> {
    let w = words_of(seg);
    (!w.is_empty() && w.len() <= MAX_WORDS).then(|| w.join(" "))
}

/// Strips the calls at the start of a sentence; says whether there were any.
fn strip_calls(mut s: &str) -> (&str, bool) {
    let mut any = false;
    'again: loop {
        let t = s.trim_start_matches(|c: char| c.is_whitespace() || c == ',');
        let low = t.to_lowercase();
        for call in CALLS {
            if let Some(rest) = low.strip_prefix(call) {
                if rest.is_empty() || !rest.starts_with(|c: char| c.is_alphanumeric()) {
                    s = &t[call.len()..];
                    any = true;
                    continue 'again;
                }
            }
        }
        return (t, any);
    }
}

/// The candidate addresses of a line, in order of appearance.
pub fn vocatives(text: &str) -> Vec<Vocative> {
    let mut out: Vec<Vocative> = Vec::new();
    let mut add = |phrase: Option<String>, at_start: bool| {
        if let Some(phrase) = phrase {
            if !out.iter().any(|v| v.phrase.eq_ignore_ascii_case(&phrase)) {
                out.push(Vocative { phrase, at_start });
            }
        }
    };
    for sentence in text.split(['.', '?', '!']).map(str::trim).filter(|s| !s.is_empty()) {
        let (rest, called) = strip_calls(sentence);
        let segs: Vec<&str> = rest.split(',').collect();
        if called {
            // "Hey, baker!", "Excuse me, man in orange", "Hello Maren, ..."
            add(phrase(segs[0]), true);
            if segs.len() > 1 {
                add(phrase(segs[segs.len() - 1]), false);
            }
        } else if segs.len() > 1 {
            // "Maren, do you have flour?" and "Do you have flour, Maren?"
            if segs[0].split_whitespace().count() <= 3 {
                add(phrase(segs[0]), true);
            }
            add(phrase(segs[segs.len() - 1]).filter(|_| segs[segs.len() - 1].split_whitespace().count() <= 3), false);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ph(text: &str) -> Vec<String> {
        vocatives(text).into_iter().map(|v| v.phrase).collect()
    }

    #[test]
    fn a_name_or_description_at_either_end_is_a_candidate() {
        assert_eq!(ph("Maren, do you have flour?"), ["Maren"]);
        assert_eq!(ph("Do you have flour, Maren?"), ["Maren"]);
        assert_eq!(ph("Hey, baker!"), ["baker"]);
        assert_eq!(ph("Hey baker!"), ["baker"]);
        assert_eq!(ph("Excuse me, man in orange"), ["man in orange"]);
        assert_eq!(ph("Hello Maren, a loaf please")[0], "Maren");
    }

    #[test]
    fn a_plain_line_has_no_address() {
        assert!(ph("Hello").is_empty());
        assert!(ph("Good day").is_empty());
        assert!(ph("Do you have flour?").is_empty());
    }

    #[test]
    fn the_start_is_marked() {
        let v = vocatives("Maren, bread, Tam");
        assert_eq!((v[0].at_start, v[1].at_start), (true, false));
    }
}
