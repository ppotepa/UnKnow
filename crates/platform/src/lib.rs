//! Ports: what the game needs from the machine it runs on.
//!
//! Core crates depend on these traits. An adapter crate (for example
//! `platform-win32`) implements them. Only an application crate names an adapter.
#![forbid(unsafe_code)]

/// Width of the frame for pictures and tests when none is asked for. No drawing
/// code reads it: a frame carries its own size, and the window decides it at run time.
pub const DEFAULT_W: usize = 960;
/// Height of the frame for pictures and tests when none is asked for.
pub const DEFAULT_H: usize = 540;

/// One palette entry.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

/// One screen image: `w * h` palette indexes, row by row from the top left, and
/// the palette that gives them colour.
pub struct Frame {
    /// Width in pixels.
    pub w: usize,
    /// Height in pixels.
    pub h: usize,
    pub pixels: Vec<u8>,
    pub palette: [Rgb; 256],
    /// Colours as 0x00RRGGBB, row-major, `fine` of them each way to a pixel: `w * fine` by `h * fine`; empty for an
    /// indexed frame. When it is full, the window shows these and ignores `pixels` and `palette`.
    pub rgb: Vec<u32>,
    /// How much finer the colours are than the pixels, each way (at least 1): the interface is drawn in `pixels`, the
    /// world in finer ones (decision 434).
    pub fine: usize,
}

impl Frame {
    /// A frame of `w` by `h` pixels, all of colour 0 (at least one pixel each way).
    pub fn new(w: usize, h: usize) -> Self {
        let (w, h) = (w.max(1), h.max(1));
        let pixels = w.checked_mul(h).expect("frame dimensions overflow");
        Frame { w, h, pixels: vec![0; pixels], palette: [Rgb::default(); 256], rgb: Vec::new(), fine: 1 }
    }

    /// The width and height.
    pub fn size(&self) -> (usize, usize) {
        (self.w, self.h)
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
    /// C, I, P, R, J, G, M: a page of the book. 0 self, 1 things, 2 people, 3 requests, 4 journal, 5 gear, 6 map.
    Page(u8),
    /// H: show or hide the hints.
    Hints,
    /// V: fold the side away, or bring it back (docs/gameplay.md, owner decision OD5).
    Fold,
    /// N: show or hide the minimap.
    Minimap,
    /// L: flat or solid portraits.
    Portraits,
    Dev1,
    Dev2,
    Dev3,
    Dev4,
    /// F5 to F8: the looks of the people and of the background, the build of the people, the size of the points.
    Dev5,
    Dev6,
    Dev7,
    Dev8,
    /// Held to run.
    Run,
    /// Alt: held, the mouse turns the view.
    Turn,
    /// Free-text editing keys: the line editor of the chat uses them.
    Backspace,
    Delete,
    Home,
    End,
    /// PageUp and PageDown: the chat stream moves back or forward by a page.
    PageUp,
    PageDown,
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

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum InputEvent {
    Press(Key),
    /// A press of a key that is also a letter, for the keys where that matters (Z and X, which the game takes as Confirm and
    /// Cancel, and T, which opens the free line): the adapter says the press came from the letter, and which, so that a line
    /// being typed takes the letter (the `Char` that follows, in this poll or the next) and leaves Enter and Esc, which are
    /// `Press`, as the keys they are. No guess from the neighbouring events is needed.
    PressLetter(Key, char),
    Release(Key),
    /// A typed character, for free-text entry.
    Char(char),
    /// Text pasted with Ctrl+V, delivered once, without control characters.
    Paste(String),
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

/// The mouse as seen over one frame of the game. Plain data, in coordinates of
/// the current frame, of the size `Window::frame_size` gives: scaling and bars
/// are already taken out.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Mouse {
    /// Column of the pointer in the frame, 0 to the frame's width - 1 when `over`.
    /// While a button is held the pointer may leave the frame; the value then
    /// lies outside that range.
    pub x: i32,
    /// Row of the pointer in the frame, 0 to the frame's height - 1 when `over`.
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
    /// The size of frame this window wants now: its screen or client area divided
    /// by a whole scale. It may change after a resize or a switch to or from the
    /// full screen; the game asks each frame and makes a new frame when it does.
    fn frame_size(&self) -> (usize, usize) {
        (DEFAULT_W, DEFAULT_H)
    }
    /// How many colours each way this window can show for a pixel of the frame now (`Frame::fine`): it divides the
    /// window's scale. It may change when `frame_size` does.
    fn fine(&self) -> usize {
        1
    }
    /// The mouse as of the last `poll`. Its pressed, released and wheel parts
    /// cover the time since the poll before. A window without a mouse reports none.
    fn mouse(&self) -> Mouse {
        Mouse::default()
    }
    /// Switches between the window and a borderless full screen on the monitor
    /// the window is on. The frame size follows (see `frame_size`); any part of
    /// the screen a whole scale does not fill is a dark border.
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

#[cfg(test)]
mod frame_tests {
    use super::Frame;

    #[test]
    fn zero_sized_edges_are_clamped_before_allocating() {
        for (width, height) in [(0, 0), (0, 2), (3, 0), (1, 1)] {
            let frame = Frame::new(width, height);
            assert_eq!(frame.size(), (width.max(1), height.max(1)));
            assert_eq!(frame.pixels, vec![0; width.max(1) * height.max(1)]);
        }
    }

    #[test]
    #[should_panic(expected = "frame dimensions overflow")]
    fn overflowing_area_is_rejected_before_allocation() {
        Frame::new(usize::MAX, 2);
    }
}
