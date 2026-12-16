//! The English noun group and the pronoun chosen from the context (docs/lingua.md section 8.1,
//! packet 4L4). Word forms come from [`super::morph`]; the groups themselves are the plan's
//! [`super::plan::NounGroup`]. A relative clause is not written here (packet 4L8).
//!
//! The order of a noun group: determiner, quantity, adjectives, head, then "of" and its noun
//! group. A quantity makes the head plural unless it is 1; a quantity writes the number as a word
//! up to twelve and as digits above.
//!
//! Sex is `Some(true)` for a man ("he") and `Some(false)` for a woman ("she"). A third person of
//! unknown sex is "they", which takes the plural form of the pronoun and of the verb.

use super::irregular::UNCOUNTABLE;
use super::morph::{noun_form, NForm};
use super::plan::{Case, Det, NounGroup, NounHead, Number, Person, Pronoun};

/// The words of a noun group, in order: "the two old axes of the smith", "her bread", "some water".
/// A name takes no determiner, adjective or quantity; a pronoun is its one word. The "of" phrase
/// follows the head as "of" and the words of its own noun group.
pub fn noun_words(n: &NounGroup) -> Vec<String> {
    let mut out = Vec::new();
    match &n.head {
        NounHead::Pronoun(p) => out.push(pronoun_word(p).to_string()),
        NounHead::Name(name) => out.push(name.clone()),
        NounHead::Noun(lemma) => noun_phrase(n, lemma, &mut out),
    }
    if let Some(of) = n.of.as_deref() {
        out.push("of".to_string());
        out.extend(noun_words(of));
    }
    out
}

/// The determiner, quantity, adjectives and head of a noun with a noun head.
fn noun_phrase(n: &NounGroup, lemma: &str, out: &mut Vec<String>) {
    // A mass noun has no plural and no "a"; it is always said with "some" where the rule asks for "a".
    let mass = UNCOUNTABLE.contains(&lemma);
    let plural = !mass
        && match n.quantity {
            Some(q) => q != 1,
            None => n.number == Number::Plural,
        };
    let head = noun_form(lemma, if plural { NForm::Plural } else { NForm::Singular });
    let next: &str = n.adjectives.first().copied().unwrap_or(&head);
    if let Some(d) = determiner(&n.det, n.quantity.is_some(), plural || mass, next) {
        out.push(d);
    }
    if let Some(q) = n.quantity {
        out.push(number_word(q));
    }
    out.extend(n.adjectives.iter().map(|a| a.to_string()));
    out.push(head);
}

/// The determiner's word, or none. `Det::A` becomes "a" or "an" by the next word for one countable
/// singular; with a quantity the number takes its place, and for a plural or a mass noun it becomes
/// "some", never "a". The possessive of a third person is "their": the determiner does not carry
/// the owner's sex or number.
fn determiner(det: &Det, counted: bool, plural_or_mass: bool, next: &str) -> Option<String> {
    let word = match det {
        Det::None => return None,
        Det::A if counted => return None,
        Det::A if plural_or_mass => "some",
        Det::A => article_a(next),
        Det::The => "the",
        Det::This => "this",
        Det::That => "that",
        Det::These => "these",
        Det::Those => "those",
        Det::Some => "some",
        Det::Any => "any",
        Det::No => "no",
        Det::Every => "every",
        Det::Each => "each",
        Det::Possessive(owner) => pronoun_word(&Pronoun { case: Case::Possessive, ..owner.clone() }),
        Det::Genitive(name) => return Some(format!("{name}'s")),
    };
    Some(word.to_string())
}

/// A quantity as a word up to twelve, as digits above.
fn number_word(q: u32) -> String {
    const WORDS: [&str; 13] = [
        "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve",
    ];
    match usize::try_from(q).ok().and_then(|i| WORDS.get(i)) {
        Some(w) => (*w).to_string(),
        None => q.to_string(),
    }
}

/// The pronoun's word: I me my myself, you you your yourself, he him his himself, she her her herself,
/// it it its itself, we us our ourselves, they them their themselves. The plural second person is
/// "you" with "yourselves"; a third person with no sex is "it" (a thing), never a person.
pub fn pronoun_word(p: &Pronoun) -> &'static str {
    let [subject, object, possessive, reflexive] = pronoun_forms(p);
    match p.case {
        Case::Subject => subject,
        Case::Object => object,
        Case::Possessive => possessive,
        Case::Reflexive => reflexive,
    }
}

/// The four forms of a pronoun: subject, object, possessive, reflexive.
fn pronoun_forms(p: &Pronoun) -> [&'static str; 4] {
    match (&p.person, &p.number) {
        (Person::First, Number::Singular) => ["I", "me", "my", "myself"],
        (Person::First, Number::Plural) => ["we", "us", "our", "ourselves"],
        (Person::Second, Number::Singular) => ["you", "you", "your", "yourself"],
        (Person::Second, Number::Plural) => ["you", "you", "your", "yourselves"],
        (Person::Third, Number::Plural) => ["they", "them", "their", "themselves"],
        (Person::Third, Number::Singular) => match p.sex {
            Some(true) => ["he", "him", "his", "himself"],
            Some(false) => ["she", "her", "her", "herself"],
            None => ["it", "it", "its", "itself"],
        },
    }
}

/// The pronoun for a referent from the context: the speaker is First (also when addressed), the
/// addressee Second, anyone else Third with its sex if known. A third person of unknown sex is
/// "they": the returned pronoun has the plural number, so that the verb agrees with it, and no sex.
/// Plural by number; the case is as asked.
pub fn choose_pronoun(
    is_speaker: bool,
    is_addressee: bool,
    sex: Option<bool>,
    number: Number,
    case: Case,
) -> Pronoun {
    let person = if is_speaker {
        Person::First
    } else if is_addressee {
        Person::Second
    } else {
        Person::Third
    };
    let (number, sex) = match (person.clone(), number, sex) {
        (Person::Third, Number::Singular, Some(s)) => (Number::Singular, Some(s)),
        (Person::Third, Number::Singular, None) => (Number::Plural, None),
        (Person::Third, Number::Plural, _) => (Number::Plural, None),
        (_, number, _) => (number, None),
    };
    Pronoun { person, number, case, sex }
}

/// "a" or "an" before the next word, by its sound: "an hour", "a unit", "an apple", "a European".
/// The spelling decides except for a short list: words in "one", "eu", "uni" and "use" and their
/// like begin with a consonant sound; "hour", "honest", "honour" and "heir" with a silent "h".
pub fn article_a(next: &str) -> &'static str {
    const CONSONANT_SOUND: [&str; 12] = ["one", "once", "eu", "ewe", "uni", "use", "usu", "uti", "ura", "uri", "uro", "ure"];
    const SILENT_H: [&str; 5] = ["hour", "honest", "honour", "honor", "heir"];
    let w = next.trim().to_lowercase();
    if CONSONANT_SOUND.iter().any(|p| w.starts_with(p)) {
        "a"
    } else if SILENT_H.iter().any(|p| w.starts_with(p)) || w.starts_with(['a', 'e', 'i', 'o', 'u']) {
        "an"
    } else {
        "a"
    }
}
