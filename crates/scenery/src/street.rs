//! Things of the street, each a whole solid with its front toward +z (`street.js` of `spikes/world-2d5`).
//!
//! The first half of the mock-up's kinds is in `stores`, `timber`, `market` and `cart`, the second in `b`; the parts
//! they share are in `parts`, `vessels`, `cloth`, `wares` and `hay`.
mod b;
mod cart;
mod market;
mod stores;
mod timber;
pub(crate) mod cloth;
pub(crate) mod hay;
pub(crate) mod parts;
pub(crate) mod vessels;
pub(crate) mod wares;

use crate::shapes::SEASON;
use crate::kinds::{Choice, Kind, Range, Group};
use solid::{Draw, Kit, Val};

/// A kind of the group `things`; one that stands outdoors has a choice of the season, after its own choices.
pub(crate) fn thing(name: &'static str, label: &'static str, range: Vec<Range>, mut choose: Vec<Choice>, make: fn(&mut Kit, &Val, &mut Draw), outdoor: bool) -> Kind {
    if outdoor {
        choose.push(Choice::new("season", "Season", &SEASON));
    }
    Kind { name, label, group: Group::Things, range, choose, make, parts: None }
}

/// Adds the kinds of this file, in the mock-up's order.
pub fn register(all: &mut Vec<Kind>) {
    stores::register(all);
    timber::register(all);
    market::register(all);
    cart::register(all);
    b::register(all);
}
