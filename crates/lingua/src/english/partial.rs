//! What a listener catches of a line with no reading (docs/lingua.md): the words the lexicon holds, the qualities, the names, and
//! whom the line is about, from the classes of its words. No role is guessed and no message made.

use super::graph::classes::{classify, Word};
use super::{lexicon, LanguageContext};
use crate::plan::Partial;

/// Classes of the words that only hold a sentence together: the lexicon is not asked about them.
const GRAMMAR: [&str; 13] = ["DET", "PRON", "POSS", "PREP", "COP", "DO", "HAVE", "MOD", "WH", "NOT", "THERE", "PLEASE", "YES"];

/// The words that, after a name, are part of the name of a place ("Venner Farm", "the Venner house"): the endings the
/// town gives its places (`genesis`), which lingua cannot read from the world.
const PLACE_ENDS: &[&str] = &word_list!(PARTIAL_PLACE_ENDS);

/// The classes one of which, first in a line, makes it a question.
const OPENS_A_QUESTION: [&str; 5] = ["WH", "COP", "DO", "HAVE", "MOD"];

fn is_of(w: &Word, classes: &[&str]) -> bool {
    w.cls.iter().any(|c| classes.contains(&c.class))
}

/// The first name and the surname of one of the two who are talking.
fn own_name(full: &Option<String>) -> Option<(&str, Option<&str>)> {
    let mut words = full.as_deref()?.split_whitespace();
    Some((words.next()?, words.next_back()))
}

fn bare(w: &str) -> &str {
    w.strip_suffix("'s").unwrap_or(w)
}

fn speaks_of(w: &Word, whom: &str) -> bool {
    w.cls.iter().any(|c| c.feats.iter().any(|f| *f == whom))
}

/// What is caught of `text` by one who knows the words of `listener`; none when nothing is named in it.
pub(super) fn of(text: &str, listener: &LanguageContext) -> Option<Partial> {
    let mut words = classify(text);
    words.pop();
    let mut out = Partial {
        asks: text.trim_end().ends_with('?') || words.first().is_some_and(|w| is_of(w, &OPENS_A_QUESTION)),
        about_addressee: words.iter().any(|w| speaks_of(w, "addressee")),
        about_speaker: words.iter().any(|w| speaks_of(w, "speaker")),
        ..Partial::default()
    };
    let wh = |roles: &[&str]| words.iter().any(|w| w.cls.iter().any(|c| c.class == "WH" && c.feats.iter().any(|f| roles.contains(f))));
    (out.asks_where, out.asks_who) = (out.asks && wh(&["place"]), out.asks && wh(&["agent", "patient"]));
    out.asks_how = out.asks && wh(&["manner"]);
    let own: Vec<_> = [own_name(&listener.speaker_name), own_name(&listener.addressee_name)].into_iter().flatten().collect();
    // whether the word before was a name, so that a name of two words is kept whole
    let mut in_name = false;
    // the surname that goes with a first name just passed over
    let mut skipped: Option<&str> = None;
    let mut at = 0;
    while let Some(w) = words.get(at) {
        at += 1;
        let span = w.span.0..w.span.1;
        let surname = skipped.take();
        if let [of, whom, ..] = &words[at..] {
            if w.text == "shrine" && of.text == "of" && whom.cap {
                out.names.push((format!("Shrine of {}", bare(&whom.orig)), span.start..whom.span.1));
                (at, in_name) = (at + 2, false);
                continue;
            }
        }
        if w.cap && super::frame::is_name(&w.orig) {
            // Who talks and who listens are no subject of the line; a surname said alone is also the name of a house.
            if surname == Some(bare(&w.orig)) {
                in_name = false;
                continue;
            }
            if let Some(&(_, last)) = own.iter().find(|(first, _)| *first == bare(&w.orig)) {
                (skipped, in_name) = (last, false);
                continue;
            }
            match out.names.last_mut().filter(|_| in_name) {
                Some((name, at)) => {
                    name.push(' ');
                    name.push_str(&w.orig);
                    at.end = span.end;
                }
                None => out.names.push((w.orig.clone(), span)),
            }
            in_name = true;
            if let Some(end) = words.get(at).filter(|end| PLACE_ENDS.contains(&end.text.as_str())) {
                if let Some((name, whole)) = out.names.last_mut() {
                    name.push(' ');
                    name.push_str(&end.orig);
                    whole.end = end.span.1;
                }
                (at, in_name) = (at + 1, false);
            }
            continue;
        }
        in_name = false;
        if is_of(w, &GRAMMAR) {
            continue;
        }
        if let Some(quality) = super::analyze::quality_of(&w.text) {
            // a capitalised word after "the" is part of what something is called
            if w.cap && at >= 2 && words[at - 2].text == "the" {
                continue;
            }
            out.qualities.push((quality, span));
            continue;
        }
        let hit = lexicon::lookup(&w.text);
        if let Some(concept) = hit.noun.map(|n| n.0).or(hit.verb.map(|v| v.0)) {
            if listener.knows.binary_search(&concept).is_ok() {
                out.concepts.push((concept, span));
            }
        }
    }
    (!out.concepts.is_empty() || !out.qualities.is_empty() || !out.names.is_empty()).then_some(out)
}

