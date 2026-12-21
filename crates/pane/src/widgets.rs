//! The widgets of the side and of the world's overlay, one function each, named as in
//! `layout::DEFAULT`. Each draws only inside its rectangle (the painter is clipped to
//! it), measures text with the font, and says what the player chose.
//! `focused` tells a widget that it has the keys; no widget decides this for itself.

use crate::chat::{Chat, Source, ThreadId};
use crate::hints::Hints;
use crate::layout::{self, Placed};
use crate::model::{Book, Composer, Focus, ItemRow, Map, Portrait, Prompt, Status};
use crate::{icon, round_fill_sides, Font, IconId, Nav, Rect, Role, Theme, Ui, TITLE};
use present::palette as pal;

/// What the player chose in one frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    None,
    /// A tab of the book.
    Tab(usize),
    /// A thread of the chat.
    Thread(ThreadId),
    /// An action offered by the focus card or the prompt, by its index.
    Offer(usize),
    /// An option of the composer, by its index.
    Option(usize),
    /// A chat line that opens a journal entry.
    Entry(u32),
    /// The hint card was clicked away.
    Dismiss,
}

/// The tabs of the book, in order.
pub const BOOK_TABS: [&str; 7] = ["Self", "Things", "People", "Requests", "Journal", "Gear", "Map"];

/// The smallest size at which a widget still shows everything it must.
pub fn smallest(id: &str) -> Option<(i32, i32)> {
    Some(match id {
        "status" => (240, 24),
        "focus" => (160, 76),
        "book" => (150, 80),
        "threads" => (80, 14),
        "lines" => (120, 40),
        "composer" => (180, 38),
        "hint" => (120, 30),
        "prompt" => (60, 26),
        "keys" => (100, 16),
        _ => return None,
    })
}

/// Every widget's smallest size, in the form `layout::too_small` takes.
pub fn smallest_all() -> Vec<(&'static str, i32, i32)> {
    ["status", "focus", "book", "threads", "lines", "composer", "hint", "prompt", "keys"]
        .iter()
        .filter_map(|id| smallest(id).map(|(w, h)| (*id, w, h)))
        .collect()
}

/// The height of a window whose content is `rows` rows of `row_h` pixels each: the content
/// of `Desk::ui` is the window less its frame and its title bar, so a window of this height
/// holds the rows with no empty band under them.
pub fn window_height(rows: usize, row_h: i32) -> i32 {
    window_height_of(&vec![row_h; rows])
}

/// As `window_height`, for rows of different heights.
pub fn window_height_of(heights: &[i32]) -> i32 {
    heights.iter().sum::<i32>() + WINDOW_CHROME
}

/// What a window takes besides its content: two pixels of frame each side, the title bar and
/// three pixels of margin each side of the content (see `window_frame`).
pub const WINDOW_CHROME: i32 = TITLE + 10;

mod text;
mod status_focus;
mod book_view;
mod chat_view;
mod composer_view;
mod overlay;
mod item_slot;
mod currency;
mod offer_card;
mod person_card;
mod you_view;
mod mini_map;

pub use self::text::*;
pub use self::status_focus::*;
pub use self::book_view::*;
pub use self::chat_view::*;
pub use self::composer_view::*;
pub use self::overlay::*;
pub use self::item_slot::*;
pub use self::currency::*;
pub use self::offer_card::*;
pub use self::person_card::*;
pub use self::you_view::*;
pub use self::mini_map::*;

#[cfg(test)]
mod tests;
