//! The card of one notice or offer: who posted it, what it asks, what it pays, and what the player may do.

use super::*;
use crate::IconId;

/// What an offer card shows, all in words already. The portrait is drawn by the caller.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OfferCardModel {
    pub title: String,
    pub who: String,
    pub role: String,
    pub place: String,
    pub when: String,
    /// The words of the paper; two lines are shown.
    pub text: String,
    /// Coins promised; 0 shows no coin.
    pub reward: u32,
    /// What is asked to be brought: the icon of each item and how many.
    pub wants: Vec<(IconId, u16)>,
    pub status_word: String,
    /// Not yet read: marked with an accent square.
    pub new: bool,
    /// The author is known only from the paper: the portrait gets the "as posted" frame.
    pub posted: bool,
    /// The labels of the buttons, left to right.
    pub actions: Vec<String>,
}

/// What the pointer did to the card in one frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OfferHit {
    /// The button clicked, by its index in `actions`.
    pub action: Option<usize>,
    /// The portrait or the name was clicked.
    pub find_author: bool,
    /// The body of the card was clicked.
    pub details: bool,
}

/// Where everything of a card goes, and the text cut to fit. Drawing and hit-testing both read it, so they cannot drift.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OfferLayout {
    pub portrait: Rect,
    pub who: Rect,
    pub who_text: String,
    pub role: Rect,
    pub role_text: String,
    pub status: Rect,
    pub status_text: String,
    pub new_mark: Option<Rect>,
    pub title: Option<Rect>,
    pub title_text: String,
    pub text_rect: Rect,
    pub text: Vec<String>,
    pub meta: Option<(Rect, String)>,
    /// The 8 pixel icon of each ask, and the "x3" after it when more than one.
    pub wants: Vec<(Rect, IconId, String)>,
    pub reward: Option<Rect>,
    pub actions: Vec<(Rect, String)>,
    /// What a click on the card itself (not a button, not the author) opens.
    pub body: Rect,
}

/// The height of the portrait row.
const HEAD: i32 = 26;
/// The height of a button.
const BUTTON: i32 = 13;
const PAD: i32 = 4;

/// Cuts a text to `w` pixels in a role, ending in `..` when cut.
fn fit_as(font: &Font, s: &str, w: i32, role: Role) -> String {
    if font.measure_as(s, role) <= w {
        return s.to_string();
    }
    let mut out = s.to_string();
    while out.pop().is_some() {
        let t = format!("{}..", out.trim_end());
        if font.measure_as(&t, role) <= w {
            return t;
        }
    }
    String::new()
}

/// Places every part of a card in `r`. Whatever does not fit is left out, whole; nothing is placed outside `r`.
pub fn offer_card_layout(font: &Font, r: Rect, m: &OfferCardModel) -> OfferLayout {
    let inner = r.inset(PAD);
    let right = inner.x + inner.w;
    let bottom = inner.y + inner.h;
    let portrait = Rect::new(inner.x, inner.y, 24.min(inner.w), 24.min(inner.h));
    let head_x = if portrait.w > 0 { portrait.x + portrait.w + PAD } else { inner.x };
    // Top right: the "new" square, then the status word.
    let mut edge = right;
    let new_mark = (m.new && inner.w >= 12).then(|| {
        edge -= 8;
        Rect::new(edge + 3, inner.y + 1, 5, 5)
    });
    let status_text = fit_as(font, &m.status_word, ((edge - head_x) / 2).max(0), Role::Body);
    let sw = font.measure_as(&status_text, Role::Body);
    let status = Rect::new(edge - sw, inner.y, sw, 8.min(inner.h));
    let who_room = (status.x - PAD - head_x).max(0);
    let who_text = fit_as(font, &m.who, who_room, Role::Heading);
    let who = Rect::new(head_x, inner.y, who_room.min(font.measure_as(&who_text, Role::Heading)), 9.min(inner.h));
    let role_text = fit_as(font, &m.role, (right - head_x).max(0), Role::Body);
    let role = Rect::new(head_x, inner.y + 10, font.measure_as(&role_text, Role::Body).min((right - head_x).max(0)), 8.min((inner.h - 10).max(0)));

    let act_top = if m.actions.is_empty() { bottom + 2 } else { (bottom - BUTTON).max(inner.y) };
    let limit = if m.actions.is_empty() { bottom } else { act_top - 2 };
    let top = inner.y + HEAD;
    let mut y = top;

    let mut title = None;
    let mut title_text = String::new();
    if !m.title.is_empty() && y + 10 <= limit {
        title_text = fit_as(font, &m.title, inner.w, Role::Heading);
        title = Some(Rect::new(inner.x, y, inner.w, 10));
        y += 11;
    }
    let rows = ((limit - y) / font.line).clamp(0, 2) as usize;
    let text = if rows == 0 { Vec::new() } else { limit_lines(font, font.wrap_as(&m.text, inner.w, Role::Body), rows, inner.w) };
    let text_rect = Rect::new(inner.x, y, inner.w, text.len() as i32 * font.line);
    y += text.len() as i32 * font.line + if text.is_empty() { 0 } else { 1 };

    let meta_text = [m.place.as_str(), m.when.as_str()].iter().filter(|s| !s.is_empty()).cloned().collect::<Vec<_>>().join(" - ");
    let meta = (!meta_text.is_empty() && y + 10 <= limit).then(|| {
        let r = Rect::new(inner.x, y, inner.w, 10);
        y += 11;
        (r, fit_as(font, &meta_text, inner.w, Role::Body))
    });

    let mut wants = Vec::new();
    let mut reward = None;
    if (!m.wants.is_empty() || m.reward > 0) && y + 9 <= limit {
        let mut wants_right = right;
        if m.reward > 0 {
            let mw = money_width(font, m.reward).min(inner.w);
            reward = Some(Rect::new(right - mw, y, mw, 8));
            wants_right = right - mw - PAD;
        }
        let mut x = inner.x;
        for (icon, n) in &m.wants {
            let label = if *n > 1 { format!("x{n}") } else { String::new() };
            let w = 8 + if label.is_empty() { 0 } else { 2 + font.measure_as(&label, Role::Body) };
            if x + w > wants_right {
                break;
            }
            wants.push((Rect::new(x, y, 8, 8), *icon, label));
            x += w + PAD;
        }
        y += 10;
    }
    let _ = y;

    let n = m.actions.len() as i32;
    let mut actions = Vec::new();
    if n > 0 {
        let gap = 3;
        let heights = BUTTON.min(bottom - act_top).max(0);
        let natural: Vec<i32> = m.actions.iter().map(|a| font.measure_as(a, Role::Body) + 10).collect();
        let total = natural.iter().sum::<i32>() + gap * (n - 1);
        let widths: Vec<i32> = if total <= inner.w { natural } else { vec![((inner.w - gap * (n - 1)) / n).max(0); n as usize] };
        let mut x = inner.x;
        for (label, w) in m.actions.iter().zip(widths) {
            actions.push((Rect::new(x, act_top, w, heights), fit_as(font, label, (w - 8).max(0), Role::Body)));
            x += w + gap;
        }
    }
    let body = Rect::new(inner.x, top, inner.w, (limit - top).max(0));
    OfferLayout { portrait, who, who_text, role, role_text, status, status_text, new_mark, title, title_text, text_rect, text, meta, wants, reward, actions, body }
}

