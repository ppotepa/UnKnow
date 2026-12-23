//! What a recipe reads from words rather than from a legend class (docs/lingua.md 22.22): an entity of the talk (a
//! pronoun, a name, a noun with its article), a word that names a quality, the tense and aspect and modality of the
//! event, and the event of a verb taken from its family sense. Pure functions of the tree and the words; no string of the
//! recipe is substituted into message text.

use super::group::{self, PartValue};
use super::money;
use super::{class_of, path_of, steps, token_of, Found};
use crate::english::graph::classes::Word;
use crate::english::{entry, families, frames, lexicon, morph};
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
    /// `Part(CLASS)`: the phrase of a part stands for a concept, and the concept is of the class ("just arrived": `New`).
    Part(Class),
    /// `Entry`: a noun that only an entry of the world's files has ("ale"), with or without its article; a noun of the
    /// legend is not read, so that a row for such words leaves the others to their own reading.
    Entry,
    /// `Lot`: a number and a noun, the noun counted ("three loaves").
    Lot,
    /// `Anaphor` or `Anaphor(CLASS)`: as `Ref`, and a lone pronoun that points back to the talk ("it", "that", "there")
    /// is the entity the talk gives, read as unknown.
    Anaphor(Option<Class>),
    /// `Back(CLASS)`: a lone pronoun that points back to the talk, as a thing of the class already given and nothing more
    /// ("it" read as the given thing). The port puts the entity the conversation names in its place (`english/port/back.rs`).
    Back(Class),
    /// `Given`: the entity the words say as `Ref` does, made a thing already given ("this" town: the thing pointed at, not the kind).
    Given,
    /// `Coins`: a sum of money ("three coins"); the node is the amount in coins.
    Coins,
    /// `Count`: a number that counts what the talk is about ("two"); the node is the amount, not in coins.
    Count,
    /// `Name`: a name of one to three capitalised words, one named entity.
    Name,
    /// `Poss`: a possessor and what it holds ("my grain", "your axe", "Tom's axe").
    Poss,
    /// `Held`: the entity the words say as `Ref` does, a lone pronoun of the talk (unknown), else a possessor and what it holds ("my wood").
    Held,
}

/// The reader a class token names, when it names one.
pub(super) fn reader_of(token: &str) -> Result<Option<Reader>, String> {
    let inner = |t: &'_ str| -> Result<String, String> {
        t.strip_suffix(')').map(str::to_string).ok_or_else(|| format!("'{token}' lacks its closing bracket"))
    };
    let class = |name: &str| class_of(name).ok_or_else(|| format!("unknown class '{name}'"));
    if token == "Ref" {
        Ok(Some(Reader::Ref(None)))
    } else if token == "Given" {
        Ok(Some(Reader::Given))
    } else if token == "Entry" {
        Ok(Some(Reader::Entry))
    } else if token == "Lot" {
        Ok(Some(Reader::Lot))
    } else if let Some(r) = [("Coins", Reader::Coins), ("Count", Reader::Count), ("Name", Reader::Name), ("Poss", Reader::Poss), ("Held", Reader::Held)].iter().find(|(n, _)| *n == token) {
        Ok(Some(r.1))
    } else if token == "Anaphor" {
        Ok(Some(Reader::Anaphor(None)))
    } else if let Some(t) = token.strip_prefix("Anaphor(") {
        Ok(Some(Reader::Anaphor(Some(class(&inner(t)?)?))))
    } else if let Some(t) = token.strip_prefix("Back(") {
        let class = class(&inner(t)?)?;
        generic(class).ok_or_else(|| format!("'{token}': no thing of that class stands for a pronoun"))?;
        Ok(Some(Reader::Back(class)))
    } else if let Some(t) = token.strip_prefix("Ref(") {
        Ok(Some(Reader::Ref(Some(class(&inner(t)?)?))))
    } else if let Some(t) = token.strip_prefix("Part(") {
        Ok(Some(Reader::Part(class(&inner(t)?)?)))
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
    w.cls.iter().any(|c| (c.class == "PRON" && (c.feats.contains(&"3s") || c.feats.contains(&"3p"))) || c.class == "THERE")
        // the object forms carry no person in the classes, and point back as "he" and "she" do
        || matches!(w.text.as_str(), "him" | "her")
}

