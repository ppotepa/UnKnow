//! The weighing of a decision: its input features, the net's choice among the options, and the speak and head scores.

use super::*;

pub(super) fn frac(percent: u8) -> Fx {
    Fx(percent as i32 * 65536 / 100)
}

pub(super) fn bit(on: bool) -> Fx {
    if on {
        Fx::ONE
    } else {
        Fx::ZERO
    }
}

/// The network input of a weighing; see the table in the module documentation.
pub fn features(w: &Weighing) -> Vec<Fx> {
    features_with(w, None)
}

/// The network input of a weighing with the person's affect features, or zeros for them.
pub fn features_with(w: &Weighing, feel: Option<&[Fx; AFFECT_FEATURES]>) -> Vec<Fx> {
    let mut x = Vec::with_capacity(FEATURES);
    x.extend(w.press.iter().map(|&v| frac(v)));
    x.extend(w.pressure.iter().map(|&v| frac(v)));
    x.extend(w.vector.weight.iter().map(|&v| frac(v)));
    x.push(bit(w.own));
    for k in Kind::ALL {
        x.push(bit(w.options.iter().any(|i| i.kind() == k)));
    }
    let verb = w.claim.gist().verb_index();
    x.extend((0..5).map(|b| bit(verb >> b & 1 == 1)));
    x.extend((0..3).map(|b| bit(w.roll >> (56 + b) & 1 == 1)));
    debug_assert_eq!(x.len(), AFFECT_AT);
    match feel {
        Some(f) => x.extend_from_slice(f),
        None => x.extend([Fx::ZERO; AFFECT_FEATURES]),
    }
    debug_assert_eq!(x.len(), FEATURES);
    x
}

/// A person's affect as network input: mood, then the two strongest channels.
pub fn feel_features(a: &overmind::affect::Affect) -> [Fx; AFFECT_FEATURES] {
    let [(c1, v1), (c2, v2)] = a.top_two();
    let at = |c: overmind::affect::Channel| Fx((c as i32 + 1) * 65536 / 16);
    [a.valence, a.arousal, a.control, at(c1), v1.to_fx(), at(c2), v2.to_fx()]
}

/// The selection `Rules::choose` applies to scored options: the best, and at most one more
/// of another kind (two when the frame is the person's own) when it scores high enough.
pub(super) fn select(w: &Weighing, mut scored: Vec<Choice>) -> Vec<Choice> {
    scored.sort_by(|a, b| b.score.cmp(&a.score).then(a.intent.kind().cmp(&b.intent.kind())));
    let Some(first) = scored.first().cloned() else { return Vec::new() };
    if first.intent == Intent::Nothing {
        return vec![first];
    }
    let most = if w.own { 3 } else { 2 };
    let mut out = vec![first];
    for c in scored.into_iter().skip(1) {
        let fresh = !out.iter().any(|o| o.intent.kind() == c.intent.kind());
        if out.len() < most && c.score >= SECOND && fresh && c.intent != Intent::Nothing {
            out.push(c);
        }
    }
    out
}

/// The net's own choice among the options the rules propose, and the choice taken after the
/// rules' check: `((what the net chose, what stands), fell back)`. The net ranks the options by
/// its score of their kind; the same selection as the rules applies (one more of another kind
/// when the rules rate it at `SECOND` or more). The check refuses a first choice the rules rate
/// under `CHECK_MIN`, and doing nothing where the rules' best option is rated `CHECK_STRONG` or
/// more; the rules' choice then stands.
pub(super) fn decide_among(w: &Weighing, scores: &[Fx], base: &[Choice]) -> ((Vec<Choice>, Vec<Choice>), bool) {
    let mut ranked: Vec<(i32, Choice)> = w
        .options
        .iter()
        .enumerate()
        .map(|(k, i)| {
            let (rule, drive) = Rules::score(w, i, k);
            (scores[i.kind() as usize].0 >> 8, Choice { intent: i.clone(), score: rule, drive })
        })
        .collect();
    ranked.sort_by(|a, b| b.0.cmp(&a.0).then(b.1.score.cmp(&a.1.score)).then(a.1.intent.kind().cmp(&b.1.intent.kind())));
    let mut it = ranked.into_iter().map(|(_, c)| c);
    let Some(first) = it.next() else { return ((Vec::new(), base.to_vec()), false) };
    let best_rule = base.first().map_or(0, |c| c.score);
    let refused = if first.intent == Intent::Nothing { best_rule >= CHECK_STRONG && base.first().is_some_and(|c| c.intent != Intent::Nothing) } else { first.score < CHECK_MIN };
    let mut out = vec![first];
    if out[0].intent != Intent::Nothing {
        let most = if w.own { 3 } else { 2 };
        for c in it {
            let fresh = !out.iter().any(|o| o.intent.kind() == c.intent.kind());
            if out.len() < most && c.score >= SECOND && fresh && c.intent != Intent::Nothing {
                out.push(c);
            }
        }
    }
    let stands = if refused { base.to_vec() } else { out.clone() };
    ((out, stands), refused)
}

