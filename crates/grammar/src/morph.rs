//! An interpreter of inflection rules: it makes a form of a word from rules given as constant tables.
//! It knows letters, vowel groups and suffixes, and no word of any language; a language supplies its
//! letters, its word classes and its paradigms as data. Words are ASCII lower case: a byte outside the
//! `vowels` of the letters is never a vowel.

/// How the letters of a language count.
#[derive(Clone, Copy, Debug)]
pub struct Letters {
    /// The letters that are vowels: "aeiouy".
    pub vowels: &'static str,
    /// `(letter, before)`: the letter is no vowel when the letter right before it is `before`: `(b'u', b'q')`.
    pub not_after: &'static [(u8, u8)],
    /// Letters that are vowels only when they are not the first letter of the word: "y".
    pub not_first: &'static str,
    /// A final letter that adds no syllable when a consonant stands before it: "e".
    pub silent_final: &'static str,
    /// The silent final counts after all when the letter before it is one of these and the one before
    /// that is a consonant: "l" ("table").
    pub silent_kept_after: &'static str,
    /// Final consonants that are never doubled: "wxy".
    pub never_doubled: &'static str,
}

/// A test on a word.
#[derive(Clone, Copy, Debug)]
pub enum Cond {
    /// Holds for every word.
    Always,
    /// The word is the text.
    Is(&'static str),
    /// The word ends with the text.
    EndsWith(&'static str),
    /// The word ends with any of the texts.
    EndsWithAny(&'static [&'static str]),
    /// The word is in the class (a sorted list; binary search).
    InClass(u16),
    /// The word ends with a word of the class.
    EndsWithClass(u16),
    /// The word ends with the text, is longer than it, and the letter just before it is no vowel.
    ConsonantBefore(&'static str),
    /// Consonant, vowel, consonant at the end: at least three letters; the last is no vowel and not in
    /// `never_doubled`; the one before is a vowel; the one before that is no vowel.
    Cvc,
    /// The word has exactly that many syllables (see [`syllables`]).
    Syllables(u8),
    /// The test does not hold.
    Not(&'static Cond),
    /// Every test holds.
    All(&'static [Cond]),
    /// At least one test holds.
    Any(&'static [Cond]),
}

/// What to do with a word.
#[derive(Clone, Copy, Debug)]
pub enum Op {
    /// The word itself.
    Keep,
    /// The word, then the text.
    Append(&'static str),
    /// Drop that many final bytes (a shorter word gives no form), then add the text.
    Replace(u8, &'static str),
    /// The word, its last letter again, then the text.
    Double(&'static str),
    /// The word has no such form.
    Nothing,
}

/// One rule of a paradigm: when `when` holds, `then` makes the form.
#[derive(Clone, Copy, Debug)]
pub struct Rule {
    pub when: Cond,
    pub then: Op,
}

/// The data of a language: its letters, its sorted word classes and its paradigms.
#[derive(Clone, Copy, Debug)]
pub struct Tables {
    pub letters: Letters,
    /// Each class is sorted byte-wise, for binary search.
    pub classes: &'static [&'static [&'static str]],
    /// The first rule whose `when` holds gives the form.
    pub paradigms: &'static [&'static [Rule]],
}

/// True where the byte at `i` is a vowel: it is in `vowels`, it is not excluded by `not_after` (the
/// letter, with that letter before it) and it is not excluded by `not_first` (the letter at index 0).
/// An index outside the word is no vowel.
pub fn vowel_at(l: &Letters, word: &[u8], i: usize) -> bool {
    let Some(&b) = word.get(i) else { return false };
    if !l.vowels.as_bytes().contains(&b) {
        return false;
    }
    if i == 0 && l.not_first.as_bytes().contains(&b) {
        return false;
    }
    if i > 0 && l.not_after.iter().any(|&(letter, before)| letter == b && word[i - 1] == before) {
        return false;
    }
    true
}

/// The number of syllables: the maximal groups of vowels. When the word has at least three letters, ends
/// with a letter of `silent_final` and the letter before it is no vowel, one less, unless the letter before
/// it is in `silent_kept_after` and the one before that is no vowel; and never below one when the count was
/// above one. At least 1.
pub fn syllables(l: &Letters, word: &str) -> usize {
    let w = word.as_bytes();
    let mut n = 0usize;
    let mut in_group = false;
    for i in 0..w.len() {
        let v = vowel_at(l, w, i);
        if v && !in_group {
            n += 1;
        }
        in_group = v;
    }
    let len = w.len();
    if len >= 3 && l.silent_final.as_bytes().contains(&w[len - 1]) && !vowel_at(l, w, len - 2) {
        let kept = l.silent_kept_after.as_bytes().contains(&w[len - 2]) && !vowel_at(l, w, len - 3);
        if !kept && n > 1 {
            n -= 1;
        }
    }
    n.max(1)
}

/// True where the word ends consonant, vowel, consonant and the last letter may be doubled.
fn cvc(l: &Letters, w: &[u8]) -> bool {
    let n = w.len();
    n >= 3
        && !vowel_at(l, w, n - 1)
        && !l.never_doubled.as_bytes().contains(&w[n - 1])
        && vowel_at(l, w, n - 2)
        && !vowel_at(l, w, n - 3)
}

/// True where the word ends with `s`, is longer than `s`, and a consonant stands just before `s`.
fn consonant_before(l: &Letters, word: &str, s: &str) -> bool {
    let w = word.as_bytes();
    word.ends_with(s) && w.len() > s.len() && !vowel_at(l, w, w.len() - s.len() - 1)
}

/// True where the condition holds for the word. A class index outside `classes` holds for no word.
pub fn holds(t: &Tables, c: &Cond, word: &str) -> bool {
    match *c {
        Cond::Always => true,
        Cond::Is(s) => word == s,
        Cond::EndsWith(s) => word.ends_with(s),
        Cond::EndsWithAny(list) => list.iter().any(|s| word.ends_with(s)),
        Cond::InClass(i) => t.classes.get(i as usize).is_some_and(|class| class.binary_search(&word).is_ok()),
        Cond::EndsWithClass(i) => t.classes.get(i as usize).is_some_and(|class| class.iter().any(|s| word.ends_with(s))),
        Cond::ConsonantBefore(s) => consonant_before(&t.letters, word, s),
        Cond::Cvc => cvc(&t.letters, word.as_bytes()),
        Cond::Syllables(n) => syllables(&t.letters, word) == n as usize,
        Cond::Not(inner) => !holds(t, inner, word),
        Cond::All(list) => list.iter().all(|c| holds(t, c, word)),
        Cond::Any(list) => list.iter().any(|c| holds(t, c, word)),
    }
}

/// The form of the word by the first rule of the paradigm whose condition holds. `None` where that rule is
/// `Nothing`, where no rule holds, where the paradigm does not exist, or where an operation cannot be done
/// (`Replace` longer than the word, `Double` of an empty word).
pub fn apply(t: &Tables, paradigm: usize, word: &str) -> Option<String> {
    let rule = t.paradigms.get(paradigm)?.iter().find(|r| holds(t, &r.when, word))?;
    match rule.then {
        Op::Keep => Some(word.to_string()),
        Op::Append(s) => Some(format!("{word}{s}")),
        Op::Replace(n, s) => {
            let keep = word.len().checked_sub(n as usize)?;
            let head = word.get(..keep)?;
            Some(format!("{head}{s}"))
        }
        Op::Double(s) => {
            let last = word.chars().last()?;
            Some(format!("{word}{last}{s}"))
        }
        Op::Nothing => None,
    }
}

#[cfg(test)]
mod tests;