/// The height a card needs to show everything of `m` (the text at two lines): the header, the title, two lines, the place, the asks and the buttons.
pub fn offer_card_height(m: &OfferCardModel) -> i32 {
    let meta = !(m.place.is_empty() && m.when.is_empty());
    let asks = !m.wants.is_empty() || m.reward > 0;
    PAD * 2 + HEAD + 11 + 20 + 1 + if meta { 11 } else { 0 } + if asks { 10 } else { 0 } + if m.actions.is_empty() { 0 } else { BUTTON + 2 }
}

/// Draws a notice card in `r` and says what the player did to it. `portrait` draws the author's picture in the rectangle it is
/// given (the card frames it: a plain frame for someone met, a dotted one for a name known only from the paper).
pub fn offer_card(ui: &mut Ui, r: Rect, m: &OfferCardModel, portrait: &mut dyn FnMut(&mut Ui, Rect)) -> OfferHit {
    let lay = offer_card_layout(ui.font, r, m);
    let mut hit = OfferHit::default();
    for (i, (b, _)) in lay.actions.iter().enumerate() {
        if ui.clicked(*b) && hit.action.is_none() {
            hit.action = Some(i);
        }
    }
    if hit.action.is_none() {
        if ui.clicked(lay.portrait) || ui.clicked(lay.who) {
            hit.find_author = true;
        } else if ui.clicked(lay.body) {
            hit.details = true;
        }
    }
    scope(ui, r, false, |ui| {
        let t = *ui.theme;
        let font = ui.font;
        ui.panel(r, None);
        if lay.portrait.w > 0 {
            ui.well(lay.portrait);
            portrait(ui, lay.portrait.inset(1));
            if m.posted {
                ui.p.outline(lay.portrait, t.faint);
                ui.p.dither(lay.portrait.inset(1), t.frame_light);
            } else {
                ui.p.outline(lay.portrait, t.ink);
            }
        }
        font.draw_as(ui.p, lay.who.x, lay.who.y, &lay.who_text, if ui.hovered(lay.who) { t.accent } else { t.ink }, Role::Heading);
        font.draw_as(ui.p, lay.role.x, lay.role.y, &lay.role_text, t.faint, Role::Body);
        font.draw_as(ui.p, lay.status.x, lay.status.y, &lay.status_text, t.faint, Role::Body);
        if let Some(n) = lay.new_mark {
            ui.p.fill(n, t.accent);
        }
        if let Some(tr) = lay.title {
            font.draw_as(ui.p, tr.x, tr.y, &lay.title_text, t.ink, Role::Heading);
        }
        for (i, line) in lay.text.iter().enumerate() {
            font.draw_as(ui.p, lay.text_rect.x, lay.text_rect.y + i as i32 * font.line, line, t.ink, Role::Body);
        }
        if let Some((mr, text)) = &lay.meta {
            font.draw_as(ui.p, mr.x, mr.y, text, t.faint, Role::Body);
        }
        for (ir, icon, label) in &lay.wants {
            crate::draw(ui.p, *icon, ir.x, ir.y, 8, 1, t.ink, t.accent);
            font.draw_as(ui.p, ir.x + 10, ir.y, label, t.ink, Role::Body);
        }
        if let Some(rr) = lay.reward {
            crate::draw_money(ui.p, font, rr.x, rr.y, m.reward, t.ink);
        }
        for (b, label) in &lay.actions {
            ui.button(*b, label);
        }
    });
    hit
}
