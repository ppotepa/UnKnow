//! An indirect request to its direct act (packet 5L4): "Would you mind lending me a few coins?", "I
//! was wondering if you could possibly spare some bread.", "Would it be possible for you to ...",
//! "I would like you to ..." ask the addressee to do it: a `Request` as "Could you lend me a few
//! coins?" is. "I would like to buy two loaves." is the speaker's wish, read as "I want to buy two
//! loaves." The manner is polite in each.

use super::super::super::morph::{analyse, Cat, Features, VForm};
use super::super::super::Act;
use super::*;

/// The line as the direct request or wish, or none: the words and the mark.
fn direct(words: &[String], mark: char) -> Option<String> {
    let lc: Vec<String> = words.iter().map(|w| w.to_lowercase()).collect();
    let l: Vec<&str> = lc.iter().map(String::as_str).collect();
    let rest = |n: usize| words[n..].to_vec();
    let could = |rest: Vec<String>| {
        let mut v = vec!["could".to_string(), "you".to_string()];
        v.extend(rest);
        sentence(&v, '?')
    };
    match l.as_slice() {
        ["would" | "do", "you", "mind", g, ..] => {
            let lemma = analyse(g).into_iter().find(|a| a.cat == Cat::Verb && a.features == Features::Verb(VForm::Ing))?.lemma;
            let mut v = vec![lemma.to_string()];
            v.extend(rest(4));
            Some(could(v))
        }
        ["i", "was" | "am", "wondering", "if" | "whether", "you", "could" | "would" | "can", "possibly", ..] => Some(could(rest(7))),
        ["i", "was" | "am", "wondering", "if" | "whether", "you", "could" | "would" | "can", ..] => Some(could(rest(6))),
        ["i", "wonder", "if" | "whether", "you", "could" | "would" | "can", ..] => Some(could(rest(5))),
        ["would", "it", "be", "possible", "for", "you", "to", ..] => Some(could(rest(7))),
        ["would", "you", "be", "so", "kind", "as", "to", ..] => Some(could(rest(7))),
        ["i", "would", "like", "you", "to", ..] => Some(could(rest(5))),
        ["i", "would", "appreciate", "it", "if", "you", "could" | "would", ..] => Some(could(rest(7))),
        ["is", "there", "anything", "i", "could" | "can", "help", "you", "with"] => Some(sentence(&["i".to_string(), "can".to_string(), "help".to_string(), "you".to_string()], '.')),
        ["i", "would", "rather", "not", ..] => {
            let mut v = vec!["i".to_string(), "will".to_string(), "not".to_string()];
            v.extend(rest(4));
            Some(sentence(&v, mark))
        }
        ["i", "would", "like", ..] | ["i", "would", "love", ..] => {
            let mut v = vec!["i".to_string(), "want".to_string()];
            v.extend(rest(3));
            Some(sentence(&v, mark))
        }
        _ => None,
    }
}

pub(super) fn read(ctx: &Ctx, _: &Segmentation) -> Option<Built> {
    let words: Vec<String> = ctx.tokens.iter().filter(|t| t.chars().any(char::is_alphanumeric)).cloned().collect();
    let mark = if ctx.text.trim_end().ends_with('?') { '?' } else { '.' };
    let line = direct(&words, mark)?;
    let sub = ctx.sub(&line)?;
    if sub.content().is_none() {
        return None;
    }
    let mut b = built("request", sub.reading.utt.clone(), sub.reading.certainty, &[&sub]);
    b.manner = manner(Register::Polite);
    Some(b)
}
