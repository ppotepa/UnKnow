//! The clauses of a line: arguments, verb phrases, fragments and the questions about status, cost and follow-ups.

use super::*;

impl<'a> P<'a> {
    /// The arguments after the verb, up to the end. False on unsupported syntax.
    pub(super) fn args(&mut self, c: &mut Content, m: &Meta) -> bool {
        while !self.end() {
            let t = self.t(0).to_string();
            if t == "," || IGNORE.contains(&t.as_str()) {
                self.i += 1;
                continue;
            }
            // "Is there any bread left?": what remains of a stock is the stock; the word closes the clause
            // after a noun (after "have" or "be" it is the verb "left").
            if t == "left" && self.i > 0 && self.i + 1 >= self.w.len() && (self.w[self.i - 1].nn.is_some() || self.w[self.i - 1].unk) {
                self.i += 1;
                continue;
            }
            if let Some(tm) = self.time() {
                if c.time == Time::None {
                    c.time = tm;
                }
                continue;
            }
            if t == "because" {
                self.i += 1;
                return match self.clause_decl() {
                    Some(inner) => {
                        c.reason = Some(Box::new(inner));
                        true
                    }
                    None => {
                        self.unsupported_here();
                        false
                    }
                };
            }
            if STOP.contains(&t.as_str()) {
                self.unsupported_here();
                return false;
            }
            if PREPS.contains(&t.as_str()) {
                if !self.prep_phrase(c) {
                    return false;
                }
                continue;
            }
            if self.np_start(0) {
                match self.np() {
                    Some(np) => {
                        if !self.assign(c, m, np) {
                            return false;
                        }
                        continue;
                    }
                    None => {
                        self.unsupported_here();
                        return false;
                    }
                }
            }
            if self.w[self.i].unk || self.w[self.i].qual.is_some() {
                self.i += 1;
                continue;
            }
            self.unsupported_here();
            return false;
        }
        true
    }

    /// The part after the auxiliaries: negation, the main verb, a complement.
    /// False when there is no verb.
    pub(super) fn after_aux(&mut self, c: &mut Content, m: &mut Meta) -> bool {
        while matches!(self.t(0), "not" | "never") {
            c.neg = true;
            m.nots += 1;
            self.i += 1;
        }
        if m.be {
            let going = self.t(0) == "going"
                && self.t(1) == "to"
                && self.w.get(self.i + 2).is_some_and(|w| w.vb.is_some() && !w.fw);
            if going {
                self.i += 2;
                m.going = true;
            } else if !self.w.get(self.i).is_some_and(|w| w.vb.is_some_and(|(_, f)| f == Form::Ing) && w.nn.is_none()) {
                c.pred = Concept::Be;
                return true;
            }
        }
        let Some(w) = self.w.get(self.i).cloned() else { return false };
        if let Some((v, form)) = w.vb {
            c.pred = v;
            if v == Concept::Fight && form == Form::Past {
                c.frame = Some(Frame {
                    tense: Some(crate::mcl::Tense::Past),
                    aspect: None,
                    modality: crate::mcl::Modality::None,
                    act: None,
                    message: None,
                });
            }
            self.i += 1;
        } else if w.loose() && m.modal.is_some() {
            c.pred = Concept::Do;
            self.i += 1;
            self.low += 15;
        } else {
            return false;
        }
        // complements with "to"
        let neg_to = c.pred == Concept::Promise && self.t(0) == "not" && self.t(1) == "to";
        let skip = if neg_to { 2 } else { 1 };
        if matches!(c.pred, Concept::Want | Concept::Need | Concept::Promise | Concept::Have)
            && (self.t(0) == "to" || neg_to)
            && self.w.get(self.i + skip).is_some_and(|w| w.vb.is_some())
        {
            if neg_to {
                c.neg = true;
            }
            self.i += skip;
            let inner = self.w[self.i].vb.map_or(Concept::Do, |v| v.0);
            self.i += 1;
            match c.pred {
                Concept::Promise => {
                    m.promise = true;
                    c.pred = inner;
                }
                Concept::Have => {
                    c.pred = Concept::Need;
                    c.thing = Arg::Thing { concept: inner, det: Det::Bare, referent: None };
                    m.comp = true;
                }
                _ => {
                    c.thing = Arg::Thing { concept: inner, det: Det::Bare, referent: None };
                    m.comp = true;
                }
            }
        } else if c.pred == Concept::Want
            && self.t(1) == "to"
            && self.w.get(self.i + 2).is_some_and(|w| w.vb.is_some())
            && object_pronoun(self.t(0)).is_some()
        {
            // "I want you to buy bread": the wish of the subject for the deed of another (valency: want Np ToInf)
            c.inner_agent = object_pronoun(self.t(0)).unwrap_or(Arg::None);
            self.i += 2;
            let inner = self.w[self.i].vb.map_or(Concept::Do, |v| v.0);
            self.i += 1;
            c.thing = Arg::Thing { concept: inner, det: Det::Bare, referent: None };
            m.comp = true;
        }
        true
    }

