//! Notes: what is worth a look and stops nothing. `Source::notes` is what `cargo run -p worldgraph --example lint`
//! prints first; a note never rejects a file, and a word that two concepts share is one of them (`word_clashes`).

use super::*;

impl Source {
    /// Two word lines of one language, one part of speech and one lemma (compared in lower case)
    /// that name different concepts: a word names one concept of its kind, unless one of the two
    /// lines is marked `local`. Named at the later line, with the earlier one.
    fn word_clashes(&self) -> Vec<Problem> {
        let mut out = vec![];
        for (j, w) in self.words.iter().enumerate() {
            if w.marks.iter().any(|m| m == "local") {
                continue;
            }
            let lemma = w.lemma.to_lowercase();
            let first = self.words[..j].iter().find(|o| {
                o.lang == w.lang && o.pos == w.pos && o.lemma.to_lowercase() == lemma && o.concept != w.concept && !o.marks.iter().any(|m| m == "local")
            });
            if let Some(o) = first {
                let file = self.files.get(o.at.file as usize).cloned().unwrap_or_default();
                out.push(self.problem(w.at, format!("the word `{}` already names `{}` at {file}:{}; a word names one concept of its kind, or mark one of them `local`", w.lemma, o.concept, o.at.line)));
            }
        }
        out
    }

    /// Things worth a look that stop nothing: a feature the concept's kind has already, and an
    /// activity whose entry fills no role, and a word that names two concepts (`word_clashes`).
    pub fn notes(&self) -> Vec<Problem> {
        let index = self.index();
        let inner: Vec<&str> = self.concepts.iter().filter_map(|c| c.parent.as_ref().map(|p| p.0.as_str())).collect();
        let mut out = self.word_clashes();
        for c in &self.concepts {
            if !c.roles.is_empty() || c.frame.as_ref().is_some_and(|f| f.0 == "none") || !self.under(&index, &c.id, "activity") || inner.contains(&c.id.as_str()) {
            } else {
                out.push(self.problem(c.at, format!("`{}` fills no role of a frame, so nothing can be asked about it", c.id)));
            }
            // the same feature with the same weight as the kind's: it is inherited anyway
            let mut up = c.parent.as_ref().and_then(|p| index.get(p.0.as_str()));
            let mut seen: Vec<&str> = vec![];
            while let Some(&i) = up {
                let p = &self.concepts[i];
                for (k, w, at) in &c.has {
                    if let Some(o) = p.has.iter().find(|h| &h.0 == k) {
                        if !seen.contains(&k.as_str()) {
                            seen.push(k);
                            if o.1 == *w {
                                out.push(self.problem(*at, format!("`{}` has `{k}` from `{}` already, with the same weight", c.id, p.id)));
                            }
                        }
                    }
                }
                up = p.parent.as_ref().and_then(|p| index.get(p.0.as_str()));
            }
        }
        out
    }
}
