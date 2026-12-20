//! The card of one person for the book of contacts: draw only, no data source.

use super::*;

/// What a person card shows. A fact the player does not have is `None` and is drawn as "unknown".
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PersonCardModel {
    pub name: String,
    pub role: String,
    /// Where they are usually found.
    pub usually_at: Option<String>,
    /// When they work or keep shop.
    pub hours: Option<String>,
    /// The last time the two met, in words.
    pub last_met: Option<String>,
    /// What the player knows of them: each claim with where it was learned ("told by Kan", "read on the board").
    pub knows: Vec<(String, String)>,
}

/// One line of the card: its text and whether it is a heading.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CardLine {
    pub text: String,
    pub heading: bool,
}

/// Every line of the card at width `w`, wrapped, before it is cut to the rectangle: the name, the role, three labelled facts
/// ("unknown" for a missing one), then what is known, each claim with its source in brackets.
pub fn person_card_lines(font: &Font, w: i32, m: &PersonCardModel) -> Vec<CardLine> {
    let mut out = Vec::new();
    let mut push = |text: String, heading: bool| out.push(CardLine { text, heading });
    push(fit(font, &m.name, w), true);
    if !m.role.is_empty() {
        push(fit(font, &m.role, w), false);
    }
    for (label, value) in [("Usually at", &m.usually_at), ("Hours", &m.hours), ("Last met", &m.last_met)] {
        let line = format!("{label}: {}", value.as_deref().unwrap_or("unknown"));
        push(fit(font, &line, w), false);
    }
    push("What you know:".to_string(), true);
    if m.knows.is_empty() {
        push("nothing yet".to_string(), false);
    }
    for (claim, source) in &m.knows {
        let text = if source.is_empty() { claim.clone() } else { format!("{claim} ({source})") };
        for l in font.wrap_as(&text, (w - 6).max(1), Role::Body) {
            push(format!("- {l}"), false);
        }
    }
    out
}

/// Draws the card in `r`: whole lines only, and `+N more` for the lines left out. Returns how many lines were left out.
pub fn person_card(ui: &mut Ui, r: Rect, m: &PersonCardModel) -> usize {
    scope(ui, r, false, |ui| {
        let t = *ui.theme;
        let font = ui.font;
        let c = ui.panel(r, None);
        let lines = person_card_lines(font, c.w, m);
        let rows = (c.h / font.line).max(0) as usize;
        let (shown, hidden) = if lines.len() <= rows { (lines.len(), 0) } else { (rows.saturating_sub(1), lines.len() - rows.saturating_sub(1)) };
        for (i, l) in lines.iter().take(shown).enumerate() {
            let (ink, role) = if l.heading { (t.ink, Role::Heading) } else { (if l.text.ends_with("unknown") { t.faint } else { t.ink }, Role::Body) };
            font.draw_as(ui.p, c.x, c.y + i as i32 * font.line, &l.text, ink, role);
        }
        if hidden > 0 && rows > 0 {
            font.draw_as(ui.p, c.x, c.y + shown as i32 * font.line, &format!("+{hidden} more"), t.faint, Role::Body);
        }
        hidden
    })
}
