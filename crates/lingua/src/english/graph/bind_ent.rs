//! What a recipe reads from words rather than from a legend class (docs/lingua.md 22.22): an entity of the talk (a
//! pronoun, a name, a noun with its article), a word that names a quality, the tense and aspect and modality of the
//! event, and the event of a verb taken from its family sense. Pure functions of the tree and the words; no string of the
//! recipe is substituted into message text.

use super::money;
use super::{class_of, path_of, steps, token_of, Found};
use crate::english::graph::classes::Word;
use crate::english::{families, lexicon, morph};
use crate::mcl::legend::{self, Class};
use crate::mcl::{Aspect, Attrs, Concept, Ent, Modality, Node, Role, Tense};
use grammar::{Capture, Tree};

/// What the class of a `bind` stands for when it is no legend class.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Reader {
    /// `Ref` or `Ref(CLASS)`: the entity the words say; with a class, the entity must be of it.
    Ref(Option<Class>),
    /// `Word(CLASS)`: the word names a concept of the legend, and the concept is of the class ("hungry").
    Word(Class),
    /// `Lot`: a number and a noun, the noun counted ("three loaves").
    Lot,
    /// `Anaphor` or `Anaphor(CLASS)`: as `Ref`, and a lone pronoun that points back to the talk ("it", "that", "there")
    /// is the entity the talk gives, read as unknown.
    Anaphor(Option<Class>),
    /// `Coins`: a sum of money ("three coins"); the node is the amount in coins.
    Coins,
    /// `Name`: a name of one to three capitalised words, one named entity.
    Name,
    /// `Poss`: a possessor and what it holds ("my grain", "your axe", "Tom's axe").
    Poss,
}

/// The reader a class token names, when it names one.
pub(super) fn reader_of(token: &str) -> Result<Option<Reader>, String> {
    let inner = |t: &'_ str| -> Result<String, String> {
        t.strip_suffix(')').map(str::to_string).ok_or_else(|| format!("'{token}' lacks its closing bracket"))
    };
    let class = |name: &str| class_of(name).ok_or_else(|| format!("unknown class '{name}'"));
    if token == "Ref" {
        Ok(Some(Reader::Ref(None)))
    } else if token == "Lot" {
        Ok(Some(Reader::Lot))
    } else if let Some(r) = [("Coins", Reader::Coins), ("Name", Reader::Name), ("Poss", Reader::Poss)].iter().find(|(n, _)| *n == token) {
        Ok(Some(r.1))
    } else if token == "Anaphor" {
        Ok(Some(Reader::Anaphor(None)))
    } else if let Some(t) = token.strip_prefix("Anaphor(") {
        Ok(Some(Reader::Anaphor(Some(class(&inner(t)?)?))))
    } else if let Some(t) = token.strip_prefix("Ref(") {
        Ok(Some(Reader::Ref(Some(class(&inner(t)?)?))))
    } else if let Some(t) = token.strip_prefix("Word(") {
        Ok(Some(Reader::Word(class(&inner(t)?)?)))
    } else {
        Ok(None)
    }
}

/// Whether a determiner makes what it stands before a thing already given. The classes of the grammar (`function/classes.ron`) say
/// a word is a determiner and give it no feature of definiteness, so these three stay a short list here (named in R4).
pub(super) fn definite(word: &str) -> bool {
    matches!(word, "the" | "this" | "that")
}

/// Whether a lone word points back to the talk: a pronoun of the third person or a word of place that stands for a place
/// ("it", "that", "there"), by the classes of the grammar and not by a list of words.
fn points_back(w: &Word) -> bool {
    w.cls.iter().any(|c| (c.class == "PRON" && c.feats.contains(&"3s")) || c.class == "THERE")
}

fn desc(concept: Concept, given: bool) -> Ent {
    Ent::Desc { concept, count: None, qualities: Vec::new(), of: None, given }
}

