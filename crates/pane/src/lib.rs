//! `pane`: a prototype of an interface layer of our own (route C of docs/gameplay.md).
//!
//! Windows that stack, take focus and move; tabs, scrolling lists, wrapped
//! proportional text, meters and tooltips; a look generated from a seed and the
//! current palette. Integers only, no allocation of colours, no clock, no
//! threads. The same call draws a widget and answers whether the pointer is on
//! it, so a hit rectangle can never drift from the picture.
#![forbid(unsafe_code)]

pub mod chat;
pub mod hints;
pub mod layout;
pub mod model;
pub mod widgets;

use platform::Rgb;
use present::palette as pal;

// ---------------------------------------------------------------- geometry

/// A rectangle in frame pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    pub const fn new(x: i32, y: i32, w: i32, h: i32) -> Rect {
        Rect { x, y, w, h }
    }
    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h
    }
    pub fn inset(self, d: i32) -> Rect {
        Rect::new(self.x + d, self.y + d, (self.w - 2 * d).max(0), (self.h - 2 * d).max(0))
    }
    /// Cuts `h` pixels off the top and returns them.
    pub fn take_top(&mut self, h: i32) -> Rect {
        let h = h.min(self.h).max(0);
        let r = Rect::new(self.x, self.y, self.w, h);
        self.y += h;
        self.h -= h;
        r
    }
    pub fn take_bottom(&mut self, h: i32) -> Rect {
        let h = h.min(self.h).max(0);
        self.h -= h;
        Rect::new(self.x, self.y + self.h, self.w, h)
    }
    pub fn take_left(&mut self, w: i32) -> Rect {
        let w = w.min(self.w).max(0);
        let r = Rect::new(self.x, self.y, w, self.h);
        self.x += w;
        self.w -= w;
        r
    }
    pub fn take_right(&mut self, w: i32) -> Rect {
        let w = w.min(self.w).max(0);
        self.w -= w;
        Rect::new(self.x + self.w, self.y, w, self.h)
    }
    pub fn intersect(self, o: Rect) -> Rect {
        let x0 = self.x.max(o.x);
        let y0 = self.y.max(o.y);
        let x1 = (self.x + self.w).min(o.x + o.w);
        let y1 = (self.y + self.h).min(o.y + o.h);
        Rect::new(x0, y0, (x1 - x0).max(0), (y1 - y0).max(0))
    }
    /// A rectangle of at most `w` x `h` centred in `self`, leaving `margin` round it.
    pub fn centred(self, w: i32, h: i32, margin: i32) -> Rect {
        let w = w.min(self.w - 2 * margin);
        let h = h.min(self.h - 2 * margin);
        Rect::new(self.x + (self.w - w) / 2, self.y + (self.h - h) / 2, w, h)
    }
}

// ---------------------------------------------------------------- surfaces

/// Where the interface draws: palette indexes in a frame of any size.
pub trait Surface {
    fn size(&self) -> (i32, i32);
    /// Fills a rectangle already clipped to the surface.
    fn fill(&mut self, r: Rect, c: u8);
}

impl Surface for present::Canvas<'_> {
    fn size(&self) -> (i32, i32) {
        present::Canvas::size(self)
    }
    fn fill(&mut self, r: Rect, c: u8) {
        present::Canvas::fill(self, r.x, r.y, r.w, r.h, c);
    }
}

/// The game's own frame as a drawing surface: one palette index per pixel, at the
/// frame's real size.
pub struct FrameSurface<'a> {
    frame: &'a mut platform::Frame,
}

impl<'a> FrameSurface<'a> {
    pub fn new(frame: &'a mut platform::Frame) -> FrameSurface<'a> {
        FrameSurface { frame }
    }
}

impl Surface for FrameSurface<'_> {
    fn size(&self) -> (i32, i32) {
        (self.frame.w as i32, self.frame.h as i32)
    }
    fn fill(&mut self, r: Rect, c: u8) {
        let w = self.frame.w;
        for y in r.y..r.y + r.h {
            let row = y as usize * w;
            self.frame.pixels[row + r.x as usize..row + (r.x + r.w) as usize].fill(c);
        }
    }
}

/// A buffer of any size, apart from the game's frame.
pub struct Buffer {
    pub w: i32,
    pub h: i32,
    pub px: Vec<u8>,
}

impl Buffer {
    pub fn new(w: i32, h: i32) -> Buffer {
        let (w, h) = (w.max(0), h.max(0));
        let size = w.checked_mul(h).expect("buffer dimensions overflow") as usize;
        Buffer { w, h, px: vec![0; size] }
    }
}

#[cfg(test)]
mod buffer_size_tests {
    use super::*;

    #[test]
    fn zero_and_negative_dimensions_give_empty_surfaces() {
        let mut buffer = Buffer::new(-1, 2);
        Painter::new(&mut buffer).fill(Rect::new(0, 0, 1, 2), 3);
        assert_eq!(buffer.size(), (0, 2));
        assert!(buffer.px.is_empty());
        assert_eq!(Buffer::new(1, 1).px, [0]);
    }

    #[test]
    #[should_panic(expected = "buffer dimensions overflow")]
    fn overflowing_buffer_dimensions_are_rejected_before_allocation() {
        let _ = Buffer::new(i32::MAX, 2);
    }
}

impl Surface for Buffer {
    fn size(&self) -> (i32, i32) {
        (self.w, self.h)
    }
    fn fill(&mut self, r: Rect, c: u8) {
        for y in r.y..r.y + r.h {
            let s = (y * self.w + r.x) as usize;
            self.px[s..s + r.w as usize].fill(c);
        }
    }
}

/// Draws onto a surface within a clip rectangle.
pub struct Painter<'a> {
    s: &'a mut dyn Surface,
    clip: Rect,
}

