//! A claim about what the inn keeps in stock (card D43): "The inn has bread." says something only the stock of the
//! place can back, so only a loaf that is the place's stock counts, never what lies in a private closed chest.

use super::*;

/// Whether the inn keeps a loaf for sale: one that is its stock by the same rule a price is made from (`place_stock`):
/// in the room of the inn and owned by the inn, or laid out on a surface of the room by someone who works there. What a
/// person keeps in a chest of their own, open or shut, is not the inn's stock, and a loaf is a lot only when its own
/// owner and position allow a sale. The price of a concrete lot is still vetted separately (`in_stock`).
pub(super) fn loaf_for_sale(l: &crate::living::Living, world: &world::World, inn: PlaceId) -> bool {
    l.things.ids().into_iter().filter_map(|id| l.things.get(id)).any(|t| t.kind == Kind::Loaf && t.qty > 0 && place_stock(l, world, inn, t))
}

#[cfg(test)]
#[path = "stock_claim_tests.rs"]
mod tests;
