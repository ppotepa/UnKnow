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
    /// W, S, A, D: walk in the world.
    WalkUp,
    WalkDown,
    WalkLeft,
    WalkRight,
    /// E: act on what is in reach.
    Act,
    /// T: talk to the nearest person.
    Talk,
    /// C, I, P, R, J: a page of the book. 0 self, 1 things, 2 people, 3 requests, 4 journal.
    Page(u8),
    /// H: show or hide the hints.
    Hints,
    Dev1,
    Dev2,
    Dev3,
    Dev4,
    /// Held to run.
    Run,
}

impl Key {
    /// The arrow or button this key stands for while the keys are not yet split:
    /// W, S, A, D as the arrows, E as Confirm; every other key as itself.
    pub fn plain(self) -> Key {
        match self {
            Key::WalkUp => Key::Up,
            Key::WalkDown => Key::Down,
            Key::WalkLeft => Key::Left,
            Key::WalkRight => Key::Right,
            Key::Act => Key::Confirm,
            other => other,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum InputEvent {
    Press(Key),
    Release(Key),
    /// A typed character, for free-text entry.
    Char(char),
    /// The player asked to close the game.
    Quit,
    /// The player asked to switch between the window and the full screen (F11).
    ToggleFullscreen,
}

/// One mouse button as seen over one frame of the game.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Button {
    /// The button is held down now.
    pub down: bool,
    /// The button went down since the last poll.
    pub pressed: bool,
    /// The button came up since the last poll.
    pub released: bool,
}

/// The mouse as seen over one frame of the game. Plain data, in frame
/// coordinates: scaling and bars are already taken out.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Mouse {
    /// Column of the pointer in the frame, 0 to `SCREEN_W - 1` when `over`.
    /// While a button is held the pointer may leave the frame; the value then
    /// lies outside that range.
    pub x: i32,
    /// Row of the pointer in the frame, 0 to `SCREEN_H - 1` when `over`.
    pub y: i32,
    /// The pointer is over the frame itself, not over a bar or outside the window.
    pub over: bool,
    pub left: Button,
    pub right: Button,
    /// Wheel steps since the last poll: positive away from the player, negative toward.
    pub wheel: i32,
}

/// A window that shows frames and reports input.
pub trait Window {
    /// Appends the input events that arrived since the last call.
    fn poll(&mut self, events: &mut Vec<InputEvent>);
    /// Shows a frame, scaled by a whole factor and centred.
    fn present(&mut self, frame: &Frame);
    /// The mouse as of the last `poll`. Its pressed, released and wheel parts
    /// cover the time since the poll before. A window without a mouse reports none.
    fn mouse(&self) -> Mouse {
        Mouse::default()
    }
    /// Switches between the window and a borderless full screen on the monitor
    /// the window is on. The frame keeps its size; it is scaled by a whole
    /// number, centred, with dark bars around it.
    fn toggle_fullscreen(&mut self) {}
    /// Whether the window is now in the full screen.
    fn is_fullscreen(&self) -> bool {
        false
    }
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