impl<'a> Painter<'a> {
    pub fn new(s: &'a mut dyn Surface) -> Painter<'a> {
        let (w, h) = s.size();
        Painter { s, clip: Rect::new(0, 0, w, h) }
    }
    pub fn bounds(&self) -> Rect {
        let (w, h) = self.s.size();
        Rect::new(0, 0, w, h)
    }
    /// Sets the clip and returns the old one.
    pub fn set_clip(&mut self, r: Rect) -> Rect {
        let old = self.clip;
        self.clip = r.intersect(self.bounds());
        old
    }
    pub fn fill(&mut self, r: Rect, c: u8) {
        let r = r.intersect(self.clip);
        if r.w > 0 && r.h > 0 {
            self.s.fill(r, c);
        }
    }
    pub fn pixel(&mut self, x: i32, y: i32, c: u8) {
        self.fill(Rect::new(x, y, 1, 1), c);
    }
    pub fn outline(&mut self, r: Rect, c: u8) {
        self.fill(Rect::new(r.x, r.y, r.w, 1), c);
        self.fill(Rect::new(r.x, r.y + r.h - 1, r.w, 1), c);
        self.fill(Rect::new(r.x, r.y, 1, r.h), c);
        self.fill(Rect::new(r.x + r.w - 1, r.y, 1, r.h), c);
    }
    /// Every other pixel in a checkerboard: half-tone without an alpha channel.
    pub fn dither(&mut self, r: Rect, c: u8) {
        let r = r.intersect(self.clip);
        for y in r.y..r.y + r.h {
            let mut x = r.x + ((r.x + y) & 1);
            while x < r.x + r.w {
                self.s.fill(Rect::new(x, y, 1, 1), c);
                x += 2;
            }
        }
    }
    /// One pixel in four (even columns on even rows): a sparser half-tone.
    pub fn dither_sparse(&mut self, r: Rect, c: u8) {
        let r = r.intersect(self.clip);
        for y in r.y..r.y + r.h {
            if y & 1 != 0 {
                continue;
            }
            let mut x = r.x + (r.x & 1);
            while x < r.x + r.w {
                self.s.fill(Rect::new(x, y, 1, 1), c);
                x += 2;
            }
        }
    }
    /// Copies a block of indexes; `clear` is not drawn.
    pub fn blit(&mut self, x: i32, y: i32, w: i32, px: &[u8], clear: u8) {
        let h = px.len() as i32 / w.max(1);
        for j in 0..h {
            for i in 0..w {
                let c = px[(j * w + i) as usize];
                if c != clear {
                    self.pixel(x + i, y + j, c);
                }
            }
        }
    }
    /// Draws one 8x8 bitmap, set bits only, each bit as a `scale` square.
    pub fn bits(&mut self, x: i32, y: i32, rows: &[u8], scale: i32, c: u8) {
        for (j, b) in rows.iter().enumerate() {
            for i in 0..8 {
                if (b >> (7 - i)) & 1 == 1 {
                    self.fill(Rect::new(x + i * scale, y + j as i32 * scale, scale, scale), c);
                }
            }
        }
    }
}

// ---------------------------------------------------------------- text

thread_local! {
    /// The texts `Font::draw` draws, while recording is on (see `record_texts`).
    static DRAWN: std::cell::RefCell<Option<Vec<String>>> = const { std::cell::RefCell::new(None) };
}

/// Starts (`true`) or stops (`false`) keeping every text that `Font::draw` draws, so that a test
/// can read what a screen shows. Stopping drops what was kept; `take_texts` gives it first.
pub fn record_texts(on: bool) {
    DRAWN.with(|d| *d.borrow_mut() = if on { Some(Vec::new()) } else { None });
}

/// The texts drawn since recording began, in drawing order; recording goes on with an empty list.
pub fn take_texts() -> Vec<String> {
    DRAWN.with(|d| d.borrow_mut().as_mut().map(std::mem::take).unwrap_or_default())
}

/// A type role: what a line of text is for. Each role has one definition, `Role::spec`, with its
/// size, bold flag, line height and letter spacing. The 8-pixel cell is the smallest size, so the
/// scale is 1 for the body and the heading and 2 for the title.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// Display text, two cells high.
    Title,
    /// Bold body text: window titles, names, the status strip's place.
    Heading,
    /// The ordinary text of every widget, labels included.
    Body,
}

/// The numbers of a role: the glyph scale (1 is the 8-pixel cell), bold, the line height and the
/// letter spacing in pixels added after every glyph (0 is the glyph's own one-pixel side gap).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spec {
    pub name: &'static str,
    pub scale: i32,
    pub bold: bool,
    pub line: i32,
    pub tracking: i32,
}

impl Role {
    /// Every role, in the order of the type sheet.
    pub const ALL: [Role; 3] = [Role::Title, Role::Heading, Role::Body];

    /// The one definition of every role's numbers.
    pub const fn spec(self) -> Spec {
        match self {
            Role::Title => Spec { name: "title", scale: 2, bold: false, line: 18, tracking: 0 },
            Role::Heading => Spec { name: "heading", scale: 1, bold: true, line: 10, tracking: 0 },
            Role::Body => Spec { name: "body", scale: 1, bold: false, line: 10, tracking: 0 },
        }
    }

    /// The role of a line of body text: heading when `bold`, body otherwise.
    pub const fn text(bold: bool) -> Role {
        if bold {
            Role::Heading
        } else {
            Role::Body
        }
    }
}

/// The project's 8x8 font, spaced by the ink of each glyph instead of a fixed cell.
pub struct Font {
    /// Every glyph takes the same width (the old fixed font, kept for comparison in tests).
    fixed: bool,
    /// Pixels between lines at scale 1: the body role's line height.
    pub line: i32,
}

/// The ink columns of a glyph: its leftmost set column and its width. A glyph with no ink is
/// three wide, a space.
fn ink(ch: char) -> (i32, i32) {
    let bits = present::font::bits(ch).iter().fold(0u8, |a, b| a | b);
    if bits == 0 {
        return (0, 3);
    }
    let l = bits.leading_zeros() as i32;
    let r = 8 - bits.trailing_zeros() as i32;
    (l, r - l)
}

impl Font {
    /// Spaces every glyph by its ink: one pixel of space after the widest part of each.
    pub fn proportional() -> Font {
        Font { fixed: false, line: Role::Body.spec().line }
    }
    /// The font as the game draws it now: every glyph 8 wide.
    pub fn fixed() -> Font {
        Font { fixed: true, line: Role::Body.spec().line }
    }
    pub fn advance(&self, ch: char, scale: i32) -> i32 {
        if self.fixed {
            return 8 * scale;
        }
        (ink(ch).1 + 1) * scale
    }
    pub fn measure(&self, s: &str, scale: i32) -> i32 {
        s.chars().map(|c| self.advance(c, scale)).sum()
    }
    /// Draws text and returns the x after it. `bold` draws each glyph twice, a pixel apart.
    #[allow(clippy::too_many_arguments)] // a text call takes position, colour, scale and weight together
    pub fn draw(&self, p: &mut Painter, x: i32, y: i32, s: &str, c: u8, scale: i32, bold: bool) -> i32 {
        self.draw_spec(p, x, y, s, c, Spec { name: "", scale, bold, line: self.line, tracking: 0 })
    }
    /// Draws text in a role and returns the x after it.
    pub fn draw_as(&self, p: &mut Painter, x: i32, y: i32, s: &str, c: u8, role: Role) -> i32 {
        self.draw_spec(p, x, y, s, c, role.spec())
    }
    /// The width of text in a role, bold glyphs counting their second pixel.
    pub fn measure_as(&self, s: &str, role: Role) -> i32 {
        let sp = role.spec();
        s.chars().map(|c| self.step(c, sp)).sum()
    }
    /// The advance of one glyph in a role.
    pub fn advance_as(&self, ch: char, role: Role) -> i32 {
        self.step(ch, role.spec())
    }
    /// Breaks text into lines no wider than `width` pixels, at spaces, in a role.
    pub fn wrap_as(&self, text: &str, width: i32, role: Role) -> Vec<String> {
        self.wrap_with(text, width, |s| self.measure_as(s, role), self.advance_as(' ', role))
    }
    /// Breaks text into lines no wider than `width` pixels, at spaces.
    pub fn wrap(&self, text: &str, width: i32, scale: i32) -> Vec<String> {
        self.wrap_with(text, width, |s| self.measure(s, scale), self.advance(' ', scale))
    }

    /// One glyph's advance in a spec: the ink advance, the bold second pixel and the tracking.
    fn step(&self, ch: char, sp: Spec) -> i32 {
        self.advance(ch, sp.scale) + sp.bold as i32 + sp.tracking * sp.scale
    }

    fn draw_spec(&self, p: &mut Painter, x: i32, y: i32, s: &str, c: u8, sp: Spec) -> i32 {
        DRAWN.with(|d| {
            if let Some(v) = d.borrow_mut().as_mut() {
                v.push(s.to_string());
            }
        });
        let lift = present::font::LIFT as i32 * sp.scale;
        let mut cx = x;
        for ch in s.chars() {
            let gx = cx - ink(ch).0 * sp.scale;
            let bits = present::font::bits(ch);
            p.bits(gx, y - lift, &bits, sp.scale, c);
            if sp.bold {
                p.bits(gx + 1, y - lift, &bits, sp.scale, c);
            }
            cx += self.step(ch, sp);
        }
        cx
    }

