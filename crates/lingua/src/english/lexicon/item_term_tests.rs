use super::{entry, lookup, noun_word};
use crate::concepts::Concept;

#[test]
fn wheat_flour_and_grain_are_separate_mass_nouns() {
    for (word, concept) in [
        ("wheat", Concept::Wheat),
        ("flour", Concept::Flour),
        ("grain", Concept::Grain),
    ] {
        assert_eq!(lookup(word).noun, Some((concept, false)), "{word}");
        assert!(entry(concept).mass, "{word} is a mass noun");
        assert_eq!(noun_word(concept, false), word);
        assert_eq!(noun_word(concept, true), word);
        assert_eq!(lookup(&format!("{word}s")).noun, None, "no plural form for {word}");
    }
    assert_ne!(lookup("wheat").noun, lookup("flour").noun);
    assert_ne!(lookup("wheat").noun, lookup("grain").noun);
    assert_ne!(lookup("flour").noun, lookup("grain").noun);
}
