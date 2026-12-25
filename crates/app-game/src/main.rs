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
mod lent;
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
mod looks_on;
mod turned;
mod music;
mod notices;
mod pointer;
#[cfg(feature = "probe")]
mod probe;
mod shop;
mod shot;
mod shots;
mod hour;
mod run;
mod sound;
#[cfg(test)]
#[path = "stage3.rs"]
mod hunt_tests;
#[cfg(test)]
#[path = "stage4.rs"]
mod rooms_tests;
#[cfg(test)]
#[path = "stage5.rs"]
mod chronicle_tests;
#[cfg(test)]
#[path = "stage6.rs"]
mod walking_tests;
#[cfg(test)]
#[path = "stage6d.rs"]
mod names_tests;
#[cfg(test)]
#[path = "stage6d2.rs"]
mod request_tests;
#[cfg(test)]
#[path = "stage6e.rs"]
mod overheard_tests;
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

#[allow(unused_imports)] // the tests of this crate reach most of these through this module
use platform::{AudioSink, Clock, Frame, InputEvent, Key, Window};
#[allow(unused_imports)] // and these
use present::palette::{apply, PALETTES};
use game::Game;
use world::Params;
use hour::{next_setting, paint_palette, AUTO};
use run::{keep_records, probe_only, run};
use shots::{draw_frame, shoot, try_play_in};
#[cfg(test)]
use shots::{play, session_old, try_play};
use sound::Sound;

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

#[path = "main_session.rs"]
mod session;
use session::{log_path, open_log, session};
#[cfg(test)]
use session::{session_with, research_options};

#[path = "main_keys.rs"]
mod keys;
use keys::{feed, print_log};
#[cfg(any(test, feature = "probe"))]
use keys::parse_keys;

#[cfg(test)]
#[path = "main_tests.rs"]
mod tests;
