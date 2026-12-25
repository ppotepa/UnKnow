//! The frame loop and what it keeps between turns: the pace of the steps, the chronicle and the records.

use crate::game::Game;
#[cfg(feature = "probe")]
use crate::probe;
use crate::session::{self, log_path, open_log, session};
use crate::{args, draw_frame, feed, layout_of, next_setting, paint_palette, portraits_of, print_log, zoom_of, Options, Sound};
use crate::{input_batch, journal, screen, side, speeds, view};
use platform::{AudioSink, Clock, Frame, Window};

/// Real microseconds per simulation step (60 steps a second).
pub(crate) const STEP_MICROS: u64 = 16_667;

/// The most steps the windowed loop runs for one drawn frame; the time beyond them is dropped, so that a slow machine
/// slows the game down instead of falling ever further behind.
pub(crate) const MOST_STEPS: u64 = 6;

/// The time the windowed loop has let pass and the world has not stepped yet.
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) struct Pace {
    at: u64,
    owed: i64,
    /// Steps run since a frame was last drawn.
    undrawn: u64,
}

#[cfg_attr(not(windows), allow(dead_code))]
impl Pace {
    /// A loop that starts at `now` owes one step.
    pub(crate) fn new(now: u64) -> Pace {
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

/// The probe's no-window run (`--probe-port N --no-window`): true when it ran and is over.
/// Without the `probe` feature the probe's options are refused.
#[cfg(feature = "probe")]
pub(crate) fn probe_only(o: &Options) -> bool {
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
pub(crate) fn probe_only(_: &Options) -> bool {
    if args().iter().any(|a| matches!(a.as_str(), "--probe-port" | "--no-window" | "--probe-log")) {
        eprintln!("This build has no probe: build with --features probe");
        std::process::exit(2);
    }
    false
}

/// Appends the decisions recorded since the last call to the record file.
pub(crate) fn keep_records(game: &mut Game, path: &Option<String>) -> std::io::Result<()> {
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

/// Ends the chronicle of a run with its state hash and writes the rest of it.
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) fn close_log(game: &mut Game, file: &mut Option<journal::LogFile>) -> std::io::Result<()> {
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
pub(crate) fn run(window: &mut dyn Window, clock: &dyn Clock, mut sound: Option<&mut dyn AudioSink>, o: &Options) -> std::io::Result<()> {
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
        // Such a run tells the picture the time by its turns too, so that the dark of a passage lasts as many of them on
        // every machine.
        if lockstep {
            view::hand_time(&mut game, std::time::Duration::from_micros(shown * STEP_MICROS));
        }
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
