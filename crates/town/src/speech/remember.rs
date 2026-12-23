//! What the chat remembers: witnesses, work, sales, talk, sights, gifts and the days.
//! Split out of `speech.rs` (card A11); the code is unchanged.

use super::*;

impl Chat {
    /// The moment of the game as a memory notes it.
    pub(super) fn memory_when(now: GameTime) -> crate::memory::When {
        crate::memory::When { day: now.day() as u32, minute: (now.second_of_day() / 60) as u16 }
    }

    pub(crate) fn remember_witnesses(&mut self, deed: &world::Deed, witnesses: &know::Witnessed, now: GameTime, world: &world::World) {
        use crate::memory::{Ev, Profile};
        use world::About;
        let Some(event) = witnesses.event.filter(|_| self.organic.memory) else { return };
        let when = Self::memory_when(now);
        let profile = |who: PersonId| world.people.get(who.index()).map_or_else(Profile::plain, Profile::of);
        if let Some(gist) = deed.gist() {
            for (who, how) in [(gist.doer(), Ev::Did), (gist.done_to(), Ev::Got)] {
                if let Some(who) = who {
                    self.memory.note_deed(who, event, when, &profile(who), how, deed.message.clone());
                }
            }
        }
        for (&who, seen) in witnesses.seen.iter().zip(&witnesses.took) {
            self.memory.note_deed(who, event, when, &profile(who), Ev::Saw, seen.message().clone());
        }
    }

    /// What the two who talk owe each other, for the answers (`speech/obligations.rs` reads the records).
    pub(super) fn debts_between(&self, me: PersonId, other: PersonId, now: GameTime, living: Option<&Living>) -> Vec<crate::answers::families::Debt> {
        use crate::answers::families::{Debt, DebtKind, DebtState};
        use obligations::{OwedKind, OwedState};
        let mut debts: Vec<Debt> = self.between(me, other, now, living).into_iter().filter_map(|owed| Some(Debt {
            kind: match owed.kind { OwedKind::Return => DebtKind::Loan, OwedKind::Goods | OwedKind::Coins => DebtKind::Promise },
            what: owed.what,
            by: owed.by,
            to: owed.to,
            due_day: owed.due_day,
            state: match owed.state {
                OwedState::Open => DebtState::Open,
                OwedState::Due => DebtState::Due,
                OwedState::Overdue => DebtState::Overdue,
                OwedState::Kept => DebtState::Kept,
                // Settled and taken off the books: nothing is owed any more.
                OwedState::Broken => return None,
            },
        })).collect();
        // With `norms`, the open duties of a promise to give or bring a thing are owed as well; one with no thing to name, or
        // one the old records hold already, is left out (the answers read `tr.duties` for the rest).
        if self.norms_on() {
            let today = now.day() as u32;
            for d in self.duties.between(me, other) {
                let Some(lingua::mcl::Node::Ev { concept, roles, .. }) = d.content.nodes.first() else { continue };
                if !matches!(lingua::mcl::legend::name_of(*concept), "Give" | "Bring") || d.condition.is_some() {
                    continue;
                }
                let thing = roles.iter().find(|(r, _)| *r == lingua::mcl::Role::Theme)
                    .and_then(|(_, id)| d.content.nodes.get(usize::from(id.0)));
                let Some(lingua::mcl::Node::En(lingua::mcl::Ent::Desc { concept: what, .. })) = thing else { continue };
                if lingua::concepts::from_mcl(*what).is_none() {
                    continue;
                }
                let debt = Debt {
                    kind: DebtKind::Promise,
                    what: Some(*what),
                    by: d.debtor,
                    to: d.creditor,
                    due_day: d.due_day.unwrap_or(today),
                    state: if d.due_day.is_some_and(|due| due <= today) { DebtState::Due } else { DebtState::Open },
                };
                if !debts.iter().any(|x| x.kind == debt.kind && x.what == debt.what && x.by == debt.by && x.to == debt.to) {
                    debts.push(debt);
                }
            }
        }
        debts
    }

