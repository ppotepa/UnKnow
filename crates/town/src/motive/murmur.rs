//! What a resident has to say besides asking and offering (packet M4): the murmur sources of the
//! candidates, split from `candidates.rs` for size. Called there, between the greeting and the lines
//! about the player.

use super::*;

/// How much a telling fits the listener (B05B): in full to one believed ignorant of it; a reminder, with
/// the explanation left out, to one who was told once and long enough ago for it to have faded.
pub(super) fn telling_relevance(aware: know::other::Awareness, full: u8) -> u8 {
    if aware.needs_explaining() {
        full
    } else {
        full.saturating_sub(REMINDER_LESS)
    }
}

/// Relevance a reminder loses against news.
const REMINDER_LESS: u8 = 20;

impl Life {
    /// What a resident has to say besides asking and offering (packet M4), each from what only it
    /// has: an unmet need said into the air; news of what it saw at its work, to a liked person who
    /// is not believed to know it; something it was told, passed on as heard when the teller is
    /// trusted; a question about stock it lacks knowledge of; a remark on the day or the work; thanks
    /// or a complaint when a request has ended. Every one is a candidate that competes with silence.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn murmur_candidates(&mut self, who: PersonId, me: &Stand, near: &[(i32, PersonId)], working: bool, cx: &mut Ctx, push: &mut dyn FnMut(Candidate)) {
        let now = cx.sim.now();
        let seed = cx.sim.world().params.seed;
        let world = cx.sim.world();
        let work = world.person(who).work;
        let at_work = me.place == Some(work);
        let pick = |salt: u64, n: u32| draw_below(seed, stream::TALK, u64::from(who.0), SALT ^ salt, now.0, n);
        let mk = |kind: CandKind, target: SpeechTarget, motive: Motive, urgency: u8, relevance: u8, cost: u8, plan: SpeechPlan, claim: Option<Claim>, intent: Intent| Candidate {
            id: 0,
            kind,
            target,
            motive,
            evidence: claim.map(|c| c.key),
            expected_cost: cost,
            urgency,
            relevance,
            plan: Some(plan),
            intent,
            alt_of: None,
        };
        let thing = Np::Bare;
        // Whom a liked, familiar townsman near enough to hear.
        let audience: Vec<PersonId> = near
            .iter()
            .filter(|&&(_, o)| o.index() < self.folk)
            .filter(|&&(_, o)| {
                let r = cx.soc.minds.relation(who, o);
                r.liking >= 10 || (r.familiarity >= 30 && r.liking >= 0)
            })
            .map(|&(_, o)| o)
            .collect();
        let living = self.living.as_ref();
        // Whether the listener has the words of the plan: what it cannot follow, it is not told.
        let g = Ground { sim: &*cx.sim, soc: &*cx.soc, living, projects: &self.projects, stands: Vec::new(), quote: None, requests: &[] };
        let follows = |chat: &mut crate::speech::Chat, o: PersonId, p: &SpeechPlan| {
            let (concepts, (knows, _), (_, says)) = (plan_concepts(p), chat.words(o, &g), chat.words(who, &g));
            concepts.iter().all(|c| knows.contains(c) && says.contains(c))
        };
        // The believed shortages of the cook at its own shelves.
        let short: Vec<(Stuff, u32, StateKey)> = match living {
            Some(l) if at_work && world.place(work).kind == PlaceKind::Tavern => {
                let jobs: Vec<PlaceId> = world.people.iter().map(|p| p.work).collect();
                if cook_of(world, &jobs, work) == Some(who) {
                    shortages(who, work, l, &cx.soc.minds, now)
                } else {
                    Vec::new()
                }
            }
            _ => Vec::new(),
        };
        // 1. An unmet need, said to the air.
        for &(kind, _, key) in &short {
            let (Some(word), Some(own)) = (concept_of(kind), believed(&cx.soc.minds, who, key, now)) else { continue };
            let plan = if pick(u64::from(kind as u8), 2) == 1 {
                Say::new(Act::Assert, Concept::Bring).agent(Np::They).patient(Np::Speaker).thing(thing(word)).no().time(Time::Now).plan()
            } else {
                Say::new(Act::Assert, Concept::Need).agent(Np::Speaker).thing(thing(word)).plan()
            };
            push(mk(CandKind::Mutter, SpeechTarget::Open, Motive::Shortage(kind), 55, 70, 5, plan, Some(shortage_claim(key, own)), Intent::Sincere));
        }
        if let Some(l) = living {
            if l.hunger(who) >= HUNGRY {
                let (pred, word) = if pick(0x77, 2) == 0 { (Concept::Want, Concept::Eat) } else { (Concept::Need, Concept::Food) };
                push(mk(CandKind::Mutter, SpeechTarget::Open, Motive::Hunger, l.hunger(who), 60, 5, Say::new(Act::Assert, pred).agent(Np::Speaker).thing(thing(word)).plan(), None, Intent::Opinion));
            }
        }
        // A hungry resident complains to one who is liked and near: "I have no bread." (packet 2S8).
        if let (Some(l), Some(&o)) = (living, audience.first()) {
            if l.hunger(who) >= HUNGRY && admit::world_stock(&l.things, Stuff::Loaf, Holder::Person(who)) + admit::world_stock(&l.things, Stuff::Stew, Holder::Person(who)) == 0 {
                let p = Say::new(Act::Exclaim, Concept::Have).agent(Np::Speaker).thing(thing(Concept::Bread)).no().plan();
                if follows(&mut self.chat, o, &p) {
                    push(mk(CandKind::Remark, SpeechTarget::Person(o), Motive::Hunger, l.hunger(who), 60, 5, p, None, Intent::Sincere));
                }
            }
        }
        // A weary day: the tiredness it has kept (`drive::Needs`) passed the line where it presses; a chilled one wants a fire.
        if let Some(n) = self.needs.as_ref() {
            let (rest, cold) = (n.rest(who), n.cold(who));
            let hour = now.day() * 24 + u64::from(now.hour());
            if rest >= crate::drive::PRESSING && draw_below(seed, stream::TALK, u64::from(who.0), SALT ^ 0x78, hour, 3) == 0 {
                let pred = if pick(0x79, 2) == 0 { Concept::Want } else { Concept::Need };
                push(mk(CandKind::Mutter, SpeechTarget::Open, Motive::Body, rest, 60, 5, Say::new(Act::Assert, pred).agent(Np::Speaker).thing(thing(Concept::Sleep)).plan(), None, Intent::Opinion));
            }
            if cold >= crate::drive::PRESSING && draw_below(seed, stream::TALK, u64::from(who.0), SALT ^ 0x7A, hour, 3) == 0 {
                push(mk(CandKind::Mutter, SpeechTarget::Open, Motive::Body, cold, 60, 5, Say::new(Act::Assert, Concept::Need).agent(Np::Speaker).thing(thing(Concept::Fire)).plan(), None, Intent::Opinion));
            }
        }
        // 2. News: what it saw at its work, to a liked person not believed to know it.
        if let (true, Some(pc)) = (at_work, place_concept(world.place(work).kind)) {
            'news: for &o in &audience {
                for kind in [Stuff::Grain, Stuff::Flour, Stuff::Wood] {
                    let key = place_key(kind, work);
                    let Some(v) = cx.soc.minds.state(who, key, now) else { continue };
                    let own = v.teller.is_none() && matches!(v.evidence, Evidence::Witnessed | Evidence::Own);
                    let (Some(n), Some(word), true) = (v.value, concept_of(kind), own) else { continue };
                    let silent = n == 0 && !short.iter().any(|s| s.0 == kind);
                    let aware = cx.soc.minds.awareness(who, o, key, now);
                    if silent || now.since(v.held_at) > 3 * GameTime::HOUR || !aware.needs_telling() {
                        continue;
                    }
                    let p = Say::new(Act::Assert, Concept::Have).agent(Np::The(pc)).thing(thing(word)).qty_if((n > 0).then_some(n as u32)).negated(n <= 0).plan();
                    if !follows(&mut self.chat, o, &p) {
                        continue;
                    }
                    push(mk(CandKind::Tell, SpeechTarget::Person(o), Motive::Greeting, 40, telling_relevance(aware, 60), 8, p, Some(Claim { key, value: Some(n) }), Intent::Sincere));
                    break 'news;
                }
            }
        }
        // 3. Hearsay: what it was told lately, passed on as heard when the teller is trusted.
        let told: Vec<(StateKey, ToldOf)> = {
            let m = self.chat.motives();
            m.told.range((who.0, 0, 0)..=(who.0, u16::MAX, u32::MAX)).map(|(&(_, kind, subject), &t)| (StateKey { kind, subject }, t)).collect()
        };
        'hear: for (key, t) in told {
            if now.since(t.at) > 6 * GameTime::HOUR {
                continue;
            }
            let (Some(kind), Some(v)) = (thing_of_key(key), cx.soc.minds.state(who, key, now)) else { continue };
            let (Some(n), Some(word), true) = (v.value, concept_of(kind), v.teller == Some(t.teller)) else { continue };
            if cx.soc.minds.trust(who, t.teller, TrustDomain::StockReport).estimate().0 < Fx::from_ratio(2, 5) {
                continue;
            }
            let about = key.subject & PLACE_BIT == 0;
            let subject = if about {
                let p = PersonId(key.subject);
                match world.people.get(p.index()) {
                    Some(x) if p != who => Some((Np::Name(x.name.clone()), Some(p))),
                    _ => None,
                }
            } else {
                world.places.get((key.subject & !PLACE_BIT) as usize).and_then(|p| place_concept(p.kind)).map(|pc| (Np::The(pc), None))
            };
            let Some((agent, subject)) = subject else { continue };
            if n <= 0 && !matches!(&agent, Np::The(Concept::Inn)) {
                continue;
            }
            for &o in &audience {
                let aware = cx.soc.minds.awareness(who, o, key, now);
                if o == t.teller || Some(o) == subject || !aware.needs_telling() {
                    continue;
                }
                let p = Say::new(Act::Assert, Concept::Have).agent(agent.clone()).thing(thing(word)).qty_if((n > 0).then_some(n as u32)).negated(n <= 0).certainty(Certainty::Heard).plan();
                if !follows(&mut self.chat, o, &p) {
                    continue;
                }
                push(mk(CandKind::Tell, SpeechTarget::Person(o), Motive::Question, 35, telling_relevance(aware, 55), 8, p, Some(Claim { key, value: Some(n) }), Intent::Sincere));
                break 'hear;
            }
        }
        // 4. Asking after what it lacks and has no knowledge of: whether the farm has grain.
        if let Some(&(kind, _, _)) = short.iter().find(|s| matches!(s.0, Stuff::Flour | Stuff::Grain)) {
            let known = |o: PersonId| {
                let r = cx.soc.minds.relation(who, o);
                r.familiarity >= 20 && r.liking >= 0
            };
            let near_known = near.iter().map(|&(_, o)| o).filter(|o| o.index() < self.folk).find(|&o| known(o));
            let unknown = |kind: PlaceKind| world.places.iter().any(|p| p.kind == kind && cx.soc.minds.state(who, place_key(Stuff::Grain, p.id), now).is_none());
            if let (Some(o), Some(word)) = (near_known, concept_of(kind)) {
                // 5S9: with belief about belief on, ask whom I believe knows, or believe knows who does.
                let friends: Vec<PersonId> = if self.nested { near.iter().map(|&(_, o)| o).filter(|o| o.index() < self.folk).filter(|&o| known(o)).collect() } else { Vec::new() };
                let limit = know::nested::depth_limit(50, working);
                for (place, concept) in [(PlaceKind::Farm, Concept::Farm), (PlaceKind::Store, Concept::Shop)] {
                    if !unknown(place) {
                        continue;
                    }
                    let o = if self.nested {
                        world.places.iter().filter(|p| p.kind == place).find_map(|p| crate::context::ask_whom(&cx.soc.minds, who, &friends, place_key(Stuff::Grain, p.id), limit)).map_or(o, |(c, _)| c)
                    } else {
                        o
                    };
                    let p = Say::new(Act::AskIf, Concept::Have).agent(Np::The(concept)).thing(thing(word)).plan();
                    if follows(&mut self.chat, o, &p) {
                        push(mk(CandKind::AskMissing, SpeechTarget::Person(o), Motive::Shortage(kind), 50, 70, 6, p, None, Intent::Sincere));
                        break;
                    }
                }
            }
        }
        // 5. A remark on the day or the work, from what the resident perceives of them.
        if let (Some(&o), 0) = (audience.first(), draw_below(seed, stream::TALK, u64::from(who.0), SALT ^ 0x92, u64::from(half_day(now)), 4)) {
            let mut says: Vec<Say> = Vec::new();
            let daypart_word = match daypart(now) {
                Daypart::Morning => Some(Concept::Morning),
                Daypart::Day => Some(Concept::Day),
                Daypart::Evening => Some(Concept::Evening),
                Daypart::Night => None,
            };
            if let Some(w) = daypart_word {
                let day = if pick(0x93, 2) == 0 { Np::This(w) } else { Np::The(w) };
                says.push(Say::new(Act::Assert, Concept::Be).agent(day).quality(if pick(0x94, 2) == 0 { Quality::Fine } else { Quality::Good }));
            }
            if working && at_work {
                says.push(Say::new(Act::Assert, Concept::Be).agent(Np::The(Concept::Work)).quality(Quality::Good));
                says.push(Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).thing(thing(Concept::Work)));
                says.push(Say::new(Act::Assert, Concept::WorkV).agent(Np::Speaker).time(Time::Today));
            }
            if !says.is_empty() {
                let p = says.swap_remove(pick(0x91, says.len() as u32) as usize).plan();
                if follows(&mut self.chat, o, &p) {
                    push(mk(CandKind::Remark, SpeechTarget::Person(o), Motive::Greeting, 25, 60, 5, p, None, Intent::Opinion));
                }
            }
        }
        // 6. Thanks for a sale, a complaint for a refusal, within a few minutes of the end of the request.
        for &(_, o) in near.iter().filter(|&&(_, o)| o.index() < self.folk) {
            let Some(out) = self.chat.motives().fresh_outcome(who, o, now) else { continue };
            let Some(word) = concept_of(out.kind) else { continue };
            let motive = Motive::Shortage(out.kind);
            match out.ending {
                Ending::Bought { .. } => push(mk(CandKind::Thank, SpeechTarget::Person(o), motive, 60, 70, 4, Say::bare(Act::Thank).plan(), None, Intent::Sincere)),
                Ending::NoStock | Ending::Declined => {
                    let p = if out.ending == Ending::NoStock {
                        Say::new(Act::Exclaim, Concept::Have).agent(Np::Speaker).thing(thing(word)).no().plan()
                    } else {
                        Say::new(Act::Exclaim, Concept::Be).agent(Np::The(Concept::Price)).quality(Quality::Bad).plan()
                    };
                    if follows(&mut self.chat, o, &p) {
                        push(mk(CandKind::Remark, SpeechTarget::Person(o), motive, 50, 70, 4, p, None, Intent::Sincere));
                    }
                }
                Ending::Unmet => {}
            }
            break;
        }
    }

    /// Whether `listener` has the words of `plan` and `who` can say them.
    pub(super) fn follows(&mut self, who: PersonId, listener: PersonId, plan: &SpeechPlan, cx: &Ctx) -> bool {
        let g = Ground { sim: &*cx.sim, soc: &*cx.soc, living: self.living.as_ref(), projects: &self.projects, stands: Vec::new(), quote: None, requests: &[] };
        let (concepts, (knows, _), (_, says)) = (plan_concepts(plan), self.chat.words(listener, &g), self.chat.words(who, &g));
        concepts.iter().all(|c| knows.contains(c) && says.contains(c))
    }
}
