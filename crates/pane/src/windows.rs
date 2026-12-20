use crate::*;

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
