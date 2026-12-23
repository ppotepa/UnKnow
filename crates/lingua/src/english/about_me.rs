//! The name a person gives of themselves, typed in lower case ("my name is anna"): the line is read again with its capital
//! (docs/lingua.md 22.20, decision 307). What else a person says of themselves is read by the constructions.

use super::lexicon;
use super::token::{self, Tok, TK};

/// The name a line gives after an introduction ("my name is anna", "i am anna", "im mira", "call me anna"): the
/// first word after the phrase, when the lexicon does not know it, capitalised ("Anna"). None when the line has no
/// such phrase, or the word after it is one the lexicon knows ("I am tired", "im from varn").
pub fn name_after_intro(words: &[&str]) -> Option<String> {
    let toks = tokens(words);
    let w: Vec<&str> = toks.iter().map(|t| t.t.as_str()).collect();
    // every introduction of the line is tried in order: "I am a baker and I am Anna" gives the name of the second
    (0..w.len()).filter_map(|i| intro_len(&w[i..]).map(|n| i + n)).find_map(|at| {
        let tok = toks.get(at)?;
        (tok.k == TK::Word && !known(&tok.t) && tok.orig.chars().all(char::is_alphabetic)).then(|| capital(&tok.orig))
    })
}

/// The words of the line as tokens: the words and the numbers, contractions expanded.
fn tokens(words: &[&str]) -> Vec<Tok> {
    word_tokens(&words.join(" "))
}

/// The words and the numbers of a text with their byte spans in it (a contraction's words share the span).
fn word_tokens(text: &str) -> Vec<Tok> {
    token::tokenize(text).into_iter().filter(|t| matches!(t.k, TK::Word | TK::Num(_))).collect()
}

/// How many words an introduction phrase takes at the start of `w`.
fn intro_len(w: &[&str]) -> Option<usize> {
    match w {
        ["my", "name", "is" | "'s", ..] => Some(3),
        ["i", "am", ..] | ["call", "me", ..] | ["name", "'s", ..] => Some(2),
        _ => None,
    }
}

/// Whether the lexicon knows a word: a function word, a number, a quality, or a noun or verb of the table.
fn known(w: &str) -> bool {
    if lexicon::is_function(w) || lexicon::quality_word(w).is_some() {
        return true;
    }
    let hit = lexicon::lookup(w);
    hit.noun.is_some() || hit.verb.is_some()
}

fn capital(s: &str) -> String {
    let mut cs = s.chars();
    cs.next().map_or(String::new(), |f| f.to_uppercase().chain(cs).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_after_an_introduction_is_capitalised() {
        assert_eq!(name_after_intro(&["i", "am", "anna"]), Some("Anna".to_string()));
        assert_eq!(name_after_intro(&["my", "name", "is", "anna"]), Some("Anna".to_string()));
        assert_eq!(name_after_intro(&["hello", "im", "mira"]), Some("Mira".to_string()));
        assert_eq!(name_after_intro(&["call", "me", "anna"]), Some("Anna".to_string()));
        assert_eq!(name_after_intro(&["my", "names", "anna"]), Some("Anna".to_string()));
    }

    #[test]
    fn a_name_is_found_in_a_later_introduction_and_in_a_joined_line() {
        assert_eq!(name_after_intro(&["i", "am", "anna", "and", "i", "work", "as", "a", "baker"]), Some("Anna".to_string()));
        assert_eq!(name_after_intro(&["i", "am", "a", "baker", "and", "i", "am", "anna"]), Some("Anna".to_string()));
        assert_eq!(name_after_intro(&["i", "am", "tired", "and", "i", "am", "from", "varn"]), None);
    }

    #[test]
    fn a_known_word_after_an_introduction_is_no_name() {
        assert_eq!(name_after_intro(&["i", "am", "tired"]), None);
        assert_eq!(name_after_intro(&["im", "from", "varn"]), None);
        assert_eq!(name_after_intro(&["i", "am", "a", "trader"]), None);
        assert_eq!(name_after_intro(&["varn", "is", "nice"]), None);
    }
}
