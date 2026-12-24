//! The second half of the things of the street.
#[path = "b_boards.rs"]
mod boards;
#[path = "b_carry.rs"]
mod carry;
#[path = "b_garden.rs"]
mod garden;
#[path = "b_hives.rs"]
mod hives;
#[path = "b_pots.rs"]
mod pots;
#[path = "b_water.rs"]
mod water_things;
#[path = "b_yard.rs"]
mod yard;

use crate::kinds::Kind;

/// Adds the kinds of the second half, in the mock-up's order.
pub fn register(all: &mut Vec<Kind>) {
    yard::register(all);
    all.push(boards::notice_kind());
    all.push(water_things::trough_kind());
    all.push(water_things::washing_kind());
    all.push(boards::signpost_kind());
    all.push(hives::beehive_kind());
    all.push(hives::hay_kind());
    all.push(pots::pots_kind());
    all.push(pots::ladder_kind());
    all.push(pots::wheel_kind());
    all.push(carry::awning_kind());
    all.push(carry::crates_kind());
    all.push(carry::wheelbarrow_kind());
    all.push(garden::boardtable_kind());
    all.push(garden::garden_kind());
    all.push(garden::arch_kind());
}