    /// What residents did with their own hands in the day's pass: what they made, the wood they cut, what they ate.
    /// The town's books hold such rows for everybody; a resident remembers only its own.
    pub(crate) fn remember_work(&mut self, rows: &[crate::ledger::Entry], now: GameTime, world: &world::World) {
        use crate::ledger::Entry;
        use world::things::Kind;
        if !self.organic.memory {
            return;
        }
        let mut sums: std::collections::BTreeMap<(PersonId, &'static str, Kind), u16> = std::collections::BTreeMap::new();
        let mut add = |who: PersonId, verb: &'static str, kind: Kind, qty: u16| {
            let n = sums.entry((who, verb, kind)).or_default();
            *n = n.saturating_add(qty);
        };
        for row in rows {
            match row {
                Entry::Made { by, outputs, .. } => outputs.iter().for_each(|&(kind, qty)| add(*by, "Make", kind, qty)),
                Entry::Felled { by, wood, .. } => add(*by, "Cut", Kind::Wood, *wood),
                Entry::Eaten { by, kind, qty } => add(*by, "Eat", *kind, *qty),
                _ => {}
            }
        }
        let when = Self::memory_when(now);
        for ((who, verb, kind), qty) in sums {
            let (Some(person), Some(item)) = (world.people.get(who.index()), reply::concept_of(kind)) else { continue };
            let name = lingua::mcl::legend::name_of(item.mcl());
            self.memory.note_work(who, verb, name, qty, when, &crate::memory::Profile::of(person));
        }
    }