    fn wrap_with(&self, text: &str, width: i32, measure: impl Fn(&str) -> i32, space: i32) -> Vec<String> {
        let mut lines = Vec::new();
        let mut line = String::new();
        let mut lw = 0;
        for word in text.split_whitespace() {
            let ww = measure(word);
            if lw > 0 && lw + space + ww > width {
                lines.push(std::mem::take(&mut line));
                lw = 0;
            }
            if lw > 0 {
                line.push(' ');
                lw += space;
            }
            line.push_str(word);
            lw += ww;
        }
        if !line.is_empty() {
            lines.push(line);
        }
        lines
    }
}

// ---------------------------------------------------------------- look

/// How a window's border is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Border {
    /// One ink line, a light inner line.
    Single,
    /// Two frame lines with paper between.
    Double,
    /// Light top-left, dark bottom-right.
    Bevel,
}

/// The look of the interface: palette roles and shapes, generated from a seed and the
/// palette in use. Holds indexes only, so a palette switch recolours it for free.
#[derive(Clone, Copy, Debug)]
pub struct Theme {
    pub paper: u8,
    pub paper_dark: u8,
    pub ink: u8,
    pub faint: u8,
    pub accent: u8,
    pub on_accent: u8,
    pub frame: u8,
    pub frame_light: u8,
    pub shadow: u8,
    pub border: Border,
    /// Pixels cut off each corner: 0 square, 1 or 2 rounded.
    pub corner: i32,
    /// Shadow offset in pixels; 0 for none.
    pub drop: i32,
    /// Title bar: 0 solid, 1 striped, 2 dithered.
    pub title_fill: u8,
    pub seed: u64,
}

fn luma(c: Rgb) -> i32 {
    (c.r as i32 * 30 + c.g as i32 * 59 + c.b as i32 * 11) / 100
}

/// A counter-based draw, as the kernel does it: a pure function of seed and salt.
pub fn mix(seed: u64, salt: u64) -> u64 {
    let mut z = seed ^ salt.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

impl Theme {
    /// Picks the roles by the lightness of the current palette and the shapes by the seed.
    pub fn generate(seed: u64, colors: &[Rgb; 64]) -> Theme {
        let l = |i: u8| luma(colors[i as usize]);
        // Paper: the lighter of the paper-like roles; ink: the darker of the ink-like ones.
        let paper = *[pal::PAPER, pal::PATH, pal::WALL].iter().max_by_key(|&&i| l(i)).unwrap();
        let ink = *[pal::INK, pal::VOID].iter().filter(|&&i| i != 0).min_by_key(|&&i| l(i)).unwrap();
        // A second paper: the nearest role a little darker than paper.
        let paper_dark = *[pal::WALL, pal::WALL_ALT, pal::FIELD, pal::PATH, pal::ROCK_LIGHT]
            .iter()
            .filter(|&&i| l(i) < l(paper) - 8)
            .min_by_key(|&&i| (l(paper) - 24 - l(i)).abs())
            .unwrap_or(&pal::SHADE);
        // The frame: a darker role with enough contrast to paper, chosen by the seed.
        let woods = [pal::TRUNK, pal::DOOR, pal::ROOF_ALT, pal::CLOTH_DARK + 5, pal::CLOTH_DARK + 6, pal::ROCK_DARK, pal::LEAF];
        let fit: Vec<u8> = woods.iter().copied().filter(|&i| l(paper) - l(i) > 90).collect();
        let frame = if fit.is_empty() { ink } else { fit[(mix(seed, 1) % fit.len() as u64) as usize] };
        let lights = [pal::ROOF_LIGHT, pal::FENCE, pal::ROCK_LIGHT, pal::WALL_ALT, pal::CROP];
        let frame_light = *lights.iter().min_by_key(|&&i| (l(i) - (l(frame) + l(paper)) / 2).abs()).unwrap();
        let border = [Border::Single, Border::Double, Border::Bevel][(mix(seed, 2) % 3) as usize];
        Theme {
            paper,
            paper_dark,
            ink,
            faint: pal::SHADE,
            accent: pal::ACCENT,
            on_accent: paper,
            frame,
            frame_light,
            shadow: ink,
            border,
            corner: [2, 3, 3, 4][(mix(seed, 3) % 4) as usize],
            drop: 3 + (mix(seed, 4) % 3) as i32,
            title_fill: (mix(seed, 5) % 3) as u8,
            seed,
        }
    }
}

/// An 8x8 icon made from a seed and a word: mirrored noise in a 6x7 cell, like a maker's mark.
pub fn icon(seed: u64, word: &str) -> [u8; 8] {
    let h = word.bytes().fold(seed, |a, b| mix(a, b as u64));
    let mut rows = [0u8; 8];
    for (y, row) in rows.iter_mut().enumerate().take(7) {
        for x in 0..3 {
            let on = (mix(h, (y * 3 + x) as u64) % 100) < 52 || (x == 2 && y % 3 == 1);
            if on {
                *row |= 0x80 >> (x + 1);
                *row |= 0x80 >> (6 - x);
            }
        }
    }
    rows
}

// ---------------------------------------------------------------- input

/// The pointer over one frame, as `platform::Mouse` gives it.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pointer {
    pub x: i32,
    pub y: i32,
    pub down: bool,
    pub pressed: bool,
    pub released: bool,
    pub wheel: i32,
}

impl From<platform::Mouse> for Pointer {
    fn from(m: platform::Mouse) -> Pointer {
        Pointer { x: m.x, y: m.y, down: m.left.down, pressed: m.left.pressed, released: m.left.released, wheel: m.wheel }
    }
}

/// A key the interface understands, mapped from `platform::Key`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Nav {
    Left,
    Right,
    Up,
    Down,
    Confirm,
    Cancel,
}

/// Everything the interface reads in one frame.
#[derive(Clone, Debug, Default)]
pub struct Input {
    pub pointer: Pointer,
    pub nav: Vec<Nav>,
}

// ---------------------------------------------------------------- windows

/// One window's lasting state.
#[derive(Clone, Copy, Debug)]
pub struct WinState {
    pub id: u32,
    pub rect: Rect,
    pub open: bool,
}

/// The windows on screen, bottom first. The last open one has the focus.
#[derive(Default, Debug)]
pub struct Desk {
    pub wins: Vec<WinState>,
    drag: Option<(u32, i32, i32)>,
    owner: Option<u32>,
}

/// Height of a title bar.
pub const TITLE: i32 = 14;

