//! The sentences of a line: declaratives, fragments and the whole sentence.

use super::*;

/// The heads of the forms that say the speaker's name (docs/lingua.md 22.20), each followed by the name.
/// "This is X speaking" takes "speaking" after the name; the others end with it.
const NAME_HEADS: [&[&str]; 15] = [
    &["you", "can", "call", "me"],
    &["people", "call", "me"],
    &["everyone", "calls", "me"],
    &["they", "call", "me"],
    &["call", "me"],
    &["the", "name", "is"],
    &["my", "name", "is"],
    &["name", "'s"],
    &["my", "name", "'s"],
    &["my", "first", "name", "is"],
    &["my", "full", "name", "is"],
    &["my", "surname", "is"],
    &["this", "is"],
    &["it", "is", "me"],
    &["i", "am", "called"],
];

/// The reading of a name that the speaker gives: "My name is X" with the speaker as owner.
fn name_says(name: Arg) -> Option<Utterance> {
    let mut c = Content::new(Concept::Name);
    c.owner = Arg::Speaker;
    c.thing = name;
    say(Act::Assert, c)
}

impl<'a> P<'a> {
    /// The words from here, commas left out.
    fn plain_words(&self) -> Vec<String> {
        self.w.get(self.i..).unwrap_or(&[]).iter().filter(|w| w.t != ",").map(|w| w.t.clone()).collect()
    }

    fn skip_words(&mut self, n: usize) {
        let mut left = n;
        while left > 0 && !self.end() {
            if self.w[self.i].t != "," {
                left -= 1;
            }
            self.i += 1;
        }
    }

    fn skip_commas(&mut self) {
        while self.t(0) == "," {
            self.i += 1;
        }
    }

    /// A run of capitalised words from here, as the noun phrases read a name ("Oren Vale").
    fn name_here(&mut self) -> Option<Arg> {
        let mut name = String::new();
        loop {
            let Some(w) = self.w.get(self.i) else { break };
            if !w.name {
                break;
            }
            if !name.is_empty() {
                name.push(' ');
            }
            name.push_str(&w.orig);
            self.i += 1;
        }
        (!name.is_empty()).then(|| self.name_arg(name))
    }

    /// The forms that say the speaker's name. Each reads as "My name is X" does. Nothing is consumed when
    /// the line is none of them.
    fn name_form(&mut self) -> Option<Utterance> {
        let start = self.i;
        let r = self.name_form_at();
        if r.is_none() {
            self.i = start;
        }
        r
    }

    fn name_form_at(&mut self) -> Option<Utterance> {
        let words = self.plain_words();
        let refs: Vec<&str> = words.iter().map(String::as_str).collect();
        if let Some(head) = NAME_HEADS.iter().copied().find(|h| refs.starts_with(h)) {
            self.skip_words(head.len());
            self.skip_commas();
            let name = self.name_here()?;
            if head[0] == "this" && self.t(0) == "speaking" {
                self.i += 1;
            }
            self.skip_commas();
            return if self.end() { name_says(name) } else { None };
        }
        // the name first: "Anna is my name"
        let name = self.name_here()?;
        let tail: Vec<String> = self.plain_words();
        let tail: Vec<&str> = tail.iter().map(String::as_str).collect();
        if tail == ["is", "my", "name"] {
            self.i = self.w.len();
            return name_says(name);
        }
        None
    }
}

