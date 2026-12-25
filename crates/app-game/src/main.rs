//! The game: wires the adapters to the core and runs the frame loop.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod audible;
mod beasts;
mod board;
mod board_screen;
mod bench;
mod combat;
mod payoff;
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
mod hover;
mod minimap;
mod input_batch;
mod objects;
mod focus;
mod figures;
mod jot;
mod jot_talk;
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
mod doors;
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
mod trade_screen;
mod typed_trade;
mod speeds;
mod devview;
#[cfg(test)]
mod speeds_tests;
#[cfg(test)]
mod type_tests;

use audio::Music;
#[allow(unused_imports)] // the tests of this crate reach `InputEvent` and `Key` through this module
use platform::{AudioSink, Clock, Frame, InputEvent, Key, Window};
use present::palette::{apply, PALETTES};
use game::Game;
use world::Params;

/// Real microseconds per simulation step (60 steps a second).
const STEP_MICROS: u64 = 16_667;

/// The most steps the windowed loop runs for one drawn frame; the time beyond them is dropped, so that a slow machine
/// slows the game down instead of falling ever further behind.
const MOST_STEPS: u64 = 6;

/// The time the windowed loop has let pass and the world has not stepped yet.
#[cfg_attr(not(windows), allow(dead_code))]
struct Pace {
    at: u64,
    owed: i64,
    /// Steps run since a frame was last drawn.
    undrawn: u64,
}

#[cfg_attr(not(windows), allow(dead_code))]
impl Pace {
    /// A loop that starts at `now` owes one step.
    fn new(now: u64) -> Pace {
        Pace { at: now, owed: STEP_MICROS as i64, undrawn: 0 }
    }

    /// The steps to run at `now`. A step a quarter early is run: sleeping is not exact.
    fn due(&mut self, now: u64) -> u64 {
        let step = STEP_MICROS as i64;
        self.owed += now.saturating_sub(self.at) as i64;
        self.at = now;
        let due = (self.owed + step / 4).div_euclid(step).max(0) as u64;
        let run = due.min(MOST_STEPS.saturating_sub(self.undrawn));
        self.owed = if run < due { 0 } else { self.owed - run as i64 * step };
        self.undrawn += run;
        run
    }

    /// The world waits: the time until `now` is not owed.
    fn hold(&mut self, now: u64) {
        (self.at, self.owed) = (now, 0);
    }

    fn drawn(&mut self) {
        self.undrawn = 0;
    }
}

/// The palette setting that follows the hour of the game.
const AUTO: usize = usize::MAX;

/// Paints the frame's palette for a setting: the light of the game's minute when the setting
/// follows the time (it changes at every minute), else the palette chosen by hand.
fn paint_palette(setting: usize, game: &Game, frame: &mut Frame) {
    if setting == AUTO {
        apply(&sky_palette(game), frame);
    } else {
        apply(&PALETTES[setting], frame);
    }
}

/// The colours of this minute under this sky, season and moon (decisions 341 and 345).
fn sky_palette(game: &Game) -> present::palette::Palette {
    let now = game.sim.now();
    let (sky, season) = view::sky_of(game);
    present::palette::light_with(now.hour() * 60 + now.minute(), now.moon(), sky, season)
}

/// The next setting when the palette key is pressed: each palette in turn, then back to the hour.
fn next_setting(setting: usize) -> usize {
    match setting {
        AUTO => 0,
        n if n + 1 >= PALETTES.len() => AUTO,
        n => n + 1,
    }
}

#[path = "main_options.rs"]
mod options;
use options::{Options, options, layout_of, args, portraits_of, zoom_of, frame_size, layout, play_script};
#[cfg(test)]
use options::{speech_of, living_on, parse_options, switch_of, frame_size_of, fine_of, default_profile, launch_args};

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
    walked: u32,
}

#[cfg_attr(not(windows), allow(dead_code))]
impl Sound {
    fn new(game: &Game) -> Self {
        let seed = game.sim.world().params.seed;
        Sound { music: Music::new(seed), director: music::Director::new(), breath: music::Breath::new(seed), said: 0, last: game.sim.now(), walked: game.walked }
    }