impl Desk {
    /// Opens a window at a place, on top, unless it is open already.
    pub fn open(&mut self, id: u32, rect: Rect) {
        if let Some(w) = self.wins.iter_mut().find(|w| w.id == id) {
            w.open = true;
        } else {
            self.wins.push(WinState { id, rect, open: true });
        }
        self.raise(id);
    }
    /// As `open`, but a new window is kept wholly inside `bounds` when it fits.
    pub fn open_in(&mut self, id: u32, rect: Rect, bounds: Rect) {
        let mut r = rect;
        r.x = r.x.clamp(bounds.x, (bounds.x + bounds.w - r.w).max(bounds.x));
        r.y = r.y.clamp(bounds.y, (bounds.y + bounds.h - r.h).max(bounds.y));
        self.open(id, r);
    }
    pub fn close(&mut self, id: u32) {
        if let Some(w) = self.wins.iter_mut().find(|w| w.id == id) {
            w.open = false;
        }
    }
    pub fn raise(&mut self, id: u32) {
        if let Some(i) = self.wins.iter().position(|w| w.id == id) {
            let w = self.wins.remove(i);
            self.wins.push(w);
        }
    }
    pub fn focused(&self) -> Option<u32> {
        self.wins.iter().rev().find(|w| w.open).map(|w| w.id)
    }
    pub fn rect(&self, id: u32) -> Rect {
        self.wins.iter().find(|w| w.id == id).map_or(Rect::default(), |w| w.rect)
    }
    /// Open windows, bottom first: the order to draw them in.
    pub fn order(&self) -> Vec<u32> {
        self.wins.iter().filter(|w| w.open).map(|w| w.id).collect()
    }
    /// Decides who owns the pointer this frame, raises on press and moves a dragged window.
    pub fn begin(&mut self, input: &Input, bounds: Rect) {
        let p = input.pointer;
        self.owner = self.wins.iter().rev().find(|w| w.open && w.rect.contains(p.x, p.y)).map(|w| w.id);
        if p.pressed {
            if let Some(id) = self.owner {
                self.raise(id);
                let r = self.rect(id);
                if Rect::new(r.x, r.y, r.w - TITLE, TITLE + 2).contains(p.x, p.y) {
                    self.drag = Some((id, p.x - r.x, p.y - r.y));
                }
            }
        }
        if let Some((id, dx, dy)) = self.drag {
            if let Some(w) = self.wins.iter_mut().find(|w| w.id == id) {
                w.rect.x = (p.x - dx).clamp(bounds.x, (bounds.x + bounds.w - w.rect.w).max(bounds.x));
                w.rect.y = (p.y - dy).clamp(bounds.y, (bounds.y + bounds.h - TITLE - 4).max(bounds.y));
            }
            if p.released || !p.down {
                self.drag = None;
            }
        }
    }
    /// Starts drawing one window: its frame, and a `Ui` for its content.
    pub fn ui<'d, 'p>(&self, id: u32, p: &'d mut Painter<'p>, theme: &'d Theme, font: &'d Font, input: &'d Input, title: &str) -> (Ui<'d, 'p>, bool) {
        let r = self.rect(id);
        let focused = self.focused() == Some(id);
        let hot = self.owner == Some(id);
        let content = window_frame(p, theme, font, r, title, focused, hot && Rect::new(r.x + r.w - TITLE - 2, r.y + 2, TITLE, TITLE).contains(input.pointer.x, input.pointer.y));
        let close = hot && input.pointer.released && Rect::new(r.x + r.w - TITLE - 2, r.y + 2, TITLE, TITLE).contains(input.pointer.x, input.pointer.y);
        let nav: &[Nav] = if focused { &input.nav } else { &[] };
        let ui = Ui { p, theme, font, pointer: input.pointer, hot, nav, area: content, tips: Vec::new() };
        (ui, close)
    }
}

const MASKS: [[i32; 4]; 5] = [[0; 4], [1, 0, 0, 0], [2, 1, 0, 0], [3, 1, 1, 0], [4, 2, 1, 1]];

/// How many pixels corner row `j` (0 at the outer edge) is cut, for radius `k`.
pub fn corner_inset(k: i32, j: i32) -> i32 {
    let k = k.clamp(0, 4);
    if j < 0 || j >= k {
        0
    } else {
        MASKS[k as usize][j as usize]
    }
}

fn row_span(r: Rect, k: i32, top: bool, bot: bool, j: i32) -> (i32, i32) {
    let k = k.clamp(0, 4).min(r.w / 2).min(r.h / 2);
    let mut ins = 0;
    if top && j < k {
        ins = corner_inset(k, j);
    }
    if bot && r.h - 1 - j < k {
        ins = ins.max(corner_inset(k, r.h - 1 - j));
    }
    (r.x + ins, r.w - 2 * ins)
}

/// A rectangle with corners cut by the integer mask of radius `k`.
pub fn round_fill(p: &mut Painter, r: Rect, k: i32, c: u8) {
    round_fill_sides(p, r, k, c, true, true);
}

/// As `round_fill`, rounding only the top and/or bottom pair of corners.
pub fn round_fill_sides(p: &mut Painter, r: Rect, k: i32, c: u8, top: bool, bot: bool) {
    let mut j = 0;
    while j < r.h {
        let (x, w) = row_span(r, k, top, bot, j);
        let mut e = j + 1;
        while e < r.h && row_span(r, k, top, bot, e) == (x, w) {
            e += 1;
        }
        p.fill(Rect::new(x, r.y + j, w, e - j), c);
        j = e;
    }
}

fn round_dither(p: &mut Painter, r: Rect, k: i32, c: u8, sparse: bool) {
    for j in 0..r.h {
        let (x, w) = row_span(r, k, true, true, j);
        let row = Rect::new(x, r.y + j, w, 1);
        if sparse {
            p.dither_sparse(row, c);
        } else {
            p.dither(row, c);
        }
    }
}

/// A soft drop shadow without alpha: a sparse band far out, a dense one near.
pub fn drop_shadow(p: &mut Painter, t: &Theme, r: Rect) {
    let d = t.drop;
    if d <= 0 {
        return;
    }
    round_dither(p, Rect::new(r.x + d + 1, r.y + d + 1, r.w, r.h), t.corner, t.shadow, true);
    round_dither(p, Rect::new(r.x + d - 1, r.y + d - 1, r.w, r.h), t.corner, t.shadow, false);
}

/// Draws a window's frame, shadow and title bar, and returns the content rectangle.
pub fn window_frame(p: &mut Painter, t: &Theme, f: &Font, r: Rect, title: &str, focused: bool, close_hot: bool) -> Rect {
    let k = t.corner;
    drop_shadow(p, t, r);
    round_fill(p, r, k, t.frame);
    round_fill(p, r.inset(1), (k - 1).max(0), t.paper);
    let inner = r.inset(2);
    // Calm title bar: one fill, a light line on top, a dark line under.
    let tb = Rect::new(r.x + 1, r.y + 1, r.w - 2, TITLE + 3);
    let (bg, fg, hi, lo) = if focused { (t.frame, t.on_accent, t.frame_light, t.ink) } else { (t.paper_dark, t.ink, t.paper, t.faint) };
    round_fill_sides(p, tb, (k - 1).max(0), bg, true, false);
    let (hx, hw) = row_span(tb, (k - 1).max(0), true, false, 0);
    p.fill(Rect::new(hx + 1, tb.y, (hw - 2).max(0), 1), hi);
    p.fill(Rect::new(tb.x, tb.y + tb.h - 1, tb.w, 1), lo);
    // A light inner edge down the sides and along the foot.
    let edge = Rect::new(r.x + 1, tb.y + tb.h, r.w - 2, r.h - 2 - tb.h);
    p.fill(Rect::new(edge.x, edge.y, 1, (edge.h - k).max(0)), t.frame_light);
    p.fill(Rect::new(edge.x + edge.w - 1, edge.y, 1, (edge.h - k).max(0)), t.frame_light);
    p.fill(Rect::new(edge.x + k, edge.y + edge.h - 1, (edge.w - 2 * k).max(0), 1), t.frame_light);
    let bar = Rect::new(inner.x, inner.y, inner.w, TITLE);
    p.bits(bar.x + 3, bar.y + 3, &icon(t.seed, title), 1, if focused { t.frame_light } else { t.faint });
    f.draw_as(p, bar.x + 13, bar.y + 3, title, fg, Role::Body);
    // Close mark: a small drawn cross.
    let cb = Rect::new(r.x + r.w - TITLE - 2, r.y + 2, TITLE, TITLE);
    if close_hot {
        round_fill(p, cb.inset(2), 2, t.accent);
    }
    let (cx, cy) = (cb.x + cb.w / 2, cb.y + cb.h / 2);
    for i in -2..=2 {
        p.pixel(cx + i, cy + i, fg);
        p.pixel(cx + i, cy - i, fg);
    }
    Rect::new(inner.x + 3, inner.y + TITLE + 3, inner.w - 6, inner.h - TITLE - 6)
}

