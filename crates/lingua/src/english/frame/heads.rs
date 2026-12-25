//! The heads of a frame: nodes, components and the tail of a peel.

use super::*;

/// A number that does not fit the width a message keeps for it (`Ent::Desc::count` is 16 bits).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct CountOverflow;

/// The count of a description, or the failure of a number above 65535 (never a silent narrowing).
pub(super) fn count_of(n: u32) -> Result<u16, CountOverflow> {
    u16::try_from(n).map_err(|_| CountOverflow)
}

/// The words that measure out a ware, and are not the ware.
const MEASURES: [&str; 14] = ["loaf", "loaves", "sack", "sacks", "bag", "bags", "piece", "pieces", "slice", "slices", "cup", "bowl", "jug", "pound"];

/// A noun group with the qualities said of it: "new neighbour", "good old baker".
fn described(words: &[String]) -> Option<(crate::mcl::Concept, bool, Vec<crate::mcl::Concept>)> {
    let mut qualities = Vec::new();
    let mut rest = words;
    // "a loaf of bread", "two sacks of flour": the measure is no thing of its own
    if let [measure, of, thing, ..] = words {
        if lower(of) == "of" && lower(thing) != "the" && MEASURES.contains(&lower(measure).as_str()) {
            rest = &words[2..];
        }
    }
    loop {
        if let Some((c, plural)) = noun_concept(rest) {
            return Some((c, plural, qualities));
        }
        let (first, more) = rest.split_first()?;
        if more.is_empty() || qualities.len() == 2 {
            return None;
        }
        qualities.push(adjective_concept(first)?);
        rest = more;
    }
}

/// Whether the words are the two names of one ("Oren Vale").
fn full_name(words: &[String]) -> bool {
    let capital = |w: &String| w.chars().next().is_some_and(char::is_uppercase) && w.chars().all(|c| c.is_alphabetic() || c == '\'');
    matches!(words, [first, last] if is_name(first) && capital(last) && !PRONOUNS.contains(&lower(last).as_str()))
}

