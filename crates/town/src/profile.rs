//! Profiles: named bundles of options that both binaries read (the owner's decision of 2026-12-16).
//!
//! `--profile NAME` supplies the defaults of the options it names; an option given on the command
//! line always wins, flag by flag. `full` is the complete game, `dev` is the behaviour from before
//! profiles existed (it adds nothing, so a run with `--profile dev` is a run with no profile), and
//! the other `dev-*` profiles ease the testing of one thing. The profile is expanded into plain
//! options before either binary reads its arguments, so the binaries have no second path.
//!
//! The table below is the one place the bundles are written; `docs/profiles.md` explains each.

/// The binary that reads the options. A flag only one of them knows is marked.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Binary {
    Game,
    Headless,
}

/// One option a profile supplies: its name, its value (empty for a switch without a value) and the
/// only binary that knows it, when not both.
#[derive(Clone, Copy, Debug)]
pub struct Flag {
    pub name: &'static str,
    pub value: &'static str,
    pub only: Option<Binary>,
}

const fn both(name: &'static str, value: &'static str) -> Flag {
    Flag { name, value, only: None }
}
const fn game(name: &'static str, value: &'static str) -> Flag {
    Flag { name, value, only: Some(Binary::Game) }
}
const fn headless(name: &'static str, value: &'static str) -> Flag {
    Flag { name, value, only: Some(Binary::Headless) }
}

/// A named bundle of options.
#[derive(Clone, Copy, Debug)]
pub struct Profile {
    pub name: &'static str,
    /// One line: what it is for.
    pub about: &'static str,
    pub flags: &'static [Flag],
}

/// The complete game's flags: the living world, organic speech, feelings, the small network with
/// the learning bandit, memory, belief about belief, a neurotic leader. In the game the levels of
/// cognitive detail (attention) follow the player; the headless run has no player, so it has none.
const FULL: &[Flag] = &[
    both("--living", "on"),
    both("--speech", "organic"),
    both("--affect", "on"),
    both("--will", "net"),
    both("--learn", "bandit"),
    both("--memory", "on"),
    both("--nested", "on"),
    both("--leader", "neurotic"),
    both("--organic", "all"),
    game("--attention", "on"),
    game("--lived", "60"),
];

/// Every profile, `full` first.
pub const PROFILES: &[Profile] = &[
    Profile { name: "full", about: "the complete game: living world, organic speech, feelings, net minds that learn, memory, belief about belief, a neurotic leader, attention around the player (game only)", flags: FULL },
    Profile { name: "dev", about: "the behaviour from before profiles: adds nothing to either binary's own defaults; every pin and golden runs on it", flags: &[] },
    Profile {
        name: "dev-talk",
        about: "to test the speech: dev with the living world on, organic speech and the speech measures",
        flags: &[both("--living", "on"), both("--speech", "organic"), headless("--speech-metrics", "")],
    },
    Profile {
        name: "dev-economy",
        about: "to test the ledger and food: dev with the living world on, old speech, no leader",
        flags: &[both("--living", "on"), both("--speech", "old"), both("--leader", "off")],
    },
    Profile {
        name: "dev-leader",
        about: "to test the chain and the tasks: dev with the living world on, a neurotic leader and the state line",
        flags: &[both("--living", "on"), both("--leader", "neurotic"), headless("--state", "")],
    },
    Profile {
        name: "dev-mind",
        about: "to test the minds: dev with net choice, the bandit learning, the state line and the person's reward",
        flags: &[both("--will", "net"), both("--learn", "bandit"), headless("--state", ""), headless("--person-reward", "")],
    },
    Profile {
        name: "dev-fast",
        about: "for quick iteration: full without the expensive parts (no net, no memory), attention on",
        flags: &[
            both("--living", "on"),
            both("--speech", "organic"),
            both("--affect", "on"),
            both("--nested", "on"),
            both("--leader", "neurotic"),
            both("--attention", "on"),
        ],
    },
];

impl Profile {
    /// The profile called `name`, or an error naming the valid ones.
    pub fn parse(name: &str) -> Result<&'static Profile, String> {
        PROFILES.iter().find(|p| p.name == name).ok_or_else(|| format!("unknown --profile {name}; use {}", Profile::names()))
    }

    /// The valid names, comma separated, for messages.
    pub fn names() -> String {
        PROFILES.iter().map(|p| p.name).collect::<Vec<_>>().join(", ")
    }

    /// The options this profile adds for `binary`, as arguments, leaving out any the user gave.
    pub fn args_for(&self, binary: Binary, given: &[String]) -> Vec<String> {
        let mut out = Vec::new();
        for f in self.flags.iter().filter(|f| f.only.is_none_or(|b| b == binary)) {
            if given.iter().any(|a| a == f.name) {
                continue;
            }
            out.push(f.name.to_string());
            if !f.value.is_empty() {
                out.push(f.value.to_string());
            }
        }
        out
    }
}

/// The profile the arguments ask for: `--profile NAME`, or `default` when none is given. A missing
/// or unknown name is an error.
pub fn profile_of(args: &[String], default: &str) -> Result<&'static Profile, String> {
    match args.iter().position(|a| a == "--profile") {
        None => Profile::parse(default),
        Some(i) => Profile::parse(args.get(i + 1).ok_or_else(|| format!("Missing value for --profile; use {}", Profile::names()))?),
    }
}

