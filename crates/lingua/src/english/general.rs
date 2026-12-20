//! General vocabulary (packet 5L7): about 3,000 lemmas with a part of speech, a class, the
//! nearest concept of the legend (`docs/mcl-legend.tsv`) and, for an irregular word, its forms as
//! 3L7 writes them (past and participle for a verb, plural for a noun, comparative and superlative
//! for an adjective).
//!
//! The reader looks a word up here after its own lexicon ([`super::lexicon`]), through [`after`],
//! and only for a word that lexicon does not know at all. A word known only by its class therefore
//! never breaks a reading: a noun or verb of the table takes its legend concept where the reader's
//! 115 concepts have a word for it, and otherwise the concept of its class. Adjectives and adverbs
//! are written and checked here; the reader does not take them yet (its quality path is in
//! `lexicon.rs`, outside this packet).
//!
//! The words are written class by class from the writer's own knowledge, with no outside list. A
//! lemma is written once: not in `lexicon.rs`, not among the 3L7 entries of `entry.rs`, except the
//! four harm verbs the packet names ([`EXEMPT`]), which the reader needs and 3L7 holds without a
//! reader concept.

use super::adapt::from_legend;
use super::lexicon::{self as lex, Form, Hit};
use super::morph::{self, AForm, Cat, Features, NForm, VForm};
use super::Concept as EConcept;
use crate::mcl::legend;

/// One class of words: a part of speech, the legend concept its words take by default, the
/// English concept the reader takes when a word's own legend concept has no English word, and
/// its words.
pub struct Class {
    /// The class's name for the reader of the table; the tests report it.
    #[allow(dead_code)]
    pub name: &'static str,
    pub cat: Cat,
    /// The legend concept of a word of the class with no nearer one (`docs/mcl-legend.tsv`).
    pub concept: &'static str,
    /// The concept the reader takes for a noun or verb of the class whose legend concept has no
    /// English word. `None` for adjectives and adverbs.
    pub reading: Option<EConcept>,
    /// Words that take the class's concept and whose forms follow the rules of `morph`.
    pub plain: &'static [&'static str],
    /// Words with a concept of their own (`""` for the class's) and their irregular forms: past
    /// and participle for a verb, the plurals for a noun (the lemma itself for a mass noun), the
    /// comparative and superlative for an adjective; none for a word that is regular.
    pub own: &'static [(&'static str, &'static str, &'static [&'static str])],
}

#[cfg(test)]
/// The harm verbs the packet names. 3L7 holds them in `entry.rs`, but the reader reads only
/// `lexicon.rs` and this table, so they are written here with their reader concepts.
/// Words written here and in the entries alike: the harm verbs, and `wish`, which the composer of `Op::Wishes` needs (6L1).
const EXEMPT: [&str; 5] = ["steal", "attack", "hit", "rob", "wish"];

mod verbs_a;
mod verbs_b;
mod nouns_a;
mod nouns_b;
mod nouns_c;
mod words_d;
mod words_e;