impl<'a> P<'a> {
    pub(super) fn decl(&mut self, end: char) -> Option<Utterance> {
        let mut c = Content::new(Concept::Be);
        let mut m = Meta::default();
        // a leading time: "Tomorrow, I can bring wood" or "Tomorrow."
        let save = self.i;
        let mut lead = None;
        if let Some(t) = self.time() {
            while self.t(0) == "," {
                self.i += 1;
            }
            if self.end() {
                c.time = t;
                return self.finish_fragment(c, end);
            }
            lead = Some(t);
            if !self.np_start(0) {
                self.i = save;
                lead = None;
            }
        }
        let there = self.t(0) == "there" && self.is_be(1);
        let np = if there {
            self.i += 1;
            None
        } else {
            self.np()
        };
        let subj = np.as_ref().map_or(Arg::None, |n| n.arg.clone());
        let had_np = np.is_some();
        if let Some(np) = np.clone() {
            self.set_subject(&mut c, np);
        }
        // "I just arrived": the hedge of time between the subject and the verb is no part of the clause
        if had_np && self.t(0) == "just" {
            self.i += 1;
        }
        let save = self.i;
        let has_verb = (there || had_np) && self.verb_phrase(&mut c, &mut m);
        if there && has_verb {
            c.pred = Concept::Be;
            if !self.args(&mut c, &m) {
                return None;
            }
            if c.thing != Arg::None && c.agent == Arg::None {
                c.agent = std::mem::replace(&mut c.thing, Arg::None);
            }
            finalize(&mut c);
            return say(Act::Assert, c);
        }
        if has_verb && c.pred == Concept::Be && m.be && !there {
            self.quality(&mut c);
        }
        if !has_verb {
            // "No, I won't." / "I can't.": a refusal with nothing refused
            if subj == Arg::Speaker
                && c.neg
                && matches!(m.modal, Some(Modal::Will | Modal::Can))
                && self.end()
                && m.nots == 1
            {
                return Some(Utterance { act: Act::Refuse, content: None, cue: None });
            }
            self.i = save;
            return self.fragment(np, end);
        }
        if !self.args(&mut c, &m) {
            return None;
        }
        // "I'd like two loaves.", "I would like a loaf.": the polite want of the thing, as "I want" says it (never a liking)
        if subj == Arg::Speaker && c.pred == Concept::Like && m.modal == Some(Modal::Would) && !c.neg {
            c.pred = Concept::Want;
        }
        if subj == Arg::Speaker && c.pred == Concept::Want && c.neg && m.comp {
            // "I don't want to sell it": the inner verb is what is refused
            if let Arg::Thing { concept, .. } = c.thing {
                c.pred = concept;
                c.thing = Arg::None;
                if c.patient != Arg::None && !is_person_arg(&c.patient) {
                    c.thing = std::mem::replace(&mut c.patient, Arg::None);
                }
                m.refuse = true;
                c.neg = false;
            }
        }
        let refusing = subj == Arg::Speaker
            && (m.refuse
                || c.neg && m.modal == Some(Modal::Will)
                || c.neg && m.modal == Some(Modal::Can)
                || c.neg && m.going);
        if refusing && (m.nots > 1 || m.refuse && c.neg) {
            self.unsupported_here();
            return None;
        }
        if c.time == Time::None {
            if let Some(t) = lead {
                c.time = t;
            }
        }
        finalize(&mut c);
        let future = matches!(c.time, Time::Tomorrow | Time::Later | Time::Day(_));
        let act = if refusing {
            c.neg = false;
            Act::Refuse
        } else if subj == Arg::Speaker && !m.promise && m.modal == Some(Modal::Will) && !c.neg && !future && c.pred == Concept::Sell
            && (c.patient != Arg::None || c.coins.is_some()) {
            // "I will sell you two loaves for six coins": an offer, not a promise
            Act::Offer
        } else if subj == Arg::Speaker && !m.promise && m.modal == Some(Modal::Will) && c.pred == Concept::Buy {
            // Stating a future purchase alone creates no obligation to the listener.
            if c.time == Time::None { c.time = Time::Later; }
            Act::Assert
        } else if subj == Arg::Speaker && (m.promise || m.modal == Some(Modal::Will)) {
            Act::Promise
        } else if subj == Arg::Speaker && m.modal == Some(Modal::Can) {
            if !c.neg && future {
                Act::Promise
            } else {
                Act::Offer
            }
        } else if subj == Arg::Speaker && m.modal.is_none() && !c.neg && matches!(c.pred, Concept::Sell | Concept::Lend) {
            Act::Offer
        } else if subj == Arg::Third(4) && matches!(m.modal, Some(Modal::Can | Modal::Should | Modal::Would)) {
            Act::Propose
        } else if end == '?' {
            Act::AskIf
        } else {
            Act::Assert
        };
        if m.going && c.time == Time::None && act != Act::Refuse {
            c.time = Time::Later;
        }
        say(act, c)
    }

