//! Runs without a window: scripted play, a picture of its last moment, and the drawing they share with the loop.

use crate::game::Game;
use crate::{args, feed, frame_size, keep_records, layout, log_path, open_log, paint_palette, portraits_of, print_log, session, zoom_of, Options};
use crate::{bench, scenario, screen, shot, view};
use platform::{Clock, Frame};
#[cfg(test)]
use crate::session_with;

/// Draws the world, the side (and the research panel over it) and the pointer.
pub(crate) fn draw_frame(frame: &mut Frame, game: &mut Game) {
    view::frame(frame, game);
}

/// Research mode, for a picture: one step and one drawing, timed by the platform's clock, so
/// that the panel shows numbers where no frame loop ran.
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) fn time_frame(game: &mut Game, frame: &mut Frame, clock: &dyn Clock) {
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

/// `try_play_in` on the default screen.
#[cfg(test)]
pub(crate) fn try_play(o: &Options) -> std::io::Result<Game> {
    try_play_in(o, screen::Screen::split())
}

/// Plays `frames` frames with no input, then the keys, without a window, with the
/// screen cut as `screen`; writes the chronicle when `--log` names a file.
pub(crate) fn try_play_in(o: &Options, screen: screen::Screen) -> std::io::Result<Game> {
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
pub(crate) fn play(o: &Options) -> Game {
    try_play(o).expect("scripted play")
}

/// Plays `frames` frames with no input and writes the last one to a file.
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) fn shoot(o: &Options, path: &str) -> bool {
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

/// A session with the old speech, for the tests of the menu talk and the old voices.
#[cfg(test)]
pub(crate) fn session_old(o: &Options, logged: bool) -> Game {
    session_with(o, logged, Some(town::organic::SpeechMode::Old))
}
