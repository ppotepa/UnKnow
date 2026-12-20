//! Roles from valency, and every kind of question (docs/lingua.md#crates-and-code, packet 5L3).
//!
//! A clause of a line is given its roles: who does it (agent), to what (theme, patient), where,
//! when, to whom, and for a question the one role that is asked. The verb's valency
//! ([`super::frames::valency`], packet 3L6) says which complement fills which role: a noun phrase
//! after "give" is the recipient or the theme by its pattern, a "to" phrase the recipient, "in the
//! shop" the place of "live". The verb group is read by [`super::chunk::read_verb_group`], the
//! composer's own tables run backwards.
//!
//! The questions: who, what, which (selection), whose (owner), where, when, why; "what time" (a
//! time point), "what kind of" (a kind), "how long" (duration), "how far" (distance), "how often"
//! (frequency), "how much" and "how many" (amount and count), "how" before an operator (manner),
//! "what do you think of X" (opinion), "what is X like" (quality), and yes-or-no.
//!
//! The result is a [`Roles`]: spans of words with their roles, so that the reader
//! ([`super::read`]) can turn them into a reading, or say which concept the legend lacks. Nothing
//! is made up here: a line that is not a clause with a verb group and a question shape gives none.

use std::ops::Range;

use super::chunk::read_verb_group;
use super::frames::{valency, Comp, VerbClass};
use super::lexicon as lex;
use super::morph::{analyse, Cat, Features, VForm};
use super::plan::VerbGroup;
use super::token::{tokenize, TK};

/// A role of a clause. The first fourteen are the roles of MCL; the rest are the roles an English
/// clause has that MCL carries in another way (the owner is a property of the thing, the manner a
/// quality of the event).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Role {
    Agent,
    Patient,
    Theme,
    Recipient,
    Source,
    Goal,
    Place,
    Time,
    Instrument,
    Cause,
    Purpose,
    Amount,
    Quality,
    Topic,
    Beneficiary,
    Side,
    Manner,
    Owner,
}

impl From<crate::mcl::Role> for Role {
    fn from(r: crate::mcl::Role) -> Role {
        use crate::mcl::Role as M;
        match r {
            M::Agent => Role::Agent,
            M::Patient => Role::Patient,
            M::Theme => Role::Theme,
            M::Recipient => Role::Recipient,
            M::Source => Role::Source,
            M::Goal => Role::Goal,
            M::Place => Role::Place,
            // the role filler has no "until": a time is the nearest (6L8)
            M::Time | M::Until => Role::Time,
            M::Instrument => Role::Instrument,
            M::Cause => Role::Cause,
            M::Purpose => Role::Purpose,
            M::Amount => Role::Amount,
            M::Quality => Role::Quality,
            M::Topic => Role::Topic,
            M::Beneficiary => Role::Beneficiary,
            M::Side => Role::Side,
        }
    }
}

/// What a question asks.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Asked {
    /// Who: a person in a role (the agent when the subject is asked, else the patient).
    Who(Role),
    /// What, where, when, why: the role.
    Role(Role),
    /// "Which bread", "what day": one of a kind, the noun's words.
    Selection(Range<usize>),
    /// "Whose bread": the owner of the thing, the noun's words.
    Owner(Range<usize>),
    /// "What time": the point of time.
    TimePoint,
    /// "What kind of bread": the kind, the noun's words after "of".
    Kind(Option<Range<usize>>),
    /// "How long": the length of time.
    Duration,
    /// "How far": the distance.
    Distance,
    /// "How often": the frequency.
    Frequency,
    /// "How much": the amount.
    Amount,
    /// "How many": the count, with the noun's words when given.
    Count(Option<Range<usize>>),
    /// "How" before an operator: the manner or state ("How are you?", "How is the weather?").
    Manner,
    /// "What do you think of X?": what the one asked thinks of the topic.
    Opinion,
    /// "What is X like?": the quality of the subject.
    Like,
}

/// Where a role is filled: the role and the words.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Filled {
    pub role: Role,
    pub span: Range<usize>,
}

