//! The questions, imperatives, qualities and warnings of a line.

use super::*;

impl<'a> P<'a> {
    /// A wh-question. "Where are you from?", "Where do you come from?": the stranded "from" is taken off and
    /// the question is of where one comes from (docs/lingua.md 22.20).
    pub(super) fn wh_question(&mut self) -> Option<Utterance> {
        let from = self.t(0) == "where" && self.w.len() > self.i + 2 && self.w.last().is_some_and(|w| w.t == "from");
        if from {
            self.w.pop();
        }
        let mut u = self.wh_question_plain()?;
        if from {
            let c = u.content.as_mut()?;
            if !matches!(c.pred, Concept::Be | Concept::Come | Concept::Live) {
                return None;
            }
            c.pred = Concept::Come;
            if c.agent == Arg::None {
                c.agent = std::mem::replace(&mut c.thing, Arg::None);
            }
            c.place = Arg::Asked;
            c.quality = None;
        }
        Some(u)
    }

    fn wh_question_plain(&mut self) -> Option<Utterance> {
        let w0 = self.t(0).to_string();
        self.i += 1;
        if (w0 == "what" || w0 == "how") && self.t(0) == "about" {
            self.i += 1;
            return shape!("analyze/follow_up_about", self.follow_up_about());
        }
        let wh = match w0.as_str() {
            "who" => Wh::Who,
            "what" => Wh::What,
            "whose" => Wh::Whose,
            "where" => Wh::Where,
            "when" => Wh::When,
            "why" => Wh::Why,
            "how" if self.eat("much") => Wh::HowMuch,
            "how" if self.eat("many") => Wh::HowMany,
            _ => {
                self.i -= 1;
                self.unsupported_here();
                return None;
            }
        };
        let mut c = Content::new(Concept::Be);
        let mut m = Meta::default();
        // bare: "Why?", "Where?", "How much?"
        if self.end() {
            let last = self.cx.last.as_ref().and_then(|u| u.content.clone());
            self.low += 35;
            let content = match (wh, last) {
                (Wh::HowMuch, l) => {
                    let mut k = Content::new(Concept::Cost);
                    if let Some(l) = l {
                        k.thing = l.thing;
                        k.qty = l.qty;
                    }
                    Some(k)
                }
                (_, l) => l,
            };
            return Some(Utterance { act: Act::AskWh(wh), content, cue: None });
        }
        if wh == Wh::HowMuch && self.t(0) == "for" {
            self.i += 1;
            let np = self.np()?;
            self.note(&np);
            c.pred = Concept::Cost;
            c.thing = np.arg;
            c.qty = np.qty;
            c.owner = np.owner.unwrap_or(Arg::None);
            return say(Act::AskWh(wh), c);
        }
        // the noun a wh-word carries
        let mut carried = false;
        if (matches!(wh, Wh::Whose | Wh::HowMany) || (wh == Wh::HowMuch && !self.is_be(0))) && self.nominal(0) {
            if let Some(np) = self.np() {
                carried = true;
                c.thing = np.arg;
                if wh == Wh::Whose {
                    c.owner = Arg::Asked;
                }
            }
        }
        let ask = Act::AskWh(wh);
        if self.is_be(0) {
            self.i += 1;
            m.be = true;
            while self.t(0) == "not" {
                c.neg = true;
                self.i += 1;
            }
            let mut who_name = false;
            c.pred = Concept::Be;
            if wh == Wh::Whose {
                c.agent = std::mem::replace(&mut c.thing, Arg::None);
                if matches!(self.t(0), "this" | "that" | "it") && !self.nominal(1) {
                    self.i += 1;
                }
            } else if wh == Wh::HowMuch {
                c.pred = Concept::Cost;
                if let Some(np) = self.np() {
                    self.note(&np);
                    c.thing = np.arg;
                    c.qty = np.qty;
                    if let Some(o) = np.owner {
                        c.owner = o;
                    }
                }
            } else if !carried && self.np_start(0) {
                let np = self.np()?;
                who_name = wh == Wh::Who && is_person_arg(&np.arg) && !matches!(np.arg, Arg::Name(_));
                self.set_subject(&mut c, np);
                match wh {
                    Wh::Who | Wh::What => c.thing = Arg::Asked,
                    Wh::Where => c.place = Arg::Asked,
                    _ => {}
                }
            } else if wh == Wh::HowMany {
                if self.t(0) == "there" {
                    self.i += 1;
                }
                c.agent = std::mem::replace(&mut c.thing, Arg::None);
            } else {
                c.agent = Arg::Asked;
            }
            if !self.args(&mut c, &m) {
                return None;
            }
            if who_name {
                c.pred = Concept::Name;
                c.owner = std::mem::replace(&mut c.agent, Arg::None);
            }
            finalize(&mut c);
            // "Who are you?" and "What is your name?" read by the older reader keep the message of the rows that read them
            if c.pred == Concept::Name && c.owner == Arg::Addressee && c.thing == Arg::Asked && !c.neg && matches!(c.time, super::super::Time::None | super::super::Time::Now) {
                c.frame = super::super::frame::name_frame(who_name);
            }
            return say(ask, c);
        }
        let aux = self.t(0).to_string();
        if matches!(aux.as_str(), "do" | "does" | "did") || modal_of(&aux).is_some() {
            let k = if self.t(1) == "not" { 2 } else { 1 };
            let modal = modal_of(&aux);
            let inversion = self.w.get(self.i + k).is_some_and(|n| {
                self.np_start(k)
                    && !(modal.is_some()
                        && n.vb.is_some()
                        && !n.fw
                        && !n.name
                        && n.num.is_none()
                        && !DETS.contains(&n.t.as_str()))
            });
            self.i += 1;
            m.modal = modal;
            if !inversion {
                c.agent = Arg::Asked;
                if !self.after_aux(&mut c, &mut m) {
                    self.unsupported_here();
                    return None;
                }
                if !self.args(&mut c, &m) {
                    return None;
                }
                finalize(&mut c);
                return say(ask, c);
            }
            while self.t(0) == "not" {
                c.neg = true;
                self.i += 1;
            }
            let subj = self.np()?;
            let subj_arg = subj.arg.clone();
            self.set_subject(&mut c, subj);
            if !self.after_aux(&mut c, &mut m) {
                self.unsupported_here();
                return None;
            }
            match wh {
                Wh::What => c.thing = Arg::Asked,
                Wh::Who => c.patient = Arg::Asked,
                Wh::Where => c.place = Arg::Asked,
                _ => {}
            }
            if !self.args(&mut c, &m) {
                return None;
            }
            if wh == Wh::Why && aux == "do" && c.neg && subj_arg == Arg::Third(4) {
                c.neg = false;
                finalize(&mut c);
                return say(Act::Propose, c);
            }
            finalize(&mut c);
            return say(ask, c);
        }
        // subject gap with a plain verb: "Who told you that?"
        if self.w.get(self.i).is_some_and(|w| w.vb.is_some()) {
            c.agent = Arg::Asked;
            // a verb with no auxiliary says its own tense: "Who asked you?" is in the past
            let past = self.w.get(self.i).and_then(|w| w.vb).is_some_and(|(_, f)| f == Form::Past);
            if !self.after_aux(&mut c, &mut m) {
                self.unsupported_here();
                return None;
            }
            if !self.args(&mut c, &m) {
                return None;
            }
            if past && c.frame.is_none() && super::super::graph::defaults::implied() {
                c.frame = Some(Frame { tense: Some(crate::mcl::Tense::Past), aspect: None, modality: crate::mcl::Modality::None, act: None, message: None });
            }
            finalize(&mut c);
            return say(ask, c);
        }
        self.unsupported_here();
        None
    }

