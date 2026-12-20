//! The chat: the thread list and the lines of a thread.

use super::*;

// ---------------------------------------------------------------- chat

/// The row of threads, one line, a dot on those with something new. The open one is
/// always shown whole; the row marks with `<` and `>` that others lie beyond it.
pub fn threads(ui: &mut Ui, r: Rect, chat: &Chat, focused: bool) -> Choice {
    threads_pulsing(ui, r, chat, focused, &[])
}

/// `threads` that also marks the open chip with a ring when `pulses` holds `"chat"`.
pub fn threads_pulsing(ui: &mut Ui, r: Rect, chat: &Chat, focused: bool, pulses: &[&str]) -> Choice {
    scope(ui, r, focused, |ui| {
        let t = *ui.theme;
        let font = ui.font;
        ui.p.fill(r, t.paper);
        let list = chat.threads();
        let open = list.iter().position(|th| th.id == chat.opened().id).unwrap_or(0);
        let mut sel = open;
        for n in ui.nav {
            match n {
                Nav::Left => sel = sel.saturating_sub(1),
                Nav::Right => sel = (sel + 1).min(list.len().saturating_sub(1)),
                _ => {}
            }
        }
        let labels: Vec<String> = list.iter().map(|th| fit(font, &th.title, 60)).collect();
        let unread: Vec<bool> = list.iter().enumerate().map(|(i, th)| th.unread > 0 && i != sel).collect();
        let widths: Vec<i32> = labels.iter().zip(&unread).map(|(l, d)| font.measure(l, 1) + 12 + if *d { 6 } else { 0 } + 3).collect();
        let tr = Rect::new(r.x + 2, r.y + 1, (r.w - 4).max(0), (r.h - 1).max(0));
        let all: i32 = widths.iter().sum();
        let mut start = 0;
        if all > tr.w {
            start = sel;
            for s in 0..=sel {
                let left = if s > 0 { 8 } else { 0 };
                if widths[s..=sel].iter().sum::<i32>() + left + 8 <= tr.w {
                    start = s;
                    break;
                }
            }
        }
        let left = if start > 0 { 8 } else { 0 };
        let beyond = widths[start..].iter().sum::<i32>() + left > tr.w;
        let right = if beyond { 8 } else { 0 };
        let area = Rect::new(tr.x + left, tr.y, (tr.w - left - right).max(0), tr.h);
        if start > 0 {
            ui.label(tr.x, tr.y + 3, "<", t.faint);
        }
        if beyond {
            ui.label(tr.x + tr.w - 6, tr.y + 3, ">", t.faint);
        }
        let refs: Vec<&str> = labels[start..].iter().map(|s| s.as_str()).collect();
        let saved = ui.nav;
        ui.nav = &[];
        let mut local = sel - start;
        let clicked = ui.chips(area, &refs, &unread[start..], &mut local);
        ui.nav = saved;
        if pulses.contains(&"chat") && !list.is_empty() {
            // The chip of the open thread, where `chips` drew it.
            let mut x = area.x;
            for i in start..sel.max(start) {
                x += widths[i];
            }
            let w = widths[sel.max(start)] - 3;
            if x + w <= area.x + area.w {
                pulse_mark(ui, x + w - 6, area.y);
            }
        }
        if focused {
            key_mark(ui, r);
        }
        let chosen = if clicked { start + local } else { sel };
        if chosen != open { Choice::Thread(list[chosen].id) } else { Choice::None }
    })
}

pub(super) struct Ent {
    pub(super) mark: &'static str,
    pub(super) prefix: String,
    pub(super) pw: i32,
    pub(super) ls: Vec<String>,
    pub(super) faint: bool,
    pub(super) entry: Option<u32>,
}

