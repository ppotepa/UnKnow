//! Command-line parsing for a headless simulation run.

use super::{leader_run, save};
use world::Params;

/// `WHO:DAY` of `--plant-rumour` and `--plant-false`.
fn plant_arg(word: &str, flag: &str) -> std::io::Result<(u32, u32)> {
    let bad = || std::io::Error::other(format!("{flag} needs WHO:DAY, a person number and a day from 1"));
    let (who, day) = word.split_once(':').ok_or_else(bad)?;
    let (who, day) = (who.parse::<u32>().map_err(|_| bad())?, day.parse::<u32>().map_err(|_| bad())?);
    if day == 0 { return Err(bad()); }
    Ok((who, day))
}

/// Removes `flag word` from the arguments and returns the word.
pub(super) fn take_word(args: &mut Vec<String>, flag: &str) -> std::io::Result<Option<String>> {
    let Some(at) = args.iter().position(|a| a == flag) else { return Ok(None) };
    if args.get(at + 1).is_none_or(|word| word.starts_with("--")) {
        return Err(std::io::Error::other(format!("missing value for {flag}")));
    }
    let word = args.remove(at + 1);
    args.remove(at);
    Ok(Some(word))
}

/// The resources `--without` takes away (comma separated); none when absent.
pub(super) fn without_flag(word: Option<&str>) -> std::io::Result<Vec<town::living::Without>> {
    let Some(word) = word else { return Ok(Vec::new()) };
    word.split(',')
        .map(|w| town::living::Without::parse(w).ok_or_else(|| std::io::Error::other(format!("unknown --without {w:?}; use axe, spade, food or wood, comma separated"))))
        .collect()
}

/// The scenario `--scenario` asks for; the ordinary town when absent.
pub(super) fn scenario_flag(word: Option<&str>) -> std::io::Result<world::Scenario> {
    match word {
        None | Some("town") => Ok(world::Scenario::Town),
        Some("road") => Ok(world::Scenario::Road),
        Some("towns") => Ok(world::Scenario::Towns),
        Some(other) => Err(std::io::Error::other(format!("unknown --scenario {other}; use town, road or towns"))),
    }
}

/// `on` or `off` (off when absent) for a switch with a word.
pub(super) fn on_off(word: Option<&str>, flag: &str) -> std::io::Result<bool> {
    match word {
        None | Some("off") => Ok(false),
        Some("on") => Ok(true),
        Some(other) => Err(std::io::Error::other(format!("unknown {flag} {other}; use off or on"))),
    }
}

/// Whether `--affect` asks for the affect model; off when absent.
pub(super) fn affect_flag(word: Option<&str>) -> std::io::Result<bool> {
    match word {
        None | Some("off") => Ok(false),
        Some("on") => Ok(true),
        Some(other) => Err(std::io::Error::other(format!("unknown --affect {other}; use off or on"))),
    }
}

/// Whether `--affect` asks for the affect model; on when absent (2S1), `--affect off` turns it off.
pub(super) fn affect_model_flag(word: Option<&str>) -> std::io::Result<bool> {
    match word {
        None => Ok(true),
        Some(w) => affect_flag(Some(w)),
    }
}

/// The minds the options ask for; `None` when the rules alone choose and nothing learns.
pub(super) fn minds_config(will: Option<&str>, learn: Option<&str>) -> std::io::Result<Option<town::minds::Config>> {
    use town::minds::{Config, Mode};
    let mode = match will {
        None | Some("rules") => Mode::Rules,
        Some("net") => Mode::Net,
        Some("compare") => Mode::Compare,
        Some(other) => return Err(std::io::Error::other(format!("unknown --will {other}; use rules, net or compare"))),
    };
    let bandit = match learn {
        None | Some("off") => false,
        Some("bandit") => true,
        Some(other) => return Err(std::io::Error::other(format!("unknown --learn {other}; use off or bandit"))),
    };
    if mode == Mode::Rules {
        return Ok(None);
    }
    Ok(Some(Config::with(mode, bandit)))
}

