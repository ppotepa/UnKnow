//! Completes a construction after the listener has asked about one missing part.

use super::{classify, content_words, has, meaning, parse_noted, tokens, with_grammar, Analysis, LanguageContext, Word, MAX_WORDS};
use super::verdict::{Kind, Slot, Trouble};
use crate::english::{read, Act};

/// Reads a short answer to a repair question in the original construction.
pub fn complete(original: &str, trouble: &Trouble, followup: &str, cx: &LanguageContext) -> Option<(String, Analysis)> {
    if !super::enabled() {
        return None;
    }
    let followup = followup.trim();
    let words = classify(followup);
    let (end, fragment) = words.split_last()?;
    if !has(end, "END")
        || end.span.1 != followup.len()
        || fragment.is_empty()
        || fragment.len() > 5
        || fragment.iter().any(|w| has(w, "END"))
        || !followup[..end.span.0].chars().all(|c| c.is_alphanumeric() || c.is_whitespace() || matches!(c, '\'' | '’' | '-'))
    {
        return None;
    }
    // the older reader's word on the reply: a row that reads a bare noun as a thing that is there does not make it a new turn
    let standalone = read::analyze_plain(followup, cx);
    // WorldGraph can read a bare noun as a topic. It is still a valid reply to
    // "Want what?" or "The what?" if the combined construction passes fits().
    let topic = matches!(trouble.kind, Kind::Open { slot: Slot::Noun | Slot::Complement, .. })
        && matches!(standalone.readings.as_slice(), [r] if r.utt.act == Act::Assert
            && r.utt.content.as_ref().is_some_and(|c| c.pred == crate::english::Concept::Talk))
        && matches!(crate::english::dialogue::construction(followup), Some(crate::english::dialogue::Form::Nominal(_)));
    if !topic && standalone.readings.first().is_some_and(|r| r.confidence >= 50)
        && standalone.unknown.is_empty()
        && standalone.missing.is_empty()
        && standalone.unsupported.is_none()
        && standalone.seq.unread().is_empty()
    {
        return None;
    }
    if fragment.iter().any(|w| matches!(w.text.as_str(), "yes" | "no" | "yeah" | "nope" | "bye" | "goodbye" | "okay" | "ok" | "deal")) {
        return None;
    }

    let replacement = followup[..end.span.0].trim_end();
    let repaired = match &trouble.kind {
        Kind::Unknown { span, class } => {
            let [word] = fragment else { return None };
            if word.span != (0, replacement.len())
                || !class_matches(word, class)
                || !near(original.get(span.0..span.1)?, replacement)
            {
                return None;
            }
            format!("{}{replacement}{}", original.get(..span.0)?, original.get(span.1..)?)
        }
        Kind::Open { slot, .. } => {
            let prefix = classify(original);
            let (terminal, prefix) = prefix.split_last()?;
            if !has(terminal, "END") || prefix.iter().any(|w| has(w, "END")) {
                return None;
            }
            let kept = original[..terminal.span.0].trim_end();
            let repaired = format!("{kept} {replacement}{}", terminal.orig);
            fits(original, prefix, *slot, &repaired, cx)?;
            repaired
        }
        Kind::Unexpected { .. } => return None,
    };
    let a = read::analyze(&repaired, cx);
    let [reading] = a.sentences.as_slice() else { return None };
    if reading.confidence < 50
        || reading.utt.content.is_none()
        || !a.unknown.is_empty()
        || !a.class_only.is_empty()
        || !a.missing.is_empty()
        || a.unsupported.is_some()
        || a.ambiguous_ref
        || a.seq.tie().is_some()
        || !a.seq.unread().is_empty()
        || matches!(reading.utt.act, Act::Accept | Act::Refuse)
        || (matches!(trouble.kind, Kind::Unknown { .. })
            && !matches!(reading.utt.act, Act::Assert | Act::AskWh(_) | Act::AskIf))
    {
        return None;
    }
    Some((repaired, a))
}

fn class_matches(word: &Word, class: &str) -> bool {
    has(word, class)
        // The ordinary reader can know a word only through a paraphrase pattern.
        || ((word.cls.is_empty() || word.cls.iter().all(|c| c.class == "NAME"))
            && matches!(class, "N" | "V" | "ADJ"))
}

/// One insertion, deletion, substitution, or adjacent transposition.
pub(in crate::english) fn near(a: &str, b: &str) -> bool {
    let a: Vec<char> = a.to_lowercase().chars().collect();
    let b: Vec<char> = b.to_lowercase().chars().collect();
    if a.len() < 3 || b.len() < 3 || a.len().abs_diff(b.len()) > 1 || a == b {
        return false;
    }
    // "proffesion": the letters are right, the wrong one is doubled
    let single = |w: &[char]| w.iter().enumerate().filter(|(i, c)| *i == 0 || w[i - 1] != **c).map(|(_, c)| *c).collect::<Vec<_>>();
    if a.len() >= 6 && single(&a) == single(&b) {
        return true;
    }
    let i = a.iter().zip(&b).position(|(x, y)| x != y).unwrap_or(a.len().min(b.len()));
    match a.len().cmp(&b.len()) {
        std::cmp::Ordering::Less => a[i..] == b[i + 1..],
        std::cmp::Ordering::Greater => a[i + 1..] == b[i..],
        std::cmp::Ordering::Equal => a[i + 1..] == b[i + 1..]
            || (i + 1 < a.len() && a[i] == b[i + 1] && a[i + 1] == b[i] && a[i + 2..] == b[i + 2..]),
    }
}

