//! News of a deed as a line: the candidate of an intent to tell or to warn, and what its listener learns.

use super::*;
use crate::intent::Intent as Aim;
use crate::report::Cause;
use know::claim::Claim as Deed;
use lingua::mcl::{legend, Act as MAct, Certainty as MCertainty, Ent, Node, Source, Tense};

/// News through this many mouths is not passed on (as `Life::tellable`).
const HOPS: u8 = 5;
/// Confidence, in percent, from which a belief is passed on.
const HELD_AT: u32 = 30;

impl Life {
    /// The first telling or warning in hand whose listener stands near and does not hold it.
    pub(super) fn news_due(&self, who: PersonId, near: &[(i32, PersonId)], cx: &Ctx) -> Option<(PersonId, Deed, u32)> {
        let open = |o: PersonId, c: &Deed| o.index() < self.folk && near.iter().any(|&(_, n)| n == o) && cx.soc.minds.held(o, c).is_none();
        self.plans(who).iter().find_map(|plan| match &plan.intent {
            Aim::Tell { to, claim } if open(*to, claim) => Some((*to, claim.clone(), plan.mark)),
            Aim::Warn { claim } => Some((cx.soc.minds.kin_of(who).iter().copied().filter(|&k| !plan.told.contains(&k) && open(k, claim)).min()?, claim.clone(), plan.mark)),
            _ => None,
        })
    }

    /// The same worn claim at the wording and at the learning: the draw is keyed by the intent's mark, or by
    /// the day for a thing passed on in passing.
    fn news_worn(&self, who: PersonId, to: PersonId, claim: &Deed, mark: Option<u32>, cx: &Ctx) -> Deed {
        let day = cx.sim.now().day();
        self.worn_for(who, claim, mark.map_or(day, u64::from) ^ u64::from(to.0) << 40, day as u32, cx)
    }

    /// Whether `who` may say the claim: not kept secret, through few enough mouths, and held firmly enough.
    pub(crate) fn news_sayable(&self, who: PersonId, claim: &Deed, cx: &Ctx) -> bool {
        !self.chat.keeps_secret(who, claim)
            && cx.soc.minds.held(who, claim).is_some_and(|h| h.hops < HOPS && u32::from(h.confidence.0) * 100 / 65_535 >= HELD_AT)
    }

    /// Whether something a visitor told of itself at `told_at` is under a silence `who` promised it: the same line, or
    /// the talk of it, gave a claim that is kept secret.
    pub(crate) fn fact_hushed(&self, who: PersonId, subject: PersonId, told_at: GameTime, cx: &Ctx) -> bool {
        cx.soc.minds.held_of(who).iter().any(|h| h.teller == Some(subject) && h.acquired == told_at && self.chat.keeps_secret(who, &h.claim))
    }

    /// The candidate that tells the news in hand to a listener who stands near.
    pub(super) fn news_candidate(&mut self, who: PersonId, near: &[(i32, PersonId)], cx: &Ctx) -> Option<Candidate> {
        if self.telling_cools(who, cx.sim.now()) {
            return None;
        }
        let (to, claim, mark) = self.news_due(who, near, cx)?;
        if !self.news_sayable(who, &claim, cx) || self.chat.tellings.told(who, to, &claim) || !self.chat.tellings.may_tell(who, cx.sim.now()) {
            return None;
        }
        let c = self.news_line(who, to, &claim, Some(mark), cx)?;
        self.chat.motives_mut().passing.insert(who.0, (to, claim, Some(mark)));
        Some(c)
    }

    /// The claim as a line to `to`: what was seen is said as sure, what was told is said as heard, with its teller.
    pub(super) fn news_line(&mut self, who: PersonId, to: PersonId, claim: &Deed, mark: Option<u32>, cx: &Ctx) -> Option<Candidate> {
        let held = cx.soc.minds.held(who, claim)?;
        let (held_at, teller) = (held.acquired, held.teller);
        let heard = !matches!(held.evidence, Evidence::Own | Evidence::Witnessed);
        let support = admit::Support::Observation { held_at, learnt_at: held_at };
        let line = |p| Candidate { id: 0, kind: CandKind::Tell, target: SpeechTarget::Person(to), motive: Motive::Greeting, evidence: None, expected_cost: 8, urgency: 65, relevance: 80, plan: Some(p), intent: Intent::Held(support), alt_of: None };
        let (key, day) = ((who.0, to.0, mark.unwrap_or(u32::MAX), claim.clone()), cx.sim.now().day());
        if let Some(kept) = self.news_plans.get(&key, day) {
            return kept.map(line);
        }
        let p = self.news_words(who, to, claim, mark, teller, heard, cx);
        self.news_plans.put(key, day, p.clone());
        p.map(line)
    }