    /// A sale into the memory of both sides (a visitor has the plain profile).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn remember_sale(&mut self, seller: PersonId, buyer: PersonId, item: &str, qty: u16, coins: u32, now: GameTime, world: &world::World) {
        let when = Self::memory_when(now);
        for (holder, other, sold) in [(seller, buyer, true), (buyer, seller, false)] {
            let profile = world.people.get(holder.index()).map_or_else(crate::memory::Profile::plain, crate::memory::Profile::of);
            if let Some(m) = crate::memory::trade(holder, other, sold, item, qty, coins, when, &profile) {
                self.memory.note(holder, m);
            }
        }
    }

    /// A line answered: the resident's talk with the speaker, and the line it heard as the reader made a message of it.
    pub(super) fn remember_talk(&mut self, p: &Pending, now: GameTime, world: &world::World) -> [Option<u64>; 2] {
        let Some(person) = world.people.get(p.me.index()) else { return [None; 2] };
        let profile = crate::memory::Profile::of(person);
        let when = Self::memory_when(now);
        let heard = p.heard.readings.first().filter(|_| p.understood).map(|r| self.language.heard(r).0);
        let topic = heard.as_ref().and_then(crate::memory::topic_of);
        if let Some(m) = crate::memory::talk(p.me, p.speaker, topic, when, &profile) {
            self.memory.note(p.me, m);
        }
        // A question about the memory is not itself something to be remembered and asked about again.
        let earlier = p.before.question.as_deref().and_then(|(a, _)| a.readings.first())
            .map(|r| self.language.heard(r).0);
        let mut questions = [None; 2];
        // A reading `bind_fragment` completed from a bare answer is what the resident understood, not what was heard: it is
        // the resident's own question with the answer filled in, so it is never stored as a heard line.
        let heard = heard.filter(|_| !p.reconstructed);
        for (i, message) in [earlier, heard].into_iter().enumerate() {
            let Some(message) = message.filter(|m| p.report == Report::None &&
                !crate::answers::recall::asks(world, p.me, p.speaker, m) && p.dialogue != reply::Dialogue::UnresolvedRecall)
                else { continue };
            let clarity = self.engagement_of(p.me, p.speaker).unwrap_or(100);
            if let Some(m) = crate::memory::heard(p.me, p.speaker, &message, clarity, when, &profile) {
                questions[i] = matches!(m.msg.act, lingua::mcl::Act::AskIf | lingua::mcl::Act::AskWh | lingua::mcl::Act::Request).then_some(m.fp);
                // The line now heard, not the earlier question owed an answer.
                if i == 1 {
                    let (fp, told) = (m.fp, matches!(m.msg.act, lingua::mcl::Act::Assert | lingua::mcl::Act::Promise));
                    if let Some(c) = self.convs.iter_mut().find(|c| c.id == p.conv && !c.closed) {
                        c.last_heard = Some((p.me, fp));
                        if told {
                            c.last_told = Some((p.me, fp));
                        }
                    }
                }
                self.memory.note(p.me, m);
            }
        }
        questions
    }

    /// Each awake resident notes everyone else in sight, once a game minute: in the same place, or both outdoors within
    /// the resident's sight. A record is one per person, place and day; `n` counts arrivals into sight.
    pub(super) fn remember_sights(&mut self, now: GameTime, gm: &GroundMut) {
        if !self.memory.begin_pass(now.0 / 60) {
            return;
        }
        self.impressions.expire(now);
        let world = gm.sim.world();
        let bodies = gm.sim.bodies();
        let when = Self::memory_when(now);
        for a in gm.stands.iter().filter(|s| s.who.index() < bodies.len()) {
            if bodies[a.who.index()].activity == world::Activity::Sleep {
                continue;
            }
            let Some(person) = world.people.get(a.who.index()) else { continue };
            let profile = crate::memory::Profile::of(person);
            for b in gm.stands.iter().filter(|b| b.who != a.who) {
                let distance = (a.tile.x - b.tile.x).abs().max((a.tile.y - b.tile.y).abs());
                let near = match (a.place, b.place) {
                    (Some(x), Some(y)) => x == y,
                    (None, None) => distance <= i32::from(profile.sight_tiles),
                    _ => false,
                };
                if !near {
                    continue;
                }
                let arrival = self.memory.saw(a.who, b.who);
                if let Some(m) = crate::memory::sight(a.who, b.who, b.place, distance, arrival, when, &profile) {
                    self.memory.note(a.who, m);
                }
            }
        }
        self.memory.end_pass();
    }

    /// A gift: the receiver, a resident, reads it by its own view of the giver: warmth by taste, or
    /// suspicion when the giver may want something. The effects are applied at the next look.
    pub(super) fn read_gift(&mut self, receiver: PersonId, giver: PersonId, kind: world::things::Kind, qty: u32, thing: ThingId, gm: &GroundMut) {
        use overmind::{kind_of, GiftContext, TasteKind};
        if !self.tastes.enabled() || receiver.index() >= gm.sim.bodies().len() {
            return;
        }
        let now = gm.sim.now();
        let role = gm.sim.world().person(receiver).work.0;
        let rel = gm.soc.minds.relation(receiver, giver);
        let mut relation = overmind::affect::Relation::stranger();
        relation.trust = kernel::Fx(i32::from(rel.trust) * 65536 / 100);
        relation.liking = kernel::Fx(i32::from(rel.liking) * 65536 / 100);
        let ctx = GiftContext {
            event: u64::from(thing.0) << 32 | self.next_id,
            day: now.day() as u32,
            relation,
            pending_request: self.motives.open_request(giver, receiver, now),
            recent_refusal: self.motives.recent_refusal(giver, receiver, now),
            size: qty.min(255) as u8,
            usual: 3,
        };
        // A thing with no taste of its own is read against a kind the receiver has no feeling for.
        let taste = reply::item_of(kind).and_then(kind_of).unwrap_or_else(|| {
            const ALL: [TasteKind; 8] = [TasteKind::Sweets, TasteKind::Ale, TasteKind::Bread, TasteKind::Meat, TasteKind::Tonic, TasteKind::Flowers, TasteKind::Gossip, TasteKind::Praise];
            ALL.into_iter().find(|&k| self.tastes.valence(receiver, role, k) == 0).unwrap_or(TasteKind::Praise)
        });
        let a = self.tastes.receive_gift(receiver, role, taste, &ctx);
        let pct = |f: kernel::Fx| (i64::from(f.0) * 100 / 65536) as i32;
        let (liking, suspicion) = (pct(a.liking_delta), pct(a.suspicion_delta));
        if liking != 0 || suspicion != 0 {
            self.motives.note_gift(receiver, giver, liking, suspicion, now);
        }
    }

    /// Loans and promises whose day has passed are settled.
    pub(super) fn settle_days(&mut self, now: GameTime, gm: &mut GroundMut) {
        let today = now.day() as u32;
        for l in std::mem::take(&mut self.loans) {
            if l.due_day >= today {
                self.loans.push(l);
                continue;
            }
            let thing = gm.living.as_deref().and_then(|v| v.things.get(l.thing));
            let back = thing.is_some_and(|t| t.at == At::Held(l.lender));
            if back {
                self.counters.loans_returned += 1;
            } else {
                self.counters.loans_overdue += 1;
            }
            if self.mode == SpeechMode::Organic {
                self.motives.note_kept(l.lender, l.borrower, back);
                self.appraise_outcome(l.lender, l.borrower, Some(l.item), back, now, gm);
            }
            // The lender sees whether the thing came back: that is theirs to learn from.
            if let (Some(m), Some(d)) = (gm.minds.as_deref_mut(), l.decision) {
                let value = if back { kernel::Fx::ONE } else { -kernel::Fx::ONE };
                let id = crate::minds::outcome_id(crate::minds::LOAN_RESULT | u64::from(l.thing.0) << 8, l.lender, l.borrower, l.due_day);
                m.observe(l.lender, d, id, value, today);
            }
        }
        for p in std::mem::take(&mut self.promised) {
            if p.due_day >= today {
                self.promised.push(p);
                continue;
            }
            let kept = p.fulfilled(gm.living.as_deref());
            if kept {
                self.counters.promises_kept += 1;
            } else {
                self.counters.promises_broken += 1;
            }
            // The promise leaves the list now; the one it was made to keeps how it ended, once, as an episode of their own.
            if self.organic.memory {
                self.retain_outcome(&p, kept, gm.sim.world());
            }
            if self.mode == SpeechMode::Organic {
                self.motives.note_kept(p.me, p.speaker, kept);
                self.appraise_outcome(p.me, p.speaker, p.specific(), kept, now, gm);
            }
            // Only the one the goods were promised to sees whether they came.
            if let (Some(m), Some(d)) = (gm.minds.as_deref_mut(), p.decision) {
                let value = if kept { kernel::Fx::ONE } else { -kernel::Fx::ONE };
                let id = crate::minds::outcome_id(crate::minds::PROMISE_RESULT, p.me, p.speaker, p.due_day);
                m.observe(p.me, d, id, value, today);
            }
        }
    }
}

