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
                if let Some(barrel) = self.find_at(world, Kind::Barrel, tavern) {
                    let _ = self.things.set_open(barrel, true);
                    let need = grain_keep(world).saturating_sub(self.total_at(world, Kind::Grain, tavern)).min(u32::from(yield_each)) as u16;
                    if need > 0 {
                        self.carry(grain, need, At::In(barrel), Owner::Place(tavern));
                    }
                    let _ = self.things.set_open(barrel, false);
                }
            }
            if let Some(chest) = self.find_at(world, Kind::Chest, farm) {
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
        let Some(barrel) = self.find_at(world, Kind::Barrel, tavern) else { return };
        let gone = self.gone.clone();
        for p in world.people.iter().filter(|p| p.trade == "farmer" && !gone.contains(&p.id)) {
            let need = grain_keep(world).saturating_sub(self.total_at(world, Kind::Grain, tavern));
            if need == 0 {
                return;
            }
            let farm = self.job[p.id.index()];
            let Some(chest) = self.find_at(world, Kind::Chest, farm) else { continue };
            let _ = self.things.set_open(chest, true);
            let pile = self.find_at(world, Kind::Grain, farm);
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
            let Some(axe) = self.tool_of(who, Kind::Axe) else {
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
            let need = wood_keep(world).saturating_sub(self.total_at(world, Kind::Wood, tavern)).min(u32::from(qty)) as u16;
            if need > 0 {
                let at = loose(world, tavern, LOOSE_WOOD);
                self.carry(wood, need, at, Owner::Place(tavern));
            }
        }
        let shop = world.people.iter().filter(|p| p.trade == "carpenter").map(|p| self.job[p.id.index()]).next();
        let shop = shop.or_else(|| world.places.iter().find(|p| p.kind == PlaceKind::Workshop).map(|p| p.id));
        if let Some(shop) = shop {
            if self.things.get(wood).is_some() {
                let at = loose(world, shop, LOOSE_WOOD);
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
                let need = wood_keep(world).saturating_sub(self.total_at(world, Kind::Wood, tavern));
                if let Some(pile) = self.find_at(world, Kind::Wood, shop).filter(|_| need > 0) {
                    let qty = self.things.get(pile).map_or(0, |t| u32::from(t.qty)).min(need) as u16;
                    let at = loose(world, tavern, LOOSE_WOOD);
                    self.carry(pile, qty, at, Owner::Place(tavern));
                }
            }
            if self.total_at(world, Kind::Plank, shop) >= PLANK_CAP {
                continue;
            }
            let at = loose(world, shop, LOOSE_WOOD);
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
            let at = loose(world, tavern, LOOSE_MADE);
            let barrels: Vec<ThingId> =
                self.things.ids().into_iter().filter(|&i| self.things.get(i).is_some_and(|t| t.kind == Kind::Barrel) && lies_at(world, &self.things, i) == Some(tavern)).collect();
            for &b in &barrels {
                let _ = self.things.set_open(b, true);
            }
            let wanted = meals_wanted(world);
            let max_runs = cook_runs(world);
            let mut runs = 0u16;
            let mut lacking = None;
            let mut blocked = 0u32;
            while runs < max_runs && self.for_sale(world, tavern) < wanted {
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

    /// The surfaces of an inn or a shop that can carry goods for sale, the counter first: what stands in the taproom or
    /// the shop, and on the ground of the square. A shelf in a bedroom upstairs sells nothing.
    pub(crate) fn surfaces(&self, world: &World, tavern: PlaceId) -> Vec<ThingId> {
        let sells = |at: At| match at {
            At::Floor { place, level, x, y } => {
                let room = world.building(place).and_then(|b| b.room_at(level, x, y));
                place == tavern && room.is_some_and(|(l, r)| matches!(l.rooms[r].purpose, RoomUse::Taproom | RoomUse::Shop))
            }
            at => place_at(world, at) == Some(tavern),
        };
        let all = self.things.ids().into_iter().filter_map(|i| self.things.get(i));
        let mut on: Vec<(bool, ThingId)> =
            all.filter(|t| matches!(t.kind, Kind::Counter | Kind::Table | Kind::Shelf) && sells(t.at)).map(|t| (t.kind != Kind::Counter, t.id)).collect();
        on.sort();
        on.into_iter().map(|(_, id)| id).collect()
    }

    /// Free places for new stacks on the surfaces of a tavern.
    pub(crate) fn room_for_food(&self, world: &World, tavern: PlaceId) -> usize {
        self.surfaces(world, tavern)
            .into_iter()
            .filter_map(|s| self.things.get(s).map(|t| (s, t.kind.info().capacity as usize)))
            .map(|(s, cap)| cap.saturating_sub(self.things.contents(s).len()))
            .sum()
    }

    /// Whether every food among `outputs` of one production can be set out for `seller` on the surfaces of `tavern`:
    /// a kind with a stack of `seller` to join needs no place, every other kind (counted once) needs a free place.
    /// Pure, and the executor (`cook`) asks the same, so an answer and the action cannot differ. Outputs that are not
    /// food are not served and need nothing.
    pub(crate) fn room_for_outputs(&self, world: &World, tavern: PlaceId, seller: PersonId, outputs: &[(Kind, u16)]) -> bool {
        let mut new_kinds: Vec<Kind> = Vec::new();
        for &(kind, _) in outputs {
            if edible(kind) && !new_kinds.contains(&kind) && self.stack_on_surface(world, tavern, kind, seller).is_none() {
                new_kinds.push(kind);
            }
        }
        new_kinds.len() <= self.room_for_food(world, tavern)
    }

    /// A stack of `kind` for sale from `seller` on a surface of the tavern that new food can join.
    pub(super) fn stack_on_surface(&self, world: &World, tavern: PlaceId, kind: Kind, seller: PersonId) -> Option<ThingId> {
        self.surfaces(world, tavern).into_iter().flat_map(|s| self.things.contents(s)).find(|&o| {
            self.things.get(o).is_some_and(|u| u.kind == kind && u.owner == Owner::Person(seller) && u.condition == 100)
        })
    }

    /// Sets food just made on a surface of the tavern for the seller: it joins a stack of the same
    /// food even when the surface is full, else takes a free place (packet W9: a full counter
    /// refused loaves that would have merged; packet 2S9: the rest goes to the tables).
    pub(super) fn serve(&mut self, world: &World, tavern: PlaceId, id: ThingId, seller: PersonId) -> bool {
        let Some(t) = self.things.get(id).copied() else { return false };
        if t.condition == 100 && self.things.set_owner(id, Owner::Person(seller)).is_ok() {
            if let Some(o) = self.stack_on_surface(world, tavern, t.kind, seller).filter(|&o| o != id) {
                if self.things.merge(id, o).is_ok() {
                    return true;
                }
            }
        }
        for s in self.surfaces(world, tavern) {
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
                    if !(self.things.get(id).is_some_and(|t| edible(t.kind)) && self.serve(world, tavern, id, seller)) {
                        self.absorb(id);
                    }
                }
                Ok(())
            }
            Err(No::Missing(k)) => Err(Some(k)),
            Err(_) => Err(None),
        }
    }

    /// Each earner keeps a till and passes the day's takings above it on. An innkeeper's is a day's meals for the whole town (everyone eats daily, so
    /// `PRICE` for each person) and pays the day's takings above it out as wages, in equal shares to
    /// every other resident, in id order (packet 2S9: the coins of every meal ended in one pocket,
    /// 520 of 630 by day 60, and by day 9 people could no longer pay). Packet W9: only the day's
    /// takings are shared, not the host's whole balance, and the till is `PRICE * people`. The coins
    /// move by `Ledger::pay`, so their sum does not change.
    pub(super) fn pay_wages(&mut self, world: &World, day: u32) {
        let others = world.people.len().saturating_sub(1) as u32;
        let till = PRICE * world.people.len() as u32;
        for (who, till) in self.earners(world, till) {
            let from = Account::Person(who);
            let takings = self.takings(who, world);
            let pay = self.ledger.coins(from).saturating_sub(till).min(takings);
            if others == 0 || pay == 0 {
                continue;
            }
            // Every coin of the pay goes out: equal shares, and the coins left by the division, one
            // each, to the residents from a different starting place every day (packet S: shares
            // were `pay / others`, so a day's takings under 29 coins paid nothing, the host kept all
            // of them, and by day 60 held 690 of the town's 706 coins while nobody could buy bread).
            let (share, extra) = (pay / others, (pay % others) as usize);
            let others_list: Vec<PersonId> = world.people.iter().filter(|p| p.id != who).map(|p| p.id).collect();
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

    /// Who passes takings on, and the till each keeps: the hosts, the keepers, the makers and the farmers.
    fn earners(&self, world: &World, host_till: u32) -> Vec<(PersonId, u32)> {
        let mut out: Vec<(PersonId, u32)> = self.ovens.iter().filter_map(|&t| seller_of(world, &self.job, t)).map(|h| (h, host_till)).collect();
        let rest = self.shops(world).into_iter().map(|s| s.1).chain(
            world.people.iter().filter(|p| matches!(p.trade.as_str(), "smith" | "carpenter" | "potter" | "basketmaker" | "farmer")).map(|p| p.id),
        );
        for who in rest {
            if !out.iter().any(|e| e.0 == who) {
                out.push((who, OTHER_TILL));
            }
        }
        out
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
}
