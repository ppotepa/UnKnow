//! The game: wires the adapters to the core and runs the frame loop.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod audible;
mod beasts;
mod board;
mod board_screen;
mod book;
mod bubbles;
mod converse;
mod game;
mod group_conversation;
mod ending;
mod winter_view;
mod trial;
mod scenario;
#[cfg(test)]
mod vocative_tests;
#[cfg(test)]
mod demo_tests;
#[cfg(test)]
mod journal_tests;
#[cfg(test)]
mod purse_tests;
#[cfg(test)]
mod qa_tests;
#[cfg(test)]
mod mouse_tests;
#[cfg(test)]
mod probe_mouse_tests;
#[cfg(test)]
mod collision_tests;
#[cfg(test)]
mod layer_tests;
mod hover;
mod objects;
mod interior;
mod focus;
mod figures;
mod jot;
mod journal;
mod known;
mod claims;
mod reads;
mod hints;
mod lines;
mod looks;
mod music;
mod notices;
mod pointer;
#[cfg(feature = "probe")]
mod probe;
mod shop;
mod shot;
#[cfg(test)]
mod stage3;
#[cfg(test)]
mod stage4;
#[cfg(test)]
mod stage5;
#[cfg(test)]
mod stage6;
#[cfg(test)]
mod stage6d;
#[cfg(test)]
mod stage6d2;
#[cfg(test)]
mod stage6e;
#[cfg(test)]
mod organic_tests;
#[cfg(test)]
mod pin;
mod room;
mod request;
mod tasks;
mod scribe;
#[cfg(test)]
mod talk_tests;
mod screen;
mod side;
mod view;
mod wild;
mod windows;
mod speeds;
mod devview;
#[cfg(test)]
mod speeds_tests;
#[cfg(test)]
mod draw_bench;
#[cfg(test)]
mod type_tests;

use audio::Music;
use platform::{AudioSink, Clock, Frame, InputEvent, Key, Window};
use present::palette::{apply, PALETTES};
use game::Game;
use world::Params;

/// Real microseconds per simulation step (60 steps a second).
const STEP_MICROS: u64 = 16_667;

/// The palette setting that follows the hour of the game.
const AUTO: usize = usize::MAX;

/// Paints the frame's palette for a setting: the light of the game's minute when the setting
/// follows the time (it changes at every minute), else the palette chosen by hand.
fn paint_palette(setting: usize, game: &Game, frame: &mut Frame) {
    if setting == AUTO {
        let now = game.sim.now();
        apply(&present::palette::light(now.hour() * 60 + now.minute()), frame);
    } else {
        apply(&PALETTES[setting], frame);
    }
}

/// The next setting when the palette key is pressed: each palette in turn, then back to the hour.
fn next_setting(setting: usize) -> usize {
    match setting {
        AUTO => 0,
        n if n + 1 >= PALETTES.len() => AUTO,
        n => n + 1,
    }
}

/// Options read from the command line.
struct Options {
    seed: u64,
    scale: u32,
    tile: i32,
    /// Stop after this many frames. Zero means run until closed.
    frames: u64,
    /// Palette to start with, or `AUTO` to follow the hour of the game.
    palette: usize,
    /// Write one frame to this file and exit, without opening a window.
    shot: Option<String>,
    /// Tiles along each side of the map.
    size: u16,
    /// People in the locality.
    people: u16,
    /// Game minutes to let pass before the session starts.
    warp: u32,
    /// Play no sound.
    mute: bool,
    /// The developer's run: overlay on, operations printed, people counted in buildings.
    dev: bool,
    /// Key presses fed in before showing the window or writing a shot.
    keys: String,
    /// Entries on the notice board.
    board: usize,
    /// Where the player starts instead of the square: "lair", "board", a kind of building or "x,y" in tiles.
    at: String,
    /// Append the record of every decision made to this file.
    record: Option<String>,
    /// Write the chronicle of the run to this file.
    log: Option<String>,
    /// Write no chronicle, not even the default one of a windowed run.
    no_log: bool,
    demo: Option<town::demo::Span>,
    /// Enable player-facing group conversation actions in a normal run.
    group_conversations: bool,
    scenario: Option<String>,
    no_trial: bool,
    /// `--living on|off`: the town's real things and the free chat line. Unset: on with organic
    /// speech (the player's default) or on the road; see `living_on`.
    living: Option<bool>,
    /// `--scenario road`: the road scenario's world instead of the ordinary town.
    road: bool,
}

fn options() -> Options {
    parse_options(&args())
}