/// A line read for its roles.
#[derive(Clone, PartialEq, Debug)]
pub struct Roles {
    /// The words of the line, lower case, with no punctuation.
    pub words: Vec<String>,
    /// Whether each word was written with a capital that is not the first word's.
    pub cap: Vec<bool>,
    /// The mark that ends the line.
    pub mark: Option<char>,
    /// The operator of an inverted question ("do", "is", "will").
    pub op: Option<String>,
    /// The lemma of the main verb; "be" when only the copula is there.
    pub lemma: Option<String>,
    pub class: Option<VerbClass>,
    /// The verb group, when the composer's tables read it.
    pub group: Option<VerbGroup>,
    /// The subject's words.
    pub subject: Option<Range<usize>>,
    /// A yes-or-no question: no question word, the operator first.
    pub yes_no: bool,
    /// What the question asks, for a question with a question word.
    pub asked: Option<Asked>,
    /// The roles the words fill, in order of the words.
    pub filled: Vec<Filled>,
}

impl Roles {
    /// The words of a span, joined.
    pub fn text(&self, r: &Range<usize>) -> String {
        self.words[r.clone()].join(" ")
    }

    /// The words of a span as the line wrote them, for a name.
    pub fn name(&self, r: &Range<usize>) -> String {
        self.words[r.clone()]
            .iter()
            .map(|w| {
                let mut c = w.chars();
                c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
            })
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// The span that fills a role.
    pub fn get(&self, role: Role) -> Option<&Range<usize>> {
        self.filled.iter().find(|f| f.role == role).map(|f| &f.span)
    }

    /// Whether a span is a name: a capitalised word that is not the first of the line.
    pub fn is_name(&self, r: &Range<usize>) -> bool {
        r.clone().all(|i| self.cap[i])
    }
}

const AUX: [&str; 22] = [
    "do", "does", "did", "is", "are", "am", "was", "were", "have", "has", "had", "will", "would", "can", "could", "may", "might", "must",
    "should", "shall", "be", "been",
];
/// The pronouns that stand as a whole noun group; "somebody" and its kin are one, as "Does somebody buy bread?" needs.
const PRON: [&str; 14] = ["i", "you", "he", "she", "it", "we", "they", "there", "this", "that", "someone", "somebody", "anyone", "anybody"];
const DET: [&str; 15] = ["the", "a", "an", "my", "your", "his", "her", "its", "our", "their", "this", "that", "these", "those", "some"];
const PREP: [&str; 13] = ["alongside", "against", "in", "at", "on", "to", "for", "from", "with", "about", "of", "by", "into"];
/// Adverbs of place and time that fill a role by themselves.
const ADV_PLACE: [&str; 3] = ["here", "there", "nearby"];
const ADV_TIME: [&str; 9] = ["now", "today", "tomorrow", "yesterday", "tonight", "later", "these days", "lately", "recently"];
/// Verbs of the weather: their subject is the empty "it".
pub const WEATHER_VERBS: [&str; 2] = ["rain", "snow"];

fn is_aux(w: &str) -> bool {
    AUX.contains(&w)
}

fn is_prep(w: &str) -> bool {
    PREP.contains(&w)
}

/// The lemma of a verb form of the composer's tables, when the word is one.
fn verb_lemma(w: &str) -> Option<&'static str> {
    analyse(w).iter().find(|a| a.cat == Cat::Verb).map(|a| a.lemma)
}

fn verb_form(w: &str) -> Option<VForm> {
    analyse(w).iter().find_map(|a| match (a.cat, a.features) {
        (Cat::Verb, Features::Verb(f)) => Some(f),
        _ => None,
    })
}

fn is_noun(w: &str) -> bool {
    lex::lookup(w).noun.is_some() || analyse(w).iter().any(|a| a.cat == Cat::Noun) || SEASON_WORDS.contains(&w) || OTHER_NOUNS.contains(&w)
}

/// Words of a question about time and weather that the lexicon does not carry yet (5L7 will).
pub const SEASON_WORDS: [&str; 5] = ["season", "spring", "summer", "autumn", "winter"];
const OTHER_NOUNS: [&str; 9] = ["weather", "rain", "snow", "time", "family", "way", "kind", "sort", "day"];