    /// Auxiliaries then the rest; used after a declarative subject.
    pub(super) fn verb_phrase(&mut self, c: &mut Content, m: &mut Meta) -> bool {
        // The tense a "do" auxiliary carries: "did" is the past, "do" and "does" the present. The verb that follows has no
        // form of its own to say it ("I did not steal it", "I do not steal it").
        let mut aux = None;
        loop {
            let t = self.t(0).to_string();
            if t == "refuse" && self.t(1) == "to" && self.w.get(self.i + 2).is_some_and(|w| w.vb.is_some() && !w.fw) {
                m.refuse = true;
                self.i += 2;
                break;
            } else if let Some(md) = modal_of(&t) {
                m.modal = Some(md);
            } else if matches!(t.as_str(), "do" | "does" | "did") {
                let next_verb = self.w.get(self.i + 1).is_some_and(|w| w.vb.is_some() && !w.fw);
                if !(self.t(1) == "not" || next_verb && !DETS.contains(&self.t(1))) {
                    break;
                }
                aux = Some(if t == "did" { crate::mcl::Tense::Past } else { crate::mcl::Tense::Now });
            } else if BE.contains(&t.as_str()) {
                m.be = true;
                self.i += 1;
                break;
            } else {
                break;
            }
            self.i += 1;
        }
        let verb = self.after_aux(c, m);
        // A state is said now whatever the line says (`mcl::implied`), so its "do" adds nothing; any other verb in the
        // present is said as such, which tells "I do not steal it" from "I did not steal it".
        let states = crate::english::adapt::to_legend(c.pred).is_some_and(crate::mcl::implied::is_state);
        if let (true, Some(tense), None) = (verb, aux.filter(|t| *t == crate::mcl::Tense::Past || !states), &c.frame) {
            c.frame = Some(Frame { tense: Some(tense), aspect: None, modality: crate::mcl::Modality::None, act: None, message: None });
        }
        verb
    }

    /// A declarative clause with its own subject: used for reasons.
    pub(super) fn clause_decl(&mut self) -> Option<Content> {
        let mut c = Content::new(Concept::Be);
        let mut m = Meta::default();
        let subj = self.np()?;
        self.set_subject(&mut c, subj);
        if !self.verb_phrase(&mut c, &mut m) {
            return None;
        }
        if !self.args(&mut c, &m) {
            return None;
        }
        finalize(&mut c);
        Some(c)
    }

    pub(super) fn answer_fragment(&mut self, frag: &Content) -> Option<Utterance> {
        let last = self.cx.last.clone()?;
        // The last line was the other's: its "I" is the one who now answers "you", and the other way round. The message
        // it carried says the question, so it stays behind.
        let mut c = last.content.as_ref()?.turned();
        if let Some(f) = c.frame.as_mut() {
            f.message = None;
        }
        match last.act {
            Act::Clarify
                if c.pred == Concept::Be
                    && c.thing == Arg::Asked
                    && matches!(frag.thing, Arg::Thing { .. })
                    && frag.agent == Arg::None
                    && frag.patient == Arg::None
                    && frag.place == Arg::None
                    && frag.owner == Arg::None
                    && frag.qty.is_none()
                    && frag.coins.is_none()
                    && frag.time == Time::None =>
            {
                c.thing = frag.thing.clone();
            }
            Act::AskWh(Wh::HowMuch) if frag.coins.is_some() => {
                c.coins = frag.coins;
                if frag.qty.is_some() {
                    c.qty = frag.qty;
                }
            }
            Act::AskWh(Wh::HowMany) if frag.qty.is_some() => c.qty = frag.qty,
            Act::AskWh(Wh::When) if frag.time != Time::None => c.time = frag.time.clone(),
            Act::AskWh(Wh::Where) if frag.place != Arg::None || frag.thing != Arg::None => {
                c.place = if frag.place != Arg::None { frag.place.clone() } else { frag.thing.clone() };
            }
            Act::AskWh(Wh::Who | Wh::What) if frag.thing != Arg::None => {
                for slot in [&mut c.agent, &mut c.patient, &mut c.thing, &mut c.place] {
                    if *slot == Arg::Asked {
                        *slot = frag.thing.clone();
                    }
                }
                if frag.qty.is_some() {
                    c.qty = frag.qty;
                }
            }
            Act::AskWh(Wh::Whose) if frag.thing != Arg::None => {
                if c.owner == Arg::Asked {
                    c.owner = frag.thing.clone();
                }
            }
            Act::AskIf if frag.time != Time::None => c.time = frag.time.clone(),
            Act::AskIf if frag.coins.is_some() => c.coins = frag.coins,
            _ => return None,
        }
        // What the fragment did not fill would be said as the other's question again.
        if [&c.agent, &c.patient, &c.thing, &c.place, &c.owner].contains(&&Arg::Asked) {
            return None;
        }
        self.low += 15;
        say(Act::Assert, c)
    }