/// The speech system of the player: `--speech old|organic` among the process's arguments.
/// Organic unless the run is the winter demo (`demo`, that is `--demo`), which keeps the old
/// speech. Read from the arguments here, as `research_options` reads them: `Options` has no
/// field for it, since the option literals of the test modules must stay as they are.
fn speech_of(args: &[String], demo: bool) -> Result<town::organic::SpeechMode, String> {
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
fn living_on(o: &Options, speech: town::organic::SpeechMode) -> bool {
    o.living.unwrap_or(o.road || speech == town::organic::SpeechMode::Organic)
}

fn parse_options(args: &[String]) -> Options {
    let mut o = Options {
        seed: 1,
        scale: 2,
        tile: 32,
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
        if matches!(args[i].as_str(), "--dev" | "--no-log" | "--no-trial" | "--group-conversations" | "--research" | "--no-window" | "--typewriter") {
            o.no_trial |= args[i] == "--no-trial";
            o.dev |= args[i] == "--dev";
            o.no_log |= args[i] == "--no-log";
            o.group_conversations |= args[i] == "--group-conversations";
            i += 1;
            continue;
        }
        if i + 1 >= args.len() {
            if matches!(args[i].as_str(), "--scenario" | "--demo") {
                eprintln!("Missing value for {}", args[i]);
                std::process::exit(2);
            }
            break;
        }
        let value = args[i + 1].parse::<u64>().unwrap_or(0);
        match args[i].as_str() {
            "--demo" => o.demo = Some(match args[i + 1].as_str() {
                "evening" => town::demo::Span::Evening,
                "week" => town::demo::Span::Week,
                _ => { eprintln!("Expected --demo evening or --demo week"); std::process::exit(2); }
            }),
            // `--scenario town|road|towns` picks the world; any other value is a demo script.
            "--scenario" if matches!(args[i + 1].as_str(), "town" | "road" | "towns") => o.road = args[i + 1] == "road",
            "--scenario" => o.scenario = Some(args[i + 1].clone()),
            "--living" => o.living = match args[i + 1].as_str() {
                "on" => Some(true),
                "off" => Some(false),
                _ => { eprintln!("Expected --living on or --living off"); std::process::exit(2); }
            },
            "--seed" => o.seed = value,
            "--scale" => o.scale = value.clamp(1, 8) as u32,
            "--tile" => o.tile = (value.clamp(16, 64) as i32) & !1,
            "--frames" => o.frames = value,
            // `--size WxH` is the frame's size, read by `frame_size_of`.
            "--size" if !args[i + 1].contains('x') => o.size = value.clamp(40, 128) as u16,
            "--people" => o.people = value.clamp(1, 200) as u16,
            "--warp" => o.warp = value.min(100_000) as u32,
            "--mute" => o.mute = value != 0,
            "--palette" => o.palette = value as usize % PALETTES.len(),
            "--shot" => o.shot = Some(args[i + 1].clone()),
            "--keys" => o.keys = args[i + 1].clone(),
            "--at" => o.at = args[i + 1].clone(),
            "--record" => o.record = Some(args[i + 1].clone()),
            "--log" => o.log = Some(args[i + 1].clone()),
            "--board" => o.board = (value as usize).clamp(1, board::MAX_SIZE),
            _ => {}
        }
        i += 2;
    }
    o
}

/// `--NAME on|off` among the arguments: `None` when not given.
fn switch_of(args: &[String], name: &str) -> Result<Option<bool>, String> {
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
fn layout_of(args: &[String], (w, h): (usize, usize)) -> Result<screen::Screen, String> {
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
fn frame_size_of(args: &[String]) -> Result<(usize, usize), String> {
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

/// The profile of the game when none is asked for (`--profile`): the complete game. A scripted
/// `--demo` keeps `dev`, its own old speech and plain town, as before.
fn default_profile(raw: &[String]) -> &'static str {
    if raw.iter().any(|a| a == "--demo") { "dev" } else { "full" }
}

/// The command line as the game reads it: the profile's options (default `full`) in front of
/// the ones given by hand, which win. A bad profile name is an error.
fn launch_args(raw: &[String]) -> Result<Vec<String>, String> {
    town::profile::expand(raw, default_profile(raw), town::profile::Binary::Game)
}

/// The process's arguments after the program's name, with the profile expanded. The tests of
/// this crate run on the harness's own arguments with no profile: that is `dev`, the game as it
/// was before profiles, on which the pins stand; the full defaults come only through here.
fn args() -> Vec<String> {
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
fn zoom_of(args: &[String]) -> i32 {
    let n = args.iter().position(|a| a == "--zoom").and_then(|i| args.get(i + 1)).and_then(|v| v.parse::<i32>().ok());
    n.unwrap_or(1).clamp(1, view::ZOOM_MAX)
}

/// The frame size chosen on the command line; a bad choice ends the run.
fn frame_size() -> (usize, usize) {
    frame_size_of(&args()).unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(2)
    })
}

/// The screen chosen on the command line, at a frame of `size`; a bad choice ends the run.
fn layout(size: (usize, usize)) -> screen::Screen {
    layout_of(&args(), size).unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(2)
    })
}

fn play_script(o: &Options) -> bool {
    if o.scenario.is_none() { return false; }
    match try_play_in(o, layout(frame_size())) {
        Ok(game) => println!("{}", game.winter_summary()),
        Err(error) => { eprintln!("Scenario failed. {error}"); std::process::exit(1); }
    }
    true
}

#[cfg(windows)]
fn main() {
    use platform_win32::{Win32Audio, Win32Clock, Win32Window};

    let o = options();
    if let Some(path) = &o.shot {
        std::process::exit(if shoot(&o, path) { 0 } else { 1 });
    }
    if play_script(&o) { return; }
    if probe_only(&o) { return; }
    // Full screen unless `--windowed`.
    let windowed = std::env::args().any(|a| a == "--windowed");
    let Some(mut window) = Win32Window::open("UnKnow", o.scale, !windowed) else {
        std::process::exit(2);
    };
    let clock = Win32Clock::new();
    // The game runs without sound when no device opens.
    let mut sound = if o.mute { None } else { Win32Audio::open(audio::RATE) };
    if let Err(error) = run(&mut window, &clock, sound.as_mut().map(|s| s as &mut dyn AudioSink), &o) {
        eprintln!("Output failed: {error}");
        std::process::exit(1);
    }
}