pub(super) fn same(a: &[Choice], b: &[Choice]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.intent == y.intent)
}

impl Minds {
    /// `weigh` with the context of the decision, which the nets read when they read the vector.
    pub fn weigh_in(&mut self, w: &Weighing, rules: &mut dyn Will, now_day: u32, ctx: Option<&lingua::mcl::Context>) -> (Vec<Choice>, Option<u64>) {
        let base = rules.choose(w);
        let who = w.who.index();
        if self.cfg.mode == Mode::Rules || who >= self.states.len() {
            return (base, None);
        }
        let st = &mut self.states[who];
        st.expire(now_day);
        let own = features_with(w, self.affect.then(|| self.feel.get(who)).flatten());
        let x = match (self.wide, ctx) {
            (true, Some(c)) => inputs::inputs(c, inputs::Old { weighing: Some(&own), ..Default::default() }),
            _ => own,
        };
        st.step(&self.topo, &x, &self.cfg.mask);
        let scores = st.scores(&self.topo, &self.cfg.mask);
        let m = self.cfg.net_max.min(40) as i64;
        let scored: Vec<Choice> = w
            .options
            .iter()
            .enumerate()
            .map(|(k, i)| {
                let (rule, drive) = Rules::score(w, i, k);
                let pts = ((scores[i.kind() as usize].0 as i64 * 4 * m) >> 16).clamp(-m, m) as i32;
                Choice { intent: i.clone(), score: (rule as i32 + pts).clamp(0, 100) as u8, drive }
            })
            .collect();
        let net = if self.intents {
            let (chosen, fell_back) = decide_among(w, &scores, &base);
            self.intent_tally.decisions += 1;
            self.intent_tally.differs += !same(&chosen.0, &base) as u32;
            self.intent_tally.fell_back += fell_back as u32;
            let taken = if self.cfg.mode == Mode::Net { chosen.1.clone() } else { base.clone() };
            self.last_intent = Some(IntentNote { who: w.who, rules: base.clone(), net: chosen.0.clone(), fell_back, taken });
            chosen.1
        } else {
            select(w, scored)
        };
        self.total += 1;
        self.agreed += same(&net, &base) as u32;
        let out = if self.cfg.mode == Mode::Net { net } else { base };
        let Some(first) = out.first() else { return (out, None) };
        let k = first.intent.kind() as usize;
        if self.tap && self.wide && ctx.is_some() {
            self.tapped.push(Tapped { who: w.who, day: now_day, kind: k as u16, x });
        }
        let ex = self.topo.range(Module::Executive);
        let e = ex.len();
        let features = (0..e).filter(|&j| st.h[ex.start + j] != Fx::ZERO).map(|j| ((k * e + j) as u32, st.h[ex.start + j])).collect();
        self.decisions += 1;
        let id = self.decisions;
        st.expect(Prediction { decision: id, output: k as u16, expect: scores[k], features, expires: now_day + OUTCOME_DAYS });
        self.explains.push((id, st.explain(&self.topo, k)));
        if self.explains.len() > EXPLAINS {
            self.explains.remove(0);
        }
        (out, Some(id))
    }

    /// The mind of `who` steps once on the inputs of a speak decision (the table in the module
    /// documentation). Returns what is applied to the rules' willingness and latency: in `Net`
    /// mode the net's willingness points (at most `net_max`) and delay (at most `DELAY_MAX`
    /// seconds), else nothing; the decision, with what the net would have done, is kept in
    /// `last_speak`. With no mind for `who` (Rules mode, a visitor) nothing is done.
    pub fn speak_score(&mut self, who: PersonId, f: &SpeakFeatures, now_day: u32) -> Speak {
        self.speak_decision(who, f, now_day).0
    }

