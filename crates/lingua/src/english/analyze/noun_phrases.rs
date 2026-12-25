//! The noun phrases of a line: names, pronouns, numbers, times and prepositional phrases.

use super::*;

impl<'a> P<'a> {
    pub(super) fn name_arg(&self, name: String) -> Arg {
        let same = |o: &Option<String>| o.as_ref().is_some_and(|n| n.to_lowercase() == name.to_lowercase());
        if same(&self.cx.speaker_name) {
            Arg::Speaker
        } else if same(&self.cx.addressee_name) {
            Arg::Addressee
        } else {
            Arg::Name(name)
        }
    }

    pub(super) fn resolve_it(&self, amb: &mut bool) -> Arg {
        let cands: Vec<&Referent> = self.cx.referents.iter().filter(|r| !r.person).collect();
        let from_last = self.cx.last.as_ref().and_then(|u| u.content.as_ref()).and_then(|c| match &c.thing {
            Arg::Thing { concept, .. } => Some(*concept),
            _ => None,
        });
        let pick = |r: &Referent| Arg::Thing { concept: r.concept, det: Det::The, referent: Some(r.id) };
        match cands.len() {
            0 => match from_last {
                Some(concept) => Arg::Thing { concept, det: Det::The, referent: None },
                None => Arg::Third(2),
            },
            1 => pick(cands[0]),
            _ => {
                if let Some(lc) = from_last {
                    let same: Vec<&&Referent> = cands.iter().filter(|r| r.concept == lc).collect();
                    if same.len() == 1 {
                        return pick(same[0]);
                    }
                }
                *amb = true;
                pick(cands[cands.len() - 1])
            }
        }
    }

    pub(super) fn resolve_person(&self, n: u8, amb: &mut bool) -> Arg {
        let sp = self.cx.speaker_name.as_deref().map(str::to_lowercase);
        let ad = self.cx.addressee_name.as_deref().map(str::to_lowercase);
        let cands: Vec<&Referent> = self
            .cx
            .referents
            .iter()
            .filter(|r| r.person)
            .filter(|r| {
                let nm = r.name.as_deref().map(str::to_lowercase);
                nm.is_none() || (nm != sp && nm != ad)
            })
            .collect();
        let pick = |r: &Referent| match &r.name {
            Some(nm) => Arg::Name(nm.clone()),
            None => Arg::Thing { concept: r.concept, det: Det::The, referent: Some(r.id) },
        };
        match cands.len() {
            0 => Arg::Third(n),
            1 => pick(cands[0]),
            _ => {
                *amb = true;
                pick(cands[cands.len() - 1])
            }
        }
    }

    /// A number at the cursor, with "twenty five" joined.
    pub(super) fn number(&mut self) -> Option<u32> {
        let n = self.w.get(self.i)?.num?;
        self.i += 1;
        if n >= 20 && n % 10 == 0 && n < 100 {
            if let Some(m) = self.w.get(self.i).and_then(|w| w.num).filter(|m| (1..10).contains(m)) {
                self.i += 1;
                return Some(n + m);
            }
        }
        Some(n)
    }

