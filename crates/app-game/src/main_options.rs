//! The options of the command line and the arguments they are read from.

use super::*;

/// Options read from the command line.
#[derive(Clone)]
pub(super) struct Options {
    pub(super) seed: u64,
    pub(super) scale: u32,
    /// Stop after this many frames. Zero means run until closed.
    pub(super) frames: u64,
    /// Palette to start with, or `AUTO` to follow the hour of the game.
    pub(super) palette: usize,
    /// Write one frame to this file and exit, without opening a window.
    pub(super) shot: Option<String>,
    /// Tiles along each side of the map.
    pub(super) size: u16,
    /// People in the locality.
    pub(super) people: u16,
    /// Game minutes to let pass before the session starts.
    pub(super) warp: u32,
    /// Play no sound.
    pub(super) mute: bool,
    /// The developer's run: overlay on, operations printed, people counted in buildings.
    pub(super) dev: bool,
    /// Key presses fed in before showing the window or writing a shot.
    pub(super) keys: String,
    /// Entries on the notice board.
    pub(super) board: usize,
    /// Where the player starts instead of the square: "lair", "board", a kind of building or "x,y" in tiles.
    pub(super) at: String,
    /// Append the record of every decision made to this file.
    pub(super) record: Option<String>,
    /// Write the chronicle of the run to this file.
    pub(super) log: Option<String>,
    /// Write no chronicle, not even the default one of a windowed run.
    pub(super) no_log: bool,
    pub(super) demo: Option<town::demo::Span>,
    /// Enable player-facing group conversation actions in a normal run.
    pub(super) group_conversations: bool,
    pub(super) scenario: Option<String>,
    pub(super) no_trial: bool,
    /// `--living on|off`: the town's real things and the free chat line. Unset: on with organic
    /// speech (the player's default) or on the road; see `living_on`.
    pub(super) living: Option<bool>,
    /// `--scenario road`: the road scenario's world instead of the ordinary town.
    pub(super) road: bool,
}

/// What the process's command line says, read once.
struct Parsed {
    options: Options,
    frame_size: (usize, usize),
    fine: i32,
}

/// The command line, parsed at the first call; a bad value ends the run there.
fn parsed() -> &'static Parsed {
    static PARSED: std::sync::OnceLock<Parsed> = std::sync::OnceLock::new();
    PARSED.get_or_init(|| {
        let args = args();
        or_exit(try_parse_options(&args).and_then(|options| {
            Ok(Parsed { options, frame_size: frame_size_of(&args)?, fine: fine_of(&args)? })
        }))
    })
}

/// The value of a command line that was read, or the end of the run with what was wrong in it.
fn or_exit<T>(read: Result<T, String>) -> T {
    read.unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(2)
    })
}

pub(super) fn options() -> Options {
    parsed().options.clone()
}

/// The speech system of the player: `--speech old|organic` among the process's arguments.
/// Organic unless the run is the winter demo (`demo`, that is `--demo`), which keeps the old
/// speech. Read from the arguments here, as `research_options` reads them: `Options` has no
/// field for it, since the option literals of the test modules must stay as they are.
pub(super) fn speech_of(args: &[String], demo: bool) -> Result<town::organic::SpeechMode, String> {
    match args.iter().position(|a| a == "--speech") {
        None => Ok(if demo { town::organic::SpeechMode::Old } else { town::organic::SpeechMode::Organic }),
        Some(i) => {
            let word = args.get(i + 1).ok_or("Missing value for --speech")?;
            town::organic::SpeechMode::parse(word).ok_or(format!("unknown --speech {word}; use old or organic"))
        }
    }
}

/// Whether the living world is on: `--living on|off` when given; otherwise on with organic
/// speech and on the road. `--speech old` alone leaves it off, as before.
pub(super) fn living_on(o: &Options, speech: town::organic::SpeechMode) -> bool {
    o.living.unwrap_or(o.road || speech == town::organic::SpeechMode::Organic)
}

/// The most `--time-scale` takes, in game seconds to a second of the player's time: an hour.
const TIME_SCALE_MAX: u64 = 3600;

/// `--time-scale N`: the game seconds that pass in one second of the player's time, 1 to 3600; the world's own when not
/// given. Read from the arguments here, as `speech_of` reads them: `Options` has no field for it.
pub(super) fn time_scale_of(args: &[String]) -> u16 {
    let n = args.iter().position(|a| a == "--time-scale").and_then(|i| args.get(i + 1)).and_then(|v| v.parse::<u64>().ok());
    n.map_or(world::Tempo::DEFAULT.time_scale, |n| n.clamp(1, TIME_SCALE_MAX) as u16)
}

/// The options whose value is read here or that a later reader takes as a number: each must have one.
const VALUED: &[&str] = &[
    "--demo", "--scenario", "--living", "--seed", "--scale", "--frames", "--size", "--people", "--warp", "--mute",
    "--palette", "--shot", "--keys", "--at", "--record", "--log", "--board", "--fine", "--zoom", "--music",
    "--effects", "--volume", "--bench-frames", "--time-scale",
];