    /// A line without a verb: a price, an answer, a bare question.
    pub(super) fn fragment(&mut self, np: Option<Np>, end: char) -> Option<Utterance> {
        let mut c = Content::new(Concept::Be);
        let m = Meta::default();
        if let Some(np) = np {
            self.note(&np);
            if let Some(n) = np.coins {
                c.coins = Some(n);
            }
            c.qty = np.qty;
            if let Some(o) = np.owner {
                c.owner = o;
            }
            c.thing = np.arg;
        }
        if !self.args(&mut c, &m) {
            return None;
        }
        self.finish_fragment(c, end)
    }

    pub(super) fn finish_fragment(&mut self, c: Content, end: char) -> Option<Utterance> {
        if let Some(u) = self.answer_fragment(&c) {
            return Some(u);
        }
        if c.coins.is_some() && matches!(c.thing, Arg::Thing { .. }) {
            let mut o = Content::new(Concept::Sell);
            o.agent = Arg::Speaker;
            o.thing = c.thing;
            o.qty = c.qty;
            o.owner = c.owner;
            o.coins = c.coins;
            o.time = c.time;
            return say(Act::Offer, o);
        }
        if end == '?' && matches!(c.thing, Arg::Thing { .. }) {
            let mut q = Content::new(Concept::Have);
            q.agent = Arg::Addressee;
            q.thing = c.thing;
            q.qty = c.qty;
            q.owner = c.owner;
            self.low += 40;
            return say(Act::AskIf, q);
        }
        self.nothing = true;
        if let (Some(a), Some(b)) = (self.w.first(), self.w.last()) {
            if self.unsup.is_none() {
                self.unsup = Some((a.s, b.e));
            }
        }
        None
    }

    pub(super) fn is_imperative(&self) -> bool {
        if self.t(0) == "do" && self.t(1) == "not" {
            return true;
        }
        let Some(w) = self.w.get(self.i) else { return false };
        let Some((_, f)) = w.vb else { return false };
        if f != Form::Base || w.fw {
            return false;
        }
        let next_verb = self.w.get(self.i + 1).is_some_and(|x| x.vb.is_some_and(|(_, f)| f != Form::Base) && x.nn.is_none());
        let aux_next = self.is_be(1) || modal_of(self.t(1)).is_some() || matches!(self.t(1), "do" | "does" | "did");
        !(w.nn.is_some() && (aux_next || next_verb))
    }