    pub(super) fn inverted(&mut self) -> Option<Utterance> {
        let aux = self.t(0).to_string();
        self.i += 1;
        let mut c = Content::new(Concept::Be);
        let mut m = Meta { modal: modal_of(&aux), be: BE.contains(&aux.as_str()), ..Meta::default() };
        while self.t(0) == "not" {
            c.neg = true;
            self.i += 1;
        }
        let subj_arg;
        if m.be && self.t(0) == "there" {
            self.i += 1;
            let np = self.np()?;
            subj_arg = np.arg.clone();
            self.set_subject(&mut c, np);
            c.pred = Concept::Be;
            while self.t(0) == "not" {
                c.neg = true;
                self.i += 1;
            }
        } else {
            let np = self.np()?;
            subj_arg = np.arg.clone();
            self.set_subject(&mut c, np);
            if m.modal == Some(Modal::Would) && subj_arg == Arg::Addressee && self.t(0) == "like" {
                self.i += 1;
                let np = self.np()?;
                self.note(&np);
                let mut o = Content::new(Concept::Give);
                o.agent = Arg::Speaker;
                o.patient = Arg::Addressee;
                o.thing = np.arg;
                o.qty = np.qty;
                o.coins = np.coins;
                if let Some(ow) = np.owner {
                    o.owner = ow;
                }
                if !self.args(&mut o, &m) {
                    return None;
                }
                return say(Act::Offer, o);
            }
            if !self.after_aux(&mut c, &mut m) {
                self.unsupported_here();
                return None;
            }
        }
        if !self.args(&mut c, &m) {
            return None;
        }
        finalize(&mut c);
        if aux == "did" && c.frame.is_none() {
            c.frame = Some(Frame {
                tense: Some(crate::mcl::Tense::Past),
                aspect: None,
                modality: crate::mcl::Modality::None,
                act: None,
                message: None,
            });
        }
        let you = subj_arg == Arg::Addressee;
        // "Will you be tired?", "Will you see the river?", "Will you need help?": a state or an event that is not
        // done as a favour is a question of the future, not a request
        let favour_be = c.pred == Concept::Be && matches!(c.quality, Some(Quality::Ready | Quality::Good | Quality::Fine | Quality::Well | Quality::Sure | Quality::Right));
        let not_a_favour = matches!(c.pred, Concept::Need | Concept::See | Concept::Arrive | Concept::Know) || (c.pred == Concept::Be && !favour_be);
        let act = match m.modal {
            Some(Modal::Will) if you && aux != "shall" && not_a_favour => Act::AskIf,
            Some(Modal::Can | Modal::Would | Modal::Will) if you => {
                self.alt = Some(Utterance { act: Act::AskIf, content: Some(c.clone()), cue: None });
                Act::Request
            }
            Some(Modal::Can) if subj_arg == Arg::Speaker => Act::Request,
            Some(Modal::Will) if subj_arg == Arg::Speaker && aux == "shall" => Act::Offer,
            Some(Modal::Will | Modal::Should) if subj_arg == Arg::Third(4) => Act::Propose,
            _ => Act::AskIf,
        };
        say(act, c)
    }

