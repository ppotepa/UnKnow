//! The game: wires the adapters to the core and runs the frame loop.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod beasts;
mod board;
mod book;
mod converse;
mod game;
mod interior;
mod jot;
mod journal;
mod known;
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
mod room;
mod scribe;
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
    /// Key presses fed in before `--shot` writes its picture, such as "Z,Down,Z" or "Right:30".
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
}

fn options() -> Options {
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
        no_log: false,
    };
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--dev" || args[i] == "--no-log" {
            o.dev |= args[i] == "--dev";
            o.no_log |= args[i] == "--no-log";
            i += 1;
            continue;
        }
        if i + 1 >= args.len() {
            break;
        }
        let value = args[i + 1].parse::<u64>().unwrap_or(0);
        match args[i].as_str() {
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

#[cfg(windows)]
fn main() {
    use platform_win32::{Win32Audio, Win32Clock, Win32Window};

    let o = options();
    if let Some(path) = &o.shot {
        std::process::exit(if shoot(&o, path) { 0 } else { 1 });
    }
    let Some(mut window) = Win32Window::open("UKNOWN", o.scale) else {
        std::process::exit(2);
    };
    let clock = Win32Clock::new();
    // The game runs without sound when no device opens.
    let mut sound = if o.mute { None } else { Win32Audio::open(audio::RATE) };
    run(&mut window, &clock, sound.as_mut().map(|s| s as &mut dyn AudioSink), &o);
}

#[cfg(not(windows))]
fn main() {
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
    format!("board:{} warp:{} at:{} ", o.board, o.warp, if o.at.is_empty() { "-" } else { &o.at })
}

/// Starts a session from the options, at noon plus the warp; it keeps a
/// chronicle when `logged`.
fn session(o: &Options, logged: bool) -> Game {
    let journal = if logged { journal::Journal::on(&run_options(o)) } else { journal::Journal::off() };
    let mut game = Game::start(&Params { seed: o.seed, size: o.size, people: o.people }, o.tile, journal);
    game.resize_board(o.board);
    game.sim.advance(NOON + o.warp * 60);
    game.prejot();
    game.place_player(&o.at);
    game.overlay = o.dev;
    if o.record.is_some() {
        game.records = Some(Vec::new());
    }
    game
}

/// Appends the decisions recorded since the last call to the record file.
fn keep_records(game: &mut Game, path: &Option<String>) {
    use std::io::Write;
    let (Some(path), Some(list)) = (path, game.records.as_mut()) else { return };
    if list.is_empty() {
        return;
    }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = f.write_all(list.concat().as_bytes());
    }
    list.clear();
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

/// Plays `frames` frames with no input, then the keys, without a window;
/// writes the chronicle when `--log` names a file.
fn play(o: &Options) -> Game {
    let path = log_path(o, false);
    let mut game = session(o, path.is_some());
    let mut file = path.as_deref().and_then(journal::LogFile::create);
    for _ in 0..o.frames {
        game.step();
    }
    feed(&mut game, &o.keys);
    game.jot_end();
    if let Some(f) = file.as_mut() {
        f.finish(&game.journal);
    }
    game
}

/// Plays `frames` frames with no input and writes the last one to a file.
#[cfg_attr(not(windows), allow(dead_code))]
fn shoot(o: &Options, path: &str) -> bool {
    let mut frame = Frame::new();
    let mut game = play(o);
    apply(&PALETTES[palette_for(o.palette, &game)], &mut frame);
    game.overlay = o.dev || o.scale == 1;
    print_log(&mut game, o.dev);
    keep_records(&mut game, &o.record);
    view::game(&mut Canvas::new(&mut frame), &game);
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
fn close_log(game: &mut Game, file: &mut Option<journal::LogFile>) {
    if let Some(f) = file.as_mut() {
        game.jot_end();
        f.finish(&game.journal);
    }
}

/// The frame loop. It knows the ports only, never the adapter behind them.
#[cfg_attr(not(windows), allow(dead_code))]
fn run(window: &mut dyn Window, clock: &dyn Clock, mut sound: Option<&mut dyn AudioSink>, o: &Options) {
    let mut frame = Frame::new();
    let mut setting = o.palette;
    let path = log_path(o, true);
    let mut game = session(o, path.is_some());
    let mut applied = palette_for(setting, &game);
    apply(&PALETTES[applied], &mut frame);
    let mut file = path.as_deref().and_then(journal::LogFile::create);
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
        game.mouse(window.mouse());
        game.step();
        print_log(&mut game, o.dev);
        keep_records(&mut game, &o.record);
        if let Some(f) = file.as_mut() {
            f.keep(&game.journal, game.sim.now());
        }
        let want = palette_for(setting, &game);
        if want != applied {
            applied = want;
            apply(&PALETTES[applied], &mut frame);
        }
        view::game(&mut Canvas::new(&mut frame), &game);
        pointer::draw(&mut Canvas::new(&mut frame), &game);
        window.present(&frame);
        if let Some(sink) = sound.as_deref_mut() {
            cues(&mut synth, &game, &mut said);
            // Keep about a tenth of a second queued, one frame's worth at a time.
            while sink.pending() < (audio::RATE / 10) as usize {
                synth.render(&mut samples);
                sink.submit(&samples);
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
        let o = Options { seed: 1, scale: 2, tile: 32, frames: 0, palette: 0, shot: None, size: 44, people: 16, warp: 0, mute: true, dev: false, keys: String::new(), board: 8, at: String::new(), record: None, log: None, no_log: false };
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
    fn keys_parse_with_holds_and_waits() {
        let keys = parse_keys("Z, Down,Right:30,wait:5,bogus,Esc");
        assert_eq!(keys, vec![(Some(Key::Confirm), 1), (Some(Key::Down), 1), (Some(Key::Right), 30), (None, 5), (Some(Key::Cancel), 1)]);
    }
}