/// Lasting state of a scrolling list.
#[derive(Clone, Copy, Debug, Default)]
pub struct ListState {
    pub cursor: usize,
    /// Pixels scrolled from the top.
    pub scroll: i32,
}

/// How a list row is to be drawn.
#[derive(Clone, Copy, Debug)]
pub struct RowLook {
    pub selected: bool,
    pub hovered: bool,
    pub ink: u8,
    pub faint: u8,
}

/// Drawing and hit testing inside one window.
pub struct Ui<'d, 'p> {
    pub p: &'d mut Painter<'p>,
    pub theme: &'d Theme,
    pub font: &'d Font,
    pub pointer: Pointer,
    /// The pointer is over this window and no window above it.
    pub hot: bool,
    /// Keys, only when this window has the focus.
    pub nav: &'d [Nav],
    /// The content rectangle, to be cut into parts.
    pub area: Rect,
    /// Tooltips to draw over everything: where, and the text.
    pub tips: Vec<(i32, i32, String)>,
}

impl<'d, 'p> Ui<'d, 'p> {
    /// A Ui for a docked panel: no window frame. `focused` says whether it gets the keys.
    pub fn docked(p: &'d mut Painter<'p>, theme: &'d Theme, font: &'d Font, input: &'d Input, area: Rect, focused: bool) -> Ui<'d, 'p> {
        let nav: &[Nav] = if focused { &input.nav } else { &[] };
        Ui { p, theme, font, pointer: input.pointer, hot: true, nav, area, tips: Vec::new() }
    }
}

fn tri_down(p: &mut Painter, cx: i32, y: i32, c: u8) {
    for i in 0..3 {
        p.fill(Rect::new(cx - 2 + i, y + i, 5 - 2 * i, 1), c);
    }
}

fn tri_up(p: &mut Painter, cx: i32, y: i32, c: u8) {
    for i in 0..3 {
        p.fill(Rect::new(cx - i, y + i, 1 + 2 * i, 1), c);
    }
}

impl Ui<'_, '_> {
    pub fn hovered(&self, r: Rect) -> bool {
        self.hot && r.contains(self.pointer.x, self.pointer.y)
    }
    pub fn clicked(&self, r: Rect) -> bool {
        self.hovered(r) && self.pointer.released
    }
    pub fn label(&mut self, x: i32, y: i32, s: &str, c: u8) -> i32 {
        self.font.draw_as(self.p, x, y, s, c, Role::Body)
    }
    /// Wrapped text in a rectangle; returns the height used.
    pub fn text(&mut self, r: Rect, s: &str, c: u8) -> i32 {
        let lines = self.font.wrap_as(s, r.w, Role::Body);
        for (i, l) in lines.iter().enumerate() {
            self.font.draw_as(self.p, r.x, r.y + i as i32 * self.font.line, l, c, Role::Body);
        }
        lines.len() as i32 * self.font.line
    }
    /// A sunken box: a dark inner edge top and left, a light one bottom and right.
    pub fn well(&mut self, r: Rect) {
        let t = *self.theme;
        let k = t.corner.min(3);
        round_fill(self.p, r, k, t.paper_dark);
        self.p.fill(Rect::new(r.x + k.max(1), r.y, (r.w - 2 * k.max(1)).max(0), 1), t.faint);
        self.p.fill(Rect::new(r.x, r.y + k.max(1), 1, (r.h - 2 * k.max(1)).max(0)), t.faint);
        self.p.fill(Rect::new(r.x + k.max(1), r.y + r.h - 1, (r.w - 2 * k.max(1)).max(0), 1), t.paper);
        self.p.fill(Rect::new(r.x + r.w - 1, r.y + k.max(1), 1, (r.h - 2 * k.max(1)).max(0)), t.paper);
    }
    /// Tabs along the top of `r`; Left and Right switch them when the window has focus.
    /// When they do not fit, the others shrink to their icon, then the row scrolls so that
    /// the selected tab is wholly visible. Nothing is drawn outside `r`.
    pub fn tabs(&mut self, r: Rect, labels: &[&str], sel: &mut usize) -> bool {
        let t = *self.theme;
        let old = *sel;
        if labels.is_empty() {
            return false;
        }
        for n in self.nav {
            match n {
                Nav::Left => *sel = sel.saturating_sub(1),
                Nav::Right => *sel = (*sel + 1).min(labels.len() - 1),
                _ => {}
            }
        }
        *sel = (*sel).min(labels.len() - 1);
        let full: Vec<i32> = labels.iter().map(|l| self.font.measure_as(l, Role::Body) + 22).collect();
        let total: i32 = full.iter().map(|w| w + 2).sum::<i32>() - 2;
        let icon_w = 16;
        // Widths: full when they fit; else the selected one full and the rest icon-only.
        let (widths, icons_only): (Vec<i32>, bool) = if total <= r.w {
            (full.clone(), false)
        } else {
            (full.iter().enumerate().map(|(i, w)| if i == *sel { *w } else { icon_w }).collect(), true)
        };
        let span: i32 = widths.iter().map(|w| w + 2).sum::<i32>() - 2;
        // Scroll offset so that the selected tab is wholly inside.
        let mut off = 0;
        if span > r.w {
            let sx: i32 = widths[..*sel].iter().map(|w| w + 2).sum();
            let sw = widths[*sel].min(r.w);
            if sx + sw > r.w {
                off = sx + sw - r.w;
            }
            off = off.min(span - r.w);
        }
        let mut rects = Vec::new();
        let mut x = r.x - off;
        for w in &widths {
            rects.push(Rect::new(x, r.y, *w, r.h));
            x += w + 2;
        }
        let vis: Vec<bool> = rects.iter().map(|tr| tr.x >= r.x && tr.x + tr.w <= r.x + r.w).collect();
        for (i, tr) in rects.iter().enumerate() {
            if vis[i] && self.clicked(*tr) {
                *sel = i;
            }
        }
        let k = t.corner.min(3);
        self.p.fill(Rect::new(r.x, r.y + r.h - 1, r.w, 1), t.frame);
        for (i, (tr, l)) in rects.iter().zip(labels).enumerate() {
            if !vis[i] {
                continue;
            }
            let on = i == *sel;
            let hover = self.hovered(*tr);
            let body = if on { *tr } else { Rect::new(tr.x, tr.y + 2, tr.w, tr.h - 3) };
            round_fill_sides(self.p, body, k, t.frame, true, false);
            round_fill_sides(self.p, body.inset(1), (k - 1).max(0), if on { t.paper } else if hover { t.frame_light } else { t.paper_dark }, true, false);
            if on {
                self.p.fill(Rect::new(tr.x + 1, tr.y + tr.h - 1, tr.w - 2, 1), t.paper);
                round_fill_sides(self.p, Rect::new(tr.x + 1, tr.y + 1, tr.w - 2, 2), (k - 1).max(0), t.accent, true, false);
                // Light inner edge under the accent.
                self.p.fill(Rect::new(tr.x + 2, tr.y + 3, tr.w - 4, 1), t.frame_light);
            }
            let ty = body.y + (body.h - 8) / 2 + 1;
            if icons_only && !on {
                self.p.bits(tr.x + (tr.w - 8) / 2, ty, &icon(t.seed, l), 1, t.faint);
            } else {
                self.p.bits(tr.x + 4, ty, &icon(t.seed, l), 1, if on { t.accent } else { t.faint });
                self.font.draw_as(self.p, tr.x + 14, ty, l, t.ink, Role::text(on));
            }
        }
        *sel != old
    }
    /// A labelled bar for a value 0..=100.
    pub fn meter(&mut self, r: Rect, label: &str, value: u8, c: u8) {
        let t = *self.theme;
        self.label(r.x, r.y + 1, label, t.ink);
        let bar = Rect::new(r.x + 62, r.y + 1, r.w - 62, 7);
        let k = t.corner.min(2);
        round_fill(self.p, bar, k, t.frame);
        round_fill(self.p, bar.inset(1), (k - 1).max(0), t.paper_dark);
        self.p.fill(Rect::new(bar.x + 2, bar.y + 1, (bar.w - 4).max(0), 1), t.faint);
        let w = (bar.w - 2) * value.min(100) as i32 / 100;
        if w > 0 {
            round_fill(self.p, Rect::new(bar.x + 1, bar.y + 2, w, 4), 1, c);
            self.p.fill(Rect::new(bar.x + 2, bar.y + 2, (w - 2).max(0), 1), t.paper);
        }
    }
    /// A scrolling list of rows of varying height with a scroll bar; the cursor follows
    /// Up and Down when the window has focus, the wheel scrolls, a click selects.
    /// Only whole rows are drawn and the scroll always rests on a row boundary.
    /// Returns the row under the pointer.
    pub fn list(&mut self, r: Rect, st: &mut ListState, heights: &[i32], draw: &mut dyn FnMut(&mut Ui, usize, Rect, RowLook)) -> Option<usize> {
        let t = *self.theme;
        let n = heights.len();
        let total: i32 = heights.iter().sum();
        let bar_w = if total > r.h { 7 } else { 0 };
        let view = Rect::new(r.x, r.y, r.w - bar_w, r.h);
        for k in self.nav {
            match k {
                Nav::Up => st.cursor = st.cursor.saturating_sub(1),
                Nav::Down => st.cursor = (st.cursor + 1).min(n.saturating_sub(1)),
                _ => {}
            }
        }
        let mut tops = Vec::with_capacity(n);
        let mut acc = 0;
        for h in heights {
            tops.push(acc);
            acc += h;
        }
        let max_scroll = if total <= view.h { 0 } else { tops.iter().copied().find(|&x| x >= total - view.h).unwrap_or(*tops.last().unwrap_or(&0)) };
        if !self.nav.is_empty() && n > 0 {
            let (ct, ch) = (tops[st.cursor], heights[st.cursor]);
            if ct < st.scroll {
                st.scroll = ct;
            }
            if ct + ch > st.scroll + view.h {
                let need = ct + ch - view.h;
                st.scroll = tops.iter().copied().find(|&x| x >= need).unwrap_or(ct).min(ct);
            }
        }
        if self.hovered(r) && self.pointer.wheel != 0 && n > 0 {
            for _ in 0..self.pointer.wheel.abs().min(3) {
                if self.pointer.wheel > 0 {
                    st.scroll = tops.iter().copied().rev().find(|&x| x < st.scroll).unwrap_or(0);
                } else {
                    st.scroll = tops.iter().copied().find(|&x| x > st.scroll).unwrap_or(st.scroll);
                }
            }
        }
        if n > 0 {
            let s = st.scroll.max(0);
            st.scroll = tops.iter().copied().min_by_key(|&x| (x - s).abs()).unwrap_or(0).min(max_scroll);
        } else {
            st.scroll = 0;
        }
        let old = self.p.set_clip(view);
        let mut hovered = None;
        let mut last_shown = None;
        let k = t.corner.min(3);
        for (i, &h) in heights.iter().enumerate() {
            let row = Rect::new(view.x, view.y + tops[i] - st.scroll, view.w, h);
            let fits = row.y >= view.y && row.y + row.h <= view.y + view.h;
            if !(fits || (h > view.h && row.y == view.y)) {
                continue;
            }
            last_shown = Some(i);
            let hover = self.hovered(row.intersect(view));
            if hover {
                hovered = Some(i);
                if self.pointer.released {
                    st.cursor = i;
                }
            }
            let selected = i == st.cursor;
            if selected {
                round_fill(self.p, row, k, t.accent);
                self.p.fill(Rect::new(row.x + k, row.y + row.h - 1, (row.w - 2 * k).max(0), 1), t.frame);
            } else if hover {
                self.p.dither(row, t.frame_light);
            }
            let look = RowLook { selected, hovered: hover, ink: if selected { t.on_accent } else { t.ink }, faint: if selected { t.on_accent } else { t.faint } };
            draw(self, i, row, look);
        }
        self.p.set_clip(old);
        if bar_w > 0 {
            let track = Rect::new(r.x + r.w - bar_w + 1, r.y, bar_w - 1, r.h);
            round_fill(self.p, track, 2, t.paper_dark);
            let above = st.scroll > 0;
            let below = last_shown.is_some_and(|i| i + 1 < n);
            let cx = track.x + track.w / 2;
            tri_up(self.p, cx, track.y + 2, if above { t.ink } else { t.faint });
            tri_down(self.p, cx, track.y + track.h - 5, if below { t.ink } else { t.faint });
            let inner = Rect::new(track.x, track.y + 7, track.w, (track.h - 14).max(4));
            let th = (inner.h * view.h / total.max(1)).max(8).min(inner.h);
            let ty = inner.y + (inner.h - th) * st.scroll / max_scroll.max(1);
            let thumb = Rect::new(inner.x, ty, inner.w, th);
            round_fill(self.p, thumb, 1, t.frame);
            self.p.fill(Rect::new(thumb.x + 1, thumb.y + 1, (thumb.w - 2).max(0), 1), t.frame_light);
        }
        hovered
    }
    /// Asks for a tooltip beside the pointer, drawn over everything at the end.
    pub fn tooltip(&mut self, s: &str) {
        self.tips.push((self.pointer.x, self.pointer.y, s.to_string()));
    }