#[cfg(not(windows))]
fn main() {
    let o = options();
    if let Some(path) = &o.shot {
        std::process::exit(if shoot(&o, path) { 0 } else { 1 });
    }
    if play_script(&o) { return; }
    if probe_only(&o) { return; }
    eprintln!("no platform adapter for this system yet");
    std::process::exit(2);
}

/// The probe's no-window run (`--probe-port N --no-window`): true when it ran and is over.
/// Without the `probe` feature the probe's options are refused.
#[cfg(feature = "probe")]
fn probe_only(o: &Options) -> bool {
    let a = probe::Args::read(&args()).unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(2)
    });
    if !a.no_window {
        return false;
    }
    if let Err(e) = probe::serve_headless(o, &a) {
        eprintln!("Probe failed: {e}");
        std::process::exit(1);
    }
    true
}

#[cfg(not(feature = "probe"))]
fn probe_only(_: &Options) -> bool {
    if args().iter().any(|a| matches!(a.as_str(), "--probe-port" | "--no-window" | "--probe-log")) {
        eprintln!("This build has no probe: build with --features probe");
        std::process::exit(2);
    }
    false
}

/// What the game sounds like between frames: the music, its director, and what was
/// last heard, so that each step, line and bell sounds once.
#[cfg_attr(not(windows), allow(dead_code))]
struct Sound {
    music: Music,
    director: music::Director,
    breath: music::Breath,
    said: usize,
    last: kernel::GameTime,
}

#[cfg_attr(not(windows), allow(dead_code))]
impl Sound {
    fn new(game: &Game) -> Self {
        let seed = game.sim.world().params.seed;
        Sound { music: Music::new(seed), director: music::Director::new(), breath: music::Breath::new(seed), said: 0, last: game.sim.now() }
    }

    /// Turns what just happened in the game into notes: steps and speech on the effect
    /// voices, and the director's orders to the music (docs/music-knowledge.md).
    fn cues(&mut self, game: &Game) {
        let heard = game.audible;
        self.music.set_music(heard.music);
        self.music.set_volume((u32::from(audio::music::DEFAULT_VOLUME) * u32::from(heard.volume.min(100)) / 100) as u8);
        // A talk changes no theme: the music steps back under it.
        self.music.duck(if game.conv.is_some() { music::TALK_DUCK } else { 100 });
        if game.walked % 16 == 1 && heard.effects {
            self.music.effect(0, audio::footstep(false));
        }
        // Only a line of the player's own talk blips. Every bubble of the town's chatter did
        // before, which in a living town was a blip every second or two.
        let said = game.conv.as_ref().map_or(0, |c| c.talk.exchanges() as usize);
        if said > self.said && heard.effects {
            self.music.blip(game.age as u32);
        }
        self.said = said;
        let now = music::situation(game, self.last);
        self.last = game.sim.now();
        for order in self.director.update(&now) {
            match order {
                music::Order::Cue(c) => self.music.cue(c),
                music::Order::Stinger(t) if heard.music => self.music.stinger(t),
                music::Order::Stinger(_) => {}
            }
        }
        let rest = self.breath.update(self.music.now().theme, self.music.passes());
        self.music.rest(rest);
    }
}

/// The simulation starts at 06:00; the demo starts at noon.
const NOON: u32 = 6 * 3600;

/// Where the chronicle of a run goes: `--log PATH` (named, so `true` is false: it is written over as asked), or for a
/// windowed run the default name under `logs/` (`true`: the name is only a base, reserved by [`open_log`]); nowhere with
/// `--no-log`.
fn log_path(o: &Options, windowed: bool) -> Option<(String, bool)> {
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
fn open_log(target: Option<&(String, bool)>, record: Option<&str>) -> std::io::Result<Option<journal::LogFile>> {
    match target {
        None => Ok(None),
        Some((path, false)) => {
            journal::separate_outputs(Some(path), record)?;
            journal::LogFile::create(path).map(Some)
        }
        Some((base, true)) => journal::LogFile::create_unique(base, record).map(Some),
    }
}

/// The options that shape a run, for its `RUN` line.
fn run_options(o: &Options) -> String {
    let mode = o.demo.map(|span| format!("demo:{} trial:{} ", span.days(), u8::from(!o.no_trial && span == town::demo::Span::Week))).unwrap_or_default();
    let groups = if o.demo.is_some() || o.group_conversations { "group-conversations:on " } else { "" };
    format!("board:{} warp:{} at:{} {mode}{groups}", o.board, o.warp, if o.at.is_empty() { "-" } else { &o.at })
}

/// Starts a session from the options, at noon plus the warp; it keeps a
/// chronicle when `logged`.
fn session(o: &Options, logged: bool) -> Game {
    session_with(o, logged, None)
}

/// `session` with the speech given; `None` reads `--speech` from the arguments (organic by default).
fn session_with(o: &Options, logged: bool, speech: Option<town::organic::SpeechMode>) -> Game {
    let journal = if logged { journal::Journal::on(&run_options(o)) } else { journal::Journal::off() };
    let towns = args().windows(2).any(|w| w[0] == "--scenario" && w[1] == "towns");
    let scenario = if o.road { world::Scenario::Road } else if towns { world::Scenario::Towns } else { world::Scenario::Town };
    let mut game = Game::start(&Params { seed: o.seed, size: o.size, people: o.people, scenario }, o.tile, journal);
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
    if switch_of(&args(), "--attention").unwrap_or_else(|e| { eprintln!("{e}"); std::process::exit(2) }) == Some(true) {
        game.enable_attention();
    }
    game.life.set_organic(town::features::Organic::from_args(&args()).unwrap_or_else(|e| { eprintln!("{e}"); std::process::exit(2) }));
    if o.demo.is_some() || o.group_conversations {
        game.life.enable_group_conversations();
    }
    if let Some(character) = tasks::leader_of(&args()).unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(2)
    }) {
        game.enable_leader(character);
    }
    game.audible = audible::audible_of(&args());
    game.resize_board(o.board);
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
struct ResearchOptions {
    research: bool,
    minds: Option<town::minds::Config>,
    affect: bool,
    /// `--speech old|organic`: organic unless `--demo` (see `speech_of`); `session` sets it.
    speech: town::organic::SpeechMode,
}

