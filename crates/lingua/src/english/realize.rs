//! Realization: from a speech plan to text, within a person's own words.
//!
//! The text is composed from parts (subject, verb group, objects, places,
//! times, reasons), never taken from a table of whole lines. A concept the
//! speaker cannot say is replaced by a known, more general one; when there is
//! none, the role it filled is reported as lost.

use super::lexicon::{self as lex, Form};
use super::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Per {
    First,
    Second,
    Third,
    Plural,
}

struct Subj {
    text: String,
    per: Per,
}

struct R<'a> {
    cx: &'a LanguageContext,
    used: Vec<Concept>,
    lost: Vec<Role>,
    curt: bool,
}

/// Who carries the quantity and owner of a clause.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Holder {
    Thing,
    Agent,
    Nobody,
}

fn holder(c: &Content) -> Holder {
    if matches!(c.thing, Arg::Thing { .. }) {
        Holder::Thing
    } else if matches!(c.agent, Arg::Thing { .. }) {
        Holder::Agent
    } else {
        Holder::Nobody
    }
}

fn real_arg(a: &Arg) -> bool {
    !matches!(a, Arg::None | Arg::Unknown | Arg::Asked)
}

const DITRANSITIVE: [Concept; 5] = [Concept::Give, Concept::Tell, Concept::Bring, Concept::Sell, Concept::Lend];
const SOURCE: [Concept; 3] = [Concept::Borrow, Concept::Buy, Concept::Take];

fn starts_with_vowel(s: &str) -> bool {
    s.chars().next().is_some_and(|c| matches!(c, 'a' | 'e' | 'i' | 'o' | 'u'))
}

fn cap_first(s: &str) -> String {
    let mut ch = s.chars();
    match ch.next() {
        Some(f) => f.to_uppercase().chain(ch).collect(),
        None => String::new(),
    }
}

impl<'a> R<'a> {
    fn lose(&mut self, r: Role) {
        if !self.lost.contains(&r) {
            self.lost.push(r);
        }
    }

    /// The concept itself or the nearest more general one that can be said.
    fn avail(&mut self, c: Concept) -> Option<Concept> {
        let mut cur = Some(c);
        while let Some(k) = cur {
            if self.cx.says.binary_search(&k).is_ok() {
                if !self.used.contains(&k) {
                    self.used.push(k);
                }
                return Some(k);
            }
            cur = lex::general(k);
        }
        None
    }

    fn contract(&self, aux: &str, neg: bool) -> String {
        if !neg {
            return aux.to_string();
        }
        if self.curt {
            return if aux == "cannot" { aux.to_string() } else { format!("{aux} not") };
        }
        match aux {
            "am" => "am not".into(),
            "will" => "won't".into(),
            "can" => "can't".into(),
            "cannot" => "cannot".into(),
            a => format!("{a}n't"),
        }
    }

    // ---- words for args ----

    fn possessive(&mut self, owner: &Arg) -> Option<String> {
        Some(match owner {
            Arg::Speaker => "my".into(),
            Arg::Addressee => "your".into(),
            Arg::Third(0) => "his".into(),
            Arg::Third(1) => "her".into(),
            Arg::Third(2) => "its".into(),
            Arg::Third(3) => "their".into(),
            Arg::Third(_) => "our".into(),
            Arg::Name(n) => format!("{n}'s"),
            Arg::Asked => "whose".into(),
            Arg::Thing { .. } => format!("{}'s", self.np(owner, None, &Arg::None, false)?),
            _ => return None,
        })
    }

    fn pronoun(arg: &Arg, subject: bool) -> Option<Subj> {
        let (t, per) = match arg {
            Arg::Speaker => (if subject { "I" } else { "me" }, Per::First),
            Arg::Addressee => ("you", Per::Second),
            Arg::Third(0) => (if subject { "he" } else { "him" }, Per::Third),
            Arg::Third(1) => (if subject { "she" } else { "her" }, Per::Third),
            Arg::Third(2) => ("it", Per::Third),
            Arg::Third(3) => (if subject { "they" } else { "them" }, Per::Plural),
            Arg::Third(_) => (if subject { "we" } else { "us" }, Per::Plural),
            _ => return None,
        };
        Some(Subj { text: t.to_string(), per })
    }