    /// As `speak_score`, with the id of the decision opened for the reply's outcome.
    pub(crate) fn speak_decision(&mut self, who: PersonId, f: &SpeakFeatures, now_day: u32) -> (Speak, Option<u64>) {
        if self.cfg.mode == Mode::Rules {
            return (Speak::default(), None);
        }
        let Some(st) = self.states.get_mut(who.index()) else { return (Speak::default(), None) };
        st.expire(now_day);
        st.step(&self.topo, &speak_input(f), &self.cfg.mask);
        let scores = st.scores(&self.topo, &self.cfg.mask);
        let at = |k: usize| scores.get(k).map_or(0, |s| i64::from(s.0));
        let m = i64::from(self.cfg.net_max.min(40));
        let net = ((at(SPEAK_OUT) * 4 * m) >> 16).clamp(-m, m) as i8;
        let d = i64::from(DELAY_MAX);
        let delay = ((at(DELAY_OUT) * 4 * d) >> 16).clamp(-d, d) as i8;
        let applied = self.cfg.mode == Mode::Net;
        let fin = if applied { (i16::from(f.willing) + i16::from(net)).clamp(0, 100) as u8 } else { f.willing };
        let ex = self.topo.range(Module::Executive);
        let e = ex.len();
        let features = (0..e).filter(|&j| st.h[ex.start + j] != Fx::ZERO).map(|j| ((SPEAK_OUT * e + j) as u32, st.h[ex.start + j])).collect();
        self.decisions += 1;
        let id = self.decisions;
        st.expect(Prediction { decision: id, output: SPEAK_OUT as u16, expect: scores.get(SPEAK_OUT).copied().unwrap_or(Fx::ZERO), features, expires: now_day + OUTCOME_DAYS });
        self.last_speak = Some(SpeakNote { who, rule: f.willing, net, fin, delay, applied, decision: id });
        let out = if applied { Speak { score: net, delay_secs: delay } } else { Speak::default() };
        (out, Some(id))
    }

    /// The five heads' scores of each candidate's features, from `who`'s own state. The mind
    /// steps once on the candidates' context first, so that the scores come from its present
    /// state. Nothing is written to the world; in no mode do the heads create anything.
    pub fn head_scores(&mut self, who: PersonId, feats: &[Feats], now_day: u32) -> Vec<[Fx; HEADS]> {
        let Some(st) = self.states.get_mut(who.index()) else { return vec![[Fx::ZERO; HEADS]; feats.len()] };
        st.expire(now_day);
        st.step(&self.topo, &heads::context(feats), &self.cfg.mask);
        let learned = self.preds.get(who.index()).filter(|p| p.learned());
        let tally = &mut self.head_tally;
        feats
            .iter()
            .map(|f| {
                let mut s = heads::scores(&self.topo, st, &self.cfg.mask, f);
                // What this resident has learned from its own observed outcomes, on top of the prior.
                if let Some(p) = learned {
                    for h in Head::ALL {
                        if !self.cfg.mask.is_off(h.module()) {
                            s[h as usize] = s[h as usize] + p.bonus(h, f);
                        }
                    }
                }
                // The floor head may put a line off only for a reason the features show: the one
                // spoken to is busy or away, or the motive has just been spoken. Otherwise the
                // floor is free and the line goes at the next look; a hold lasts one look.
                let fl = Head::Floor as usize;
                if s[fl] < Fx::ZERO {
                    let busy = !f.is_unknown(heads::at::AVAILABLE) && f.get(heads::at::AVAILABLE) < Fx::from_ratio(1, 2);
                    let cooling = f.get(heads::at::COOLDOWN) > Fx::ZERO;
                    if busy || cooling {
                        tally.floor_held_busy += u32::from(busy);
                        tally.floor_held_cooling += u32::from(!busy && cooling);
                        s[fl] = s[fl].max(FLOOR_HOLD);
                    } else {
                        tally.floor_freed += 1;
                        s[fl] = Fx::ZERO;
                    }
                }
                s
            })
            .collect()
    }
}
