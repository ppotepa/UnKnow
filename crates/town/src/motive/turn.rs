//! One resident's turn: candidates, ranking, facts, due releases (A11).

use super::*;

impl Life {
    /// One resident's turn: perceive, build the candidates, rank them, say the first that may be said.
    pub(super) fn resident_turn(&mut self, who: PersonId, stands: &[Stand], grid: &Grid, stock: Option<&Stock>, cx: &mut Ctx) {
        let now = cx.sim.now();
        let snap = self.snap(who, Reader::Motive, cx);
        self.resolve_predictions(who, now); // L1: settle what the resident perceived since it spoke
        use initiative::{Skip, Status};
        if snap.asleep || self.living.as_ref().is_some_and(|l| l.is_gone(who)) {
            self.chat.motives_mut().look(who, now, Some(if snap.asleep { Skip::Sleeping } else { Skip::Gone }));
            return;
        }
        let silent_for = {
            let m = self.chat.motives();
            m.last_said.get(&who.0).map_or(u64::MAX / 2, |&t| now.since(t))
        };
        if self.chat.replying(who) {
            self.chat.motives_mut().look(who, now, Some(Skip::Replying));
            return;
        }
        if silent_for < RATE || self.chat.motives().sched.waiting_for(who) {
            self.chat.motives_mut().look(who, now, Some(if silent_for < RATE { Skip::Rate } else { Skip::Pending }));
            return;
        }
        let Some(me) = stands.get(who.index()).filter(|s| s.who == who).or_else(|| stands.iter().find(|s| s.who == who)).copied() else {
            self.chat.motives_mut().look(who, now, Some(Skip::NoStand));
            return;
        };
        let (busy, working) = (snap.busy, snap.working);
        let work = cx.sim.world().person(who).work;
        if let Some(l) = self.living.as_ref() {
            if me.place == Some(work) {
                perceive(who, work, cx.sim.world(), l, &mut cx.soc.minds, now, stock);
            }
        }
        let heads_on = self.minds.as_ref().is_some_and(|m| m.heads_on(who));
        self.chat.motives_mut().look(who, now, None);
        let cands = self.candidates(who, &me, stands, grid, heads_on, working, cx);
        let state = |c: &Candidate| {
            let (repeats, blocked) = self.chat.motives().repeat_state(who, c, now);
            ScoreState {
                silent_for,
                since_motive: self.chat.motives().by_motive.get(&(who.0, tag(c))).map(|&t| now.since(t)),
                working,
                repeats,
                blocked,
            }
        };
        let seed = cx.sim.world().params.seed;
        let states: Vec<ScoreState> = cands.iter().map(&state).collect();
        let rule: Vec<Fx> = cands.iter().zip(&states).map(|(c, s)| score(c, s)).collect();
        // A variant for another listener shares the tie draw of the candidate it varies.
        let ties: Vec<u64> = cands.iter().map(|c| draw(seed, stream::TALK, who.0 as u64, SALT ^ u64::from(c.alt_of.unwrap_or(c.id)), now.0)).collect();
        // What the rules alone would take: the variants are not theirs to consider.
        let rules_view: Vec<Fx> = cands.iter().zip(&rule).map(|(c, &s)| if c.alt_of.is_some() { Fx::from_int(-1000) } else { s }).collect();
        let mut acting = rules_view.clone();
        let mut delays = vec![0u64; cands.len()];
        // A decision is live when something could be said that is not held back by its cooldown.
        let live = cands.iter().zip(&rule).any(|(c, &r)| !c.kind.silent() && r > Fx::from_int(-50));
        // The context of this decision, built and fingerprinted; the decision does not read it yet (3S6).
        // Only a live decision has one: a look with nothing to say, or only held back by a cooldown, builds none.
        let print = live.then(|| {
            let m = self.chat.motives();
            let asked = m.asks_by(who, now);
            let suspicion = |o: PersonId| m.suspicion(who, o, now);
            let input = crate::context::Input {
                me: who,
                now,
                sim: &*cx.sim,
                soc: &*cx.soc,
                living: self.living.as_ref(),
                projects: &self.projects,
                stands,
                facing: None,
                heard: &[],
                quotes: &[],
                spoken: m.spoken().all(),
                asked: &asked,
                suspicion: &suspicion,
                silence: silent_for,
                cooldown: RATE.saturating_sub(silent_for),
                candidates: &cands,
            };
            crate::context::decide(&input)
        });
        let mut picks: Option<(lingua::mcl::Context, Option<[u8; 4]>)> = None;
        if heads_on && live {
            let feats: Vec<Feats> = cands.iter().zip(&states).map(|(c, s)| self.features(&snap, &me, stands, c, s, cx)).collect();
            let per = self.minds.as_mut().expect("heads on").head_scores(who, &feats, now.day() as u32);
            self.remember_candidates(who, &cands, &feats, &per); // L1: what the heads saw, for the line's prediction
            let m = self.minds.as_ref().expect("heads on");
            let full: Vec<Fx> = rule.iter().zip(&per).map(|(&r, p)| r + m.head_points(p, None)).collect();
            let key = |scores: &[Fx]| {
                let i = chosen(&cands, &scores_order(&cands, scores, &ties), scores);
                (cands[i].kind, cands[i].target)
            };
            let net_key = key(&full);
            if m.points_speech() {
                // 5S3: the heads point over the context of this decision; counted, never taken.
                let mm = self.chat.motives();
                let asked = mm.asks_by(who, now);
                let suspicion = |o: PersonId| mm.suspicion(who, o, now);
                let ctx = crate::context::build(&crate::context::Input {
                    me: who,
                    now,
                    sim: &*cx.sim,
                    soc: &*cx.soc,
                    living: self.living.as_ref(),
                    projects: &self.projects,
                    stands,
                    facing: None,
                    heard: &[],
                    quotes: &[],
                    spoken: mm.spoken().all(),
                    asked: &asked,
                    suspicion: &suspicion,
                    silence: silent_for,
                    cooldown: RATE.saturating_sub(silent_for),
                    candidates: &cands,
                });
                let r = &cands[chosen(&cands, &scores_order(&cands, &rules_view, &ties), &rules_view)];
                let rules_took = (!r.kind.silent()).then(|| [crate::context::motive_code(r.motive), r.urgency, r.relevance, r.expected_cost]);
                picks = Some((ctx, rules_took));
            }
            let mut differs = [false; HEADS];
            for (h, d) in differs.iter_mut().enumerate() {
                let without: Vec<Fx> = rule.iter().zip(&per).map(|(&r, p)| r + m.head_points(p, Some(h))).collect();
                *d = key(&without) != net_key;
            }
            let net_vs_rules = key(&rules_view) != net_key;
            let decide = m.heads_decide();
            // The floor head: a line it holds back waits a few minutes before it is looked at again.
            for (i, p) in per.iter().enumerate() {
                let f = p[mind::heads::Head::Floor as usize];
                delays[i] = if f < Fx::ZERO { GameTime::MINUTE * (1 + (((-f.0) as u64 * 3) >> 16)) } else { 0 };
            }
            self.minds.as_mut().expect("heads on").note_heads(differs, net_vs_rules);
            if let Some((ctx, rules_took)) = picks.take() {
                self.minds.as_mut().expect("heads on").note_pick(who, &ctx, rules_took);
            }
            if decide {
                acting = full;
            }
        }
        if let Some(p) = print {
            let m = self.chat.motives_mut();
            m.last_print = p;
            m.prints += 1;
        }
        let schedule = heads_on && self.minds.as_ref().is_some_and(|m| m.heads_decide());
        let order = scores_order(&cands, &acting, &ties);
        // B05B: the reason behind the decision goes to the trace; nothing below reads it back.
        let turn = Turn { who, now, silent_for, cands: &cands, states: &states, acting: &acting, order: &order };
        self.chat.motives_mut().observe_rank(&turn);
        let looked = cands.iter().any(|c| !c.kind.silent());
        // The first line worth saying that was skipped on the way, and why.
        let mut passed: Option<(usize, Passed)> = None;
        for &i in &order {
            let (s, c) = (acting[i], &cands[i]);
            if c.kind.silent() {
                if c.kind == CandKind::Wait {
                    self.chat.motives_mut().tally.silent += 1;
                }
                if looked || self.chat.motives().initiative.is_some() {
                    self.chat.motives_mut().decided(turn.silent(i, passed), None, looked);
                }
                return;
            }
            if s <= Fx::ZERO {
                self.chat.motives_mut().attempt(who, c.id, Status::NonPositive);
                continue;
            }
            if busy {
                self.chat.motives_mut().attempt(who, c.id, Status::Busy);
                self.chat.motives_mut().tally.deferred += 1;
                passed.get_or_insert((i, Passed::Busy));
                continue;
            }
            if schedule {
                if !self.proposable(who, c, cx) {
                    self.chat.motives_mut().attempt(who, c.id, Status::Refused);
                } else if let Some(id) = self.chat.motives_mut().sched.propose(who, c.clone(), now, delays[i]) {
                    self.chat.motives_mut().decided(turn.scheduled(i, passed), Some(id), true);
                    return;
                } else {
                    self.chat.motives_mut().attempt(who, c.id, Status::NotQueued);
                }
            } else if self.say_candidate(who, &me, c, cx) {
                self.chat.motives_mut().decided(turn.said(i, passed), None, true);
                return;
            }
            passed.get_or_insert((i, Passed::Refused));
        }
    }

