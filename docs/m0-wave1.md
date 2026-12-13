# M0, wave 1: work packets

Three crates built in parallel, one agent each. The goal of the wave is a window with a rectangle the player can walk around. The coordinator wrote the workspace and the ports in `crates/platform/src/lib.rs` and will write `app-game` when the packets return.

## Rules for every packet

- Edit only your crate's folder (`crates/<name>/`). Do not edit `Cargo.toml` at the root, other crates, or documents.
- No external crates. Standard library only.
- Do not commit, push, stash or reset.
- Build and test only your crate, with your own target folder: `CARGO_TARGET_DIR=target-<name> cargo test -p <name>`.
- Every public item gets a one-line doc comment. Code and comments in English.
- If the interface below cannot work, keep to it as closely as you can and say what you changed in the report.
- Report in at most 150 words: files, deviations, test totals, anything left undone. No questions.

## Packet K: `kernel`

Deterministic building blocks for the simulation. `#![forbid(unsafe_code)]`. No floating point anywhere, tests included. No I/O, no time, no threads, no `HashMap`.

Modules, all re-exported from `lib.rs`:

**`fx`**
- `pub struct Fx(pub i32)`: signed fixed point, 16 fractional bits. `ZERO`, `ONE`, `from_int(i32)`, `from_ratio(num: i32, den: i32)`, `to_int()` (floor), `abs`, `min`, `max`, `clamp`. `Add`, `Sub`, `Neg` saturate. `Mul` uses a 64-bit intermediate and saturates. `Div` saturates; dividing by zero gives the largest value with the sign of the numerator, and zero for zero.
- `pub struct Unit(pub u16)`: a fraction, where 0 is 0.0 and 65535 is 1.0. `ZERO`, `HALF` (32768), `ONE`, `from_percent(u8)`, `to_fx()`, `from_fx(Fx)` (clamped), `mul(Unit)` (rounded), `complement()`, `saturating_add`, `saturating_sub`, `lerp(to: Unit, t: Unit)`, `toward(target: Unit, step: Unit)` (moves by at most `step`, never past the target).
- `pub fn decay_toward(value: Unit, rest: Unit, elapsed: u64, half_life: u64) -> Unit`: the distance to `rest` halves every `half_life`; between halvings interpolate linearly. `half_life == 0` returns `rest`. Never overshoots, and is monotone in `elapsed`.
- `pub fn logistic(x: Fx) -> Unit`: 1/(1+e^-x) from a table over −8..8 with linear interpolation, clamped outside. Monotone. `logistic(0)` is `HALF` within 1. `logistic(x) + logistic(-x)` is 65535 within 1. The table is integer constants in the source.

**`time`**
- `pub struct GameTime(pub u64)`: game seconds since the world began. Constants `MINUTE`, `HOUR`, `DAY`, `DAYS_PER_SEASON = 28`, `SEASONS = 4`, `YEAR`. Methods `day()`, `hour()`, `minute()`, `second_of_day()`, `day_of_season()`, `season()`, `year()`, `plus(seconds: u64)`, `since(earlier: GameTime) -> u64` (saturating).
- `pub enum Season { Spring, Summer, Autumn, Winter }`. Day 0 is the first day of spring of year 0.

**`id`**
- Newtypes over `u32` made by one macro: `PersonId`, `PlaceId`, `GroupId`, `ClaimId`, `EventId`. Each is `Copy`, `Eq`, `Ord`, `Hash`, `Debug`, with `index() -> usize`.

**`rng`**
- `pub fn draw(seed: u64, stream: u16, a: u64, b: u64, t: u64) -> u64`: a pure function with no state. Mix the inputs with a chained SplitMix64-style finalizer so that changing any one input changes about half the output bits.
- `draw_unit(..) -> Unit`, `draw_below(.., n: u32) -> u32` (0 when `n == 0`), `chance(.., p: Unit) -> bool` (never true for `Unit::ZERO`, always true for `Unit::ONE`). Each takes the same five inputs first.
- `pub mod stream` with `u16` constants: `GENESIS = 1`, `APPEARANCE = 2`, `ROUTINE = 3`, `AFFECT = 4`, `TALK = 5`, `VOICE = 6`, `TERRAIN = 7`.

**`hash`**
- `pub struct Hash64`: FNV-1a over 64 bits with a final avalanche step. `new()`, `u8`, `u16`, `u32`, `u64`, `i32`, `bytes(&[u8])`, each returning `&mut Self`, and `finish() -> u64`.

**Tests** must cover every property named above, plus: pinned values of `draw` for five fixed inputs (compute them once and write them into the test, so any later change is caught); `draw_below` staying in range and using every bucket over 10,000 draws; a hash that differs when two writes are swapped.

## Packet W: `platform-win32`

The Windows adapter for the ports in `crates/platform/src/lib.rs`. Read that file first. This is the only crate allowed to use `unsafe`. Declare the Win32 functions you need by hand in `extern "system"` blocks; a working example of the window, the palette blit and `waveOut` is `spikes/size-probe/src/main.rs`.

