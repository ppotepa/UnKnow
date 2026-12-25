//! What a line names whether or not a clause of it is read: the noun groups and the names the chart's noun-group rule covers.

use super::classes::{classify, Word};
use super::bind::group;
use super::with_grammar;
use crate::english::{adapt, frame, LanguageContext};
use crate::marks::Det;
use crate::say::Arg;

/// The things and the people the line names, in the order said; nothing where no noun group of the chart stands.
pub fn named_things(text: &str, cx: &LanguageContext) -> Vec<Arg> {
    let words = classify(text);
    let spelled: Vec<String> = words.iter().map(|w| w.text.clone()).collect();
    // a sure reading only: a guess at a function word names nothing
    let is = |text: &str, class: &str| words.iter().any(|w| w.text == text && w.cls.iter().any(|c| c.class == class && c.penalty == 0));
    let mut out: Vec<Arg> = Vec::new();
    with_grammar(|g| {
        let mut at = 0;
        while let Some(word) = words.get(at) {
            if name(word, cx) {
                out.push(Arg::Name(word.orig.clone()));
                at += 1;
                continue;
            }
            let long = g.covers("Np", spelled.get(at..).unwrap_or(&[]), &is).first().copied().unwrap_or(0);
            if let Some(arg) = words.get(at..at + long).and_then(thing) {
                out.push(arg);
                at += long;
            } else {
                at += 1;
            }
        }
    });
    out
}

/// A capitalised word that can be nothing but a name, or the name of one of the two who talk.
fn name(word: &Word, cx: &LanguageContext) -> bool {
    let known = [&cx.speaker_name, &cx.addressee_name].into_iter().flatten().any(|n| n.split(' ').any(|part| part == word.orig));
    word.cap && (known || frame::is_name(&word.orig))
}

/// The thing a noun group is of, by its head.
fn thing(said: &[Word]) -> Option<Arg> {
    let (concept, plural) = group::noun(&said.last()?.text)?;
    let concept = adapt::from_legend(concept)?;
    let det = match said.first()?.text.as_str() {
        _ if plural => Det::Bare,
        "a" | "an" => Det::A,
        _ => Det::The,
    };
    Some(Arg::Thing { concept, det, referent: None })
}
