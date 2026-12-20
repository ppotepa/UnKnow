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
