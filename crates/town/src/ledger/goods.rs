//! What the ledger does to goods: making, felling, eating, spoiling, selling and moving them.

use super::*;

impl Ledger {
    /// Runs a recipe for `by` working at `at`. Inputs and the tool must be held by `by`, or lie
    /// at `at` owned by `by` or by the place `at` is in. Outputs take the owner and the spot of
    /// the first input.
    pub fn make(&mut self, world: &World, things: &mut Things, r: Recipe, by: PersonId, at: At, has_oven: bool) -> Result<Vec<ThingId>, No> {
        self.make_with(world, things, r, r.info(), by, at, has_oven)
    }

    /// `make` with the numbers of the recipe given, so that a test may run one the pack does not have.
    /// Every refusal comes before the first change: the plan is made and checked in full, then done.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn make_with(&mut self, world: &World, things: &mut Things, r: Recipe, info: RecipeInfo, by: PersonId, at: At, has_oven: bool) -> Result<Vec<ThingId>, No> {
        // The pack check refuses such a line, too; this keeps a table that was never checked from running.
        if info.inputs.is_empty() || info.outputs.is_empty() || info.inputs.len() > MAX_LIST || info.outputs.len() > MAX_LIST {
            return Err(No::BadRecipe);
        }
        if info.oven && !has_oven {
            return Err(No::NoTool);
        }
        let ids = things.ids();
        // What is taken of each thing, in the order the inputs first use it. A thing is reserved once
        // across all the inputs, so two inputs of one kind (`wood*1` twice) never count one stack twice.
        let mut plan: Vec<(ThingId, u16)> = Vec::new();
        for &(kind, need) in info.inputs {
            let mut left = need;
            for &id in &ids {
                if left == 0 {
                    break;
                }
                let t = things.get(id).copied().ok_or(No::Missing(kind))?;
                if t.kind != kind || !usable(world, things, id, by, at) {
                    continue;
                }
                let reserved = plan.iter().find(|p| p.0 == id).map_or(0, |p| p.1);
                let take = left.min(t.qty.saturating_sub(reserved));
                if take == 0 {
                    continue;
                }
                match plan.iter_mut().find(|p| p.0 == id) {
                    Some(p) => p.1 += take,
                    None => plan.push((id, take)),
                }
                left -= take;
            }
            if left > 0 {
                return Err(No::Missing(kind));
            }
        }
        let Some(&(first_id, _)) = plan.first() else {
            return Err(No::BadRecipe);
        };
        let tool = match info.tool {
            None => None,
            Some(k) => Some(
                ids.iter()
                    .copied()
                    .find(|&id| !plan.iter().any(|p| p.0 == id) && things.get(id).is_some_and(|t| t.kind == k && t.condition > 0) && usable(world, things, id, by, at))
                    .ok_or(No::NoTool)?,
            ),
        };
        if let Some(t) = tool {
            let stand = at_lot(things, by, t);
            vet(world, things, stand, &[], Operation::Take(Lot::Thing(t, 1))).map_err(no_of)?;
        }
        let first = things.get(first_id).copied().ok_or(No::Missing(info.inputs[0].0))?;
        let snap = things.clone();
        let mut made = Vec::new();
        let res = (|| {
            for &(id, q) in &plan {
                things.consume(id, q)?;
            }
            for &(kind, n) in info.outputs {
                let (each, count) = if kind.info().stacks { (n, 1) } else { (1, n) };
                for _ in 0..count {
                    let id = match things.spawn(kind, first.at, each, first.owner) {
                        Ok(id) => id,
                        Err(_) => things.spawn(kind, At::Held(by), each, first.owner)?,
                    };
                    made.push(id);
                }
            }
            Ok::<(), Refuse>(())
        })();
        if let Err(e) = res {
            *things = snap;
            return Err(No::Store(e));
        }
        if let Some(t) = tool {
            things.wear(t, info.wear);
        }
        self.record(Entry::Made {
            recipe: r,
            by,
            inputs: info.inputs.to_vec(),
            outputs: info.outputs.to_vec(),
            tool,
            minutes: info.minutes,
        });
        Ok(made)
    }

    /// Fells the mature tree at `at` with an axe held by `by`; the yield lands in `by`'s hands.
    #[allow(clippy::too_many_arguments)]
    pub fn fell(&mut self, world: &World, things: &mut Things, terrain: &mut Terrain, by: PersonId, axe: ThingId, at: Pos, day: u32) -> Result<ThingId, No> {
        match things.get(axe) {
            Some(t) if t.kind == Kind::Axe && t.at == At::Held(by) && t.condition > 0 => {}
            _ => return Err(No::NoTool),
        }
        vet(world, things, hands(by), &[], Operation::Equip(Lot::Thing(axe, 1))).map_err(no_of)?;
        let wood = terrain.yield_of(at);
        let snap = things.clone();
        let tsnap = terrain.clone();
        terrain.apply(Edit::Fell(at), day).map_err(No::Terrain)?;
        match things.spawn(Kind::Wood, At::Held(by), wood, Owner::Person(by)) {
            Ok(id) => {
                things.wear(axe, 3);
                self.entries.push(Entry::Felled { by, at, wood });
                Ok(id)
            }
            Err(e) => {
                *things = snap;
                *terrain = tsnap;
                Err(No::Store(e))
            }
        }
    }

    /// `by` eats one of `food`, which `by` must hold.
    pub fn eat(&mut self, world: &World, things: &mut Things, by: PersonId, food: ThingId) -> Result<(), No> {
        vet(world, things, hands(by), &[], Operation::Consume(Lot::Thing(food, 1))).map_err(no_of)?;
        let kind = things.get(food).ok_or(No::Store(Refuse::Missing))?.kind;
        things.consume(food, 1).map_err(No::Store)?;
        self.entries.push(Entry::Eaten { by, kind, qty: 1 });
        Ok(())
    }

    /// Food that goes bad: `qty` of `id` is gone. Only food spoils; a tool is dropped with
    /// `discard`. Decay has no actor, so this is the food test of the kind and not `check`,
    /// which judges an actor's hands and reach; food lying in a room spoils as well as held food.
    pub fn spoil(&mut self, things: &mut Things, id: ThingId, qty: u16) -> Result<(), No> {
        let kind = things.get(id).ok_or(No::Store(Refuse::Missing))?.kind;
        if !kind.info().food {
            return Err(No::Store(Refuse::Different));
        }
        self.discard(things, id, qty)
    }

    /// `qty` of `id` is gone, without a check. The entry is the spoil's: `Entry::Spoiled`.
    pub fn discard(&mut self, things: &mut Things, id: ThingId, qty: u16) -> Result<(), No> {
        let kind = things.get(id).ok_or(No::Store(Refuse::Missing))?.kind;
        things.consume(id, qty).map_err(No::Store)?;
        self.entries.push(Entry::Spoiled { kind, qty });
        Ok(())
    }

    /// `by` makes one `kind` at `to`, using one of the pile `wood` when there is one.
    pub(crate) fn craft(&mut self, things: &mut Things, by: PersonId, wood: Option<ThingId>, kind: Kind, to: At, owner: Owner) -> Result<ThingId, No> {
        let id = things.spawn(kind, to, 1, owner).map_err(No::Store)?;
        let used = u16::from(wood.is_some_and(|w| things.consume(w, 1).is_ok()));
        self.entries.push(Entry::Crafted { by, wood: used, kind });
        Ok(id)
    }

    /// Goods arrive from outside the town, declared.
    pub fn import(&mut self, things: &mut Things, kind: Kind, qty: u16, to: At, owner: Owner) -> Result<ThingId, No> {
        let id = things.spawn(kind, to, qty, owner).map_err(No::Store)?;
        self.entries.push(Entry::Import { kind, qty, to: account_of(owner) });
        Ok(id)
    }

    /// `seller` hands `qty` of `item` to `buyer` for `coins`: goods and coins move together or not at all.
    #[allow(clippy::too_many_arguments)]
    pub fn sell(&mut self, world: &World, things: &mut Things, item: ThingId, qty: u16, seller: PersonId, buyer: PersonId, coins: u32, why: u32) -> Result<(), No> {
        self.transfer(world, things, item, qty, seller, buyer, Some((coins, why))).map(|_| ())
    }

    /// The actual delivered lot may be a split. A gift has no payment leg.
    pub(crate) fn gift(&mut self, world: &World, things: &mut Things, item: ThingId, qty: u16, giver: PersonId, receiver: PersonId) -> Result<ThingId, No> {
        self.transfer(world, things, item, qty, giver, receiver, None)
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn transfer(&mut self, world: &World, things: &mut Things, item: ThingId, qty: u16, seller: PersonId, buyer: PersonId, payment: Option<(u32, u32)>) -> Result<ThingId, No> {
        let coins = payment.map_or(0, |(amount, _)| amount);
        let t = *things.get(item).ok_or(No::Store(Refuse::Missing))?;
        // A borrowed lot can be in the seller's hands while still belonging to its lender.
        let held_unowned = payment.is_some() && t.owner == Owner::Nobody && t.at == At::Held(seller);
        if t.owner != Owner::Person(seller) && !held_unowned {
            return Err(No::NotYours);
        }
        if qty == 0 || qty > t.qty {
            return Err(No::Store(Refuse::TooFew));
        }
        let stand = at_lot(things, seller, item);
        vet(world, things, stand, &[], Operation::Take(Lot::Thing(item, qty))).map_err(no_of)?;
        let (from, to) = (Account::Person(buyer), Account::Person(seller));
        if self.coins(from) < coins || (from != to && self.coins(to).checked_add(coins).is_none()) {
            return Err(No::Funds);
        }
        let snap = things.clone();
        let moved = (|| {
            let id = if qty == t.qty {
                things.move_to(item, At::Held(buyer))?;
                item
            } else {
                things.split(item, qty, At::Held(buyer))?
            };
            things.set_owner(id, Owner::Person(buyer))?;
            Ok::<ThingId, Refuse>(id)
        })();
        let id = match moved {
            Ok(id) => id,
            Err(e) => {
                *things = snap;
                return Err(No::Store(e));
            }
        };
        if let Some((coins, why)) = payment {
            self.record(Entry::Pay { from, to, coins, why });
        }
        let delivered = (seller.index() >= world.people.len() && buyer.index() < world.people.len()).then_some(t.kind);
        self.entries.push(Entry::Moved { id, qty, from: t.owner, to: Owner::Person(buyer), delivered });
        Ok(id)
    }
}
