//! The sources of candidates (S08): what the resident could say or do now, appended in a fixed order.
//!
//! `Life::candidates` builds the list; every candidate gets its id in `append`, so the order of the
//! sources is the order of the ids, and the tie draws, which are keyed by id, follow it. The order is:
//! silence, keeping at work, the cook's asks for a lacking good, the hunger ask, the customer's ask at
//! an inn, what was heard and could be offered, the greeting, the murmurs (`murmur.rs`), what is held
//! of the player, and last the variants of the asks for other listeners. The customer's ask is the
//! first source read through a small view (`InnView`) rather than the whole of `Life`.
//!
//! After the built-in `SOURCES` come the generated rules of `rules/index.rs` (A09, `scripts/rules.py`):
//! only the enabled ones run, in the order of the index, so while all are disabled nothing changes. They are
//! given a read-only projection and an emitter (`extension.rs`, contract C-RULE v3), not the mutable state, not
//! `Life` and not `Sim`. Nothing wraps: a list never holds more than `CANDIDATE_CAP` candidates, and a rule's
//! candidate that does not fit is refused.

use super::*;

/// How many candidates one list may hold: an id is a `u16` position, so no list is longer than that.
pub(super) const CANDIDATE_CAP: usize = 1 << 16;

/// Appends a candidate to the list and gives it its id, which is its position, if the list has room under
/// `cap` and the position fits an id: the one place where a candidate gets its id. `None`, and nothing
/// added, when the list is full (the position is checked before it becomes an id, never wrapped).
pub(super) fn try_append(out: &mut Vec<Candidate>, mut c: Candidate, cap: usize) -> Option<u16> {
    if out.len() >= cap {
        return None;
    }
    let id = u16::try_from(out.len()).ok()?;
    c.id = id;
    out.push(c);
    Some(id)
}

/// [`try_append`] at the cap of the list; a candidate that does not fit is dropped.
pub(super) fn append(out: &mut Vec<Candidate>, c: Candidate) {
    let _ = try_append(out, c, CANDIDATE_CAP);
}

/// What the customer rule reads, and nothing else: the one who sells where the resident stands, if
/// that one is within hearing, and the food the resident carries.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct InnView {
    pub seller: Option<PersonId>,
    pub food: i32,
}

/// "Can you bring me some bread?" from a customer who has the coins and no food, to the one who
/// sells at the inn (packet M7). Silent (none) when nobody sells within hearing or food is in hand.
pub(super) fn customer_candidate(v: &InnView) -> Option<Candidate> {
    let to = v.seller.filter(|_| v.food == 0)?;
    Some(Candidate {
        id: 0,
        kind: CandKind::ExpressNeed,
        target: SpeechTarget::Person(to),
        motive: Motive::Hunger,
        evidence: None,
        expected_cost: 5,
        urgency: 70,
        relevance: 85,
        plan: Some(need_plan(Concept::Bread, 1)),
        intent: Intent::Sincere,
        alt_of: None,
    })
}

/// What every source reads of the moment: who is deciding, where, who stands within hearing
/// (nearest first), and the two switches of the turn.
pub(super) struct Gather {
    pub who: PersonId,
    pub me: Stand,
    pub near: Vec<(i32, PersonId)>,
    pub working: bool,
    pub variants: bool,
}

/// The projection a generated rule reads (contract C-RULE v3), taken once after the built-in sources ran: the
/// resident's own place and neighbours, what it believes lies at its workplace, what it believes of each state
/// the built-in candidates cite (each state once, in the order first cited), and a summary of those candidates.
/// It reads the resident's own mind and nothing of the world or of anybody else's.
fn rule_snapshot(g: &Gather, out: &[Candidate], cx: &Ctx) -> Snapshot {
    let (now, minds) = (cx.sim.now(), &cx.soc.minds);
    let work = cx.sim.world().person(g.who).work;
    let belief = |key: StateKey| minds.state(g.who, key, now).map(|v| Belief { key, value: v.value, held_at: v.held_at });
    let observations: Vec<Belief> = Stock::KINDS.iter().filter_map(|&k| belief(place_key(k, work))).collect();
    let mut cited: Vec<StateKey> = Vec::new();
    for key in out.iter().filter_map(|c| c.evidence) {
        if !cited.contains(&key) {
            cited.push(key);
        }
    }
    let evidence: Vec<Belief> = cited.into_iter().filter_map(belief).collect();
    Snapshot::new(g.who, g.me.place, &g.near, g.working, g.variants, out, observations, evidence)
}

