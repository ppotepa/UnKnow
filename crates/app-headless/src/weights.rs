//! `--weights FILE` (packet 7S8): the trained readout weights of `mind-train`, loaded into the minds of a run.
//! Off by default; needs `--will net` or `--will compare`; refused when made for another seed or profile.

use town::minds::{Config, Minds, Weights};

/// The minds with the trained weights of `path`; refuses an unreadable or damaged file, and one made
/// for another profile or for a seed other than the run's.
pub fn with_weights(cfg: Config, path: &str, seed: u64) -> std::io::Result<Config> {
    let text = std::fs::read_to_string(path).map_err(|e| std::io::Error::other(format!("--weights {path}: {e}")))?;
    let w = Weights::decode(&text).map_err(|e| std::io::Error::other(format!("--weights {path}: {}", e.0)))?;
    let cfg = cfg.trained(w);
    // The same check Minds::try_new makes, so the error comes before any world is built.
    Minds::try_new(cfg, seed, 1).map_err(|e| std::io::Error::other(format!("--weights {path}: {e}")))?;
    Ok(cfg)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::journal::Journal;
    use crate::Town;
    use town::minds::Mode;

    fn run(seed: u64, cfg: Config, days: u32) -> u64 {
        let params = world::Params { seed, size: 44, people: 16, ..world::Params::default() };
        let mut town = Town::new(&params, Journal::on("test "), None);
        town.life.set_minds(Minds::new(cfg, seed, 16));
        town.enable_living();
        town.enable_state();
        town.run_days(days);
        town.hash()
    }

    /// Weights for `seed`: the net's own readout nudged, so they differ from the untrained net.
    fn weights(seed: u64) -> Weights {
        let profile = mind::Profile { inputs: 138, ..mind::Profile::P64 };
        let prior = mind::Topology::build(profile, seed).readout().iter().enumerate().map(|(i, v)| kernel::Fx(v.0 + ((i as i32 * 7919) % 2001 - 1000) * 20)).collect();
        Weights { profile, seed, prior }
    }

    #[test]
    fn no_weights_is_the_run_it_always_was() {
        // Pins taken on the build before this packet (main at 7S5): seeds 1 to 3, 10 days, small town, state on.
        for (seed, mode, want) in PINS {
            assert_eq!(run(*seed, Config::with(*mode, false), 10), *want, "seed {seed}");
        }
    }

    #[test]
    fn a_wrong_seed_file_is_refused_with_a_message() {
        let dir = std::env::temp_dir().join(format!("w7s8-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("w.txt");
        std::fs::write(&path, weights(1).encode()).unwrap();
        let p = path.to_str().unwrap();
        let cfg = Config::with(Mode::Net, false);
        assert!(with_weights(cfg, p, 1).is_ok());
        let e = with_weights(cfg, p, 2).unwrap_err().to_string();
        assert!(e.contains("another profile or seed") && e.contains("seed 1") && e.contains("seed 2"), "{e}");
        assert!(with_weights(cfg, "no/such/file", 1).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_same_weights_twice_give_the_same_run() {
        let cfg = Config::with(Mode::Net, false).trained(weights(2));
        let (a, b) = (run(2, cfg, 6), run(2, cfg, 6));
        assert_eq!(a, b);
        assert_eq!(cfg.version(), Config::with(Mode::Net, false).trained(weights(2)).version());
        assert!(cfg.version().contains("/weights"), "{}", cfg.version());
    }

    const PINS: &[(u64, Mode, u64)] = &[
        (1, Mode::Net, 0x68413252271b8b96),
        (1, Mode::Compare, 0xa418b668194fc7f1),
        (2, Mode::Net, 0x509e25498f9e5147),
        (2, Mode::Compare, 0x06f8130af126a547),
        (3, Mode::Net, 0x71ad87d7b8d91f95),
        (3, Mode::Compare, 0xa03d0839a03caad3),
    ];
}
