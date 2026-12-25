//! The palette setting of a session: the light of the game's hour, or one chosen by hand.

use crate::game::Game;
use crate::view;
use platform::Frame;
use present::palette::{apply, PALETTES};

/// The palette setting that follows the hour of the game.
pub(crate) const AUTO: usize = usize::MAX;

/// Paints the frame's palette for a setting: the light of the game's minute when the setting
/// follows the time (it changes at every minute), else the palette chosen by hand.
pub(crate) fn paint_palette(setting: usize, game: &Game, frame: &mut Frame) {
    if setting == AUTO {
        apply(&sky_palette(game), frame);
    } else {
        apply(&PALETTES[setting], frame);
    }
}

/// The colours of this minute under this sky, season and moon (decisions 341 and 345).
pub(crate) fn sky_palette(game: &Game) -> present::palette::Palette {
    let now = game.sim.now();
    let (sky, season) = view::sky_of(game);
    present::palette::light_with(now.hour() * 60 + now.minute(), now.moon(), sky, season)
}

/// The next setting when the palette key is pressed: each palette in turn, then back to the hour.
pub(crate) fn next_setting(setting: usize) -> usize {
    match setting {
        AUTO => 0,
        n if n + 1 >= PALETTES.len() => AUTO,
        n => n + 1,
    }
}