/// `try_parse_options`, ending the run on a bad value: for the tests, which give their own arguments.
#[cfg(test)]
pub(super) fn parse_options(args: &[String]) -> Options {
    or_exit(try_parse_options(args))
}

/// The options of `args`, or what is wrong with them, naming the option and the text given. Options read
/// elsewhere are passed over, but the numbers among them are checked here.
pub(super) fn try_parse_options(args: &[String]) -> Result<Options, String> {
    let mut o = Options {
        seed: 1,
        scale: 2,
        frames: 0,
        palette: AUTO,
        shot: None,
        size: 44,
        people: 16,
        warp: 0,
        mute: false,
        dev: false,
        keys: String::new(),
        board: board::DEFAULT_SIZE,
        at: String::new(),
        record: None,
        log: None,
        no_log: false, demo: None, group_conversations: false, scenario: None, no_trial: false, living: None, road: false,
    };
    let mut i = 0;
    while i < args.len() {
        let name = args[i].as_str();
        if matches!(name, "--dev" | "--no-log" | "--no-trial" | "--group-conversations" | "--research" | "--no-window" | "--typewriter" | "--windowed") {
            o.no_trial |= name == "--no-trial";
            o.dev |= name == "--dev";
            o.no_log |= name == "--no-log";
            o.group_conversations |= name == "--group-conversations";
            i += 1;
            continue;
        }
        let Some(text) = args.get(i + 1) else {
            if VALUED.contains(&name) {
                return Err(format!("Missing value for {name}"));
            }
            break;
        };
        let number = || text.parse::<u64>().map_err(|_| format!("{name} needs a whole number, not {text}"));
        match name {
            "--demo" => o.demo = Some(match text.as_str() {
                "evening" => town::demo::Span::Evening,
                "week" => town::demo::Span::Week,
                _ => return Err(format!("Expected --demo evening or --demo week, not {text}")),
            }),
            // `--scenario town|road|towns` picks the world; any other value is a demo script.
            "--scenario" if matches!(text.as_str(), "town" | "road" | "towns") => o.road = text == "road",
            "--scenario" => o.scenario = Some(text.clone()),
            "--living" => o.living = match text.as_str() {
                "on" => Some(true),
                "off" => Some(false),
                _ => return Err(format!("Expected --living on or --living off, not {text}")),
            },
            "--seed" => o.seed = number()?,
            "--scale" => o.scale = number()?.clamp(1, 8) as u32,
            "--frames" => o.frames = number()?,
            // `--size WxH` is the frame's size, read by `frame_size_of`.
            "--size" if text.contains('x') => {
                frame_size_of(&args[i..i + 2])?;
            }
            "--size" => o.size = number()?.clamp(40, 128) as u16,
            "--people" => o.people = number()?.clamp(1, 200) as u16,
            "--warp" => o.warp = number()?.min(100_000) as u32,
            "--mute" => o.mute = number()? != 0,
            "--palette" if text == "auto" => o.palette = AUTO,
            "--palette" => o.palette = number()? as usize % PALETTES.len(),
            "--shot" => o.shot = Some(text.clone()),
            "--keys" => o.keys = text.clone(),
            "--at" => o.at = text.clone(),
            "--record" => o.record = Some(text.clone()),
            "--log" => o.log = Some(text.clone()),
            "--board" => o.board = (number()? as usize).clamp(1, board::MAX_SIZE),
            "--fine" => {
                fine_of(&args[i..i + 2])?;
            }
            // Read by `zoom_of`, `audible_of`, `time_scale_of` and the bench.
            "--zoom" | "--music" | "--effects" | "--volume" | "--bench-frames" | "--time-scale" => {
                number()?;
            }
            _ => {}
        }
        i += 2;
    }
    Ok(o)
}

/// `--NAME on|off` among the arguments: `None` when not given.
pub(super) fn switch_of(args: &[String], name: &str) -> Result<Option<bool>, String> {
    let Some(i) = args.iter().position(|a| a == name) else { return Ok(None) };
    match args.get(i + 1).map(String::as_str) {
        Some("on") => Ok(Some(true)),
        Some("off") => Ok(Some(false)),
        _ => Err(format!("Expected {name} on or {name} off")),
    }
}

/// The screen chosen by `--layout split|FILE` among the process's arguments, solved for a
/// frame of `size`: the default table of `pane::layout` (also with no option), or a table
/// read from a file, which must place the world and the side. Read here, because the core
/// and the side read no files.
pub(super) fn layout_of(args: &[String], (w, h): (usize, usize)) -> Result<screen::Screen, String> {
    let (w, h) = (w as i32, h as i32);
    let value = args.iter().position(|a| a == "--layout").map(|i| args.get(i + 1).map(String::as_str).ok_or("Missing value for --layout"));
    use screen::Layout;
    match value.transpose()?.unwrap_or("split") {
        "split" | "side" => screen::Screen::from_table_at(crate::screen::TABLE, w, h),
        "full" => screen::Screen::from_table_at(crate::screen::TABLE, w, h).map(|s| s.shaped(Layout::Full)),
        "overlay" => screen::Screen::from_table_at(crate::screen::TABLE, w, h).map(|s| s.shaped(Layout::Overlay)),
        path => {
            let text = std::fs::read_to_string(path).map_err(|e| format!("Cannot read the layout table {path}: {e}"))?;
            // Read once per run and kept for the whole of it.
            screen::Screen::from_table_at(Box::leak(text.into_boxed_str()), w, h).map_err(|e| format!("Layout table {path}: {e}"))
        }
    }
}