/// As [`node_of_n`], and a possessive noun group read too: "my axe" is the axe with the speaker as its
/// holder, put in `holder` for the caller to place as a node of its own and point `of` at.
pub(super) fn node_of_h(words: &[String], cx: &LanguageContext, names: &mut Vec<String>, holder: &mut Option<Ent>) -> Option<Node> {
    let lw: Vec<String> = words.iter().map(|w| lower(w)).collect();
    if words.len() > 1 && POSS.contains(&lw[0].as_str()) {
        let h = match lw[0].as_str() {
            "my" | "our" => Ent::Speaker,
            "your" => Ent::Addressee,
            "his" => bound("he", cx),
            "its" => bound("it", cx),
            _ => Ent::Unknown,
        };
        let (c, qualities) = match described(&words[1..]) {
            Some((c, _, qualities)) => (c, qualities),
            // an entry the legend names has a holder as any thing has; an entry with a key only has no place for one
            None => match super::super::worldread::read_noun(&words[1..])? {
                Ent::Desc { concept, .. } => (concept, vec![]),
                _ => return None,
            },
        };
        *holder = Some(h);
        return Some(Node::En(Ent::Desc { concept: c, count: None, qualities, of: None, given: true }));
    }
    // "Market Square", "North Gate": a place named by capitalised words, the last a kind of place
    let label = if lw.first().is_some_and(|s| s == "the") { &words[1..] } else { words };
    if place_name(label) || full_name(words) {
        let name = label.join(" ");
        let k = match names.iter().position(|n| *n == name) {
            Some(k) => k,
            None => {
                names.push(name);
                names.len() - 1
            }
        };
        return Some(Node::En(Ent::Name(u8::try_from(k).ok()?)));
    }
    if let [w] = lw.as_slice() {
        return Some(Node::En(match w.as_str() {
            "i" | "me" | "myself" | "we" | "us" => Ent::Speaker,
            "you" => Ent::Addressee,
            "who" | "what" => Ent::Asked,
            "he" | "him" | "she" | "her" | "it" | "there" | "here" => bound(w, cx),
            // the thing or the matter in sight of both ("Did you hear that?")
            "this" | "that" => Ent::Unknown,
            "tonight" => Ent::Desc { concept: legend::concept("Night")?, count: None, qualities: vec![], of: None, given: true },
            "something" | "anything" => Ent::Desc { concept: legend::concept("Thing")?, count: None, qualities: vec![], of: None, given: false },
            "someone" | "somebody" | "anyone" | "anybody" => Ent::Desc { concept: legend::concept("Person")?, count: None, qualities: vec![], of: None, given: false },
            // "Can I buy some?": of what was spoken of
            "some" => Ent::Desc { concept: legend::concept("Thing")?, count: None, qualities: vec![], of: None, given: true },
            "they" | "them" => Ent::Unknown,
            _ => {
                let n = lw[0].parse::<u32>().ok().or_else(|| number_word(&lw[0]));
                if let Some(n) = n {
                    return Some(Node::Nu { n, coins: false });
                }
                if noun_concept(words).is_none() && is_name(&words[0]) {
                    let k = match names.iter().position(|n| *n == words[0]) {
                        Some(k) => k,
                        None => {
                            names.push(words[0].clone());
                            names.len() - 1
                        }
                    };
                    return Some(Node::En(Ent::Name(u8::try_from(k).ok()?)));
                }
                let Some((c, plural)) = noun_concept(words) else {
                    // the last resort, with the switch on: the graph of the world's concepts (worldread.rs)
                    return super::super::worldread::read_noun(words).map(Node::En);
                };
                // dragons, spoken of as a kind: "Dragons live in the mountains." (docs/lingua.md 22.16)
                if plural && legend::name_of(c) == "Dragon" {
                    return Some(Node::En(Ent::Kind(c)));
                }
                let plural = plural && super::super::adapt::from_legend(c).is_some_and(|e| super::super::adapt::is_plural_group(e, super::super::Det::Bare, None));
                Ent::Desc { concept: c, count: None, qualities: if plural { super::super::adapt::plural_quality().into_iter().collect() } else { vec![] }, of: None, given: false }
            }
        }));
    }
    let (given, rest) = match lw[0].as_str() {
        "the" | "this" | "that" | "these" | "those" => (true, &words[1..]),
        "a" | "an" | "some" | "any" => (false, &words[1..]),
        _ => (false, words),
    };
    let mut count = None;
    let mut rest = rest;
    if let Some(n) = lower(&rest[0]).parse::<u32>().ok().or_else(|| number_word(&lower(&rest[0]))) {
        if rest.len() == 2 && matches!(lower(&rest[1]).as_str(), "coin" | "coins") {
            return Some(Node::Nu { n, coins: true });
        }
        // "that one": the thing in view, not a number
        if rest.len() == 1 && given && n == 1 {
            return Some(Node::En(Ent::Desc { concept: legend::concept("Thing")?, count: None, qualities: vec![], of: None, given: true }));
        }
        if rest.len() == 1 {
            return Some(Node::Nu { n, coins: false });
        }
        // A count the message cannot hold is no count: the group is not read, never read as if no number was said.
        count = Some(count_of(n).ok()?);
        rest = &rest[1..];
    }
    let Some((c, plural, mut qualities)) = described(rest) else {
        // the last resort, with the switch on: the graph of the world's concepts (worldread.rs)
        return super::super::worldread::read_noun(rest).map(|e| match e {
            Ent::Desc { concept, count, qualities, of, .. } if given => Node::En(Ent::Desc { concept, count, qualities, of, given }),
            other => Node::En(other),
        });
    };
    // "apples", "some apples": more than one with no number said (docs/lingua.md 19.6)
    if plural && count.is_none() && !given && !matches!(lw[0].as_str(), "a" | "an") && super::super::adapt::from_legend(c).is_some_and(|e| super::super::adapt::is_plural_group(e, super::super::Det::Bare, None)) {
        qualities.extend(super::super::adapt::plural_quality());
    }
    // "this morning": the one morning that is now (as the adapter reads it)
    if lw[0] == "this" && count.is_none() && legend::get(c).is_some_and(|e| e.class == Class::Time) {
        count = Some(1);
    }
    Some(Node::En(Ent::Desc { concept: c, count, qualities, of: None, given }))
}