/// The entity a slot of words stands for, and the class of what it is (none for a pronoun of the talk).
pub(super) fn entity(words: &[Word], names: &mut Vec<String>) -> Option<(Ent, Option<Class>)> {
    let spelled: Vec<&str> = words.iter().map(|w| w.text.as_str()).collect();
    match spelled.as_slice() {
        ["you"] => return Some((Ent::Addressee, None)),
        ["i"] | ["me"] => return Some((Ent::Speaker, None)),
        ["anyone"] | ["someone"] | ["somebody"] => return Some((desc(legend::concept("Person")?, false), Some(Class::Person))),
        _ => {}
    }
    if let [only] = words {
        if lexicon::lookup(&only.text).noun.is_none() && only.cap {
            let name = only.orig.clone();
            if !crate::mcl::good_name(&name) {
                return None;
            }
            let k = names.iter().position(|n| *n == name).unwrap_or_else(|| {
                names.push(name);
                names.len() - 1
            });
            return Some((Ent::Name(u8::try_from(k).ok()?), Some(Class::Person)));
        }
    }
    let (last, before) = words.split_last()?;
    let (concept, _) = lexicon::lookup(&last.text).noun?;
    let concept = concept.mcl();
    let class = legend::get(concept)?.class;
    // one determiner of the grammar's class DET may stand before the noun; the definite ones make it a thing already given
    let given = match before {
        [] => false,
        [article] if super::super::classes::has(article, "DET") => definite(&article.text),
        _ => return None,
    };
    Some((desc(concept, given), Some(class)))
}

/// The concept a word names in the legend (its spelling with a capital), when it is of the class.
fn named(words: &[Word], class: Class) -> Option<Ent> {
    let [word] = words else { return None };
    let mut chars = word.text.chars();
    let name: String = chars.next()?.to_uppercase().chain(chars).collect();
    let concept = legend::concept(&name)?;
    (legend::get(concept)?.class == class).then(|| desc(concept, false))
}

/// A counted noun: a number word or digits, then the noun ("three loaves"); the entity carries the count.
fn lot(words: &[Word]) -> Option<Ent> {
    let [count, noun] = words else { return None };
    let n = lexicon::number_word(&count.text).or_else(|| count.text.parse().ok()).filter(|n| *n > 0)?;
    let (concept, _) = lexicon::lookup(&noun.text).noun?;
    let concept = concept.mcl();
    legend::get(concept).filter(|e| e.class != Class::Event)?;
    Some(Ent::Desc { concept, count: Some(u16::try_from(n).ok()?), qualities: Vec::new(), of: None, given: false })
}

/// What reading a path gave.
pub(super) enum Read {
    Got(Ent),
    /// Nodes for the message in order: the last fills the role, the others are what it points to.
    Nodes(Vec<Node>),
    Missing,
    No,
}

/// The words under the node a path reaches.
pub(super) fn words_at<'a>(path: &[String], tree: &Tree, words: &'a [Word]) -> Found<'a> {
    match tree.capture(0, &steps(path)) {
        Capture::Missing => Found::Missing,
        Capture::One(n) => match words.get(tree.nodes[n].from..tree.nodes[n].to) {
            Some(w) if !w.is_empty() => Found::Words(w),
            _ => Found::No,
        },
        Capture::Many(_) => Found::No,
    }
}

/// An entity of the words under a path, by the reader the bind names.
/// `at` is the number the first node of the reading takes in the message.
pub(super) fn read(reader: Reader, path: &[String], tree: &Tree, words: &[Word], names: &mut Vec<String>, at: usize) -> Read {
    let w = match words_at(path, tree, words) {
        Found::Words(w) => w,
        Found::Missing => return Read::Missing,
        Found::No => return Read::No,
    };
    match reader {
        Reader::Word(class) => named(w, class).map_or(Read::No, Read::Got),
        Reader::Lot => lot(w).map_or(Read::No, Read::Got),
        Reader::Coins => money::coins(w).map_or(Read::No, |n| Read::Nodes(vec![n])),
        Reader::Name => money::name(w, names).map_or(Read::No, Read::Got),
        Reader::Poss => money::poss(w, names, at).map_or(Read::No, Read::Nodes),
        Reader::Anaphor(class) => match w {
            _ => match entity(w, names) {
                Some((ent, got)) if class.is_none() || class == got => Read::Got(ent),
                _ => match w {
                    [only] if points_back(only) => Read::Got(Ent::Unknown),
                    _ => Read::No,
                },
            },
        },
        Reader::Ref(class) => match entity(w, names) {
            Some((ent, got)) if class.is_none() || class == got => Read::Got(ent),
            _ => Read::No,
        },
    }
}

/// Where the tense of an event comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Told {
    Is(Tense),
    /// The auxiliary at a path: a form that is past gives the past, any other the present.
    Aux(Vec<String>),
}

/// The tense, aspect and modality a recipe gives its event (`t=past|now|fut|@PATH a=state|ong|done|hab|doneong
/// m=may|can|must|should|intend` on the `meaning` line).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct AttrSpec {
    pub tense: Option<Told>,
    pub aspect: Option<Aspect>,
    pub modality: Option<Modality>,
}