    /// Whether the line's assertion, if it makes one, is admitted from the resident's own beliefs.
    pub(super) fn proposable(&mut self, who: PersonId, c: &Candidate, cx: &Ctx) -> bool {
        let Some(p) = c.plan.as_ref() else { return false };
        let view = SpeakerView { minds: &cx.soc.minds, who, now: cx.sim.now() };
        let admission = admit::admit(p, c.claim(), &view, &c.intent);
        if let Admission::Refused(_) = admission {
            self.chat.motives_mut().tally.refused += 1;
            return false;
        }
        true
    }

    /// The features of a candidate for the decision heads, each from where the registry says.
    pub(super) fn features(&self, snap: &Snapshot, me: &Stand, stands: &[Stand], c: &Candidate, st: &ScoreState, cx: &Ctx) -> Feats {
        let (who, now) = (snap.who, cx.sim.now());
        let pct = |v: u8| Fx(i32::from(v.min(100)) * 65536 / 100);
        let signed = |v: i8| Fx(i32::from(v) * 65536 / 100);
        let kind = match c.kind {
            CandKind::ExpressNeed | CandKind::AskMissing | CandKind::Negotiate | CandKind::Mutter => at::KIND_NEED,
            CandKind::Answer | CandKind::Volunteer | CandKind::Help | CandKind::Decline => at::KIND_REPLY,
            CandKind::Greet | CandKind::Suggest | CandKind::Leave | CandKind::Tell | CandKind::Remark | CandKind::Thank | CandKind::LookingForMe => at::KIND_SOCIAL,
            CandKind::Wait | CandKind::KeepWorking | CandKind::Withhold => at::KIND_SILENT,
        };
        let mut f = Feats::new().set(kind, Fx::ONE);
        if c.kind.silent() {
            return f;
        }
        f = f.set(at::URGENCY, pct(c.urgency)).set(at::RELEVANCE, pct(c.relevance)).set(at::COST, pct(c.expected_cost));
        f = match snap.hunger {
            Some(h) => f.set(at::HUNGER, pct(h)),
            None => f.unknown(at::HUNGER),
        };
        let awake = (now.hour() as i32 + 24 - 6) % 24;
        f = f.set(at::FATIGUE, Fx::from_ratio(awake.min(16), 16));
        f = match snap.affect {
            Some(a) => f.set(at::AFFECT, a.valence),
            None => f.unknown(at::AFFECT),
        };
        f = f.set(at::SINCE_LAST, Fx::from_ratio(st.silent_for.min(GameTime::HOUR) as i32, GameTime::HOUR as i32));
        let cool = cooldown_of(c);
        let mut cooling = Fx::ZERO;
        if let (Some(since), true) = (st.since_motive, cool > 0) {
            if since < cool {
                cooling = Fx::from_ratio((cool - since) as i32, cool as i32);
            }
        }
        // Having said the same thing lately weighs with the cooldown on the inhibit head: one
        // quarter for each time, whole when it would only repeat.
        let said = if st.blocked { Fx::ONE } else { Fx::from_ratio(i32::from(st.repeats.min(4)), 4) };
        if cooling > Fx::ZERO || said > Fx::ZERO {
            f = f.set(at::COOLDOWN, if said > cooling { said } else { cooling });
        }
        let SpeechTarget::Person(o) = c.target else {
            return f.unknown(at::LIKING).unknown(at::FAMILIAR).unknown(at::TRUST).unknown(at::COMPETENCE).unknown(at::AVAILABLE).unknown(at::NEARNESS);
        };
        let r = cx.soc.minds.relation(who, o);
        // Trust in what they report of stock, once checked, counts with the general trust.
        let reports = cx.soc.minds.trust(who, o, TrustDomain::StockReport);
        let trust = if reports.successes + reports.failures > 0 {
            Fx((signed(r.trust).0 + (reports.estimate().0 - Fx(1 << 15)).0 * 2) / 2).clamp(-Fx::ONE, Fx::ONE)
        } else {
            signed(r.trust)
        };
        f = f.set(at::LIKING, signed(r.liking)).set(at::FAMILIAR, pct(r.familiarity)).set(at::TRUST, trust);
        // What the resident believes the person holds of the thing the line is about.
        let thing = match c.motive {
            Motive::Shortage(k) => Some(k),
            Motive::Hunger => Some(Stuff::Loaf),
            _ => None,
        };
        f = match thing.and_then(|k| believed(&cx.soc.minds, who, person_key(k, o), now)) {
            Some(n) => f.set(at::COMPETENCE, if n > 0 { Fx::ONE } else { -Fx::ONE }),
            // No view of their stock, but they are believed to know it (and trusted): a half step.
            None if thing.is_some_and(|k| knows_and_trusted(&cx.soc.minds, who, o, k)) => f.set(at::COMPETENCE, Fx(1 << 15)),
            None => f.unknown(at::COMPETENCE),
        };
        f = if o.index() < self.folk {
            let busy = cx.sim.errand(o).is_some() || cx.sim.bodies()[o.index()].activity == Activity::Errand;
            f.set(at::AVAILABLE, if asleep(cx.sim, o) || busy { Fx::ZERO } else { Fx::ONE })
        } else {
            f.unknown(at::AVAILABLE)
        };
        match stands.iter().find(|s| s.who == o) {
            Some(t) if within(&Sight::in_town(cx.sim, stands), me, t) => f.set(at::NEARNESS, Fx::from_ratio(NEAR + 1 - gap(me, t), NEAR + 1)),
            _ => f.unknown(at::NEARNESS),
        }
    }

