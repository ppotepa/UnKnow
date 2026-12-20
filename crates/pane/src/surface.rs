use crate::*;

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
