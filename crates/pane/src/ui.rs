use crate::*;

/// The look of a button: the framed paper one, the accent-filled main action, the flat quiet one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ButtonStyle {
    #[default]
    Plain,
    Primary,
    Quiet,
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
        self.button_styled(r, label, ButtonStyle::Plain)
    }
    /// A button in one of three looks: Plain (the framed paper button), Primary (filled with the accent,
    /// text in `on_accent`, lighter edge when hovered) and Quiet (flat, faint text, framed only when hovered).
    pub fn button_styled(&mut self, r: Rect, label: &str, style: ButtonStyle) -> bool {
        let t = *self.theme;
        let k = t.corner.min(3);
        let hover = self.hovered(r);
        let down = hover && self.pointer.down;
        match style {
            ButtonStyle::Plain => {}
            ButtonStyle::Primary => {
                round_fill(self.p, r, k, if hover { t.frame_light } else { t.frame });
                round_fill(self.p, r.inset(1), (k - 1).max(0), t.accent);
                let edge = if down { t.frame } else { t.on_accent };
                if hover {
                    self.p.fill(Rect::new(r.x + 1 + k, r.y + 1, (r.w - 2 - 2 * k).max(0), 1), edge);
                }
                let w = self.font.measure_as(label, Role::Body);
                let o = down as i32;
                self.font.draw_as(self.p, r.x + (r.w - w) / 2 + o, r.y + (r.h - 8) / 2 + o, label, t.on_accent, Role::Body);
                return self.clicked(r);
            }
            ButtonStyle::Quiet => {
                if hover {
                    round_fill(self.p, r, k, t.frame);
                    round_fill(self.p, r.inset(1), (k - 1).max(0), t.paper);
                }
                let w = self.font.measure_as(label, Role::Body);
                let o = down as i32;
                let ink = if hover { t.ink } else { t.faint };
                self.font.draw_as(self.p, r.x + (r.w - w) / 2 + o, r.y + (r.h - 8) / 2 + o, label, ink, Role::Body);
                return self.clicked(r);
            }
        }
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