    /// A noun phrase, or none when it cannot be said.
    fn np(&mut self, arg: &Arg, qty: Option<u32>, owner: &Arg, subject: bool) -> Option<String> {
        match arg {
            Arg::Name(n) => Some(n.clone()),
            Arg::Thing { concept, det, .. } => {
                let concept = self.avail(*concept)?;
                let e = lex::entry(concept);
                let asked_owner = *owner == Arg::Asked;
                let plural = match qty {
                    Some(n) => n != 1,
                    None => *det == Det::Bare && !e.mass && !asked_owner,
                };
                let loaf = concept == Concept::Bread && (qty.is_some() || *det == Det::A);
                let noun: String = if loaf {
                    (if plural { "loaves" } else { "loaf" }).to_string()
                } else {
                    lex::noun_word(concept, plural && !e.mass).to_string()
                };
                let (unit, noun) = match qty {
                    Some(_) if e.mass && !loaf => (Some(if plural { "pieces of" } else { "piece of" }), noun),
                    _ => (None, noun),
                };
                let mut parts: Vec<String> = Vec::new();
                let head: Option<String> = if real_arg(owner) || asked_owner {
                    Some(self.possessive(owner)?)
                } else {
                    let d = match det {
                        Det::Bare => None,
                        Det::A if qty.is_some() || (e.mass && !loaf) => None,
                        Det::A => Some("a"),
                        Det::The => Some("the"),
                        Det::This => Some(if plural { "these" } else { "this" }),
                        Det::That => Some(if plural { "those" } else { "that" }),
                        Det::My => Some("my"),
                        Det::Your => Some("your"),
                        Det::His => Some("his"),
                        Det::Her => Some("her"),
                        Det::Their => Some("their"),
                        Det::Some => Some("some"),
                    };
                    d.map(str::to_string)
                };
                let q = qty.map(lex::say_number);
                let after = match (&q, unit) {
                    (Some(q), Some(u)) => format!("{q} {u} {noun}"),
                    (Some(q), None) => format!("{q} {noun}"),
                    (None, _) => noun,
                };
                if let Some(h) = head {
                    parts.push(h);
                }
                parts.push(after);
                let mut s = parts.join(" ");
                if let Some(rest) = s.strip_prefix("a ") {
                    if starts_with_vowel(rest) {
                        s = format!("an {rest}");
                    }
                }
                Some(s)
            }
            Arg::Unknown => None,
            _ => Self::pronoun(arg, subject).map(|s| s.text),
        }
    }

    fn subject(&mut self, c: &Content) -> Option<Subj> {
        let h = holder(c) == Holder::Agent;
        match &c.agent {
            Arg::Thing { det, concept, .. } => {
                let qty = if h { c.qty } else { None };
                let owner = if h { c.owner.clone() } else { Arg::None };
                let plural = match qty {
                    Some(n) => n != 1,
                    None => {
                        *det == Det::Bare && !lex::entry(*concept).mass && owner != Arg::Asked
                    }
                };
                let text = self.np(&c.agent, qty, &owner, true)?;
                Some(Subj { text, per: if plural { Per::Plural } else { Per::Third } })
            }
            Arg::Name(n) => Some(Subj { text: n.clone(), per: Per::Third }),
            a => Self::pronoun(a, true),
        }
    }

    // ---- times and places ----

    fn time_text(&mut self, t: &Time, inner: bool) -> Option<String> {
        Some(match t {
            Time::None => return None,
            Time::Now => "now".into(),
            Time::Later => "later".into(),
            Time::Today => {
                self.avail(Concept::Today)?;
                "today".into()
            }
            Time::Tomorrow => {
                self.avail(Concept::Tomorrow)?;
                "tomorrow".into()
            }
            Time::Yesterday => {
                self.avail(Concept::Yesterday)?;
                "yesterday".into()
            }
            Time::Day(n) => {
                self.exact(Concept::Day)?;
                if inner {
                    format!("day {n}")
                } else {
                    format!("on day {n}")
                }
            }
            Time::Until(t) => format!("until {}", self.time_text(t, true)?),
        })
    }