    pub(super) fn imperative(&mut self) -> Option<Utterance> {
        let mut c = Content::new(Concept::Be);
        let mut m = Meta::default();
        c.agent = Arg::Addressee;
        if self.t(0) == "do" && self.t(1) == "not" {
            self.i += 1;
        }
        if !self.after_aux(&mut c, &mut m) {
            self.unsupported_here();
            return None;
        }
        if !self.args(&mut c, &m) {
            return None;
        }
        finalize(&mut c);
        say(Act::Request, c)
    }

    /// A predicate adjective after "is": "good", "very ready".
    pub(super) fn quality(&mut self, c: &mut Content) {
        let mut k = 0;
        while IGNORE.contains(&self.t(k)) || self.t(k) == "so" {
            k += 1;
        }
        let Some(q) = quality_of(self.t(k)) else { return };
        let after = self.t(k + 1);
        if self.i + k + 1 >= self.w.len() || matches!(after, "," | "and" | "but" | "now") {
            self.i += k + 1;
            c.quality = Some(q);
        }
    }

    pub(super) fn warn_ahead(&self) -> bool {
        matches!(
            (self.t(0), self.t(1)),
            ("beware", _) | ("careful", _) | ("watch", "out") | ("be", "careful")
        )
    }

    /// "Watch out for the river.", "Beware of the boar.", "Be careful, the bridge is broken."
    pub(super) fn warning(&mut self, end: char) -> Option<Utterance> {
        self.i += if matches!(self.t(0), "watch" | "be") { 2 } else { 1 };
        while self.t(0) == "," {
            self.i += 1;
        }
        if matches!(self.t(0), "of" | "for" | "with") {
            self.i += 1;
        }
        if self.end() {
            return Some(Utterance { act: Act::Warn, content: None, cue: None });
        }
        let save = self.i;
        if let Some(np) = self.np() {
            if self.end() {
                self.note(&np);
                let mut c = Content::new(Concept::Be);
                c.agent = np.arg;
                c.qty = np.qty;
                return say(Act::Warn, c);
            }
        }
        self.i = save;
        let (u, _) = self.content_sentence(end)?;
        let c = u.content?;
        say(Act::Warn, c)
    }

    /// "The baker said ...", "they said ...", "someone told me ...": the source
    /// of a report, with the words consumed up to the reported clause.
    pub(super) fn report_source(&mut self) -> Option<Arg> {
        let k = (1..=4).find(|k| matches!(self.t(*k), "said" | "says" | "told"))?;
        let (save, was_ambiguous) = (self.i, self.ambiguous);
        let told = self.t(k) == "told";
        let ok = self.np().filter(|np| self.i == save + k && np.arg != Arg::Speaker && np.arg != Arg::Addressee);
        let Some(np) = ok else {
            self.i = save;
            self.ambiguous = was_ambiguous;
            return None;
        };
        self.i += 1;
        if told && !(self.eat("me") || self.eat("us") || self.eat("you")) {
            self.i = save;
            self.ambiguous = was_ambiguous;
            return None;
        }
        self.eat("that");
        while self.t(0) == "," {
            self.i += 1;
        }
        Some(np.arg)
    }
}
