//! The thread row and the lines of the chat.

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
        let widths: Vec<i32> = labels.iter().zip(&unread).map(|(l, d)| font.measure_as(l, Role::Body) + 12 + if *d { 6 } else { 0 } + 3).collect();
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
            let x = area.x + widths.iter().take(sel.max(start)).skip(start).sum::<i32>();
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

/// How a line of the chat is inked: the player's own words in the accent, what was overheard or
/// seen dimmed, a call in the dark frame tone and bold, the rest in ink.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Tone {
    Plain,
    Dim,
    You,
    Call,
}

impl Tone {
    pub(super) fn of(source: Source) -> Tone {
        match source {
            Source::Overheard | Source::Seen => Tone::Dim,
            Source::Said => Tone::You,
            Source::Called => Tone::Call,
            _ => Tone::Plain,
        }
    }

    pub(super) fn ink(self, t: &Theme) -> u8 {
        match self {
            Tone::Plain => t.ink,
            Tone::Dim => t.faint,
            Tone::You => t.accent,
            Tone::Call => t.frame,
        }
    }
}

/// Most characters of a speaker's label in the stream, the ".." included.
pub const LABEL_MOST: usize = 22;

/// A speaker's label as the stream writes it. A name stays whole. A description the character
/// has no name for loses its article ("a ", "an ") and, when it is longer than `LABEL_MOST`,
/// keeps its END, the words that tell one stranger from another ("keeper in orange"), behind
/// a ".." mark. Only a single word too long for that is cut inside. The record keeps the
/// full label.
pub fn short_speaker(full: &str) -> String {
    let Some(words) = full.strip_prefix("a ").or_else(|| full.strip_prefix("an ")) else {
        return full.to_string();
    };
    if words.chars().count() <= LABEL_MOST {
        return words.to_string();
    }
    let room = LABEL_MOST - 2;
    let mut tail = String::new();
    for w in words.rsplit(' ') {
        let next = if tail.is_empty() { w.to_string() } else { format!("{w} {tail}") };
        if next.chars().count() > room {
            break;
        }
        tail = next;
    }
    if tail.is_empty() {
        let n = words.chars().count();
        tail = words.chars().skip(n - room).collect();
    }
    format!("..{tail}")
}

/// The height the stream needs for every line of the thread `Here` (up to the most drawn at
/// once) in a box `w` wide, as `lines` draws them, with its frame. The caller caps it.
pub fn lines_height(font: &Font, chat: &Chat, w: i32) -> i32 {
    wrap_lines(font, chat, w).height(font)
}

/// The last lines of the thread `Here` wrapped for a box, so that the pass that measures them and
/// the pass that draws them (`lines_wrapped`) wrap them once. Good for the chat it was made from.
pub struct Wrapped {
    inner_w: i32,
    /// The index in the thread of the first of `ents`.
    from: usize,
    ents: Vec<Ent>,
}

impl Wrapped {
    /// What `lines_height` gives.
    pub fn height(&self, font: &Font) -> i32 {
        self.ents.iter().map(|e| e.ls.len() as i32 * font.line + 3).sum::<i32>() + 6
    }
}

/// Wraps the last lines of the thread `Here` (the open one if there is none) for a box `w` wide.
pub fn wrap_lines(font: &Font, chat: &Chat, w: i32) -> Wrapped {
    let inner_w = (w - 4 - 6).max(0);
    let th = chat.threads().iter().find(|t| t.id == crate::chat::ThreadId::Here).unwrap_or_else(|| chat.opened());
    let from = th.lines.len().saturating_sub(LINES_SHOWN);
    Wrapped { inner_w, from, ents: th.lines[from..].iter().map(|l| ent(font, l, inner_w)).collect() }
}

#[derive(Clone)]
pub(super) struct Ent {
    pub(super) mark: &'static str,
    pub(super) prefix: String,
    pub(super) pw: i32,
    pub(super) ls: Vec<String>,
    pub(super) tone: Tone,
    pub(super) entry: Option<u32>,
    pub(super) who: Option<u32>,
}

pub(super) fn ent(font: &Font, l: &crate::chat::Line, inner_w: i32) -> Ent {
    let tw = (inner_w - 18).max(8);
    let said = matches!(l.source, Source::Said | Source::Told | Source::Overheard | Source::Called) && !l.speaker.is_empty();
    let who = short_speaker(&l.speaker);
    let prefix = if said { format!("{}:", fit(font, &who, tw / 2 - who.chars().count() as i32)) } else { String::new() };
    let pw = if said { bold_w(font, &prefix) + font.advance_as(' ', Role::Body) } else { 0 };
    let mut ls = wrap2(font, &l.text, tw - pw, tw);
    if ls.is_empty() {
        ls.push(String::new());
    }
    Ent { mark: Chat::mark(l.source), prefix, pw, ls, tone: Tone::of(l.source), entry: l.entry, who: l.who }
}