    pub(super) fn np(&mut self) -> Option<Np> {
        let start = self.i;
        let w = self.w.get(self.i)?.clone();
        let mut amb = false;
        let pron = |arg: Arg, amb: bool| Np { pron: true, amb, ..Np::new(arg) };
        match w.t.as_str() {
            "i" | "me" => {
                self.i += 1;
                return Some(pron(Arg::Speaker, false));
            }
            "you" => {
                self.i += 1;
                return Some(pron(Arg::Addressee, false));
            }
            "he" | "him" => {
                self.i += 1;
                let a = self.resolve_person(0, &mut amb);
                return Some(pron(a, amb));
            }
            "she" => {
                self.i += 1;
                let a = self.resolve_person(1, &mut amb);
                return Some(pron(a, amb));
            }
            "her" if !self.nominal(1) => {
                self.i += 1;
                let a = self.resolve_person(1, &mut amb);
                return Some(pron(a, amb));
            }
            "it" => {
                self.i += 1;
                let a = self.resolve_it(&mut amb);
                return Some(pron(a, amb));
            }
            "they" | "them" => {
                self.i += 1;
                return Some(pron(Arg::Third(3), false));
            }
            "we" | "us" => {
                self.i += 1;
                return Some(pron(Arg::Third(4), false));
            }
            "someone" | "somebody" | "anyone" => {
                self.i += 1;
                return Some(Np::new(Arg::Thing { concept: Concept::Person, det: Det::Some, referent: None }));
            }
            "something" | "anything" => {
                self.i += 1;
                return Some(Np::new(Arg::Thing { concept: Concept::Thing, det: Det::Some, referent: None }));
            }
            _ => {}
        }
        let mut det = Det::Bare;
        let mut owner = None;
        match w.t.as_str() {
            "the" => det = Det::The,
            "a" | "an" => det = Det::A,
            "some" | "any" => det = Det::Some,
            // "another loaf": one more.
            "another" if self.nominal(1) => {
                self.i += 1;
                let mut np = self.np()?;
                np.qty.get_or_insert(1);
                return Some(np);
            }
            "this" | "that" | "these" | "those" => {
                if !self.nominal(1) {
                    self.i += 1;
                    let a = self.resolve_it(&mut amb);
                    return Some(pron(a, amb));
                }
                det = if matches!(w.t.as_str(), "this" | "these") { Det::This } else { Det::That };
            }
            "my" | "your" | "his" | "her" | "their" | "our" | "its" => {
                if !self.nominal(1) {
                    return None;
                }
                let (d, o) = match w.t.as_str() {
                    "my" => (Det::My, Arg::Speaker),
                    "your" => (Det::Your, Arg::Addressee),
                    "his" => (Det::His, Arg::Third(0)),
                    "her" => (Det::Her, Arg::Third(1)),
                    "their" => (Det::Their, Arg::Third(3)),
                    "our" => (Det::The, Arg::Third(4)),
                    _ => (Det::The, Arg::Third(2)),
                };
                det = d;
                owner = Some(o);
            }
            _ => {}
        }
        if det != Det::Bare {
            self.i += 1;
        }
        let mut qty = None;
        if self.w.get(self.i).is_some_and(|w| w.num.is_some()) {
            qty = self.number();
        } else if det == Det::A && self.t(0) == "couple" && self.t(1) == "of" && self.nominal(2) {
            // "a couple of loaves"
            self.i += 2;
            qty = Some(2);
        } else if det == Det::A && self.t(0) == "few" && self.nominal(1) {
            // "a few loaves"
            self.i += 1;
            qty = Some(3);
        }
        // "two pieces of wood"
        if qty.is_some() && matches!(self.t(0), "piece" | "pieces" | "measure" | "measures") && self.t(1) == "of" {
            self.i += 2;
        }
        // Unknown words before the head are adjectives; so are the qualities of the lexicon
        // ("a stale bread"), the first of which the clause keeps.
        // "afraid" and "safe" are function words (the discourse "I am afraid I can't"); "safe"
        // is a quality before a noun too, "afraid" is not.
        while let Some(w) = self.w.get(self.i) {
            let fw_quality = w.fw.then(|| lex::quality_word(&w.t)).flatten().filter(|q| *q != Quality::Afraid);
            if !(w.loose() || fw_quality.is_some()) || !self.nominal(1) {
                break;
            }
            if let Some(q) = w.qual.or(fw_quality) {
                self.attr.get_or_insert(q);
            }
            self.i += 1;
        }
        let head = self.w.get(self.i).cloned();
        let mut np = Np::new(Arg::None);
        np.owner = owner;
        match head {
            Some(h) if h.nn.is_some() => {
                self.i += 1;
                let c = h.nn.map_or(Concept::Thing, |x| x.0);
                if c == Concept::Coin && (qty.is_some() || det == Det::A) {
                    np.coins = Some(qty.unwrap_or(1));
                    qty = None;
                } else {
                    np.arg = Arg::Thing { concept: c, det: if det == Det::Some && h.nn.is_some_and(|x| x.1) && !lex::entry(c).mass { Det::Bare } else { det }, referent: None };
                }
                // "a bowl of water"
                if self.t(0) == "of"
                    && matches!(c, Concept::Bowl | Concept::Cup | Concept::Bread | Concept::Basket | Concept::Bag)
                    && self.w.get(self.i + 1).is_some_and(|w| w.nn.is_some())
                {
                    self.i += 1;
                    if let Some(inner) = self.np() {
                        np.arg = inner.arg;
                    }
                }
            }
            Some(h) if h.loose() => {
                self.i += 1;
                if let Some(q) = h.qual {
                    self.attr.get_or_insert(q);
                }
                while self.w.get(self.i).is_some_and(W::loose) {
                    self.i += 1;
                }
                np.arg = Arg::Unknown;
            }
            Some(h) if h.name && det == Det::Bare && qty.is_none() => {
                let mut name = h.orig.clone();
                self.i += 1;
                while self.w.get(self.i).is_some_and(|w| w.name) {
                    name.push(' ');
                    name.push_str(&self.w[self.i].orig);
                    self.i += 1;
                }
                np.arg = self.name_arg(name);
            }
            _ => {
                if qty.is_none() {
                    self.i = start;
                    return None;
                }
            }
        }
        np.qty = qty;
        // possessive: "Ada's axe", "the baker's axe"
        if self.t(0) == "'s" && self.nominal(1) && !matches!(np.arg, Arg::None) {
            self.i += 1;
            let mut inner = self.np()?;
            inner.owner = Some(np.arg);
            if let Arg::Thing { det, .. } = &mut inner.arg {
                *det = Det::The;
            }
            return Some(inner);
        }
        // "the axe of Ada"
        if self.t(0) == "of" && matches!(np.arg, Arg::Thing { .. }) {
            let k = self.w.get(self.i + 1);
            if k.is_some_and(|w| w.name || matches!(w.t.as_str(), "me" | "you" | "him" | "her" | "them" | "us")) {
                self.i += 1;
                if let Some(o) = self.np() {
                    np.owner = Some(o.arg);
                }
            }
        }
        Some(np)
    }

