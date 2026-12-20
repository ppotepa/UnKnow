//! The work of the day: harvest, felling, sawing, cooking and the wages.

use super::*;

impl Living {
    pub(super) fn harvest(&mut self, world: &World, day: u32, rep: &mut LivingReport) {
        self.supply_grain(world);
        if !is_harvest_day(day) {
            return;
        }
        let yield_each = harvest_yield(world);
        let gone = self.gone.clone();
        for p in world.people.iter().filter(|p| p.trade == "farmer" && !gone.contains(&p.id)) {
            let spade = self.tool_of(p.id, Kind::Spade);
            let Some(spade) = spade else {
                rep.idle_for_lack.push((p.id, Kind::Spade));
                continue;
            };
            let Ok(grain) = self.ledger.import(&mut self.things, Kind::Grain, yield_each, At::Held(p.id), Owner::Person(p.id)) else { continue };
            self.things.wear(spade, 1);
            let farm = self.job[p.id.index()];
            if let Some(&tavern) = self.ovens.first() {
                if let Some(barrel) = self.find_at(Kind::Barrel, tavern) {
                    let _ = self.things.set_open(barrel, true);
                    let need = grain_keep(world).saturating_sub(self.total_at(Kind::Grain, tavern)).min(u32::from(yield_each)) as u16;
                    if need > 0 {
                        self.carry(grain, need, At::In(barrel), Owner::Place(tavern));
                    }
                    let _ = self.things.set_open(barrel, false);
                }
            }
            if let Some(chest) = self.find_at(Kind::Chest, farm) {
                if self.things.get(grain).is_some() {
                    // What the barrel did not take is shut in the farm chest, which must be opened
                    // for it (packet 2S9: the closed chest refused it and the farmers kept it in hand).
                    let _ = self.things.set_open(chest, true);
                    self.carry(grain, u16::MAX, At::In(chest), Owner::Place(farm));
                    let _ = self.things.set_open(chest, false);
                }
            }
        }
    }

    /// Every day a farm sends grain from its chest to the tavern barrel, so that the barrel holds
    /// `grain_keep` (packet 2S7: grain reached the oven only on harvest days, so the oven stood
    /// idle for three weeks of four while grain piled up at the farms).
    pub(super) fn supply_grain(&mut self, world: &World) {
        let Some(&tavern) = self.ovens.first() else { return };
        let Some(barrel) = self.find_at(Kind::Barrel, tavern) else { return };
        let gone = self.gone.clone();
        for p in world.people.iter().filter(|p| p.trade == "farmer" && !gone.contains(&p.id)) {
            let need = grain_keep(world).saturating_sub(self.total_at(Kind::Grain, tavern));
            if need == 0 {
                return;
            }
            let farm = self.job[p.id.index()];
            let Some(chest) = self.find_at(Kind::Chest, farm) else { continue };
            let _ = self.things.set_open(chest, true);
            let pile = self.find_at(Kind::Grain, farm);
            if let Some(pile) = pile {
                let qty = self.things.get(pile).map_or(0, |t| u32::from(t.qty)).min(need) as u16;
                let _ = self.things.set_open(barrel, true);
                self.carry(pile, qty, At::In(barrel), Owner::Place(tavern));
                let _ = self.things.set_open(barrel, false);
            }
            let _ = self.things.set_open(chest, false);
        }
    }

    pub(super) fn tool_of(&self, who: PersonId, kind: Kind) -> Option<ThingId> {
        self.things.held_by(who).into_iter().find(|&id| self.things.get(id).is_some_and(|t| t.kind == kind && t.condition > 0))
    }

