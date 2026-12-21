//! What can be seen of a person who has no name for the player: their build,
//! age, hair and the colour they wear, from the same description their figure
//! is drawn from. The label is the one the menus, the journal and the people
//! section all use, so two strangers can be told apart by it.

use world::Look;

/// Hair colours, in the order of the palette's hair row.
const HAIR: [&str; 8] = ["black-haired", "dark-haired", "brown-haired", "chestnut-haired", "fair-haired", "red-haired", "grey-haired", "white-haired"];
/// Cloth colours, in the order of the palette's cloth row.
const CLOTH: [&str; 8] = ["red", "orange", "yellow", "green", "teal", "blue", "purple", "pink"];

/// The word for a build, or none for a middling one.
fn build(b: u8) -> Option<&'static str> {
    match b {
        0 => Some("slight"),
        2 => Some("broad"),
        _ => None,
    }
}

/// The word for an age band, or none for the middle years of a life.
fn age_band(age: u8) -> Option<&'static str> {
    match age {
        ..=24 => Some("young"),
        25..=39 => None,
        40..=54 => Some("middle-aged"),
        _ => Some("old"),
    }
}

/// The word for the hair, or none when a hood or cap hides it.
fn hair(look: Look) -> Option<&'static str> {
    match look.hair_style {
        3 => None,
        2 => Some("balding"),
        _ => Some(HAIR[look.hair as usize % 8]),
    }
}

/// What a passer-by can say of a person they do not know: for example "a
/// grey-haired stranger in purple" or "a slight young smith in blue". The
/// trade stands in for "stranger" once it has been seen at work.
pub fn describe(look: Look, age: u8, trade: Option<&str>) -> String {
    let mut words: Vec<&str> = [build(look.build), age_band(age), hair(look)].into_iter().flatten().collect();
    words.push(trade.unwrap_or("stranger"));
    let clothes = CLOTH[look.cloth as usize % 8];
    format!("{} {} in {clothes}", lingua::tongues::english().article(words[0]), words.join(" "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_grey_haired_stranger_in_purple() {
        let look = Look { skin: 1, hair: 6, hair_style: 0, cloth: 6, build: 1 };
        assert_eq!(describe(look, 30, None), "a grey-haired stranger in purple");
        assert_eq!(describe(Look { build: 0, ..look }, 60, Some("smith")), "a slight old grey-haired smith in purple");
        assert_eq!(describe(Look { hair_style: 3, ..look }, 30, None), "a stranger in purple");
    }

    /// Writes the article of every word the label can start with to the file named by `FORMS_DUMP`; the proof that a
    /// change of the article rule moves only the labels it should.
    #[test]
    #[ignore]
    fn dump_forms() {
        let mut words: Vec<String> = HAIR.iter().chain(CLOTH.iter()).map(|w| w.to_string()).collect();
        words.extend(["slight", "broad", "young", "middle-aged", "old", "balding", "stranger"].map(String::from));
        words.extend(world::social::trades().iter().map(|t| t.to_string()));
        words.sort();
        words.dedup();
        let lines: Vec<String> = words.iter().map(|w| format!("noun\t{w}\tarticle\t{}", lingua::tongues::english().article(w))).collect();
        std::fs::write(std::env::var("FORMS_DUMP").expect("FORMS_DUMP names the file"), lines.join("\n") + "\n").expect("write the dump");
    }

    #[test]
    fn looks_that_differ_read_differently() {
        let a = Look { skin: 0, hair: 1, hair_style: 0, cloth: 2, build: 1 };
        assert_ne!(describe(a, 30, None), describe(Look { cloth: 3, ..a }, 30, None));
        assert_ne!(describe(a, 30, None), describe(Look { hair: 5, ..a }, 30, None));
        assert_ne!(describe(a, 30, None), describe(a, 70, None));
    }
}
