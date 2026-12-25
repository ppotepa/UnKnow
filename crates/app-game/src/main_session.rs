//! Starting a session from the options: the chronicle file, the run line, the research options and the setup of the game.

use super::*;
use super::options::{Options, speech_of, living_on, switch_of, time_scale_of, args};

/// The simulation starts at 06:00; the demo starts at noon.
pub(super) const NOON: u32 = 6 * 3600;

/// Where the chronicle of a run goes: `--log PATH` (named, so `true` is false: it is written over as asked), or for a
/// windowed run the default name under `logs/` (`true`: the name is only a base, reserved by [`open_log`]); nowhere with
/// `--no-log`.
pub(super) fn log_path(o: &Options, windowed: bool) -> Option<(String, bool)> {
    if o.no_log {
        return None;
    }
    match &o.log {
        Some(path) => Some((path.clone(), false)),
        None => windowed.then(|| (journal::LogFile::default_path(o.seed), true)),
    }
}

/// Opens the chronicle file chosen by [`log_path`]. A named file must not be the decision file and is written over as
/// asked; a default name is reserved without truncating a file that exists, with a numbered suffix when it is taken.
/// `others` are the other outputs of the run (the decision file, the probe's log).
pub(super) fn open_log(target: Option<&(String, bool)>, others: &[&str]) -> std::io::Result<Option<journal::LogFile>> {
    match target {
        None => Ok(None),
        Some((path, false)) => {
            for other in others {
                journal::separate_outputs(Some(path), Some(other))?;
            }
            journal::LogFile::create(path).map(Some)
        }
        Some((base, true)) => journal::LogFile::create_unique_among(base, others).map(Some),
    }
}

/// Checks every explicit output of the run against the others before the first of them is opened: the named chronicle,
/// the decision file and the probe's log. A default chronicle name is not here: it is reserved by [`open_log`] around them.
pub(super) fn check_outputs(log: Option<&(String, bool)>, record: Option<&str>, probe_log: Option<&str>) -> std::io::Result<()> {
    let mut named: Vec<(&str, &str)> = Vec::new();
    if let Some((path, false)) = log {
        named.push(("chronicle", path));
    }
    named.extend(record.map(|p| ("decision file", p)));
    named.extend(probe_log.map(|p| ("probe log", p)));
    journal::separate_all(&named)
}

/// The outputs other than the chronicle that are in use, as paths.
pub(super) fn other_outputs<'a>(record: Option<&'a str>, probe_log: Option<&'a str>) -> Vec<&'a str> {
    record.into_iter().chain(probe_log).collect()
}

/// The options that shape a run, for its `RUN` line.
pub(super) fn run_options(o: &Options) -> String {
    let mode = o.demo.map(|span| format!("demo:{} trial:{} ", span.days(), u8::from(!o.no_trial && span == town::demo::Span::Week))).unwrap_or_default();
    let groups = if o.demo.is_some() || o.group_conversations { "group-conversations:on " } else { "" };
    format!("board:{} warp:{} at:{} {mode}{groups}", o.board, o.warp, if o.at.is_empty() { "-" } else { &o.at })
}

/// `--lived DAYS`: how long the town lives before the player comes; none unless asked, at most the year the calendar gives.
fn lived_of(args: &[String]) -> Result<u32, String> {
    let Some(at) = args.iter().position(|a| a == "--lived") else { return Ok(0) };
    args.get(at + 1).and_then(|v| v.parse().ok()).filter(|&d| u64::from(d) <= sim::YEAR)
        .ok_or(format!("--lived takes a number of days from 0 to {}", sim::YEAR))
}

/// Starts a session from the options, at noon plus the warp; it keeps a
/// chronicle when `logged`.
pub(super) fn session(o: &Options, logged: bool) -> Game {
    session_with(o, logged, None)
}