    /// "how about four", "what about 4 coins": a counter-offer in coins for
    /// the thing last spoken of. Anything else after the number is not a price.
    pub(super) fn counter_number(&mut self) -> Option<Utterance> {
        let save = self.i;
        let n = self.number()?;
        let coin = self.w.get(self.i).is_some_and(|w| w.nn.is_some_and(|(c, _)| c == Concept::Coin));
        if coin {
            self.i += 1;
        }
        if self.t(0) == "for" && matches!(self.t(1), "it" | "that" | "this" | "them") {
            self.i += 2;
        }
        if !self.end() {
            self.i = save;
            return None;
        }
        let mut amb = false;
        let mut c = Content::new(Concept::Pay);
        c.agent = Arg::Speaker;
        c.patient = Arg::Addressee;
        c.thing = self.resolve_it(&mut amb);
        c.coins = Some(n);
        self.ambiguous |= amb;
        say(Act::Propose, c)
    }

    /// Whether the line is a sum put against the price (see [`Self::sum_form`]); the cursor is left where it was.
    pub(super) fn sum_form_ahead(&mut self) -> bool {
        let (save, amb) = (self.i, self.ambiguous);
        let ok = self.sum_form().is_some();
        self.i = save;
        self.ambiguous = amb;
        ok
    }

    /// "make it fifteen", "can you do fifteen?", "would you take fifteen coins?": a counter-offer in coins for the
    /// thing last spoken of, as "how about four" is. The verb is `make it`, or `do`, `take`, `accept` asked of the listener.
    pub(super) fn sum_form(&mut self) -> Option<Utterance> {
        let save = self.i;
        let polite = matches!(self.t(0), "can" | "could" | "would" | "will") && self.t(1) == "you";
        let k = if polite { 2 } else { 0 };
        let step = match (self.t(k), self.t(k + 1)) {
            ("make", "it" | "that" | "this") => 2,
            ("do" | "take" | "accept", _) if polite => 1,
            _ => return None,
        };
        self.i += k + step;
        let found = shape!("analyze/counter_number", self.counter_number());
        if found.is_none() {
            self.i = save;
        }
        found
    }

    /// "What if I buy two?": what the listener would ask for that many of the thing last spoken of, as "How much for two?" asks.
    pub(super) fn what_if_buy(&mut self) -> Option<Utterance> {
        let save = self.i;
        if self.t(0) != "what" || self.t(1) != "if" || self.t(2) != "i" || !matches!(self.t(3), "buy" | "take" | "get") {
            return None;
        }
        self.i += 4;
        let Some(np) = self.np() else {
            self.i = save;
            return None;
        };
        if !self.end() {
            self.i = save;
            return None;
        }
        self.note(&np);
        let mut amb = false;
        let mut c = Content::new(Concept::Cost);
        c.thing = if matches!(np.arg, Arg::Thing { .. }) { np.arg } else { self.resolve_it(&mut amb) };
        c.qty = np.qty;
        self.ambiguous |= amb;
        say(Act::AskWh(Wh::HowMuch), c)
    }

    /// "I have no wheat" is "I do not have wheat".
    pub(super) fn have_no(&mut self) {
        if matches!(self.t(0), "i" | "we" | "you" | "they" | "he" | "she") && self.t(1) == "have" && self.t(2) == "no" {
            let mut have = self.w[self.i + 1].clone();
            let mut d = have.clone();
            d.t = "do".into();
            d.vb = None;
            let mut n = have.clone();
            n.t = "not".into();
            n.vb = None;
            n.nn = None;
            d.nn = None;
            have.s = have.s.min(have.e);
            self.w.splice(self.i + 1..self.i + 3, [d, n, have]);
        }
    }

