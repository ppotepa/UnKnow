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

/// Which cultural variant of a greeting and of an item word the speaker uses (organic speech,
/// packet K1b). The default, all zeros, is the plain wording.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub struct Variation {
    /// 0 the usual greeting; 1 "greetings"; 2 "hello"; 3 "hey".
    pub greeting: u8,
    /// Even: the usual word; odd: a synonym of the lexicon where there is one (flour, timber).
    pub item: u8,
    /// The speaker's own turns of phrase (packet OD); the default is the plain wording. Only the composer words them.
    pub idiom: super::constructions::Idiom,
    /// The speaker's language profile (6L3, 6L4); the default is the full speaker, which changes no line.
    pub profile: crate::mcl::profile::Profile,
}

impl Variation {
    /// Whether the concept has a second word that an odd item variant would use.
    pub fn item_varies(c: crate::concepts::Concept) -> bool {
        item_synonym(c).is_some()
    }
}

/// A second word for a concept, one the analyser reads back as the same concept.
fn item_synonym(c: Concept) -> Option<&'static str> {
    match c {
        Concept::Wood => Some("timber"),
        _ => None,
    }
}

struct R<'a> {
    var: Variation,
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
const SOURCE: [Concept; 4] = [Concept::Borrow, Concept::Buy, Concept::Take, Concept::Steal];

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
            Arg::Thing { concept, det: Det::Open, .. } if qty.is_none() && matches!(concept, Concept::Thing | Concept::Person) => {
                Some((if *concept == Concept::Person { "someone" } else { "something" }).to_string())
            }
            Arg::Thing { concept, det, .. } => {
                let concept = self.avail(*concept)?;
                let e = lex::entry(concept);
                let asked_owner = *owner == Arg::Asked;
                let plural = match qty {
                    Some(n) => n != 1,
                    None => matches!(*det, Det::Bare | Det::Some) && !e.mass && !asked_owner,
                };
                let loaf = concept == Concept::Bread && (qty.is_some() || *det == Det::A);
                let noun: String = if loaf {
                    (if plural { "loaves" } else { "loaf" }).to_string()
                } else if let (1, Some(w)) = (self.var.item % 2, item_synonym(concept)) {
                    w.to_string()
                } else {
                    lex::noun_word(concept, plural && !e.mass).to_string()
                };
                // the days of the week are written with a capital ("on Monday")
                let noun = if matches!(
                    concept,
                    Concept::Monday | Concept::Tuesday | Concept::Wednesday | Concept::Thursday | Concept::Friday | Concept::Saturday | Concept::Sunday
                ) {
                    let mut cs = noun.chars();
                    let capital: Option<String> = cs.next().map(|f| f.to_uppercase().chain(cs).collect());
                    capital.unwrap_or(noun)
                } else {
                    noun
                };
                let (unit, noun) = match qty {
                    Some(_) if e.mass && !loaf && matches!(concept, Concept::Wheat | Concept::Flour | Concept::Grain) => {
                        (Some(if plural { "measures of" } else { "measure of" }), noun)
                    }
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
                        Det::Some | Det::Open => Some("some"),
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
                        matches!(*det, Det::Bare | Det::Some) && !lex::entry(*concept).mass && owner != Arg::Asked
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
            Time::Earlier => "earlier".into(),
            Time::Tonight => {
                self.avail(Concept::Night)?;
                "tonight".into()
            }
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
            Time::Weekday(w) => {
                self.avail(*w)?;
                let word = lex::noun_word(*w, false);
                let mut cs = word.chars();
                let capital: String = cs.next().map(|f| f.to_uppercase().chain(cs).collect()).unwrap_or_default();
                if inner {
                    capital
                } else {
                    format!("on {capital}")
                }
            }
            Time::Day(n) => {
                self.exact(Concept::Day)?;
                let n = u64::from(*n) + 1;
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
        // "two for six coins": a trade names the amount when the thing is the topic
        let bare_qty = holder(c) == Holder::Nobody
            && c.thing == Arg::None
            && matches!(pred, Concept::Sell | Concept::Give | Concept::Buy)
            && c.qty.is_some();
        if holder(c) == Holder::Nobody && !bare_qty {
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
                    if real_arg(&c.inner_agent) {
                        if let Some(actor) = self.np(&c.inner_agent, None, &Arg::None, false) {
                            s = format!("{actor} {s}");
                        } else {
                            self.lose(Role::Agent);
                        }
                    }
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
        } else if bare_qty {
            c.qty.map(lex::say_number)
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
        // a deed done to someone ("kill the boar") names its price with "for": "kill the boar for 13 coins"
        let deed = !(SOURCE.contains(&pred) || DITRANSITIVE.contains(&pred) || pred == Concept::HelpV);
        if let Some(k) = coins {
            if thing.is_some() || (deed && patient.is_some()) {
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
        let past = matches!(c.time, Time::Yesterday)
            || c.frame.as_ref().and_then(|frame| frame.tense) == Some(crate::mcl::Tense::Past);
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
            if let Some(q) = c.quality {
                parts.push(quality_word(q).to_string());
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
            None if c.ongoing => {
                // the progressive (MCL's a:ong): "I am going to the inn"
                parts.push(self.contract(Self::be_aux(subj.per, past), c.neg));
                parts.push(lex::verb_word(verb, Form::Ing).to_string());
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
            if let Some(q) = c.quality {
                parts.push(quality_word(q).to_string());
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
        // "What season is it?": the noun of the lexicon, as the reader reads it back (5L3b)
        if let (Wh::What, Concept::Be, Arg::Thing { concept: Concept::Season, .. }, Arg::Asked) = (wh, c.pred, &c.agent, &c.thing) {
            let aux = self.contract(Self::be_aux(Per::Third, past), c.neg);
            return Some(format!("what {} {aux} it", lex::noun_word(Concept::Season, false)));
        }
        // "How far is the inn?": the distance to a place (5L3b)
        if let (Wh::What, Concept::Be, Arg::Thing { concept: Concept::Distance, .. }, Arg::Asked) = (wh, c.pred, &c.agent, &c.thing) {
            let to = match &c.place {
                Arg::None | Arg::Unknown | Arg::Third(_) => "it".to_string(),
                p => self.np(p, None, &Arg::None, true)?,
            };
            return Some(format!("how far {} {to}", self.contract(Self::be_aux(Per::Third, past), c.neg)));
        }
        // "How long have you lived here?": the duration of a state or an activity, in the perfect (5L3b)
        if let (Wh::HowMuch, Arg::Thing { concept: Concept::Duration, .. }) = (wh, &c.thing) {
            if c.pred != Concept::Be {
                let verb = self.avail(c.pred)?;
                let subj = self.subject(c)?;
                let have = if subj.per == Per::Third { "has" } else { "have" };
                let mut parts = vec!["how long".to_string(), self.inv(have, c.neg, &subj.text), lex::entry(verb).w[3].to_string()];
                let mut c3 = c.clone();
                c3.thing = Arg::None;
                c3.agent = Arg::None;
                parts.extend(self.objects(&c3, c.pred));
                self.tail(&c3, &mut parts, true);
                return Some(parts.join(" "));
            }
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
            if c.ongoing {
                parts.push(self.inv(Self::be_aux(subj.per, past), c.neg, &subj.text));
                parts.push(lex::verb_word(verb, Form::Ing).to_string());
            } else {
                parts.push(self.inv(Self::do_aux(subj.per, past), c.neg, &subj.text));
                parts.push(lex::verb_word(verb, Form::Base).to_string());
            }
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
        if let Some(k) = c {
            if let Some(t) = social_wording(u.act, k, reg) {
                return Some(t);
            }
        }
        Some(match u.act {
            Act::Greet => {
                lose_content(self, c);
                let name = self.cx.addressee_name.clone();
                let form = match self.var.greeting {
                    1 => Some("greetings"),
                    2 => Some("hello"),
                    3 => Some("hey"),
                    _ => None,
                };
                match reg {
                    Register::Curt => ("hi".into(), '.'),
                    Register::Warm | Register::Plain | Register::Polite if form.is_some() => {
                        let word = form.unwrap_or("hello");
                        match (reg, name) {
                            (Register::Warm, Some(n)) => (format!("{word}, {n}"), '!'),
                            (Register::Warm, None) => (word.into(), '!'),
                            _ => (word.into(), '.'),
                        }
                    }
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
                // A seller closing a deal: the goods change hands, the buyer's "yes" is not echoed.
                if c.is_some_and(|k| k.pred == Concept::Sell && k.agent == Arg::Speaker && !k.neg) {
                    lose_content(self, c);
                    let t = match reg {
                        Register::Curt | Register::Plain => "done",
                        Register::Warm | Register::Polite => "here you are",
                    };
                    return Some((t.into(), '.'));
                }
                lose_content(self, c);
                (
                    match reg {
                        Register::Curt => "ok",
                        Register::Warm => "yes, gladly",
                        Register::Polite => "yes of course",
                        Register::Plain => "yes",
                    }
                    .into(),
                    '.',
                )
            }
            Act::Refuse => {
                // A quoted price refused: "that is too much".
                if c.is_some_and(|k| k.pred == Concept::Buy && k.agent == Arg::Speaker && !k.neg) {
                    lose_content(self, c);
                    return Some((if self.curt { "too much" } else { "that is too much" }.into(), '.'));
                }
                // "I only have two": a sale refused for want of stock.
                if let Some(n) = c.filter(|k| k.pred == Concept::Have && !k.neg && k.agent == Arg::Speaker && k.thing == Arg::None).and_then(|k| k.qty) {
                    lose_content(self, c);
                    return Some((format!("i only have {}", lex::say_number(n)), '.'));
                }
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
            Act::Clarify if c.is_some_and(|k| super::constructions::challenge::is_challenge(Act::Clarify, k)) => {
                let k = c?;
                let inner = super::constructions::challenge::known_clause(k).and_then(|x| self.decl(x, None));
                lose_content(self, c);
                return super::constructions::challenge::wording(k, inner.as_deref(), reg);
            }
            Act::Clarify => {
                // "Are you looking for me?": a stranger's greeting to the air, taken as meant for me.
                if c.is_some_and(|k| k.pred == Concept::Look && k.agent == Arg::Addressee && k.patient == Arg::Speaker) {
                    lose_content(self, c);
                    return Some((
                        match reg {
                            Register::Curt => "looking for me",
                            Register::Polite => "excuse me, are you looking for me",
                            Register::Warm => "oh, are you looking for me",
                            Register::Plain => "are you looking for me",
                        }
                        .into(),
                        '?',
                    ));
                }
                if c.is_some_and(|k| k.thing == Arg::Asked) {
                    return Some(("which one do you mean".into(), '?'));
                }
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
            Act::Warn => match c {
                None => ("careful".into(), '!'),
                Some(k) if k.quality.is_some() => (format!("be careful, {}", self.decl(k, None)?), '!'),
                Some(k) => {
                    let t = self.np(&k.agent, k.qty, &Arg::None, false).or_else(|| {
                        self.lose(Role::Agent);
                        None
                    })?;
                    (format!("watch out for {t}"), '!')
                }
            },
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
                // "You can sleep at the inn": an offer of where the addressee may do something keeps its agent (4S2).
                if k.agent != Arg::Speaker && !(k.agent == Arg::Addressee && k.place != Arg::None) {
                    if real_arg(&k.agent) {
                        self.lose(Role::Agent);
                    }
                    k2.agent = Arg::Speaker;
                }
                if reg == Register::Polite && !k.neg && k2.agent == Arg::Speaker {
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

/// The social lines that carry a small content (see `analyze::wellbeing` and its neighbours):
/// "how are you", "how is it going", "nice to meet you", "you are welcome", "never mind",
/// "are you sure", "say that again", "go on". Each reads back as the plan it came from.
fn social_wording(act: Act, k: &Content, reg: Register) -> Option<(String, char)> {
    let text = |plain: &str, warm: &str, polite: &str, curt: &str| match reg {
        Register::Plain => plain.to_string(),
        Register::Warm => warm.to_string(),
        Register::Polite => polite.to_string(),
        Register::Curt => curt.to_string(),
    };
    let plain_shape = |c: &Content| c.patient == Arg::None && c.thing == Arg::None && c.place == Arg::None && c.time == Time::None && !c.neg;
    match (act, k.pred) {
        (Act::Greet, Concept::Meet) if k.agent == Arg::Speaker && k.patient == Arg::Addressee => {
            Some((text("nice to meet you", "nice to meet you", "pleased to meet you", "nice to meet you"), if reg == Register::Warm { '!' } else { '.' }))
        }
        (Act::Greet, Concept::See) if k.agent == Arg::Speaker && k.patient == Arg::Addressee => {
            Some((text("long time no see", "good to see you", "nice to see you", "long time no see"), if reg == Register::Warm { '!' } else { '.' }))
        }
        (Act::AskWh(Wh::What), Concept::Be) if k.agent == Arg::Addressee && k.quality == Some(Quality::Fine) && plain_shape(k) => {
            Some((text("how are you", "how are you doing", "how are you today", "how are you"), '?'))
        }
        (Act::AskWh(Wh::What), Concept::Go) if k.agent == Arg::Third(2) && plain_shape(k) => {
            Some((text("how is it going", "how is it going", "how are things", "how is it going"), '?'))
        }
        (Act::AskIf, Concept::Be) if k.agent == Arg::Addressee && k.quality == Some(Quality::Sure) && plain_shape(k) => {
            Some((text("are you sure", "are you sure", "are you certain", "are you sure"), '?'))
        }
        (Act::Exclaim, Concept::HelpV) if k.agent == Arg::Speaker && k.patient == Arg::Addressee => {
            Some((text("you are welcome", "my pleasure", "you are very welcome", "no problem"), if reg == Register::Warm { '!' } else { '.' }))
        }
        (Act::Exclaim, Concept::Be) if k.agent == Arg::Third(2) && k.quality == Some(Quality::Fine) && plain_shape(k) => {
            Some((text("no harm done", "never mind", "that is all right", "never mind"), if reg == Register::Warm { '!' } else { '.' }))
        }
        (Act::Exclaim, Concept::Be) if k.agent == Arg::Third(2) && k.quality == Some(Quality::Bad) && plain_shape(k) => {
            Some((text("i am sorry to hear that", "i am so sorry to hear that", "i am very sorry to hear that", "too bad"), if reg == Register::Warm { '!' } else { '.' }))
        }
        (Act::Exclaim, Concept::Be) if k.agent == Arg::Third(2) && k.quality == Some(Quality::Good) && plain_shape(k) => {
            Some((text("i am glad", "i am so glad", "i am very glad", "good"), if reg == Register::Warm { '!' } else { '.' }))
        }
        (Act::Exclaim, Concept::See) if k.agent == Arg::Speaker && k.thing == Arg::Third(2) && k.patient == Arg::None && k.place == Arg::None && !k.neg => {
            Some((text("i see", "oh, i see", "i see", "i see"), '.'))
        }
        (Act::Request, Concept::Say) if k.agent == Arg::Addressee && k.patient == Arg::None && k.place == Arg::None => {
            if k.thing == Arg::Third(2) {
                Some((text("can you say that again", "would you say that again", "could you say that again, please", "say that again"), if reg == Register::Curt { '.' } else { '?' }))
            } else if k.thing == Arg::None {
                Some((text("go on", "go on", "go on", "go on"), '.'))
            } else {
                None
            }
        }
        _ => None,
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
    realize_with(plan, cx, Variation::default(), 0)
}

/// How many surface forms a statement, greeting or request has (form 0 is the plain wording).
pub const PHRASES: u32 = 12;

/// How many discourse markers ("well,", "say,", "just so you know,", "really", "indeed") a line carries.
#[cfg(test)]
pub fn marker_count(text: &str) -> usize {
    let mut rest = text;
    let mut n = 0;
    'lead: loop {
        for m in ["Well, ", "Say, ", "Just so you know, ", "well, ", "say, ", "just so you know, "] {
            if let Some(r) = rest.strip_prefix(m) {
                rest = r;
                n += 1;
                continue 'lead;
            }
        }
        break;
    }
    n + rest.split(|c: char| !c.is_alphabetic()).filter(|w| matches!(*w, "really" | "indeed")).count()
}

fn lower_first(s: &str) -> String {
    let keep = s.starts_with("I ") || s.starts_with("I'") || s.chars().next().is_none_or(|c| !c.is_uppercase());
    let first = s.split([' ', ',']).next().unwrap_or("");
    let name_like = !["The", "This", "That", "There", "It", "They", "We", "A", "An", "Can", "Could", "Would", "Will", "Good", "Hello", "Hey", "Greetings", "Someone", "Bring", "What", "Nice"].contains(&first);
    if keep || name_like {
        return s.to_string();
    }
    let mut ch = s.chars();
    ch.next().map(|f| f.to_lowercase().chain(ch).collect()).unwrap_or_default()
}

/// Other clauses with the meaning of a stock statement ("the inn has four pieces of wood").
fn stock_clauses(clause: &str) -> Vec<String> {
    let Some(rest) = clause.strip_prefix("the ") else { return Vec::new() };
    if let Some((place, what)) = rest.split_once(" doesn't have ") {
        return vec![format!("there is no {what} at the {place}"), format!("the {place} has no {what}"), format!("the {place} is out of {what}")];
    }
    let Some((place, what)) = rest.split_once(" has ") else { return Vec::new() };
    let one = what.starts_with("one ") || what.starts_with("a ");
    vec![
        format!("there {} {what} at the {place}", if one { "is" } else { "are" }),
        format!("the {place} is holding {what}"),
        format!("the {place} keeps {what}"),
    ]
}

/// Different sentences with the same meaning as `body` (no end mark), by shape. The analyser
/// filters them afterwards; a form it cannot read back is not used.
fn paraphrases(body: &str, plan: &SpeechPlan, cx: &LanguageContext) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    let name = cx.addressee_name.as_deref();
    match plan.utt.act {
        Act::Greet => {
            let bare = body.split(',').next().unwrap_or(body).to_string();
            let mut heads = vec![bare.clone(), format!("{bare} there")];
            if bare == "Good day" || bare == "Good morning" || bare == "Good evening" {
                heads.push(format!("{bare} to you"));
            }
            for h in heads {
                if let Some(n) = name {
                    v.push(format!("{h}, {n}"));
                }
                v.push(h);
            }
            if let Some(n) = name {
                v.push(format!("{n}, {}", lower_first(&bare)));
            }
        }
        Act::Assert | Act::Exclaim => {
            if let Some(rest) = body.strip_prefix("I heard that ") {
                let mut clauses = vec![rest.to_string()];
                clauses.extend(stock_clauses(rest));
                for (j, c) in clauses.iter().enumerate() {
                    for (i, pre) in ["I heard that ", "I heard ", "Someone told me ", "They say ", "I was told that "].iter().enumerate() {
                        if (i + j) % 2 == 0 || j == 0 {
                            v.push(format!("{pre}{c}"));
                        }
                    }
                }
            } else if body.starts_with("The ") && (body.contains(" has ") || body.contains(" doesn't have ")) {
                for c in stock_clauses(&lower_first(body)) {
                    v.push(c);
                }
            } else if let Some(w) = body.strip_prefix("I need to ") {
                v.extend([format!("I must {w}"), format!("I have to {w}")]);
                v.push(format!("I need some {w}"));
            } else if let Some(w) = body.strip_prefix("I need ") {
                v.extend([format!("I need some {w}"), format!("I am short of {w}"), format!("I am out of {w}"), format!("I could use {w}"), format!("I must have {w}")]);
            } else if let Some(w) = body.strip_prefix("I want to ") {
                v.extend([format!("I would like to {w}"), format!("I wish to {w}")]);
            } else if let Some(w) = body.strip_prefix("I want ") {
                v.extend([format!("I would like {w}"), format!("I would like some {w}"), format!("I want some {w}")]);
            } else if let Some(w) = body.strip_prefix("The ").and_then(|b| b.strip_suffix(" is fine")) {
                v.extend([format!("This {w} is fine"), format!("The {w} is good"), format!("The {w} is nice")]);
                if w != "work" {
                    v.extend([format!("The {w} is pleasant"), format!("The {w} is lovely")]);
                }
            }
        }
        Act::Request => {
            {
                if let Some(rest) = body.strip_prefix("Can you ") {
                    for t in ["Could you ", "Would you ", "Will you ", "Can you please "] {
                        v.push(format!("{t}{rest}"));
                    }
                    v.push(format!("Please {rest}."));
                    v.push(format!("{}, please.", cap_first(rest)));
                }
            }
        }
        _ => {}
    }
    v
}

/// A reading with what a paraphrase may change set aside: who is quoted, "some" against nothing,
/// "this" against "the", "there are N W at the P" against "the P has N W", and any word of praise
/// ("good", "nice", "pleasant") against "fine" said of a time of day or work.
pub(super) fn canon(u: &Utterance) -> Utterance {
    let mut u = u.clone();
    if let Some(c) = u.content.as_mut() {
        c.source = Arg::None;
        if let Arg::Thing { det, .. } = &mut c.thing {
            if *det == Det::Some {
                *det = Det::Bare;
            }
        }
        if c.pred == Concept::Be {
            if let (Arg::Thing { concept: w, det, referent }, Arg::Thing { .. }, Arg::None, None) = (&c.agent, &c.place, &c.thing, c.quality) {
                let thing = Arg::Thing { concept: *w, det: *det, referent: *referent };
                c.pred = Concept::Have;
                c.agent = std::mem::replace(&mut c.place, Arg::None);
                c.thing = thing;
            } else if let Arg::Thing { det, .. } = &mut c.agent {
                if *det == Det::This {
                    *det = Det::The;
                }
                if matches!(c.quality, Some(Quality::Good | Quality::Fine)) || (c.quality.is_none() && c.thing == Arg::Unknown) {
                    c.quality = Some(Quality::Fine);
                    c.thing = Arg::None;
                }
            }
        }
    }
    u
}

/// The text in the form `phrase` names (organic speech M5, M6). Form 0 is the plain wording. The
/// forms 1 to 8 are different sentences of the same meaning (word order, another verb, another way
/// to hear of it); the last three carry one discourse marker ("well,", "say,", "just so you know,",
/// "really", "indeed"), never on a greeting and never two to a line. Every form reads back through
/// the analyser as the plain wording does; a form that does not is left out.
fn dress(text: String, plan: &SpeechPlan, cx: &LanguageContext, phrase: u32) -> String {
    let phrase = (phrase % PHRASES) as usize;
    if phrase == 0 || text.is_empty() {
        return text;
    }
    let (body, end) = match text.char_indices().last() {
        Some((i, c @ ('.' | '!' | '?'))) => (&text[..i], c.to_string()),
        _ => (&text[..], String::new()),
    };
    let Some(want) = Engine.analyze(&text, cx).readings.into_iter().next() else { return text };
    let want_c = canon(&want.utt);
    let reads = |t: &str| Engine.analyze(t, cx).readings.first().is_some_and(|r| canon(&r.utt) == want_c && r.certainty == want.certainty);
    let mut alts: Vec<String> = Vec::new();
    for p in paraphrases(body, plan, cx) {
        let full = if p.ends_with(['.', '?', '!']) { p } else { format!("{}{end}", cap_first(&p)) };
        if full != text && !alts.contains(&full) && reads(&full) {
            alts.push(full);
        }
    }
    let marked = phrase >= PHRASES as usize - 3;
    if !marked || matches!(plan.utt.act, Act::Greet | Act::AskIf | Act::AskWh(_)) {
        return match alts.len() {
            0 => text,
            n if super::choose::is_on() => super::choose::pick(&text, &alts, (phrase - 1) % n, phrase, &reads),
            n => alts[(phrase - 1) % n].clone(),
        };
    }
    let base = if alts.is_empty() || phrase % 2 == 1 { text.clone() } else { alts[phrase % alts.len()].clone() };
    let (b, e) = match base.char_indices().last() {
        Some((i, c @ ('.' | '!' | '?'))) => (base[..i].to_string(), c.to_string()),
        _ => (base.clone(), String::new()),
    };
    let stock = b.contains(" has ") && !b.contains("heard") && !b.contains("told") && !b.contains("say");
    let cand = match phrase - (PHRASES as usize - 3) {
        0 => format!("Well, {}{e}", lower_first(&b)),
        1 if plan.utt.act == Act::Request => format!("Well, {}{e}", lower_first(&b)),
        1 => format!("{b}, {}{e}", if stock { "indeed" } else { "really" }),
        _ if stock => format!("Just so you know, {}{e}", lower_first(&b)),
        _ => format!("Say, {}{e}", lower_first(&b)),
    };
    if reads(&cand) { cand } else { base }
}

static COMPOSER_STATS: std::sync::Mutex<Vec<(String, u32)>> = std::sync::Mutex::new(Vec::new());

fn gap_kind(g: &super::constructions::Gap) -> String {
    use super::constructions::Gap;
    match g {
        Gap::NoConstruction(a) => format!("no construction for {a:?}"),
        Gap::NoWord(c) => format!("no word for {c:?}"),
        Gap::TwoPropositions => "two propositions".into(),
        Gap::Unsupported(w) => format!("unsupported: {w}"),
    }
}

fn note_composer(kind: &str) {
    if std::env::var_os("UKNOWN_COMPOSER_STATS").is_none() {
        return;
    }
    let mut v = COMPOSER_STATS.lock().unwrap();
    match v.iter_mut().find(|(k, _)| k == kind) {
        Some((_, n)) => *n += 1,
        None => v.push((kind.to_string(), 1)),
    }
}

/// How the lines of this process were worded, by kind, when `UKNOWN_COMPOSER_STATS` is set: the
/// composer's own count and each reason a line was left to the old realizer (packet 4L11).
pub fn composer_stats() -> Vec<(String, u32)> {
    let mut v = COMPOSER_STATS.lock().unwrap().clone();
    v.sort();
    v
}

static COMPOSER: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Turns the composer on: the text of a plan is then what [`super::constructions::say_in`] says of
/// the plan's message (packet 4L11); off, it is the old realizer's own text.
pub fn set_composer(on: bool) {
    COMPOSER.store(on, std::sync::atomic::Ordering::Relaxed);
}

/// Whether the composer is the speaker.
pub fn composer_on() -> bool {
    COMPOSER.load(std::sync::atomic::Ordering::Relaxed)
}

/// What the composer says of a plan: the plan as a message, then the construction of it.
pub(super) fn composed(plan: &SpeechPlan, cx: &LanguageContext, var: Variation) -> Result<String, super::constructions::Gap> {
    use super::constructions::{say_set, Setting, Who};
    // The old realizer names no teller ("I heard that ..."): a plan's `source` is worded only through a message
    // of its own that says it (below).
    let mut utt = plan.utt.clone();
    if let Some(c) = utt.content.as_mut() {
        c.source = Arg::None;
    }
    // A line made with `Say` carries its own message, and that is what is worded: a name or a kind the
    // message cannot take was decided there (the line then has no message and goes the adapter's way).
    let own = plan.utt.content.as_ref().and_then(|c| c.frame.as_ref()).and_then(|f| f.message.as_deref().cloned());
    // The idioms of the town with an empty slot ("I see.", "I am glad.", "No harm done."): a thing said as
    // "it" has no message, so the composer says them as the fixed phrases they are.
    if own.is_none() && plan.utt.act == Act::Exclaim {
        if let Some((t, end)) = plan.utt.content.as_ref().and_then(|c| if c.agent == Arg::Third(2) || c.thing == Arg::Third(2) { social_wording(Act::Exclaim, c, plan.register) } else { None }) {
            return Ok(format!("{}{end}", cap_first(&t)));
        }
    }
    // "How do you know I have a pen?" and "Who told you?" (packet OG): a fixed formula around one clause.
    if let Some(c) = plan.utt.content.as_ref().filter(|c| super::constructions::challenge::is_challenge(plan.utt.act, c)) {
        let inner = super::constructions::challenge::known_clause(c).and_then(|k| {
            let said = SpeechPlan { utt: Utterance { act: Act::Assert, content: Some(k.clone()), cue: None }, certainty: Certainty::Sure, register: Register::Plain, emoji: false };
            composed(&said, cx, Variation::default()).ok().map(|t| t.trim_end_matches('.').to_string())
        });
        if let Some((t, end)) = super::constructions::challenge::wording(c, inner.as_deref(), plan.register) {
            return Ok(format!("{}{end}", cap_first(&t)));
        }
    }
    let message = match own {
        // A line reported from someone ("Mara told me that ...", `Say::said_by`) carries the teller in its own
        // message, under `Says`: that is worded (4S6).
        Some(m) if plan.utt.content.as_ref().is_some_and(|c| c.source == Arg::None) || matches!(m.nodes.first(), Some(crate::mcl::Node::Op { op: crate::mcl::Op::Says, .. })) => m,
        _ => {
            let reading = Reading { utt, confidence: 100, certainty: plan.certainty };
            let (message, lost) = super::adapt::reading_to_mcl_free(&reading);
            // What the message could not carry the composer cannot say (the cue is written after the text).
            if lost.0.iter().any(|l| *l != "cue") {
                if std::env::var_os("UKNOWN_COMPOSER_LOG").is_some() {
                    eprintln!("COMPLOST\t{:?}\t{:?}", lost.0, plan.utt.content.as_ref().map(|c| format!("{c:?}").replace("None", "-")));
                }
                return Err(super::constructions::Gap::Unsupported("the message lost part of the plan"));
            }
            message
        }
    };
    let sex = |e: &crate::mcl::Ent| match e {
        crate::mcl::Ent::Person(1) => Some(true),
        crate::mcl::Ent::Person(2) => Some(false),
        _ => None,
    };
    let (speaker_name, addressee_name) = (cx.speaker_name.clone(), cx.addressee_name.clone());
    // A house label is carried by the plan, while the message has its id.
    // Bind only the one explicit location, never a different place in a report.
    let named_site = plan.utt.content.as_ref().and_then(|c| {
        let Arg::Name(label) = &c.place else { return None };
        let mut places = message.nodes.iter().filter_map(|n| match n {
            crate::mcl::Node::En(crate::mcl::Ent::Place(p)) => Some(*p),
            _ => None,
        });
        let id = places.next()?;
        (places.next().is_none() && c.link.is_none()).then_some((id, label))
    });
    let names = move |e: &crate::mcl::Ent| match e {
        crate::mcl::Ent::Speaker => speaker_name.clone(),
        crate::mcl::Ent::Addressee => addressee_name.clone(),
        crate::mcl::Ent::Place(p) => named_site.filter(|(id, _)| id == p).map(|(_, label)| label.clone()),
        _ => None,
    };
    let who = Who { speaker: &crate::mcl::Ent::Speaker, addressee: &crate::mcl::Ent::Addressee, sex: &sex, name: &names };
    let set = Setting { greeting: var.greeting, item: var.item, daypart: cx.daypart, addressee: cx.addressee_name.clone(), idiom: var.idiom, profile: var.profile, here: cx.here };
    // Wordiness (6L3): a terse speaker says Polite and Warm as Plain, a wordy one says Plain as Warm; plain
    // wordiness (1, the default) changes nothing.
    let register = match (var.profile.wordiness, plan.register) {
        (0, Register::Polite | Register::Warm) => Register::Plain,
        (2, Register::Plain) => Register::Warm,
        (_, r) => r,
    };
    // The message is first simplified to the profile (a message that fits comes back whole); each result is
    // said and the texts are joined by one space.
    let mut out: Result<String, super::constructions::Gap> = Ok(String::new());
    let style = super::compose::Style { contract: plan.register != Register::Curt };
    for (i, part) in crate::mcl::profile::simplify(&message, &var.profile).iter().enumerate() {
        match say_set(part, &who, style, register, &set) {
            Ok(t) => {
                if let Ok(all) = out.as_mut() {
                    if i > 0 {
                        all.push(' ');
                    }
                    all.push_str(&t);
                }
            }
            Err(e) => {
                out = Err(e);
                break;
            }
        }
    }
    // The slips of a learner come after the composition (6L4); the full speaker makes none.
    if let Ok(text) = out.as_mut() {
        let (slipped, _) = super::constructions::errors::slip(text, &var.profile, super::constructions::errors::key_of(text));
        *text = slipped;
    }
    // A filler before a statement ("Well, the bread is ready."): the speaker's own, the meaning is the same.
    if let (Ok(text), Some(w), Act::Assert) = (out.as_mut(), var.idiom.opener_word(), plan.utt.act) {
        if plan.register != Register::Curt && !text.ends_with('?') && text.contains(' ') {
            *text = with_opener(w, text);
        }
    }
    if out.is_err() && std::env::var_os("UKNOWN_COMPOSER_LOG").is_some() {
        eprintln!("COMPMSG\t{:?}\t{:?} {:?}\t{:?}\t{:?}", out, message.act, message.certainty, message.nodes, message.names);
    }
    out
}

/// "Well, the bread is ready.": the filler, then the sentence with its first word in lower case where that
/// word is never a name ("I" and the function words); otherwise the filler is a sentence of its own.
fn with_opener(w: &str, text: &str) -> String {
    let first = text.split(|c: char| !c.is_alphabetic() && c != '\'').next().unwrap_or("");
    let plain = matches!(first, "The" | "There" | "It" | "We" | "You" | "They" | "This" | "That" | "These" | "Those" | "He" | "She" | "Not" | "No" | "Nothing" | "Nobody" | "Everyone" | "Some" | "A" | "An" | "My" | "Your" | "Our");
    let mut chars = text.chars();
    let head = cap_first(w);
    if plain {
        let low: String = chars.next().map(|f| f.to_lowercase().chain(chars).collect()).unwrap_or_default();
        format!("{head}, {low}")
    } else if first == "I" {
        format!("{head}, {text}")
    } else {
        format!("{head}. {text}")
    }
}

pub(super) fn realize_with(plan: &SpeechPlan, cx: &LanguageContext, var: Variation, phrase: u32) -> Realization {
    realize_by(plan, cx, var, phrase, composer_on())
}

thread_local! {
    static OLD_CALLS: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// How many times this thread has run the old realizer for a text (packet 4L11): with the composer
/// on, a line is worded without it unless the composer has a gap for it.
pub fn old_realizer_calls() -> u32 {
    OLD_CALLS.with(std::cell::Cell::get)
}

/// The old realizer's text of a plan, with the concepts it used and the roles it lost.
fn old_realize(plan: &SpeechPlan, cx: &LanguageContext, var: Variation) -> (String, Vec<Concept>, Vec<Role>) {
    OLD_CALLS.with(|n| n.set(n.get() + 1));
    let mut r = R { var, cx, used: Vec::new(), lost: Vec::new(), curt: plan.register == Register::Curt };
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
    (text, r.used, r.lost)
}

impl R<'_> {
    /// What of a clause the speaker can say: every concept it holds, or the nearest more general
    /// one; a role whose concept cannot be said is lost. The composer words the clause itself.
    fn cover(&mut self, c: &Content) {
        if self.avail(c.pred).is_none() {
            self.lose_all(c);
            return;
        }
        let roles = [
            (&c.agent, Role::Agent),
            (&c.patient, Role::Patient),
            (&c.thing, Role::Thing),
            (&c.owner, Role::Owner),
            (&c.place, Role::Place),
            (&c.source, Role::Agent),
        ];
        for (arg, role) in roles {
            if let Arg::Thing { concept, .. } = arg {
                if self.avail(*concept).is_none() {
                    self.lose(role);
                }
            }
        }
        let mut time = Some(&c.time);
        while let Some(t) = time {
            time = None;
            match t {
                Time::Today if self.avail(Concept::Today).is_none() => self.lose(Role::Time),
                Time::Tonight if self.avail(Concept::Night).is_none() => self.lose(Role::Time),
                Time::Tomorrow if self.avail(Concept::Tomorrow).is_none() => self.lose(Role::Time),
                Time::Yesterday if self.avail(Concept::Yesterday).is_none() => self.lose(Role::Time),
                Time::Day(_) if self.exact(Concept::Day).is_none() => self.lose(Role::Time),
                Time::Until(inner) => time = Some(inner),
                _ => {}
            }
        }
        if c.coins.is_some() && self.exact(Concept::Coin).is_none() {
            self.lose(Role::Qty);
        }
        if let Some(r) = &c.reason {
            self.cover(r);
        }
        if let Some(l) = &c.link {
            for o in &l.others {
                self.cover(o);
            }
        }
    }
}

/// The concepts the composer's line of a plan uses and the roles it cannot say.
fn coverage(plan: &SpeechPlan, cx: &LanguageContext, var: Variation) -> (Vec<Concept>, Vec<Role>) {
    let mut r = R { var, cx, used: Vec::new(), lost: Vec::new(), curt: plan.register == Register::Curt };
    if let Some(c) = &plan.utt.content {
        match plan.utt.act {
            // These acts say a word of their own and drop the content they were given.
            Act::Greet | Act::Thank | Act::Apologize | Act::Accept => r.lose_all(c),
            Act::Farewell => {
                let timed = c.time != Time::None && c.pred == Concept::See;
                if timed && matches!(c.time, Time::Tomorrow | Time::Later | Time::Today) {
                    r.cover(c);
                } else if timed {
                    r.lose(Role::Time);
                } else {
                    r.lose_all(c);
                }
            }
            Act::Refuse => {
                let price = c.pred == Concept::Buy && c.agent == Arg::Speaker && !c.neg;
                let stock = c.pred == Concept::Have && !c.neg && c.agent == Arg::Speaker && c.thing == Arg::None && c.qty.is_some();
                let can_say = !c.neg && c.agent == Arg::Speaker && !matches!(c.pred, Concept::Be | Concept::Name | Concept::Cost);
                if !price && !stock && can_say {
                    r.cover(c);
                } else {
                    r.lose_all(c);
                }
            }
            // An offer or a promise is the speaker's own; whose else it is, the agent is lost.
            Act::Offer => {
                if c.agent != Arg::Speaker && !(c.agent == Arg::Addressee && c.place != Arg::None) && real_arg(&c.agent) {
                    r.lose(Role::Agent);
                }
                r.cover(c);
            }
            Act::Promise => {
                if c.agent != Arg::Speaker && real_arg(&c.agent) {
                    r.lose(Role::Agent);
                }
                r.cover(c);
            }
            Act::Propose => {
                if real_arg(&c.agent) && !matches!(c.agent, Arg::Third(4) | Arg::Speaker) {
                    r.lose(Role::Agent);
                }
                r.cover(c);
            }
            Act::Request => {
                if c.agent != Arg::Speaker && c.agent != Arg::Addressee && real_arg(&c.agent) {
                    r.lose(Role::Agent);
                }
                r.cover(c);
            }
            _ => r.cover(c),
        }
    }
    (r.used, r.lost)
}

/// As [`realize_with`], the text of the plan from the composer when `composer` is set and the
/// plan's message holds all of it. The old realizer is run only for a plan the composer has a gap
/// for.
pub(super) fn realize_by(plan: &SpeechPlan, cx: &LanguageContext, var: Variation, phrase: u32, composer: bool) -> Realization {
    realize_inner(plan, cx, var, phrase, composer, true).expect("the old realizer words every plan")
}

/// Whether the speaker can say the concept or a more general one.
fn sayable(c: Concept, cx: &LanguageContext) -> bool {
    let mut cur = Some(c);
    while let Some(k) = cur {
        if cx.says.binary_search(&k).is_ok() {
            return true;
        }
        cur = lex::general(k);
    }
    false
}

/// The plan with the roles in `lost` left out, its message to be made again from what is left (6L8).
fn pruned(plan: &SpeechPlan, lost: &[Role]) -> Option<SpeechPlan> {
    let mut p = plan.clone();
    let c = p.utt.content.as_mut()?;
    for r in lost {
        match r {
            Role::Agent => {
                c.agent = Arg::None;
                c.source = Arg::None;
            }
            Role::Patient => c.patient = Arg::None,
            Role::Thing => c.thing = Arg::None,
            Role::Owner => c.owner = Arg::None,
            Role::Place => c.place = Arg::None,
            Role::Time => c.time = Time::None,
            Role::Qty => {
                c.qty = None;
                c.coins = None;
            }
        }
    }
    if let Some(f) = c.frame.as_mut() {
        f.message = None;
    }
    Some(p)
}

/// The line of a plan's own message and nothing else: none where the composer has a gap for the message or the
/// speaker lacks a concept of it (the old realizer would be needed, and it words the plan, not the message).
pub(super) fn realize_composed(plan: &SpeechPlan, cx: &LanguageContext, var: Variation, phrase: u32) -> Option<Realization> {
    realize_inner(plan, cx, var, phrase, true, false)
}

fn realize_inner(plan: &SpeechPlan, cx: &LanguageContext, var: Variation, phrase: u32, composer: bool, old_ok: bool) -> Option<Realization> {
    if plan.utt.act == Act::Assert && plan.certainty == Certainty::Sure {
        if let Some(c) = &plan.utt.content {
            if let Some(years) = super::speech::stated_age(c) {
                let text = if c.brief_age { format!("I am {years}.") } else { format!("I am {years} years old.") };
                return Some(Realization { text, used: vec![Concept::Year], lost: Vec::new() });
            }
        }
    }
    let mut fresh: Option<(String, Vec<Concept>, Vec<Role>)> = None;
    if composer {
        let (used, lost) = coverage(plan, cx, var);
        // A plan that loses a concept the speaker lacks is left to the old realizer, whose partial text
        // the callers read; the acts that say a word of their own and drop their content are composed.
        let own_word = matches!(plan.utt.act, Act::Greet | Act::Thank | Act::Apologize | Act::Accept | Act::Farewell | Act::Refuse | Act::Clarify);
        if !lost.is_empty() && !own_word {
            note_composer("old: a concept the speaker lacks");
            if std::env::var_os("UKNOWN_COMPOSER_LOG").is_some() {
                eprintln!("COMPGAP\tlacks {lost:?}\t{:?}\t{}", plan.utt.act, plan.utt.content.as_ref().map(|c| format!("{c:?}").replace("None", "-")).unwrap_or_default());
            }
        } else {
            match composed(plan, cx, var) {
                Ok(t) => {
                    note_composer("composed");
                    fresh = Some((t, used, lost));
                }
                Err(g) => {
                    note_composer(&format!("old: {}", gap_kind(&g)));
                    if std::env::var_os("UKNOWN_COMPOSER_LOG").is_some() {
                        eprintln!("COMPGAP\t{g:?}\t{:?}\t{}", plan.utt.act, plan.utt.content.as_ref().map(|c| format!("{c:?}").replace("None", "-")).unwrap_or_default());
                    }
                }
            }
        }
    }
    // A speaker who lacks a concept of the plan says the rest (the old realizer's partial line): the composer words
    // the plan with those roles left out, when the event itself can be said (6L8).
    if fresh.is_none() && old_ok && composer {
        let (used, lost) = coverage(plan, cx, var);
        let event_said = plan.utt.content.as_ref().is_some_and(|c| sayable(c.pred, cx));
        // An offer with no agent says "Someone can give me bread." and is read as a statement: the offer keeps the old realizer.
        let keeps_agent = plan.utt.act == Act::Offer && lost.contains(&Role::Agent);
        if !lost.is_empty() && event_said && !keeps_agent {
            if let Some(Ok(t)) = pruned(plan, &lost).map(|p| composed(&p, cx, var)) {
                note_composer("composed without what the speaker lacks");
                fresh = Some((t, used, lost));
            }
        }
    }
    let (mut text, used, lost) = match fresh {
        Some(f) => f,
        None if old_ok => {
            let r = old_realize(plan, cx, var);
            if std::env::var_os("UKNOWN_COMPOSER_LOG").is_some() {
                if composer { eprintln!("OLDCALL\t{:?}\t{}\t{}", plan.utt.act, plan.utt.content.as_ref().map(|c| format!("{c:?}").replace("None", "-")).unwrap_or_default(), r.0); }
            }
            r
        }
        None => return None,
    };
    if phrase != 0 && lost.is_empty() {
        text = dress(text, plan, cx, phrase);
    }
    let cue = plan.utt.cue.or(if plan.emoji { Some(Cue::Smile) } else { None });
    if let Some(cue) = cue {
        if !text.is_empty() {
            text.push(' ');
        }
        text.push_str(&cue_text(cue));
    }
    let mut used = used;
    used.sort();
    used.dedup();
    Some(Realization { text, used, lost })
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

#[cfg(test)]
mod variation_tests {
    use super::super::{Act, Arg, Content, Det, Engine, LanguageContext, LanguageEngine, Register, Utterance};
    use super::*;
    use crate::english::Certainty;

    fn plan(act: Act, c: Option<Content>, register: Register) -> SpeechPlan {
        SpeechPlan { utt: Utterance { act, content: c, cue: None }, certainty: Certainty::Sure, register, emoji: false }
    }

    #[test]
    fn every_variant_reads_back_the_same() {
        let mut cx = LanguageContext::everything();
        cx.addressee_name = Some("Ada".into());
        let mut greetings = Vec::new();
        for reg in [Register::Plain, Register::Warm, Register::Polite] {
            let p = plan(Act::Greet, None, reg);
            let base = Engine.realize(&p, &cx);
            assert_eq!(base.text, Engine.realize_varied(&p, &cx, Variation::default()).text, "variant 0 is today's wording");
            for id in 0..4u8 {
                let t = Engine.realize_varied(&p, &cx, Variation { greeting: id, item: 0, ..Default::default() }).text;
                let a = Engine.analyze(&t, &cx);
                assert_eq!(a.readings[0].utt.act, Act::Greet, "{t}");
                greetings.push(t);
            }
        }
        greetings.sort();
        greetings.dedup();
        assert!(greetings.len() >= 6, "at least three forms: {greetings:?}");
        let mut c = Content::new(Concept::Need);
        c.agent = Arg::Speaker;
        c.thing = Arg::Thing { concept: Concept::Wood, det: Det::Bare, referent: None };
        let p = plan(Act::Assert, Some(c), Register::Plain);
        let (t0, t1) = (
            Engine.realize_varied(&p, &cx, Variation { greeting: 0, item: 0, ..Default::default() }).text,
            Engine.realize_varied(&p, &cx, Variation { greeting: 0, item: 1, ..Default::default() }).text,
        );
        assert_ne!(t0, t1);
        let (a0, a1) = (Engine.analyze(&t0, &cx), Engine.analyze(&t1, &cx));
        assert_eq!(a0.readings[0].utt, a1.readings[0].utt, "{t0} / {t1}");
    }

    #[test]
    fn wheat_flour_and_grain_keep_their_terms_and_mass_forms() {
        let mut cx = LanguageContext::everything();
        // Flour is intentionally outside the frozen villager vocabulary, but it can be spoken
        // when a speaker has learned the term.
        cx.knows.extend([Concept::Grain, Concept::Flour]);
        cx.knows.sort_unstable();
        cx.says.extend([Concept::Grain, Concept::Flour]);
        cx.says.sort_unstable();
        for (concept, word) in [
            (Concept::Wheat, "wheat"),
            (Concept::Flour, "flour"),
            (Concept::Grain, "grain"),
        ] {
            let thing = Arg::Thing { concept, det: Det::Bare, referent: None };

            let mut need = Content::new(Concept::Need);
            need.agent = Arg::Speaker;
            need.thing = thing.clone();
            let need_plan = plan(Act::Assert, Some(need), Register::Plain);
            let plain = Engine.realize_varied(&need_plan, &cx, Variation { item: 0, ..Default::default() }).text;
            let varied = Engine.realize_varied(&need_plan, &cx, Variation { item: 1, ..Default::default() }).text;
            assert_eq!(plain, format!("I need {word}."));
            assert_eq!(varied, plain, "item variation cannot rename {word}");
            assert!(!Variation::item_varies(concept));
            assert_eq!(Engine.analyze(&plain, &cx).readings[0].utt, need_plan.utt);

            let mut quantity = Content::new(Concept::Have);
            quantity.agent = Arg::Speaker;
            quantity.thing = thing.clone();
            quantity.qty = Some(3);
            let quantity_plan = plan(Act::Assert, Some(quantity), Register::Plain);
            let quantity_text = Engine.realize(&quantity_plan, &cx).text;
            assert_eq!(quantity_text, format!("I have three measures of {word}."));
            assert_eq!(Engine.analyze(&quantity_text, &cx).readings[0].utt, quantity_plan.utt);

            let mut refusal = Content::new(Concept::Have);
            refusal.agent = Arg::Speaker;
            refusal.thing = thing;
            refusal.neg = true;
            let refusal_plan = plan(Act::Assert, Some(refusal), Register::Plain);
            let refusal_text = Engine.realize(&refusal_plan, &cx).text;
            assert_eq!(refusal_text, format!("I don't have {word}."));
            assert_eq!(Engine.analyze(&refusal_text, &cx).readings[0].utt, refusal_plan.utt);
        }
        assert!(Variation::item_varies(Concept::Wood));
    }

    fn thing(concept: Concept) -> Arg {
        Arg::Thing { concept, det: Det::Bare, referent: None }
    }

    #[test]
    fn every_phrase_reads_back_the_same_and_the_first_is_the_plain_wording() {
        let mut cx = LanguageContext::everything();
        cx.addressee_name = Some("Ada".into());
        let the = |concept| Arg::Thing { concept, det: Det::The, referent: None };
        let mut plans = Vec::new();
        for pred in [Concept::Need, Concept::Want] {
            for what in [Concept::Wheat, Concept::Sleep, Concept::Food] {
                let mut c = Content::new(pred);
                c.agent = Arg::Speaker;
                c.thing = if what == Concept::Sleep { thing(Concept::Sleep) } else { thing(what) };
                plans.push(plan(Act::Assert, Some(c), Register::Plain));
            }
        }
        for w in [Concept::Morning, Concept::Day, Concept::Evening, Concept::Work] {
            let mut c = Content::new(Concept::Be);
            c.agent = the(w);
            c.quality = Some(crate::english::Quality::Fine);
            plans.push(plan(Act::Assert, Some(c), Register::Plain));
        }
        for (inn, qty) in [(Concept::Inn, Some(4)), (Concept::Farm, Some(10)), (Concept::Inn, None)] {
            let mut c = Content::new(Concept::Have);
            c.agent = the(inn);
            c.thing = thing(Concept::Wood);
            c.qty = qty;
            c.neg = qty.is_none();
            let mut p = plan(Act::Assert, Some(c.clone()), Register::Plain);
            plans.push(p.clone());
            p.certainty = Certainty::Heard;
            plans.push(p);
        }
        let mut c = Content::new(Concept::Have);
        c.agent = Arg::Speaker;
        c.thing = thing(Concept::Work);
        plans.push(plan(Act::Assert, Some(c), Register::Plain));
        for qty in [1u32, 3] {
            let mut c = Content::new(Concept::Bring);
            c.agent = Arg::Addressee;
            c.patient = Arg::Speaker;
            c.thing = Arg::Thing { concept: Concept::Wood, det: if qty > 1 { Det::Bare } else { Det::Some }, referent: None };
            c.qty = (qty > 1).then_some(qty);
            plans.push(plan(Act::Request, Some(c), Register::Plain));
        }
        for reg in [Register::Plain, Register::Warm, Register::Polite] {
            plans.push(plan(Act::Greet, None, reg));
        }
        for p in &plans {
            let base = Engine.realize_varied(p, &cx, Variation::default());
            assert_eq!(base.text, Engine.realize_phrased(p, &cx, Variation::default(), 0).text, "form 0 is today's wording");
            assert_eq!(base.text, Engine.realize_phrased(p, &cx, Variation::default(), PHRASES).text);
            assert!(!Engine.analyze(&base.text, &cx).readings.is_empty(), "no reading of {:?}", base.text);
            let want = Engine.analyze(&base.text, &cx).readings[0].utt.clone();
            let mut seen = Vec::new();
            for ph in 0..PHRASES {
                let t = Engine.realize_phrased(p, &cx, Variation::default(), ph).text;
                let a = Engine.analyze(&t, &cx);
                assert!(!a.readings.is_empty(), "form {ph}: no reading of {t:?}");
                let r = &a.readings[0];
                assert_eq!(canon(&r.utt), canon(&want), "form {ph}: {t} / {}", base.text);
                assert_eq!(r.certainty, Engine.analyze(&base.text, &cx).readings[0].certainty, "form {ph}: {t}");
                assert!(marker_count(&t) <= 1, "form {ph}: two markers in {t:?}");
                assert!(p.utt.act != Act::Greet || marker_count(&t) == 0, "form {ph}: a marker in a greeting {t:?}");
                seen.push(t);
            }
            println!("FORMS {seen:?}");
            seen.sort();
            seen.dedup();
            let n = seen.len();
            assert!(n >= if p.utt.act == Act::Greet { 3 } else { 4 }, "at least three or four forms of {}: {seen:?}", base.text);
        }
    }
}