    #[allow(clippy::too_many_arguments)]
    fn news_words(&mut self, who: PersonId, to: PersonId, claim: &Deed, mark: Option<u32>, teller: Option<PersonId>, heard: bool, cx: &Ctx) -> Option<SpeechPlan> {
        let world = cx.sim.world();
        let mut m = self.news_worn(who, to, claim, mark, cx).message().clone();
        if let Some(Node::Ev { attrs, .. }) = m.nodes.first_mut() {
            if !claim.is_feeling() {
                attrs.tense = Some((Tense::Past, None));
            }
        }
        for i in 0..m.nodes.len() {
            let (ent, name) = match m.nodes[i] {
                Node::En(Ent::Person(p)) if p == who.0 => (Some(Ent::Speaker), None),
                Node::En(Ent::Person(p)) if p == to.0 => (Some(Ent::Addressee), None),
                // One whose name the player does not know is a neighbour, not a name.
                Node::En(Ent::Person(p)) if !self.chat.nameable(PersonId(p)) && (p as usize) < self.folk => (Some(Ent::Desc { concept: legend::concept("Neighbour")?, count: None, qualities: Vec::new(), of: None, given: false }), None),
                Node::En(Ent::Person(p)) if (p as usize) < self.folk => (None, world.people.get(p as usize).map(|x| x.name.clone())),
                Node::En(Ent::Person(p)) => match self.chat.given_name(who, PersonId(p)) {
                    Some(n) => (None, Some(n.to_string())),
                    None => (Some(Ent::Desc { concept: legend::concept("Stranger")?, count: None, qualities: Vec::new(), of: None, given: true }), None),
                },
                Node::En(Ent::Place(p)) => match world.places.iter().find(|x| x.id.0 == p) {
                    // "the Woldham house" names the Woldhams: to one who knows none of them it is a house
                    Some(x) if self.named_for_a_stranger(&x.name, world) => (Some(Ent::Desc { concept: crate::concepts::mcl_of_place_kind(x.kind), count: None, qualities: Vec::new(), of: None, given: false }), None),
                    x => (None, x.map(|x| x.name.clone())),
                },
                _ => (None, None),
            };
            if let Some(name) = name {
                m.nodes[i] = Node::En(Ent::Name(named(&mut m.names, name)?));
            } else if let Some(ent) = ent {
                m.nodes[i] = Node::En(ent);
            }
        }
        m.act = MAct::Assert;
        m.certainty = if heard { MCertainty::Heard } else { MCertainty::Sure };
        m.speaker = Ent::Speaker;
        m.addressee = Ent::Addressee;
        // The day is said as an answer says it ("today", "yesterday"), not as its number.
        if let Some(t) = claim.day().and_then(|d| crate::answers::when::day_word(u64::from(d), cx.sim.now())) {
            let _ = crate::answers::day::set_time(&mut m, &t);
        }
        // A thing heard from someone the two of them can name is said as that one's word.
        let by = teller.filter(|&t| heard && t != to && t != who && t.index() < self.folk && self.chat.nameable(t)).and_then(|t| world.people.get(t.index())).and_then(|p| {
            let mut told = m.clone();
            told.source = Source::Told(Ent::Name(named(&mut told.names, p.name.clone())?));
            told.certainty = MCertainty::Sure;
            Some(told)
        });
        crate::speech::default_tongue().plan_of(&by.unwrap_or(m), lingua::marks::Register::Plain)
    }

    /// Whether a place is called after people of the town none of whom the player knows by name.
    fn named_for_a_stranger(&self, place: &str, world: &world::World) -> bool {
        let of = |name: &str| place.split_whitespace().any(|w| name.split_whitespace().any(|n| n == w));
        let mut called = world.people.iter().filter(|p| of(&p.name)).peekable();
        called.peek().is_some() && !called.any(|p| self.chat.nameable(p.id))
    }

    /// What the line of `who` to `to` tells: the claim set aside with the candidate, else the first intent in hand.
    fn line_of(&self, who: PersonId, to: PersonId) -> Option<(Deed, Option<u32>)> {
        if let Some((_, claim, mark)) = self.chat.motives().passing.get(&who.0).filter(|p| p.0 == to) {
            return Some((claim.clone(), *mark));
        }
        self.plans(who).iter().find_map(|p| match &p.intent {
            Aim::Tell { to: t, claim } if *t == to => Some((claim.clone(), Some(p.mark))),
            Aim::Warn { claim } => Some((claim.clone(), Some(p.mark))),
            _ => None,
        })
    }

    /// The line could not be worded: it is not put to this listener again. A telling is given up; a warning goes on
    /// to the other kin.
    pub(crate) fn news_missed(&mut self, who: PersonId, to: PersonId, cx: &mut Ctx) {
        let Some((_, Some(mark))) = self.line_of(who, to) else { return };
        let Some(at) = self.plans(who).iter().position(|p| p.mark == mark) else { return };
        let plan = self.plans(who)[at].clone();
        match &plan.intent {
            Aim::Tell { .. } => self.give_up(who, &plan, cx),
            Aim::Warn { .. } => self.plans[who.index()][at].told.push(to),
            _ => {}
        }
    }

    /// The listener caught the line: it learns the claim by the telling, and an intent to tell it is done for it.
    pub(super) fn told_news(&mut self, who: PersonId, to: PersonId, cx: &mut Ctx) {
        let Some((claim, mark)) = self.line_of(who, to) else { return };
        let news = self.news_worn(who, to, &claim, mark, cx);
        let at = mark.and_then(|m| self.plans(who).iter().position(|p| p.mark == m));
        self.tell_as(who, to, &claim, news, mark.map_or(Cause::None, Cause::Mark), cx);
        self.chat.motives_mut().passing.remove(&who.0);
        let Some(at) = at else { return };
        if matches!(self.plans(who)[at].intent, Aim::Warn { .. }) {
            self.plans[who.index()][at].told.push(to);
        } else {
            let mark = self.plans(who)[at].mark;
            self.credit(who, mark, crate::minds::DONE, cx.sim.now().day() as u32);
            self.plans[who.index()].remove(at);
            cx.sim.end_errand(who);
        }
    }
}

/// The index of `name` among a message's names, adding it while there is room.
fn named(names: &mut Vec<String>, name: String) -> Option<u8> {
    if let Some(at) = names.iter().position(|n| *n == name) {
        return Some(at as u8);
    }
    (names.len() < lingua::mcl::MAX_NAMES).then(|| {
        names.push(name);
        (names.len() - 1) as u8
    })
}