    /// The nearest mature tree that someone standing on a walkable tile within
    /// `FOREST_REACH` steps of `from` can reach.
    pub(crate) fn nearest_tree(&self, from: Pos) -> Option<Pos> {
        let map = self.terrain.map();
        let size = map.size();
        if !map.walkable(from) {
            return None;
        }
        let mut seen = vec![false; (size * size) as usize];
        let mut queue = vec![(from, 0u32)];
        seen[(from.y * size + from.x) as usize] = true;
        let mut i = 0;
        while i < queue.len() {
            let (at, d) = queue[i];
            i += 1;
            for (dx, dy) in [(0, -1), (1, 0), (0, 1), (-1, 0)] {
                let q = Pos::new(at.x + dx, at.y + dy);
                if !map.contains(q) {
                    continue;
                }
                if map.get(q) == Tile::Tree {
                    let mature = self.terrain.trees().binary_search_by_key(&q, |t| t.pos).is_ok_and(|k| self.terrain.trees()[k].size == MATURE);
                    if mature {
                        return Some(q);
                    }
                } else if map.walkable(q) && d < FOREST_REACH && !seen[(q.y * size + q.x) as usize] {
                    seen[(q.y * size + q.x) as usize] = true;
                    queue.push((q, d + 1));
                }
            }
        }
        None
    }

    /// The forester's axe. A worn-out axe is replaced by one the traders bring (a declared import,
    /// the old one spoiled): nobody makes axes in the town, and without a new one the wood, and
    /// the oven, would fail after thirty-four trees (packet 2S9). An axe that was never held is
    /// not replaced.
    pub(super) fn axe_of(&mut self, who: PersonId) -> Option<ThingId> {
        if let Some(axe) = self.tool_of(who, Kind::Axe) {
            return Some(axe);
        }
        let worn = self.things.held_by(who).into_iter().find(|&i| self.things.get(i).is_some_and(|t| t.kind == Kind::Axe))?;
        self.ledger.discard(&mut self.things, worn, 1).ok()?;
        self.ledger.import(&mut self.things, Kind::Axe, 1, At::Held(who), Owner::Person(who)).ok()
    }

    /// The forester fells mature trees, up to `MAX_FELLS` a day, while the town holds less wood than
    /// `wood_target` (packet 2S9: one tree a day left the oven short when thirty people eat).
    pub(super) fn fell_trees(&mut self, world: &World, day: u32, rep: &mut LivingReport) {
        let Some(who) = axe_holder(world) else { return };
        if self.gone.contains(&who) {
            return;
        }
        for _ in 0..MAX_FELLS {
            if self.things.total(Kind::Wood) >= wood_target(world) {
                return;
            }
            let Some(axe) = self.axe_of(who) else {
                rep.idle_for_lack.push((who, Kind::Axe));
                return;
            };
            if !self.fell_one(world, who, axe, day, rep) {
                return;
            }
        }
    }

    /// Fells the nearest tree and hauls its wood: to the oven first, the rest to the workshop.
    pub(super) fn fell_one(&mut self, world: &World, who: PersonId, axe: ThingId, day: u32, rep: &mut LivingReport) -> bool {
        let Some(tree) = self.nearest_tree(world.place(self.job[who.index()]).entry) else { return false };
        let Ok(wood) = self.ledger.fell(world, &mut self.things, &mut self.terrain, who, axe, tree, day) else { return false };
        rep.felled.push((who, tree));
        // A sapling takes the place of the tree.
        let _ = self.terrain.apply(Edit::Plant(tree), day);
        let qty = self.things.get(wood).map_or(0, |t| t.qty);
        if let Some(&tavern) = self.ovens.first() {
            // The oven comes first: its pile is filled up to `wood_keep` before the saw gets any.
            let need = wood_keep(world).saturating_sub(self.total_at(Kind::Wood, tavern)).min(u32::from(qty)) as u16;
            if need > 0 {
                let at = At::Room(tavern, spot(world, tavern, 4));
                self.carry(wood, need, at, Owner::Place(tavern));
            }
        }
        let shop = world.people.iter().filter(|p| p.trade == "carpenter").map(|p| self.job[p.id.index()]).next();
        let shop = shop.or_else(|| world.places.iter().find(|p| p.kind == PlaceKind::Workshop).map(|p| p.id));
        if let Some(shop) = shop {
            if self.things.get(wood).is_some() {
                let at = At::Room(shop, spot(world, shop, 4));
                self.carry(wood, u16::MAX, at, Owner::Place(shop));
            }
        }
        true
    }

