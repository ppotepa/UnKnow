//! The wants of the coverage table and its outcome.

use super::*;

pub fn sp() -> Arg {
    Arg::Speaker
}

pub fn ad() -> Arg {
    Arg::Addressee
}

pub fn th(c: Concept) -> Arg {
    Arg::Thing { concept: c, det: Det::Bare, referent: None }
}

pub fn third(n: u8) -> Arg {
    Arg::Third(n)
}

pub fn unk() -> Arg {
    Arg::Unknown
}

pub(super) fn offers(n: u8) -> Vec<OpenOffer> {
    let all = [
        OpenOffer { id: 1, item: Concept::Wheat, qty: 2, coins: 6 },
        OpenOffer { id: 2, item: Concept::Bread, qty: 1, coins: 3 },
    ];
    all[..usize::from(n.min(2))].to_vec()
}

pub(super) fn eq<T: PartialEq + std::fmt::Debug>(bad: &mut Vec<String>, name: &str, got: &T, want: &T) {
    if got != want {
        bad.push(format!("{name} is {got:?}, want {want:?}"));
    }
}

pub(super) fn arg(bad: &mut Vec<String>, name: &str, got: &Arg, want: &Arg) {
    let ok = match (got, want) {
        (Arg::Thing { concept: g, .. }, Arg::Thing { concept: w, .. }) => g == w,
        _ => got == want,
    };
    if !ok {
        bad.push(format!("{name} is {got:?}, want {want:?}"));
    }
}

/// Checks one cell against the analyser. `Ok` when every asserted field holds.
pub fn outcome(c: &Cell) -> Result<(), String> {
    let mut cx = LanguageContext::everything();
    if let Some(concept) = c.topic {
        cx.referents.push(Referent { id: 7, concept, person: false, name: None });
    }
    let open = offers(c.open);
    let a = Engine.analyze(c.line, &cx);
    let Some(r) = a.readings.first() else {
        return Err("no reading".into());
    };
    let u = &r.utt;
    let w = &c.want;
    let mut bad: Vec<String> = Vec::new();

    if let Some(act) = w.act {
        eq(&mut bad, "act", &u.act, &act);
    }
    for n in &w.not {
        if u.act == *n {
            bad.push(format!("act is {n:?}, must not be"));
        }
    }
    if let Some(cert) = w.cert {
        eq(&mut bad, "certainty", &r.certainty, &cert);
    }
    if let Some(want_unknown) = w.unknown {
        let got = !a.unknown.is_empty();
        if got != want_unknown {
            bad.push(format!("unknown span present {got}, want {want_unknown}"));
        }
    }
    let content_asked = w.pred.is_some()
        || w.neg.is_some()
        || w.agent.is_some()
        || w.patient.is_some()
        || w.thing.is_some()
        || w.place.is_some()
        || w.qty.is_some()
        || w.coins.is_some()
        || w.referent.is_some()
        || w.time.is_some()
        || w.quality.is_some()
        || w.source.is_some();
    match (&u.content, content_asked) {
        (None, true) => bad.push("no content".into()),
        (Some(k), true) => {
            if let Some(p) = w.pred {
                eq(&mut bad, "pred", &k.pred, &p);
            }
            if let Some(n) = w.neg {
                eq(&mut bad, "neg", &k.neg, &n);
            }
            if let Some(x) = &w.agent {
                arg(&mut bad, "agent", &k.agent, x);
            }
            if let Some(x) = &w.patient {
                arg(&mut bad, "patient", &k.patient, x);
            }
            if let Some(x) = &w.thing {
                arg(&mut bad, "thing", &k.thing, x);
            }
            if let Some(x) = &w.place {
                arg(&mut bad, "place", &k.place, x);
            }
            if let Some(n) = w.qty {
                eq(&mut bad, "qty", &k.qty, &Some(n));
            }
            if let Some(n) = w.coins {
                eq(&mut bad, "coins", &k.coins, &Some(n));
            }
            if let Some(t) = &w.time {
                eq(&mut bad, "time", &k.time, t);
            }
            if let Some(q) = w.quality {
                eq(&mut bad, "quality", &k.quality, &Some(q));
            }
            if let Some(x) = &w.source {
                arg(&mut bad, "source", &k.source, x);
            }
            if let Some(id) = w.referent {
                let got = match &k.thing {
                    Arg::Thing { referent, .. } => *referent,
                    _ => None,
                };
                eq(&mut bad, "referent", &got, &Some(id));
            }
        }
        _ => {}
    }
    if let Some(f) = w.fix {
        let got = repair(&a, &open).map(|x| match x {
            Repair::UnknownWord(_) | Repair::ClassWord(_) => Fix::Unknown,
            Repair::UnresolvedReferent => Fix::Unresolved,
            Repair::AmbiguousReferent | Repair::Ambiguous(_) => Fix::Ambiguous,
            Repair::WhichOffer(_) => Fix::WhichOffer,
        });
        eq(&mut bad, "repair", &got, &f);
    }
    if let Some(t) = w.took {
        eq(&mut bad, "accepted offer", &accepted_offer(&a, &open), &t);
    }
    if bad.is_empty() {
        Ok(())
    } else {
        Err(bad.join("; "))
    }
}

impl Want {
    pub fn not(mut self, a: Act) -> Want {
        self.not.push(a);
        self
    }

    pub fn pred(mut self, c: Concept) -> Want {
        self.pred = Some(c);
        self
    }

    pub fn neg(mut self, b: bool) -> Want {
        self.neg = Some(b);
        self
    }

    pub fn agent(mut self, a: Arg) -> Want {
        self.agent = Some(a);
        self
    }

    pub fn patient(mut self, a: Arg) -> Want {
        self.patient = Some(a);
        self
    }

    pub fn thing(mut self, a: Arg) -> Want {
        self.thing = Some(a);
        self
    }

    pub fn place(mut self, a: Arg) -> Want {
        self.place = Some(a);
        self
    }

    pub fn qty(mut self, n: u32) -> Want {
        self.qty = Some(n);
        self
    }

    pub fn coins(mut self, n: u32) -> Want {
        self.coins = Some(n);
        self
    }

    /// The referent id of the thing (a topic that "it" or "that" resolved to).
    pub fn referent(mut self, id: u32) -> Want {
        self.referent = Some(id);
        self
    }

    pub fn cert(mut self, c: Certainty) -> Want {
        self.cert = Some(c);
        self
    }

    pub fn time(mut self, t: Time) -> Want {
        self.time = Some(t);
        self
    }

    /// Whether some word is not understood.
    pub fn unknown(mut self, b: bool) -> Want {
        self.unknown = Some(b);
        self
    }

    pub fn fix(mut self, f: Fix) -> Want {
        self.fix = Some(Some(f));
        self
    }

    /// No repair is needed.
    pub fn clear(mut self) -> Want {
        self.fix = Some(None);
        self
    }

    /// The predicate adjective of a clause.
    pub fn quality(mut self, q: Quality) -> Want {
        self.quality = Some(q);
        self
    }

    /// Who said it, for reported speech.
    pub fn source(mut self, a: Arg) -> Want {
        self.source = Some(a);
        self
    }

    /// A bare acceptance takes this offer.
    pub fn took(mut self, id: u32) -> Want {
        self.took = Some(Some(id));
        self
    }
}
