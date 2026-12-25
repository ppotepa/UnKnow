//! The place a person is shown at. The game moves people from step to step with no run-up; the picture goes after them,
//! so that their speed grows and falls by degrees and a bend in their way is round.

/// Of the way that is left, one step of the game passes one part in this many: a tenth of a second to settle.
const SETTLE: f64 = 6.0;
/// Nearer than this to its aim, in units, the place is on it: under a centimetre, less than a point of the picture.
const ARRIVED: f64 = 2.0;
/// Who moves by less than this in a step of the game, in units, goes no way.
const STILL: f64 = 0.25;

/// The place a person is shown at: it goes after the place they are at, a share of what is left with every step.
pub(super) struct Glide {
    /// In units, east and south.
    at: [f64; 2],
    rests: bool,
}

/// What a call of `follow` passed.
pub(super) struct Gone {
    /// Units passed.
    pub ground: f64,
    /// The way of the motion in degrees, 0 south and 90 east; none for one who barely moves.
    pub way: Option<f64>,
}

impl Glide {
    pub fn new(at: [f64; 2]) -> Glide {
        Glide { at, rests: true }
    }

    /// `steps` steps of the game toward `to`; never farther from it than `lag` units afterwards.
    pub fn follow(&mut self, to: [f64; 2], steps: u64, lag: f64) -> Gone {
        let from = self.at;
        for _ in 0..steps {
            self.at = [self.at[0] + (to[0] - self.at[0]) / SETTLE, self.at[1] + (to[1] - self.at[1]) / SETTLE];
        }
        let left = [to[0] - self.at[0], to[1] - self.at[1]];
        let off = left[0].hypot(left[1]);
        if off > lag {
            self.at = [to[0] - left[0] * lag / off, to[1] - left[1] * lag / off];
        } else if off < ARRIVED {
            self.at = to;
        }
        self.rests = self.at == to;
        let (east, south) = (self.at[0] - from[0], self.at[1] - from[1]);
        let ground = east.hypot(south);
        let way = (ground > STILL * steps as f64).then(|| east.atan2(south).to_degrees().rem_euclid(360.0));
        Gone { ground, way }
    }

    pub fn at(&self) -> [f64; 2] {
        self.at
    }

    /// It is where the person is.
    pub fn rests(&self) -> bool {
        self.rests
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gap(a: [f64; 2], b: [f64; 2]) -> f64 {
        (a[0] - b[0]).hypot(a[1] - b[1])
    }

    #[test]
    fn the_place_comes_to_rest_on_its_aim_and_no_step_passes_it() {
        let mut glide = Glide::new([0.0, 0.0]);
        let to = [100.0, 0.0];
        let mut before = 0.0;
        for _ in 0..39 {
            glide.follow(to, 1, 1000.0);
            assert!(glide.at()[0] >= before && glide.at()[0] <= to[0], "{:?}", glide.at());
            before = glide.at()[0];
        }
        assert_eq!(glide.at(), to);
        assert!(glide.rests());
        assert!(glide.follow(to, 1, 1000.0).way.is_none());
    }

    #[test]
    fn the_place_is_never_farther_than_the_lag_and_a_far_jump_is_followed_at_once() {
        let mut glide = Glide::new([0.0, 0.0]);
        for i in 1..50 {
            let to = [f64::from(i) * 20.0, f64::from(i) * 7.0];
            glide.follow(to, 1, 30.0);
            assert!(gap(glide.at(), to) <= 30.0 + 1e-9);
            assert!(!glide.rests());
        }
        let far = [10_000.0, 0.0];
        glide.follow(far, 0, 40.0);
        assert!((gap(glide.at(), far) - 40.0).abs() < 1e-9, "{:?}", glide.at());
    }

    #[test]
    fn from_rest_the_way_passed_in_a_step_grows() {
        let mut glide = Glide::new([0.0, 0.0]);
        let mut last = 0.0;
        for i in 1..10 {
            let gone = glide.follow([f64::from(i) * 3.0, 0.0], 1, 1000.0);
            assert!(gone.ground > last, "step {i}: {} after {last}", gone.ground);
            assert!(gone.way.is_some_and(|way| (way - 90.0).abs() < 1e-9), "step {i}: {:?}", gone.way);
            last = gone.ground;
        }
    }

    #[test]
    fn the_ground_is_the_length_of_the_way_shown_and_the_way_is_its_heading() {
        let mut glide = Glide::new([10.0, 10.0]);
        for steps in [1, 4, 2] {
            let before = glide.at();
            let gone = glide.follow([70.0, 70.0], steps, 1000.0);
            assert!((gone.ground - gap(before, glide.at())).abs() < 1e-9);
            assert!(gone.way.is_some_and(|way| (way - 45.0).abs() < 1e-9), "{:?}", gone.way);
        }
    }
}
