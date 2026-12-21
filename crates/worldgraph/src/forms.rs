//! The regular forms of the words of the world: a noun's plural, a verb's third person, past, participle and
//! "-ing" form. The rules are not here: they are constant tables that `grammar::morph::apply` interprets, and a
//! [`Morph`] says which tables and which of their paradigms make which form. What no rule gives is written in the
//! words files, and a form written there stays.
//! Like `source.rs`, this file uses no other module of the crate: the build script reads it too.

use grammar::morph::{apply, vowel_at, Tables};

/// The numbers of the paradigms of a set of tables, one for each form the lexicon makes by rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Paradigms {
    pub plural: usize,
    pub third: usize,
    pub past: usize,
    pub part: usize,
    pub ing: usize,
}

/// The rules of one language: its tables and the numbers of its paradigms.
#[derive(Clone, Copy, Debug)]
pub struct Morph {
    pub tables: &'static Tables,
    pub paradigms: Paradigms,
}

impl Morph {
    /// The form by the paradigm, or the word itself where the paradigm gives none. With `double` the word is made
    /// as if its last consonant were written twice: a mark of the pack format for a word the rules do not double.
    fn make(&self, paradigm: usize, w: &str, double: bool) -> String {
        let l = &self.tables.letters;
        let doubled = match w.chars().last() {
            Some(c) if double && !vowel_at(l, w.as_bytes(), w.len() - 1) => format!("{w}{c}"),
            _ => w.to_string(),
        };
        apply(self.tables, paradigm, &doubled).unwrap_or_else(|| w.to_string())
    }

    /// The regular plural of a noun: wolves and mice are written in the file, not made here.
    pub fn plural(&self, w: &str) -> String {
        self.make(self.paradigms.plural, w, false)
    }

    /// A verb with he, she or it: bakes, goes, carries, washes.
    pub fn third(&self, w: &str) -> String {
        self.make(self.paradigms.third, w, false)
    }

    /// The regular past: baked, carried, chopped (with `double`), walked.
    pub fn past(&self, w: &str, double: bool) -> String {
        self.make(self.paradigms.past, w, double)
    }

    /// The regular past participle: baked, carried, chopped (with `double`), walked.
    pub fn part(&self, w: &str, double: bool) -> String {
        self.make(self.paradigms.part, w, double)
    }

    /// baking, lying, dyeing, fleeing, chopping (with `double`), walking.
    pub fn ing(&self, w: &str, double: bool) -> String {
        self.make(self.paradigms.ing, w, double)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn regular_forms() {
        let m = crate::morph();
        assert_eq!(["fox", "pony", "donkey", "witch", "fly", "day"].map(|w| m.plural(w)), ["foxes", "ponies", "donkeys", "witches", "flies", "days"]);
        assert_eq!(["bake", "go", "carry", "pray", "wash", "bless"].map(|w| m.third(w)), ["bakes", "goes", "carries", "prays", "washes", "blesses"]);
        assert_eq!(m.past("bake", false), "baked");
        assert_eq!(m.past("bury", false), "buried");
        assert_eq!(m.past("chop", true), "chopped");
        assert_eq!(m.part("chop", true), "chopped");
        assert_eq!(m.past("betray", false), "betrayed");
        assert_eq!(["bake", "lie", "dye", "flee", "owe", "argue"].map(|w| m.ing(w, false)), ["baking", "lying", "dyeing", "fleeing", "owing", "arguing"]);
        assert_eq!(m.ing("travel", true), "travelling");
    }

    /// The mark `double` doubles what the rules leave single, and only a consonant.
    #[test]
    fn the_double_mark_overrides_the_rule() {
        let m = crate::morph();
        assert_eq!(m.past("visit", false), "visited");
        assert_eq!(m.past("visit", true), "visitted");
        assert_eq!(m.ing("carry", true), "carrying");
    }

    /// A value that is the "-ing" form of an activity's verb is a link, which the check of the entries says.
    #[test]
    fn the_check_of_a_value_that_names_an_activity_needs_the_rules() {
        let files = crate::FILES;
        assert!(crate::source::Source::read_with(files, None, Some(crate::morph())).is_ok());
    }
}