pub(super) struct Options {
    pub(super) params: Params,
    pub(super) days: u32,
    pub(super) log_path: Option<String>,
    pub(super) record_path: Option<String>,
    pub(super) record_run_path: Option<String>,
    pub(super) train_log_path: Option<String>,
    pub(super) weights_path: Option<String>,
    pub(super) leader_word: Option<String>,
    pub(super) remove_person: Option<String>,
    pub(super) newcomer: Option<String>,
    pub(super) integration_word: Option<String>,
    pub(super) script: Option<String>,
    pub(super) resume: Option<String>,
    pub(super) speech_log_path: Option<String>,
    pub(super) predict_log_path: Option<String>,
    pub(super) pairs_path: Option<String>,
    pub(super) events_path: Option<String>,
    pub(super) fixture_word: Option<String>,
    pub(super) retain: bool,
    pub(super) timing: bool,
    pub(super) lingua_choose: bool,
    pub(super) speech_metrics: bool,
    pub(super) probing: bool,
    pub(super) swap: bool,
    pub(super) middle: bool,
    pub(super) player_script: bool,
    pub(super) plant_rumour: Option<(u32, u32)>,
    pub(super) plant_false: Option<(u32, u32)>,
    pub(super) memory_cap: Option<usize>,
    pub(super) minds: Option<town::minds::Config>,
    pub(super) scenario: world::Scenario,
    pub(super) save_at: Option<(u64, String)>,
    pub(super) without: Vec<town::living::Without>,
    pub(super) fixture: Option<(bool, bool)>,
    pub(super) opts: save::Options,
}

