//! The minute tick of the motive rules: wakes, shortages, visits, learning (A11).

use super::*;

impl Life {
    /// Once a game minute each awake resident looks at what it knows and needs and, if something
    /// matters enough and is allowed, says it. Called from the tick in organic mode only.
    pub(crate) fn motive_tick(&mut self, cx: &mut Ctx) {
        if self.mute {
            return;
        }
        let now = cx.sim.now();
        self.chat.motives_mut().off_grid = !now.0.is_multiple_of(LOOK);
        if !now.0.is_multiple_of(LOOK) || now < self.chat.motives().next_look || self.living.is_none() {
            return;
        }
        self.chat.motives_mut().next_look = now.plus(LOOK);
        let mut woken = self.attention.is_some().then(|| self.learn_wakes());
        self.learn_heard(cx);
        let stands = self.chat_stands(cx.sim);
        if let Some(w) = woken.as_mut() {
            self.other_wakes(w, &stands, cx);
        }
        self.settle_spoken(&stands, cx);
        self.release_due(&stands, cx);
        self.floor_look(cx);
        let stock = self.living.as_ref().map(|l| Stock::count(cx.sim.world(), &l.things));
        let grid = Grid::build(&stands);
        if now.hour() == FEEL_HOUR && now.minute() == 0 {
            self.feel_shortages(cx);
        }
        self.customer_visits(cx);
        for i in 0..self.folk {
            let who = PersonId(i as u32);
            if let (Some(a), Some(w)) = (self.attention.as_mut(), woken.as_ref()) {
                let tile = stands.get(i).map_or(a.focus(), |s| s.tile());
                let in_talk = self.wait.as_ref().is_some_and(|t| t.who == who);
                if !a.attends(who, tile, in_talk, now, w[i]) {
                    // The turn is not taken; what the resident perceived since it last spoke is still settled.
                    self.chat.motives_mut().look(who, now, Some(initiative::Skip::Attention));
                    self.resolve_predictions(who, now);
                    continue;
                }
            }
            self.resident_turn(who, &stands, &grid, stock.as_ref(), cx);
        }
    }

    /// Who the news of this look woke (packet 7S1): those told, reported to, or who saw a sale, a
    /// promise or a gift. Read before the news is applied.
    pub(super) fn learn_wakes(&self) -> Vec<bool> {
        let mut w = vec![false; self.folk];
        let mut wake = |p: PersonId| {
            if let Some(slot) = w.get_mut(p.index()) {
                *slot = true;
            }
        };
        for l in &self.chat.motives().learn {
            match *l {
                Learn::Told { who, .. } | Learn::Reported { who, .. } => wake(who),
                Learn::Sold { buyer, seller, .. } => {
                    wake(buyer);
                    wake(seller);
                }
                Learn::Kept { holder, .. } => wake(holder),
                Learn::Gift { receiver, .. } => wake(receiver),
            }
        }
        w
    }

    /// The rest of the wakes: anyone within hearing of a line said since the last look, anyone
    /// whose tension is high, and everyone while the town is in trouble.
    pub(super) fn other_wakes(&self, w: &mut [bool], stands: &[Stand], cx: &Ctx) {
        let now = cx.sim.now();
        let Some(a) = self.attention.as_ref() else { return };
        if cx.sim.trouble().is_some() {
            w.iter_mut().for_each(|x| *x = true);
            return;
        }
        let heard: Vec<&Stand> = self.chat.motives().last_said.iter().filter(|(_, &t)| now.since(t) <= LOOK).filter_map(|(&id, _)| stands.get(id as usize)).collect();
        let sight = Sight::in_town(cx.sim, stands);
        for (i, slot) in w.iter_mut().enumerate() {
            if *slot {
                continue;
            }
            let who = PersonId(i as u32);
            let me = stands.get(i);
            *slot = cx.sim.tension(who).level() >= a.config().tense || me.is_some_and(|m| heard.iter().any(|s| s.who != who && within(&sight, s, m)));
        }
    }