/// `session` with the speech given; `None` reads `--speech` from the arguments (organic by default).
pub(super) fn session_with(o: &Options, logged: bool, speech: Option<town::organic::SpeechMode>) -> Game {
    let journal = if logged { journal::Journal::on(&run_options(o)) } else { journal::Journal::off() };
    let towns = args().windows(2).any(|w| w[0] == "--scenario" && w[1] == "towns");
    let scenario = if o.road { world::Scenario::Road } else if towns { world::Scenario::Towns } else { world::Scenario::Town };
    let lived = lived_of(&args()).unwrap_or_else(|e| { eprintln!("{e}"); std::process::exit(2) });
    let tempo = world::Tempo { time_scale: time_scale_of(&args()), ..world::Tempo::DEFAULT };
    let mut game = Game::start_on(&Params { seed: o.seed, size: o.size, people: o.people, scenario, tile_cm: world::TILE_CM, tempo }, journal, sim::day_before(lived));
    let speech = speech.map(Ok).unwrap_or_else(|| speech_of(&args(), o.demo.is_some())).unwrap_or_else(|e: String| {
        eprintln!("{e}");
        std::process::exit(2)
    });
    let mut research = research_options(&args()).unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(2)
    });
    research.speech = speech;
    research.apply(&mut game, o.seed);
    if living_on(o, speech) {
        game.enable_living();
    }
    if switch_of(&args(), "--memory").unwrap_or_else(|e| { eprintln!("{e}"); std::process::exit(2) }) == Some(true) {
        game.soc.minds.enable_lore();
    }
    if switch_of(&args(), "--nested").unwrap_or_else(|e| { eprintln!("{e}"); std::process::exit(2) }) == Some(true) {
        game.life.set_nested(true);
    }
    game.life.set_organic(town::features::Organic::from_args(&args()).unwrap_or_else(|e| { eprintln!("{e}"); std::process::exit(2) }));
    if o.demo.is_some() || o.group_conversations {
        game.life.enable_group_conversations();
    }
    let leader = tasks::leader_of(&args()).unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(2)
    });
    if let Some(character) = leader {
        game.enable_leader(character);
    }
    game.resize_board(o.board);
    if lived > 0 {
        game.live_unseen(lived);
    }
    // The level of detail follows the player, who is here from now on.
    if switch_of(&args(), "--attention").unwrap_or_else(|e| { eprintln!("{e}"); std::process::exit(2) }) == Some(true) {
        game.enable_attention();
    }
    if leader.is_some() {
        // The opening requests go up wherever the game runs with the leader, which is the `full` profile the game
        // binary expands to (`launch_args`); the tests, `session_old` and the `dev` profile have no leader.
        game.post_opening();
    }
    game.audible = audible::audible_of(&args());
    // The town speaks while it catches up: it may name only those the player knows (no one yet).
    game.sync_known();
    if let Some(span) = o.demo {
        game.sim.set_tidings(false);
        game.catch_up_town(NOON);
        game.open_winter(span, !o.no_trial);
        if o.warp > 0 { game.catch_up_town(o.warp * 60); }
    } else {
        game.catch_up_town(NOON + o.warp * 60);
    }
    game.place_player(&o.at);
    // The town overlay is on from the start under `--dev`, so that a key (F2) given to a picture can turn it off.
    game.overlay = o.dev;
    game.dev = o.dev;
    if o.record.is_some() {
        game.records = Some(Vec::new());
    }
    game
}

/// What `--research`, `--will rules|net|compare`, `--learn off|bandit` and `--affect off|on`
/// ask for, read as `app-headless` reads them. The affect model is on unless `--affect off` (2S1); the rest are off when none is given, which leaves
/// the game exactly as it was.
#[derive(Default)]
pub(super) struct ResearchOptions {
    pub(super) research: bool,
    pub(super) minds: Option<town::minds::Config>,
    pub(super) affect: bool,
    /// `--speech old|organic`: organic unless `--demo` (see `speech_of`); `session` sets it.
    pub(super) speech: town::organic::SpeechMode,
}

impl ResearchOptions {
    /// Sets up the minds and the affect model, then the panel that reads them.
    pub(super) fn apply(&self, game: &mut Game, seed: u64) {
        if let Some(cfg) = self.minds {
            let folk = game.sim.world().people.len();
            game.life.set_minds(town::minds::Minds::new(cfg, seed, folk));
        }
        if self.affect {
            game.life.set_affect(true, &mut game.soc);
        }
        game.life.set_speech_mode(self.speech);
        if self.research {
            game.enable_research();
        }
    }
}

pub(super) fn research_options(args: &[String]) -> Result<ResearchOptions, String> {
    use town::minds::{Config, Mode};
    let word = |name: &str| args.iter().position(|a| a == name).map(|i| args.get(i + 1).map(String::as_str).ok_or(format!("Missing value for {name}"))).transpose();
    let mode = match word("--will")? {
        None | Some("rules") => Mode::Rules,
        Some("net") => Mode::Net,
        Some("compare") => Mode::Compare,
        Some(other) => return Err(format!("unknown --will {other}; use rules, net or compare")),
    };
    let bandit = match word("--learn")? {
        None | Some("off") => false,
        Some("bandit") => true,
        Some(other) => return Err(format!("unknown --learn {other}; use off or bandit")),
    };
    let affect = match word("--affect")? {
        Some("off") => false,
        None | Some("on") => true,
        Some(other) => return Err(format!("unknown --affect {other}; use off or on")),
    };
    let speech = speech_of(args, args.iter().any(|a| a == "--demo"))?;
    Ok(ResearchOptions { research: args.iter().any(|a| a == "--research"), minds: (mode != Mode::Rules).then(|| Config::with(mode, bandit)), affect, speech })
}
