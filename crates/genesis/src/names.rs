//! Small syllable tables for the names of the locality, its places and its people.
use crate::rng::Rng;

const LOCALITY_STEMS: [&str; 20] = [
    "Ash", "Bren", "Cald", "Dun", "Elm", "Fen", "Gor", "Hol", "Ire", "Kes", "Lun", "Mor", "Nar", "Oth", "Pell",
    "Rav", "Sel", "Tam", "Vor", "Wyn",
];
const LOCALITY_ENDS: [&str; 10] = ["wick", "ford", "stead", "moor", "by", "haven", "combe", "wold", "mere", "ton"];

const FIRST_STARTS: [&str; 23] = [
    "Al", "Be", "Ca", "Da", "El", "Fa", "Ga", "He", "Il", "Jo", "Ka", "Le", "Ma", "No", "Or", "Pa", "Ri", "Sa",
    "To", "Ul", "Va", "Wi", "Yo",
];
const FIRST_ENDS: [&str; 12] = ["ra", "n", "la", "ric", "s", "dre", "na", "mon", "ta", "vin", "d", "lin"];

const FAMILY_STEMS: [&str; 20] = [
    "Harl", "Brant", "Cord", "Dray", "Fenn", "Garr", "Hask", "Jorl", "Kell", "Lorn", "Marl", "Nesk", "Pask",
    "Quill", "Rusk", "Sarn", "Tarn", "Venn", "Wold", "Yarr",
];
const FAMILY_ENDS: [&str; 5] = ["", "", "er", "ham", "ley"];

const TAVERN_ADJECTIVES: [&str; 6] = ["Ember", "Pale", "Crooked", "Mossy", "Quiet", "Copper"];
const TAVERN_NOUNS: [&str; 6] = ["Cup", "Lantern", "Hound", "Kettle", "Barrel", "Plow"];

const POWER_STEMS: [&str; 6] = ["Ael", "Oru", "Tha", "Ish", "Mer", "Vael"];
const POWER_ENDS: [&str; 4] = ["a", "on", "is", "ur"];

const LEGEND_ADJECTIVES: [&str; 8] = ["Hollow", "Silver", "Drowned", "Last", "Burning", "Sleeping", "Broken", "Ashen"];
const LEGEND_NOUNS: [&str; 8] = ["Crown", "Bell", "Road", "Star", "Gate", "Oath", "Tide", "Harvest"];

/// How many different first names the tables give.
pub const FIRST_COUNT: u32 = (FIRST_STARTS.len() * FIRST_ENDS.len()) as u32;

/// The name of the locality.
pub fn locality(rng: &mut Rng) -> String {
    format!("{}{}", rng.pick(&LOCALITY_STEMS), rng.pick(&LOCALITY_ENDS))
}

/// A family name.
pub fn family(rng: &mut Rng) -> String {
    format!("{}{}", rng.pick(&FAMILY_STEMS), rng.pick(&FAMILY_ENDS))
}

/// The first name with a given number below `FIRST_COUNT`.
pub fn first_name_at(k: u32) -> String {
    let ends = FIRST_ENDS.len() as u32;
    format!("{}{}", FIRST_STARTS[(k / ends) as usize], FIRST_ENDS[(k % ends) as usize])
}

/// The name of the tavern.
pub fn tavern(rng: &mut Rng) -> String {
    format!("The {} {}", rng.pick(&TAVERN_ADJECTIVES), rng.pick(&TAVERN_NOUNS))
}

/// The title of an old story.
pub fn legend(rng: &mut Rng) -> String {
    format!("The {} {}", rng.pick(&LEGEND_ADJECTIVES), rng.pick(&LEGEND_NOUNS))
}

/// The name of the store.
pub fn store(rng: &mut Rng) -> String {
    format!("{} Goods", family(rng))
}

/// The name of the shrine.
pub fn shrine(rng: &mut Rng) -> String {
    format!("Shrine of {}{}", rng.pick(&POWER_STEMS), rng.pick(&POWER_ENDS))
}