    pub(super) fn too_dear_ahead(&mut self) -> bool {
        let save = self.i;
        let ok = self.too_dear().is_some();
        self.i = save;
        ok
    }

    /// "too much", "that is too expensive": the price named is refused.
    pub(super) fn too_dear(&mut self) -> Option<Utterance> {
        let k = if matches!(self.t(0), "that" | "it" | "this") && self.is_be(1) { 2 } else { 0 };
        if self.t(k) != "too" || !matches!(self.t(k + 1), "much" | "expensive" | "dear" | "high" | "pricey" | "steep") {
            return None;
        }
        if self.i + k + 2 != self.w.len() {
            return None;
        }
        self.i = self.w.len();
        let mut amb = false;
        let mut c = Content::new(Concept::Buy);
        c.agent = Arg::Speaker;
        c.thing = self.resolve_it(&mut amb);
        self.ambiguous |= amb;
        say(Act::Refuse, c)
    }

    pub(super) fn follow_up_about(&mut self) -> Option<Utterance> {
        // "what about X" / "how about X"
        let last = self.cx.last.clone();
        let mut c = last.as_ref().and_then(|u| u.content.clone()).unwrap_or_else(|| Content::new(Concept::Be));
        let m = Meta::default();
        // "how about building a road"
        if let Some(w) = self.w.get(self.i) {
            if w.vb.is_some_and(|(_, f)| f == Form::Ing) && w.nn.is_none() {
                let mut p = Content::new(w.vb.map_or(Concept::Do, |v| v.0));
                p.agent = Arg::Third(4);
                self.i += 1;
                if !self.args(&mut p, &m) {
                    return None;
                }
                finalize(&mut p);
                return say(Act::Propose, p);
            }
        }
        if let Some(u) = shape!("analyze/counter_number", self.counter_number()) {
            return Some(u);
        }
        let mut frag = Content::new(Concept::Be);
        if !self.args(&mut frag, &m) {
            return None;
        }
        if matches!(frag.thing, Arg::Thing { concept: Concept::Road, .. })
            && !last.as_ref().and_then(|u| u.content.as_ref()).is_some_and(|k| k.thing == frag.thing)
        {
            let mut q = Content::new(Concept::Build);
            q.patient = Arg::Asked;
            q.thing = frag.thing.clone();
            return say(Act::AskWh(Wh::What), q);
        }
        if frag.time != Time::None {
            c.time = frag.time.clone();
        }
        if frag.thing != Arg::None {
            c.thing = frag.thing.clone();
            c.qty = frag.qty;
            c.owner = frag.owner.clone();
        }
        if frag.place != Arg::None {
            c.place = frag.place.clone();
        }
        if frag.coins.is_some() {
            c.coins = frag.coins;
        }
        if last.is_none() {
            self.low += 40;
        }
        // after a price said ("The bread costs 3 coins."), "What about the eggs?" asks their price
        if c.pred == Concept::Cost && frag.thing != Arg::None && last.as_ref().is_some_and(|u| u.act == Act::Assert) {
            c.coins = None;
            return say(Act::AskWh(Wh::HowMuch), c);
        }
        let act = match last.as_ref().map(|u| u.act) {
            Some(a @ (Act::AskWh(_) | Act::AskIf | Act::Request)) => a,
            _ => Act::AskIf,
        };
        say(act, c)
    }

    /// "how goes the road", "how is the road going", "is the road finished".
    pub(super) fn status_question_ahead(&mut self) -> bool {
        let save = self.i;
        let ok = self.status_question().is_some();
        self.i = save;
        ok
    }

    pub(super) fn status_question(&mut self) -> Option<Utterance> {
        let how = self.t(0) == "how";
        if how {
            if !(self.t(1) == "goes" || self.is_be(1)) {
                return None;
            }
            self.i += 2;
        } else {
            self.i += 1;
        }
        let np = self.np()?;
        if !matches!(np.arg, Arg::Thing { concept: Concept::Road, .. }) {
            return None;
        }
        if how {
            self.eat("going");
        } else if !matches!(self.t(0), "finished" | "done" | "built" | "complete" | "completed" | "ready") {
            return None;
        } else {
            self.i += 1;
        }
        if !self.end() {
            return None;
        }
        self.note(&np);
        let mut c = Content::new(Concept::Build);
        c.patient = Arg::Asked;
        c.thing = np.arg;
        say(Act::AskWh(Wh::What), c)
    }
}