    pub(super) fn time_core(&mut self) -> Option<Time> {
        let w = self.w.get(self.i)?.clone();
        let lead = |c: Concept| w.nn.is_some_and(|(k, _)| k == c);
        // "three days ago"
        let ago = w.num.filter(|n| (2..=7).contains(n)).filter(|_| {
            self.w.get(self.i + 1).and_then(|x| x.nn).is_some_and(|(k, _)| k == Concept::Day) && self.w.get(self.i + 2).is_some_and(|x| x.t == "ago")
        });
        let t = if let Some(n) = ago {
            self.i += 2;
            Time::Ago(n as u8)
        } else if lead(Concept::Today) {
            Time::Today
        } else if lead(Concept::Tomorrow) {
            Time::Tomorrow
        } else if lead(Concept::Yesterday) {
            Time::Yesterday
        } else if w.t == "now" {
            Time::Now
        } else if let Some(t) = lex::time_unit(&w.t) {
            // "these days", "lately": a period up to now
            t
        } else if w.t == "later" || w.t == "soon" {
            Time::Later
        } else if w.t == "earlier" {
            Time::Earlier
        } else if w.t == "last" && self.w.get(self.i + 1).and_then(|n| n.nn).is_some_and(|(k, _)| matches!(k, Concept::Morning | Concept::Evening | Concept::Night)) {
            // "last night" is the night of yesterday; the part of the day is dropped after the day, as for "yesterday morning"
            Time::Yesterday
        } else if w.t == "last" && self.w.get(self.i + 1).and_then(|n| n.nn).is_some_and(|(k, _)| matches!(k, Concept::Week | Concept::Year)) {
            self.i += 1;
            Time::Earlier
        } else if w.t == "tonight" {
            Time::Today
        } else if w.t == "this" {
            let n = self.w.get(self.i + 1)?;
            if n.nn.is_some_and(|(k, _)| matches!(k, Concept::Morning | Concept::Evening | Concept::Night)) {
                self.i += 1;
                Time::Today
            } else {
                return None;
            }
        } else if lead(Concept::Day) {
            let word = self.w.get(self.i + 1)?;
            let number = word.num.map(u64::from).or_else(|| word.t.parse::<u64>().ok())?;
            let n = u32::try_from(number.checked_sub(1)?).ok()?;
            self.i += 1;
            Time::Day(n)
        } else {
            return None;
        };
        self.i += 1;
        if matches!(t, Time::Today | Time::Tomorrow | Time::Yesterday)
            && self
                .w
                .get(self.i)
                .and_then(|w| w.nn)
                .is_some_and(|(k, _)| matches!(k, Concept::Morning | Concept::Evening | Concept::Night))
        {
            self.i += 1;
        }
        Some(t)
    }