    /// One sentence with its certainty.
    pub(super) fn content_sentence(&mut self, end: char) -> Option<Sent> {
        let mut cert = Certainty::Sure;
        if self.eat_seq(&["i", "think"]) || self.eat_seq(&["i", "believe"]) {
            cert = Certainty::Think;
            self.eat("that");
        } else if self.eat_seq(&["i", "heard"]) || self.eat_seq(&["they", "say"]) {
            cert = Certainty::Heard;
            self.eat("that");
        } else if self.eat_seq(&["i", "guess"]) {
            cert = Certainty::Guess;
            self.eat("that");
        } else if matches!(self.t(0), "maybe" | "perhaps" | "possibly" | "probably") {
            self.i += 1;
            cert = Certainty::Guess;
        } else if self.eat_seq(&["i", "do", "not", "know"]) {
            if self.eat("if") || self.eat("whether") {
                let (u, _) = self.content_sentence('.')?;
                u.content.as_ref()?;
                return Some((u, Certainty::DontKnow));
            }
            return Some((Utterance { act: Act::Assert, content: None, cue: None }, Certainty::DontKnow));
        } else if self.eat_seq(&["i", "have", "no", "idea"])
            || self.eat_seq(&["no", "idea"])
            || self.eat_seq(&["i", "am", "not", "sure"])
            || self.eat_seq(&["not", "sure"])
        {
            return Some((Utterance { act: Act::Assert, content: None, cue: None }, Certainty::DontKnow));
        }
        while self.t(0) == "," {
            self.i += 1;
        }
        if cert != Certainty::Sure && self.end() {
            return None;
        }
        if cert == Certainty::Sure {
            if let Some(source) = self.report_source() {
                if self.end() {
                    return None;
                }
                let (mut u, _) = self.content_sentence(end)?;
                if let Some(c) = u.content.as_mut() {
                    c.source = source;
                }
                return Some((u, Certainty::Heard));
            }
        }
        self.have_no();
        if let Some(u) = self.name_form() {
            return Some((u, cert));
        }
        let first = self.t(0).to_string();
        let u = match first.as_str() {
            "which" if self.t(1) == "one" && self.w.len() == self.i + 5 && self.t(2) == "do" && self.t(3) == "you" && self.t(4) == "mean" => {
                self.i += 5;
                let mut c = Content::new(Concept::Be);
                c.thing = Arg::Asked;
                say(Act::Clarify, c)
            }
            "what" if matches!(self.t(1), "a" | "an") && quality_of(self.t(2)).is_some() && self.nominal(3) && self.w.len() == self.i + 4 => {
                let q = quality_of(self.t(2));
                self.i += 3;
                let np = self.np()?;
                let mut c = Content::new(Concept::Be);
                c.agent = np.arg;
                if let Arg::Thing { det, .. } = &mut c.agent {
                    *det = Det::The;
                }
                c.quality = q;
                say(Act::Exclaim, c)
            }
            _ if self.too_dear_ahead() => self.too_dear(),
            "beware" | "careful" | "watch" | "be" if self.warn_ahead() => self.warning(end),
            "because" => {
                self.i += 1;
                let inner = self.clause_decl()?;
                let mut k = Content::new(Concept::Be);
                k.reason = Some(Box::new(inner));
                say(Act::Assert, k)
            }
            "let" if self.t(1) == "us" || self.t(1) == "me" => {
                let us = self.t(1) == "us";
                self.i += 2;
                let mut c = Content::new(Concept::Be);
                let mut m = Meta::default();
                c.agent = if us { Arg::Third(4) } else { Arg::Speaker };
                if !self.after_aux(&mut c, &mut m) || !self.args(&mut c, &m) {
                    self.unsupported_here();
                    return None;
                }
                finalize(&mut c);
                say(if us { Act::Propose } else { Act::Request }, c)
            }
            "call" if self.t(1) == "me" => {
                self.i += 2;
                let np = self.np()?;
                let mut c = Content::new(Concept::Name);
                c.owner = Arg::Speaker;
                c.thing = np.arg;
                say(Act::Assert, c)
            }
            "do" if self.t(1) == "you" && self.t(2) == "mean" => {
                self.i += 3;
                let np = self.np()?;
                let mut c = Content::new(Concept::Be);
                c.thing = np.arg;
                c.qty = np.qty;
                say(Act::Clarify, c)
            }
            "i" if self.t(1) == "mean" => {
                self.i += 2;
                let np = self.np()?;
                let mut c = Content::new(Concept::Be);
                c.thing = np.arg;
                c.qty = np.qty;
                say(Act::Clarify, c)
            }
            "how" | "is" | "are" if self.status_question_ahead() => self.status_question(),
            "who" | "what" | "whose" | "where" | "when" | "why" | "how" => self.wh_question(),
            "do" | "does" | "did" if self.np_start(if self.t(1) == "not" { 2 } else { 1 }) => self.inverted(),
            "can" | "could" | "will" | "would" | "shall" | "should" | "may" | "might" | "must" => self.inverted(),
            _ if self.is_be(0) => self.inverted(),
            _ if self.is_imperative() => self.imperative(),
            _ => self.decl(end),
        };
        u.map(|u| (u, cert))
    }