impl Options {
    pub(super) fn parse(mut args: Vec<String>) -> std::io::Result<Self> {
        let mut params = Params::default();
        let mut days = 7u32;
        let mut log_path: Option<String> = None;
        let mut record_path: Option<String> = None;
        let mut record_run_path: Option<String> = None;
        // `--profile NAME` (default dev: the measuring tool keeps its own defaults) puts the profile's options in
        // front of the others; an option given by hand wins.
        args = town::profile::expand(&args, "dev", town::profile::Binary::Headless).map_err(std::io::Error::other)?;
        let retain = args.iter().any(|a| a == "--retain-log");
        args.retain(|a| a != "--retain-log");
        let state_on = args.iter().any(|a| a == "--state");
        args.retain(|a| a != "--state");
        let train_log_path = take_word(&mut args, "--train-log")?;
        let weights_path = take_word(&mut args, "--weights")?;
        let person_on = args.iter().any(|a| a == "--person-reward");
        args.retain(|a| a != "--person-reward");
        let mut leader_word = take_word(&mut args, "--leader")?;
        let chain_on = on_off(take_word(&mut args, "--chain")?.as_deref(), "--chain")?;
        let council_n = take_word(&mut args, "--council")?
            .map(|w| w.parse::<usize>().ok().filter(|n| (2..=9).contains(n)).ok_or_else(|| std::io::Error::other("--council needs a number of members from 2 to 9")))
            .transpose()?;
        // The chain is the leader's: `--chain on` and `--council N` make one with the neurotic leader unless `--leader` says otherwise.
        if (chain_on || council_n.is_some()) && leader_word.is_none() {
            leader_word = Some("neurotic".to_string());
        }
        let plant_rumour = take_word(&mut args, "--plant-rumour")?.map(|w| plant_arg(&w, "--plant-rumour")).transpose()?;
        let plant_false = take_word(&mut args, "--plant-false")?.map(|w| plant_arg(&w, "--plant-false")).transpose()?;
        let remove_person = take_word(&mut args, "--remove-person")?;
        let newcomer = take_word(&mut args, "--newcomer")?;
        let no_talk = args.iter().any(|a| a == "--no-talk");
        args.retain(|a| a != "--no-talk");
        let memory_cap = take_word(&mut args, "--memory-cap")?
            .map(|w| w.parse::<usize>().ok().filter(|&n| n > 0).ok_or_else(|| std::io::Error::other("--memory-cap needs a number of beliefs, 1 or more")))
            .transpose()?;
        let integration_word = take_word(&mut args, "--integration")?;
        let leader_kind = leader_run::parse_kind(leader_word.as_deref()).map_err(std::io::Error::other)?;
        let leader_change = take_word(&mut args, "--leader-change")?.map(|w| w.parse::<u32>().map_err(|_| std::io::Error::other("--leader-change needs a day number"))).transpose()?;
        let memory_word = take_word(&mut args, "--memory")?;
        let memory_on = match memory_word.as_deref() { None | Some("off") => false, Some("on") => true, Some(o) => return Err(std::io::Error::other(format!("unknown --memory {o}; use off or on"))) };
        let nested_on = on_off(take_word(&mut args, "--nested")?.as_deref(), "--nested")?;
        let attention_on = on_off(take_word(&mut args, "--attention")?.as_deref(), "--attention")?;
        let organic = match take_word(&mut args, "--organic")? {
            None => town::features::Organic::default(),
            Some(list) => town::features::Organic::parse(&list).map_err(std::io::Error::other)?,
        };
        let collective_on = args.iter().any(|a| a == "--collective");
        args.retain(|a| a != "--collective");
        let timing = args.iter().any(|a| a == "--timing");
        args.retain(|a| a != "--timing");
        let lingua_choose = args.iter().any(|a| a == "--lingua-choose");
        args.retain(|a| a != "--lingua-choose");
        let speech_metrics = args.iter().any(|a| a == "--speech-metrics");
        args.retain(|a| a != "--speech-metrics");
        let group_conversations = args.iter().any(|a| a == "--group-conversations");
        args.retain(|a| a != "--group-conversations");
        let (will, learn) = (take_word(&mut args, "--will")?, take_word(&mut args, "--learn")?);
        let minds = minds_config(will.as_deref(), learn.as_deref())?;
        let affect = affect_model_flag(take_word(&mut args, "--affect")?.as_deref())?;
        let scenario = scenario_flag(take_word(&mut args, "--scenario")?.as_deref())?;
        let culture = affect_flag(take_word(&mut args, "--culture")?.as_deref()).map_err(|_| std::io::Error::other("unknown --culture; use off or on"))?;
        let probing = args.iter().any(|a| a == "--probe");
        args.retain(|a| a != "--probe");
        let swap = args.iter().any(|a| a == "--swap-starts");
        args.retain(|a| a != "--swap-starts");
        let middle = args.iter().any(|a| a == "--middle");
        args.retain(|a| a != "--middle");
        let script = take_word(&mut args, "--script")?;
        let player_script = match take_word(&mut args, "--player-script")?.as_deref() {
            None => false,
            Some("all") => true,
            Some(_) => return Err(std::io::Error::other("unknown --player-script; use all")),
        };
        let resume = take_word(&mut args, "--resume")?;
        let save_at = match args.iter().position(|a| a == "--save-at") {
            None => None,
            Some(at) if args.get(at + 1..at + 3).is_some_and(|values| values.iter().all(|word| !word.starts_with("--"))) => {
                let path = args.remove(at + 2);
                let when = args.remove(at + 1);
                args.remove(at);
                Some((save::parse_at(&when).map_err(std::io::Error::other)?, path))
            }
            Some(_) => return Err(std::io::Error::other("--save-at needs DAY:HH:MM and a path")),
        };
        let without = without_flag(take_word(&mut args, "--without")?.as_deref())?;
        let speech = match take_word(&mut args, "--speech")?.as_deref() {
            None => town::organic::SpeechMode::Old,
            Some(w) => town::organic::SpeechMode::parse(w).ok_or_else(|| std::io::Error::other("unknown --speech; use old or organic"))?,
        };
        let speech_log_path = take_word(&mut args, "--speech-log")?;
        let predict_log_path = take_word(&mut args, "--predict-log")?;
        let pairs_path = take_word(&mut args, "--pairs")?;
        let events_path = take_word(&mut args, "--events")?;
        let fixture_word = take_word(&mut args, "--fixture")?;
        let fixture = match fixture_word.as_deref() {
            None => None,
            Some(w @ ("flour" | "flour-no-player" | "flour-far" | "flour-far-no-player")) => Some((w == "flour" || w == "flour-far", w.starts_with("flour-far"))),
            Some(_) => return Err(std::io::Error::other("unknown --fixture; use flour, flour-no-player, flour-far or flour-far-no-player")),
        };
        let living = affect_flag(take_word(&mut args, "--living")?.as_deref())? || scenario == world::Scenario::Road || script.is_some() || player_script;
        params.scenario = scenario;
        let opts = save::Options {
            will: will.clone().unwrap_or_else(|| "rules".into()),
            learn: learn.clone().unwrap_or_else(|| "off".into()),
            affect,
            living,
            group: group_conversations,
            culture,
            visitor: script.is_some(),
            speech: speech == town::organic::SpeechMode::Organic,
            features: save::Features {
                memory: memory_on, nested: nested_on, organic, leader: leader_kind, leader_change, council: council_n,
                state: state_on, collective: collective_on, attention: attention_on, person_reward: person_on, no_talk,
            },
        };
        while !args.is_empty() {
            let flag = args.remove(0);
            let value = |args: &mut Vec<String>| {
                if args.first().is_none_or(|word| word.starts_with("--")) {
                    Err(std::io::Error::other(format!("missing value for {flag}")))
                } else {
                    Ok(args.remove(0))
                }
            };
            let number = |args: &mut Vec<String>| {
                value(args)?.parse::<u64>().map_err(|_| std::io::Error::other(format!("{flag} needs a number")))
            };
            match flag.as_str() {
                "--seed" => params.seed = number(&mut args)?,
                "--size" => params.size = number(&mut args)?.clamp(32, 128) as u16,
                "--people" => params.people = number(&mut args)?.clamp(1, 200) as u16,
                "--days" => days = number(&mut args)?.clamp(1, 10_000) as u32,
                "--log" => log_path = Some(value(&mut args)?),
                "--record" => record_path = Some(value(&mut args)?),
                "--record-run" => record_run_path = Some(value(&mut args)?),
                _ => return Err(std::io::Error::other(format!("unknown option {flag}"))),
            }
        }
        Ok(Self {
            params, days, log_path, record_path, record_run_path, train_log_path, weights_path, leader_word,
            remove_person, newcomer, integration_word, script, resume, speech_log_path, predict_log_path,
            pairs_path, events_path, fixture_word, retain, timing, lingua_choose, speech_metrics,
            probing, swap, middle, player_script, plant_rumour, plant_false, memory_cap, minds, scenario,
            save_at, without, fixture, opts,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> std::io::Result<Options> {
        Options::parse(args.iter().map(|arg| (*arg).into()).collect())
    }

    #[test]
    fn invalid_arguments_are_rejected_before_setup() {
        for (args, expected) in [
            (&["--days"][..], "missing value for --days"),
            (&["--seed", "x"][..], "--seed needs a number"),
            (&["--events", "--days", "1"][..], "missing value for --events"),
            (&["--log", "new.log", "--bogus"][..], "unknown option --bogus"),
            (&["--save-at", "1:08:00", "--seed", "1"][..], "--save-at needs"),
        ] {
            assert!(parse(args).err().unwrap().to_string().contains(expected), "{args:?}");
        }
    }

    #[test]
    fn an_explicit_option_still_overrides_the_profile() {
        let run = parse(&["--profile", "full", "--living", "off", "--days", "1", "--seed", "7"]).unwrap();
        assert!(!run.opts.living);
        assert_eq!((run.days, run.params.seed), (1, 7));
    }
}
