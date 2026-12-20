//! A row with a label on the left and an amount of coins on the right.

use super::*;

/// How an amount is inked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AmountTone {
    /// The theme's ink.
    Plain,
    /// Something to notice: more than can be paid.
    Warning,
    /// A quiet figure, such as a price that does not apply.
    Faint,
}

/// The warning ink: the roof red of the palette, the one colour the theme has no role for.
pub const WARN_INK: u8 = present::palette::ROOF;

/// The ink of a tone in a theme.
pub fn tone_ink(t: &Theme, tone: AmountTone) -> u8 {
    match tone {
        AmountTone::Plain => t.ink,
        AmountTone::Warning => WARN_INK,
        AmountTone::Faint => t.faint,
    }
}

/// The width `draw_money` takes for an amount: the coin, its gap and the digits.
pub fn money_width(font: &Font, coins: u32) -> i32 {
    10 + font.measure_as(&coins.to_string(), Role::Body)
}

/// A labelled amount: the label left (cut with `..` when it would run into the amount), the coin and the number
/// right-aligned, both in the tone's ink. Returns the rectangle the amount took, for a hover or a hit.
pub fn currency_row(ui: &mut Ui, r: Rect, label: &str, coins: u32, tone: AmountTone) -> Rect {
    scope(ui, r, false, |ui| {
        let t = *ui.theme;
        let font = ui.font;
        let ink = tone_ink(&t, tone);
        let mw = money_width(font, coins).min(r.w);
        let money = Rect::new(r.x + r.w - mw, r.y, mw, 8.min(r.h).max(0));
        let room = (r.w - mw - 4).max(0);
        let text = fit(font, label, room);
        ui.label(r.x, r.y, &text, if tone == AmountTone::Faint { t.faint } else { t.ink });
        crate::draw_money(ui.p, font, money.x, money.y, coins, ink);
        money
    })
}
