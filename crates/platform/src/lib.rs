//! Ports: what the game needs from the machine it runs on.
//!
//! Core crates depend on these traits. An adapter crate (for example
//! `platform-win32`) implements them. Only an application crate names an adapter.
#![forbid(unsafe_code)]

/// Width of the logical screen in pixels.
pub const SCREEN_W: usize = 640;
/// Height of the logical screen in pixels.
pub const SCREEN_H: usize = 480;

/// One palette entry.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

/// One screen image: `SCREEN_W * SCREEN_H` palette indexes, row by row from the
/// top left, and the palette that gives them colour.
pub struct Frame {
    pub pixels: Vec<u8>,
    pub palette: [Rgb; 256],
}

impl Frame {
    pub fn new() -> Self {
        Frame { pixels: vec![0; SCREEN_W * SCREEN_H], palette: [Rgb::default(); 256] }
    }
}

impl Default for Frame {
    fn default() -> Self {
        Self::new()
    }
}

/// A logical key. Adapters map physical keys to these.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Key {
    Up,
    Down,
    Left,
    Right,
    Confirm,
    Cancel,
    Menu,
    Text,
    Dev1,
    Dev2,
    Dev3,
    Dev4,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum InputEvent {
    Press(Key),
    Release(Key),
    /// A typed character, for free-text entry.
    Char(char),
    /// The player asked to close the game.
    Quit,
}

/// A window that shows frames and reports input.
pub trait Window {
    /// Appends the input events that arrived since the last call.
    fn poll(&mut self, events: &mut Vec<InputEvent>);
    /// Shows a frame, scaled by a whole factor and centred.
    fn present(&mut self, frame: &Frame);
}

/// Real time. Never used by the simulation.
pub trait Clock {
    /// Microseconds since the clock was created.
    fn micros(&self) -> u64;
    fn sleep(&self, micros: u64);
}

/// Mono 16-bit audio output.
pub trait AudioSink {
    /// Samples per second.
    fn rate(&self) -> u32;
    /// Samples submitted and not yet played.
    fn pending(&self) -> usize;
    fn submit(&mut self, samples: &[i16]);
}

/// Named blobs that outlive the process: saves, logs, options.
pub trait Storage {
    fn load(&self, name: &str) -> Option<Vec<u8>>;
    fn save(&mut self, name: &str, bytes: &[u8]) -> bool;
}