    /// A raised docked surface with an optional small heading; returns the content rectangle.
    pub fn panel(&mut self, r: Rect, title: Option<&str>) -> Rect {
        let t = *self.theme;
        let k = t.corner;
        round_fill(self.p, r, k, t.frame);
        round_fill(self.p, r.inset(1), (k - 1).max(0), t.paper);
        self.p.fill(Rect::new(r.x + 1 + k, r.y + 1, (r.w - 2 - 2 * k).max(0), 1), t.frame_light);
        let mut c = r.inset(4);
        if let Some(s) = title {
            self.font.draw_as(self.p, c.x + 1, c.y, s, t.ink, Role::Heading);
            self.p.fill(Rect::new(r.x + 4, c.y + 10, r.w - 8, 1), t.paper_dark);
            c.take_top(13);
        }
        c
    }
    /// A button; true when released on it.
    pub fn button(&mut self, r: Rect, label: &str) -> bool {
        let t = *self.theme;
        let k = t.corner.min(3);
        let hover = self.hovered(r);
        let down = hover && self.pointer.down;
        round_fill(self.p, r, k, t.frame);
        round_fill(self.p, r.inset(1), (k - 1).max(0), if hover { t.frame_light } else { t.paper });
        if down {
            self.p.fill(Rect::new(r.x + 1 + k, r.y + 1, (r.w - 2 - 2 * k).max(0), 1), t.faint);
        } else {
            self.p.fill(Rect::new(r.x + 1 + k, r.y + 1, (r.w - 2 - 2 * k).max(0), 1), t.paper);
            self.p.fill(Rect::new(r.x + 1 + k, r.y + r.h - 2, (r.w - 2 - 2 * k).max(0), 1), t.paper_dark);
        }
        let w = self.font.measure_as(label, Role::Body);
        let o = down as i32;
        self.font.draw_as(self.p, r.x + (r.w - w) / 2 + o, r.y + (r.h - 8) / 2 + o, label, t.ink, Role::Body);
        self.clicked(r)
    }
    /// A key such as E or WASD as a small cap; returns its width.
    pub fn key_cap(&mut self, x: i32, y: i32, key: &str) -> i32 {
        let t = *self.theme;
        let w = self.font.measure_as(key, Role::Body) + 8;
        let r = Rect::new(x, y, w, 11);
        round_fill(self.p, r, 2, t.frame);
        round_fill(self.p, Rect::new(x + 1, y + 1, w - 2, 8), 1, t.paper);
        self.p.fill(Rect::new(x + 2, y + 1, w - 4, 1), t.frame_light);
        self.font.draw_as(self.p, x + 4, y + 1, key, t.ink, Role::Body);
        w
    }
    /// A cap and its word; returns the width used.
    pub fn key_hint(&mut self, x: i32, y: i32, key: &str, what: &str) -> i32 {
        let t = *self.theme;
        let w = self.key_cap(x, y, key);
        let end = self.font.draw_as(self.p, x + w + 4, y + 1, what, t.faint, Role::Body);
        end - x
    }
    /// A row of small rounded chips (chat threads); a dot on those with unread.
    pub fn chips(&mut self, r: Rect, labels: &[&str], unread: &[bool], sel: &mut usize) -> bool {
        let t = *self.theme;
        let old = *sel;
        if labels.is_empty() {
            return false;
        }
        for n in self.nav {
            match n {
                Nav::Left => *sel = sel.saturating_sub(1),
                Nav::Right => *sel = (*sel + 1).min(labels.len() - 1),
                _ => {}
            }
        }
        let mut x = r.x;
        for (i, l) in labels.iter().enumerate() {
            let dot = unread.get(i).copied().unwrap_or(false);
            let w = self.font.measure_as(l, Role::Body) + 12 + if dot { 6 } else { 0 };
            let c = Rect::new(x, r.y, w, r.h);
            if c.x + c.w > r.x + r.w {
                break;
            }
            if self.clicked(c) {
                *sel = i;
            }
            let on = i == *sel;
            let hover = self.hovered(c);
            let k = (r.h / 2).min(4);
            round_fill(self.p, c, k, if on { t.frame } else { t.faint });
            round_fill(self.p, c.inset(1), (k - 1).max(0), if on { t.accent } else if hover { t.frame_light } else { t.paper_dark });
            let fg = if on { t.on_accent } else { t.ink };
            let mut tx = c.x + 6;
            if dot {
                round_fill(self.p, Rect::new(tx, c.y + c.h / 2 - 1, 3, 3), 1, if on { t.on_accent } else { t.accent });
                tx += 6;
            }
            self.font.draw_as(self.p, tx, c.y + (c.h - 8) / 2, l, fg, Role::Body);
            x += w + 3;
        }
        *sel != old
    }
    /// A hint card: an accent stripe on the left and a wrapped body; returns the height used.
    pub fn card(&mut self, r: Rect, title: &str, body: &str) -> i32 {
        let t = *self.theme;
        let lines = self.font.wrap_as(body, (r.w - 14).max(8), Role::Body);
        let h = 8 + self.font.line + lines.len() as i32 * self.font.line;
        let c = Rect::new(r.x, r.y, r.w, h);
        round_fill(self.p, c, t.corner, t.paper_dark);
        round_fill_sides(self.p, Rect::new(c.x, c.y, 4, c.h), t.corner, t.accent, true, true);
        self.p.fill(Rect::new(c.x + 3, c.y, 1, c.h), t.paper_dark);
        self.font.draw_as(self.p, c.x + 9, c.y + 4, title, t.ink, Role::Heading);
        for (i, l) in lines.iter().enumerate() {
            self.font.draw_as(self.p, c.x + 9, c.y + 4 + (i as i32 + 1) * self.font.line, l, t.ink, Role::Body);
        }
        h
    }
    /// A quiet line between panels.
    pub fn divider(&mut self, r: Rect) {
        let t = *self.theme;
        if r.w >= r.h {
            self.p.dither(Rect::new(r.x, r.y + r.h / 2, r.w, 1), t.frame_light);
        } else {
            self.p.dither(Rect::new(r.x + r.w / 2, r.y, 1, r.h), t.frame_light);
        }
    }
}

