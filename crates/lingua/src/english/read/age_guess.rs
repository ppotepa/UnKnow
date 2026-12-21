//! A number said with "years old" that no reader could place ("How old I am 42 years old"): the age it seems to give, so that the
//! listener may check it back ("You are 42 years old?") and keep it only when it is confirmed (RAPORT A4). A guess is never a fact.

/// The years a garbled first-person line seems to say: a number of 1 to 120 right before "old" or "years old", in a line that has
/// the speaker ("I", "I'm") and no other number. None for any other line.
pub fn guessed_age(text: &str) -> Option<u32> {
    let words: Vec<String> = text.split(|c: char| !c.is_alphanumeric() && c != '\'').filter(|w| !w.is_empty()).map(str::to_lowercase).collect();
    if !words.iter().any(|w| matches!(w.as_str(), "i" | "i'm" | "im")) {
        return None;
    }
    let number = |w: &str| w.parse::<u32>().ok().or_else(|| super::lex::number_word(w));
    let mut found = words.iter().enumerate().filter_map(|(i, w)| number(w).map(|n| (i, n)));
    let (at, years) = found.next()?;
    if found.next().is_some() || !(1..=120).contains(&years) {
        return None;
    }
    let after: Vec<&str> = words[at + 1..].iter().map(String::as_str).collect();
    matches!(after.as_slice(), ["old", ..] | ["years" | "year", "old", ..]).then_some(years)
}

#[cfg(test)]
mod tests {
    use super::guessed_age;

    #[test]
    fn a_garbled_age_gives_its_number() {
        assert_eq!(guessed_age("How old I am 42 years old"), Some(42));
        assert_eq!(guessed_age("I am forty two years old"), None, "two numbers are no guess");
    }

    #[test]
    fn lines_that_say_no_age_give_none() {
        assert_eq!(guessed_age("I have 42 coins"), None);
        assert_eq!(guessed_age("How old is the bread"), None);
        assert_eq!(guessed_age("42 years old"), None, "no speaker");
    }
}