    /// A shortage felt (packet 2S8), once each morning: a person who is hungry, and a cook whose
    /// shelves lack a good it needs, have their tension raised by `drive::shortage_tension`. What a
    /// person then says and does is chosen from the same tension and need by the rules below.
    pub(super) fn feel_shortages(&mut self, cx: &mut Ctx) {
        let now = cx.sim.now();
        let Some(l) = self.living.as_ref() else { return };
        let world = cx.sim.world();
        let jobs: Vec<PlaceId> = world.people.iter().map(|p| p.work).collect();
        let mut felt: Vec<(PersonId, u8, bool)> = Vec::new();
        for i in 0..self.folk {
            let who = PersonId(i as u32);
            let work = jobs[i];
            let lacking = world.place(work).kind == PlaceKind::Tavern && cook_of(world, &jobs, work) == Some(who) && !shortages(who, work, l, &cx.soc.minds, now).is_empty();
            let hunger = l.hunger(who);
            if hunger >= HUNGRY || lacking {
                felt.push((who, hunger, lacking));
            }
        }
        for (who, hunger, lacking) in felt {
            let t = cx.sim.tension(who);
            cx.sim.set_tension(who, crate::drive::shortage_tension(t, hunger, lacking));
            self.chat.motives_mut().tally.felt += 1;
        }
    }