    /// "I'm Kael, and you?": the name the statement gives, and the question back, which the reader does not answer.
    /// The tail is taken off only when the rest reads as the speaker's name; otherwise the line is read whole.
    fn name_with_question_back(&mut self, end: char) -> Option<Sent> {
        let n = self.w.len();
        if n < 3 || self.w[n - 1].t != "you" || self.w[n - 2].t != "and" {
            return None;
        }
        let tail = if n >= 4 && self.w[n - 3].t == "," { n - 3 } else { n - 2 };
        if tail == 0 {
            return None;
        }
        let (saved, at) = (self.w.clone(), self.i);
        let (unsup, nothing, low, ambiguous, alt, attr) = (self.unsup, self.nothing, self.low, self.ambiguous, self.alt.take(), self.attr);
        self.w.truncate(tail);
        // the statement is read as one (not as the question the line ends in)
        let read = self.sentence('.').filter(|(u, _)| u.act == Act::Assert && u.content.as_ref().is_some_and(|c| c.pred == Concept::Name));
        if read.is_some() {
            return read;
        }
        self.w = saved;
        self.i = at;
        self.unsup = unsup;
        self.nothing = nothing;
        self.low = low;
        self.ambiguous = ambiguous;
        self.alt = alt;
        self.attr = attr;
        None
    }

    /// Whether the last of several words is who the sentence is said to ("mate") and no part of it: one of a few words, or
    /// with the switch `peel` on one of the list of addresses (peel.rs), where it can be one.
    pub(super) fn addressed(&self) -> bool {
        let n = self.w.len();
        let (word, before) = (self.w[n - 1].t.as_str(), self.w[n - 2].t.as_str());
        if super::peel::peel_enabled() {
            super::peel::addresses(word, before, before == ",")
        } else {
            matches!(word, "mate" | "pal" | "buddy" | "mister" | "sir" | "madam" | "lad")
        }
    }

