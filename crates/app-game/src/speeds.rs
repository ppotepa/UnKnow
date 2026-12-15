//! The game's rates, each a setting of its own (packet 7G5). Every rate starts at today's value, so
//! ordinary play and every picture are unchanged. The developer keys change them, and only with
//! `--dev`: 8 the simulation, 7 the player's walk, 6 the animation, 5 the drawing, 0 the developer view.
//!
//! What the engine ties together, and why the rates are not split further: the world's clock, the
//! minds and the villagers' walks all advance in one call (`town::advance`), so they share the
//! simulation rate. F4 (fast time) is the existing ordinary mode and stays as it is.

use crate::game::Game;

/// One of the rates a developer can change.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Rate {
    /// The simulation: the world's clock, minds and villagers. 0 stops the world.
    Simulation,
    /// The player's walk, on top of the run key and fast time.
    Player,
    /// The animation: the frame counter that drives figures, signs and the walk cycle advances on every
    /// 1, 2 or 4 frames.
    Animation,
    /// The drawing: a frame is drawn on every 1, 2 or 4 frames; the game steps on every frame.
    Drawing,
}

impl Rate {
    pub const ALL: [Rate; 4] = [Rate::Simulation, Rate::Player, Rate::Animation, Rate::Drawing];

    /// The values a key steps through, from the default first.
    pub fn values(self) -> &'static [u32] {
        match self {
            Rate::Simulation => &[1, 2, 4, 0],
            Rate::Player | Rate::Animation | Rate::Drawing => &[1, 2, 4],
        }
    }

    /// The name shown in the developer's corner line.
    pub fn name(self) -> &'static str {
        match self {
            Rate::Simulation => "sim",
            Rate::Player => "player",
            Rate::Animation => "anim",
            Rate::Drawing => "draw",
        }
    }

    /// The developer key that changes this rate.
    pub fn key(self) -> char {
        match self {
            Rate::Simulation => '8',
            Rate::Player => '7',
            Rate::Animation => '6',
            Rate::Drawing => '5',
        }
    }

    fn index(self) -> usize {
        self as usize
    }

    /// The text of a value in the corner line: "x2" for the speed of a rate, "1/2" for a slowed one.
    fn show(self, v: u32) -> String {
        match self {
            Rate::Simulation => format!("x{v}"),
            Rate::Player => format!("x{v}"),
            Rate::Animation => format!("1/{v}"),
            Rate::Drawing => format!("1/{v}"),
        }
    }
}

/// The values of every rate. Not part of the game's state: nothing here is in the hash.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Speeds {
    values: [u32; 4],
}

impl Default for Speeds {
    fn default() -> Self {
        Speeds { values: [1; 4] }
    }
}

impl Speeds {
    pub fn of(&self, rate: Rate) -> u32 {
        self.values[rate.index()]
    }

    /// Sets a rate; a value the rate does not offer is kept as it was.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn set(&mut self, rate: Rate, v: u32) {
        if rate.values().contains(&v) {
            self.values[rate.index()] = v;
        }
    }

    /// The next value of a rate in its cycle.
    pub fn next(&mut self, rate: Rate) {
        let values = rate.values();
        let at = values.iter().position(|&v| v == self.of(rate)).unwrap_or(0);
        self.values[rate.index()] = values[(at + 1) % values.len()];
    }

    /// The corner line: every rate and its value, e.g. "sim x1  player x1  anim 1/1  draw 1/1".
    pub fn line(&self) -> String {
        Rate::ALL.iter().map(|&r| format!("{} {}", r.name(), r.show(self.of(r)))).collect::<Vec<_>>().join("  ")
    }
}

impl Game {
    /// Whether the game was started with `--dev`. Without it no developer key does anything.
    pub fn dev(&self) -> bool {
        self.dev
    }

    /// Whether the developer view (collisions, paths, points, ids, seed, timings) is on.
    pub fn developer_view(&self) -> bool {
        self.dev && self.dev_view
    }

    pub fn speeds(&self) -> Speeds {
        self.speeds
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn speed_of(&self, rate: Rate) -> u32 {
        self.speeds.of(rate)
    }

    /// Sets a rate to a value it offers (a test or a probe; the keys step through the values instead).
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn set_speed(&mut self, rate: Rate, v: u32) {
        self.speeds.set(rate, v);
    }

    /// Moves a rate to its next value.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn cycle_speed(&mut self, rate: Rate) {
        self.speeds.next(rate);
    }

    /// A developer key typed in the world. True when it was taken; always false without `--dev`
    /// or while the free line has the keys (the caller checks that).
    pub fn developer_key(&mut self, c: char) -> bool {
        if !self.dev {
            return false;
        }
        if c == '0' {
            self.dev_view = !self.dev_view;
            return true;
        }
        match Rate::ALL.iter().find(|r| r.key() == c) {
            Some(&rate) => {
                self.cycle_speed(rate);
                true
            }
            None => false,
        }
    }
}
