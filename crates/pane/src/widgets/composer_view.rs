//! The composer of what to say.

use super::*;

/// Which options of the composer are shown, as `start..end`, so that the chosen one is
/// whole and the row fits `w`, with a mark `<` or `>` (8 px) where options lie beyond.
pub fn composer_window(font: &Font, options: &[String], chosen: usize, w: i32) -> (usize, usize) {
    let widths: Vec<i32> = options.iter().map(|o| bold_w(font, o) + 12 + 3).collect();
    let n = options.len();
    if n == 0 {
        return (0, 0);
    }
    let chosen = chosen.min(n - 1);
    for start in 0..=chosen {
        let left = if start > 0 { 8 } else { 0 };
        let mut end = start;
        let mut used = left;
        while end < n && used + widths[end] <= w - 8 {
            used += widths[end];
            end += 1;
        }
        if end == n && used <= w {
            return (start, end);
        }
        if end > chosen {
            return (start, end);
        }
    }
    (chosen, chosen + 1)
}

/// The pitch of the composer's rows: a chip 14 px tall and a gap of one.
pub const CHIP_ROW: i32 = 15;

/// Every option of the composer in rows of at most `w` pixels, wrapping between chips so
/// that none is hidden: per chip its index, its label (cut only if wider than a row alone)
/// and its width. Each row takes `CHIP_ROW` px.
pub fn composer_rows(font: &Font, options: &[String], w: i32) -> Vec<Vec<(usize, String, i32)>> {
    let mut rows: Vec<Vec<(usize, String, i32)>> = vec![Vec::new()];
    let mut x = 0;
    for (i, o) in options.iter().enumerate() {
        let label = fit(font, o, (w - 12 - o.chars().count() as i32).max(0));
        let cw = bold_w(font, &label) + 12;
        if x > 0 && x + cw > w {
            rows.push(Vec::new());
            x = 0;
        }
        rows.last_mut().unwrap().push((i, label, cw));
        x += cw + 3;
    }
    rows
}

/// The composer: the options to choose from in a row, and a line of help beneath.
/// Left and Right (when it has the keys) move the choice; a click chooses.
pub fn composer(ui: &mut Ui, r: Rect, m: &Composer, focused: bool) -> Choice {
    scope(ui, r, focused, |ui| {
        let t = *ui.theme;
        let font = ui.font;
        ui.p.fill(r, t.paper);
        let comp = Rect::new(r.x + 2, r.y + 1, (r.w - 4).max(0), (r.h - 1).max(0));
        ui.p.fill(Rect::new(comp.x, comp.y, comp.w, 1), t.frame);
        if focused {
            key_mark(ui, r);
        }
        let mut chosen = m.chosen.min(m.options.len().saturating_sub(1));
        let mut out = Choice::None;
        let hint_y = if m.options.is_empty() {
            comp.y + 4
        } else {
            for n in ui.nav {
                match n {
                    Nav::Left if chosen > 0 => {
                        chosen -= 1;
                        out = Choice::Option(chosen);
                    }
                    Nav::Right if chosen + 1 < m.options.len() => {
                        chosen += 1;
                        out = Choice::Option(chosen);
                    }
                    _ => {}
                }
            }
            let rows = composer_rows(font, &m.options, comp.w - 6);
            for (ri, row) in rows.iter().enumerate() {
                let mut x = comp.x + 3;
                for (i, label, w) in row {
                    let on = *i == chosen;
                    let b = Rect::new(x, comp.y + 3 + ri as i32 * CHIP_ROW, *w, 14);
                    if ui.clicked(b) {
                        out = Choice::Option(*i);
                    }
                    ui.p.fill(b, t.frame);
                    ui.p.fill(b.inset(1), if on { t.accent } else if ui.hovered(b) { t.frame_light } else { t.paper_dark });
                    font.draw_as(ui.p, b.x + 6, b.y + 3, label, if on { t.on_accent } else { t.ink }, Role::text(on));
                    x += w + 3;
                }
            }
            comp.y + 3 + rows.len() as i32 * CHIP_ROW
        };
        if !m.hint.is_empty() && hint_y + 8 <= r.y + r.h {
            let h = fit(font, &m.hint, (comp.w - 8).max(0));
            ui.label(comp.x + 4, hint_y, &h, t.faint);
        }
        out
    })
}
