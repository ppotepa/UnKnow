//! Reserving and settling the deed of a reply: the receipt kept for it, the check that it may be done, the doing of it
//! (`apply`), and the reports of the game on a deed it was handed (`settle_terms`, `settle_meat`). Split out of
//! `Chat::speak` (card D06); the order of the effects is the one `speak` had.

use super::*;

/// What settling a deal confirmed in the trade window came to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Settled {
    /// The outcome on the one receipt of the deal.
    pub outcome: DeedOutcome,
    /// False when the deal had been settled already: nothing was done this time.
    pub fresh: bool,
    /// The thing that changed hands, if any.
    pub sold: Option<ThingId>,
}

impl Chat {
    /// The game reports whether the terms of a request (`Deed::TakeUp`, `Deed::Accept`) were written. Only a `Queued`
    /// receipt of one of those deeds changes, once; any other id or deed changes nothing and returns false.
    pub(crate) fn settle_terms(&mut self, id: OrderId, written: bool) -> bool {
        let Some(record) = self.receipts.get_mut(&id)
            .filter(|r| r.outcome == DeedOutcome::Queued && matches!(r.deed, Deed::TakeUp { .. } | Deed::Accept { .. })) else { return false };
        let outcome = if written { DeedOutcome::Applied } else { DeedOutcome::Rejected };
        record.outcome = outcome;
        let settled = record.clone();
        if !written {
            self.turns.undone(PersonId(id.1), PersonId(id.2), id.0, crate::turns::Undone::Terms);
        }
        if let Some(lab) = &mut self.lab {
            let mut found = false;
            for t in lab.deeds.iter_mut().filter(|t| (t.trigger, t.actor.0, t.addressee.0) == id && t.outcome == DeedOutcome::Queued) {
                t.outcome = outcome;
                found = true;
            }
            // The trace was read before the consumer reported: the settlement is an entry of its own.
            if !found {
                lab.deeds.push(settled);
            }
        }
        true
    }

    /// The game reports what became of a queued gift of meat. Only a `Queued` receipt of a `TakeMeat` changes, once;
    /// a second report, or a report of a line never queued, changes nothing and returns false.
    pub(crate) fn settle_meat(&mut self, id: OrderId, result: Result<(), MeatRefusal>) -> bool {
        let Some(record) = self.receipts.get_mut(&id)
            .filter(|r| r.outcome == DeedOutcome::Queued && matches!(r.deed, Deed::TakeMeat)) else { return false };
        let outcome = if result.is_ok() { DeedOutcome::Applied } else { DeedOutcome::Rejected };
        record.outcome = outcome;
        record.why = result.err();
        let why = record.why;
        let settled = record.clone();
        if outcome == DeedOutcome::Rejected {
            // The resident agreed and thanked; it now says that it did not work (the actor of a gift is the one who takes it).
            self.turns.undone(PersonId(id.1), PersonId(id.2), id.0, crate::turns::Undone::Meat);
        }
        if let Some(lab) = &mut self.lab {
            let mut found = false;
            for t in lab.deeds.iter_mut().filter(|t| (t.trigger, t.actor.0, t.addressee.0) == id && t.outcome == DeedOutcome::Queued) {
                t.outcome = outcome;
                t.why = why;
                found = true;
            }
            if !found {
                lab.deeds.push(settled);
            }
        }
        true
    }

    /// One selected operation per addressed line. A second delivery cannot spend it again: the deed of the turn gets a
    /// receipt, `Suppressed` until it is decided, and a line that already holds one gets none (outer `None`: nothing is said).
    /// The inner `Option` is the receipt kept, if the turn has a deed.
    pub(super) fn reserve_deed(&mut self, p: &Pending, turn: &reply::Turn, key: OrderId) -> Option<Option<OrderId>> {
        let mut receipt = None;
        if let Some(deed) = turn.deed() {
            let std::collections::btree_map::Entry::Vacant(slot) = self.receipts.entry(key) else { return None };
            slot.insert(DeedTrace { trigger: p.because, actor: p.me, addressee: p.speaker,
                deed: deed.clone(), outcome: DeedOutcome::Suppressed, why: None, understood: None });
            receipt = Some(key);
        }
        Some(receipt)
    }

