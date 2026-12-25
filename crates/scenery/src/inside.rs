//! The inside of a building beyond one room, which the mock-up lacks: inner walls with their doorways, stairs, a hatch
//! with its ladder, the shell of a cellar and racks for stock (decision 467).
//!
//! Every kind is in the house's metres and stands on y = 0 of its own level with its front toward +z. `partition` and
//! `cellar` take the colours of the house they belong to: `house` in their description is the seed of that house, and
//! `wealth` and `age` are the house's own.
mod cellar;
mod hatch;
mod parts;
mod partition;
mod rack;
mod stairs;
mod vault;

use crate::kinds::{Group, Kind};

/// The group of these kinds.
const G: Group = Group::Inside;
/// The woods a stair, a hatch or a rack may be of, the usual one first.
const WOOD: [&str; 4] = ["oak", "pine", "dark", "weathered"];

/// Adds the kinds of this file.
pub fn register(all: &mut Vec<Kind>) {
    all.push(partition::kind());
    all.push(stairs::kind());
    all.push(hatch::kind());
    all.push(hatch::lid_kind());
    all.push(cellar::kind());
    all.push(rack::kind());
}