    pub(super) fn time(&mut self) -> Option<Time> {
        let save = self.i;
        let t0 = self.t(0).to_string();
        let r = match t0.as_str() {
            "until" | "till" | "by" | "before" => {
                self.i += 1;
                // "before sunset", "by evening": the end of the day is the limit
                if self.w.get(self.i).and_then(|w| w.nn).is_some_and(|(c, _)| c == Concept::Evening) {
                    self.i += 1;
                    Some(Time::Until(Box::new(Time::Today)))
                } else {
                    self.time_core().map(|t| Time::Until(Box::new(t)))
                }
            }
            "on" if self.w.get(self.i + 1).and_then(|w| w.nn).is_some_and(|(c, _)| is_weekday(c)) => {
                let c = self.w[self.i + 1].nn.map(|(c, _)| c)?;
                self.i += 2;
                Some(Time::Weekday(c))
            }
            "on" if self.w.get(self.i + 1).is_some_and(|w| w.nn.is_some_and(|(c, _)| c == Concept::Day)) => {
                self.i += 1;
                self.time_core()
            }
            _ => self.time_core(),
        };
        if r.is_none() {
            self.i = save;
        }
        r
    }

    pub(super) fn note(&mut self, np: &Np) {
        if np.amb {
            self.ambiguous = true;
        }
    }

    pub(super) fn set_subject(&mut self, c: &mut Content, np: Np) {
        self.note(&np);
        if np.qty.is_some() && c.qty.is_none() {
            c.qty = np.qty;
        }
        if let (Some(o), Arg::None) = (&np.owner, &c.owner) {
            c.owner = o.clone();
        }
        if let Some(n) = np.coins {
            c.coins = Some(n);
        }
        c.agent = np.arg;
    }

    pub(super) fn assign(&mut self, c: &mut Content, m: &Meta, np: Np) -> bool {
        self.note(&np);
        if let Some(n) = np.coins {
            c.coins = Some(n);
        }
        if np.qty.is_some() && c.qty.is_none() {
            c.qty = np.qty;
        }
        if let (Some(o), Arg::None) = (&np.owner, &c.owner) {
            c.owner = o.clone();
        }
        let mut arg = np.arg;
        if np.pron && matches!(c.pred, Concept::Tell | Concept::Say | Concept::Know | Concept::Ask) && !is_person_arg(&arg) {
            arg = Arg::Third(2);
        }
        if arg == Arg::None {
            return true;
        }
        if m.comp {
            if c.patient == Arg::None {
                c.patient = arg;
            }
            return true;
        }
        if c.pred != Concept::Be && is_person_arg(&arg) {
            if c.patient == Arg::None {
                c.patient = arg;
                return true;
            }
            if c.thing == Arg::None {
                c.thing = arg;
                return true;
            }
        } else if c.thing == Arg::None {
            c.thing = arg;
            return true;
        } else if c.pred == Concept::Be && c.place == Arg::None {
            c.place = arg;
            return true;
        }
        self.unsupported_here();
        false
    }