/// Where a noun group ends, when one starts at `i`: a pronoun, a name, a determiner and nouns, a
/// bare noun.
fn np_end(w: &[&str], cap: &[bool], i: usize) -> Option<usize> {
    let t = *w.get(i)?;
    if PRON.contains(&t) && !DET.contains(&t) {
        return Some(i + 1);
    }
    if cap[i] {
        let mut j = i + 1;
        while j < w.len() && cap[j] {
            j += 1;
        }
        return Some(j);
    }
    if DET.contains(&t) {
        // this and that alone are pronouns
        let mut j = i + 1;
        while j < w.len() && j < i + 4 && !is_aux(w[j]) && !is_prep(w[j]) && !PRON.contains(&w[j]) && !DET.contains(&w[j]) {
            // a verb form after the first noun starts the verb group
            if j > i + 1 && verb_form(w[j]).is_some() && !is_noun(w[j]) {
                break;
            }
            // "the bread fresh": a quality after the noun is the complement
            if j > i + 1 && lex::QUALITY_WORDS.iter().any(|(q, _)| *q == w[j]) {
                break;
            }
            j += 1;
        }
        return if j > i + 1 {
            Some(j)
        } else if matches!(t, "this" | "that") {
            Some(i + 1)
        } else {
            None
        };
    }
    if is_noun(t) && !is_aux(t) {
        return Some(i + 1);
    }
    None
}

/// The question word phrase at the start of the line: what it asks and where it ends.
fn wh_phrase(w: &[&str], cap: &[bool]) -> Option<(Asked, usize)> {
    let at = |k: usize| w.get(k).copied().unwrap_or("");
    Some(match at(0) {
        "who" | "whom" => (Asked::Who(Role::Patient), 1),
        "where" => (Asked::Role(Role::Place), 1),
        "when" => (Asked::Role(Role::Time), 1),
        "why" => (Asked::Role(Role::Cause), 1),
        "whose" => {
            let e = np_end(w, cap, 1).filter(|e| *e > 1 && !PRON.contains(&at(1)))?;
            (Asked::Owner(1..e), e)
        }
        "which" => {
            let e = np_end(w, cap, 1).filter(|_| !PRON.contains(&at(1)) && !is_aux(at(1)))?;
            if at(1) == "way" {
                // "Which way is the well?": the way to a place
                (Asked::Role(Role::Place), e)
            } else {
                (Asked::Selection(1..e), e)
            }
        }
        "what" => match at(1) {
            "time" => (Asked::TimePoint, 2),
            "kind" | "sort" if at(2) == "of" => {
                let e = np_end(w, cap, 3);
                (Asked::Kind(e.map(|e| 3..e)), e.unwrap_or(3))
            }
            // "What day of the week is it?": the week is what is selected
            "day" if at(2) == "of" && at(3) == "the" && at(4) == "week" => (Asked::Selection(4..5), 5),
            n if !is_aux(n) && !n.is_empty() && !PRON.contains(&n) && !DET.contains(&n) && is_noun(n) && !is_prep(n) => {
                (Asked::Selection(1..2), 2)
            }
            _ => (Asked::Role(Role::Theme), 1),
        },
        "how" => match at(1) {
            "long" => (Asked::Duration, 2),
            "far" => (Asked::Distance, 2),
            "often" => (Asked::Frequency, 2),
            "much" => (Asked::Amount, 2),
            "many" => {
                let e = np_end(w, cap, 2).filter(|_| !is_aux(at(2)));
                (Asked::Count(e.map(|e| 2..e)), e.unwrap_or(2))
            }
            o if is_aux(o) => (Asked::Manner, 1),
            _ => return None,
        },
        _ => return None,
    })
}

/// The kinds of complement of a verb group's rest, with their words.
pub(super) enum Comps {
    Np(Range<usize>),
    Pp(&'static str, Range<usize>),
    Adj(Range<usize>),
    Place(Range<usize>),
    Time(Range<usize>),
}

fn prep_name(w: &str) -> &'static str {
    PREP.iter().copied().find(|p| *p == w).unwrap_or("")
}

