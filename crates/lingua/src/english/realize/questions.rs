//! The questions: polar, wh- and the answer of a speaker who does not know.

use super::*;

impl<'a> R<'a> {
    /// An auxiliary before its subject, with the negation in its place:
    /// "don't you", "do you not".
    pub(super) fn inv(&self, aux: &str, neg: bool, subj: &str) -> String {
        if neg && self.curt && aux != "cannot" {
            format!("{aux} {subj} not")
        } else {
            format!("{} {subj}", self.contract(aux, neg))
        }
    }

    /// An inverted question: "do you have bread", "is the axe at the inn".
    pub(super) fn polar(&mut self, c: &Content) -> Option<String> {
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

    pub(super) fn wh_clause(&mut self, wh: Wh, c: &Content) -> Option<String> {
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

    pub(super) fn dont_know(&mut self) -> String {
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
}
