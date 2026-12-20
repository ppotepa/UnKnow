use crate::*;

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
