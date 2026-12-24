//! The phrases of a clause: noun phrases, times, places, objects and names.

use super::*;

impl<'a> R<'a> {
    pub(super) fn lose(&mut self, r: Role) {
        if !self.lost.contains(&r) {
            self.lost.push(r);
        }
    }

    /// The concept itself or the nearest more general one that can be said.
    pub(super) fn avail(&mut self, c: Concept) -> Option<Concept> {
        let said = super::old::said_as(c, self.cx)?;
        // a word everybody has is not one of the counted words that a line teaches
        if self.cx.says.binary_search(&said).is_ok() && !self.used.contains(&said) {
            self.used.push(said);
        }
        Some(said)
    }

    pub(super) fn contract(&self, aux: &str, neg: bool) -> String {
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

    pub(super) fn possessive(&mut self, owner: &Arg) -> Option<String> {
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

    pub(super) fn pronoun(arg: &Arg, subject: bool) -> Option<Subj> {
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
    pub(super) fn np(&mut self, arg: &Arg, qty: Option<u32>, owner: &Arg, subject: bool) -> Option<String> {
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

    pub(super) fn subject(&mut self, c: &Content) -> Option<Subj> {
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

    pub(super) fn time_text(&mut self, t: &Time, inner: bool) -> Option<String> {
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
            Time::Ago(n) => {
                self.avail(Concept::Day)?;
                crate::marks::ago_words(u32::from(*n))?.into()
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

    pub(super) fn prep_for(&self, c: &Content, place: &Arg) -> &'static str {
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

    pub(super) fn place_text(&mut self, c: &Content) -> Option<String> {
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

    pub(super) fn coins_text(&mut self, n: u32) -> Option<String> {
        if self.exact(Concept::Coin).is_none() {
            self.lose(Role::Qty);
            return None;
        }
        Some(format!("{} {}", n, if n == 1 { "coin" } else { "coins" }))
    }

    /// The reason, time and place that close a clause.
    pub(super) fn tail(&mut self, c: &Content, parts: &mut Vec<String>, with_place: bool) {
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

    pub(super) fn do_aux(per: Per, past: bool) -> &'static str {
        if past {
            "did"
        } else if per == Per::Third {
            "does"
        } else {
            "do"
        }
    }

    pub(super) fn be_aux(per: Per, past: bool) -> &'static str {
        match (per, past) {
            (Per::First, false) => "am",
            (Per::First, true) | (Per::Third, true) => "was",
            (Per::Third, false) => "is",
            (_, true) => "were",
            (_, false) => "are",
        }
    }

    /// The things after the verb.
    pub(super) fn objects(&mut self, c: &Content, pred: Concept) -> Vec<String> {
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

    pub(super) fn name_phrase(&mut self, c: &Content) -> Option<String> {
        self.exact(Concept::Name)?;
        let owner = if real_arg(&c.owner) { self.possessive(&c.owner)? } else { "the".to_string() };
        Some(format!("{owner} name"))
    }

    pub(super) fn name_value(&mut self, c: &Content) -> Option<String> {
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
}