/// The complements of a clause's rest, as spans of the roles' words from `at`.
pub(super) fn comps_of(rest: &[String], at: usize, be: bool) -> Option<Vec<Comps>> {
    let lw: Vec<String> = rest.iter().map(|w| lower(w)).collect();
    let mut out = Vec::new();
    let mut k = 0;
    let np_end = |k: usize| -> Option<usize> {
        let t = lw.get(k)?.as_str();
        if PRONOUNS.contains(&t) {
            return Some(k + 1);
        }
        let numeric = lw[k].parse::<u32>().is_ok() || number_word(t).is_some();
        // "Did you hear that?": the word alone, with no thing after it
        if matches!(t, "this" | "that") && lw.get(k + 1).is_none_or(|n| PREPS.contains(&n.as_str()) || DAY_WORDS.contains(&n.as_str())) {
            return Some(k + 1);
        }
        let measure = |i: usize| lw.get(i).is_some_and(|w| MEASURES.contains(&w.as_str())) && lw.get(i + 1).is_some_and(|w| w == "of");
        if DETS.contains(&t) || POSS.contains(&t) || numeric {
            // "a loaf of bread": the measure and its ware are one group
            let mut j = if measure(k + 1) { k + 3 } else { k + 1 };
            while j < lw.len() && !PREPS.contains(&lw[j].as_str()) && !DETS.contains(&lw[j].as_str()) && !PRONOUNS.contains(&lw[j].as_str()) && !DAY_WORDS.contains(&lw[j].as_str()) {
                j += 1;
            }
            return (j > k + 1).then_some(j);
        }
        // a place named by capitalised words ("at Market Square") is one group
        let mut j = k + 1;
        while j < rest.len() && rest[j].chars().next().is_some_and(char::is_uppercase) {
            j += 1;
        }
        Some(if j > k + 1 && (place_name(&rest[k..j]) || full_name(&rest[k..j])) { j } else { k + 1 })
    };
    while k < lw.len() {
        let t = lw[k].as_str();
        if PREPS.contains(&t) {
            let e = np_end(k + 1)?;
            out.push(Comps::Pp(PREPS.iter().copied().find(|p| *p == t)?, at + k + 1..at + e));
            k = e;
        } else {
            let e = np_end(k)?;
            if be && adjective_concept(&lw[k]).is_some() && e == k + 1 && noun_concept(&rest[k..e]).is_none() {
                out.push(Comps::Adj(at + k..at + e));
            } else {
                out.push(Comps::Np(at + k..at + e));
            }
            k = e;
        }
    }
    Some(out)
}

/// The clause with a trailing frequency taken off ("often", "every day", "daily": the legend's `Often` or `Daily`) and a
/// "here" or "there" that stands before a word of day moved to the end, where the verb's patterns look for it.
pub(super) fn peel_tail(c: &Clause) -> (Clause, Option<&'static str>) {
    let mut after = c.after.clone();
    let lw: Vec<String> = after.iter().map(|w| lower(w)).collect();
    let n = lw.len();
    let mut freq = None;
    if lw.last().is_some_and(|w| w == "often") {
        after.pop();
        freq = Some("Often");
    } else if lw.last().is_some_and(|w| w == "daily") {
        after.pop();
        freq = Some("Daily");
    } else if n >= 2 && lw[n - 2] == "every" && lw[n - 1] == "day" {
        after.truncate(n - 2);
        freq = Some("Daily");
    }
    let lw: Vec<String> = after.iter().map(|w| lower(w)).collect();
    if let Some(i) = lw.iter().rposition(|w| w == "here" || w == "there") {
        if i + 1 < lw.len() && lw[i + 1..].iter().all(|w| DAY_WORDS.contains(&w.as_str())) {
            let w = after.remove(i);
            after.push(w);
        }
    }
    (Clause { after, ..c.clone() }, freq)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn group(words: &[&str]) -> Option<Node> {
        let words: Vec<String> = words.iter().map(|w| w.to_string()).collect();
        node_of_h(&words, &LanguageContext::everything(), &mut Vec::new(), &mut None)
    }

    #[test]
    fn a_count_that_fits_sixteen_bits_is_kept_and_one_above_is_refused() {
        assert_eq!(count_of(65_535), Ok(u16::MAX));
        assert_eq!(count_of(65_536), Err(CountOverflow));
        let kept = group(&["3", "bread"]);
        let Some(Node::En(Ent::Desc { count, .. })) = kept else { panic!("three bread is read: {kept:?}") };
        assert_eq!(count, Some(3));
        let top = group(&["65535", "bread"]);
        let Some(Node::En(Ent::Desc { count, .. })) = top else { panic!("65535 bread is read: {top:?}") };
        assert_eq!(count, Some(u16::MAX));
        // The old code read this as plain bread, a count lost without a word.
        assert_eq!(group(&["65536", "bread"]), None);
        assert_eq!(group(&["4000000000", "bread"]), None);
    }
}

#[cfg(test)]
mod count_tests {
    use super::*;

    #[test]
    fn a_count_that_does_not_fit_sixteen_bits_is_refused_and_never_narrowed() {
        assert_eq!(count_of(0), Ok(0));
        assert_eq!(count_of(65535), Ok(65535));
        assert_eq!(count_of(65536), Err(CountOverflow));
        assert_eq!(count_of(u32::MAX), Err(CountOverflow));
    }
}