/// Nouns too vague to ask about ("The thing? What about it?").
const VAGUE: &[&str] = &word_list!(PARTIAL_VAGUE);
/// Plurals without the ending, and the words for people, who are "them".
const PLURALS: &[&str] = &word_list!(PARTIAL_PLURALS);
const PEOPLE: &[&str] = &word_list!(PARTIAL_PEOPLE);

/// The things, names and deeds of a line, for the question of one who did not follow it. A word that is also a verb or a
/// quality is taken for a thing only after an article or an owner ("this well", never "doing well").
pub(super) fn caught(text: &str) -> Option<crate::plan::Caught> {
    use super::clarify::{is_function_word, is_plural};
    use super::morph::{analyse, Cat};
    use crate::mcl::legend::{self, Class};
    use crate::plan::{Caught, CaughtThing};
    let mut words = classify(text);
    words.pop();
    let held = of(text, &LanguageContext::everything());
    let names = held.as_ref().map_or(&[][..], |p| &p.names[..]);
    let mut out = Caught { about_you: words.iter().any(|w| speaks_of(w, "addressee")), ..Caught::default() };
    // a name called at the start or the end of the line is who is spoken to, not what is asked about
    let called = |span: &std::ops::Range<usize>| span.start == 0 && text[span.end..].starts_with(',')
        || text[..span.start].trim_end().ends_with(',') && !text[span.end..].chars().any(char::is_alphabetic);
    let mut things: Vec<(usize, CaughtThing)> = names.iter().filter(|(_, span)| !called(span))
        .map(|(name, span)| (span.start, CaughtThing { asked: name.clone(), them: false, name: Some(name.clone()), after: false, place: false }))
        .collect();
    let quality = |w: &str| super::analyze::quality_of(w).is_some() || analyse(w).iter().any(|a| a.cat == Cat::Adj || a.cat == Cat::Adv);
    // the article or owner and the preposition of a noun that only says what kind of the next one is meant ("iron nails")
    let mut carried: Option<(Option<usize>, bool)> = None;
    for (at, w) in words.iter().enumerate() {
        let word = bare(&w.text);
        let named = names.iter().any(|(_, span)| span.start <= w.span.0 && w.span.0 < span.end);
        // a capital the lexicon holds no noun for is a name it does not know, or part of one
        let capital = w.cap && (at > 0 || lexicon::lookup(word).noun.is_none());
        if named || capital || word.len() < 3 || !word.chars().all(char::is_alphabetic) || is_of(w, &GRAMMAR) || is_function_word(word) || VAGUE.contains(&word) {
            continue;
        }
        let hit = lexicon::lookup(word);
        let class = hit.noun.and_then(|n| legend::get(n.0.mcl())).map(|e| e.class);
        let noun = match hit.noun {
            Some(_) => !matches!(class, Some(Class::Event | Class::Quality | Class::Time)),
            None => hit.verb.is_none() && super::general::noun_concept(word).is_some(),
        };
        // the article or the owner before the thing, over one quality ("the old well")
        let before = at.checked_sub(1).map(|i| if i > 0 && quality(&words[i].text) { i - 1 } else { i }).map(|i| &words[i]);
        let owned = before.filter(|b| is_of(b, &["DET", "POSS"]));
        let lead = owned.map_or(before, |b| words.iter().position(|x| x.span == b.span).and_then(|i| i.checked_sub(1)).map(|i| &words[i]));
        let (owned, after) = match carried.take() {
            Some((det, after)) => (det.map(|i| &words[i]), after),
            None => (owned, lead.is_some_and(|b| is_of(b, &["PREP"]))),
        };
        // a word the dictionary only holds is a thing where an article or an owner stands before it ("a horseshoe")
        let noun = noun || owned.is_some() && hit.noun.is_none() && hit.verb.is_none() && !quality(word) && (super::general::holds(word) || super::known::word(word) && analyse(word).iter().any(|a| a.cat == Cat::Noun));
        let modifier = noun && words.get(at + 1).is_some_and(|n| lexicon::lookup(bare(&n.text)).noun.is_some() && lexicon::lookup(bare(&n.text)).verb.is_none()
            && !is_of(n, &GRAMMAR) && !is_function_word(bare(&n.text)) && !VAGUE.contains(&bare(&n.text)));
        if modifier {
            carried = Some((owned.and_then(|b| words.iter().position(|x| x.span == b.span)), after));
            continue;
        }
        if noun && (owned.is_some() || (hit.verb.is_none() && !quality(word))) {
            let plural = word.ends_with('s') && !word.ends_with("ss") && (is_plural(word) || word.strip_suffix('s').is_some_and(|stem| lexicon::lookup(stem).noun.is_some() || super::general::holds(stem)))
                || PLURALS.contains(&word);
            let asked = match owned.map(|b| b.text.as_str()) {
                Some("my") => ["Your ", word].concat(),
                Some("your") => ["My ", word].concat(),
                Some(_) => ["The ", word].concat(),
                None if plural => word.chars().next().map(|c| c.to_uppercase().chain(word.chars().skip(1)).collect()).unwrap_or_default(),
                None => ["The ", word].concat(),
            };
            let them = plural || PEOPLE.contains(&word) || class == Some(Class::Trade);
            things.push((w.span.0, CaughtThing { asked, them, name: None, after, place: class == Some(Class::Place) }));
        } else if let Some(verb) = hit.verb {
            out.deeds.push(verb.0);
        }
    }
    things.sort_by_key(|t| t.0);
    out.things = things.into_iter().map(|t| t.1).collect();
    (!out.things.is_empty() || !out.deeds.is_empty()).then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::concepts::Concept;
    use crate::marks::Quality;

    #[test]
    fn a_remark_that_no_row_reads_is_caught_in_part() {
        let part = of("You look young to be a carpenter.", &LanguageContext::everything()).expect("something is caught");
        assert!(part.about_addressee && !part.about_speaker && !part.asks);
        assert!(part.qualities.iter().any(|(q, _)| *q == Quality::Young), "{part:?}");
        assert!(part.concepts.iter().any(|(c, _)| matches!(c, Concept::Builder)), "{part:?}");
        assert!(part.names.is_empty(), "{part:?}");
    }

    fn between(text: &str, speaker: &str, listener: &str) -> Partial {
        let mut cx = LanguageContext::everything();
        (cx.speaker_name, cx.addressee_name) = (Some(speaker.to_string()), Some(listener.to_string()));
        of(text, &cx).expect("something is caught")
    }

    fn names(part: &Partial) -> Vec<&str> {
        part.names.iter().map(|(n, _)| n.as_str()).collect()
    }

    #[test]
    fn who_talks_and_who_listens_are_no_subject_of_the_line() {
        let part = between("Bevin Harler, the bread of Rusk around here, Mara", "Mara Venner", "Bevin Harler");
        assert_eq!(names(&part), ["Rusk"], "{part:?}");
        let part = between("Is the Harler house by the bread?", "Mara Venner", "Bevin Harler");
        assert_eq!(names(&part), ["Harler house"], "{part:?}");
    }

    #[test]
    fn the_word_of_a_place_belongs_to_its_name() {
        let part = between("And the Venner Farm, the Shrine of Aelur bread", "Mara Venner", "Bevin Harler");
        assert_eq!(names(&part), ["Venner Farm", "Shrine of Aelur"], "{part:?}");
    }

    #[test]
    fn a_question_of_where_or_who_is_told_apart() {
        let asked = |line: &str| {
            let part = between(line, "Mara", "Bevin");
            (part.asks_where, part.asks_who)
        };
        assert_eq!(asked("Where the bread of Rusk?"), (true, false));
        assert_eq!(asked("Who the bread of Rusk?"), (false, true));
        assert_eq!(asked("How the bread of Rusk?"), (false, false));
    }

    #[test]
    fn nothing_named_is_nothing_caught() {
        assert_eq!(of("Would you, then, to it?", &LanguageContext::everything()), None);
    }
}
