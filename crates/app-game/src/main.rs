//! The game: wires the adapters to the core and runs the frame loop.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod draw;
mod scene;
mod shot;

use platform::{Clock, Frame, InputEvent, Key, Window};
use present::canvas::Canvas;
use present::palette::{apply, PALETTES};
use scene::Scene;

/// Real microseconds per simulation step (60 steps a second).
const STEP_MICROS: u64 = 16_667;

/// Options read from the command line.
struct Options {
    seed: u64,
    scale: u32,
    tile: i32,
    /// Stop after this many frames. Zero means run until closed.
    frames: u64,
    /// Palette to start with.
    palette: usize,
    /// Write one frame to this file and exit, without opening a window.
    shot: Option<String>,
}

fn options() -> Options {
    let mut o = Options { seed: 1, scale: 2, tile: 32, frames: 0, palette: 0, shot: None };
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i + 1 < args.len() {
        let value = args[i + 1].parse::<u64>().unwrap_or(0);
        match args[i].as_str() {
            "--seed" => o.seed = value,
            "--scale" => o.scale = value.clamp(1, 8) as u32,
            "--tile" => o.tile = (value.clamp(16, 64) as i32) & !1,
            "--frames" => o.frames = value,
            "--palette" => o.palette = value as usize % PALETTES.len(),
            "--shot" => o.shot = Some(args[i + 1].clone()),
            _ => {}
        }
        i += 2;
    }
    o
}

#[cfg(windows)]
fn main() {
    use platform_win32::{Win32Clock, Win32Window};

    let o = options();
    if let Some(path) = &o.shot {
        std::process::exit(if shoot(&o, path) { 0 } else { 1 });
    }
    let Some(mut window) = Win32Window::open("UKNOWN", o.scale) else {
        std::process::exit(2);
    };
    let clock = Win32Clock::new();
    run(&mut window, &clock, &o);
}

#[cfg(not(windows))]
fn main() {
    eprintln!("no platform adapter for this system yet");
    std::process::exit(2);
}

/// Renders the scene after `frames` steps of walking right and writes it to a file.
#[cfg_attr(not(windows), allow(dead_code))]
fn shoot(o: &Options, path: &str) -> bool {
    let mut frame = Frame::new();
    apply(&PALETTES[o.palette], &mut frame);
    let mut scene = Scene::new(o.seed, o.tile);
    scene.key(Key::Right, true);
    for _ in 0..o.frames {
        scene.step();
    }
    draw::scene(&mut Canvas::new(&mut frame), &scene, PALETTES[o.palette].name);
    std::fs::write(path, shot::bmp(&frame)).is_ok()
}

/// The frame loop. It knows the ports only, never the adapter behind them.
#[cfg_attr(not(windows), allow(dead_code))]
fn run(window: &mut dyn Window, clock: &dyn Clock, o: &Options) {
    let mut frame = Frame::new();
    let mut palette = o.palette;
    apply(&PALETTES[palette], &mut frame);
    let mut scene = Scene::new(o.seed, o.tile);
    let mut events = Vec::new();
    let mut next = clock.micros();
    let mut shown = 0u64;
    loop {
        events.clear();
        window.poll(&mut events);
        for event in &events {
            match *event {
                InputEvent::Quit => return,
                InputEvent::Press(Key::Dev1) => {
                    palette = (palette + 1) % PALETTES.len();
                    apply(&PALETTES[palette], &mut frame);
                }
                InputEvent::Press(key) => scene.key(key, true),
                InputEvent::Release(key) => scene.key(key, false),
                InputEvent::Char(_) => {}
            }
        }
        scene.step();
        draw::scene(&mut Canvas::new(&mut frame), &scene, PALETTES[palette].name);
        window.present(&frame);
        shown += 1;
        if o.frames != 0 && shown >= o.frames {
            return;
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