impl ResearchOptions {
    /// Sets up the minds and the affect model, then the panel that reads them.
    fn apply(&self, game: &mut Game, seed: u64) {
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

fn research_options(args: &[String]) -> Result<ResearchOptions, String> {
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

/// Draws the world, the side (and the research panel over it) and the pointer.
fn draw_frame(frame: &mut Frame, game: &mut Game) {
    view::frame(frame, game);
}

/// Research mode, for a picture: one step and one drawing, timed by the platform's clock, so
/// that the panel shows numbers where no frame loop ran.
#[cfg_attr(not(windows), allow(dead_code))]
fn time_frame(game: &mut Game, frame: &mut Frame, clock: &dyn Clock) {
    let from = clock.micros();
    game.step();
    let step_us = clock.micros() - from;
    let from = clock.micros();
    draw_frame(frame, game);
    let draw_us = clock.micros() - from;
    if let Some(r) = game.research.as_mut() {
        r.time(step_us, draw_us);
    }
}

/// Appends the decisions recorded since the last call to the record file.
fn keep_records(game: &mut Game, path: &Option<String>) -> std::io::Result<()> {
    use std::io::Write;
    let (Some(path), Some(list)) = (path, game.records.as_mut()) else { return Ok(()) };
    if !list.is_empty() {
        let mut f = std::fs::OpenOptions::new().create(true).append(true).open(path)?;
        f.write_all(list.concat().as_bytes())?;
        f.flush()?;
        list.clear();
    }
    Ok(())
}

/// Turns "Z,Down,Right:30,Wait:60" into keys, each held for a number of frames.
/// `None` is a wait. Unknown names are skipped.
fn parse_keys(spec: &str) -> Vec<(Option<Key>, u32)> {
    let mut out = Vec::new();
    for token in spec.split(',').map(str::trim).filter(|t| !t.is_empty()) {
        let (name, frames) = match token.split_once(':') {
            Some((n, f)) => (n, f.parse::<u32>().unwrap_or(1).max(1)),
            None => (token, 1),
        };
        let key = match name.to_ascii_lowercase().as_str() {
            "z" | "enter" => Some(Key::Confirm),
            "x" | "esc" => Some(Key::Cancel),
            "up" => Some(Key::Up),
            "down" => Some(Key::Down),
            "left" => Some(Key::Left),
            "right" => Some(Key::Right),
            "f2" => Some(Key::Dev2),
            "f3" => Some(Key::Dev3),
            "f4" => Some(Key::Dev4),
            "backspace" => Some(Key::Backspace),
            "delete" | "del" => Some(Key::Delete),
            "home" => Some(Key::Home),
            "end" => Some(Key::End),
            "pageup" => Some(Key::PageUp),
            "pagedown" => Some(Key::PageDown),
            "tab" | "menu" => Some(Key::Menu),
            "w" => Some(Key::WalkUp),
            "s" => Some(Key::WalkDown),
            "a" => Some(Key::WalkLeft),
            "d" => Some(Key::WalkRight),
            "e" => Some(Key::Act),
            "t" => Some(Key::Talk),
            "c" => Some(Key::Page(0)),
            "i" => Some(Key::Page(1)),
            "p" => Some(Key::Page(2)),
            "r" => Some(Key::Page(3)),
            "j" => Some(Key::Page(4)),
            "g" => Some(Key::Page(5)),
            "m" => Some(Key::Page(6)),
            "h" => Some(Key::Hints),
            "v" => Some(Key::Fold),
            "wait" => None,
            _ => continue,
        };
        out.push((key, frames));
    }
    out
}

/// The item a developer's script names, by its variant in lower case ("jerkin", "knife", "bread").
fn item_named(name: &str) -> Option<world::items::Item> {
    world::items::Item::ALL.into_iter().find(|i| format!("{i:?}").eq_ignore_ascii_case(name.trim()))
}

/// Plays the keys into the game: each is pressed, held for its frames, released,
/// and one more frame passes; "Shift+" before a key runs. A part between bars that starts with "@", such as
/// "|@board|", moves the player there instead, for a developer's run.
fn feed(game: &mut Game, spec: &str) {
    for part in spec.split('|') {
        // "type:Hello there" types text into the free line, as the window's characters do;
        // "!living" turns the living world on (for pictures taken without `--living on`);
        if let Some(text) = part.trim_start().strip_prefix("type:") {
            for c in text.chars() {
                game.typed(c);
            }
            game.step();
            continue;
        }
        // "paste:text" delivers text as Ctrl+V does.
        if let Some(text) = part.trim_start().strip_prefix("paste:") {
            game.pasted(text);
            game.step();
            continue;
        }
        // "!give:jerkin" puts an item in the player's hands; "!drag:jerkin>figure" or
        // "!drag:jerkin>world" carries an item of the book's open page there (for pictures).
        if let Some(name) = part.trim().strip_prefix("!give:") {
            if let Some(item) = item_named(name) {
                let me = game.player.index();
                game.soc.goods[me].add(item, 1);
            }
            continue;
        }
        if let Some(spec) = part.trim().strip_prefix("!drag:") {
            if let Some((item, to)) = spec.split_once('>').and_then(|(n, to)| Some((item_named(n)?, to))) {
                let _ = side::drag(game, item, to == "figure");
            }
            game.step();
            continue;
        }
        if part.trim() == "!living" {
            game.enable_living();
            continue;
        }
        // "!research" turns research mode on with the net's minds and the affect model, for
        // pictures taken without `--research --will net --affect on`.
        if part.trim() == "!research" {
            ResearchOptions { research: true, minds: Some(town::minds::Config::with(town::minds::Mode::Net, true)), affect: true, speech: town::organic::SpeechMode::Old }.apply(game, game.sim.world().params.seed);
            continue;
        }
        match part.trim().strip_prefix('@') {
            Some(at) => game.place_player(at),
            None => press_keys(game, part),
        }
    }
}

fn press_keys(game: &mut Game, spec: &str) {
    for token in spec.split(',').map(str::trim).filter(|t| !t.is_empty()) {
        // "dev:8" is the developer key 8 (speeds.rs): it does nothing without `--dev`.
        if let Some(c) = token.strip_prefix("dev:").and_then(|c| c.chars().next()) {
            game.developer_key(c);
            game.step();
            continue;
        }
        // "Click:320:200", "RClick", "Wheel:-1" and "Move:320:200" are the mouse.
        if let Some(word) = pointer::parse_word(token) {
            // A click on the side is the side's; any other goes to the pointer.
            match word {
                pointer::Word::Click(x, y) if side::click(game, x, y) => game.word(pointer::Word::Move(x, y)),
                pointer::Word::Drag(x, y, u, v) => {
                    if side::click(game, x, y) {
                        game.word(pointer::Word::Move(u, v));
                        side::release(game, u, v);
                    }
                }
                _ => game.word(word),
            }
            game.step();
            continue;
        }
        // "Shift+Right:30" walks right at a run.
        let run = token.len() > 6 && token[..6].eq_ignore_ascii_case("shift+");
        game.set_running(run);
        for (key, frames) in parse_keys(if run { &token[6..] } else { token }) {
            if let Some(k) = key {
                game.key(k, true);
            }
            for _ in 0..frames {
                game.step();
            }
            if let Some(k) = key {
                game.key(k, false);
            }
            game.step();
        }
        game.set_running(false);
    }
}

/// Prints the operations carried out since the last call, in the developer's run.
fn print_log(game: &mut Game, dev: bool) {
    use std::io::Write;
    let lines = std::mem::take(&mut game.log);
    if dev {
        let mut out = std::io::stdout();
        for line in lines {
            let _ = writeln!(out, "{line}");
        }
    }
}

/// `try_play_in` on the default screen.
#[cfg(test)]
fn try_play(o: &Options) -> std::io::Result<Game> {
    try_play_in(o, screen::Screen::split())
}

/// Plays `frames` frames with no input, then the keys, without a window, with the
/// screen cut as `screen`; writes the chronicle when `--log` names a file.
fn try_play_in(o: &Options, screen: screen::Screen) -> std::io::Result<Game> {
    if o.scenario.is_some() && (o.demo.is_none() || !o.keys.is_empty() || !o.at.is_empty() || o.warp != 0 || o.frames != 0) {
        return Err(std::io::Error::other("Use --scenario with --demo and no --at, --warp, --keys or --frames"));
    }
    let mut file = open_log(log_path(o, false).as_ref(), o.record.as_deref())?;
    let mut game = session(o, file.is_some());
    game.screen = screen;
    game.fold = screen.layout != screen::Layout::Side;
    for _ in 0..o.frames {
        game.step();
        if let Some(f) = &mut file {
            f.batch(&mut game.journal)?;
        }
    }
    if let Some(script) = &o.scenario {
        scenario::run(&mut game, script)?;
    } else {
        feed(&mut game, &o.keys);
    }
    keep_records(&mut game, &o.record)?;
    game.jot_end();
    if let Some(f) = file.as_mut() {
        f.finish(&mut game.journal)?;
    }
    Ok(game)
}

#[cfg(test)]
fn play(o: &Options) -> Game {
    try_play(o).expect("scripted play")
}

/// Plays `frames` frames with no input and writes the last one to a file.
#[cfg_attr(not(windows), allow(dead_code))]
fn shoot(o: &Options, path: &str) -> bool {
    let (w, h) = frame_size();
    let mut frame = Frame::new(w, h);
    let chosen = layout((w, h));
    let mut game = match try_play_in(o, chosen) {
        Ok(game) => game,
        Err(error) => {
            eprintln!("Output failed: {error}");
            return false;
        }
    };
    paint_palette(o.palette, &game, &mut frame);
    game.zoom = zoom_of(&args());
    game.side.typewriter.set(args().iter().any(|a| a == "--typewriter"));
    print_log(&mut game, o.dev);
    game.screen = chosen.viewed(game.side_hidden());
    #[cfg(windows)]
    if game.research.is_some() {
        time_frame(&mut game, &mut frame, &platform_win32::Win32Clock::new());
    }
    draw_frame(&mut frame, &mut game);
    // Beside the image, the numbers a reader of the image is not shown.
    let mood = game.sim.mood();
    let outdoors = game.sim.bodies().iter().filter(|b| b.inside.is_none()).count();
    let facts = format!(
        "level {} anxiety {} irritability {} suspicion {} outdoors {}\n",
        mood.level().0, mood.anxiety.0, mood.irritability.0, mood.suspicion.0, outdoors
    );
    std::fs::write(format!("{path}.txt"), facts).is_ok() && std::fs::write(path, shot::bmp(&frame)).is_ok()
}

/// Ends the chronicle of a run with its state hash and writes the rest of it.
#[cfg_attr(not(windows), allow(dead_code))]
fn close_log(game: &mut Game, file: &mut Option<journal::LogFile>) -> std::io::Result<()> {
    if let Some(f) = file.as_mut() {
        game.jot_end();
        f.finish(&mut game.journal)?;
    }
    Ok(())
}

/// The frame loop. It knows the ports only, never the adapter behind them.
#[cfg_attr(not(windows), allow(dead_code))]
fn run(window: &mut dyn Window, clock: &dyn Clock, mut sound: Option<&mut dyn AudioSink>, o: &Options) -> std::io::Result<()> {
    let (w, h) = window.frame_size();
    let mut frame = Frame::new(w, h);
    let mut setting = o.palette;
    let path = log_path(o, true);
    if let Some((named, false)) = &path {
        journal::separate_outputs(Some(named), o.record.as_deref())?;
    }
    let mut chosen = layout_of(&args(), (w, h)).map_err(std::io::Error::other)?;
    let mut game = session(o, path.is_some());
    game.screen = chosen;
    game.zoom = zoom_of(&args());
    game.side.typewriter.set(args().iter().any(|a| a == "--typewriter"));
    game.fold = chosen.layout != screen::Layout::Side;
    feed(&mut game, &o.keys);
    paint_palette(setting, &game, &mut frame);
    let mut file = open_log(path.as_ref(), o.record.as_deref())?;
    let mut events = Vec::new();
    let mut sounds = Sound::new(&game);
    #[cfg(feature = "probe")]
    let mut probe = match probe::Args::read(&args()).map_err(std::io::Error::other)? {
        probe::Args { port: Some(port), log, .. } => Some(probe::Probe::open(port, log.as_deref(), o.palette)?),
        _ => None,
    };
    let mut samples = [0i16; 368];
    let mut next = clock.micros();
    let mut shown = 0u64;
    // Set when a press of T has opened the typed line: the "t" the window sends next is not typed.
    let mut skip_t = false;
    loop {
        events.clear();
        window.poll(&mut events);
        for event in events.iter() {
            match event {
                InputEvent::Quit => return close_log(&mut game, &mut file),
                InputEvent::ToggleFullscreen => window.toggle_fullscreen(),
                InputEvent::Press(Key::Dev1) => {
                    setting = next_setting(setting);
                }
                // Shift is held to run. While the line has the keys it changes nothing: Enter says.
                InputEvent::Press(Key::Run) | InputEvent::Release(Key::Run) if game.typing() => {}
                InputEvent::Press(Key::Run) => game.set_running(true),
                InputEvent::Release(Key::Run) => game.set_running(false),
                // While the free line has the keys, Z and X are letters: the window says which presses came
                // from the letter (`PressLetter`), where Enter and Esc are `Press` and always keys.
                InputEvent::Press(key) => skip_t = side::say::press(&mut game, *key, false),
                InputEvent::PressLetter(key, _) => skip_t = side::say::press(&mut game, *key, true),
                InputEvent::Release(key) => game.key(*key, false),
                InputEvent::Char(_) if std::mem::take(&mut skip_t) => {}
                InputEvent::Char('+' | '=') if !game.typing() => game.zoom_by(1),
                InputEvent::Char('-' | '_') if !game.typing() => game.zoom_by(-1),
                InputEvent::Char(c) if !game.typing() && game.developer_key(*c) => {}
                InputEvent::Char(c) => game.typed(*c),
                InputEvent::Paste(text) => game.pasted(text),
            }
        }
        // The window may want another frame size after a resize or a switch to or from
        // the full screen: a new frame, and the screen solved again for it. Neither is
        // part of the game's state.
        let (w, h) = window.frame_size();
        if (w, h) != (frame.w, frame.h) {
            frame = Frame::new(w, h);
            paint_palette(setting, &game, &mut frame);
            chosen = chosen.at(w as i32, h as i32);
        }
        game.screen = chosen.viewed(game.side_hidden());
        let mouse = game.zoomed_mouse(window.mouse());
        side::mouse(&mut game, mouse);
        if game.winter_finished() { return close_log(&mut game, &mut file); }
        #[cfg(feature = "probe")]
        if let Some(p) = probe.as_mut() {
            if p.poll(&mut game) { return close_log(&mut game, &mut file); }
        }
        let stepped_from = clock.micros();
        game.step();
        let step_us = clock.micros() - stepped_from;
        print_log(&mut game, o.dev);
        keep_records(&mut game, &o.record)?;
        if let Some(f) = file.as_mut() {
            f.keep(&mut game.journal, game.sim.now())?;
        }
        paint_palette(setting, &game, &mut frame);
        // The drawing rate (speeds.rs): the game steps on every frame, but a frame is drawn only on
        // every n-th. At the default of one, every frame is drawn, as before.
        let drawing = shown.is_multiple_of(u64::from(game.speeds().of(speeds::Rate::Drawing)));
        let drawn_from = clock.micros();
        if drawing {
            draw_frame(&mut frame, &mut game);
        }
        let draw_us = clock.micros() - drawn_from;
        if drawing {
            game.frame_us = Some((step_us.min(u64::from(u32::MAX)) as u32, draw_us.min(u64::from(u32::MAX)) as u32));
            if let Some(r) = game.research.as_mut() { r.time(step_us, draw_us); }
            window.present(&frame);
        }
        if let Some(sink) = sound.as_deref_mut() {
            sounds.cues(&game);
            // Keep about a tenth of a second queued, one frame's worth at a time.
            let target = (audio::RATE / 10) as usize;
            for _ in 0..target.div_ceil(samples.len()) {
                let pending = sink.pending();
                if pending >= target { break; }
                sounds.music.render(&mut samples);
                sink.submit(&samples);
                // A failed device may accept nothing. Always return to input polling.
                if sink.pending() <= pending { break; }
            }
        }
        shown += 1;
        if o.frames != 0 && shown >= o.frames {
            return close_log(&mut game, &mut file);
        }
        next += STEP_MICROS;
        let now = clock.micros();
        if next > now {
            clock.sleep(next - now);
        } else {
            next = now;
        }
    }
}

/// A session with the old speech, for the tests of the menu talk and the old voices.
#[cfg(test)]
pub(crate) fn session_old(o: &Options, logged: bool) -> Game {
    session_with(o, logged, Some(town::organic::SpeechMode::Old))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A session from keys alone: walk to the board, read two entries, walk on, wait.
    fn keyed() -> u64 {
        let o = Options { seed: 1, scale: 2, tile: 32, frames: 0, palette: 0, shot: None, size: 44, people: 16, warp: 0, mute: true, dev: false, keys: String::new(), board: 8, at: String::new(), record: None, log: None, no_log: false, demo: None, group_conversations: false, scenario: None, no_trial: false, living: None, road: false };
        let mut g = session(&o, false);
        let at = g.board.at;
        g.x = at.x * g.tile + g.tile / 2;
        g.y = (at.y + 1) * g.tile + g.tile * 3 / 4;
        feed(&mut g, "Z,Z,Z,Down,Z,X,D:40,S:20,Tab,Down,X,F4,Wait:300,F4,A:30");
        g.hash()
    }

    #[test]
    fn the_same_keys_give_the_same_state_twice() {
        assert_eq!(keyed(), keyed());
    }

    fn rendered(s: &mut Sound, n: usize) -> i32 {
        let mut out = vec![0i16; n];
        s.music.render(&mut out);
        out.iter().map(|&x| (x as i32).abs()).max().unwrap_or(0)
    }

    fn heard(music: bool, effects: bool, walked: u32) -> i32 {
        let mut g = game::Game::new(&world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() }, 32);
        g.audible = audible::Audible { music, effects, volume: 100 };
        let mut s = Sound::new(&g);
        s.cues(&g);
        rendered(&mut s, 16384);
        g.walked = walked;
        s.cues(&g);
        rendered(&mut s, 2048);
        rendered(&mut s, 2048)
    }

    #[test]
    fn music_off_is_near_silence_but_a_step_still_sounds() {
        assert!(heard(true, true, 0) > 8, "the music plays");
        assert!(heard(false, true, 0) <= 8, "music off: silence");
    }

    #[test]
    fn effects_off_adds_no_step_note() {
        let step = |effects: bool| {
            let mut g = game::Game::new(&world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() }, 32);
            g.audible = audible::Audible { music: false, effects, volume: 100 };
            let mut s = Sound::new(&g);
            s.cues(&g);
            rendered(&mut s, 16384);
            g.walked = 1;
            s.cues(&g);
            rendered(&mut s, 600)
        };
        assert!(step(true) > 8, "a step sounds");
        assert!(step(false) <= 8, "effects off: no step");
    }

    #[test]
    fn the_new_key_words_parse() {
        let keys = parse_keys("w,a,s,d,e,t,c,i,p,r,j,h:2");
        assert_eq!(keys, vec![
            (Some(Key::WalkUp), 1), (Some(Key::WalkLeft), 1), (Some(Key::WalkDown), 1), (Some(Key::WalkRight), 1),
            (Some(Key::Act), 1), (Some(Key::Talk), 1), (Some(Key::Page(0)), 1), (Some(Key::Page(1)), 1),
            (Some(Key::Page(2)), 1), (Some(Key::Page(3)), 1), (Some(Key::Page(4)), 1), (Some(Key::Hints), 2)]);
    }

    #[test]
    fn the_page_key_words_parse() {
        let keys = parse_keys("PageUp, pagedown:3,PAGEUP");
        assert_eq!(keys, vec![(Some(Key::PageUp), 1), (Some(Key::PageDown), 3), (Some(Key::PageUp), 1)]);
    }

    #[test]
    fn the_frame_size_is_read_apart_from_the_maps_size() {
        let args = |list: &[&str]| list.iter().map(|a| a.to_string()).collect::<Vec<_>>();
        assert_eq!(frame_size_of(&args(&[])), Ok((platform::DEFAULT_W, platform::DEFAULT_H)));
        assert_eq!(frame_size_of(&args(&["--size", "640x480"])), Ok((640, 480)));
        assert_eq!(frame_size_of(&args(&["--seed", "3", "--size", "1280x720"])), Ok((1280, 720)));
        assert_eq!(frame_size_of(&args(&["--size", "60"])), Ok((platform::DEFAULT_W, platform::DEFAULT_H)));
        assert!(frame_size_of(&args(&["--size", "10x480"])).is_err());
        assert!(frame_size_of(&args(&["--size", "axb"])).is_err());
        assert_eq!(parse_options(&args(&["--size", "1280x720"])).size, 44);
        assert_eq!(parse_options(&args(&["--size", "60"])).size, 60);
        assert!(layout_of(&args(&["--layout", "whole"]), (800, 600)).is_err(), "the whole frame is gone");
        let s = layout_of(&args(&["--layout", "split"]), (800, 600)).unwrap();
        assert_eq!((s.frame.w, s.frame.h, s.world.w + s.side.w), (800, 600, 800));
        let s = layout_of(&args(&[]), (1280, 720)).unwrap();
        assert_eq!((s.frame.w, s.world.w + s.side.w), (1280, 1280));
    }

    #[test]
    fn the_player_is_organic_and_living_unless_told_otherwise() {
        use town::organic::SpeechMode::{Old, Organic};
        let args = |list: &[&str]| list.iter().map(|a| a.to_string()).collect::<Vec<_>>();
        // No flags: organic speech and the living world on.
        let plain = args(&[]);
        let o = parse_options(&plain);
        assert_eq!(speech_of(&plain, o.demo.is_some()), Ok(Organic));
        assert!(living_on(&o, Organic), "a plain launch has the living world on");
        // `--speech old` restores the old speech, and the living world stays off.
        let old = args(&["--speech", "old"]);
        let o = parse_options(&old);
        assert_eq!(speech_of(&old, o.demo.is_some()), Ok(Old));
        assert!(!living_on(&o, Old));
        // `--living off` turns the living world off and keeps organic speech.
        let off = args(&["--living", "off"]);
        let o = parse_options(&off);
        assert_eq!(speech_of(&off, o.demo.is_some()), Ok(Organic));
        assert!(!living_on(&o, Organic), "--living off is explicit");
        // `--speech old --living on` is old speech with the living world on.
        let mixed = args(&["--speech", "old", "--living", "on"]);
        let o = parse_options(&mixed);
        assert!(living_on(&o, speech_of(&mixed, false).unwrap()));
        // `--demo` keeps the old speech and the living world off, as before.
        let demo = args(&["--demo", "evening"]);
        let o = parse_options(&demo);
        assert_eq!(speech_of(&demo, o.demo.is_some()), Ok(Old));
        assert!(!living_on(&o, Old));
        // The road is living on, with or without `--speech`.
        let road = args(&["--scenario", "road", "--speech", "old"]);
        let o = parse_options(&road);
        assert!(living_on(&o, speech_of(&road, false).unwrap()));
        // A bad word or a missing value is an error, not a silent default.
        assert!(speech_of(&args(&["--speech", "loud"]), false).is_err());
        assert!(speech_of(&args(&["--speech"]), false).is_err());
    }

    #[test]
    fn the_game_defaults_to_the_full_profile() {
        let args = |list: &[&str]| list.iter().map(|a| a.to_string()).collect::<Vec<_>>();
        // An empty argument list is the full game: net minds with the bandit, memory, belief about
        // belief, attention around the player, a neurotic leader, the living world, organic speech.
        let full = launch_args(&args(&[])).unwrap();
        assert_eq!(town::profile::profile_of(&[], default_profile(&[])).unwrap().name, "full");
        let research = research_options(&full).unwrap();
        assert!(research.minds.is_some() && research.affect);
        assert_eq!(speech_of(&full, false), Ok(town::organic::SpeechMode::Organic));
        assert!(living_on(&parse_options(&full), town::organic::SpeechMode::Organic));
        assert!(tasks::leader_of(&full).unwrap().is_some());
        for name in ["--memory", "--nested", "--attention"] {
            assert_eq!(switch_of(&full, name), Ok(Some(true)), "{name}");
        }
        // `--profile dev` is the game as it was: no option added.
        assert_eq!(launch_args(&args(&["--profile", "dev", "--seed", "3"])).unwrap(), args(&["--seed", "3"]));
        // An option by hand beats the profile; a demo keeps dev; a wrong name is an error naming the valid ones.
        let hand = launch_args(&args(&["--will", "rules", "--leader", "off", "--attention", "off"])).unwrap();
        assert!(research_options(&hand).unwrap().minds.is_none());
        assert!(tasks::leader_of(&hand).unwrap().is_none());
        assert_eq!(switch_of(&hand, "--attention"), Ok(Some(false)));
        assert_eq!(launch_args(&args(&["--demo", "evening"])).unwrap(), args(&["--demo", "evening"]));
        assert!(launch_args(&args(&["--profile", "fast"])).unwrap_err().contains("use full, dev, "));
        // The tests themselves run with no profile: the game as before.
        assert!(super::args().iter().all(|a| a != "--will"));
    }

    #[test]
    fn attention_follows_the_player_step_by_step() {
        let mut g = session(&parse_options(&[]), false);
        assert!(g.life.attention().is_none(), "off unless asked");
        g.enable_attention();
        let start = g.life.attention().unwrap().focus();
        g.x += g.tile * 6;
        g.step();
        let now = g.life.attention().unwrap().focus();
        assert_eq!(now, g.spot());
        assert_ne!(now, start, "the focus moved with the player");
    }

    #[test]
    fn keys_parse_with_holds_and_waits() {
        let keys = parse_keys("Z, Down,Right:30,wait:5,bogus,Esc");
        assert_eq!(keys, vec![(Some(Key::Confirm), 1), (Some(Key::Down), 1), (Some(Key::Right), 30), (None, 5), (Some(Key::Cancel), 1)]);
    }
}
