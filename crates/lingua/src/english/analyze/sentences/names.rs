//! The forms that say the speaker's name: "My name is X", "Call me X", "Anna is my name".

use super::*;

/// The heads of the forms that say the speaker's name (docs/lingua.md 22.20), each followed by the name.
/// "This is X speaking" takes "speaking" after the name; the others end with it.
const NAME_HEADS: [&[&str]; 15] = [
    &["you", "can", "call", "me"],
    &["people", "call", "me"],
    &["everyone", "calls", "me"],
    &["they", "call", "me"],
    &["call", "me"],
    &["the", "name", "is"],
    &["my", "name", "is"],
    &["name", "'s"],
    &["my", "name", "'s"],
    &["my", "first", "name", "is"],
    &["my", "full", "name", "is"],
    &["my", "surname", "is"],
    &["this", "is"],
    &["it", "is", "me"],
    &["i", "am", "called"],
];

/// The reading of a name that the speaker gives: "My name is X" with the speaker as owner.
fn name_says(name: Arg) -> Option<Utterance> {
    let mut c = Content::new(Concept::Name);
    c.owner = Arg::Speaker;
    c.thing = name;
    say(Act::Assert, c)
}

impl<'a> P<'a> {
    /// The words from here, commas left out.
    fn plain_words(&self) -> Vec<String> {
        self.w.get(self.i..).unwrap_or(&[]).iter().filter(|w| w.t != ",").map(|w| w.t.clone()).collect()
    }

    fn skip_words(&mut self, n: usize) {
        let mut left = n;
        while left > 0 && !self.end() {
            if self.w[self.i].t != "," {
                left -= 1;
            }
            self.i += 1;
        }
    }

    fn skip_commas(&mut self) {
        while self.t(0) == "," {
            self.i += 1;
        }
    }

    /// A run of capitalised words from here, as the noun phrases read a name ("Oren Vale").
    fn name_here(&mut self) -> Option<Arg> {
        let mut name = String::new();
        loop {
            let Some(w) = self.w.get(self.i) else { break };
            if !w.name {
                break;
            }
            if !name.is_empty() {
                name.push(' ');
            }
            name.push_str(&w.orig);
            self.i += 1;
        }
        (!name.is_empty()).then(|| self.name_arg(name))
    }

    /// The forms that say the speaker's name. Each reads as "My name is X" does. Nothing is consumed when
    /// the line is none of them.
    pub(super) fn name_form(&mut self) -> Option<Utterance> {
        let start = self.i;
        let r = self.name_form_at();
        if r.is_none() {
            self.i = start;
        }
        r
    }

    fn name_form_at(&mut self) -> Option<Utterance> {
        let words = self.plain_words();
        let refs: Vec<&str> = words.iter().map(String::as_str).collect();
        if let Some(head) = NAME_HEADS.iter().copied().find(|h| refs.starts_with(h)) {
            self.skip_words(head.len());
            self.skip_commas();
            let name = self.name_here()?;
            if head[0] == "this" && self.t(0) == "speaking" {
                self.i += 1;
            }
            self.skip_commas();
            return if self.end() { name_says(name) } else { None };
        }
        // the name first: "Anna is my name"
        let name = self.name_here()?;
        let tail: Vec<String> = self.plain_words();
        let tail: Vec<&str> = tail.iter().map(String::as_str).collect();
        if tail == ["is", "my", "name"] {
            self.i = self.w.len();
            return name_says(name);
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use crate::english::{Arg, Concept, Content, Engine, LanguageContext, LanguageEngine};

    fn content(line: &str) -> Content {
        let a = Engine.analyze(line, &LanguageContext::everything());
        a.readings.into_iter().next().and_then(|r| r.utt.content).unwrap_or_else(|| panic!("{line}: no clause"))
    }

    #[test]
    fn an_unknown_proper_name_after_i_am_is_the_speakers_name_and_a_known_adjective_is_not() {
        let said = content("I am Anna.");
        assert_eq!((said.pred, said.owner.clone(), said.thing.clone()), (Concept::Name, Arg::Speaker, Arg::Name("Anna".into())));
        // the same words with a word the lexicon knows state a condition: no name is taken from it
        let state = content("I am tired.");
        assert_ne!(state.pred, Concept::Name, "{state:?}");
        assert!(!matches!(state.thing, Arg::Name(_)) && !matches!(state.owner, Arg::Speaker), "{state:?}");
    }
}