impl AttrSpec {
    /// One `key=value` word of the meaning line.
    pub(super) fn word(&mut self, word: &str) -> Result<(), String> {
        let (key, val) = word.split_once('=').ok_or_else(|| format!("unexpected '{word}' after the event"))?;
        let bad = || format!("'{val}' is no value of {key}");
        match key {
            "t" => {
                self.tense = Some(match val {
                    "past" => Told::Is(Tense::Past),
                    "now" => Told::Is(Tense::Now),
                    "fut" => Told::Is(Tense::Future),
                    _ => Told::Aux(path_of(val.strip_prefix('@').ok_or_else(bad)?)?),
                })
            }
            "a" => {
                self.aspect = Some(match val {
                    "state" => Aspect::State,
                    "ong" => Aspect::Ongoing,
                    "done" => Aspect::Done,
                    "hab" => Aspect::Habit,
                    "doneong" => Aspect::DoneOngoing,
                    _ => return Err(bad()),
                })
            }
            "m" => {
                self.modality = Some(match val {
                    "may" => Modality::May,
                    "can" => Modality::Can,
                    "must" => Modality::Must,
                    "should" => Modality::Should,
                    "intend" => Modality::Intend,
                    _ => return Err(bad()),
                })
            }
            _ => return Err(format!("unexpected '{word}' after the event")),
        }
        Ok(())
    }

    /// The path of the auxiliary whose form gives the tense, if any.
    pub(super) fn aux(&self) -> Option<&[String]> {
        match &self.tense {
            Some(Told::Aux(path)) => Some(path),
            _ => None,
        }
    }

    /// The attributes of the event of a parse; none when the auxiliary of the tense is not there.
    pub(super) fn resolve(&self, negative: bool, tree: &Tree, words: &[Word]) -> Option<Attrs> {
        let tense = match &self.tense {
            None => None,
            Some(Told::Is(t)) => Some((*t, None)),
            Some(Told::Aux(path)) => Some((aux_tense(path, tree, words)?, None)),
        };
        Some(Attrs { tense, aspect: self.aspect, negative, modality: self.modality.unwrap_or(Modality::None) })
    }
}

/// The tense of the auxiliary under a path, by the `past` feature of its word.
pub(super) fn aux_tense(path: &[String], tree: &Tree, words: &[Word]) -> Option<Tense> {
    let Capture::One(n) = tree.capture(0, &steps(path)) else { return None };
    let past = tree.leaves(n).into_iter().filter_map(|l| token_of(tree, l)).any(|t| words[t].cls.iter().any(|c| c.feats.contains(&"past")));
    Some(if past { Tense::Past } else { Tense::Now })
}

/// An event taken from the family sense of a verb (`@PATH:FAMILY:past|base` as the event of the meaning line): the
/// verb at the path, in the form asked, whose view is of the family. The signature of the view must carry the roles.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct View {
    pub path: Vec<String>,
    pub family: String,
    pub past: bool,
}

impl View {
    pub(super) fn parse(text: &str) -> Result<View, String> {
        let mut it = text.split(':');
        let (Some(path), Some(family), Some(form), None) = (it.next(), it.next(), it.next(), it.next()) else {
            return Err("an event of a verb is @PATH:FAMILY:past|base".to_string());
        };
        let past = match form {
            "past" => true,
            "base" => false,
            _ => return Err(format!("'{form}' is not past or base")),
        };
        Ok(View { path: path_of(path)?, family: family.to_string(), past })
    }

    /// The concept of the view's event, when the verb is a form of a lemma of the family and the view carries every role.
    pub(super) fn event(&self, roles: &[Role], tree: &Tree, words: &[Word]) -> Option<Concept> {
        let Found::Words([verb]) = words_at(&self.path, tree, words) else { return None };
        let table = families::families();
        morph::analyse(&verb.text).into_iter().find_map(|reading| {
            let right = match reading.features {
                morph::Features::Verb(morph::VForm::Base) => !self.past,
                morph::Features::Verb(morph::VForm::Past | morph::VForm::Participle) => self.past,
                _ => false,
            };
            let view = table.view_of(reading.lemma).filter(|_| right && reading.cat == morph::Cat::Verb)?;
            (table.family_name(view) == self.family && roles.iter().all(|r| table.carried(view, *r).is_some())).then(|| table.concept(view))
        })
    }
}
