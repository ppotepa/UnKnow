//! Furniture: whole solids of the inside of a house (`furniture.js` of `spikes/world-2d5`), and the fire.
//!
//! Every piece stands on y = 0 with its front toward +z, so that a room can push its back against a wall.
mod bed;
mod chest;
mod cupboard;
mod craft;
mod fire;
mod floor;
mod forge;
mod hearth;
mod lights;
mod oven;
mod parts;
mod seats;
mod shelf;
mod table;
mod wall;

use crate::kinds::{Choice, Kind, Range, Group};
use solid::{Draw, Kit, Val};

/// The group of the furniture.
const G: Group = Group::Furniture;

/// A kind of the group `furniture`.
fn piece(name: &'static str, label: &'static str, range: Vec<Range>, choose: Vec<Choice>, make: fn(&mut Kit, &Val, &mut Draw)) -> Kind {
    Kind { name, label, group: G, range, choose, make, parts: None }
}

/// Adds the kinds of this file, in the mock-up's order.
pub fn register(all: &mut Vec<Kind>) {
    fire::register(all);
    table::register(all);
    seats::register(all);
    bed::register(all);
    chest::register(all);
    shelf::register(all);
    cupboard::register(all);
    hearth::register(all);
    forge::register(all);
    oven::register(all);
    craft::register(all);
    floor::register(all);
    lights::register(all);
    wall::register(all);
}