/// The table, class by class.
pub const CLASSES: &[Class] = &[
    verbs_a::MOTION_VERB,
    verbs_a::TRANSFER_VERB,
    verbs_a::TAKING_VERB,
    verbs_a::THEFT_VERB,
    verbs_a::ATTACK_VERB,
    verbs_a::KILLING_VERB,
    verbs_a::DAMAGE_VERB,
    verbs_a::FRIGHTENING_VERB,
    verbs_a::INSULTING_VERB,
    verbs_a::QUARRELLING_VERB,
    verbs_a::SPEAKING_VERB,
    verbs_a::TELLING_VERB,
    verbs_a::ASKING_VERB,
    verbs_a::PERCEPTION_VERB,
    verbs_a::LEARNING_VERB,
    verbs_a::KNOWING_VERB,
    verbs_a::REMEMBERING_VERB,
    verbs_a::BELIEVING_VERB,
    verbs_a::FEELING_VERB,
    verbs_a::WANTING_VERB,
    verbs_a::EATING_VERB,
    verbs_a::SLEEPING_VERB,
    verbs_a::MAKING_VERB,
    verbs_a::CUTTING_VERB,
    verbs_a::BUILDING_VERB,
    verbs_a::FARMING_VERB,
    verbs_a::SELLING_VERB,
    verbs_a::BUYING_VERB,
    verbs_b::PAYING_VERB,
    verbs_b::PRICING_VERB,
    verbs_b::LENDING_VERB,
    verbs_b::POSSESSING_VERB,
    verbs_b::STORING_VERB,
    verbs_b::STAYING_VERB,
    verbs_b::LIVING_VERB,
    verbs_b::MEETING_VERB,
    verbs_b::LEAVING_VERB,
    verbs_b::ARRIVING_VERB,
    verbs_b::AIDING_VERB,
    verbs_b::SUPPORTING_VERB,
    verbs_b::HEATING_VERB,
    verbs_b::CLEANING_VERB,
    verbs_b::CLOTHING_VERB,
    verbs_b::WRITING_VERB,
    verbs_b::HONOURING_VERB,
    verbs_b::PROMISING_VERB,
    verbs_b::REFUSING_VERB,
    verbs_b::CONCEALING_VERB,
    verbs_b::SEARCHING_VERB,
    verbs_b::EXAMINING_VERB,
    verbs_b::FINDING_VERB,
    verbs_b::HUNTING_VERB,
    verbs_b::PLAYING_VERB,
    verbs_b::VEHICLE_VERB,
    verbs_b::CHANGING_VERB,
    verbs_b::BODY_VERB,
    verbs_b::HAND_VERB,
    verbs_b::WEATHER_VERB,
    verbs_b::HAPPENING_VERB,
    nouns_a::TRADE_NOUN,
    nouns_a::FAMILY_PERSON_NOUN,
    nouns_a::LANDFORM_NOUN,
    nouns_a::BUILT_PLACE_NOUN,
    nouns_a::FOOD_NOUN,
    nouns_a::MEAT_NOUN,
    nouns_a::DRINK_NOUN,
    nouns_a::TOOL_NOUN,
    nouns_a::WEAPON_NOUN,
    nouns_a::CLOTHING_NOUN,
    nouns_a::CLOTH_NOUN,
    nouns_a::METAL_AND_MINERAL_NOUN,
    nouns_a::CONTAINER_NOUN,
    nouns_a::FURNITURE_NOUN,
    nouns_b::PREDATOR_NOUN,
    nouns_b::DEER_NOUN,
    nouns_b::FARM_STOCK_NOUN,
    nouns_b::BIRD_NOUN,
    nouns_b::FISH_AND_SHELLFISH_NOUN,
    nouns_b::INSECT_NOUN,
    nouns_b::REPTILE_NOUN,
    nouns_b::TREE_NOUN,
    nouns_b::SHRUB_NOUN,
    nouns_b::FLOWER_NOUN,
    nouns_b::GRASS_AND_GRAIN_NOUN,
    nouns_b::WOOD_NOUN,
    nouns_b::WEATHER_NOUN,
    nouns_b::RAIN_NOUN,
    nouns_b::WATER_NOUN,
    nouns_b::RIVER_NOUN,
    nouns_b::MONTH_NOUN,
    nouns_b::PART_OF_THE_DAY_NOUN,
    nouns_b::FEELING_NOUN,
    nouns_b::BODY_NOUN,
    nouns_b::ILLNESS_NOUN,
    nouns_b::TROUBLE_NOUN,
    nouns_b::DANGER_NOUN,
    nouns_b::MISTAKE_NOUN,
    nouns_b::NEWS_NOUN,
    nouns_b::LETTER_NOUN,
    nouns_b::PAPER_NOUN,
    nouns_b::BOOK_NOUN,
    nouns_b::WRITING_TOOL_NOUN,
    nouns_b::MONEY_NOUN,
    nouns_c::LAW_AND_OFFICE_NOUN,
    nouns_c::RELIGION_NOUN,
    nouns_c::ART_AND_TOY_NOUN,
    nouns_c::TRANSPORT_NOUN,
    nouns_c::QUANTITY_NOUN,
    nouns_c::DIRECTION_AND_PART_NOUN,
    nouns_c::ABSTRACT_NOUN,
    nouns_c::BUILDING_PART_NOUN,
    nouns_c::HOUSEHOLD_NOUN,
    nouns_c::OCCUPATION_NOUN,
    words_d::IRREGULAR_VERB,
    words_d::SIZE_ADJECTIVE,
    words_d::SHAPE_ADJECTIVE,
    words_d::COLOUR_ADJECTIVE,
    words_d::TASTE_ADJECTIVE,
    words_d::TEMPERATURE_ADJECTIVE,
    words_d::SOUND_ADJECTIVE,
    words_d::TOUCH_AND_SMELL_ADJECTIVE,
    words_d::AGE_ADJECTIVE,
    words_d::SPEED_ADJECTIVE,
    words_d::STRENGTH_ADJECTIVE,
    words_d::KIND_CHARACTER_ADJECTIVE,
    words_d::HARD_CHARACTER_ADJECTIVE,
    words_d::MOOD_ADJECTIVE,
    words_d::HEALTH_ADJECTIVE,
    words_d::MONEY_ADJECTIVE,
    words_d::DISTANCE_ADJECTIVE,
    words_d::TIME_ADJECTIVE,
    words_d::TRUTH_ADJECTIVE,
    words_d::USEFULNESS_ADJECTIVE,
    words_d::APPEARANCE_ADJECTIVE,
    words_d::STATE_ADJECTIVE,
    words_d::DANGER_ADJECTIVE,
    words_e::JEWEL_NOUN,
    words_e::FREQUENCY_ADVERB,
    words_e::TIME_ADVERB,
    words_e::DEGREE_ADVERB,
    words_e::LINKING_ADVERB,
    words_e::PLACE_ADVERB,
    words_e::MANNER_ADVERB,
];