/// The generated rules, appended after the built-in sources (the index is written by `scripts/rules.py sync`).
#[path = "rules/index.rs"]
mod rules;

/// The narrow contract of a generated rule (view, emitter, run).
#[path = "extension.rs"]
pub(super) mod extension;
#[allow(unused_imports)]
pub(super) use extension::{run_rules, run_rules_capped, Belief, Emitter, Neighbour, Prior, Rule, RuleSource, RuleView, Snapshot, RULE_CONTRACT};

/// The generated index, for the test that its ids and contract match their modules.
#[cfg(test)]
pub(super) fn generated() -> (&'static [Rule], u32, &'static [&'static str]) {
    (&rules::RULES, rules::CONTRACT, &rules::MODULE_IDS)
}

/// A source of candidates: appends what it finds to the list (one source may append many).
pub(super) type Source = fn(&mut Life, &Gather, &mut Ctx, &mut Vec<Candidate>);

/// The sources in emission order. The order fixes the ids, and so the third key of the ranking; it
/// is not the rank. The variants source reads what the others appended and stays last.
pub(super) const SOURCES: [(&str, Source); 10] = [
    ("keep_working", Life::src_keep_working),
    ("needs", Life::src_needs),
    ("customer", Life::src_customer),
    ("volunteer", Life::src_volunteer),
    ("greeting", Life::src_greeting),
    ("murmur", Life::src_murmur),
    ("player", Life::src_player),
    ("news", Life::src_news),
    ("people", Life::src_people),
    ("variants", Life::src_variants),
];

impl Life {
    /// The view of the customer rule: none unless the resident stands in an inn that is not its own
    /// workplace and has the coins for a meal.
    pub(super) fn inn_view(&self, who: PersonId, me: &Stand, near: &[(i32, PersonId)], cx: &Ctx) -> Option<InnView> {
        let (l, here) = (self.living.as_ref()?, me.place?);
        let world = cx.sim.world();
        let work = world.person(who).work;
        if world.place(here).kind != PlaceKind::Tavern || world.place(here).id == work || l.ledger.coins(crate::ledger::Account::Person(who)) < MEAL_PRICE {
            return None;
        }
        let jobs: Vec<PlaceId> = world.people.iter().map(|p| p.work).collect();
        let seller = crate::living::seller_of(world, &jobs, here).filter(|s| near.iter().any(|n| n.1 == *s));
        let food = admit::world_stock(world, &l.things, Stuff::Loaf, Holder::Person(who)) + admit::world_stock(world, &l.things, Stuff::Stew, Holder::Person(who));
        Some(InnView { seller, food })
    }

    /// Every legal thing the resident could say or do now. Silence is always among them.
    ///
    /// The sources run in the fixed order of [`SOURCES`]; each appends to the list, and a candidate's
    /// id is its place in it. Ranking and saying are not here: they are `resident_turn`'s.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn candidates(&mut self, who: PersonId, me: &Stand, stands: &[Stand], grid: &Grid, variants: bool, working: bool, cx: &mut Ctx) -> Vec<Candidate> {
        self.candidates_with(&rules::RULES, who, me, stands, grid, variants, working, cx)
    }

    /// [`Self::candidates`] with the rules to run after the built-in sources given (the tests feed their own list
    /// through the same `run_rules`).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn candidates_with(&mut self, rules: &[Rule], who: PersonId, me: &Stand, stands: &[Stand], grid: &Grid, variants: bool, working: bool, cx: &mut Ctx) -> Vec<Candidate> {
        let mut out = vec![Candidate { id: 0, kind: CandKind::Wait, target: SpeechTarget::SelfTalk, motive: Motive::Question, evidence: None, expected_cost: 0, urgency: 0, relevance: 0, plan: None, intent: Intent::Sincere, alt_of: None }];
        // Who stands within hearing, nearest first, awake residents and visitors alike.
        let sight = &Sight::in_town(cx.sim, stands);
        let mut near: Vec<(i32, PersonId)> = grid
            .column(me)
            .map(|i| &stands[i])
            .filter(|s| s.who != who && within(sight, me, s))
            .filter(|s| s.who.index() >= self.folk || !asleep(cx.sim, s.who))
            .map(|s| (gap(me, s), s.who))
            .collect();
        near.sort();
        self.chat.motives_mut().passing.remove(&who.0);
        let g = Gather { who, me: *me, near, working, variants };
        let observing = self.chat.motives().initiative.is_some();
        if let Some(l) = self.chat.motives_mut().observing(who) {
            l.source("wait", 0, out.len());
        }
        for (name, source) in SOURCES {
            let first = out.len();
            source(self, &g, cx, &mut out);
            if observing {
                if let Some(l) = self.chat.motives_mut().observing(who) {
                    l.source(name, first, out.len());
                }
            }
        }
        if rules.iter().any(|r| r.enabled) {
            let snapshot = rule_snapshot(&g, &out, cx);
            // A candidate refused at the cap of the list is dropped, deterministically; nothing wraps.
            let first = out.len();
            let refused = run_rules(rules, &snapshot.view(), &mut out);
            if let Some(l) = self.chat.motives_mut().observing(who) {
                l.source("rules", first, out.len());
                l.rules_refused = refused;
            }
        }
        out
    }

    fn src_keep_working(&mut self, g: &Gather, cx: &mut Ctx, out: &mut Vec<Candidate>) {
        if cx.sim.bodies()[g.who.index()].activity == Activity::Work {
            let keep = Candidate { kind: CandKind::KeepWorking, ..out[0].clone() };
            append(out, keep);
        }
    }

    /// A believed shortage at the workplace, for the one who cooks there; and hunger asking for food.
    fn src_needs(&mut self, g: &Gather, cx: &mut Ctx, out: &mut Vec<Candidate>) {
        let (who, near) = (g.who, &g.near);
        let now = cx.sim.now();
        let world = cx.sim.world();
        let living = self.living.as_ref();
        let work = world.person(who).work;
        // A believed shortage at the workplace, for the one who cooks there.
        if let Some(l) = living {
            let cook = world.place(work).kind == PlaceKind::Tavern && {
                let jobs: Vec<PlaceId> = world.people.iter().map(|p| p.work).collect();
                cook_of(world, &jobs, work) == Some(who)
            };
            if cook {
                if let Some(&(_, first)) = near.first() {
                    for (kind, lacking, key) in shortages(who, work, l, &cx.soc.minds, now) {
                        let Some(word) = concept_of(kind) else { continue };
                        // Whom to ask: the nearest not already asked, and answered, for the same lack. When
                        // everyone near has been, the need stands unmet and is recorded, not asked again.
                        // One believed to know the answer, and trusted to say, comes first.
                        let open = |o: PersonId| !self.chat.motives().blocked(who, o, kind, lacking, now);
                        let pick = near.iter().find(|&&(_, o)| open(o) && knows_and_trusted(&cx.soc.minds, who, o, kind)).or_else(|| near.iter().find(|&&(_, o)| open(o)));
                        let Some(&(_, to)) = pick else {
                            self.chat.motives_mut().note_unmet(who, first, kind, now);
                            continue;
                        };
                        // Evidence older than a day presses less.
                        let stale = cx.soc.minds.evidence_age(who, key, now).is_some_and(|a| a.since_held > GameTime::DAY);
                        append(
                            out,
                            Candidate {
                                id: 0,
                                kind: CandKind::ExpressNeed,
                                target: SpeechTarget::Person(to),
                                motive: Motive::Shortage(kind),
                                evidence: Some(key),
                                expected_cost: 5,
                                urgency: if stale { 40 } else { 70 },
                                relevance: 80,
                                plan: Some(need_plan(word, lacking)),
                               
                                intent: Intent::Sincere,
                                alt_of: None,
                            },
                        );
                    }
                }
            }
            // Hunger asks for food: to one believed to hold bread when any is near (packet 2S8). Each
            // person is asked once a day (docs/lingua.md 3S8e: wait a day, ask again), and one believed
            // to hold none is not asked; when no one is open the need stands unmet and is recorded.
            let hungry = l.hunger(who) >= HUNGRY;
            let loaves = |o: PersonId| believed(&cx.soc.minds, who, person_key(Stuff::Loaf, o), now);
            let open = |o: PersonId| !self.chat.motives().asked(who, o, Stuff::Loaf).is_some_and(|a| a.at.day() == now.day()) && loaves(o) != Some(0);
            let holder = near.iter().find(|&&(_, o)| open(o) && loaves(o).is_some_and(|n| n > 0)).or_else(|| near.iter().find(|&&(_, o)| open(o)));
            if hungry && holder.is_none() {
                if let Some(&(_, first)) = near.first() {
                    self.chat.motives_mut().note_unmet(who, first, Stuff::Loaf, now);
                }
            }
            if let (Some(&(_, to)), true) = (holder, hungry) {
                append(
                    out,
                    Candidate {
                        id: 0,
                        kind: CandKind::ExpressNeed,
                        target: SpeechTarget::Person(to),
                        motive: Motive::Hunger,
                        evidence: None,
                        expected_cost: 5,
                        urgency: l.hunger(who),
                        relevance: 80,
                        plan: Some(need_plan(Concept::Bread, 1)),
                       
                        intent: Intent::Sincere,
                        alt_of: None,
                    },
                );
            }
        }
    }

    /// A customer at the inn asks the one who sells there for bread (packet M7).
    fn src_customer(&mut self, g: &Gather, cx: &mut Ctx, out: &mut Vec<Candidate>) {
        if let Some(c) = self.inn_view(g.who, &g.me, &g.near, cx).as_ref().and_then(customer_candidate) {
            append(out, c);
        }
    }

    /// A need heard lately from someone liked, and the thing in hand.
    fn src_volunteer(&mut self, g: &Gather, cx: &mut Ctx, out: &mut Vec<Candidate>) {
        self.volunteer_candidates(g.who, cx, &mut |c| append(out, c));
    }

    fn src_greeting(&mut self, g: &Gather, cx: &mut Ctx, out: &mut Vec<Candidate>) {
        let (who, near) = (g.who, &g.near);
        let now = cx.sim.now();
        // Greet the person known and near, once a day for the pair; a pair that greeted yesterday
        // takes it for granted on about half the days (packet M5).
        let best = near
            .iter()
            .filter(|&&(_, o)| o.index() < self.folk && self.chat.motives().may_greet(who, o, now))
            .filter(|&&(_, o)| {
                let habit = self.chat.motives().greeted_yesterday(who, o, now);
                let (a, b) = (who.0.min(o.0), who.0.max(o.0));
                !habit || draw_below(self.seed, stream::TALK, u64::from(a), SALT ^ 0x4752 ^ u64::from(b) << 8, u64::from(now.day() as u32), 2) == 0
            })
            .map(|&(gap, o)| (cx.soc.minds.relation(who, o), gap, o))
            .filter(|(r, _, _)| r.familiarity >= 20 && r.liking >= 0)
            .max_by_key(|(r, gap, o)| (r.familiarity, std::cmp::Reverse(*gap), std::cmp::Reverse(o.0)));
        if let Some((r, _, o)) = best {
            append(
                out,
                Candidate {
                    id: 0,
                    kind: CandKind::Greet,
                    target: SpeechTarget::Person(o),
                    motive: Motive::Greeting,
                    evidence: None,
                    expected_cost: 12,
                    urgency: 30,
                    relevance: 40 + r.familiarity / 2,
                    plan: Some(Say::bare(Act::Greet).plan()),
                   
                    intent: Intent::Sincere,
                    alt_of: None,
                },
            );
        }
    }

    fn src_murmur(&mut self, g: &Gather, cx: &mut Ctx, out: &mut Vec<Candidate>) {
        let now = cx.sim.now();
        let mut said = Vec::new();
        self.murmur_candidates(g.who, &g.me, &g.near, g.working, cx, &mut |c| said.push(c));
        for c in said {
            if !self.chat.motives().small.held_back(g.who, &c, now) {
                append(out, c);
            }
        }
    }

    /// A deed the resident means to tell of or warn of, to one who stands near.
    fn src_news(&mut self, g: &Gather, cx: &mut Ctx, out: &mut Vec<Candidate>) {
        if let Some(c) = self.news_candidate(g.who, &g.near, cx) {
            append(out, c);
        }
    }

    /// The player's claims about themself: passed on as heard to a liked townsman, said back to
    /// the player as heard, and an open question to a player of whom nothing is held.
    fn src_player(&mut self, g: &Gather, cx: &mut Ctx, out: &mut Vec<Candidate>) {
        self.player_candidates(g.who, &g.near, g.working, cx, &mut |c| append(out, c));
    }

    /// With the decision heads on, the same need can be put to each of the nearest few people:
    /// whom to ask is then for the recipient head, not for the order of standing. Reads what the
    /// sources before it appended, so it comes last.
    fn src_variants(&mut self, g: &Gather, _cx: &mut Ctx, out: &mut Vec<Candidate>) {
        if g.variants {
            let first = g.near.first().map(|&(_, o)| o);
            let bases: Vec<Candidate> = out.iter().filter(|c| c.kind == CandKind::ExpressNeed && c.target == SpeechTarget::Person(first.unwrap_or(g.who))).cloned().collect();
            for b in bases {
                for &(_, o) in g.near.iter().skip(1).take(VARIANTS) {
                    append(out, Candidate { target: SpeechTarget::Person(o), alt_of: Some(b.id), ..b.clone() });
                }
            }
        }
    }

    /// Lines about the player, in `murmur_candidates`' third and fourth place.
    pub(super) fn player_candidates(&mut self, who: PersonId, near: &[(i32, PersonId)], working: bool, cx: &mut Ctx, push: &mut dyn FnMut(Candidate)) {
        use crate::player_facts::{self as pf, Pending};
        let now = cx.sim.now();
        let day = now.day() as u32;
        self.chat.facts_mut().clear_pending(who);
        let seed = cx.sim.world().params.seed;
        let mk = |kind: CandKind, o: PersonId, urgency: u8, relevance: u8, plan: SpeechPlan| Candidate {
            id: 0,
            kind,
            target: SpeechTarget::Person(o),
            motive: Motive::Question,
            evidence: None,
            expected_cost: 6,
            urgency,
            relevance,
            plan: Some(plan),
           
            // What a person said of themself is no state of the world: it is passed on as heard, not asserted.
            intent: Intent::Opinion,
            alt_of: None,
        };
        let name_of = |chat: &crate::speech::Chat, s: PersonId| match chat.given_name(who, s) {
            Some(n) => Arg::Name(n.to_string()),
            None => Arg::Thing { concept: Concept::Stranger, det: Det::The, referent: None },
        };
        // Passed on: to a townsman who is near and liked, what it holds of a visitor and he does not.
        let audience: Vec<PersonId> = near
            .iter()
            .filter(|&&(_, o)| o.index() < self.folk)
            .filter(|&&(_, o)| {
                let r = cx.soc.minds.relation(who, o);
                r.liking >= 10 || (r.familiarity >= 30 && r.liking >= 0)
            })
            .map(|&(_, o)| o)
            .collect();
        for subject in self.chat.facts().subjects(who) {
            let who_is = name_of(&self.chat, subject);
            for &o in &audience {
                if o == subject {
                    continue;
                }
                let Some(index) = self.chat.facts().to_pass(who, o, subject, now) else { continue };
                let fact = &self.chat.facts().of(who, subject)[index];
                if self.fact_hushed(who, subject, fact.acquired, cx) {
                    continue;
                }
                let said = fact.said.clone();
                let Some(p) = pf::heard_plan(&said, &who_is, false) else { continue };
                // What the listener cannot follow, it is not told.
                if !self.follows(who, o, &p, cx) {
                    continue;
                }
                self.chat.facts_mut().set_pending(who, Pending::Gossip { to: o, subject, index, plan: p.clone() });
                push(mk(CandKind::Tell, o, 35, 55, p));
                break;
            }
        }
        // Said back, and asked: to a visitor near.
        let folk = self.folk;
        for &(_, o) in near.iter().filter(|&&(_, o)| o.index() >= folk) {
            if let Some(index) = self.chat.facts().to_voice(who, o) {
                let said = self.chat.facts().of(who, o)[index].said.clone();
                if let Some(p) = pf::heard_plan(&said, &Arg::Addressee, true).filter(|p| self.follows(who, o, p, cx)) {
                    self.chat.facts_mut().set_pending(who, Pending::Voice { subject: o, index, plan: p.clone() });
                    push(mk(CandKind::Tell, o, 45, 70, p));
                }
            } else if !working && self.chat.facts().may_ask(who, o, day) {
                let kind = if draw_below(seed, stream::TALK, u64::from(who.0), SALT ^ 0x4F50, u64::from(day), 2) == 0 { pf::Kind::Trade } else { pf::Kind::Origin };
                if let Some(p) = pf::question_plan(kind) {
                    self.chat.facts_mut().set_pending(who, Pending::Ask { subject: o, kind, plan: p.clone() });
                    push(mk(CandKind::AskMissing, o, 40, 65, p));
                }
            }
        }
    }

    /// Lines the resident heard lately that ask for a thing it holds, from someone it likes.
    pub(super) fn volunteer_candidates(&mut self, who: PersonId, cx: &mut Ctx, push: &mut dyn FnMut(Candidate)) {
        let now = cx.sim.now();
        // The log is in time order: read it from the newest back, as far as lines are recent.
        let mut heard: Vec<(u64, PersonId, String)> = self
            .chat
            .heard_log()
            .iter()
            .rev()
            .take_while(|h| now.since(h.at) <= HEARD_FOR)
            .filter(|h| h.listener == who && !h.perceived_surface.contains("...") && h.perceived_address != PerceivedAddress::ToMe)
            .filter_map(|h| match h.perceived_speaker {
                PerceivedSpeaker::Known(p) if p != who => Some((h.speech.0, p, h.perceived_surface.clone())),
                _ => None,
            })
            .collect();
        heard.reverse();
        for (id, from, text) in heard {
            if self.chat.motives().volunteered.contains_key(&(who.0, id)) {
                continue;
            }
            let rel = cx.soc.minds.relation(who, from);
            if rel.liking < 10 && rel.familiarity < 30 {
                continue;
            }
            let Some((concept, true)) = self.news_plans.about(&text) else { continue };
            for &kind in kinds_for(concept) {
                // The resident sees what it carries.
                let n = self.living.as_ref().map_or(0, |l| admit::world_stock(cx.sim.world(), &l.things, kind, Holder::Person(who)));
                let key = person_key(kind, who);
                cx.soc.minds.observe_state(who, key, n, now, now, Stability::Mutable);
                cx.soc.minds.resolve_reports(who, key, now);
                let Some(have) = believed(&cx.soc.minds, who, key, now).filter(|&v| v > 0) else { continue };
                let Some(word) = concept_of(kind) else { continue };
                self.chat.motives_mut().volunteered.insert((who.0, id), ());
                push(Candidate {
                    id: 0,
                    kind: CandKind::Volunteer,
                    target: SpeechTarget::Person(from),
                    motive: Motive::HeardNeed,
                    evidence: Some(key),
                    expected_cost: 5,
                    urgency: 60,
                    relevance: 90,
                    plan: Some(have_plan(word, have as u32)),
                    intent: Intent::Sincere,
                    alt_of: None,
                });
                break;
            }
        }
    }
}

/// The thing a line is about, by the first of its readings, and whether the line asks for it. Ask `Wordings::about`,
/// which keeps the answer.
pub(super) fn about(text: &str) -> Option<(Concept, bool)> {
    let a = crate::speech::default_tongue().analyze(text, &LanguageContext::everything());
    let r = a.readings.first().filter(|r| r.confidence >= 50)?;
    let c = r.utt.content.as_ref()?;
    let Arg::Thing { concept, .. } = &c.thing else { return None };
    let asks = match r.utt.act {
        Act::Request => true,
        Act::Assert => matches!(c.pred, Concept::Need | Concept::Want) && c.agent == Arg::Speaker,
        _ => false,
    };
    Some((*concept, asks))
}