/// B03C, reading side: a missing apostrophe is read as the contraction it stands for. The table is the one of the
/// tokenizer (`token.rs`), so the reader sees "not" after the auxiliary and never a word "isnt"; a possessive keeps
/// its own boundary. Written by reading the source; not compiled or run.
#[cfg(test)]
mod missing_apostrophes {
    use super::*;

    fn read(line: &str) -> Analysis {
        Engine.analyze(line, &LanguageContext::everything())
    }

    fn words(line: &str) -> Vec<String> {
        tokenize(line).into_iter().map(|t| t.t).collect()
    }

    #[test]
    fn a_line_without_the_apostrophe_reads_as_the_line_with_it() {
        for (bare, full) in [
            ("I dont have bread.", "I don't have bread."),
            ("I cant sell bread.", "I can't sell bread."),
            ("I wont sell bread.", "I won't sell bread."),
            ("I didnt sell bread.", "I didn't sell bread."),
            ("Dont sell bread.", "Don't sell bread."),
            ("The baker isnt here.", "The baker isn't here."),
        ] {
            let (a, b) = (read(bare), read(full));
            assert_eq!((&a.readings, a.unknown.is_empty(), a.unsupported.is_some()), (&b.readings, b.unknown.is_empty(), b.unsupported.is_some()), "{bare:?} against {full:?}");
            // the table may not make a line readable by reading it as nothing: both are the same, and neither has a word it did not know
            assert!(a.unknown.is_empty(), "{bare:?}: {:?}", a.unknown);
        }
    }

    #[test]
    fn the_negation_is_a_word_of_its_own_after_the_auxiliary() {
        for (bare, expected) in [
            ("dont", ["do", "not"]),
            ("isnt", ["is", "not"]),
            ("cant", ["can", "not"]),
            ("wont", ["will", "not"]),
            ("Dont", ["do", "not"]),
            ("ISNT", ["is", "not"]),
        ] {
            assert_eq!(words(bare), expected, "{bare}");
        }
    }

    #[test]
    fn a_possessive_keeps_its_boundary_and_a_word_that_is_a_word_stays_one() {
        // the possessive is the name and "'s", never a verb; a bare "miras" is no contraction
        assert_eq!(words("Mira's bread"), ["mira", "'s", "bread"]);
        assert_eq!(words("Miras bread"), ["miras", "bread"]);
        // "its", "were" and "well" are words of their own and are not read as "it is", "we are", "we will"
        assert_eq!(words("its bread were well"), ["its", "bread", "were", "well"]);
        // a contraction of a pronoun is the pronoun and the verb: "she's here" is "she is here"
        assert_eq!(words("she's here"), ["she", "is", "here"]);
    }
}

#[cfg(test)]
mod answered_fragments {
    use super::*;

    /// The reading of "The dark." after the other asked `asked`.
    fn dark_after(asked: Content) -> Analysis {
        let mut cx = LanguageContext::everything();
        cx.last = Some(Utterance { act: Act::AskWh(Wh::What), content: Some(asked), cue: None });
        Engine.analyze("The dark.", &cx)
    }

    /// "What frightens you?", as the other said it.
    fn what_frightens_you() -> Content {
        let mut c = Content::new(Concept::Frighten);
        c.agent = Arg::Asked;
        c.patient = Arg::Addressee;
        c
    }

    #[test]
    fn a_fragment_after_the_others_question_is_read_with_the_persons_swapped() {
        let read = dark_after(what_frightens_you());
        let u = &read.readings.first().expect("read").utt;
        let c = u.content.as_ref().expect("content");
        assert_eq!((u.act, c.pred), (Act::Assert, Concept::Frighten));
        assert_eq!(c.patient, Arg::Speaker);
        assert_ne!(c.agent, Arg::Asked);
    }

    #[test]
    fn a_fragment_that_leaves_the_question_open_is_no_answer() {
        let mut asked = what_frightens_you();
        asked.owner = Arg::Asked;
        let read = dark_after(asked);
        assert!(read.readings.iter().all(|r| r.utt.content.as_ref().is_none_or(|c| c.pred != Concept::Frighten)), "{:?}", read.readings);
    }
}