Public interface:

- `pub struct Win32Window`, `impl platform::Window`. `Win32Window::open(title: &str, scale: u32) -> Option<Self>` creates a visible, resizable window whose client area is `640*scale` by `480*scale`.
  - `present` draws the frame with `StretchDIBits` as an 8-bit image with the frame's palette, at the largest whole factor that fits the client area, centred, with black around it.
  - `poll` drains the message queue without blocking. Closing the window yields `InputEvent::Quit`. Key repeat is not reported: one `Press` per physical press, one `Release`.
  - Key map: arrows and W, A, S, D to `Up`, `Left`, `Down`, `Right`; Z and Enter to `Confirm`; X and Esc to `Cancel`; Tab to `Menu`; T to `Text`; F1 to F4 to `Dev1` to `Dev4`. Printable characters also arrive as `InputEvent::Char`.
  - No mutable statics shared with the window procedure. Keep the event queue in a heap allocation reached through the window's user data.
- `pub struct Win32Clock`, `impl platform::Clock`, with `new()`. Use the performance counter.
- `pub struct Win32Audio`, `impl platform::AudioSink`. `Win32Audio::open(rate: u32) -> Option<Self>` opens 16-bit mono output through `waveOut`. `submit` copies samples into one of a small ring of buffers and queues it; if none is free it drops the samples. `pending` counts samples queued and not yet played. Release everything in `Drop`.
- `pub struct FileStorage`, `impl platform::Storage`, with `new(dir: &str)`. Names map to files in that folder. Reject names containing a path separator or `..`.

On a target other than Windows the crate must still compile, as an empty library (`#![cfg(windows)]` on the contents is fine).

**Tests**: storage round trip in a temporary folder and rejection of bad names; the clock is monotone and `sleep` waits at least the time asked; an example program `examples/smoke.rs` that opens a window, shows 30 frames of a moving pattern, plays a short tone and exits with code 0. Run it and say in the report that it exited 0.

## Packet P: `present`

Drawing into a `platform::Frame`. Read `crates/platform/src/lib.rs` first. `#![forbid(unsafe_code)]`. Depends on `platform` only. Integer arithmetic only.

**`canvas`**
- `pub struct Canvas<'a>` wrapping `&'a mut Frame`. `new`, `clear(color: u8)`, `pixel(x: i32, y: i32, color: u8)`, `fill(x: i32, y: i32, w: i32, h: i32, color: u8)`, `outline(x, y, w, h, color)`, `pattern(x, y, rows: &[u8], width: u32, scale: u32, color: u8)` (each byte is a row of up to 8 pixels, most significant bit on the left; set bits are drawn, clear bits are left alone), `text(x, y, s: &str, color: u8, scale: u32) -> i32` (returns the x after the last glyph; characters outside the font draw as `?`), `text_width(s: &str, scale: u32) -> i32`.
- Everything clips to the screen. Negative coordinates, zero or negative sizes and off-screen shapes are safe and draw what is visible.

**`font`**
- `pub const GLYPHS: [[u8; 8]; 95]`: an 8×8 bitmap font for ASCII 32 to 126, designed by you for this project. Do not copy an existing font's bitmaps. Letters use at most 7 columns so that neighbours do not touch, with a clear difference between upper and lower case. It must be legible at scale 1: check your work by printing glyphs as `#` and `.` in a test helper and looking at them.

**`palette`**
- Fixed palette indexes, as `pub const` values of type `u8`: `VOID = 0`, `INK = 1`, `PAPER = 2`, `SHADE = 3`, `ACCENT = 4`, `GRASS = 5`, `GRASS_ALT = 6`, `DIRT = 7`, `PATH = 8`, `WATER = 9`, `WATER_ALT = 10`, `ROCK = 11`, `LEAF = 12`, `LEAF_ALT = 13`, `TRUNK = 14`, `WALL = 15`, `WALL_ALT = 16`, `ROOF = 17`, `ROOF_ALT = 18`, `DOOR = 19`, `WINDOW = 20`, `CROP = 21`, `FENCE = 22`; ranges `SKIN = 32` (4 tones), `HAIR = 40` (8), `CLOTH = 48` (8), `CLOTH_DARK = 56` (8, the same hues darker).
- `pub struct Palette { pub name: &'static str, pub colors: [Rgb; 64] }` and `pub const PALETTES: &[Palette]` with at least three palettes of your own choosing: a natural daylight one first, a muted dusk one, and a four-shade monochrome one. In every palette `INK` on `PAPER` must be clearly readable.
- `pub fn apply(palette: &Palette, frame: &mut Frame)` copies the 64 colours into the frame's palette and leaves the rest black.

**Tests**: clipping (drawing far outside changes nothing and does not panic); `fill` covers exactly the expected pixels; `pattern` at scale 2 doubles each bit; `text` returns `text_width` past its start; every glyph of a letter or digit has at least 6 set bits and no bit in the rightmost column; no two printable glyphs are identical except space; `apply` sets the 64 entries; a pinned hash of a small fixed drawing (write a tiny FNV-1a in the test).
