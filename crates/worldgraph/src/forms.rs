//! The regular forms of English nouns and verbs. What no rule gives is written in the words files.
//! Like `source.rs`, this file uses no other module of the crate: the build script reads it too.

fn vowel(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u')
}

/// Ends in a consonant and `y`: "carry", "pony"; not "pray", "donkey".
fn consonant_y(w: &str) -> bool {
    let mut c = w.chars().rev();
    c.next() == Some('y') && c.next().is_some_and(|p| !vowel(p))
}

fn hisses(w: &str) -> bool {
    w.ends_with('s') || w.ends_with('x') || w.ends_with('z') || w.ends_with("ch") || w.ends_with("sh")
}

fn doubled(w: &str) -> String {
    match w.chars().last() {
        Some(c) => format!("{w}{c}"),
        None => String::new(),
    }
}

/// The regular plural of a noun: wolves and mice are written in the file, not made here.
pub fn plural(w: &str) -> String {
    if hisses(w) {
        format!("{w}es")
    } else if consonant_y(w) {
        format!("{}ies", &w[..w.len() - 1])
    } else {
        format!("{w}s")
    }
}

/// A verb with he, she or it: bakes, goes, carries, washes.
pub fn third(w: &str) -> String {
    if hisses(w) || w.ends_with('o') {
        format!("{w}es")
    } else if consonant_y(w) {
        format!("{}ies", &w[..w.len() - 1])
    } else {
        format!("{w}s")
    }
}

/// The regular past: baked, carried, chopped (with `double`), walked.
pub fn past(w: &str, double: bool) -> String {
    if w.ends_with('e') {
        format!("{w}d")
    } else if consonant_y(w) {
        format!("{}ied", &w[..w.len() - 1])
    } else if double {
        format!("{}ed", doubled(w))
    } else {
        format!("{w}ed")
    }
}

/// baking, lying, dyeing, fleeing, chopping (with `double`), walking.
pub fn ing(w: &str, double: bool) -> String {
    if let Some(stem) = w.strip_suffix("ie") {
        format!("{stem}ying")
    } else if w.ends_with('e') && !(w.ends_with("ee") || w.ends_with("ye") || w.ends_with("oe")) {
        format!("{}ing", &w[..w.len() - 1])
    } else if double {
        format!("{}ing", doubled(w))
    } else {
        format!("{w}ing")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regular_forms() {
        assert_eq!(["fox", "pony", "donkey", "witch", "fly", "day"].map(plural), ["foxes", "ponies", "donkeys", "witches", "flies", "days"]);
        assert_eq!(["bake", "go", "carry", "pray", "wash", "bless"].map(third), ["bakes", "goes", "carries", "prays", "washes", "blesses"]);
        assert_eq!(past("bake", false), "baked");
        assert_eq!(past("bury", false), "buried");
        assert_eq!(past("chop", true), "chopped");
        assert_eq!(past("betray", false), "betrayed");
        assert_eq!(["bake", "lie", "dye", "flee", "owe", "argue"].map(|w| ing(w, false)), ["baking", "lying", "dyeing", "fleeing", "owing", "arguing"]);
        assert_eq!(ing("travel", true), "travelling");
    }
}
