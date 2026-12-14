//! The game: wires the adapters to the core and runs the frame loop.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod beasts;
mod board;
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
mod demo_tests;
mod hover;
mod interior;
mod jot;
mod journal;
mod known;
mod lines;
mod looks;
mod notices;
mod pointer;
mod portrait;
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
mod room;
mod request;
mod scribe;
mod screen;
mod side;
mod things;
mod view;
mod wild;

use audio::Synth;
use platform::{AudioSink, Clock, Frame, InputEvent, Key, Window};
use present::canvas::Canvas;
use present::palette::{apply, PALETTES};
use game::Game;
use world::Params;

/// Real microseconds per simulation step (60 steps a second).
const STEP_MICROS: u64 = 16_667;

/// The palette setting that follows the hour of the game.
const AUTO: usize = usize::MAX;

/// The palette in use for a setting: the one chosen by hand, or the one of the hour.
fn palette_for(setting: usize, game: &Game) -> usize {
    if setting == AUTO { present::palette::for_hour(game.sim.now().hour()) } else { setting }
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
}

fn options() -> Options {
    parse_options(&std::env::args().skip(1).collect::<Vec<_>>())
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
        no_log: false, demo: None, group_conversations: false, scenario: None, no_trial: false,
    };
    let mut i = 0;
    while i < args.len() {
        if matches!(args[i].as_str(), "--dev" | "--no-log" | "--no-trial" | "--group-conversations") {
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
            "--scenario" => o.scenario = Some(args[i + 1].clone()),
            "--seed" => o.seed = value,
            "--scale" => o.scale = value.clamp(1, 8) as u32,
            "--tile" => o.tile = (value.clamp(16, 64) as i32) & !1,
            "--frames" => o.frames = value,
            "--size" => o.size = value.clamp(40, 128) as u16,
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

/// The screen chosen by `--layout whole|split|FILE` among the process's arguments: the
/// whole frame as before, the default table of `pane::layout` (also with no option), or a
/// table read from a file. Read here, because the core and the side read no files.
fn layout_of(args: &[String]) -> Result<screen::Screen, String> {
    let value = args.iter().position(|a| a == "--layout").map(|i| args.get(i + 1).map(String::as_str).ok_or("Missing value for --layout"));
    match value.transpose()?.unwrap_or("split") {
        "whole" => Ok(screen::Screen::whole()),
        "split" => screen::Screen::from_table(pane::layout::DEFAULT),
        path => {
            let text = std::fs::read_to_string(path).map_err(|e| format!("Cannot read the layout table {path}: {e}"))?;
            // Read once per run and kept for the whole of it.
            screen::Screen::from_table(Box::leak(text.into_boxed_str())).map_err(|e| format!("Layout table {path}: {e}"))
        }
    }
}

/// The screen chosen on the command line; a bad choice ends the run.
fn layout() -> screen::Screen {
    layout_of(&std::env::args().skip(1).collect::<Vec<_>>()).unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(2)
    })
}