    /// Turns what just happened in the game into notes: steps and speech on the effect
    /// voices, and the director's orders to the music (docs/music-knowledge.md).
    fn cues(&mut self, game: &Game) {
        let heard = game.audible;
        self.music.set_music(heard.music);
        self.music.set_volume((u32::from(audio::music::DEFAULT_VOLUME) * u32::from(heard.volume.min(100)) / 100) as u8);
        // A talk changes no theme: the music steps back under it.
        self.music.duck(if game.conv.is_some() { music::TALK_DUCK } else { 100 });
        // One footstep for every sixteen steps walked, however many of them a turn of the loop ran.
        if (game.walked + 15) / 16 > (self.walked + 15) / 16 && heard.effects {
            self.music.effect(0, audio::footstep(false));
        }
        self.walked = game.walked;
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

#[path = "main_session.rs"]
mod session;
use session::{log_path, open_log, session};
#[cfg(test)]
use session::{session_with, research_options};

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

#[path = "main_keys.rs"]
mod keys;
use keys::{feed, print_log};
#[cfg(any(test, feature = "probe"))]
use keys::parse_keys;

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
    let mut file = open_log(log_path(o, false).as_ref(), &session::other_outputs(o.record.as_deref(), None))?;
    let mut game = session(o, file.is_some());
    game.screen = screen;
    game.fold = screen.layout != screen::Layout::Side;
    game.portraits = portraits_of(&args());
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
    if !bench::run(&args(), &mut game, &mut frame) {
        return false;
    }
    view::still(&mut frame, &mut game);
    // Beside the image, the numbers a reader of the image is not shown.
    let mood = game.sim.mood();
    let outdoors = game.sim.bodies().iter().filter(|b| b.inside().is_none()).count();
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

/// The path `--probe-log` names, if the probe is in the build and asked for.
#[cfg(feature = "probe")]
fn probe_log_of() -> std::io::Result<Option<String>> {
    Ok(probe::Args::read(&args()).map_err(std::io::Error::other)?.log)
}

#[cfg(not(feature = "probe"))]
fn probe_log_of() -> std::io::Result<Option<String>> {
    Ok(None)
}

/// The frame loop. It knows the ports only, never the adapter behind them.
#[cfg_attr(not(windows), allow(dead_code))]
fn run(window: &mut dyn Window, clock: &dyn Clock, mut sound: Option<&mut dyn AudioSink>, o: &Options) -> std::io::Result<()> {
    let (w, h) = window.frame_size();
    let mut frame = Frame::new(w, h);
    let mut setting = o.palette;
    let path = log_path(o, true);
    // Every output of the run is checked against the others before the first is opened.
    let probe_log = probe_log_of()?;
    session::check_outputs(path.as_ref(), o.record.as_deref(), probe_log.as_deref())?;
    let mut chosen = layout_of(&args(), (w, h)).map_err(std::io::Error::other)?.finer(window.fine() as i32);
    let mut game = session(o, path.is_some());
    game.screen = chosen;
    game.zoom = zoom_of(&args());
    game.portraits = portraits_of(&args());
    game.side.typewriter.set(args().iter().any(|a| a == "--typewriter"));
    game.fold = chosen.layout != screen::Layout::Side;
    feed(&mut game, &o.keys);
    paint_palette(setting, &game, &mut frame);
    let mut file = open_log(path.as_ref(), &session::other_outputs(o.record.as_deref(), probe_log.as_deref()))?;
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
    let mut pace = Pace::new(next);
    // The letter of the press of T that opened the typed line: the character the window sends with it is not typed.
    let mut opening: input_batch::Opening = None;
    loop {
        events.clear();
        window.poll(&mut events);
        let fx = input_batch::apply_batch(&mut game, &mut opening, &events);
        for _ in 0..fx.fullscreen {
            window.toggle_fullscreen();
        }
        for _ in 0..fx.palette {
            setting = next_setting(setting);
        }
        if fx.quit {
            return close_log(&mut game, &mut file);
        }
        // The window may want another frame size or fineness after a resize or a switch to or
        // from the full screen: a new frame, and the screen solved again for it. None of it
        // is part of the game's state.
        let (w, h) = window.frame_size();
        if (w, h) != (frame.w, frame.h) {
            frame = Frame::new(w, h);
            paint_palette(setting, &game, &mut frame);
            chosen = chosen.at(w as i32, h as i32);
        }
        chosen = chosen.finer(window.fine() as i32);
        game.screen = chosen.viewed(game.side_hidden());
        let mouse = game.zoomed_mouse(window.mouse());
        side::mouse(&mut game, mouse);
        if game.winter_finished() { return close_log(&mut game, &mut file); }
        #[cfg(feature = "probe")]
        if let Some(p) = probe.as_mut() {
            if p.poll(&mut game) {
                if let Some(e) = p.take_error() {
                    eprintln!("{e}");
                }
                return close_log(&mut game, &mut file);
            }
        }
        // A run of a set number of frames, and one the probe drives, takes one step a turn, so that it plays the same
        // on every machine. The game as played takes as many as the time that has passed asks for.
        #[cfg(feature = "probe")]
        let lockstep = o.frames != 0 || probe.is_some();
        #[cfg(not(feature = "probe"))]
        let lockstep = o.frames != 0;
        let stepped_from = clock.micros();
        // In the dark of a passage the game waits for the next picture; what was typed and held stays.
        let steps = if view::waiting(&game) {
            pace.hold(stepped_from);
            0
        } else if lockstep {
            1
        } else {
            pace.due(stepped_from)
        };
        let mut ran = 0;
        while ran < steps {
            let floor = game.floor;
            game.step();
            ran += 1;
            // A door or stairs were passed: the dark begins with the next picture, and the world waits there.
            if game.floor != floor {
                break;
            }
        }
        // the time of one step, as the panels show it
        let step_us = (clock.micros() - stepped_from) / ran.max(1);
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
            pace.drawn();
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
mod pace_tests {
    use super::{Pace, MOST_STEPS, STEP_MICROS};

    #[test]
    fn a_slow_frame_is_caught_up_to_the_cap_and_the_rest_dropped() {
        let mut p = Pace::new(1000);
        assert_eq!(p.due(1000), 1);
        p.drawn();
        // turns on time, early and late by a little: one step each
        let mut now = 1000;
        for late in [0, 900, 0, 900] {
            now += STEP_MICROS;
            assert_eq!(p.due(now + late), 1);
            p.drawn();
        }
        // a frame of three steps' time
        now += 3 * STEP_MICROS;
        assert_eq!(p.due(now), 3);
        p.drawn();
        // a frame of a second: six steps, and nothing left over
        now += 1_000_000;
        assert_eq!(p.due(now), MOST_STEPS);
        assert_eq!(p.due(now + STEP_MICROS), 0, "no more before a frame is drawn");
        p.drawn();
        assert_eq!(p.due(now + 2 * STEP_MICROS), 1);
        // the dark of a passage is not caught up
        p.drawn();
        p.hold(now + 1_000_000);
        assert_eq!(p.due(now + 1_000_000 + STEP_MICROS), 1);
    }
}

#[cfg(test)]
#[path = "main_tests.rs"]
mod tests;