    pub(super) fn saw_planks(&mut self, world: &World, rep: &mut LivingReport) {
        let gone = self.gone.clone();
        for p in world.people.iter().filter(|p| p.trade == "carpenter" && !gone.contains(&p.id)) {
            let shop = self.job[p.id.index()];
            // Wood the oven lacks goes back to it from the workshop before anything is sawn.
            if let Some(&tavern) = self.ovens.first() {
                let need = wood_keep(world).saturating_sub(self.total_at(Kind::Wood, tavern));
                if let Some(pile) = self.find_at(Kind::Wood, shop).filter(|_| need > 0) {
                    let qty = self.things.get(pile).map_or(0, |t| u32::from(t.qty)).min(need) as u16;
                    let at = At::Room(tavern, spot(world, tavern, 4));
                    self.carry(pile, qty, at, Owner::Place(tavern));
                }
            }
            if self.total_at(Kind::Plank, shop) >= PLANK_CAP {
                continue;
            }
            let at = At::Room(shop, spot(world, shop, 4));
            match self.ledger.make(world, &mut self.things, Recipe::Saw, p.id, at, false) {
                Ok(ids) => {
                    rep.made.push((p.id, Recipe::Saw));
                    for id in ids {
                        self.absorb(id);
                    }
                }
                Err(No::Missing(k)) => rep.idle_for_lack.push((p.id, k)),
                Err(No::NoTool) => rep.idle_for_lack.push((p.id, Kind::Saw)),
                Err(_) => {}
            }
        }
    }

    /// The tavern cook fires the oven up to `cook_runs` times a day while the counter holds fewer
    /// meals than `meals_wanted` (two days of eating), alternating loaves (mill, then bake) and
    /// stew, and never beyond what the barrel and the woodpile hold: a run that lacks an input
    /// ends the day's cooking (packet 2S9: one bake a day fed one person in four).
    pub(super) fn cook(&mut self, world: &World, rep: &mut LivingReport) {
        let cooks = cook_recipes();
        for tavern in self.ovens.clone() {
            let Some(cook) = cook_of(world, &self.job, tavern) else { continue };
            if self.gone.contains(&cook) {
                continue;
            }
            let Some(seller) = seller_of(world, &self.job, tavern) else { continue };
            let at = At::Room(tavern, spot(world, tavern, 3));
            let barrels: Vec<ThingId> =
                self.things.ids().into_iter().filter(|&i| self.things.get(i).is_some_and(|t| t.kind == Kind::Barrel) && self.find_root(i) == tavern).collect();
            for &b in &barrels {
                let _ = self.things.set_open(b, true);
            }
            let wanted = meals_wanted(world);
            let max_runs = cook_runs(world);
            let mut runs = 0u16;
            let mut lacking = None;
            let mut blocked = 0u32;
            while runs < max_runs && self.for_sale(tavern) < wanted {
                // The list is turned by the run count, so with two recipes the first one alternates from run to run, as before.
                let mut order = cooks.clone();
                let turn = if order.is_empty() { 0 } else { runs as usize % order.len() };
                order.rotate_left(turn);
                let mut done = false;
                for r in order {
                    // The oven is not fired unless every food it makes can be set out: a stack of the same food
                    // to join, or a free place for each new kind (packet W9: the loaves fell into the barrel).
                    // This is planned before any input is used.
                    if !self.room_for_outputs(world, tavern, seller, r.info().outputs) {
                        blocked += 1;
                        continue;
                    }
                    match self.cook_once(world, rep, cook, seller, tavern, at, r) {
                        Ok(()) => {
                            done = true;
                            break;
                        }
                        Err(k) => lacking = lacking.or(k),
                    }
                }
                if !done {
                    break;
                }
                runs += 1;
            }
            rep.blocked += blocked;
            if runs == 0 {
                if let Some(k) = lacking {
                    rep.idle_for_lack.push((cook, k));
                }
            }
            for &b in &barrels {
                let _ = self.things.set_open(b, false);
            }
        }
    }