/// The frame's size for shots and scripted runs: `--size WxH`, or 960 by 540. A plain
/// number after `--size` is the map's side and is read by `parse_options`.
pub(super) fn frame_size_of(args: &[String]) -> Result<(usize, usize), String> {
    let Some(value) = args.iter().position(|a| a == "--size").and_then(|i| args.get(i + 1)).filter(|v| v.contains('x')) else {
        return Ok((platform::DEFAULT_W, platform::DEFAULT_H));
    };
    let bad = || format!("Expected --size WxH with each side from 64 to 8192, not {value}");
    let (w, h) = value.split_once('x').ok_or_else(bad)?;
    let (w, h) = (w.trim().parse::<usize>().map_err(|_| bad())?, h.trim().parse::<usize>().map_err(|_| bad())?);
    if !(64..=8192).contains(&w) || !(64..=8192).contains(&h) {
        return Err(bad());
    }
    Ok((w, h))
}

/// The colours each way of a frame pixel for shots, scripted runs and the probe, which have no window
/// to ask: `--fine 1|2`, or 2.
pub(super) fn fine_of(args: &[String]) -> Result<i32, String> {
    let Some(i) = args.iter().position(|a| a == "--fine") else { return Ok(2) };
    match args.get(i + 1).map(String::as_str) {
        Some("1") => Ok(1),
        Some("2") => Ok(2),
        _ => Err("Expected --fine 1 or --fine 2".to_string()),
    }
}

/// The profile of the game when none is asked for (`--profile`): the complete game. A scripted
/// `--demo` keeps `dev`, its own old speech and plain town, as before.
pub(super) fn default_profile(raw: &[String]) -> &'static str {
    if raw.iter().any(|a| a == "--demo") { "dev" } else { "full" }
}

/// The command line as the game reads it: the profile's options (default `full`) in front of
/// the ones given by hand, which win. A bad profile name is an error.
pub(super) fn launch_args(raw: &[String]) -> Result<Vec<String>, String> {
    town::profile::expand(raw, default_profile(raw), town::profile::Binary::Game)
}

/// The process's arguments after the program's name, with the profile expanded. The tests of
/// this crate run on the harness's own arguments with no profile: that is `dev`, the game as it
/// was before profiles, on which the pins stand; the full defaults come only through here.
pub(super) fn args() -> Vec<String> {
    static ARGS: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    ARGS.get_or_init(|| {
        let raw: Vec<String> = std::env::args().skip(1).collect();
        if cfg!(test) {
            return raw;
        }
        launch_args(&raw).unwrap_or_else(|e| {
            eprintln!("{e}");
            std::process::exit(2)
        })
    })
    .clone()
}

/// The world's zoom chosen by `--zoom N`, 1 to 3.
pub(super) fn zoom_of(args: &[String]) -> i32 {
    let n = args.iter().position(|a| a == "--zoom").and_then(|i| args.get(i + 1)).and_then(|v| v.parse::<i32>().ok());
    n.unwrap_or(1).clamp(1, view::ZOOM_MAX)
}

/// The way portraits are made, chosen by `--portraits 2d|3d`; a bad choice ends the run.
pub(super) fn portraits_of(args: &[String]) -> faces::Mode {
    match args.iter().position(|a| a == "--portraits").map(|i| args.get(i + 1).map_or("", String::as_str)) {
        Some("2d") => faces::Mode::Flat,
        None | Some("3d") => faces::Mode::Solid,
        Some(_) => { eprintln!("Expected --portraits 2d or --portraits 3d"); std::process::exit(2); }
    }
}

/// The frame size chosen on the command line; a bad choice ends the run.
pub(super) fn frame_size() -> (usize, usize) {
    parsed().frame_size
}

/// The screen chosen on the command line for a run with no window, at a frame of `size`, the world as fine as
/// `--fine` says; a bad choice ends the run.
pub(super) fn layout(size: (usize, usize)) -> screen::Screen {
    let fine = parsed().fine;
    or_exit(layout_of(&args(), size)).finer(fine)
}

pub(super) fn play_script(o: &Options) -> bool {
    if o.scenario.is_none() { return false; }
    match try_play_in(o, layout(frame_size())) {
        Ok(game) => println!("{}", game.winter_summary()),
        Err(error) => { eprintln!("Scenario failed. {error}"); std::process::exit(1); }
    }
    true
}

#[cfg(test)]
#[path = "main_options_tests.rs"]
mod tests;
