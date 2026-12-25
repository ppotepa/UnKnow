//! What is wrong with a line the reader did not follow: the slot left open, or the word that stops it.

use super::*;

/// What is wrong with a line, given how it was heard. A line that its best reading (of confidence 50 or more) gives
/// as a formula (no content), or a line the formula table lists ("Nice to meet you.": the reader gives it a meeting,
/// and the chart has no frame for it), is not wrong; a line a parse reads is not wrong; otherwise the chart names the
/// open slot or the word that stops it. The meanings are made with the whole vocabulary, as the reader knows it.
pub fn trouble(text: &str, heard: &Analysis) -> Option<Trouble> {
    if heard.readings.first().is_some_and(|r| r.confidence >= 50 && (r.utt.content.is_none() || super::super::formula::formula(text).is_some())) {
        return None;
    }
    let words = classify(text);
    if content_words(&words) > MAX_WORDS {
        return None;
    }
    let cx = LanguageContext::everything();
    with_grammar(|g| {
        let found = run(g, text, &words);
        // A search that was cut short says nothing about the line: it is not blamed for it.
        if found.cause.is_some() {
            return None;
        }
        let out = &found.outcome;
        if out.parses.is_empty() {
            return unfinished(&words, &out);
        }
        let mut unknown = None;
        let mut needs = None;
        for p in &out.parses {
            match meaning::of(g, p, &words, text, &cx) {
                // a shape read first vouches for a line only by reading it: where its recipe does not fit the words it says nothing
                Ok(meaning::Meaning::Nothing) if shape::is_first(g, p.construction) => {}
                Ok(_) => return None,
                Err(meaning::Fail::Unknown { token, class }) => {
                    unknown.get_or_insert((token, class));
                }
                // Only a verb that is not said without an object, with nothing after it, is a line cut short: other roles
                // left unsaid are how people talk ("Can I borrow an axe?", "I ate.").
                Err(meaning::Fail::Needs { verb, need, bare, obj }) => {
                    if obj && bare != meaning::Bare::No {
                        needs.get_or_insert((verb, need, bare == meaning::Bare::Nothing));
                    }
                }
                Err(meaning::Fail::NoMeaning) => {}
                // Readings that differ in meaning are a tie for the caller, not trouble of the line.
                Err(meaning::Fail::Conflict(_)) => {}
            }
        }
        // A word is asked about only when the reader does not know it either and it is the only one: the chart's own
        // table is smaller than the vocabulary ("or", "much"), and a line of noise is not one word to explain.
        if let Some((token, class)) = unknown {
            let span = words[token].span;
            // Two letters are a particle or a slip of the hand ("Hurry up"), not a word to explain.
            let only = heard.unknown.len() == 1 && heard.unknown[0] == span && span.1 - span.0 > 2;
            return only.then_some(Trouble { kind: Kind::Unknown { span, class }, certain: false });
        }
        let (verb, need, certain) = needs?;
        Some(Trouble {
            kind: Kind::Open { slot: Slot::Complement, said: said_of(&words), verb: Some(verb.to_string()), need: Some(need.to_string()) },
            certain,
        })
    })
    .flatten()
}

/// The trouble of a line that no parse completes: a word the parse does not expect (not certain), or a line that
/// stops at an open slot after at least two words, one of them a verb or an operator (certain).
fn unfinished(words: &[Word], out: &Outcome) -> Option<Trouble> {
    let k = out.furthest;
    let at_end = k >= words.len() || has(&words[k], "END");
    if !at_end {
        return Some(Trouble { kind: Kind::Unexpected { span: words[k].span, expected: out.expected.clone() }, certain: false });
    }
    let said: Vec<&Word> = words[..k.min(words.len())].iter().filter(|w| !has(w, "END")).collect();
    let operator = said.iter().any(|w| ["COP", "DO", "MOD", "HAVE", "V"].iter().any(|c| has(w, c)));
    if said.len() < 2 || !operator {
        return None;
    }
    let last = said.last()?;
    // In an order a preposition is most often the verb's particle ("Go on", "Let me in"), and the line is whole.
    let particle = said.first().is_some_and(|w| has(w, "V")) && !matches!(last.text.as_str(), "to" | "from");
    // "Some", "this" and "that" stand alone ("Can I buy some?"); an article or "my" waits for its noun.
    let determiner = matches!(last.text.as_str(), "the" | "a" | "an" | "every") || has(last, "POSS");
    let slot = if has(last, "PREP") {
        if particle { Slot::Other } else { Slot::AfterPrep }
    } else if determiner && out.expected.iter().any(|e| e == "N") {
        Slot::Noun
    } else {
        let labelled = |l: &str| out.open.iter().any(|o| o.label.as_deref() == Some(l));
        // where a verb may come next the subject is said
        if labelled("L") {
            Slot::Verb
        } else if labelled("S") {
            Slot::Subject
        } else if labelled("P") {
            Slot::Predicate
        } else {
            Slot::Other
        }
    };
    if slot == Slot::Other {
        return None;
    }
    Some(Trouble {
        kind: Kind::Open { slot, said: said.iter().map(|w| w.orig.clone()).collect(), verb: None, need: None },
        certain: true,
    })
}