    /// Customers (packet M7): a resident at its work who is hungry, has coins and carries no food
    /// walks to the inn in working hours to buy bread; the visit ends by itself after a while. A
    /// visit is an errand whose deadline ends in seven seconds (a tag that stays in the sim's own
    /// state, so nothing new needs hashing), and the draw is a function of the day and the hour.
    pub(super) fn customer_visits(&mut self, cx: &mut Ctx) {
        let now = cx.sim.now();
        let Some(l) = self.living.as_ref() else { return };
        let world = cx.sim.world();
        let seed = world.params.seed;
        let inns: Vec<PlaceId> = world.places.iter().filter(|p| p.kind == PlaceKind::Tavern).map(|p| p.id).collect();
        if inns.is_empty() {
            return;
        }
        let tagged = |until: GameTime| until.0 % GameTime::MINUTE == VISIT_TAG;
        let hour = now.hour();
        let farms: Vec<PlaceId> = world.places.iter().filter(|p| p.kind == PlaceKind::Farm).map(|p| p.id).collect();
        let jobs: Vec<PlaceId> = world.people.iter().map(|p| p.work).collect();
        let mut trade: Vec<(PersonId, PlaceId)> = Vec::new();
        let mut send: Vec<(PersonId, PlaceId)> = Vec::new();
        let mut end: Vec<PersonId> = Vec::new();
        for i in 0..self.folk {
            let who = PersonId(i as u32);
            if let Some(e) = cx.sim.errand(who) {
                let asked = self.chat.motives().by_motive.get(&(who.0, Motive::Hunger.slot())).map(|&t| now.since(t));
                let inside = matches!(e.goal, sim::Goal::Place(p) if cx.sim.bodies()[i].inside() == Some(p));
                if tagged(e.until) && (e.until.0 <= now.0 + 2 * GameTime::MINUTE || (inside && asked.is_some_and(|s| (VISIT_AFTER..VISIT_GAP).contains(&s)))) {
                    end.push(who);
                }
                continue;
            }
            if self.chat.motives().by_motive.get(&(who.0, Motive::Hunger.slot())).is_some_and(|&t| now.since(t) < VISIT_GAP) {
                continue;
            }
            let work = world.person(who).work;
            // A cook whose shelves lack grain goes to the farms for it, before any other errand (packet 2S8).
            if (VISIT_FROM..VISIT_TO).contains(&hour) && !asleep(cx.sim, who) && cx.sim.bodies()[i].activity == Activity::Work && world.place(work).kind == PlaceKind::Tavern && cook_of(world, &jobs, work) == Some(who) {
                let lacks = shortages(who, work, l, &cx.soc.minds, now).iter().any(|s| matches!(s.0, Stuff::Flour | Stuff::Grain));
                let from = world.place(work).entry;
                if let (true, Some(&farm)) = (lacks, farms.iter().filter(|&&p| !cx.sim.avoids(who, p)).min_by_key(|&&p| (from.steps_to(world.place(p).entry), p.0))) {
                    if draw_below(seed, stream::TALK, u64::from(who.0), SALT ^ 0x5452, now.day() * 24 + u64::from(hour), HUNGRY_ODDS) == 0 {
                        trade.push((who, farm));
                        continue;
                    }
                }
            }
            // A hungry resident goes to the inn for a meal three times as often as another (packet 2S8).
            let hungry = l.hunger(who) >= HUNGRY;
            let busy = cx.sim.bodies()[i].activity != Activity::Work;
            if !(VISIT_FROM..VISIT_TO).contains(&hour) || asleep(cx.sim, who) || busy || !self.plans[i].is_empty() || self.hunts.iter().any(|h| h.who == who) {
                continue;
            }
            if inns.contains(&work) || l.ledger.coins(crate::ledger::Account::Person(who)) < MEAL_PRICE {
                continue;
            }
            if draw_below(seed, stream::TALK, u64::from(who.0), SALT ^ 0x5649, now.day() * 24 + u64::from(hour), if hungry { HUNGRY_ODDS } else { VISIT_ODDS }) != 0 {
                continue;
            }
            let from = world.place(work).entry;
            let Some(&inn) = inns.iter().filter(|&&p| !cx.sim.avoids(who, p)).min_by_key(|&&p| (from.steps_to(world.place(p).entry), p.0)) else { continue };
            // It carries no food already, and the inn has bread on its counter.
            let food = admit::world_stock(world, &l.things, Stuff::Loaf, Holder::Person(who)) + admit::world_stock(world, &l.things, Stuff::Stew, Holder::Person(who));
            if food > 0 || admit::world_stock(world, &l.things, Stuff::Loaf, Holder::Place(inn)) + admit::world_stock(world, &l.things, Stuff::Stew, Holder::Place(inn)) < 2 {
                continue;
            }
            send.push((who, inn));
            if hungry {
                self.chat.motives_mut().tally.seeks += 1;
            }
        }
        for who in end {
            cx.sim.end_errand(who);
        }
        for (who, inn) in send {
            cx.sim.send(who, sim::Goal::Place(inn), now.plus(VISIT_FOR + VISIT_TAG));
        }
        for (who, farm) in trade {
            self.chat.motives_mut().tally.trades += 1;
            cx.sim.send(who, sim::Goal::Place(farm), now.plus(TRADE_FOR + VISIT_TAG));
        }
    }

    /// Promises and loans said in speech (packet L5): the residents who took part open a prediction
    /// of each as it is said; at every look each is judged from the world, and only those who saw
    /// it end have it resolved and, for the word of another, their trust in it moved.
    pub(crate) fn settle_spoken(&mut self, stands: &[Stand], cx: &mut Ctx) {
        if self.chat.motives().spoken().is_empty() {
            return;
        }
        let now = cx.sim.now();
        for c in self.chat.motives_mut().spoken_mut().take_fresh() {
            self.open_commitment_predictions(&c, cx.soc);
        }
        let Some(living) = self.living.as_ref() else { return };
        let folk = self.folk;
        let awake = |p: PersonId| p.index() >= folk || !asleep(cx.sim, p);
        let place = |p: PersonId| stands.iter().find(|s| s.who == p).copied();
        let near = |a: PersonId, b: PersonId| match (place(a), place(b)) {
            (Some(x), Some(y)) => Sight::in_town(cx.sim, stands).together(&x, &y, SIGHT_TILES),
            _ => false,
        };
        let seen = self.chat.motives_mut().spoken_mut().settle(now, living, &awake, &near);

        for n in seen {
            if n.observer != n.about && n.observer.index() < folk {
                cx.soc.minds.note_promise(n.observer, n.about, n.kept, now);
            }
        }
    }

