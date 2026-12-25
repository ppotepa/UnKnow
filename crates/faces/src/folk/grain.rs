//! How finely the time of a pose is told apart: finely near the player, coarsely far from them.

/// Cycles of serving before the first comes again: each round of it is another movement.
pub const SERVED: u8 = 4;

/// How finely the time of a pose is told apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Grain {
    /// Poses to a cycle of the legs.
    pub stride: u8,
    /// Poses to a cycle of work and of serving.
    pub looped: u8,
    /// Poses to a cycle of what stands still: idle, talk, listen and the like.
    pub still: u8,
    /// Cycles of what stands still before the first comes again.
    pub rounds: u8,
    /// Shares of a passing that are told apart, of sixteen: 4 or 8.
    pub shares: u8,
}

/// The grain of who is near the player.
pub const NEAR: Grain = Grain { stride: 24, looped: 16, still: 16, rounds: 2, shares: 8 };
/// The grain of who is far from them.
pub const FAR: Grain = Grain { stride: 12, looped: 8, still: 4, rounds: 2, shares: 4 };