    /// The facts of the moment a pending line is checked against before it goes out.
    pub(super) fn facts_for(&mut self, p: &crate::scheduler::Pending, stands: &[Stand], cx: &mut Ctx) -> Facts {
        let now = cx.sim.now();
        let who = p.speaker;
        let c = &p.cand;
        let me = stands.iter().find(|s| s.who == who).copied();
        let present = me.is_some() && !asleep(cx.sim, who);
        let free = cx.sim.errand(who).is_none() && cx.sim.bodies()[who.index()].activity != Activity::Errand;
        let sight = Sight::in_town(cx.sim, stands);
        let hearers: Vec<PersonId> = match me {
            Some(m) => {
                let mut v: Vec<(i32, PersonId)> = stands
                    .iter()
                    .filter(|s| s.who != who && within(&sight, &m, s))
                    .filter(|s| s.who.index() >= self.folk || !asleep(cx.sim, s.who))
                    .map(|s| (gap(&m, s), s.who))
                    .collect();
                v.sort();
                v.into_iter().map(|(_, w)| w).collect()
            }
            None => Vec::new(),
        };
        let target = match c.target {
            SpeechTarget::Person(o) => Some(o),
            _ => None,
        };
        let near = match target {
            Some(o) => hearers.contains(&o),
            None => me.is_some(),
        };
        let supported = match c.plan.as_ref() {
            Some(plan) => {
                let view = SpeakerView { minds: &cx.soc.minds, who, now };
                !matches!(admit::admit(plan, c.claim(), &view, &c.intent), Admission::Refused(_))
            }
            None => false,
        };
        let relevant = match (c.motive, self.living.as_ref()) {
            (Motive::Shortage(_), _) if matches!(c.kind, CandKind::Thank | CandKind::Remark) => true,
            (Motive::Hunger, _) if tag(c) == 0x21 => true,
            (Motive::Shortage(k), Some(l)) => {
                let work = cx.sim.world().person(who).work;
                shortages(who, work, l, &cx.soc.minds, now).iter().any(|s| s.0 == k)
            }
            (Motive::Hunger, Some(l)) => l.hunger(who) >= HUNGRY,
            (Motive::Greeting, _) if c.kind == CandKind::Greet => target.is_none_or(|o| self.chat.motives().may_greet(who, o, now)),
            (Motive::Shortage(_) | Motive::Hunger, None) => false,
            _ => true,
        };
        let spoke_since = self.chat.motives().last_said.get(&who.0).is_some_and(|&t| t >= p.proposed_at);
        let other = hearers.iter().copied().find(|&h| Some(h) != target);
        Facts { present, free, near, supported, relevant, spoke_since, other }
    }

    /// Looks again at every scheduled line whose time has come: each is revalidated against the
    /// world as it is now and goes out, is given to another listener, or is dropped with a reason.
    pub(super) fn release_due(&mut self, stands: &[Stand], cx: &mut Ctx) {
        let now = cx.sim.now();
        // Bounded: a replanned line is due at once but is replanned at most once.
        for _ in 0..4 * KEEP {
            let Some(p) = self.chat.motives().sched.next_due(now) else { return };
            let facts = self.facts_for(&p, stands, cx);
            match self.chat.motives_mut().sched.revalidate(p.id, &facts, now) {
                Some(Verdict::Emit) => {
                    let sent = match stands.iter().find(|s| s.who == p.speaker).copied() {
                        Some(me) => self.say_for_proposal(p.speaker, &me, &p.cand, cx, Some(p.id)),
                        None => false,
                    };
                    self.chat.motives_mut().sched.finish(p.id, sent, now);
                }
                Some(Verdict::Replanned(id)) => {
                    if let Some(t) = self.chat.motives_mut().initiative.as_mut() {
                        t.replan(p.id, id);
                    }
                }
                Some(Verdict::Cancelled(_)) => {}
                None => return,
            }
        }
    }
}
