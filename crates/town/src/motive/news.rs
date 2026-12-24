//! News of a deed as a line: the candidate of an intent to tell or to warn, and what its listener learns.

use super::*;
use crate::intent::Intent as Aim;
use crate::report::Cause;
use crate::Plan;
use know::claim::Claim as Deed;
use lingua::mcl::{legend, Act as MAct, Certainty as MCertainty, Ent, Node, Tense};

/// News through this many mouths is not passed on (as `Life::tellable`).
const HOPS: u8 = 5;

impl Life {
    fn news_due(&self, who: PersonId, near: &[(i32, PersonId)], cx: &Ctx) -> Option<(PersonId, Deed, Plan)> {
        let plan = self.plans(who).first()?.clone();
        let open = |o: PersonId, c: &Deed| o.index() < self.folk && near.iter().any(|&(_, n)| n == o) && cx.soc.minds.held(o, c).is_none();
        let (to, claim) = match &plan.intent {
            Aim::Tell { to, claim } if open(*to, claim) => (*to, claim.clone()),
            Aim::Warn { claim } => (cx.soc.minds.kin_of(who).iter().copied().filter(|&k| !plan.told.contains(&k) && open(k, claim)).min()?, claim.clone()),
            _ => return None,
        };
        Some((to, claim, plan))
    }

    /// The same worn claim at the wording and at the learning: the draw is keyed by the intent's mark.
    fn news_worn(&self, who: PersonId, to: PersonId, claim: &Deed, plan: &Plan, cx: &Ctx) -> Deed {
        self.worn_for(who, claim, u64::from(plan.mark) ^ u64::from(to.0) << 40, plan.until.day().saturating_sub(1) as u32, cx)
    }

    /// Whether `who` holds the claim first-hand and through few enough mouths to say it as a line.
    pub(crate) fn news_sayable(&self, who: PersonId, claim: &Deed, cx: &Ctx) -> bool {
        !self.chat.keeps_secret(who, claim)
            && cx.soc.minds.held(who, claim).is_some_and(|h| h.hops < HOPS && matches!(h.evidence, Evidence::Own | Evidence::Witnessed))
    }

    pub(super) fn news_candidate(&mut self, who: PersonId, near: &[(i32, PersonId)], cx: &Ctx) -> Option<Candidate> {
        let (to, claim, plan) = self.news_due(who, near, cx)?;
        // Only what the teller did, bore or saw: hearsay waits for the reader of "I heard that ...".
        if !self.news_sayable(who, &claim, cx) {
            return None;
        }
        let held_at = cx.soc.minds.held(who, &claim)?.acquired;
        let world = cx.sim.world();
        let mut m = self.news_worn(who, to, &claim, &plan, cx).message().clone();
        if let Some(Node::Ev { attrs, .. }) = m.nodes.first_mut() {
            attrs.tense = Some((Tense::Past, None));
        }
        for i in 0..m.nodes.len() {
            let (ent, name) = match m.nodes[i] {
                Node::En(Ent::Person(p)) if p == who.0 => (Some(Ent::Speaker), None),
                Node::En(Ent::Person(p)) if p == to.0 => (Some(Ent::Addressee), None),
                Node::En(Ent::Person(p)) if (p as usize) < self.folk => (None, world.people.get(p as usize).map(|x| x.name.clone())),
                Node::En(Ent::Person(p)) => match self.chat.given_name(who, PersonId(p)) {
                    Some(n) => (None, Some(n.to_string())),
                    None => (Some(Ent::Desc { concept: legend::concept("Stranger")?, count: None, qualities: Vec::new(), of: None, given: true }), None),
                },
                Node::En(Ent::Place(p)) => (None, world.places.iter().find(|x| x.id.0 == p).map(|x| x.name.clone())),
                _ => (None, None),
            };
            if let Some(name) = name {
                let at = match m.names.iter().position(|n| *n == name) {
                    Some(at) => at,
                    None if m.names.len() < lingua::mcl::MAX_NAMES => {
                        m.names.push(name);
                        m.names.len() - 1
                    }
                    None => return None,
                };
                m.nodes[i] = Node::En(Ent::Name(at as u8));
            } else if let Some(ent) = ent {
                m.nodes[i] = Node::En(ent);
            }
        }
        m.act = MAct::Assert;
        m.certainty = MCertainty::Sure;
        m.speaker = Ent::Speaker;
        m.addressee = Ent::Addressee;
        // The day is said as an answer says it ("today", "yesterday"), not as its number.
        if let Some(t) = claim.day().and_then(|d| crate::answers::when::day_word(u64::from(d), cx.sim.now())) {
            let _ = crate::answers::day::set_time(&mut m, &t);
        }
        let p = match self.news_plans.get(&who.0) {
            Some((of, p)) if *of == m => p.clone(),
            _ => {
                let p = crate::speech::default_tongue().plan_of(&m, lingua::marks::Register::Plain)?;
                self.news_plans.insert(who.0, (m, p.clone()));
                p
            }
        };
        let support = admit::Support::Observation { held_at, learnt_at: held_at };
        Some(Candidate { id: 0, kind: CandKind::Tell, target: SpeechTarget::Person(to), motive: Motive::Greeting, evidence: None, expected_cost: 8, urgency: 70, relevance: 80, plan: Some(p), intent: Intent::Held(support), alt_of: None })
    }

    /// The line was said and missed, or could not be worded: it is not put to this listener again. A telling is given
    /// up; a warning goes on to the other kin.
    pub(crate) fn news_missed(&mut self, who: PersonId, to: PersonId, cx: &mut Ctx) {
        let Some(plan) = self.plans(who).first().cloned() else { return };
        match &plan.intent {
            Aim::Tell { to: t, .. } if *t == to => self.give_up(who, &plan, cx),
            Aim::Warn { .. } => {
                if let Some(p) = self.plans[who.index()].first_mut() {
                    p.told.push(to);
                }
            }
            _ => {}
        }
    }

    /// The listener caught the line: it learns the claim by the telling and the intent is done for it.
    pub(super) fn told_news(&mut self, who: PersonId, to: PersonId, cx: &mut Ctx) {
        let Some(plan) = self.plans(who).first().cloned() else { return };
        let (claim, warn) = match &plan.intent {
            Aim::Tell { to: t, claim } if *t == to => (claim.clone(), false),
            Aim::Warn { claim } => (claim.clone(), true),
            _ => return,
        };
        let news = self.news_worn(who, to, &claim, &plan, cx);
        self.tell_as(who, to, &claim, news, Cause::Mark(plan.mark), cx);
        if warn {
            if let Some(p) = self.plans[who.index()].first_mut() {
                p.told.push(to);
            }
        } else {
            self.credit(who, plan.mark, crate::minds::DONE, cx.sim.now().day() as u32);
            self.plans[who.index()].remove(0);
            cx.sim.end_errand(who);
        }
    }
}