    /// Applies what was heard and seen since the last look to the residents' beliefs: a told state
    /// is learnt with the teller as its source; a sale is looked at by both sides.
    pub(super) fn learn_heard(&mut self, cx: &mut Ctx) {
        let now = cx.sim.now();
        for l in std::mem::take(&mut self.chat.motives_mut().learn) {
            match l {
                Learn::Told { who, teller, key, value, at } => {
                    cx.soc.minds.hear_state(who, Some(teller), key, value, at, now, Stability::Mutable);
                    // 5S9: the listener now believes the teller believes the teller's own source knows it.
                    if self.nested {
                        let source = cx.soc.minds.state_accounts(teller, key, now).first().and_then(|v| v.teller);
                        if let Some(r) = source.filter(|&r| r != who && r != teller) {
                            cx.soc.minds.note_chain(who, &[teller, r], key, now);
                        }
                    }
                    if value.is_some() && thing_of_key(key).is_some() {
                        let m = self.chat.motives_mut();
                        m.told.insert((who.0, key.kind, key.subject), ToldOf { teller, at: now });
                        while m.told.len() > KEEP {
                            m.told.pop_first();
                        }
                    }
                }
                Learn::Sold { buyer, seller, kind, qty, carried } => {
                    let Some(living) = self.living.as_ref() else { continue };
                    if buyer.index() < self.folk {
                        let work = cx.sim.world().person(buyer).work;
                        perceive(buyer, work, cx.sim.world(), living, &mut cx.soc.minds, now, None);
                    }
                    for who in [buyer, seller].into_iter().filter(|w| w.index() < self.folk) {
                        let n = admit::world_stock(cx.sim.world(), &living.things, kind, Holder::Person(who));
                        cx.soc.minds.observe_state(who, person_key(kind, who), n, now, now, Stability::Mutable);
                        cx.soc.minds.resolve_reports(who, person_key(kind, who), now);
                    }
                    // The buyer saw what the seller held before handing it over: what was said of
                    // that stock is checked against it.
                    if buyer.index() < self.folk {
                        let was = admit::world_stock(cx.sim.world(), &living.things, kind, Holder::Person(seller)) + if carried { qty as i32 } else { 0 };
                        let key = person_key(kind, seller);
                        cx.soc.minds.observe_state(buyer, key, was, now, now, Stability::Mutable);
                        cx.soc.minds.resolve_reports(buyer, key, now);
                        // ... and then what it gave: the buyer's own view of the seller's stock is the remainder.
                        if carried {
                            let left = was - qty as i32;
                            cx.soc.minds.observe_state(buyer, key, left, now, now, Stability::Mutable);
                            cx.soc.minds.resolve_reports(buyer, key, now);
                        }
                    }
                }
                Learn::Reported { who, reporter, key, value, at } => {
                    cx.soc.minds.note_report_heard(who, reporter, TrustDomain::StockReport, key, value, at, now);
                    cx.soc.minds.note_heard_say(who, reporter, OtherClaim::Knows(key), now);
                }
                Learn::Kept { holder, about, kept } => {
                    cx.soc.minds.note_promise(holder, about, kept, now);
                }
                Learn::Gift { receiver, giver, liking, suspicion, at } => {
                    if liking != 0 {
                        cx.soc.minds.adjust(receiver, giver, 0, liking.clamp(-100, 100) as i16, 0);
                    }
                    if suspicion > 0 {
                        let level = self.chat.motives().suspicion(receiver, giver, now) + suspicion;
                        self.chat.motives_mut().suspicion.insert((receiver.0, giver.0), (level.min(100), at.max(now)));
                    }
                }
            }
        }
    }
}