    pub(super) fn prep_phrase(&mut self, c: &mut Content) -> bool {
        let prep = self.t(0).to_string();
        self.i += 1;
        if prep == "to" && self.w.get(self.i).is_some_and(|w| w.vb.is_some() && w.nn.is_none()) {
            self.i -= 1;
            self.unsupported_here();
            return false;
        }
        if let Some(t) = self.time() {
            if c.time == Time::None {
                c.time = t;
            }
            return true;
        }
        let Some(np) = self.np() else {
            self.i -= 1;
            self.unsupported_here();
            return false;
        };
        self.note(&np);
        if let Some(n) = np.coins {
            c.coins = Some(n);
            return true;
        }
        if is_person_arg(&np.arg) && super::attach::table().view_of_concept(c.pred.mcl())
            .and_then(|view| super::attach::open_ways(view, &prep, super::families::Kind::Person)).is_some()
        {
            // The turn reader will bind this phrase separately in each licensed graph.
            c.open_participant = true;
            return true;
        }
        if matches!(prep.as_str(), "for" | "alongside") && is_person_arg(&np.arg) {
            let families = super::attach::table();
            if let Some(view) = families.view_of_concept(c.pred.mcl()) {
                let role = families.role_of(view, &prep, super::families::Kind::Person)
                    .and_then(|a| families.carrier(view, a.role));
                if let Some(role @ (crate::mcl::Role::Beneficiary | crate::mcl::Role::Side)) = role {
                    c.participants.push((role, np.arg));
                    return true;
                }
            }
        }
        if np.qty.is_some() && c.qty.is_none() {
            c.qty = np.qty;
        }
        if let (Some(o), Arg::None) = (&np.owner, &c.owner) {
            c.owner = o.clone();
        }
        let arg = np.arg;
        let movement = matches!(c.pred, Concept::Go | Concept::Come | Concept::Stay);
        // "from the farm" and "to the inn" of a deed whose view carries them as the source and the goal are those
        // roles, read from the table of families (B03B). The flat place stays beside them for the readers of the
        // flat content ("Do you come from here?"); the typed role is what the message says.
        if matches!(prep.as_str(), "to" | "from") {
            if let Some(role) = origin_or_goal(&prep, c.pred, &arg) {
                c.participants.push((role, arg.clone()));
                c.place = arg;
                return true;
            }
        }
        match prep.as_str() {
            "against" => {
                use super::families::Kind;
                let kind = if is_person_arg(&arg) {
                    Some(Kind::Person)
                } else if let Arg::Thing { concept, .. } = &arg {
                    (crate::mcl::legend::entry(concept.mcl()).class
                        == crate::mcl::legend::Class::Animal)
                        .then_some(Kind::Animal)
                } else {
                    None
                };
                let table = super::attach::table();
                let carrier = table
                    .view_of_concept(c.pred.mcl())
                    .and_then(|v| table.carrier(v, table.role_of(v, &prep, kind?)?.role));
                if carrier != Some(crate::mcl::Role::Patient) || c.patient != Arg::None {
                    self.unsupported_here();
                    return false;
                }
                c.patient = arg;
            }
            "for" => {
                // of a deed that can harm, the one it is done for is never the one it is done to
                let may = crate::mcl::legend::signature(c.pred.mcl()).may;
                if is_person_arg(&arg) && may.contains(&crate::mcl::Role::Patient) && may.contains(&crate::mcl::Role::Beneficiary) {
                    c.participants.push((crate::mcl::Role::Beneficiary, arg));
                } else if is_person_arg(&arg) && c.patient == Arg::None {
                    c.patient = arg;
                } else if c.thing == Arg::None {
                    c.thing = arg;
                }
            }
            "to" => {
                if movement || !is_person_arg(&arg) {
                    c.place = arg;
                } else if c.patient == Arg::None {
                    c.patient = arg;
                }
            }
            "from" => {
                if is_person_arg(&arg) && !movement {
                    c.patient = arg;
                } else {
                    // "I took two coins from the store.": where a thing was taken from, of a deed that has a source; the
                    // flat place stays beside it
                    let sourced = !movement && crate::mcl::legend::signature(c.pred.mcl()).may.contains(&crate::mcl::Role::Source);
                    if sourced && generic_kind(&arg).is_some_and(|k| matches!(k, super::families::Kind::Place | super::families::Kind::Goods)) {
                        c.participants.push((crate::mcl::Role::Source, arg.clone()));
                    }
                    c.place = arg;
                }
            }
            "with" | "about" => {
                if c.thing == Arg::None {
                    c.thing = arg;
                } else if c.patient == Arg::None {
                    c.patient = arg;
                }
            }
            // A preposition with no arm of its own: the table of families names the role it fills in the deed
            // (docs/lingua.md section 21, wave 2 rule). Only when the table names no role is the argument a place.
            _ => match generic_reading(super::attach::table(), super::attach::table().view_of_concept(c.pred.mcl()), &prep, generic_kind(&arg)) {
                Generic::Place | Generic::Role(crate::mcl::Role::Place) => c.place = arg,
                Generic::Role(role) => c.participants.push((role, arg)),
                Generic::Unsupported => {
                    self.unsupported_here();
                    return false;
                }
            },
        }
        true
    }
}

/// The role a phrase of "to" or "from" has in the deed `pred`, when the table of families names one for the deed's
/// view and the view carries it as the goal or the source: "go to the inn" and "come from the farm" say where the
/// way ends and where it began, and "make a bowl from clay" what it is made from, which a flat place cannot (B03B).
/// Only a place or goods are read so; a person after "to" or "from" is the recipient or the holder of the deed and
/// keeps its own reading. None for a deed whose view carries the phrase otherwise, or has no row for it.
fn origin_or_goal(prep: &str, pred: Concept, arg: &Arg) -> Option<crate::mcl::Role> {
    use super::families::Kind;
    let kind = generic_kind(arg).filter(|k| matches!(k, Kind::Place | Kind::Goods))?;
    let table = super::attach::table();
    let view = table.view_of_concept(pred.mcl())?;
    let carrier = table.carrier(view, table.role_of(view, prep, kind)?.role)?;
    matches!(carrier, crate::mcl::Role::Goal | crate::mcl::Role::Source).then_some(carrier)
}
