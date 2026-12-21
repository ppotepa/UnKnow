//! The words of one language: each with its part of speech, its forms and the concept it names.
//!
//! A word and a concept are two things. "cook" is here twice, a noun for a person and a verb for
//! what that person does; "smith" is a noun only, and the smith's work has another verb. Nothing is
//! guessed from the spelling of a concept's name: every word is a line of `<pack>/en/words.txt`.
//! The rules of `forms` give the regular English forms; what no rule gives is written in that file.

use std::collections::BTreeMap;

use crate::data::NodeId;
use crate::forms::Morph;
pub use crate::source::Pos;
use crate::source::Word;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    /// The word as the dictionary lists it.
    Base,
    /// A noun's plural.
    Plural,
    /// A verb with he, she or it: "bakes".
    Third,
    /// "baked", "drank".
    Past,
    /// The past participle: "baked", "drunk".
    Done,
    /// "baking".
    Ing,
}

#[derive(Clone, Debug)]
pub struct Lexeme {
    pub lemma: String,
    pub pos: Pos,
    pub concept: NodeId,
    /// No plural and no "a": "flour".
    pub mass: bool,
    /// The word is itself a plural: "tongs".
    pub plural_only: bool,
    /// A name used in one place or by some people only; never the first word for its concept.
    pub local: bool,
    pub marks: Vec<String>,
    /// In a verb of several words, the first one changes and the rest follows: "chop" + "wood".
    pub rest: String,
    forms: Vec<(Form, String)>,
    head: Vec<(Form, String)>,
}

impl Lexeme {
    /// The whole word in one form: "chops wood".
    pub fn form(&self, f: Form) -> Option<&str> {
        self.forms.iter().find(|x| x.0 == f).map(|x| x.1.as_str())
    }

    /// The changing word alone in one form: "chops".
    pub fn head(&self, f: Form) -> Option<&str> {
        self.head.iter().find(|x| x.0 == f).map(|x| x.1.as_str())
    }

    pub fn forms(&self) -> &[(Form, String)] {
        &self.forms
    }
}

/// One reading of a form met in a line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hit {
    pub lexeme: u16,
    pub form: Form,
    /// False when only the first word of a verb of several words was met: "chops" for "chop wood".
    pub whole: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Lexicon {
    pub lexemes: Vec<Lexeme>,
    by_form: BTreeMap<String, Vec<Hit>>,
    by_concept: BTreeMap<NodeId, Vec<u16>>,
}

impl Lexicon {
    /// The words of one language, in the order of the files. `resolve` gives a concept by its name; `morph` makes the
    /// regular forms that the files do not write.
    pub fn build(words: &[Word], lang: &str, morph: &Morph, resolve: impl Fn(&str) -> Option<NodeId>) -> Lexicon {
        let mut lx = Lexicon::default();
        for w in words.iter().filter(|w| w.lang == lang) {
            let Some(concept) = resolve(&w.concept) else { continue };
            let mark = |m: &str| w.marks.iter().any(|x| x == m);
            let (double, mass, plural_only) = (mark("double"), mark("mass"), mark("plural"));
            let mut head: Vec<(Form, String)> = vec![];
            let mut rest = String::new();
            let join = |v: &[(Form, String)], rest: &str, last: bool| -> Vec<(Form, String)> {
                v.iter().map(|(f, s)| (*f, if rest.is_empty() { s.clone() } else if last { format!("{rest} {s}") } else { format!("{s} {rest}") })).collect()
            };
            let forms = match w.pos {
                Pos::Verb => {
                    let (h, r) = w.lemma.split_once(' ').unwrap_or((w.lemma.as_str(), ""));
                    rest = r.to_string();
                    let given_past = w.forms.first().cloned();
                    let given_done = w.forms.get(1).or(w.forms.first()).cloned();
                    head = vec![
                        (Form::Base, h.to_string()),
                        (Form::Third, morph.third(h)),
                        (Form::Past, given_past.unwrap_or_else(|| morph.past(h, double))),
                        (Form::Done, given_done.unwrap_or_else(|| morph.part(h, double))),
                        (Form::Ing, morph.ing(h, double)),
                    ];
                    join(&head, r, false)
                }
                Pos::Noun => {
                    // in a noun of several words the last one changes
                    let (r, h) = w.lemma.rsplit_once(' ').unwrap_or(("", w.lemma.as_str()));
                    head = vec![(Form::Base, h.to_string())];
                    if plural_only {
                        head.push((Form::Plural, h.to_string()));
                    } else if !mass {
                        head.push((Form::Plural, w.forms.first().cloned().unwrap_or_else(|| morph.plural(h))));
                    }
                    join(&head, r, true)
                }
                _ => vec![(Form::Base, w.lemma.clone())],
            };
            let i = lx.lexemes.len() as u16;
            for (f, s) in &forms {
                lx.note(s, Hit { lexeme: i, form: *f, whole: true });
            }
            if w.pos == Pos::Verb && !rest.is_empty() {
                for (f, s) in &head {
                    lx.note(s, Hit { lexeme: i, form: *f, whole: false });
                }
            }
            lx.by_concept.entry(concept).or_default().push(i);
            lx.lexemes.push(Lexeme {
                lemma: w.lemma.clone(),
                pos: w.pos,
                concept,
                mass,
                plural_only,
                local: mark("local"),
                marks: w.marks.clone(),
                rest,
                forms,
                head,
            });
        }
        lx
    }

    fn note(&mut self, form: &str, hit: Hit) {
        let e = self.by_form.entry(form.to_lowercase()).or_default();
        if !e.contains(&hit) {
            e.push(hit);
        }
    }

    pub fn is_empty(&self) -> bool {
        self.lexemes.is_empty()
    }

    pub fn lexeme(&self, i: u16) -> &Lexeme {
        &self.lexemes[i as usize]
    }

    /// Every word for a concept, in the order of the files.
    pub fn of(&self, concept: NodeId) -> impl Iterator<Item = &Lexeme> {
        self.by_concept.get(&concept).into_iter().flatten().map(|&i| self.lexeme(i))
    }

    /// The first word for a concept that is not a local name.
    pub fn first(&self, concept: NodeId) -> Option<&Lexeme> {
        self.of(concept).find(|l| !l.local)
    }

    pub fn noun(&self, concept: NodeId) -> Option<&Lexeme> {
        self.of(concept).find(|l| l.pos == Pos::Noun && !l.local)
    }

    pub fn verb(&self, concept: NodeId) -> Option<&Lexeme> {
        self.of(concept).find(|l| l.pos == Pos::Verb)
    }

    /// Every reading of a form, whatever its case: "drinks" is a verb with he and a noun's plural.
    pub fn find(&self, form: &str) -> &[Hit] {
        self.by_form.get(&form.to_lowercase()).map(Vec::as_slice).unwrap_or(&[])
    }

    /// The longest run of words from the start of `tokens` that is a form of the wanted part of
    /// speech: the readings, and how many words they take. A whole word wins over the first word
    /// of a longer one.
    pub fn at(&self, tokens: &[&str], pos: Pos) -> Option<(Vec<Hit>, usize)> {
        for whole in [true, false] {
            for n in (1..=tokens.len().min(4)).rev() {
                let hits: Vec<Hit> = self.find(&tokens[..n].join(" ")).iter().copied().filter(|h| self.lexeme(h.lexeme).pos == pos && h.whole == whole).collect();
                if !hits.is_empty() {
                    return Some((hits, n));
                }
            }
        }
        None
    }
}
