//! Which mind configuration is used, and its version name.

use super::*;

/// Who chooses.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    /// The rules alone; no mind is stepped.
    Rules,
    /// The rules' score plus the net's.
    Net,
    /// The rules decide; the net's preference is only counted.
    Compare,
}

/// How the minds are made and used.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Config {
    pub mode: Mode,
    pub profile: Profile,
    pub learner: Learner,
    pub mask: Mask,
    /// The most score points the net may add or subtract, 0 to 40.
    pub net_max: u8,
    /// Trained readout weights (packet 7S8), or none for the untrained net. `Minds::try_new`
    /// refuses weights made for another profile or seed. Held for the whole run, so it is a
    /// leaked reference (`Config::trained`) and the config stays `Copy`.
    pub weights: Option<&'static Weights>,
}

impl Config {
    /// The rules alone.
    pub fn rules() -> Config {
        Config { mode: Mode::Rules, profile: Profile::P64, learner: Learner::Off, mask: Mask::none(), net_max: 0, weights: None }
    }

    /// The same configuration with trained weights (packet 7S8). The weights are leaked: one table per run.
    pub fn trained(self, w: Weights) -> Config {
        Config { weights: Some(Box::leak(Box::new(w))), ..self }
    }

    /// The configuration the headless options ask for: P64, nothing masked, `net_max` 20,
    /// and a bandit learner when `bandit` is set.
    pub fn with(mode: Mode, bandit: bool) -> Config {
        let learner = if bandit { Learner::Bandit { rate: Fx(1 << 14) } } else { Learner::Off };
        Config { mode, profile: Profile::P64, learner, mask: Mask::none(), net_max: 20, weights: None }
    }

    /// A stable identity of the configuration, such as `town-net-1/P64/bandit/max20/hash1a2b3c4d`.
    pub fn version(&self) -> String {
        self.version_with(false)
    }

    /// The identity with the affect features in use: the config version is 2 instead of 1.
    pub fn version_with(&self, affect: bool) -> String {
        let n = if affect { 2 } else { 1 };
        let mode = match self.mode {
            Mode::Rules => return "town-rules-1".to_string(),
            Mode::Net => "net",
            Mode::Compare => "compare",
        };
        let p = self.profile;
        let name = if p == Profile::P64 { "P64" } else if p == Profile::P128 { "P128" } else if p == Profile::P256 { "P256" } else { "custom" };
        let learn = match self.learner {
            Learner::Off => "off",
            Learner::Bandit { .. } => "bandit",
            Learner::Td { .. } => "td",
        };
        let mut h = Hash64::new();
        h.u16(p.units).u8(p.degree).u16(p.inputs).u16(p.outputs);
        let rest = format!("{:?}{:?}", self.mask, self.learner);
        h.bytes(rest.as_bytes());
        let w = self.weights.map_or(String::new(), |w| format!("/weights{:016x}", w.hash()));
        format!("town-{mode}-{n}/{name}/{learn}/max{}/hash{:08x}{w}", self.net_max, h.finish() >> 32)
    }
}