    /// The surfaces of a tavern that can carry food for sale, the counter first.
    pub(super) fn surfaces(&self, tavern: PlaceId) -> Vec<ThingId> {
        let on: Vec<ThingId> = self
            .things
            .ids()
            .into_iter()
            .filter(|&i| self.things.get(i).is_some_and(|t| matches!(t.kind, Kind::Counter | Kind::Table)) && self.find_root(i) == tavern)
            .collect();
        let (counters, tables): (Vec<ThingId>, Vec<ThingId>) = on.into_iter().partition(|&i| self.things.get(i).is_some_and(|t| t.kind == Kind::Counter));
        counters.into_iter().chain(tables).collect()
    }

    /// Free places for new stacks on the surfaces of a tavern.
    pub(crate) fn room_for_food(&self, tavern: PlaceId) -> usize {
        self.surfaces(tavern)
            .into_iter()
            .filter_map(|s| self.things.get(s).map(|t| (s, t.kind.info().capacity as usize)))
            .map(|(s, cap)| cap.saturating_sub(self.things.contents(s).len()))
            .sum()
    }

    /// Whether every food among `outputs` of one production can be set out for `seller` on the surfaces of `tavern`:
    /// a kind with a stack of `seller` to join needs no place, every other kind (counted once) needs a free place.
    /// Pure, and the executor (`cook`) asks the same, so an answer and the action cannot differ. Outputs that are not
    /// food are not served and need nothing.
    pub(crate) fn room_for_outputs(&self, _world: &World, tavern: PlaceId, seller: PersonId, outputs: &[(Kind, u16)]) -> bool {
        let mut new_kinds: Vec<Kind> = Vec::new();
        for &(kind, _) in outputs {
            if edible(kind) && !new_kinds.contains(&kind) && self.stack_on_surface(tavern, kind, seller).is_none() {
                new_kinds.push(kind);
            }
        }
        new_kinds.len() <= self.room_for_food(tavern)
    }

    /// A stack of `kind` for sale from `seller` on a surface of the tavern that new food can join.
    pub(super) fn stack_on_surface(&self, tavern: PlaceId, kind: Kind, seller: PersonId) -> Option<ThingId> {
        self.surfaces(tavern).into_iter().flat_map(|s| self.things.contents(s)).find(|&o| {
            self.things.get(o).is_some_and(|u| u.kind == kind && u.owner == Owner::Person(seller) && u.condition == 100)
        })
    }

    /// Sets food just made on a surface of the tavern for the seller: it joins a stack of the same
    /// food even when the surface is full, else takes a free place (packet W9: a full counter
    /// refused loaves that would have merged; packet 2S9: the rest goes to the tables).
    pub(super) fn serve(&mut self, tavern: PlaceId, id: ThingId, seller: PersonId) -> bool {
        let Some(t) = self.things.get(id).copied() else { return false };
        if t.condition == 100 && self.things.set_owner(id, Owner::Person(seller)).is_ok() {
            if let Some(o) = self.stack_on_surface(tavern, t.kind, seller).filter(|&o| o != id) {
                if self.things.merge(id, o).is_ok() {
                    return true;
                }
            }
        }
        for s in self.surfaces(tavern) {
            if self.carry(id, u16::MAX, At::On(s), Owner::Person(seller)) {
                return true;
            }
        }
        false
    }

