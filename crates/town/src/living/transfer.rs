//! The real transfer of goods between places (packet 6S11): what a hand carries to a lacking place.

use super::setup::{loose, LOOSE_WOOD};
use super::{lies_at, Living, ThingId};
use kernel::PlaceId;
use world::things::{Kind, Owner};
use world::World;

impl Living {
    /// A real transfer (packet 6S11): `qty` of `kind` leaves one place that holds it in surplus and
    /// lands at `to`, as ledger moves between owners (not an import). Only stackable goods, only
    /// from places that `may_spare` them. The reserve belongs to the place: a place keeps `keep` of
    /// the kind in all its stacks together (8 in two stacks of 4 with `keep` 4 spares 4), and gives
    /// from its stacks in the order of their ids. The place with the most to spare gives, the lower
    /// place id on a tie; it gives what it can spare, up to `qty`, so a place that can spare less
    /// than asked gives that much. Returns how many moved, 0 when no place can spare any (or a move
    /// failed: nothing is then moved and the ledger is not touched). A matter of the places: whoever runs the errand
    /// goes to where the goods lie, and sets them down where the goods of `to` are kept (`loose`).
    pub fn transfer_goods(&mut self, world: &World, kind: Kind, qty: u16, to: PlaceId, keep: u16) -> u16 {
        self.transfer(world, kind, qty, to, keep).0
    }

    /// `transfer_goods`, and the place that gave. Everything is read again here, at the moment of the move (what the places own,
    /// what their stacks hold, the reserve, the destination): nothing is carried over from when the errand was made. A destination
    /// the world does not have moves nothing. The ledger is written only after every stack has moved, so a move that fails leaves
    /// the goods where they were and no entry behind.
    pub fn transfer(&mut self, world: &World, kind: Kind, qty: u16, to: PlaceId, keep: u16) -> (u16, Option<PlaceId>) {
        if qty == 0 || world.places.get(to.index()).is_none() {
            return (0, None);
        }
        let at = loose(world, to, LOOSE_WOOD);
        // The stacks of the kind each place holds as its own, places in the order they first appear.
        let mut sources: Vec<(PlaceId, u32, Vec<ThingId>)> = Vec::new();
        for id in self.things.ids() {
            let Some(t) = self.things.get(id).copied() else { continue };
            if t.kind != kind || !t.kind.info().stacks {
                continue;
            }
            let (Owner::Place(src), Some(root)) = (t.owner, lies_at(world, &self.things, id)) else { continue };
            if src != root || src == to || !self.may_spare(world, src) {
                continue;
            }
            match sources.iter_mut().find(|s| s.0 == src) {
                Some(s) => {
                    s.1 += u32::from(t.qty);
                    s.2.push(id);
                }
                None => sources.push((src, u32::from(t.qty), vec![id])),
            }
        }
        let spare_of = |total: u32| total.saturating_sub(u32::from(keep));
        let best = sources.iter().filter(|s| spare_of(s.1) > 0)
            .max_by(|a, b| spare_of(a.1).cmp(&spare_of(b.1)).then(b.0.0.cmp(&a.0.0)));
        let Some((src, total, stacks)) = best else { return (0, None) };
        let mut left = u32::from(qty).min(spare_of(*total));
        let snap = self.things.clone();
        let mut moves: Vec<(ThingId, u16)> = Vec::new();
        for &id in stacks {
            if left == 0 {
                break;
            }
            let Some(have) = self.things.get(id).map(|t| t.qty) else { continue };
            let take = (left.min(u32::from(have))) as u16;
            let moved = if take >= have { self.things.move_to(id, at).map(|_| id) } else { self.things.split(id, take, at) };
            match moved.and_then(|m| self.things.set_owner(m, Owner::Place(to)).map(|_| m)) {
                Ok(m) => moves.push((m, take)),
                Err(_) => {
                    self.things = snap;
                    return (0, None);
                }
            }
            left -= u32::from(take);
        }
        let mut total_moved = 0u16;
        for (m, take) in moves {
            self.ledger.record_move(m, take, Owner::Place(*src), Owner::Place(to));
            total_moved += take;
        }
        (total_moved, (total_moved > 0).then_some(*src))
    }
}

#[cfg(test)]
#[path = "transfer_tests.rs"]
mod transfer_tests;
