//! Text measuring and wrapping, and the small marks every widget shares.

use super::*;

// ---------------------------------------------------------------- text helpers

/// Cuts a text to `w` pixels with a visible mark (two dots) when it is cut.
pub fn fit(font: &Font, s: &str, w: i32) -> String {
    if font.measure_as(s, Role::Body) <= w {
        return s.to_string();
    }
    let mut out: String = s.to_string();
    while out.pop().is_some() {
        let t = format!("{}..", out.trim_end());
        if font.measure_as(&t, Role::Body) <= w {
            return t;
        }
    }
    if font.measure_as("..", Role::Body) <= w { "..".to_string() } else { String::new() }
}

/// The width of text drawn bold: each glyph twice, a pixel apart.
pub(super) fn bold_w(font: &Font, s: &str) -> i32 {
    font.measure_as(s, Role::Heading)
}

/// Greedy wrap at spaces; the first line may be `w1` wide, the others `w2`. A word wider
/// than a line is cut. No line is wider than its limit unless one glyph is.
pub fn wrap2(font: &Font, text: &str, w1: i32, w2: i32) -> Vec<String> {
    let space = font.advance_as(' ', Role::Body);
    let mut lines: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut cw = 0;
    let mut lim = w1.max(1);
    for word in text.split_whitespace() {
        let mut word = word.to_string();
        loop {
            let ww = font.measure_as(&word, Role::Body);
            let sep = if cw > 0 { space } else { 0 };
            if cw + sep + ww <= lim {
                if cw > 0 {
                    cur.push(' ');
                }
                cur.push_str(&word);
                cw += sep + ww;
                break;
            }
            if cw > 0 {
                lines.push(std::mem::take(&mut cur));
                cw = 0;
                lim = w2.max(1);
                continue;
            }
            // A word too wide for the narrow first line but not for a full one starts line two.
            if lines.is_empty() && lim != w2.max(1) && ww <= w2.max(1) {
                lines.push(String::new());
                lim = w2.max(1);
                continue;
            }
            let (mut head, mut rest, mut hw, mut cutting) = (String::new(), String::new(), 0, true);
            for ch in word.chars() {
                let a = font.advance_as(ch, Role::Body);
                if cutting && (hw + a <= lim || head.is_empty()) {
                    head.push(ch);
                    hw += a;
                } else {
                    cutting = false;
                    rest.push(ch);
                }
            }
            if rest.is_empty() {
                cur = head;
                cw = hw;
                break;
            }
            lines.push(head);
            lim = w2.max(1);
            word = rest;
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    lines
}

/// Keeps at most `n` lines; if lines were dropped the last one ends in the mark.
pub(super) fn limit_lines(font: &Font, mut ls: Vec<String>, n: usize, w: i32) -> Vec<String> {
    if ls.len() > n {
        ls.truncate(n);
        if let Some(last) = ls.last_mut() {
            *last = fit(font, &format!("{last}.."), w);
            if !last.ends_with("..") {
                *last = fit(font, &format!("{last} .."), w);
            }
        }
    }
    ls
}

/// Runs a widget with the painter clipped to its rectangle and the keys only if it has them.
pub(super) fn scope<'d, 'p, R>(ui: &mut Ui<'d, 'p>, r: Rect, focused: bool, f: impl FnOnce(&mut Ui<'d, 'p>) -> R) -> R {
    let saved = ui.nav;
    if !focused {
        ui.nav = &[];
    }
    let old = ui.p.set_clip(r);
    let out = f(ui);
    ui.p.set_clip(old);
    ui.nav = saved;
    out
}

/// The one mark of the side widget that has the keys: a three-pixel accent edge on the
/// left and a two-pixel accent line along the top. Every side widget draws it with this.
pub(super) fn key_mark(ui: &mut Ui, r: Rect) {
    let t = *ui.theme;
    ui.p.fill(Rect::new(r.x, r.y, 3.min(r.w), r.h), t.accent);
    ui.p.fill(Rect::new(r.x, r.y, r.w, 2.min(r.h)), t.accent);
}

pub(super) fn up_mark(ui: &mut Ui, cx: i32, y: i32, c: u8) {
    for i in 0..3 {
        ui.p.fill(Rect::new(cx - i, y + i, 1 + 2 * i, 1), c);
    }
}

/// A small floating card with a shadow; `edge` is the colour of its left edge.
pub(super) fn float_card(ui: &mut Ui, b: Rect, edge: u8) {
    let t = *ui.theme;
    ui.p.dither(Rect::new(b.x + 2, b.y + b.h, b.w, 2), t.shadow);
    ui.p.dither(Rect::new(b.x + b.w, b.y + 2, 2, b.h), t.shadow);
    ui.p.fill(b, t.ink);
    ui.p.fill(b.inset(1), t.paper);
    ui.p.fill(Rect::new(b.x + 1, b.y + 1, 3, (b.h - 2).max(0)), edge);
}

pub(super) fn key_cap_w(font: &Font, key: char) -> i32 {
    font.measure_as(&key.to_string(), Role::Body) + 8
}