    /// One run of the oven: bread (milling the flour first if there is none) or stew, the food
    /// set on the counter for the seller. Gives the kind that was missing, if one was, when it cannot be done.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn cook_once(&mut self, world: &World, rep: &mut LivingReport, cook: PersonId, seller: PersonId, tavern: PlaceId, at: At, r: Recipe) -> Result<(), Option<Kind>> {
        let mut res = self.ledger.make(world, &mut self.things, r, cook, at, true);
        if r == Recipe::Bake && matches!(res, Err(No::Missing(Kind::Flour))) {
            match self.ledger.make(world, &mut self.things, Recipe::Mill, cook, at, true) {
                Ok(ids) => {
                    rep.made.push((cook, Recipe::Mill));
                    for id in ids {
                        self.absorb(id);
                    }
                    res = self.ledger.make(world, &mut self.things, Recipe::Bake, cook, at, true);
                }
                Err(e) => res = Err(e),
            }
        }
        match res {
            Ok(ids) => {
                rep.made.push((cook, r));
                for id in ids {
                    if !(self.things.get(id).is_some_and(|t| edible(t.kind)) && self.serve(tavern, id, seller)) {
                        self.absorb(id);
                    }
                }
                Ok(())
            }
            Err(No::Missing(k)) => Err(Some(k)),
            Err(_) => Err(None),
        }
    }

    /// Each innkeeper keeps a till of a day's meals for the whole town (everyone eats daily, so
    /// `PRICE` for each person) and pays the day's takings above it out as wages, in equal shares to
    /// every other resident, in id order (packet 2S9: the coins of every meal ended in one pocket,
    /// 520 of 630 by day 60, and by day 9 people could no longer pay). Packet W9: only the day's
    /// takings are shared, not the host's whole balance, and the till is `PRICE * people`. The coins
    /// move by `Ledger::pay`, so their sum does not change.
    pub(super) fn pay_wages(&mut self, world: &World, day: u32) {
        let others = world.people.len().saturating_sub(1) as u32;
        let till = PRICE * world.people.len() as u32;
        for tavern in self.ovens.clone() {
            let Some(host) = seller_of(world, &self.job, tavern) else { continue };
            let from = Account::Person(host);
            let takings = self.takings(host, world);
            let pay = self.ledger.coins(from).saturating_sub(till).min(takings);
            if others == 0 || pay == 0 {
                continue;
            }
            // Every coin of the pay goes out: equal shares, and the coins left by the division, one
            // each, to the residents from a different starting place every day (packet S: shares
            // were `pay / others`, so a day's takings under 29 coins paid nothing, the host kept all
            // of them, and by day 60 held 690 of the town's 706 coins while nobody could buy bread).
            let (share, extra) = (pay / others, (pay % others) as usize);
            let others_list: Vec<PersonId> = world.people.iter().filter(|p| p.id != host).map(|p| p.id).collect();
            let start = day as usize % others_list.len();
            for (k, &p) in others_list.iter().cycle().skip(start).take(others_list.len()).enumerate() {
                let coins = share + u32::from(k < extra);
                if coins > 0 {
                    let _ = self.ledger.pay(from, Account::Person(p), coins, day);
                }
            }
        }
        self.wage_mark = self.ledger.entries().len();
    }

    /// Coins customers paid `who` since the last wages, read from the ledger entries after
    /// `wage_mark` and independent of their `why` (a talk sale records a counter, not the day).
    /// Payments from the hosts themselves are wages, not takings.
    pub(super) fn takings(&self, who: PersonId, world: &World) -> u32 {
        let hosts: Vec<PersonId> = self.ovens.iter().filter_map(|&t| seller_of(world, &self.job, t)).collect();
        self.ledger
            .entries()
            .iter()
            .skip(self.wage_mark)
            .map(|e| match e {
                crate::ledger::Entry::Pay { from: Account::Person(f), to, coins, .. } if *to == Account::Person(who) && *f != who && !hosts.contains(f) => *coins,
                _ => 0,
            })
            .sum()
    }

    pub(super) fn find_root(&self, id: ThingId) -> PlaceId {
        match self.things.root(id) {
            At::Room(p, _) => p,
            _ => PlaceId(u32::MAX),
        }
    }
}