fn fits(original: &str, prefix: &[Word], slot: Slot, repaired: &str, cx: &LanguageContext) -> Option<()> {
    let words = classify(repaired);
    let boundary = prefix.len();
    let end = content_words(&words);
    if end > MAX_WORDS || end <= boundary {
        return None;
    }
    with_grammar(|g| {
        // A search cut short by a budget gives no repair: none of the three charts is read to its end.
        let open = parse_noted(g, prefix, &tokens(g, prefix));
        if open.cause.is_some() || open.outcome.furthest != boundary {
            return None;
        }
        let open = open.outcome;
        let bare = match slot {
            Slot::Complement => {
                let bare_words = classify(original);
                let found = parse_noted(g, &bare_words, &tokens(g, &bare_words));
                if found.cause.is_some() {
                    return None;
                }
                Some(found.outcome.parses.into_iter().filter_map(|p| {
                    matches!(meaning::of(g, &p, &bare_words, original, cx), Err(meaning::Fail::Needs { obj: true, bare, .. }) if bare != meaning::Bare::No)
                        .then_some(p.construction)
                }).collect::<Vec<_>>())
            }
            _ => None,
        };
        let whole = parse_noted(g, &words, &tokens(g, &words));
        if whole.cause.is_some() {
            return None;
        }
        let whole = whole.outcome;
        whole.parses.iter().find(|p| {
            let tree = &p.tree;
            if tree.nodes.iter().any(|n| n.leaf.as_ref().is_some_and(|l| l.unknown)) {
                return false;
            }
            if let Some(bare) = &bare {
                return bare.contains(&p.construction)
                    && tree.nodes.iter().any(|n| n.sym == "Np" && n.from == boundary && n.to == end);
            }
            open.open.iter().any(|o| o.construction == p.construction)
                && tree.nodes.iter().any(|n| match slot {
                    Slot::Noun => n.sym == "Np" && n.from < boundary && n.to == end
                        && n.kids.iter().any(|&i| tree.nodes[i].sym == "N" && tree.nodes[i].from >= boundary),
                    Slot::AfterPrep => n.sym == "Pp" && n.from + 1 == boundary && n.to == end,
                    Slot::Subject => n.label.as_deref() == Some("S") && n.from == boundary && n.to == end,
                    Slot::Predicate => n.label.as_deref() == Some("P") && n.from == boundary && n.to == end,
                    Slot::Verb => n.label.as_deref() == Some("L") && n.from == boundary,
                    Slot::Complement | Slot::Other => false,
                })
        }).map(|_| ())
    }).flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repair(original: &str, fragment: &str) -> Option<String> {
        let cx = LanguageContext::everything();
        let heard = read::analyze(original, &cx);
        let trouble = super::super::trouble(original, &heard)?;
        complete(original, &trouble, fragment, &cx).map(|(text, _)| text)
    }

    #[test]
    fn a_world_topic_fills_an_open_slot_but_a_new_statement_does_not() {
        crate::english::set_worldgraph(true);
        crate::english::set_peel(true);
        let inn = repair("Where is the", "Inn.");
        let loaf = repair("I want", "Bread.");
        let other = repair("I want", "I ate bread.");
        crate::english::set_peel(false);
        crate::english::set_worldgraph(false);
        assert_eq!(inn.as_deref(), Some("Where is the Inn"));
        assert_eq!(loaf.as_deref(), Some("I want Bread"));
        assert!(other.is_none());
    }

    #[test]
    fn fills_missing_nouns_and_objects() {
        for (original, fragment, expected) in [
            ("Where is the", "inn", "Where is the inn"),
            ("I want", "bread", "I want bread"),
            ("I want", "the bread", "I want the bread"),
            ("I want", "Bread.", "I want Bread"),
            ("Where is the", "Inn.", "Where is the Inn"),
        ] {
            assert_eq!(repair(original, fragment).as_deref(), Some(expected), "{original} + {fragment}");
        }
    }

    #[test]
    fn corrects_an_unknown_word_only_when_the_player_supplies_a_near_spelling() {
        for misspelling in ["proffession", "profesison"] {
            let original = format!("What is your {misspelling}?");
            let cx = LanguageContext::everything();
            // the line as the plain reader hears it: `read::analyze` reads a word one slip from a known form as that form (`read::respell`)
            let heard = read::analyze_plain(&original, &cx);
            let trouble = super::super::trouble(&original, &heard).unwrap();
            let rebuilt = complete(&original, &trouble, "Profession?", &cx).unwrap();
            assert_eq!(rebuilt.0, "What is your Profession?");
            assert!(complete(&original, &trouble, "Bread?", &cx).is_none());
        }
    }

    #[test]
    fn new_turns_and_control_words_do_not_fill_slots() {
        for fragment in ["Where is the inn?", "bye", "bread. Bread?", "yes", "no", "deal", "I will bring bread."] {
            assert!(repair("I want", fragment).is_none(), "{fragment}");
        }
    }
}