    /// Checks that the deed may be done now (a sale needs stock, funds and consent), does it, and records the outcome on
    /// the receipt. A deed that is not done turns the reply into an apology. Gives the thing that changed hands, if any.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn settle_deed(&mut self, p: &Pending, d: &Deed, key: OrderId, now: GameTime, gm: &mut GroundMut, plan: &mut SpeechPlan, parts: &mut Vec<reply::ReplyPart>, main: usize) -> Option<ThingId> {
        let mut sold = None;
        let authorized = match d {
            Deed::Gift { thing, qty } => {
                p.understood && p.me != p.speaker && *qty > 0 &&
                reply::in_stock(&gm.ground(), p.me, *thing, *qty) &&
                // The line must ask this listener, for the speaker, in its own voice: what another asked, told here, gives nothing.
                p.heard.readings.first().is_some_and(|r| r.utt.act == Act::Request &&
                    r.utt.content.as_ref().is_some_and(|c| !c.neg && c.link.is_none() && c.source == Arg::None &&
                        c.pred == Concept::Bring && c.patient == Arg::Speaker))
            }
            Deed::Sell { thing, qty, coins } => {
                // The price that stands is this pair's, for this lot: one said to another, or none still open, sells nothing.
                let standing = self.convs.iter().find(|c| c.id == p.conv).is_some_and(|c|
                    c.open.iter().chain(c.quote.iter()).any(|q| q.me == p.me && q.asker == p.speaker && q.thing == *thing));
                let (stock, funds) = Self::sale_ground(gm, p.me, p.speaker, *thing, *qty, *coins, standing);
                let consent = p.understood && p.me != p.speaker && p.heard.readings.first().is_some_and(|r| {
                    let c = r.utt.content.as_ref();
                    if c.is_some_and(|c| c.neg || c.link.is_some()) { return false; }
                    match r.utt.act {
                        Act::Accept => true,
                        Act::Promise => c.is_some_and(|c| c.agent == Arg::Speaker &&
                            (c.pred == Concept::Take || c.pred == Concept::Give && c.coins == Some(*coins))),
                        Act::Propose => c.is_some_and(|c| c.pred == Concept::Pay && c.coins == Some(*coins)),
                        _ => false,
                    }
                });
                sale_contract(stock, funds, consent)
            }
            _ => true,
        };
        let applied = authorized && self.apply(d, p.me, p.speaker, key, gm);
        self.record_outcome(key, d, applied);
        if applied {
            if let Deed::Sell { thing, .. } | Deed::Gift { thing, .. } = d {
                sold = Some(*thing);
            }
            // A promise binds: the line the speaker said becomes a duty (`norms.rs`).
            if matches!(d, Deed::Promise { .. }) && self.norms_on() {
                let said = p.heard.readings.first().filter(|_| p.understood).map(|r| self.language.heard(r).0);
                if let Some(said) = said {
                    self.duties.promised(p.speaker, p.me, &said, now);
                }
            }
        } else {
            *plan = Say::bare(Act::Apologize).register(plan.register).certainty(plan.certainty).plan();
            *parts = vec![reply::ReplyPart::main(apology(plan, parts.get(main).map(|part| &part.said)))];
        }
        sold
    }

    /// The outcome of a deed on its receipt. A gift of meat is only queued here: the game settles it (`Chat::settle_meat`).
    fn record_outcome(&mut self, key: OrderId, d: &Deed, applied: bool) {
        if let Some(record) = self.receipts.get_mut(&key) {
            record.outcome = match (applied, d) {
                (false, _) => DeedOutcome::Rejected,
                (true, Deed::TakeMeat | Deed::TakeUp { .. } | Deed::Accept { .. }) => DeedOutcome::Queued,
                (true, _) => DeedOutcome::Applied,
            };
        }
    }

    /// A sale the buyer confirmed outside the chat, in the trade window ("Confirm"): it settles through the same checks and
    /// the same `apply` as a sale said in a line, under one receipt for `key`. Stock and funds are checked as for a line;
    /// the consent is the confirmation itself, and no quote of a talk need stand. A second confirmation of the same `key`
    /// does nothing and gives the receipt of the first (`fresh` false). Only a sale can be settled here.
    pub(crate) fn settle_confirmed(&mut self, d: &Deed, key: OrderId, gm: &mut GroundMut) -> Settled {
        let (me, buyer) = (PersonId(key.1), PersonId(key.2));
        // Nobody sells to themselves.
        if me == buyer {
            return Settled { outcome: DeedOutcome::Rejected, fresh: false, sold: None };
        }
        // The price that stands is this pair's, for this lot, at this quantity and sum, as in `settle_deed`: one withdrawn,
        // changed, said to another or never said sells nothing.
        let ci = self.conv_of(me, buyer);
        let standing = match d {
            Deed::Sell { thing, qty, coins } => ci.is_some_and(|i| {
                let c = &self.convs[i];
                c.open.iter().chain(c.quote.iter()).any(|q| q.me == me && q.asker == buyer && q.thing == *thing && q.qty == *qty && q.coins == *coins)
            }),
            _ => false,
        };
        let std::collections::btree_map::Entry::Vacant(slot) = self.receipts.entry(key) else {
            let outcome = self.receipts.get(&key).map_or(DeedOutcome::Rejected, |r| r.outcome);
            return Settled { outcome, fresh: false, sold: None };
        };
        slot.insert(DeedTrace { trigger: key.0, actor: me, addressee: buyer, deed: d.clone(), outcome: DeedOutcome::Suppressed, why: None, understood: None });
        let authorized = match d {
            Deed::Sell { thing, qty, coins } => {
                let (stock, funds) = Self::sale_ground(gm, me, buyer, *thing, *qty, *coins, standing);
                sale_contract(stock, funds, true)
            }
            _ => false,
        };
        let applied = authorized && self.apply(d, me, buyer, key, gm);
        self.record_outcome(key, d, applied);
        let sold = match d {
            Deed::Sell { thing, .. } if applied => Some(*thing),
            _ => None,
        };
        // The offer is taken: it is no longer open, so a later "yes" or another confirmation cannot sell the lot again.
        if let (Some(thing), Some(i)) = (sold, ci) {
            let conv = &mut self.convs[i];
            conv.open.retain(|o| o.thing != thing);
            conv.quote = conv.open.last().copied();
        }
        Settled { outcome: self.receipts.get(&key).map_or(DeedOutcome::Rejected, |r| r.outcome), fresh: true, sold }
    }

    /// Whether the lot is in stock and whether the buyer holds the coins; `standing` says the price of the lot stands.
    fn sale_ground(gm: &GroundMut, me: PersonId, buyer: PersonId, thing: ThingId, qty: u16, coins: u32, standing: bool) -> (bool, Option<bool>) {
        let stock = standing && reply::sale_stands(&gm.ground(), me, thing, qty);
        let funds = gm.living.as_deref().map(|l| l.ledger.coins(crate::ledger::Account::Person(buyer)) >= coins);
        (stock, funds)
    }

    /// Does a reply's deed, through the ledger or the handling rules.
    fn apply(&mut self, d: &Deed, me: PersonId, asker: PersonId, key: OrderId, gm: &mut GroundMut) -> bool {
        match d {
            Deed::Leave => true,
            // Queued only: the game moves the meat and reports through `Life::settle_meat_gift`, which turns the
            // receipt (`DeedOutcome::Queued`) into Applied or Rejected.
            Deed::TakeMeat => {
                self.meat.push(MeatOrder { id: key, giver: asker, taker: me });
                true
            }
            Deed::TakeUp { .. } | Deed::Accept { .. } => {
                self.taken_up.push((key, asker, me, d.clone()));
                true
            }
            // The resident gave its name back to one who told theirs: familiarity grows by 10, once for the name.
            Deed::Named => {
                self.note_bond(me, asker, 10, 0, 0);
                true
            }
            Deed::Support(pr) => {
                self.supports.push((pr.0, me));
                self.counters.supports += 1;
                true
            }
            Deed::Gift { thing, qty } => {
                let Some(l) = gm.living.as_deref_mut() else { return false };
                let Some(t) = l.things.get(*thing) else { return false };
                if t.owner != world::things::Owner::Person(me) { return false; }
                let kind = t.kind;
                let Ok(moved) = l.ledger.gift(gm.sim.world(), &mut l.things, *thing, *qty, me, asker) else { return false };
                if self.mode == SpeechMode::Organic {
                    if let Some(concept) = reply::concept_of(kind) {
                        for who in [asker, me] {
                            self.perceive(who, concept, false, &gm.ground());
                            // A name made or given for exactly this thing is grounded by being handed it.
                            self.meet_referent(who, thing.0, concept, false);
                        }
                    }
                    self.read_gift(asker, me, kind, u32::from(*qty), moved, gm);
                }
                true
            }
            Deed::Sell { thing, qty, coins } => {
                // A count the first lot cannot meet is met from the seller's other lots for sale.
                let parts = reply::sale_plan(&gm.ground(), me, *thing, *qty, *coins);
                let Some(l) = gm.living.as_deref_mut() else { return false };
                let kind = l.things.get(*thing).map(|t| t.kind);
                let place_goods = l.things.get(*thing).is_some_and(|t| matches!(t.owner, world::things::Owner::Place(_)));
                let mut ok = !parts.is_empty();
                for &(lot, n, c) in &parts {
                    let lot_ok = if l.things.get(lot).is_some_and(|t| matches!(t.owner, world::things::Owner::Place(_))) {
                        reply::sell_from_place(l, gm.sim.world(), &gm.stands, lot, n, me, asker, c, self.next_id as u32)
                    } else {
                        let seller = reply::seller_of_stock(l, lot, me);
                        l.ledger.sell(gm.sim.world(), &mut l.things, lot, n, seller, asker, c, self.next_id as u32).is_ok()
                    };
                    ok &= lot_ok;
                }
                self.counters.sales += ok as u32;
                if ok && self.organic.memory {
                    let item = kind.and_then(reply::concept_of).map_or("Thing".to_string(), |c| format!("{c:?}"));
                    self.remember_sale(me, asker, &item, *qty, *coins, gm.sim.now(), gm.sim.world());
                }
                if ok && self.mode == SpeechMode::Organic {
                    self.note_trade_words([asker, me], true, gm.sim.now());
                }
                if let (true, true, Some(kind)) = (ok, self.mode == SpeechMode::Organic, kind) {
                    self.motives.note_sold(asker, me, kind, u32::from(*qty), *coins, !place_goods, gm.sim.now());
                    if let Some(concept) = reply::concept_of(kind) {
                        // both sides saw the item change hands
                        for who in [asker, me] {
                            self.perceive(who, concept, *coins > 0, &gm.ground());
                            // The deal settles the name of exactly this thing (`Repertoire::meet`).
                            self.meet_referent(who, thing.0, concept, *coins > 0);
                        }
                    }
                }
                ok
            }
            Deed::Lend { thing, until_day } => {
                let others: Vec<Stand> = gm.stands.iter().filter(|s| s.who != me).copied().collect();
                let mine = gm.stands.iter().find(|s| s.who == me).copied();
                let (Some(mine), Some(l)) = (mine, gm.living.as_deref_mut()) else { return false };
                let Some(item) = l.things.get(*thing).map(|t| crate::concepts::mcl_of_thing(t.kind)) else { return false };
                let ok = handle::act(gm.sim.world(), &mut l.things, &mine, &others, &handle::Deed::Give(*thing, asker)).is_ok();
                if ok {
                    let today = gm.sim.now().day() as u32;
                    let decision = gm.minds.as_deref_mut().and_then(|m| m.predict(me, crate::intent::Kind::Offer, 50, today, *until_day + 2));
                    self.loans.push(Loan { thing: *thing, item, lender: me, borrower: asker, due_day: *until_day, decision });
                    self.counters.loans += 1;
                    if self.organic.memory {
                        let when = Self::memory_when(gm.sim.now());
                        for (holder, other, lent) in [(me, asker, true), (asker, me, false)] {
                            let profile = gm.sim.world().people.get(holder.index())
                                .map_or_else(crate::memory::Profile::plain, crate::memory::Profile::of);
                            let name = lingua::mcl::legend::name_of(item);
                            if let Some(record) = crate::memory::loan(holder, other, lent, name, when, &profile) {
                                self.memory.note(holder, record);
                            }
                        }
                    }
                }
                ok
            }
            Deed::Promise { what, due_day } => {
                // Acknowledge the words, but only judge a delivery the engine can recognise.
                self.counters.promises += 1;
                // A promise of another verb (norms) is a duty only (made where the deed is applied), never a delivery to watch for.
                if !matches!(what.pred, Concept::Bring | Concept::Give) {
                    return true;
                }
                let Arg::Thing { concept, .. } = &what.thing else { return true };
                let item = concept.mcl();
                if crate::concepts::things_of_mcl(item).is_empty() && crate::concepts::item_of_mcl(item).is_none() {
                    return true;
                }
                let mark = gm.living.as_deref().map_or(0, |l| l.ledger.entries().len());
                let id = self.next_promise;
                self.next_promise += 1;
                let today = gm.sim.now().day() as u32;
                let decision = gm.minds.as_deref_mut().and_then(|m| m.predict(me, crate::intent::Kind::Request, 60, today, *due_day + 2));
                self.promised.push(Promised { id, me, speaker: asker, item, delivered: false, due_day: *due_day, mark, decision });
                true
            }
        }
    }
}