    /// Social acts and prefixes, then the content.
    pub(super) fn sentence(&mut self, end: char) -> Option<Sent> {
        if let Some(u) = self.name_with_question_back(end) {
            return Some(u);
        }
        // vocatives
        if self.w.len() > 1 && self.w[0].name && self.w[1].t == "," {
            self.w.drain(0..2);
        }
        let n = self.w.len();
        // "It's me, Mira.": the name after "it is me" is the name the line gives, not a vocative
        let it_is_me = n > 2 && self.w[..n - 2].iter().map(|w| w.t.as_str()).eq(["it", "is", "me"]);
        if n > 1 && self.w[n - 1].name && self.w[n - 2].t == "," && !it_is_me {
            self.w.truncate(n - 2);
        }
        // a vocative of address ("mate") and a thanks tacked on after a comma are dropped:
        // "I'm fine, thanks." is a statement about oneself
        while self.w.len() > 1 && self.addressed() {
            self.w.pop();
            if self.w.last().is_some_and(|w| w.t == ",") {
                self.w.pop();
            }
        }
        loop {
            let n = self.w.len();
            if n > 2 && self.w[n - 1].t == "then" {
                self.w.pop();
                if self.w.last().is_some_and(|w| w.t == ",") {
                    self.w.pop();
                }
            } else if n > 2 && self.w[n - 2].t == "," && self.w[n - 1].t == "thanks" {
                self.w.truncate(n - 2);
            } else if n > 3 && self.w[n - 3].t == "," && self.w[n - 2].t == "thank" && self.w[n - 1].t == "you" {
                self.w.truncate(n - 3);
            } else {
                break;
            }
        }
        let mut prefix: Option<Act> = None;
        for _ in 0..6 {
            let words: Vec<String> = self.w[self.i..].iter().filter(|w| w.t != ",").map(|w| w.t.clone()).collect();
            if words.is_empty() {
                break;
            }
            let refs: Vec<&str> = words.iter().map(String::as_str).collect();
            if let Some(content) = see_you(&refs) {
                return Some((Utterance { act: Act::Farewell, content: Some(content), cue: None }, Certainty::Sure));
            }
            if let Some(u) = social(&refs, end) {
                return Some((u, Certainty::Sure));
            }
            let (n, act) = match (refs[0], refs.get(1).copied().unwrap_or("")) {
                ("hello" | "hi" | "hey" | "greetings", "there" | "everyone") => (2, Some(Act::Greet)),
                ("hello" | "hi" | "hey" | "greetings", _) => (1, Some(Act::Greet)),
                ("good", "morning" | "day" | "evening" | "afternoon") => (2, Some(Act::Greet)),
                ("thanks", _) => (1, Some(Act::Thank)),
                ("thank", "you") => (2, Some(Act::Thank)),
                ("sorry", _) => (1, Some(Act::Apologize)),
                ("excuse" | "pardon", "me") => (2, Some(Act::Apologize)),
                ("yes" | "yeah" | "ok" | "okay" | "sure" | "certainly" | "agreed" | "alright" | "gladly", _) => {
                    (1, Some(Act::Accept))
                }
                ("of", "course") | ("all", "right") => (2, Some(Act::Accept)),
                ("no" | "nope", _) => (1, Some(Act::Refuse)),
                ("oh" | "wow" | "ah", _) => (1, Some(Act::Exclaim)),
                ("well" | "please", _) => (1, None),
                ("and" | "so", _) if refs.len() > 1 => (1, None),
                ("just", "so") if refs.get(2) == Some(&"you") && refs.get(3) == Some(&"know") => (4, None),
                ("say", _) if self.w.get(self.i + 1).is_some_and(|w| w.t == ",") => (1, None),
                // "Let me introduce myself" is an opening that reads as nothing (docs/lingua.md 22.20): alone it gives no reading.
                ("let", "me") if refs.get(2..4) == Some(&["introduce", "myself"][..]) => (4, None),
                ("allow", "me") if refs.get(2..5) == Some(&["to", "introduce", "myself"][..]) => (5, None),
                ("i", "should") if refs.get(2..4) == Some(&["introduce", "myself"][..]) => (4, None),
                _ => break,
            };
            let mut left = n;
            while left > 0 {
                if self.w[self.i].t != "," {
                    left -= 1;
                }
                self.i += 1;
            }
            while self.t(0) == "," {
                self.i += 1;
            }
            if prefix.is_none() {
                prefix = act;
            }
            if self.end() {
                break;
            }
        }
        if self.end() {
            return prefix.map(|a| (Utterance { act: a, content: None, cue: None }, Certainty::Sure));
        }
        let start = self.i;
        match self.content_sentence(end) {
            Some((mut u, cert)) => {
                if prefix == Some(Act::Exclaim) && u.act == Act::Assert {
                    u.act = Act::Exclaim;
                }
                if prefix == Some(Act::Accept)
                    && (u.act == Act::Promise || (u.act == Act::Assert && u.content.as_ref().is_some_and(|c|
                        c.pred == Concept::Buy && !c.neg && c.time == Time::Later)))
                    && u.content.as_ref().is_some_and(|c| c.agent == Arg::Speaker && matches!(c.pred, Concept::Buy | Concept::Take | Concept::Pay))
                {
                    // "Yes, I will buy it.": an acceptance, not a promise
                    u = Utterance { act: Act::Accept, content: None, cue: None };
                }
                Some((u, cert))
            }
            None => {
                // "No, im asking if you want to buy.": a yes or a no in front of a whole clause that could not be read
                // is not a bare answer; the clause stays unsupported and the line has no reading of this reader.
                let rest: Vec<&W> = self.w.get(start..).unwrap_or(&[]).iter().filter(|w| w.t != ",").collect();
                if matches!(prefix, Some(Act::Accept | Act::Refuse)) && rest.len() >= 3 && rest.iter().any(|w| w.vb.is_some()) {
                    if self.unsup.is_none() {
                        if let (Some(a), Some(b)) = (rest.first(), rest.last()) {
                            self.unsup = Some((a.s, b.e));
                        }
                    }
                    return None;
                }
                if self.nothing && prefix.is_some() {
                    self.unsup = None;
                }
                prefix.map(|a| (Utterance { act: a, content: None, cue: None }, Certainty::Sure))
            }
        }
    }
}
