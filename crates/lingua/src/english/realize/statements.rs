//! The statements: declarative clauses, their status and cost, and the clause of a plan.

use super::*;

impl<'a> R<'a> {
    /// A declarative clause: "I have bread", "I can sell you bread".
    pub(super) fn decl(&mut self, c: &Content, modal: Option<&str>) -> Option<String> {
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
                // a deed whose doer is not known was done by somebody
                let deed = c.agent == Arg::Unknown && matches!(c.pred, Concept::Steal | Concept::Take | Concept::Attack | Concept::Kill | Concept::Frighten | Concept::Quarrel);
                let text = if deed { "somebody" } else if person { "someone" } else { "something" };
                Subj { text: text.into(), per: Per::Third }
            }
        };
        let mut parts: Vec<String> = vec![subj.text.clone()];
        if c.pred == Concept::Cost {
            return self.decl_cost(c, past);
        }
        // A feeling about someone (`Feel agent quality patient`) is no deed: "Yora is afraid of the boar", also after
        // "I don't know if".
        let felt = match c.quality {
            Some(Quality::Afraid) => Some("afraid of"),
            Some(Quality::Angry) => Some("angry with"),
            _ => None,
        };
        if let Some(words) = felt.filter(|_| c.pred == Concept::Do && real_arg(&c.patient)) {
            let aux = self.contract(Self::be_aux(subj.per, past), c.neg);
            let about = self.np(&c.patient, None, &Arg::None, false)?;
            parts.extend([aux, words.to_string(), about]);
            return Some(parts.join(" "));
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
    pub(super) fn status_text(&mut self, c: &Content) -> Option<String> {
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

    pub(super) fn decl_cost(&mut self, c: &Content, past: bool) -> Option<String> {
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

    /// A verb phrase without a subject: "borrow your axe until tomorrow".
    pub(super) fn vp(&mut self, c: &Content) -> Option<String> {
        let verb = self.avail(c.pred)?;
        let mut parts = vec![lex::verb_word(verb, Form::Base).to_string()];
        parts.extend(self.objects(c, c.pred));
        self.tail(c, &mut parts, true);
        Some(parts.join(" "))
    }

    pub(super) fn clause_text(&mut self, plan: &SpeechPlan) -> Option<(String, char)> {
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
                let form = (self.var.greeting as usize).checked_sub(1).and_then(|n| crate::voice::GREETINGS.get(n).copied());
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
            Act::Praise => {
                lose_content(self, c);
                (
                    match reg {
                        Register::Curt => "good job",
                        Register::Polite => "very well done",
                        Register::Plain | Register::Warm => "well done",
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
                        Register::Polite => "yes, of course",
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
                Some(k) => (super::wording::capital_words(&format!("oh, {}", self.decl(k, None)?)), '!'),
                None => ("oh".into(), '!'),
            },
            Act::Assert => {
                if c.is_none() {
                    return Some((self.dont_know(), '.'));
                }
                let k = c?;
                let body = self.decl(k, None);
                let s = self.certain(plan, body)?;
                // No "just so you know" here: a statement worded by this arm may be the answer to a question, and what is
                // said of one's own accord is said plainly (`town/src/reply/own_move.rs`).
                let s = match reg {
                    Register::Warm => format!("well, {s}"),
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

    pub(super) fn certain(&mut self, plan: &SpeechPlan, body: Option<String>) -> Option<String> {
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

    pub(super) fn lose_all(&mut self, c: &Content) {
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

#[cfg(test)]
mod marker_tests {
    use super::*;

    #[test]
    fn an_answer_is_not_led_by_just_so_you_know() {
        let mut k = Content::new(Concept::Have);
        k.agent = Arg::Speaker;
        k.thing = Arg::Thing { concept: Concept::Bread, det: crate::marks::Det::Bare, referent: None };
        let plan = SpeechPlan { utt: Utterance { act: Act::Assert, content: Some(k), cue: None }, certainty: Certainty::Sure, register: Register::Polite, emoji: false };
        let cx = LanguageContext::everything();
        let (text, _, _) = super::super::old::old_realize(&plan, &cx, Variation::default());
        assert_eq!(text, "I have bread.");
        for phrase in 0..crate::voice::PHRASES {
            let dressed = super::super::dress(text.clone(), &plan, &cx, phrase);
            assert!(!dressed.to_lowercase().contains("just so you know"), "{dressed}");
        }
    }
}