/// The concept that stands for an unresolved pronoun of a class: the plainest thing, person or place the legend has.
pub(crate) fn generic(class: Class) -> Option<Concept> {
    legend::concept(match class {
        Class::Thing => "Thing",
        Class::Person => "Person",
        Class::Place => "Place",
        _ => return None,
    })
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
        ["anything"] | ["something"] => return Some((desc(legend::concept("Thing")?, false), Some(Class::Thing))),
        // the pronoun of the third person plural is the people already spoken of, two or more
        ["they"] | ["them"] => {
            let person = legend::concept("Person")?;
            return Some((Ent::Desc { concept: person, count: Some(2), qualities: Vec::new(), of: None, given: true }, Some(Class::Person)));
        }
        _ => {}
    }
    if let [only] = words {
        // a pronoun of the grammar's class PRON is no name, though a capital opens the line ("She has no bread.")
        if lexicon::lookup(&only.text).noun.is_none() && only.cap && !only.cls.iter().any(|c| c.class == "PRON") {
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
    if let Some((ent, class)) = group::described(words) {
        return Some((ent, Some(class)));
    }
    // "from Bedre Harlley": a name of two words, both written with a capital
    if words.len() == 2 && words.iter().all(|w| w.cap && !w.cls.iter().any(|c| matches!(c.class, "PRON" | "DET" | "POSS" | "PREP"))) {
        return Some((money::name(words, names)?, Some(Class::Person)));
    }
    None
}

/// Whether a plural of the concept is a count of things of its kind ("coats"), as the old route reads it.
pub(super) fn counted(concept: Concept, class: Class) -> bool {
    match crate::english::adapt::from_legend(concept) {
        Some(e) => crate::english::adapt::is_plural_group(e, crate::english::Det::Bare, None),
        None => matches!(class, Class::Thing | Class::Animal | Class::Person | Class::Place),
    }
}

/// The entity of the words of a noun group read alone, and the class of what it is: what a phrase at the edge of a line
/// stands for. A name of a person is held in the message, so a phrase of one is read here as a name only.
pub(in crate::english) fn noun_group(words: &[Word]) -> Option<(Ent, Option<Class>)> {
    entity(words, &mut Vec::new())
}

/// The concept a word names in the legend (its spelling with a capital), when it is of the class.
/// The concept of the class a word names, and the degree when the word is a form of the adjective that names it: "safest" is
/// "safe" in the superlative. A word the legend names with another class is that word, not a form of an adjective.
pub(super) fn quality_of(word: &str, class: Class) -> Option<(Concept, Option<morph::AForm>)> {
    let of_class = |spelled: &str| {
        let concept = legend::concept(&capital(spelled))?;
        (legend::get(concept)?.class == class).then_some(concept)
    };
    if let Some(c) = of_class(word) {
        return Some((c, None));
    }
    // the lexicon's own adjective: "lovely" stands for a quality that the legend spells another way
    let of_entry = |lemma: &str| group::adjective(lemma).filter(|c| legend::get(*c).is_some_and(|e| e.class == class));
    if let Some(c) = of_entry(word) {
        return Some((c, None));
    }
    if legend::concept(&capital(word)).is_some() {
        return None;
    }
    let (lemma, degree) = graded(word)?;
    Some((of_class(lemma).or_else(|| of_entry(lemma))?, Some(degree)))
}

/// A word that names a concept of the class, else the adjective it is a form of.
fn named(words: &[Word], class: Class) -> Option<Ent> {
    let [word] = words else { return None };
    Some(desc(quality_of(&word.text, class)?.0, false))
}

/// The words of a line that are a degree of a quality they were bound to: a mark for each, so that the reading keeps what
/// the legend has no place for ([`crate::peel_kinds::Kind::Degree`]).
pub(in crate::english) fn degree_marks(words: &[Word]) -> Vec<crate::english::peel::Mark> {
    let mut out = Vec::new();
    for w in words {
        if let Some((_, Some(degree))) = quality_of(&w.text, Class::Quality) {
            let grade = if degree == morph::AForm::Superlative { 2 } else { 1 };
            out.push(crate::english::peel::Mark {
                kind: crate::peel_kinds::Kind::Degree,
                text: w.orig.clone(),
                span: w.span,
                grade: Some(grade),
                sort: crate::english::peel::Sort::Filler,
            });
        }
    }
    out
}

fn capital(spelled: &str) -> String {
    let mut chars = spelled.chars();
    chars.next().map(|c| c.to_uppercase().chain(chars).collect()).unwrap_or_default()
}

/// The adjective a word is a form of, with its degree, by the morphology ("safest": "safe", the superlative); none for a word
/// that is no comparative or superlative form.
pub(in crate::english) fn graded(word: &str) -> Option<(&'static str, morph::AForm)> {
    morph::analyse(word).into_iter().find_map(|a| match a.features {
        morph::Features::Adj(f @ (morph::AForm::Comparative | morph::AForm::Superlative)) => Some((a.lemma, f)),
        _ => None,
    })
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
pub(super) fn read(reader: Reader, path: &[String], tree: &Tree, words: &[Word], names: &mut Vec<String>, at: usize, parts: &[PartValue]) -> Read {
    let w = match words_at(path, tree, words) {
        Found::Words(w) => w,
        Found::Missing => return Read::Missing,
        Found::No => return Read::No,
    };
    match reader {
        Reader::Word(class) => named(w, class).map_or(Read::No, Read::Got),
        Reader::Part(class) => group::part(class, path, tree, words, parts).map_or(Read::No, |c| Read::Got(desc(c, false))),
        Reader::Entry => match entity(w, names) {
            Some((ent @ crate::mcl::Ent::Entry(_), _)) => Read::Got(ent),
            _ => Read::No,
        },
        Reader::Lot => lot(w).map_or(Read::No, Read::Got),
        Reader::Back(class) => match (w, generic(class)) {
            ([only], Some(concept)) if points_back(only) => Read::Got(desc(concept, true)),
            _ => Read::No,
        },
        Reader::Coins => money::coins(w).map_or(Read::No, |n| Read::Nodes(vec![n])),
        Reader::Count => money::count(w).map_or(Read::No, |n| Read::Nodes(vec![n])),
        Reader::Name => money::name(w, names).map_or(Read::No, Read::Got),
        Reader::Poss => money::poss(w, names, at).map_or(Read::No, Read::Nodes),
        Reader::Held => match entity(w, names) {
            Some((ent, _)) => Read::Got(ent),
            None => match w {
                [only] if points_back(only) => Read::Got(Ent::Unknown),
                _ => owned(w, names, at, None),
            },
        },
        Reader::Anaphor(class) => match entity(w, names) {
            Some((ent, got)) if class.is_none() || class == got => Read::Got(ent),
            _ => match w {
                [only] if points_back(only) => Read::Got(Ent::Unknown),
                _ => owned(w, names, at, class),
            },
        },
        Reader::Given => match entity(w, names) {
            Some((Ent::Desc { concept, count, qualities, of, .. }, _)) => Read::Got(Ent::Desc { concept, count, qualities, of, given: true }),
            Some((ent, _)) => Read::Got(ent),
            None => owned(w, names, at, None),
        },
        Reader::Ref(class) => match entity(w, names) {
            Some((ent, got)) if class.is_none() || class == got => Read::Got(ent),
            _ => owned(w, names, at, class),
        },
    }
}

/// A noun group with its possessor, of the class when one is asked.
fn owned(words: &[Word], names: &mut Vec<String>, at: usize, class: Option<Class>) -> Read {
    match group::owned(words, names, at) {
        Some((nodes, got)) if class.is_none_or(|c| c == got) => Read::Nodes(nodes),
        _ => Read::No,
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
    /// `t=@PATH?`: the present of the auxiliary says no tense, as the plain present of a clause says none.
    pub plain_present: bool,
    /// `neg=@PATH`: the event is negated when the path finds a node (an optional "not").
    pub negated_by: Option<Vec<String>>,
}

impl AttrSpec {
    /// One `key=value` word of the meaning line.
    pub(super) fn word(&mut self, word: &str) -> Result<(), String> {
        let (key, val) = word.split_once('=').ok_or_else(|| format!("unexpected '{word}' after the event"))?;
        let bad = || format!("'{val}' is no value of {key}");
        match key {
            "neg" => self.negated_by = Some(path_of(val.strip_prefix('@').ok_or_else(bad)?)?),
            "t" => {
                let val = match val.strip_suffix('?') {
                    Some(plain) if plain.starts_with('@') => {
                        self.plain_present = true;
                        plain
                    }
                    _ => val,
                };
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

    /// The paths the attributes read: the auxiliary whose form gives the tense, and the node that negates.
    pub(super) fn aux(&self) -> Vec<&[String]> {
        let tense = match &self.tense {
            Some(Told::Aux(path)) => Some(path.as_slice()),
            _ => None,
        };
        tense.into_iter().chain(self.negated_by.as_deref()).collect()
    }

    /// The attributes of the event of a parse; none when the auxiliary of the tense is not there.
    pub(super) fn resolve(&self, negative: bool, tree: &Tree, words: &[Word]) -> Option<Attrs> {
        let tense = match &self.tense {
            None => None,
            Some(Told::Is(t)) => Some((*t, None)),
            Some(Told::Aux(path)) => Some((aux_tense(path, tree, words)?, None)),
        }
        .filter(|(t, _)| !(self.plain_present && *t == Tense::Now));
        let negative = negative || self.negated_by.as_ref().is_some_and(|p| !matches!(tree.capture(0, &steps(p)), Capture::Missing));
        Some(Attrs { tense, aspect: self.aspect, negative, modality: self.modality.unwrap_or(Modality::None) })
    }
}

/// The tense of the auxiliary under a path, by the `past` feature of its word.
pub(super) fn aux_tense(path: &[String], tree: &Tree, words: &[Word]) -> Option<Tense> {
    let Capture::One(n) = tree.capture(0, &steps(path)) else { return None };
    let past = tree.leaves(n).into_iter().filter_map(|l| token_of(tree, l)).any(|t| words[t].cls.iter().any(|c| c.feats.contains(&"past")));
    Some(if past { Tense::Past } else { Tense::Now })
}

/// Which forms of the verb a view takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Form {
    Past,
    Base,
    /// Any form of the verb: the grammar's `V(FORM)` of the pattern has already chosen it.
    Any,
}

/// The family a view names when it takes the event of whatever verb stands at the path.
pub(super) const ANY_VERB: &str = "verb";

/// A verb of cognition ("mean", "know", "think") is a word about the talk itself, not a thing a person does: it is never of this family.
/// The family of a verb of the lexicon that names no event of the legend itself ("dream", "trust"): the event it stands for is the plainest,
/// `Do`, so that a question about it is read as a question and not left to a reader that takes its words for a statement.
const UNNAMED_VERB: &str = "unnamed";


/// An event taken from a verb (`@PATH:FAMILY:past|base|any` as the event of the meaning line): the verb at the path, in
/// the form asked. A named family takes the verb whose view is of the family, and the view must carry the roles. The family
/// `verb` takes any verb of the lexicon that names an event: its roles must fit one pattern of its valency, or the roles of
/// its family view; a role it does not carry makes the recipe no match.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct View {
    pub path: Vec<String>,
    pub family: String,
    pub form: Form,
}

/// The event concept of a verb that stands for an event of the legend: the lexicon's own, else the event of its family view.
fn event_of(lemma: &str, view: Option<families::ViewId>) -> Option<Concept> {
    let is_event = |c: &Concept| legend::get(*c).is_some_and(|e| e.class == Class::Event);
    entry::entries_for(lemma)
        .filter(|e| e.cat == morph::Cat::Verb)
        .filter_map(|e| e.concept)
        .find(is_event)
        .or_else(|| view.map(|v| families::families().concept(v)).filter(is_event))
}

/// The event a verb of the lexicon names itself: an entry of the verb with a concept that is an event of the legend. A verb that only
/// stands in a family of verbs (`trust`, `love` of the family Emotion) names none.
fn own_event(lemma: &str) -> Option<Concept> {
    entry::entries_for(lemma).filter(|e| e.cat == morph::Cat::Verb).filter_map(|e| e.concept).find(|c| legend::get(*c).is_some_and(|e| e.class == Class::Event))
}

/// Whether a verb says every role: the subject, the adjuncts of time and place, and the others by one pattern of the
/// valency of the verb or by the view of its family.
pub(super) fn carries(lemma: &str, view: Option<families::ViewId>, roles: &[Role]) -> bool {
    let core = |r: &&Role| !matches!(r, Role::Agent | Role::Time | Role::Until | Role::Place);
    let table = families::families();
    let by_view = view.is_some_and(|v| roles.iter().all(|r| table.carried(v, *r).is_some()));
    by_view || frames::valency(lemma).is_some_and(|v| v.patterns.iter().any(|p| roles.iter().filter(core).all(|r| p.roles.contains(r))))
}

impl View {
    pub(super) fn parse(text: &str) -> Result<View, String> {
        let mut it = text.split(':');
        let (Some(path), Some(family), Some(form), None) = (it.next(), it.next(), it.next(), it.next()) else {
            return Err("an event of a verb is @PATH:FAMILY:past|base|any".to_string());
        };
        let form = match form {
            "past" => Form::Past,
            "base" => Form::Base,
            "any" => Form::Any,
            _ => return Err(format!("'{form}' is not past or base (or any, for the family verb)")),
        };
        if form == Form::Any && family != ANY_VERB {
            return Err(format!("the form any is for the family {ANY_VERB}"));
        }
        Ok(View { path: path_of(path)?, family: family.to_string(), form })
    }

    /// The concept of the view's event, when the verb is a form of a lemma of the family and the view carries every role.
    pub(super) fn event(&self, roles: &[Role], tree: &Tree, words: &[Word]) -> Option<Concept> {
        let Found::Words([verb]) = words_at(&self.path, tree, words) else { return None };
        let table = families::families();
        morph::analyse(&verb.text).into_iter().find_map(|reading| {
            let right = match (reading.features, self.form) {
                (morph::Features::Verb(_), Form::Any) => true,
                (morph::Features::Verb(morph::VForm::Base), Form::Base) => true,
                (morph::Features::Verb(morph::VForm::Past | morph::VForm::Participle), Form::Past) => true,
                _ => false,
            };
            if !right || reading.cat != morph::Cat::Verb {
                return None;
            }
            let view = table.view_of(reading.lemma);
            if self.family == UNNAMED_VERB {
                return (own_event(reading.lemma).is_none() && !frames::valency(reading.lemma).is_some_and(|v| v.class == frames::VerbClass::Cognition)).then(|| legend::concept("Do")).flatten().filter(|_| roles.iter().all(|r| matches!(r, Role::Agent | Role::Theme | Role::Time)));
            }
            if self.family == ANY_VERB {
                return event_of(reading.lemma, view).filter(|_| carries(reading.lemma, view, roles));
            }
            let view = view?;
            (table.family_name(view) == self.family && roles.iter().all(|r| table.carried(view, *r).is_some())).then(|| table.concept(view))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::{classify, meaning, run, with_grammar};
    use super::super::{lower, native, recipe, set_native, Lowered};
    use meaning::Meaning;
    use crate::english::LanguageContext;

    /// The constructions of the general templates of `chart-1.ron`: a statement, a question or an order with any verb.
    const TEMPLATES: [&str; 17] = [
        "no-object-statement", "do-statement", "modal-statement", "perfect-statement", "progressive-statement", "passive-statement",
        "copula-statement", "do-question", "modal-question", "perfect-question", "progressive-question", "wh-copula-question",
        "copula-question", "subject-question", "subject-copula-question", "command", "negative-command",
    ];

    /// Lines beside the examples: each is parsed by every template, and where a recipe reads it the older readers must agree.
    const EXTRA: [&str; 24] = [
        "I am walking.", "I was selling bread.", "I have lost the axe.", "I haven't lost the axe.", "Have you lost the axe?",
        "Are you selling bread?", "Do you sell bread?", "Did you sell bread yesterday?", "Take the axe.", "Please take the axe.",
        "Don't take the axe.", "Who sells bread?", "Who sold bread today?", "Who is at the inn?", "Where is the baker?",
        "Is the bread not good?", "I had no bread.", "She has no bread.", "He does not sell bread.", "I do sell bread.",
        "The baker is at the market.", "Is the axe at the inn?", "He doesn't want the axe.", "Where was the baker yesterday?",
    ];

    /// Lines whose older message is wrong for the line (a time read as a quality): the recipe says it right, and the line is
    /// listed with both messages in `gates/W8-anyverb.tsv`.
    const OLD_FAULTS: [&str; 2] = ["Where was the baker yesterday?", "Who was at the market yesterday?"];

    /// The message spelled with the certainty of a statement: the reader hears a question's certainty from its act.
    fn same_certainty(m: crate::mcl::Message) -> String {
        crate::mcl::Message { certainty: crate::mcl::Certainty::Sure, ..m }.spell().replace('\n', " | ")
    }

    /// For every example of the templates: the message of the older readers (the native switch off), and the message of the
    /// recipe alone, or why it gave none. A recipe that reads a line must give what the older readers give, unless the
    /// older reading is a known fault (listed in `gates/W8-anyverb.tsv`).
    #[test]
    fn a_recipe_of_a_template_reads_what_the_older_readers_read() {
        let cx = LanguageContext::everything();
        let mut rows = Vec::new();
        with_grammar(|g| {
            for c in g.constructions().iter().filter(|c| TEMPLATES.contains(&c.name.as_str())) {
                for line in c.examples.iter().map(String::as_str).chain(EXTRA) {
                    let words = classify(line);
                    let out = run(g, line, &words).outcome;
                    for p in out.parses.iter().filter(|p| g.constructions()[p.construction].name == c.name) {
                        let new = match &*recipe(c) {
                            Ok(Some(r)) => match lower(r, &p.tree, &words) {
                                Lowered::Meaning(m) => same_certainty(m),
                                other => format!("- ({other:?})").chars().take(40).collect(),
                            },
                            _ => "- (no recipe)".to_string(),
                        };
                        set_native(false);
                        let old = match meaning::of(g, p, &words, line, &cx) {
                            Ok(Meaning::Reading(_, m)) => same_certainty(m),
                            _ => "-".to_string(),
                        };
                        set_native(true);
                        rows.push(format!("{}\t{}\t{}\t{}", c.name, line, old, new));
                    }
                }
            }
        })
        .expect("the English grammar compiles");
        assert!(native());
        for row in &rows {
            eprintln!("ROW\t{row}");
        }
        let wrong: Vec<&String> = rows
            .iter()
            .filter(|r| {
                let f: Vec<&str> = r.split('\t').collect();
                !f[3].starts_with('-') && f[2] != "-" && f[2] != f[3] && !OLD_FAULTS.contains(&f[1])
            })
            .collect();
        assert!(wrong.is_empty(), "a recipe reads another message than the older readers: {wrong:#?}");
    }
}