impl Chat {
    /// A promise made to `p.me` is settled and is about to leave `promised`: if `p.me` holds nothing that explains how it
    /// ended, the outcome is kept as one record keyed by the promise (`memory::outcome`). A handover `p.me` already holds a
    /// record of from the speaker, of a thing the promise accepts, explains a kept promise, so nothing is added; a broken
    /// one leaves nothing to hold, so it is kept. Nothing is inferred (no quantity), no trust is touched and no debt is
    /// made again: only the memory of the one promised changes.
    pub(super) fn retain_outcome(&mut self, p: &Promised, kept: bool, world: &world::World) {
        use crate::memory::{Ev, Kind};
        use lingua::mcl::{Ent, Node};
        let Some(person) = world.people.get(p.me.index()) else { return };
        let explained = kept && self.memory.of(p.me).iter().any(|m| {
            m.ev == Ev::Got && matches!(m.kind, Kind::Trade | Kind::Deed)
                && m.msg.nodes.iter().any(|n| matches!(n, Node::En(Ent::Person(x)) if *x == p.speaker.0))
                && m.msg.nodes.iter().any(|n| matches!(n, Node::En(Ent::Desc { concept, .. }) if p.accepts(*concept)))
        });
        if explained {
            return;
        }
        let profile = crate::memory::Profile::of(person);
        if let Some(m) = crate::memory::outcome(p.me, p.speaker, p.id, p.item, p.due_day, kept, &profile) {
            self.memory.note_outcome(p.me, m);
        }
    }
}