/// The most lines of a thread drawn at once, counted back from the one at the bottom.
pub const LINES_SHOWN: usize = 40;

/// Moves `scroll` (lines counted from the newest, 0 showing the newest at the bottom) by
/// what the keys and the wheel say: Up and a wheel turned away from the player go to older
/// lines, Down and the other way to newer. It never goes below 0 and never past the first
/// line of the thread, which is `n - 1` lines from the end.
pub(super) fn scroll_lines(ui: &Ui, r: Rect, scroll: &mut i32, n: usize) {
    for nav in ui.nav {
        match nav {
            Nav::Up => *scroll += 1,
            Nav::Down => *scroll -= 1,
            _ => {}
        }
    }
    let wheel = ui.pointer.wheel;
    if wheel != 0 && ui.hovered(r) {
        *scroll += wheel.signum() * wheel.abs().min(3);
    }
    *scroll = (*scroll).clamp(0, (n as i32 - 1).max(0));
}

/// The lines of the open thread: a mark for the source, the speaker in bold, wrapped text
/// hanging under the speaker, and a sign when older lines lie above. A line that opens a
/// journal entry returns `Choice::Entry`. Overheard and seen lines are dimmed in the faint ink,
/// the player's own in the accent, calls in the dark frame tone and bold (see `Tone`); the marks
/// and the signs are drawn in the frame's dark colour.
///
/// `scroll` is how many lines the view is moved back from the newest (0 shows the newest at
/// the bottom). Up and Down move it while the widget has the keys, and so does the wheel while
/// the pointer is over the widget; it stays between 0 and the first line. The caller keeps it
/// and sets it to 0 when another thread opens. A sign at the foot says when newer lines lie below.
pub fn lines(ui: &mut Ui, r: Rect, chat: &Chat, focused: bool, scroll: &mut i32) -> Choice {
    lines_wrapped(ui, r, chat, focused, scroll, None)
}

/// `lines` that takes what `wrap_lines` already wrapped for this chat; lines it does not hold (and
/// all of them, when the widths differ or another thread than `Here` is open) are wrapped here.
pub fn lines_wrapped(ui: &mut Ui, r: Rect, chat: &Chat, focused: bool, scroll: &mut i32, wrapped: Option<&Wrapped>) -> Choice {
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
        scroll_lines(ui, r, scroll, th.lines.len());
        let end = th.lines.len() - (*scroll as usize).min(th.lines.len());
        let skip = end.saturating_sub(LINES_SHOWN);
        let wrapped = wrapped.filter(|w| w.inner_w == inner.w && th.id == crate::chat::ThreadId::Here);
        let kept = |i: usize| wrapped.and_then(|w| i.checked_sub(w.from).and_then(|k| w.ents.get(k))).cloned();
        let mut ents: Vec<Ent> = (skip..end).map(|i| kept(i).unwrap_or_else(|| ent(font, &th.lines[i], inner.w))).collect();
        if ents.is_empty() {
            ui.label(inner.x + 1, inner.y + 1, "Nothing yet.", t.frame);
            return Choice::None;
        }
        // One text line of 9 px is kept at the foot for "newer" while the view is moved back.
        let foot = if *scroll > 0 { 9 } else { 0 };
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
        let mut first = from(inner.h - foot);
        let mut top = inner.y;
        let mut room = inner.h - foot;
        if first > 0 || skip > 0 {
            first = from(inner.h - foot - 9);
            top += 9;
            room -= 9;
            up_mark(ui, inner.x + 4, inner.y + 3, t.frame);
            ui.label(inner.x + 10, inner.y + 1, "earlier", t.frame);
        }
        if foot > 0 {
            let fy = inner.y + inner.h - foot;
            for i in 0..3 {
                ui.p.fill(Rect::new(inner.x + 2 + i, fy + 3 + i, 5 - 2 * i, 1), t.frame);
            }
            ui.label(inner.x + 10, fy + 1, "newer", t.frame);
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
            ui.label(inner.x, y + 1, e.mark, t.frame);
            // The speaker's small portrait stands in the margin by the first row of the line.
            if let Some(p) = e.who.and_then(|w| chat.portrait(w)).filter(|p| p.w > 0) {
                ui.p.blit(inner.x + 3, y + 1, p.w, &p.px, p.clear);
            }
            let ink = e.tone.ink(&t);
            let bold = e.tone == Tone::Call;
            let x0 = inner.x + 18;
            for (k, l) in e.ls.iter().enumerate() {
                let ly = y + k as i32 * line + 1;
                if k == 0 && e.pw > 0 {
                    font.draw_as(ui.p, x0, ly, &e.prefix, ink, Role::Heading);
                    font.draw_as(ui.p, x0 + e.pw, ly, l, ink, Role::text(bold));
                } else {
                    font.draw_as(ui.p, x0, ly, l, ink, Role::text(bold));
                }
            }
            y += hs[i];
        }
        out
    })
}