    fn prep_for(&self, c: &Content, place: &Arg) -> &'static str {
        if matches!(c.pred, Concept::Go | Concept::Come) {
            return "to";
        }
        let thing_is_road = matches!(c.thing, Arg::Thing { concept: Concept::Road, .. });
        match place {
            Arg::Thing { concept, .. } => {
                if thing_is_road && matches!(c.pred, Concept::Build | Concept::Make) {
                    return "through";
                }
                match concept {
                    Concept::Table | Concept::Bed | Concept::Road => "on",
                    Concept::Room | Concept::Forest | Concept::Town | Concept::Field | Concept::River | Concept::Workshop => "in",
                    _ => "at",
                }
            }
            _ => "at",
        }
    }

    fn place_text(&mut self, c: &Content) -> Option<String> {
        if !real_arg(&c.place) {
            return None;
        }
        let prep = self.prep_for(c, &c.place);
        match self.np(&c.place, None, &Arg::None, false) {
            Some(p) => Some(format!("{prep} {p}")),
            None => {
                self.lose(Role::Place);
                None
            }
        }
    }

    fn coins_text(&mut self, n: u32) -> Option<String> {
        if self.exact(Concept::Coin).is_none() {
            self.lose(Role::Qty);
            return None;
        }
        Some(format!("{} {}", n, if n == 1 { "coin" } else { "coins" }))
    }

    /// The reason, time and place that close a clause.
    fn tail(&mut self, c: &Content, parts: &mut Vec<String>, with_place: bool) {
        if with_place {
            if let Some(p) = self.place_text(c) {
                parts.push(p);
            }
        }
        if c.time != Time::None {
            match self.time_text(&c.time, false) {
                Some(t) => parts.push(t),
                None => self.lose(Role::Time),
            }
        }
        if let Some(r) = &c.reason {
            if let Some(t) = self.decl(r, None) {
                parts.push(format!("because {t}"));
            }
        }
    }

    // ---- verbs ----

    fn do_aux(per: Per, past: bool) -> &'static str {
        if past {
            "did"
        } else if per == Per::Third {
            "does"
        } else {
            "do"
        }
    }

    fn be_aux(per: Per, past: bool) -> &'static str {
        match (per, past) {
            (Per::First, false) => "am",
            (Per::First, true) | (Per::Third, true) => "was",
            (Per::Third, false) => "is",
            (_, true) => "were",
            (_, false) => "are",
        }
    }

    /// The things after the verb.
    fn objects(&mut self, c: &Content, pred: Concept) -> Vec<String> {
        let mut out = Vec::new();
        let h = holder(c) == Holder::Thing;
        let qty = if h { c.qty } else { None };
        let owner = if h { c.owner.clone() } else { Arg::None };
        if holder(c) == Holder::Nobody {
            if c.qty.is_some() {
                self.lose(Role::Qty);
            }
            if real_arg(&c.owner) {
                self.lose(Role::Owner);
            }
        }
        // a wanted or needed action
        if let Arg::Thing { concept, .. } = &c.thing {
            if concept.is_verb() && matches!(pred, Concept::Want | Concept::Need) {
                if let Some(v) = self.avail(*concept) {
                    let mut s = format!("to {}", lex::verb_word(v, Form::Base));
                    if real_arg(&c.patient) {
                        match self.np(&c.patient, c.qty, &c.owner, false) {
                            Some(p) => s = format!("{s} {p}"),
                            None => self.lose(Role::Patient),
                        }
                    }
                    out.push(s);
                } else {
                    self.lose(Role::Thing);
                }
                if let Some(n) = c.coins {
                    if let Some(t) = self.coins_text(n) {
                        out.push(format!("for {t}"));
                    }
                }
                return out;
            }
        }
        let patient = if real_arg(&c.patient) {
            let p = self.np(&c.patient, None, &Arg::None, false);
            if p.is_none() {
                self.lose(Role::Patient);
            }
            p
        } else {
            None
        };
        let thing = if real_arg(&c.thing) {
            let t = self.np(&c.thing, qty, &owner, false);
            if t.is_none() {
                self.lose(Role::Thing);
                if qty.is_some() {
                    self.lose(Role::Qty);
                }
                if real_arg(&owner) {
                    self.lose(Role::Owner);
                }
            }
            t
        } else {
            None
        };
        let coins = c.coins.and_then(|n| self.coins_text(n));
        if pred == Concept::Pay {
            if let Some(p) = &patient {
                out.push(p.clone());
            }
            if let Some(k) = &coins {
                out.push(k.clone());
                if let Some(t) = &thing {
                    out.push(format!("for {t}"));
                }
            } else if let Some(t) = &thing {
                out.push(t.clone());
            }
            return out;
        }
        if SOURCE.contains(&pred) {
            if let Some(t) = &thing {
                out.push(t.clone());
            }
            if let Some(p) = &patient {
                out.push(format!("from {p}"));
            }
        } else if DITRANSITIVE.contains(&pred) || (pred == Concept::HelpV && thing.is_none()) {
            if let Some(p) = &patient {
                out.push(p.clone());
            }
            if let Some(t) = &thing {
                out.push(t.clone());
            }
        } else if pred == Concept::HelpV {
            if let Some(p) = &patient {
                out.push(p.clone());
            }
            if let Some(t) = &thing {
                out.push(format!("with {t}"));
            }
        } else {
            match (&thing, &patient) {
                (Some(t), Some(p)) => {
                    out.push(t.clone());
                    out.push(format!("for {p}"));
                }
                (Some(t), None) => out.push(t.clone()),
                (None, Some(p)) => out.push(p.clone()),
                (None, None) => {}
            }
        }
        if let Some(k) = coins {
            if thing.is_some() {
                out.push(format!("for {k}"));
            } else {
                out.push(k);
            }
        }
        out
    }

    // ---- clauses ----

    fn name_phrase(&mut self, c: &Content) -> Option<String> {
        self.exact(Concept::Name)?;
        let owner = if real_arg(&c.owner) { self.possessive(&c.owner)? } else { "the".to_string() };
        Some(format!("{owner} name"))
    }

    fn name_value(&mut self, c: &Content) -> Option<String> {
        match &c.thing {
            Arg::Asked => None,
            a => {
                let t = self.np(a, None, &Arg::None, false);
                if t.is_none() {
                    self.lose(Role::Thing);
                }
                t
            }
        }
    }

    /// A declarative clause: "I have bread", "I can sell you bread".
    fn decl(&mut self, c: &Content, modal: Option<&str>) -> Option<String> {
        let past = matches!(c.time, Time::Yesterday);
        if c.pred == Concept::Build && c.patient == Arg::Asked {
            return self.status_text(c);
        }
        if c.pred == Concept::Name {
            let np = self.name_phrase(c)?;
            let v = self.name_value(c)?;
            let aux = self.contract(Self::be_aux(Per::Third, past), c.neg);
            return Some(format!("{np} {aux} {v}"));
        }
        if c.pred == Concept::Be && c.agent == Arg::None && c.reason.is_some() {
            let mut parts = Vec::new();
            self.tail(c, &mut parts, false);
            return Some(parts.join(" "));
        }
        let subj = match self.subject(c) {
            Some(s) => s,
            None => {
                if real_arg(&c.agent) {
                    self.lose(Role::Agent);
                }
                let person = matches!(c.agent, Arg::Thing { concept, .. } if lex::is_person(concept));
                Subj { text: (if person { "someone" } else { "something" }).into(), per: Per::Third }
            }
        };
        let mut parts: Vec<String> = vec![subj.text.clone()];
        if c.pred == Concept::Cost {
            return self.decl_cost(c, past);
        }
        if c.pred == Concept::Be {
            let aux = self.contract(Self::be_aux(subj.per, past), c.neg);
            parts.push(aux);
            if real_arg(&c.thing) {
                let h = holder(c) == Holder::Thing;
                let t = self.np(&c.thing, if h { c.qty } else { None }, &if h { c.owner.clone() } else { Arg::None }, false);
                match t {
                    Some(t) => parts.push(t),
                    None => self.lose(Role::Thing),
                }
            }
            self.tail(c, &mut parts, true);
            return Some(parts.join(" "));
        }
        let verb = self.avail(c.pred)?;
        match modal {
            Some(m) => {
                parts.push(self.contract(m, c.neg));
                parts.push(lex::verb_word(verb, Form::Base).to_string());
            }
            None if c.neg => {
                parts.push(self.contract(Self::do_aux(subj.per, past), true));
                parts.push(lex::verb_word(verb, Form::Base).to_string());
            }
            None => {
                let f = if past {
                    Form::Past
                } else if subj.per == Per::Third {
                    Form::Third
                } else {
                    Form::Base
                };
                parts.push(lex::verb_word(verb, f).to_string());
            }
        }
        parts.extend(self.objects(c, c.pred));
        self.tail(c, &mut parts, true);
        Some(parts.join(" "))
    }

    /// A project's state said as an answer: the count of tiles in `qty` of
    /// `coins`, `neg` when none was heard of, `reason` when work stopped.
    fn status_text(&mut self, c: &Content) -> Option<String> {
        let noun = self.np(&Arg::Thing { concept: match c.thing { Arg::Thing { concept, .. } => concept, _ => Concept::Road }, det: Det::A, referent: None }, None, &Arg::None, false)?;
        let the = self.np(&c.thing, None, &Arg::None, true)?;
        Some(match (c.neg, c.qty, c.coins, &c.reason) {
            (true, _, _, _) => format!("I don't know of {noun}"),
            (_, _, _, Some(r)) => match &r.thing {
                Arg::Thing { concept, .. } => {
                    let tool = self.np(&Arg::Thing { concept: *concept, det: Det::A, referent: None }, None, &Arg::None, false)?;
                    format!("work stopped; nobody has {tool}")
                }
                _ => "work stopped".to_string(),
            },
            (_, Some(d), Some(n), None) if d >= n && n > 0 => format!("{the} is finished"),
            (_, Some(0), _, None) | (_, None, _, None) => "we have not started".to_string(),
            (_, Some(d), Some(n), None) => format!("we have laid {d} of {n} tiles"),
            (_, Some(d), None, None) => format!("we have laid {d} tiles"),
        })
    }

    fn decl_cost(&mut self, c: &Content, past: bool) -> Option<String> {
        let h = holder(c) == Holder::Thing;
        let (qty, owner) = if h { (c.qty, c.owner.clone()) } else { (None, Arg::None) };
        let plural = qty.is_some_and(|n| n != 1)
            || matches!(&c.thing, Arg::Thing { det: Det::Bare, concept, .. } if !lex::entry(*concept).mass && qty.is_none());
        let subj = match &c.thing {
            Arg::Thing { .. } => self.np(&c.thing, qty, &owner, true),
            a => Self::pronoun(a, true).map(|s| s.text),
        };
        let Some(subj) = subj else {
            self.lose(Role::Thing);
            return None;
        };
        let per = if plural || c.thing == Arg::Third(3) { Per::Plural } else { Per::Third };
        let coins = c.coins.and_then(|n| self.coins_text(n));
        let mut parts = vec![subj];
        match self.avail(Concept::Cost) {
            Some(v) => {
                if c.neg {
                    parts.push(self.contract(Self::do_aux(per, past), true));
                    parts.push(lex::verb_word(v, Form::Base).to_string());
                } else {
                    parts.push(lex::verb_word(v, if past { Form::Past } else if per == Per::Third { Form::Third } else { Form::Base }).to_string());
                }
            }
            None => parts.push(self.contract(Self::be_aux(per, past), c.neg)),
        }
        if let Some(k) = coins {
            parts.push(k);
        }
        self.tail(c, &mut parts, true);
        Some(parts.join(" "))
    }

    /// An auxiliary before its subject, with the negation in its place:
    /// "don't you", "do you not".
    fn inv(&self, aux: &str, neg: bool, subj: &str) -> String {
        if neg && self.curt && aux != "cannot" {
            format!("{aux} {subj} not")
        } else {
            format!("{} {subj}", self.contract(aux, neg))
        }
    }

    /// An inverted question: "do you have bread", "is the axe at the inn".
    fn polar(&mut self, c: &Content) -> Option<String> {
        let past = matches!(c.time, Time::Yesterday);
        if c.pred == Concept::Name {
            let np = self.name_phrase(c)?;
            let v = self.name_value(c)?;
            let first = self.inv(Self::be_aux(Per::Third, past), c.neg, &np);
            return Some(format!("{first} {v}"));
        }
        let mut parts: Vec<String> = Vec::new();
        if c.pred == Concept::Cost {
            let h = holder(c) == Holder::Thing;
            let (qty, owner) = if h { (c.qty, c.owner.clone()) } else { (None, Arg::None) };
            let per = if qty.is_some_and(|n| n != 1) { Per::Plural } else { Per::Third };
            let thing = match &c.thing {
                Arg::Thing { .. } => self.np(&c.thing, qty, &owner, true),
                a => Self::pronoun(a, true).map(|s| s.text),
            };
            let thing = thing?;
            let coins = c.coins.and_then(|n| self.coins_text(n));
            if let Some(v) = self.avail(Concept::Cost) {
                parts.push(self.inv(Self::do_aux(per, past), c.neg, &thing));
                parts.push(lex::verb_word(v, Form::Base).to_string());
            } else {
                parts.push(self.inv(Self::be_aux(per, past), c.neg, &thing));
            }
            parts.extend(coins);
            self.tail(c, &mut parts, true);
            return Some(parts.join(" "));
        }
        let subj = match self.subject(c) {
            Some(s) => s,
            None => {
                self.lose(Role::Agent);
                Subj { text: "someone".into(), per: Per::Third }
            }
        };
        if c.pred == Concept::Be {
            if c.agent == Arg::None && real_arg(&c.thing) {
                return None;
            }
            parts.push(self.inv(Self::be_aux(subj.per, past), c.neg, &subj.text));
            if real_arg(&c.thing) {
                let h = holder(c) == Holder::Thing;
                let t = self.np(&c.thing, if h { c.qty } else { None }, &if h { c.owner.clone() } else { Arg::None }, false);
                match t {
                    Some(t) => parts.push(t),
                    None => self.lose(Role::Thing),
                }
            }
            self.tail(c, &mut parts, true);
            return Some(parts.join(" "));
        }
        let verb = self.avail(c.pred)?;
        parts.push(self.inv(Self::do_aux(subj.per, past), c.neg, &subj.text));
        parts.push(lex::verb_word(verb, Form::Base).to_string());
        parts.extend(self.objects(c, c.pred));
        self.tail(c, &mut parts, true);
        Some(parts.join(" "))
    }

    /// A verb phrase without a subject: "borrow your axe until tomorrow".
    fn vp(&mut self, c: &Content) -> Option<String> {
        let verb = self.avail(c.pred)?;
        let mut parts = vec![lex::verb_word(verb, Form::Base).to_string()];
        parts.extend(self.objects(c, c.pred));
        self.tail(c, &mut parts, true);
        Some(parts.join(" "))
    }

    fn wh_clause(&mut self, wh: Wh, c: &Content) -> Option<String> {
        let past = matches!(c.time, Time::Yesterday);
        let word = match wh {
            Wh::Who => "who",
            Wh::What => "what",
            Wh::Whose => "whose",
            Wh::Where => "where",
            Wh::When => "when",
            Wh::Why => "why",
            Wh::HowMuch => "how much",
            Wh::HowMany => "how many",
        };
        if wh == Wh::What && c.pred == Concept::Build && c.patient == Arg::Asked {
            let np = self.np(&c.thing, None, &Arg::None, true)?;
            return Some(format!("how goes {np}"));
        }
        // names
        if c.pred == Concept::Name {
            let np = self.name_phrase(c)?;
            let first = self.inv(Self::be_aux(Per::Third, past), c.neg, &np);
            return Some(format!("{word} {first}"));
        }
        // prices
        if wh == Wh::HowMuch && c.pred == Concept::Cost {
            let h = holder(c) == Holder::Thing;
            let (qty, owner) = if h { (c.qty, c.owner.clone()) } else { (None, Arg::None) };
            let plural = qty.is_some_and(|n| n != 1);
            let per = if plural { Per::Plural } else { Per::Third };
            let thing = match &c.thing {
                Arg::Thing { .. } => self.np(&c.thing, qty, &owner, true),
                Arg::None | Arg::Unknown => Some("it".to_string()),
                a => Self::pronoun(a, true).map(|s| s.text),
            };
            let Some(thing) = thing else {
                self.lose(Role::Thing);
                return None;
            };
            let mut parts = vec!["how much".to_string()];
            if let Some(v) = self.avail(Concept::Cost) {
                parts.push(self.inv(Self::do_aux(per, past), c.neg, &thing));
                parts.push(lex::verb_word(v, Form::Base).to_string());
            } else {
                parts.push(self.inv(Self::be_aux(per, past), c.neg, &thing));
            }
            self.tail(c, &mut parts, true);
            return Some(parts.join(" "));
        }
        let mut parts: Vec<String> = Vec::new();
        // whose noun, how many nouns
        let mut c2 = c.clone();
        let lead = match wh {
            Wh::Whose => {
                let slot = if matches!(c.thing, Arg::Thing { .. }) && c.pred != Concept::Be { &mut c2.thing } else { &mut c2.agent };
                let noun = std::mem::replace(slot, Arg::None);
                let Arg::Thing { .. } = noun else {
                    self.lose(Role::Owner);
                    return None;
                };
                let np = self.np(&noun, None, &Arg::Asked, false);
                match np {
                    Some(n) => Some((n, c.pred == Concept::Be)),
                    None => {
                        self.lose(Role::Thing);
                        return None;
                    }
                }
            }
            Wh::HowMany => {
                let slot = if c.pred == Concept::Be { &mut c2.agent } else { &mut c2.thing };
                let noun = std::mem::replace(slot, Arg::None);
                let Arg::Thing { concept, .. } = noun else {
                    self.lose(Role::Thing);
                    return None;
                };
                let k = self.avail(concept)?;
                Some((format!("how many {}", lex::noun_word(k, !lex::entry(k).mass)), c.pred == Concept::Be))
            }
            _ => None,
        };
        // the copula
        if c.pred == Concept::Be {
            match (wh, lead) {
                (Wh::Whose, Some((n, _))) => {
                    parts.push(n);
                    parts.push(self.contract(Self::be_aux(Per::Third, past), c.neg));
                    if let Some(p) = self.place_text(c) {
                        parts.push(p);
                    } else {
                        parts.push("this".into());
                    }
                    let mut rest = Vec::new();
                    self.tail(&Content { place: Arg::None, ..c2.clone() }, &mut rest, false);
                    parts.extend(rest);
                    return Some(parts.join(" "));
                }
                (Wh::HowMany, Some((n, _))) => {
                    parts.push(n);
                    parts.push(self.contract("are", c.neg));
                    parts.push("there".into());
                    self.tail(c, &mut parts, true);
                    return Some(parts.join(" "));
                }
                _ => {}
            }
            parts.push(word.to_string());
            if c.agent == Arg::Asked {
                parts.push(self.contract(Self::be_aux(Per::Third, past), c.neg));
            } else {
                let subj = self.subject(c);
                let per = subj.as_ref().map_or(Per::Third, |s| s.per);
                let text = match subj {
                    Some(s) => s.text,
                    None => {
                        self.lose(Role::Agent);
                        "it".to_string()
                    }
                };
                parts.push(self.inv(Self::be_aux(per, past), c.neg, &text));
                if c.thing == Arg::Asked {
                    // "what is the baker"
                }
                if real_arg(&c.thing) {
                    if let Some(t) = self.np(&c.thing, None, &Arg::None, false) {
                        parts.push(t);
                    } else {
                        self.lose(Role::Thing);
                    }
                }
            }
            let mut c3 = c.clone();
            if c.place == Arg::Asked {
                c3.place = Arg::None;
            }
            self.tail(&c3, &mut parts, true);
            return Some(parts.join(" "));
        }
        // other verbs
        let verb = self.avail(c.pred)?;
        match &lead {
            Some((n, _)) => parts.push(n.clone()),
            None => parts.push(word.to_string()),
        }
        if c.agent == Arg::Asked {
            // subject gap: "who has the axe"
            if c.neg {
                parts.push(self.contract("does", true));
                parts.push(lex::verb_word(verb, Form::Base).to_string());
            } else {
                parts.push(lex::verb_word(verb, if past { Form::Past } else { Form::Third }).to_string());
            }
        } else {
            let subj = match self.subject(&c2) {
                Some(s) => s,
                None => {
                    self.lose(Role::Agent);
                    Subj { text: "someone".into(), per: Per::Third }
                }
            };
            parts.push(self.inv(Self::do_aux(subj.per, past), c.neg, &subj.text));
            parts.push(lex::verb_word(verb, Form::Base).to_string());
        }
        // the gap is not said
        let mut c3 = c2.clone();
        for slot in [&mut c3.agent, &mut c3.patient, &mut c3.thing, &mut c3.place, &mut c3.owner] {
            if *slot == Arg::Asked {
                *slot = Arg::None;
            }
        }
        if c.agent != Arg::Asked || c3.agent != Arg::None {
            // the agent is the subject, not an object
        }
        if wh == Wh::HowMuch {
            c3.coins = None;
        }
        parts.extend(self.objects(&c3, c.pred));
        self.tail(&c3, &mut parts, true);
        Some(parts.join(" "))
    }

    // ---- acts ----

    fn dont_know(&mut self) -> String {
        if self.exact(Concept::Know).is_some() {
            if self.curt {
                "I do not know".into()
            } else {
                "I don't know".into()
            }
        } else {
            "I am not sure".into()
        }
    }

    fn clause_text(&mut self, plan: &SpeechPlan) -> Option<(String, char)> {
        let u = &plan.utt;
        let reg = plan.register;
        let c = u.content.as_ref();
        let lose_content = |this: &mut R, c: Option<&Content>| {
            if let Some(c) = c {
                this.lose_all(c);
            }
        };
        let pre_q = |this: &mut R, s: String| -> String {
            match reg {
                Register::Polite => format!("excuse me, {s}"),
                Register::Warm if this.exact(Concept::Say).is_some() => format!("say, {s}"),
                _ => s,
            }
        };
        Some(match u.act {
            Act::Greet => {
                lose_content(self, c);
                let name = self.cx.addressee_name.clone();
                match reg {
                    Register::Curt => ("hi".into(), '.'),
                    Register::Warm => {
                        let word = self.cx.daypart.map_or("hello", greeting_for);
                        (
                            match name {
                                Some(n) => format!("{word}, {n}"),
                                None => word.into(),
                            },
                            '!',
                        )
                    }
                    Register::Plain | Register::Polite if self.cx.daypart.is_some() => {
                        (self.cx.daypart.map_or("hello", |d| greeting_for(d)).into(), '.')
                    }
                    Register::Polite if self.exact(Concept::Day).is_some() => ("good day".into(), '.'),
                    _ => ("hello".into(), '.'),
                }
            }
            Act::Farewell => {
                let timed = c.filter(|c| c.time != Time::None && c.pred == Concept::See);
                if let Some(c) = timed {
                    if let (Some(_), Some(t)) = (self.exact(Concept::See), self.time_text(&c.time, false)) {
                        if matches!(c.time, Time::Tomorrow | Time::Later | Time::Today) {
                            return Some((format!("see you {t}"), '.'));
                        }
                    }
                    self.lose(Role::Time);
                } else {
                    lose_content(self, c);
                }
                (
                    match reg {
                        Register::Curt => "bye",
                        _ if self.cx.daypart == Some(Daypart::Night) => "good night",
                        Register::Polite => "farewell",
                        _ => "goodbye",
                    }
                    .into(),
                    if reg == Register::Warm { '!' } else { '.' },
                )
            }
            Act::Thank => {
                lose_content(self, c);
                (
                    match reg {
                        Register::Curt => "thanks",
                        Register::Warm => "thank you so much",
                        Register::Polite => "thank you very much",
                        Register::Plain => "thank you",
                    }
                    .into(),
                    if reg == Register::Warm { '!' } else { '.' },
                )
            }
            Act::Apologize => {
                lose_content(self, c);
                (
                    match reg {
                        Register::Curt | Register::Plain => "sorry",
                        Register::Warm => "I am so sorry",
                        Register::Polite => "I am very sorry",
                    }
                    .into(),
                    '.',
                )
            }
            Act::Accept => {
                lose_content(self, c);
                (
                    match reg {
                        Register::Curt => "ok",
                        Register::Warm => "yes gladly",
                        Register::Polite => "yes of course",
                        Register::Plain => "yes",
                    }
                    .into(),
                    '.',
                )
            }
            Act::Refuse => {
                let can_say = |k: &&Content| {
                    !k.neg && k.agent == Arg::Speaker && !matches!(k.pred, Concept::Be | Concept::Name | Concept::Cost)
                };
                if let Some(k) = c.filter(can_say) {
                    if let Some(t) = self.decl(k, Some("will")) {
                        let t = t.replacen(" will ", " won't ", 1);
                        let t = if self.curt { t.replacen(" won't ", " will not ", 1) } else { t };
                        return Some((t, '.'));
                    }
                }
                lose_content(self, c);
                (
                    match reg {
                        Register::Curt | Register::Plain => "no",
                        Register::Warm => "no thank you",
                        Register::Polite => "no thanks",
                    }
                    .into(),
                    '.',
                )
            }
            Act::Clarify => {
                if let Some(k) = c.filter(|k| real_arg(&k.thing)) {
                    if let Some(t) = self.np(&k.thing, k.qty, &k.owner, false) {
                        return Some((format!("do you mean {t}"), '?'));
                    }
                    self.lose(Role::Thing);
                }
                (
                    match reg {
                        Register::Curt => "what",
                        Register::Polite => "sorry, what do you mean",
                        Register::Warm => "pardon",
                        Register::Plain => "what do you mean",
                    }
                    .into(),
                    '?',
                )
            }
            Act::Exclaim => match c {
                Some(k) => (format!("oh, {}", self.decl(k, None)?), '!'),
                None => ("oh".into(), '!'),
            },
            Act::Assert => {
                if c.is_none() {
                    return Some((self.dont_know(), '.'));
                }
                let k = c?;
                let body = self.decl(k, None);
                let s = self.certain(plan, body)?;
                let s = match reg {
                    Register::Warm => format!("well, {s}"),
                    Register::Polite => format!("just so you know, {s}"),
                    _ => s,
                };
                (s, '.')
            }
            Act::Offer => {
                let k = c?;
                let mut k2 = k.clone();
                if k.agent != Arg::Speaker {
                    if real_arg(&k.agent) {
                        self.lose(Role::Agent);
                    }
                    k2.agent = Arg::Speaker;
                }
                if reg == Register::Polite && !k.neg {
                    let vp = self.vp(&Content { agent: Arg::None, ..k2.clone() })?;
                    return Some((self.certain(plan, Some(format!("shall I {vp}")))?, '?'));
                }
                let body = self.decl(&k2, Some("can"));
                let s = self.certain(plan, body)?;
                (if reg == Register::Warm { format!("well, {s}") } else { s }, '.')
            }
            Act::Promise => {
                let k = c?;
                let mut k2 = k.clone();
                if k.agent != Arg::Speaker {
                    if real_arg(&k.agent) {
                        self.lose(Role::Agent);
                    }
                    k2.agent = Arg::Speaker;
                }
                let can_promise = self.cx.says.binary_search(&Concept::Promise).is_ok();
                let body = if (k.neg || reg == Register::Polite) && can_promise {
                    self.exact(Concept::Promise);
                    let inner = self.vp(&Content { agent: Arg::None, neg: false, ..k2.clone() })?;
                    Some(if k.neg { format!("I promise not to {inner}") } else { format!("I promise to {inner}") })
                } else {
                    self.decl(&k2, Some("will"))
                };
                let s = self.certain(plan, body)?;
                (if reg == Register::Warm { format!("well, {s}") } else { s }, '.')
            }
            Act::Propose => {
                let k = c?;
                if real_arg(&k.agent) && !matches!(k.agent, Arg::Third(4) | Arg::Speaker) {
                    self.lose(Role::Agent);
                }
                let vp = self.vp(&Content { agent: Arg::None, neg: false, ..k.clone() })?;
                if k.neg {
                    (format!("let's not {vp}"), '.')
                } else {
                    match reg {
                        Register::Plain => (format!("why don't we {vp}"), '?'),
                        Register::Polite => (format!("shall we {vp}"), '?'),
                        _ => (format!("let's {vp}"), '.'),
                    }
                }
            }
            Act::Request => {
                let k = c?;
                let speaker = k.agent == Arg::Speaker;
                if !speaker && k.agent != Arg::Addressee && real_arg(&k.agent) {
                    self.lose(Role::Agent);
                }
                let bare = Content { agent: Arg::None, neg: false, ..k.clone() };
                let vp = self.vp(&bare)?;
                if k.neg && !speaker {
                    return Some((if self.curt { format!("do not {vp}") } else { format!("don't {vp}") }, '.'));
                }
                if speaker {
                    let aux = |a: &str| if k.neg { self.contract(a, true) } else { a.to_string() };
                    match reg {
                        Register::Curt if !k.neg => (format!("let me {vp}"), '.'),
                        Register::Polite => (format!("{} I {vp}, please", aux("may")), '?'),
                        Register::Warm => (format!("{} I {vp}", aux("could")), '?'),
                        _ => (format!("{} I {vp}", aux("can")), '?'),
                    }
                } else {
                    match reg {
                        Register::Curt => (vp, '.'),
                        Register::Polite => (format!("could you {vp}, please"), '?'),
                        Register::Warm => (format!("would you {vp}"), '?'),
                        Register::Plain => (format!("can you {vp}"), '?'),
                    }
                }
            }
            Act::AskIf => {
                let k = c?;
                let s = self.polar(k)?;
                (pre_q(self, s), '?')
            }
            Act::AskWh(wh) => {
                let k = c?;
                let s = self.wh_clause(wh, k)?;
                (pre_q(self, s), '?')
            }
        })
    }

    fn certain(&mut self, plan: &SpeechPlan, body: Option<String>) -> Option<String> {
        let body = body?;
        Some(match plan.certainty {
            Certainty::Sure => body,
            Certainty::Think => format!("I think {body}"),
            Certainty::Heard => format!("I heard that {body}"),
            Certainty::Guess => format!("maybe {body}"),
            Certainty::DontKnow => {
                let dk = self.dont_know();
                format!("{dk} if {body}")
            }
        })
    }

    fn lose_all(&mut self, c: &Content) {
        if real_arg(&c.agent) {
            self.lose(Role::Agent);
        }
        if real_arg(&c.patient) {
            self.lose(Role::Patient);
        }
        if real_arg(&c.thing) {
            self.lose(Role::Thing);
        }
        if real_arg(&c.owner) {
            self.lose(Role::Owner);
        }
        if real_arg(&c.place) {
            self.lose(Role::Place);
        }
        if c.time != Time::None {
            self.lose(Role::Time);
        }
        if c.qty.is_some() || c.coins.is_some() {
            self.lose(Role::Qty);
        }
    }
}

