//! A bare quantity fragment: "Five bags.", "5 loaves.", "Five bags of flour.", "Some flour.", "The bread.".
//!
//! The sentence reader gives such a line no reading (it has no verb and no price), so the listener of a
//! turn asks this function instead. It reads the words alone: no context, no world, no decision.

use super::lexicon as lex;
use super::Concept;
use crate::concepts::is_unit;
pub use crate::turn_parts::BareQuantity;

fn noun(w: &str) -> Option<Concept> {
    super::general::after(lex::lookup(w), w).noun.map(|(c, _)| c)
}

/// Whether a line speaks of coins by name: "I will give you five coins." puts a sum, "Make it five." may count goods.
pub fn names_coins(line: &str) -> bool {
    line.to_lowercase().split(|c: char| !c.is_alphanumeric()).any(|w| noun(w) == Some(Concept::Coin))
}

/// Reads a line that is only "[count|some|the|a] [unit] [of] [good]". `None` for any other line,
/// including one with a verb and the empty line.
pub fn bare_quantity(line: &str) -> Option<BareQuantity> {
    let lower = line.trim().trim_end_matches(['.', '!', '?', ' ']).to_lowercase();
    let words: Vec<&str> = lower.split_whitespace().collect();
    let (head, rest) = words.split_first()?;
    let mut led = true;
    let (qty, rest) = if let Some(n) = lex::number_word(head).or_else(|| head.parse::<u32>().ok()) {
        (Some(n), rest)
    } else if matches!(*head, "a" | "an") {
        (Some(1), rest)
    } else if matches!(*head, "some" | "the") {
        (None, rest)
    } else {
        led = false;
        (None, words.as_slice())
    };
    let (unit, good) = match rest {
        [] => (None, None),
        [x] => {
            let c = noun(x)?;
            if is_unit(c) { (Some(c), None) } else { (None, Some(c)) }
        }
        // "a cup of your ale": whose good it is does not change what is counted
        [x, "of", y] | [x, "of", "the" | "your", y] => {
            let u = noun(x).filter(|c| is_unit(*c))?;
            (Some(u), Some(noun(y).filter(|c| !is_unit(*c))?))
        }
        _ => return None,
    };
    if qty.is_none() && unit.is_none() && good.is_none() {
        return None;
    }
    // "the" or "some" alone, or a bare noun with neither a count nor a determiner, give nothing to bind
    if (rest.is_empty() && qty.is_none()) || (!led && qty.is_none()) {
        return None;
    }
    Some(BareQuantity { qty, unit, good })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_count_alone() {
        assert_eq!(bare_quantity("Five."), Some(BareQuantity { qty: Some(5), unit: None, good: None }));
        assert_eq!(bare_quantity("12"), Some(BareQuantity { qty: Some(12), unit: None, good: None }));
    }

    #[test]
    fn a_count_of_containers() {
        let q = bare_quantity("Five bags.").unwrap();
        assert_eq!((q.qty, q.unit, q.good), (Some(5), Some(Concept::Bag), None));
        let q = bare_quantity("a basket").unwrap();
        assert_eq!((q.qty, q.unit, q.good), (Some(1), Some(Concept::Basket), None));
        assert_eq!(bare_quantity("3 cups!").unwrap().qty, Some(3));
    }

    #[test]
    fn a_count_of_a_good() {
        let q = bare_quantity("Five loaves.").unwrap();
        assert_eq!((q.qty, q.unit, q.good), (Some(5), None, Some(Concept::Bread)));
        let q = bare_quantity("Five bags of flour.").unwrap();
        assert_eq!((q.qty, q.unit, q.good), (Some(5), Some(Concept::Bag), Some(Concept::Flour)));
    }

    #[test]
    fn a_count_of_the_listeners_good() {
        for line in ["A bag of your flour.", "A bag of the flour."] {
            let q = bare_quantity(line).unwrap();
            assert_eq!((q.qty, q.unit, q.good), (Some(1), Some(Concept::Bag), Some(Concept::Flour)), "{line}");
        }
    }

    #[test]
    fn some_and_the_give_a_good_and_no_count() {
        let q = bare_quantity("Some flour.").unwrap();
        assert_eq!((q.qty, q.unit, q.good), (None, None, Some(Concept::Flour)));
        let q = bare_quantity("The bread.").unwrap();
        assert_eq!((q.qty, q.unit, q.good), (None, None, Some(Concept::Bread)));
    }

    #[test]
    fn anything_else_is_no_quantity() {
        for line in ["", ".", "Some.", "The.", "Flour.", "I want five bags.", "Five bags of bags.", "Five bags of.", "Five red bags.", "Hello there."] {
            assert_eq!(bare_quantity(line), None, "{line:?}");
        }
    }
}