fn comp_of(p: &str) -> Option<Comp> {
    Some(match p {
        "to" => Comp::PpTo,
        "for" => Comp::PpFor,
        "about" | "of" => Comp::PpAbout,
        "from" => Comp::PpFrom,
        "with" => Comp::PpWith,
        "against" => Comp::PpAgainst,
        "alongside" => Comp::PpAlongside,
        "at" => Comp::PpAt,
        "in" => Comp::PpIn,
        "on" => Comp::PpOn,
        _ => return None,
    })
}

/// The role of a complement a verb's patterns do not name.
fn default_role(p: &str) -> Role {
    match p {
        "in" | "at" | "on" => Role::Place,
        "to" | "into" => Role::Goal,
        "from" => Role::Source,
        "for" => Role::Purpose,
        "with" => Role::Instrument,
        "about" | "of" => Role::Topic,
        _ => Role::Theme,
    }
}

/// A line read for its roles, or none when it is not a clause of a question shape.
pub fn assign(text: &str) -> Option<Roles> {
    let toks = tokenize(text);
    let mut words: Vec<String> = Vec::new();
    let mut cap: Vec<bool> = Vec::new();
    let mut mark = None;
    for t in &toks {
        if mark.is_some() && matches!(t.k, TK::Word | TK::Num(_)) {
            // more than one sentence: not this reader's
            return None;
        }
        match t.k {
            TK::Word | TK::Num(_) => {
                cap.push(t.cap && !words.is_empty());
                words.push(t.t.clone());
            }
            TK::Punct(p @ ('.' | '!' | '?')) => mark = Some(p),
            _ => {}
        }
    }
    if words.is_empty() {
        return None;
    }
    let w: Vec<&str> = words.iter().map(String::as_str).collect();
    let mut asked = None;
    let mut i = 0;
    if let Some((a, e)) = wh_phrase(&w, &cap) {
        asked = Some(a);
        i = e;
    } else if !is_aux(w[0]) {
        return None;
    }
    let yes_no = asked.is_none();
    let mut r = Roles {
        words: words.clone(),
        cap: cap.clone(),
        mark,
        op: None,
        lemma: None,
        class: None,
        group: None,
        subject: None,
        yes_no,
        asked,
        filled: Vec::new(),
    };
    // the operator and the subject
    let mut verb_at = i;
    if i < w.len() && is_aux(w[i]) {
        r.op = Some(w[i].to_string());
        match np_end(&w, &cap, i + 1).filter(|e| *e > i + 1) {
            Some(e) => {
                r.subject = Some(i + 1..e);
                verb_at = e;
            }
            None => {
                // "Which bread is fresh?": the question phrase is the subject
                verb_at = i + 1;
                r.subject = None;
            }
        }
    }
    // the verb words
    let mut ve = verb_at;
    while ve < w.len() && (is_aux(w[ve]) || (verb_form(w[ve]).is_some() && !(ve > verb_at && is_noun(w[ve]) && !is_aux(w[ve - 1])))) {
        ve += 1;
        // a verb form is followed by a complement, not by another verb, unless an auxiliary came first
        if ve < w.len() && !is_aux(w[ve - 1]) && verb_form(w[ve - 1]).is_some() && !matches!(verb_form(w[ve - 1]), Some(VForm::Participle | VForm::Past | VForm::Ing)) {
            break;
        }
    }
    let ops_be = r.op.as_deref().is_some_and(|o| matches!(o, "is" | "are" | "am" | "was" | "were"));
    let rest_start;
    if r.op.is_some() && r.subject.is_some() && ve == verb_at && !ops_be {
        // "Will it rain?" "Do you bake?": a bare verb the tables may not hold
        let v = w.get(verb_at).copied().unwrap_or("");
        if WEATHER_VERBS.contains(&v) {
            r.lemma = Some(v.to_string());
            rest_start = verb_at + 1;
        } else {
            rest_start = verb_at;
        }
    } else {
        rest_start = ve;
    }
    // "What is Anna like?": the preposition "like" after the copula
    if ops_be && matches!(r.asked, Some(Asked::Role(Role::Theme))) && w.get(verb_at) == Some(&"like") && verb_at + 1 == w.len() {
        r.asked = Some(Asked::Like);
        r.lemma = Some("be".into());
        r.class = Some(VerbClass::Stative);
        r.filled.push(Filled { role: Role::Theme, span: r.subject.clone()? });
        return Some(r);
    }
    // the lemma and the group
    if r.lemma.is_none() {
        let verbs = &w[verb_at..rest_start];
        let main = verbs.iter().rev().find_map(|v| verb_lemma(v)).or_else(|| ops_be.then_some("be"));
        let main = main.or(match r.op.as_deref() {
            Some("is" | "are" | "am" | "was" | "were") => Some("be"),
            Some("have" | "has" | "had") if verbs.is_empty() => Some("have"),
            _ => None,
        });
        // an auxiliary alone is the verb "be" or "have": "Do you have", "Is it"
        r.lemma = match (main, verbs.last().copied()) {
            (Some(m), _) => Some(m.to_string()),
            _ => None,
        };
        if let (Some(op), Some(_)) = (r.op.as_deref(), r.subject.clone()) {
            let mut toks: Vec<&str> = vec![op];
            toks.extend(verbs);
            r.group = read_verb_group(&toks).into_iter().next().map(|v| v.group);
        }
    }
    if r.lemma.is_none() && r.op.is_none() {
        return None;
    }
    // "have you lived": the main verb is the last verb word; a lone "have" is the verb "have"
    if r.lemma.as_deref() == Some("have") && w.get(verb_at..rest_start).is_some_and(|v| v.len() > 1) {
        r.lemma = w[verb_at..rest_start].iter().rev().find_map(|v| verb_lemma(v)).map(str::to_string);
    }
    r.class = r.lemma.as_deref().and_then(valency).map(|v| v.class);
    // the complements
    let mut comps: Vec<Comps> = Vec::new();
    let mut k = rest_start;
    while k < w.len() {
        let t = w[k];
        if ADV_PLACE.contains(&t) {
            comps.push(Comps::Place(k..k + 1));
            k += 1;
        } else if ADV_TIME.contains(&t) {
            comps.push(Comps::Time(k..k + 1));
            k += 1;
        } else if t == "every" && w.get(k + 1) == Some(&"day") {
            // "Does Kana buy bread every day?": the frequency is a time of the habit
            comps.push(Comps::Time(k..k + 2));
            k += 2;
        } else if is_prep(t) {
            let e = np_end(&w, &cap, k + 1)?;
            comps.push(Comps::Pp(prep_name(t), k + 1..e));
            k = e;
        } else if let Some(e) = np_end(&w, &cap, k) {
            comps.push(Comps::Np(k..e));
            k = e;
        } else if lex::QUALITY_WORDS.iter().any(|(q, _)| *q == t) || matches!(t, "far" | "near" | "late" | "early" | "good" | "bad" | "fine" | "ready") {
            comps.push(Comps::Adj(k..k + 1));
            k += 1;
        } else {
            return None;
        }
    }
    fill(&mut r, &comps)?;
    Some(r)
}