fn play_script(o: &Options) -> bool {
    if o.scenario.is_none() { return false; }
    match try_play_in(o, layout()) {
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
    let Some(mut window) = Win32Window::open("UnKnow", o.scale) else {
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
    eprintln!("no platform adapter for this system yet");
    std::process::exit(2);
}

/// Turns what just happened in the game into notes: steps, speech, and a slow
/// background line that darkens with the town's mood.
#[cfg_attr(not(windows), allow(dead_code))]
fn cues(synth: &mut Synth, game: &Game, said: &mut usize) {
    if game.walked % 16 == 1 {
        synth.play(0, audio::footstep(false));
    }
    let speaking = game.bubbles.len() + game.conv.as_ref().map_or(0, |c| c.talk.exchanges() as usize);
    if speaking > *said {
        synth.play(1, audio::blip(game.age as u32));
    }
    *said = speaking;
    if game.age.is_multiple_of(54) {
        let seed = game.sim.world().params.seed;
        synth.play(2, audio::ambient((game.age / 54) as u32, game.sim.mood().level().0, seed));
    }
}

/// The simulation starts at 06:00; the demo starts at noon.
const NOON: u32 = 6 * 3600;

/// Where the chronicle of a run goes: `--log PATH`, or for a windowed run the
/// default file under `logs/`; nowhere with `--no-log`.
fn log_path(o: &Options, windowed: bool) -> Option<String> {
    if o.no_log {
        return None;
    }
    o.log.clone().or_else(|| windowed.then(|| journal::LogFile::default_path(o.seed)))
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
    let journal = if logged { journal::Journal::on(&run_options(o)) } else { journal::Journal::off() };
    let mut game = Game::start(&Params { seed: o.seed, size: o.size, people: o.people }, o.tile, journal);
    if o.demo.is_some() || o.group_conversations {
        game.life.enable_group_conversations();
    }
    game.resize_board(o.board);
    if let Some(span) = o.demo {
        game.sim.set_tidings(false);
        game.catch_up_town(NOON);
        game.open_winter(span, !o.no_trial);
        if o.warp > 0 { game.catch_up_town(o.warp * 60); }
    } else {
        game.catch_up_town(NOON + o.warp * 60);
    }
    game.place_player(&o.at);
    game.overlay = o.dev;
    if o.record.is_some() {
        game.records = Some(Vec::new());
    }
    game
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
            "h" => Some(Key::Hints),
            "wait" => None,
            _ => continue,
        };
        out.push((key, frames));
    }
    out
}

/// Plays the keys into the game: each is pressed, held for its frames, released,
/// and one more frame passes; "Shift+" before a key runs. A part between bars that starts with "@", such as
/// "|@board|", moves the player there instead, for a developer's run.
fn feed(game: &mut Game, spec: &str) {
    for part in spec.split('|') {
        match part.trim().strip_prefix('@') {
            Some(at) => game.place_player(at),
            None => press_keys(game, part),
        }
    }
}

