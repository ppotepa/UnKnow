//! A word the player taught (packet Z11, step 5, switch `learning`): "What is a crossbow?" of a word that was said to be a
//! kind of a known thing is answered with what was told, and by whom; a word nobody taught is left to the clarification
//! that asks what it is. The data is the resident's `Repertoire` (`tr.learnt` in the trade, the repertoire of the speech
//! layer where the line is read, since the answer needs the words of the line and the reader keeps only their meaning).
//!
//! What a word is told to be is testimony, attributed to who said it (B06C, B07A): the answer says "told", names the teacher
//! the listener is when they are one, and states the kind and nothing else. An alias introduces no item, no price, no person,
//! no recipe and no transaction: the answer never says the resident has, sells, makes or will give anything of that kind. A word
//! whose senses are in dispute is not told at all, for the resident does not know which it is.
use kernel::PersonId;

use crate::basis::Basis;
use crate::repertoire::Repertoire;

/// The word a line asks about: "What is a crossbow?".
pub(crate) fn asks(line: &str) -> Option<String> {
    lingua::english::learn::asked_noun(line)
}

/// "You told me a crossbow is a kind of bow." for a word taught to this resident, with the ground of the answer: the one who
/// told it. Told by another, "I was told ...". None for a word nobody taught, for a word whose senses are in dispute, and for a
/// kind that has no plain one-word name here (nothing is made up).
pub(crate) fn reply(rep: &Repertoire, speaker: PersonId, word: &str) -> Option<(String, Basis)> {
    let coined = rep.coined_of(crate::repertoire::word_key(&crate::repertoire::normal_name(word).ok()?))?;
    if coined.disputed() {
        return None;
    }
    let kind = noun_of(coined.parent)?;
    let article = |w: &str| if w.starts_with(['a', 'e', 'i', 'o', 'u']) { "an" } else { "a" };
    let by_listener = coined.teachers.contains(&speaker.0);
    let lead = if by_listener { "You told me" } else { "I was told" };
    let said = format!("{lead} {} {} is a kind of {kind}.", article(&coined.text), coined.text);
    Some((said, Basis::Told(PersonId(if by_listener { speaker.0 } else { coined.from }))))
}

/// The singular noun the language has for a concept: the lemma of its noun entry in the dictionary the realizer reads, none
/// for a concept that has no noun (then nothing is said that the lexicon does not hold).
fn noun_of(concept: lingua::concepts::Concept) -> Option<&'static str> {
    use lingua::english::{entry::ENTRIES, morph::Cat};
    let mcl = concept.mcl();
    ENTRIES.iter().find(|e| e.cat == Cat::Noun && e.concept == Some(mcl)).map(|e| e.lemma)
}
