//! The words: each line against the concepts, the forms and marks it may have, the meanings and hints, and the concept
//! that has no word in a language that has any.

use super::*;

impl Source {
    pub(super) fn check_words(&self, index: &BTreeMap<&str, usize>, names: &[&str], errs: &mut Vec<Problem>) {
        let mut inner = vec![false; self.concepts.len()];
        for c in &self.concepts {
            if let Some(&p) = c.parent.as_ref().and_then(|p| index.get(p.0.as_str())) {
                inner[p] = true;
            }
        }
        let mut langs: Vec<&str> = vec![];
        let mut seen: BTreeMap<(&str, Pos, &str, &str), At> = BTreeMap::new();
        // per language: which concepts have a word, and which a verb
        let mut named: BTreeMap<(&str, usize), bool> = BTreeMap::new();
        for w in &self.words {
            if !langs.contains(&w.lang.as_str()) {
                langs.push(w.lang.as_str());
            }
            let Some(&ci) = index.get(w.concept.as_str()) else {
                errs.push(self.problem(w.at, unknown("concept", &w.concept, &names)));
                continue;
            };
            if let Some(first) = seen.insert((w.lang.as_str(), w.pos, w.lemma.as_str(), w.concept.as_str()), w.at) {
                errs.push(self.problem(w.at, format!("`{}` is written twice for `{}`; the first is on line {}", w.lemma, w.concept, first.line)));
            }
            let is_act = self.under(&index, &w.concept, "activity");
            if w.pos == Pos::Verb && !is_act {
                errs.push(self.problem(w.at, format!("a verb names an activity, and `{}` is not one; write the activity as its own concept and name it here", w.concept)));
            }
            let most = match w.pos {
                Pos::Noun => 1,
                Pos::Verb => 2,
                _ => 0,
            };
            if w.forms.len() > most {
                let hint = match w.pos {
                    Pos::Noun => "a noun takes one: its plural",
                    Pos::Verb => "a verb takes one or two: its past, then its past participle",
                    _ => "this part of speech does not change",
                };
                errs.push(self.problem(w.at, format!("too many forms in ( ) for `{}`; {hint}", w.lemma)));
            }
            for m in &w.marks {
                if !MARKS.contains(&m.as_str()) && !m.starts_with("known ") {
                    errs.push(self.problem(w.at, format!("`{m}` is not a mark; they are: {}, known <where>", MARKS.join(", "))));
                }
            }
            let e = named.entry((w.lang.as_str(), ci)).or_insert(false);
            *e |= w.pos == Pos::Verb;
        }
        let mut told: std::collections::BTreeSet<(bool, &str, &str)> = Default::default();
        for (m, hint) in self.meanings.iter().map(|m| (m, false)).chain(self.hints.iter().map(|m| (m, true))) {
            if !index.contains_key(m.concept.as_str()) {
                errs.push(self.problem(m.at, unknown("concept", &m.concept, &names)));
                continue;
            }
            if !told.insert((hint, &m.lang, &m.concept)) {
                errs.push(self.problem(m.at, if hint { format!("`{}` has two lines of hints; put them on one", m.concept) } else { format!("`{}` has two meanings; a second sense is a concept of its own", m.concept) }));
            }
            let words: Vec<String> = m.text.split(|c: char| !(c.is_alphabetic() || c == '\'')).map(str::to_lowercase).collect();
            for w in self.words.iter().filter(|w| w.lang == m.lang && w.concept == m.concept && !w.lemma.contains(' ')) {
                if words.contains(&w.lemma.to_lowercase()) {
                    errs.push(self.problem(m.at, format!("the {} of `{}` uses its own word, `{}`", if hint { "line of hints" } else { "meaning" }, m.concept, w.lemma)));
                }
            }
        }
        for lang in langs {
            for (i, c) in self.concepts.iter().enumerate() {
                if inner[i] {
                    continue;
                }
                let is_act = self.under(&index, &c.id, "activity");
                match named.get(&(lang, i)) {
                    None if self.spoiled.iter().any(|s| s.0 == lang && s.1 == c.id) => {}
                    None => errs.push(self.problem(c.at, format!("`{}` has no word in `{lang}`; add a line to packs/{}/{lang}/words.txt", c.id, c.pack))),
                    Some(false) if is_act => errs.push(self.problem(c.at, format!("the activity `{}` has no verb in `{lang}`; add a `v` line to packs/{}/{lang}/words.txt", c.id, c.pack))),
                    _ => {}
                }
            }
        }
    }
}