/// Draws the tooltips that a window asked for, kept inside the frame.
pub fn draw_tips(p: &mut Painter, t: &Theme, f: &Font, tips: &[(i32, i32, String)]) {
    let b = p.bounds();
    let k = t.corner.min(3);
    for (x, y, s) in tips {
        let lines = f.wrap_as(s, 200, Role::Body);
        let w = lines.iter().map(|l| f.measure_as(l, Role::Body)).max().unwrap_or(0) + 10;
        let h = lines.len() as i32 * f.line + 7;
        let bx = (x + 12).min(b.w - w - 2);
        let by = (y + 14).min(b.h - h - 2);
        let r = Rect::new(bx, by, w, h);
        drop_shadow(p, &Theme { drop: 2, ..*t }, r);
        round_fill(p, r, k, t.ink);
        round_fill(p, r.inset(1), (k - 1).max(0), t.paper);
        p.fill(Rect::new(r.x + 1, r.y + 1 + k, 2, (r.h - 2 - 2 * k).max(0)), t.accent);
        for (i, l) in lines.iter().enumerate() {
            f.draw_as(p, r.x + 6, r.y + 4 + i as i32 * f.line, l, t.ink, Role::Body);
        }
    }
}

/// Darkens what lies under a modal window by a checkerboard, with no alpha channel.
pub fn dim(p: &mut Painter, t: &Theme) {
    let b = p.bounds();
    p.dither(b, t.shadow);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The position of a role in `Role::ALL`, by an exhaustive match: a role added to the enum
    /// fails to compile here until it is also listed in `ALL` and given its own definition.
    fn slot(r: Role) -> usize {
        match r {
            Role::Title => 0,
            Role::Heading => 1,
            Role::Body => 2,
        }
    }

    #[test]
    fn every_role_has_one_definition() {
        assert_eq!(Role::ALL.len(), 3);
        for (i, r) in Role::ALL.iter().enumerate() {
            assert_eq!(slot(*r), i, "{r:?} is listed out of order or twice");
        }
        let names: Vec<&str> = Role::ALL.iter().map(|r| r.spec().name).collect();
        let mut unique = names.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(unique.len(), names.len(), "two roles share a name: {names:?}");
        for r in Role::ALL {
            let s = r.spec();
            assert!(s.scale >= 1 && s.scale <= 3, "{}: scale {}", s.name, s.scale);
            assert!(s.line >= 8 * s.scale, "{}: a line of {} is shorter than its glyphs", s.name, s.line);
            assert!(s.tracking >= 0, "{}: negative letter spacing", s.name);
        }
        // The body role is the font's line height, and the heading is the body set bold.
        assert_eq!(Font::proportional().line, Role::Body.spec().line);
        assert_eq!(Role::text(true), Role::Heading);
        assert_eq!(Role::text(false), Role::Body);
        let body = Role::Body.spec();
        let heading = Role::Heading.spec();
        assert_eq!((body.scale, body.tracking), (heading.scale, heading.tracking));
    }

    #[test]
    fn the_roles_draw_the_pixels_the_scale_calls_drew() {
        let f = Font::proportional();
        let s = "Hello, Zażółć (1-2)";
        let draw = |role: Option<Role>, scale: i32, bold: bool| {
            let mut b = Buffer::new(400, 40);
            let mut p = Painter::new(&mut b);
            let end = match role {
                Some(r) => f.draw_as(&mut p, 4, 12, s, 1, r),
                None => f.draw(&mut p, 4, 12, s, 1, scale, bold),
            };
            (b.px, end)
        };
        assert_eq!(draw(Some(Role::Body), 0, false), draw(None, 1, false));
        assert_eq!(draw(Some(Role::Heading), 0, false), draw(None, 1, true));
        assert_eq!(f.measure_as("Hello", Role::Body), f.measure("Hello", 1));
        assert_eq!(f.measure_as("Hello", Role::Heading), f.measure("Hello", 1) + 5);
        // The title is the body's glyphs at twice the size, with the title's own line.
        assert_eq!(f.measure_as("Hello", Role::Title), f.measure("Hello", 2));
        assert!(Role::Title.spec().line > Role::Body.spec().line);
    }

    #[test]
    fn proportional_font_is_narrower_and_wraps_by_pixels() {
        let f = Font::proportional();
        let fixed = Font::fixed();
        let s = "a middle-aged grey-haired stranger in yellow";
        assert!(f.measure(s, 1) < fixed.measure(s, 1));
        for l in f.wrap(s, 96, 1) {
            assert!(f.measure(&l, 1) <= 96 || !l.contains(' '));
        }
    }

    #[test]
    fn the_same_seed_gives_the_same_theme_and_another_may_differ() {
        let c = present::palette::PALETTES[0].colors;
        let a = Theme::generate(7, &c);
        let b = Theme::generate(7, &c);
        assert_eq!((a.frame, a.corner, a.drop), (b.frame, b.corner, b.drop));
        assert_eq!(icon(1, "Self"), icon(1, "Self"));
    }

    #[test]
    fn rect_cuts_add_up() {
        let mut r = Rect::new(0, 0, 100, 50);
        let a = r.take_top(10);
        let b = r.take_left(30);
        assert_eq!((a.h + r.h, b.w + r.w), (50, 100));
    }

    fn theme() -> Theme {
        Theme::generate(1, &present::palette::PALETTES[0].colors)
    }

    #[test]
    fn list_scroll_rests_on_whole_rows() {
        let th = theme();
        let font = Font::proportional();
        let mut buf = Buffer::new(200, 200);
        let mut st = ListState::default();
        let hs = [18; 9];
        for _ in 0..12 {
            let mut p = Painter::new(&mut buf);
            let nav = [Nav::Down];
            let mut ui = Ui { p: &mut p, theme: &th, font: &font, pointer: Pointer { x: -1, y: -1, ..Default::default() }, hot: true, nav: &nav, area: Rect::default(), tips: Vec::new() };
            let r = Rect::new(0, 0, 150, 100);
            ui.list(r, &mut st, &hs, &mut |_, _, _, _| {});
            assert_eq!(st.scroll % 18, 0);
            let top = st.cursor as i32 * 18;
            assert!(top >= st.scroll && top + 18 <= st.scroll + r.h);
        }
        assert_eq!(st.cursor, 8);
    }

    #[test]
    fn open_in_keeps_a_window_inside() {
        let mut d = Desk::default();
        let b = Rect::new(0, 0, 640, 480);
        d.open_in(1, Rect::new(500, 450, 280, 96), b);
        let r = d.rect(1);
        assert!(r.x >= 0 && r.y >= 0 && r.x + r.w <= 640 && r.y + r.h <= 480);
    }

    #[test]
    fn rounded_masks_are_symmetric() {
        for k in 0..=4 {
            let mut buf = Buffer::new(30, 20);
            buf.px.fill(0);
            {
                let mut p = Painter::new(&mut buf);
                round_fill(&mut p, Rect::new(3, 2, 20, 14), k, 1);
            }
            for y in 0..20 {
                for x in 0..30 {
                    let (mx, my) = (25 - x, 17 - y);
                    if (0..30).contains(&mx) && (0..20).contains(&my) {
                        assert_eq!(buf.px[(y * 30 + x) as usize], buf.px[(y * 30 + mx) as usize]);
                        assert_eq!(buf.px[(y * 30 + x) as usize], buf.px[(my * 30 + x) as usize]);
                    }
                }
            }
        }
    }

    #[test]
    fn key_cap_returns_the_width_it_drew() {
        let th = theme();
        let font = Font::proportional();
        let mut buf = Buffer::new(80, 20);
        buf.px.fill(255);
        let w = {
            let mut p = Painter::new(&mut buf);
            let mut ui = Ui { p: &mut p, theme: &th, font: &font, pointer: Pointer::default(), hot: true, nav: &[], area: Rect::default(), tips: Vec::new() };
            ui.key_cap(10, 3, "WASD")
        };
        let col = |x: i32| (0..20).any(|y| buf.px[(y * 80 + x) as usize] != 255);
        assert!(col(10) && col(10 + w - 1));
        assert!(!col(9) && !col(10 + w));
    }

    #[test]
    fn tabs_never_draw_outside_a_narrow_row() {
        let th = theme();
        let font = Font::proportional();
        let labels = ["Self", "Things", "Requests", "Journal", "People"];
        for start in 0..5 {
            let mut buf = Buffer::new(200, 40);
            buf.px.fill(255);
            let mut sel = start;
            {
                let mut p = Painter::new(&mut buf);
                let mut ui = Ui { p: &mut p, theme: &th, font: &font, pointer: Pointer { x: -1, y: -1, ..Default::default() }, hot: true, nav: &[], area: Rect::default(), tips: Vec::new() };
                ui.tabs(Rect::new(20, 5, 120, 18), &labels, &mut sel);
            }
            assert_eq!(sel, start);
            for y in 0..40 {
                for x in 0..200 {
                    if buf.px[(y * 200 + x) as usize] != 255 {
                        assert!((20..140).contains(&x) && (5..23).contains(&y), "pixel at {x},{y}");
                    }
                }
            }
            // The selected tab's accent stripe is drawn whole.
            let accent = (20..140).filter(|&x| buf.px[(6 * 200 + x) as usize] == th.accent).count();
            assert!(accent as i32 >= font.measure(labels[start], 1) + 10);
        }
    }

    #[test]
    fn frame_surface_clips_at_the_frames_edges() {
        let mut fr = platform::Frame::new(700, 390);
        fr.pixels.fill(0);
        let (w, h) = (700, 390);
        let mut s = FrameSurface::new(&mut fr);
        let mut p = Painter::new(&mut s);
        assert_eq!(p.bounds(), Rect::new(0, 0, w, h));
        p.fill(Rect::new(-5, -5, 10, 10), 9);
        p.fill(Rect::new(w - 5, h - 5, 10, 10), 9);
        let n = fr.pixels.iter().filter(|&&c| c == 9).count();
        assert_eq!(n, 50);
        assert_eq!(fr.pixels[0], 9);
        assert_eq!(fr.pixels[fr.pixels.len() - 1], 9);
        assert_eq!(fr.pixels[5], 0);
    }

    #[test]
    fn no_forbidden_constructs_in_src() {
        for (name, src) in [("lib.rs", include_str!("lib.rs")), ("layout.rs", include_str!("layout.rs"))] {
            // Split so that this list does not match itself.
            let banned = [
                ["f", "32"].concat(),
                ["f", "64"].concat(),
                ["Hash", "Map"].concat(),
                ["Hash", "Set"].concat(),
                ["Inst", "ant"].concat(),
                ["SystemT", "ime"].concat(),
                ["std::th", "read"].concat(),
                ["std::", "fs"].concat(),
                ["uns", "afe "].concat(),
                ["uns", "afe{"].concat(),
            ];
            let code: String = src.split("#[cfg(test)]").next().unwrap_or("").to_string();
            for b in &banned {
                // The crate-level attribute that forbids it is allowed.
                let hit = code.lines().filter(|l| !l.contains("forbid(") && !l.trim_start().starts_with("//")).any(|l| l.contains(b.as_str()));
                assert!(!hit, "{name} contains {b}");
            }
        }
    }
}