/// Fills the roles from the subject and the complements, by the verb's valency.
pub(super) fn fill(r: &mut Roles, comps: &[Comps]) -> Option<()> {
    if let Some(s) = r.subject.clone() {
        r.filled.push(Filled { role: Role::Agent, span: s });
    }
    // the question word is the subject when no subject follows the operator
    if r.subject.is_none() {
        if let Some(Asked::Who(role)) = r.asked.as_mut() {
            *role = Role::Agent;
        }
    }
    // the question phrase fills a role of its own
    match r.asked.clone() {
        Some(Asked::Selection(n) | Asked::Owner(n)) => r.filled.push(Filled { role: Role::Theme, span: n }),
        Some(Asked::Kind(Some(n))) => r.filled.push(Filled { role: Role::Theme, span: n }),
        Some(Asked::Count(Some(n))) => r.filled.push(Filled { role: Role::Theme, span: n }),
        _ => {}
    }
    let mut seen_np = false;
    let kinds: Vec<Comp> = comps
        .iter()
        .filter_map(|c| match c {
            Comps::Np(_) => {
                let k = if seen_np { Comp::Np2 } else { Comp::Np };
                seen_np = true;
                Some(k)
            }
            Comps::Pp(p, _) => comp_of(p),
            Comps::Adj(_) => Some(Comp::Adj),
            _ => None,
        })
        .collect();
    let pattern = r.lemma.as_deref().and_then(valency).and_then(|v| {
        v.patterns.iter().find(|p| p.comps == kinds.as_slice()).or_else(|| v.patterns.iter().find(|p| p.comps.starts_with(&kinds[..kinds.len().min(1)]) && !kinds.is_empty()))
    });
    let mut n = 0;
    for c in comps {
        let (span, kind_role, def) = match c {
            Comps::Place(s) => (s.clone(), Some(Role::Place), Role::Place),
            Comps::Time(s) => (s.clone(), Some(Role::Time), Role::Time),
            Comps::Np(s) => (s.clone(), None, Role::Theme),
            Comps::Pp("alongside", _) if !pattern.is_some_and(|p| p.comps.get(n) == Some(&Comp::PpAlongside)) => return None,
            Comps::Pp("against", _) if !pattern.is_some_and(|p| p.comps.get(n) == Some(&Comp::PpAgainst)) => return None,
            Comps::Pp(p, s) => (s.clone(), None, default_role(p)),
            Comps::Adj(s) => (s.clone(), None, Role::Quality),
        };
        let role = match kind_role {
            Some(x) => x,
            None => {
                let from_pattern = pattern.and_then(|p| p.roles.get(n)).map(|x| Role::from(*x));
                n += 1;
                // a pattern that has fewer roles than the line has complements gives the default
                match (from_pattern, c) {
                    (Some(x), Comps::Pp(p, _)) if matches!(p, &"about" | &"of") && x == Role::Topic => x,
                    (Some(x), Comps::Pp(p, _)) if default_role(p) != Role::Theme && x == Role::Theme => default_role(p),
                    (Some(x), _) => x,
                    (None, _) => def,
                }
            }
        };
        let role = if let Comps::Pp(prep, _) = c {
            let word = &r.words[span.end - 1];
            let person = r.cap[span.end - 1] || word.chars().next().is_some_and(char::is_uppercase)
                || matches!(word.as_str(), "me" | "you" | "him" | "her" | "them" | "us")
                || lex::lookup(word).noun.is_some_and(|(concept, _)| lex::is_person(concept));
            if person {
                let table = super::families::families();
                if r.lemma.as_deref().and_then(|lemma| table.view_of(lemma))
                    .and_then(|view| super::attach::open_ways(view, prep, super::families::Kind::Person)).is_some()
                {
                    return None;
                }
                r.lemma.as_deref().and_then(|lemma| table.view_of(lemma)).and_then(|view| {
                    let matched = table.role_of(view, prep, super::families::Kind::Person)?;
                    table.carrier(view, matched.role)
                }).map(Role::from).unwrap_or(role)
            } else {
                role
            }
        } else {
            role
        };
        r.filled.push(Filled { role, span });
    }
    // "Who did you give the bread?": the person asked is the recipient the verb's pattern leaves open
    if let Some(Asked::Who(Role::Patient)) = r.asked {
        let open = r.lemma.as_deref().and_then(valency).and_then(|v| {
            v.patterns.iter().flat_map(|p| p.roles.iter()).map(|x| Role::from(*x)).find(|x| matches!(x, Role::Recipient) && r.get(*x).is_none())
        });
        if let Some(role) = open {
            r.asked = Some(Asked::Who(role));
        }
    }
    // the opinion: "what do you think of X": the thing thought of is the topic
    if r.lemma.as_deref() == Some("think") && matches!(r.asked, Some(Asked::Role(Role::Theme))) && r.get(Role::Topic).is_some() {
        r.asked = Some(Asked::Opinion);
    }
    Some(())
}

