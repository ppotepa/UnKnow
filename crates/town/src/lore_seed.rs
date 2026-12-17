//! Organic resident knowledge seeding into `know::Minds` (stage 9, 9S1b/9S2).
use kernel::GameTime;
use know::Minds;
use world::World;

/// Seeds each resident's `Minds` with organic beliefs about their own trade/workplace and the trades,
/// workplaces, homes and goods of neighbours they have actually met (`familiarity > 0`).
pub fn seed_residents(_minds: &mut Minds, _world: &World, _now: GameTime) {}