/// The spellings of a word with their features. An irregular form is one of the word's own list;
/// the rest follow the rules of [`morph`].
fn spellings(cat: Cat, lemma: &str, irr: &[&str]) -> Vec<(String, Features)> {
    let mut out = vec![(lemma.to_string(), Features::Other)];
    match cat {
        Cat::Verb => {
            out[0].1 = Features::Verb(VForm::Base);
            out.push((morph::verb_form(lemma, VForm::Third), Features::Verb(VForm::Third)));
            let past = irr.first().map_or_else(|| morph::verb_form(lemma, VForm::Past), |s| s.to_string());
            let part = irr.get(1).or(irr.first()).map_or_else(|| morph::verb_form(lemma, VForm::Participle), |s| s.to_string());
            out.push((past, Features::Verb(VForm::Past)));
            out.push((part, Features::Verb(VForm::Participle)));
            out.push((morph::verb_form(lemma, VForm::Ing), Features::Verb(VForm::Ing)));
            for v in irr.iter().skip(2) {
                out.push((v.to_string(), Features::Verb(VForm::Past)));
            }
        }
        Cat::Noun => {
            out[0].1 = Features::Noun(NForm::Singular);
            if irr.is_empty() {
                out.push((morph::noun_form(lemma, NForm::Plural), Features::Noun(NForm::Plural)));
            }
            for p in irr {
                out.push((p.to_string(), Features::Noun(NForm::Plural)));
            }
        }
        Cat::Adj => {
            out[0].1 = Features::Adj(AForm::Plain);
            if irr.is_empty() {
                for f in [AForm::Comparative, AForm::Superlative] {
                    if let Some(s) = morph::adj_form(lemma, f) {
                        out.push((s, Features::Adj(f)));
                    }
                }
            }
            for (i, s) in irr.iter().enumerate() {
                let f = if i == 0 { AForm::Comparative } else { AForm::Superlative };
                out.push((s.to_string(), Features::Adj(f)));
            }
        }
        Cat::Adv => {}
    }
    out
}

/// Every word of a class: the plain ones with the class's concept, then the others.
fn words(c: &Class) -> impl Iterator<Item = (&'static str, &'static str, &'static [&'static str])> + '_ {
    c.plain.iter().map(|w| (*w, "", &[][..])).chain(c.own.iter().copied())
}

/// The legend name a word stands for: its own, else its class's.
fn legend_name(c: &Class, own: &'static str) -> &'static str {
    if own.is_empty() {
        c.concept
    } else {
        own
    }
}

/// Keep the specific dictionary concept when checking a proposed noun definition.
pub(super) fn noun_concept(word: &str) -> Option<crate::mcl::Concept> {
    CLASSES.iter().filter(|c| c.cat == Cat::Noun).find_map(|c| {
        let (_, own, _) = words(c).find(|(lemma, _, _)| *lemma == word)?;
        legend::concept(legend_name(c, own))
    })
}

/// The reader's concept of a noun or verb: the English concept of its legend concept, else the
/// class's reading.
fn reading(c: &Class, own: &'static str) -> Option<EConcept> {
    legend::concept(legend_name(c, own)).and_then(from_legend).or(c.reading)
}

/// Whether a spelling can be a form of a word, by the same cheap test `morph::analyse` uses: the
/// start of a rule form is the start of the lemma, and an irregular form is listed.
fn could_be(lemma: &str, irr: &[&str], word: &str) -> bool {
    let keep = lemma.len().saturating_sub(2);
    word.get(..keep) == lemma.get(..keep) || irr.contains(&word)
}

/// The reader's own reading of a spelling in this table: the noun or verb it can be.
fn table_hit(word: &str) -> Hit {
    let mut out = Hit::default();
    for c in CLASSES.iter().filter(|c| matches!(c.cat, Cat::Noun | Cat::Verb)) {
        for (lemma, own, irr) in words(c) {
            if !could_be(lemma, irr, word) {
                continue;
            }
            let Some(r) = reading(c, own) else { continue };
            for (form, f) in spellings(c.cat, lemma, irr) {
                if form != word {
                    continue;
                }
                match f {
                    Features::Noun(n) if out.noun.is_none() => out.noun = Some((r, n == NForm::Plural)),
                    // A participle that is not also a past form ("stolen") is not offered to the reader:
                    // the reader's clause for "was" + participle fails on it, where an unknown word read.
                    Features::Verb(v) if v != VForm::Participle && out.verb.is_none() => {
                        let f = match v {
                            VForm::Base => Form::Base,
                            VForm::Third => Form::Third,
                            VForm::Past | VForm::Participle => Form::Past,
                            VForm::Ing => Form::Ing,
                        };
                        out.verb = Some((r, f));
                    }
                    _ => {}
                }
            }
        }
    }
    out
}

/// The reader's lookup: its own lexicon first; this table only for a word the lexicon does not
/// know at all (a word it knows as one part of speech is not given a second one here, which would
/// change how the reader parses it: "cost" is a verb of the lexicon, not a noun as well).
pub(super) fn after(hit: Hit, word: &str) -> Hit {
    // A quality of the lexicon is read as a quality (an unknown word placed where a quality goes),
    // so the table never takes it: "cool" stays a quality, as before.
    if hit.noun.is_some() || hit.verb.is_some() || lex::quality_word(word).is_some() {
        return hit;
    }
    table_hit(word)
}

#[cfg(test)]
mod tests;