/// The arguments with `--profile NAME` taken out and the profile's options put in front, so that
/// each option given by hand stays and wins. `default` names the profile when none is asked for.
pub fn expand(args: &[String], default: &str, binary: Binary) -> Result<Vec<String>, String> {
    let profile = profile_of(args, default)?;
    let mut rest = args.to_vec();
    if let Some(i) = rest.iter().position(|a| a == "--profile") {
        rest.drain(i..=i + 1);
    }
    let mut out = profile.args_for(binary, &rest);
    out.extend(rest);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn a(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn names_parse_and_an_unknown_one_lists_the_valid() {
        for p in PROFILES {
            assert_eq!(Profile::parse(p.name).unwrap().name, p.name);
        }
        let e = Profile::parse("fast").unwrap_err();
        assert!(e.starts_with("unknown --profile fast; use full, dev, "), "{e}");
        assert!(e.contains("dev-talk") && e.contains("dev-fast"));
        assert!(profile_of(&a(&["--profile"]), "dev").unwrap_err().contains("Missing value"));
    }

    #[test]
    fn dev_adds_nothing_and_full_is_the_default_where_asked() {
        assert!(expand(&a(&["--seed", "2"]), "dev", Binary::Headless).unwrap() == a(&["--seed", "2"]));
        assert!(expand(&a(&["--profile", "dev", "--seed", "2"]), "full", Binary::Game).unwrap() == a(&["--seed", "2"]));
        let full = expand(&a(&[]), "full", Binary::Game).unwrap();
        assert!(full.windows(2).any(|w| w == ["--will", "net"]) && full.windows(2).any(|w| w == ["--attention", "on"]));
        assert_eq!(profile_of(&a(&[]), "full").unwrap().name, "full");
    }

    #[test]
    fn an_explicit_option_beats_the_profile() {
        let args = expand(&a(&["--profile", "full", "--will", "rules", "--speech", "old"]), "dev", Binary::Headless).unwrap();
        assert_eq!(args.iter().filter(|x| *x == "--will").count(), 1);
        assert!(args.windows(2).any(|w| w == ["--will", "rules"]) && args.windows(2).any(|w| w == ["--speech", "old"]));
        assert!(args.windows(2).any(|w| w == ["--leader", "neurotic"]), "the rest of the profile stays");
    }

    #[test]
    fn a_flag_only_one_binary_knows_is_left_out_of_the_other() {
        let game = expand(&a(&["--profile", "dev-mind"]), "dev", Binary::Game).unwrap();
        assert!(!game.iter().any(|x| x == "--state" || x == "--person-reward"));
        let head = expand(&a(&["--profile", "dev-mind"]), "dev", Binary::Headless).unwrap();
        assert!(head.iter().any(|x| x == "--state") && head.iter().any(|x| x == "--person-reward"));
        let head_full = expand(&a(&["--profile", "full"]), "dev", Binary::Headless).unwrap();
        assert!(!head_full.iter().any(|x| x == "--attention"), "no player, no attention in a headless full");
    }

    /// The matrix of organic features by profile: default, `all`, only `worldgraph`, `dev`, `full`, an explicit override.
    /// What a profile gives is read back through `Organic::from_args`, the way the binaries read it.
    #[test]
    fn the_organic_features_follow_the_profile_and_an_explicit_option_beats_it() {
        use crate::features::Organic;
        let read = |args: &[&str], default: &str, bin: Binary| Organic::from_args(&expand(&a(args), default, bin).unwrap()).unwrap();
        // No profile at all (the `dev` default) and `--profile dev`: nothing on, whatever the binary.
        for bin in [Binary::Game, Binary::Headless] {
            assert_eq!(read(&[], "dev", bin), Organic::default());
            assert_eq!(read(&["--profile", "dev"], "full", bin), Organic::default());
            // `full` is `--organic all`, the graph of the world and the peeling of the player's words included.
            let full = read(&["--profile", "full"], "dev", bin);
            assert_eq!(full, Organic::all());
            assert!(full.worldgraph && full.peel);
        }
        // The other `dev-*` profiles name no organic feature.
        for p in PROFILES.iter().filter(|p| p.name.starts_with("dev")) {
            assert_eq!(read(&["--profile", p.name], "dev", Binary::Headless), Organic::default(), "{}", p.name);
        }
        // An explicit `--organic` beats the profile, flag by flag: `full` with only the graph is only the graph.
        let only = read(&["--profile", "full", "--organic", "worldgraph"], "dev", Binary::Headless);
        assert_eq!(only.enabled_names().collect::<Vec<_>>(), ["worldgraph"]);
        assert_eq!(read(&["--profile", "full", "--organic", "none"], "dev", Binary::Game), Organic::default());
        let args = expand(&a(&["--profile", "full", "--organic", "turns"]), "dev", Binary::Game).unwrap();
        assert_eq!(args.iter().filter(|x| *x == "--organic").count(), 1);
        // A profile's `--organic` is an option of the run, not a mode of answering or an app profile: the other
        // options of `full` stay.
        assert!(args.windows(2).any(|w| w == ["--speech", "organic"]));
    }
}
