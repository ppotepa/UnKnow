//! One poll's worth of window events, applied to the game: the part of the frame loop that decides what a key, a
//! letter or a pasted text does. It is a function of its own so that the order and the poll boundaries of the events can
//! be tested without a window.

use platform::{InputEvent, Key};

use crate::game::Game;
use crate::side;

/// The letter of the press of T that opened the typed line, until the character that came with it has been seen. The
/// window sends the press first and then the character of the same key, in the same poll or the next; that character
/// is not typed. Nothing else is: not a press of another key, not a different character, not a second character.
pub(crate) type Opening = Option<char>;

/// What the loop has to do with the window after a batch, in the order it should: the batch itself touches only the game.
#[derive(Default, Debug, PartialEq, Eq)]
pub(crate) struct Effects {
    /// F11 was pressed this many times.
    pub fullscreen: u32,
    /// The palette key was pressed this many times.
    pub palette: u32,
    /// The player asked to close the game; the events after it were not applied.
    pub quit: bool,
}

/// Whether `c` is the character of the key that opened the line, which `opening` remembers; it is used up either way.
fn is_opening(opening: &mut Opening, c: char) -> bool {
    opening.take().is_some_and(|letter| letter.to_lowercase().eq(c.to_lowercase()))
}

/// Applies the events of one poll in order.
pub(crate) fn apply_batch(game: &mut Game, opening: &mut Opening, events: &[InputEvent]) -> Effects {
    let mut fx = Effects::default();
    for event in events {
        match event {
            InputEvent::Quit => {
                fx.quit = true;
                return fx;
            }
            InputEvent::ToggleFullscreen => fx.fullscreen += 1,
            InputEvent::Press(Key::Dev1) => fx.palette += 1,
            // Shift is held to run. While the line has the keys it changes nothing: Enter says.
            InputEvent::Press(Key::Run) | InputEvent::Release(Key::Run) if game.typing() => {}
            InputEvent::Press(Key::Run) => game.set_running(true),
            InputEvent::Release(Key::Run) => game.set_running(false),
            // While the free line has the keys, Z and X are letters: the window says which presses came
            // from the letter (`PressLetter`), where Enter and Esc are `Press` and always keys. A press of a
            // key leaves the memory of the opening T alone: its character may still be on its way.
            InputEvent::Press(key) => {
                side::say::press(game, *key, false);
            }
            InputEvent::PressLetter(key, letter) => {
                if side::say::press(game, *key, true) {
                    *opening = Some(*letter);
                }
            }
            InputEvent::Release(key) => game.key(*key, false),
            InputEvent::Char(c) if is_opening(opening, *c) => {}
            InputEvent::Char('+' | '=') if !game.typing() => game.zoom_by(1),
            InputEvent::Char('-' | '_') if !game.typing() => game.zoom_by(-1),
            InputEvent::Char(c) if !game.typing() && game.developer_key(*c) => {}
            InputEvent::Char(c) => game.typed(*c),
            InputEvent::Paste(text) => game.pasted(text),
        }
    }
    fx
}