fn cue_text(c: Cue) -> String {
    match c {
        Cue::Smile => "\u{1F642}".into(),
        Cue::Laugh => "\u{1F602}".into(),
        Cue::Frown => "\u{1F641}".into(),
        Cue::Wink => "\u{1F609}".into(),
        Cue::Heart => "\u{2764}".into(),
        Cue::Wave => "\u{1F44B}".into(),
        Cue::Tears => "\u{1F622}".into(),
        Cue::Shrug => "\u{1F937}".into(),
        Cue::Other(c) => c.to_string(),
    }
}

pub(super) fn realize(plan: &SpeechPlan, cx: &LanguageContext) -> Realization {
    let mut r = R { cx, used: Vec::new(), lost: Vec::new(), curt: plan.register == Register::Curt };
    let mut text = String::new();
    // a plan that says "I don't know" says nothing else
    if plan.certainty == Certainty::DontKnow
        && matches!(plan.utt.act, Act::Assert | Act::Offer | Act::Promise)
        && plan.utt.content.is_none()
    {
        text = format!("{}.", cap_first(&r.dont_know()));
    } else if let Some((body, end)) = r.clause_text(plan) {
        text = format!("{}{end}", cap_first(&body));
    } else if let Some(c) = &plan.utt.content {
        r.lose_all(c);
    }
    let cue = plan.utt.cue.or(if plan.emoji { Some(Cue::Smile) } else { None });
    if let Some(cue) = cue {
        if !text.is_empty() {
            text.push(' ');
        }
        text.push_str(&cue_text(cue));
    }
    r.used.sort();
    r.used.dedup();
    Realization { text, used: r.used, lost: r.lost }
}

impl R<'_> {
    /// The concept itself only: a coin is not a thing, a name is not a thing.
    fn exact(&mut self, c: Concept) -> Option<Concept> {
        if self.cx.says.binary_search(&c).is_ok() {
            if !self.used.contains(&c) {
                self.used.push(c);
            }
            Some(c)
        } else {
            None
        }
    }
}

/// The greeting for a part of the day.
fn greeting_for(d: Daypart) -> &'static str {
    match d {
        Daypart::Morning => "good morning",
        Daypart::Day => "good day",
        Daypart::Evening | Daypart::Night => "good evening",
    }
}