pub(super) fn ent(font: &Font, l: &crate::chat::Line, inner_w: i32) -> Ent {
    let tw = (inner_w - 18).max(8);
    let said = matches!(l.source, Source::Said | Source::Told | Source::Overheard) && !l.speaker.is_empty();
    let prefix = if said { format!("{}:", fit(font, &l.speaker, tw / 2 - l.speaker.chars().count() as i32)) } else { String::new() };
    let pw = if said { bold_w(font, &prefix) + font.advance(' ', 1) } else { 0 };
    let mut ls = wrap2(font, &l.text, tw - pw, tw);
    if ls.is_empty() {
        ls.push(String::new());
    }
    Ent { mark: Chat::mark(l.source), prefix, pw, ls, faint: l.source == Source::Overheard, entry: l.entry }
}

/// The lines of the open thread: a mark for the source, the speaker in bold, wrapped
/// text hanging under the speaker, newest at the bottom, and a sign when older lines
/// lie above. A line that opens a journal entry returns `Choice::Entry`.
pub fn lines(ui: &mut Ui, r: Rect, chat: &Chat, focused: bool) -> Choice {
    scope(ui, r, focused, |ui| {
        let t = *ui.theme;
        let font = ui.font;
        let line = font.line;
        ui.p.fill(r, t.paper);
        let lr = Rect::new(r.x + 2, r.y, (r.w - 4).max(0), r.h);
        ui.well(lr);
        if focused {
            key_mark(ui, r);
        }
        let inner = lr.inset(3);
        let th = chat.opened();
        let skip = th.lines.len().saturating_sub(40);
        let mut ents: Vec<Ent> = th.lines[skip..].iter().map(|l| ent(font, l, inner.w)).collect();
        if ents.is_empty() {
            ui.label(inner.x + 1, inner.y + 1, "Nothing yet.", t.faint);
            return Choice::None;
        }
        let hs: Vec<i32> = ents.iter().map(|e| e.ls.len() as i32 * line + 3).collect();
        let from = |avail: i32| {
            let mut sum: i32 = hs.iter().sum();
            let mut first = 0;
            while first + 1 < hs.len() && sum > avail {
                sum -= hs[first];
                first += 1;
            }
            first
        };
        let mut first = from(inner.h);
        let mut top = inner.y;
        let mut room = inner.h;
        if first > 0 || skip > 0 {
            first = from(inner.h - 9);
            top += 9;
            room -= 9;
            up_mark(ui, inner.x + 4, inner.y + 3, t.faint);
            ui.label(inner.x + 10, inner.y + 1, "earlier", t.faint);
        }
        // The newest entry alone may be taller than the room: keep its last lines.
        let last = ents.len() - 1;
        let mut hs = hs;
        if first == last && hs[last] > room {
            let keep = ((room - 3) / line).max(1) as usize;
            let e = &mut ents[last];
            let cut = e.ls.len() - keep.min(e.ls.len());
            e.ls.drain(..cut);
            if cut > 0 {
                e.pw = 0;
                e.prefix.clear();
            }
            hs[last] = e.ls.len() as i32 * line + 3;
        }
        let shown: i32 = hs[first..].iter().sum();
        let mut y = top + (room - shown).max(0);
        let mut out = Choice::None;
        for i in first..ents.len() {
            let e = &ents[i];
            let row = Rect::new(inner.x, y, inner.w, hs[i]);
            if e.entry.is_some() && ui.hovered(row) {
                ui.p.dither(row, t.frame_light);
            }
            if let (Some(id), true) = (e.entry, ui.clicked(row)) {
                out = Choice::Entry(id);
            }
            ui.label(inner.x, y + 1, e.mark, t.faint);
            let ink = if e.faint { t.faint } else { t.ink };
            let x0 = inner.x + 18;
            for (k, l) in e.ls.iter().enumerate() {
                let ly = y + k as i32 * line + 1;
                if k == 0 && e.pw > 0 {
                    font.draw(ui.p, x0, ly, &e.prefix, t.ink, 1, true);
                    ui.label(x0 + e.pw, ly, l, ink);
                } else {
                    ui.label(x0, ly, l, ink);
                }
            }
            y += hs[i];
        }
        out
    })
}