fn press_keys(game: &mut Game, spec: &str) {
    for token in spec.split(',').map(str::trim).filter(|t| !t.is_empty()) {
        // "Click:320:200", "RClick", "Wheel:-1" and "Move:320:200" are the mouse.
        if let Some(word) = pointer::parse_word(token) {
            game.word(word);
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

/// `try_play_in` on the whole frame, as the game was before the side.
#[cfg(test)]
fn try_play(o: &Options) -> std::io::Result<Game> {
    try_play_in(o, screen::Screen::whole())
}

/// Plays `frames` frames with no input, then the keys, without a window, with the
/// screen cut as `screen`; writes the chronicle when `--log` names a file.
fn try_play_in(o: &Options, screen: screen::Screen) -> std::io::Result<Game> {
    if o.scenario.is_some() && (o.demo.is_none() || !o.keys.is_empty() || !o.at.is_empty() || o.warp != 0 || o.frames != 0) {
        return Err(std::io::Error::other("Use --scenario with --demo and no --at, --warp, --keys or --frames"));
    }
    let path = log_path(o, false);
    journal::separate_outputs(path.as_deref(), o.record.as_deref())?;
    let mut file = path.as_deref().map(journal::LogFile::create).transpose()?;
    let mut game = session(o, file.is_some());
    game.screen = screen;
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
    let mut frame = Frame::new();
    let chosen = layout();
    let mut game = match try_play_in(o, chosen) {
        Ok(game) => game,
        Err(error) => {
            eprintln!("Output failed: {error}");
            return false;
        }
    };
    apply(&PALETTES[palette_for(o.palette, &game)], &mut frame);
    game.overlay = o.dev || o.scale == 1;
    print_log(&mut game, o.dev);
    game.screen = side::screen_for(&game, chosen);
    view::game(&mut Canvas::new(&mut frame), &game);
    side::draw(&mut frame, &game);
    pointer::draw(&mut Canvas::new(&mut frame), &game);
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
    let mut frame = Frame::new();
    let mut setting = o.palette;
    let path = log_path(o, true);
    journal::separate_outputs(path.as_deref(), o.record.as_deref())?;
    let chosen = layout_of(&std::env::args().skip(1).collect::<Vec<_>>()).map_err(std::io::Error::other)?;
    let mut game = session(o, path.is_some());
    game.screen = side::screen_for(&game, chosen);
    feed(&mut game, &o.keys);
    let mut applied = palette_for(setting, &game);
    apply(&PALETTES[applied], &mut frame);
    let mut file = path.as_deref().map(journal::LogFile::create).transpose()?;
    let mut events = Vec::new();
    let mut synth = Synth::new();
    let mut samples = [0i16; 368];
    let mut said = 0;
    let mut next = clock.micros();
    let mut shown = 0u64;
    loop {
        events.clear();
        window.poll(&mut events);
        for event in &events {
            match *event {
                InputEvent::Quit => return close_log(&mut game, &mut file),
                InputEvent::ToggleFullscreen => window.toggle_fullscreen(),
                InputEvent::Press(Key::Dev1) => {
                    setting = next_setting(setting);
                }
                InputEvent::Press(Key::Run) => game.set_running(true),
                InputEvent::Release(Key::Run) => game.set_running(false),
                InputEvent::Press(key) => game.key(key, true),
                InputEvent::Release(key) => game.key(key, false),
                InputEvent::Char(_) => {}
            }
        }
        // The pointer is read against the screen the game shows in its present state.
        game.screen = side::screen_for(&game, chosen);
        game.mouse(window.mouse());
        if game.winter_finished() { return close_log(&mut game, &mut file); }
        game.step();
        print_log(&mut game, o.dev);
        keep_records(&mut game, &o.record)?;
        if let Some(f) = file.as_mut() {
            f.keep(&mut game.journal, game.sim.now())?;
        }
        let want = palette_for(setting, &game);
        if want != applied {
            applied = want;
            apply(&PALETTES[applied], &mut frame);
        }
        game.screen = side::screen_for(&game, chosen);
        view::game(&mut Canvas::new(&mut frame), &game);
        side::draw(&mut frame, &game);
        pointer::draw(&mut Canvas::new(&mut frame), &game);
        window.present(&frame);
        if let Some(sink) = sound.as_deref_mut() {
            cues(&mut synth, &game, &mut said);
            // Keep about a tenth of a second queued, one frame's worth at a time.
            let target = (audio::RATE / 10) as usize;
            for _ in 0..target.div_ceil(samples.len()) {
                let pending = sink.pending();
                if pending >= target { break; }
                synth.render(&mut samples);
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

#[cfg(test)]
mod tests {
    use super::*;

    /// A session from keys alone: walk to the board, read two entries, walk on, wait.
    fn keyed() -> u64 {
        let o = Options { seed: 1, scale: 2, tile: 32, frames: 0, palette: 0, shot: None, size: 44, people: 16, warp: 0, mute: true, dev: false, keys: String::new(), board: 8, at: String::new(), record: None, log: None, no_log: false, demo: None, group_conversations: false, scenario: None, no_trial: false };
        let mut g = session(&o, false);
        let at = g.board.at;
        g.x = at.x * g.tile + g.tile / 2;
        g.y = (at.y + 1) * g.tile + g.tile * 3 / 4;
        feed(&mut g, "Z,Z,Z,Down,Z,X,Right:40,Down:20,Tab,Down,X,F4,Wait:300,F4,Left:30");
        g.hash()
    }

    #[test]
    fn the_same_keys_give_the_same_state_twice() {
        assert_eq!(keyed(), keyed());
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
    fn keys_parse_with_holds_and_waits() {
        let keys = parse_keys("Z, Down,Right:30,wait:5,bogus,Esc");
        assert_eq!(keys, vec![(Some(Key::Confirm), 1), (Some(Key::Down), 1), (Some(Key::Right), 30), (None, 5), (Some(Key::Cancel), 1)]);
    }
}
