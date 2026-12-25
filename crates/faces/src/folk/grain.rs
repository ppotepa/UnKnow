//! The beat of the figures: every figure is another picture on it and the same between two, whatever it does.

/// Cycles of serving before the first comes again: each round of it is another movement.
pub(super) const SERVED: u8 = 4;

/// How the time of the figures is told.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Grain {
    /// Pictures of a figure in a second, at least one. On every beat a figure is another picture and between two it is
    /// the same: its pose in whatever it does, the way it faces and what it passes from.
    pub fps: u8,
    /// Steps a cycle of the legs is told in: the ground of a pose is within half of one of the ground passed.
    pub stride: u8,
    /// Cycles of what stands still (idle, talk, listen and the like) before the first comes again.
    pub rounds: u8,
    /// Between two beats a figure keeps its place, so that a foot that stands stays where it stands. If not, its place
    /// goes on with every step of the game, in the pose it has.
    pub planted: bool,
}

/// The grain of a crowd unless it is told another.
pub const GRAIN: Grain = Grain { fps: 8, stride: 24, rounds: 2, planted: true };

impl Grain {
    /// The beat a time in seconds falls in.
    pub(super) fn beat(self, clock: f64) -> i64 {
        (clock * f64::from(self.fps.max(1)) + 1e-6).floor() as i64
    }
}
