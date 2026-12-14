//! The notice board read close: four sections as tabs (news, work, requests,
//! goods), switched by Left and Right or a click on a tab; in each, the
//! entries the board shows. It is drawn as a window over the world (`windows.rs`).

use crate::game::Game;
use platform::Key;
use town::Section;

/// The section open on the board's window.
pub fn section(g: &Game) -> Section {
    Section::ALL[g.board_tab.min(Section::ALL.len() - 1)]
}

/// The label of a section's tab, with how many entries it holds.
pub(crate) fn tab_label(g: &Game, s: Section) -> String {
    let n = g.board.notes.iter().filter(|n| n.section == s).count();
    format!("{} ({n})", s.title())
}

impl Game {
    /// The board index of the entry under the cursor of the open section.
    pub fn board_cursor(&self) -> Option<usize> {
        let shown = self.board.shown(section(self));
        self.reading.and_then(|c| shown.get(c).copied())
    }

    /// Opens a section of the board, its cursor on the first entry.
    pub fn open_tab(&mut self, tab: usize) {
        self.board_tab = tab % Section::ALL.len();
        self.reading = Some(0);
    }

    /// A key while the board is open: Left and Right switch sections, Up and
    /// Down move in one, E or Enter reads, Esc closes.
    pub fn board_key(&mut self, key: Key) {
        let Some(cursor) = self.reading else { return };
        let n = self.board.shown(section(self)).len().max(1);
        let tabs = Section::ALL.len();
        match key {
            Key::Left => self.open_tab(self.board_tab + tabs - 1),
            Key::Right => self.open_tab(self.board_tab + 1),
            Key::Up => self.reading = Some((cursor + n - 1) % n),
            Key::Down => self.reading = Some((cursor + 1) % n),
            Key::Confirm => {
                if let Some(i) = self.board_cursor() {
                    self.read_note(i);
                }
            }
            Key::Cancel | Key::Menu => self.reading = None,
            _ => {}
        }
    }
}

/// The keys of the board's window, as (key, word): the words under its entries and the
/// key strip (`hints::strip_pairs`) both come from here.
pub(crate) const KEYS: &[(&str, &str)] = &[("Arrows", "choose"), ("E", "read"), ("Esc", "close")];

/// What the entry under the cursor lets the player do once read; empty before.
pub(crate) fn read_hint(g: &Game) -> &'static str {
    let read = g.board_cursor().and_then(|i| g.board.notes.get(i)).filter(|n| n.read && n.claim.is_some());
    match read {
        Some(n) if n.section == Section::Requests => "You have read this. Find whoever posted or backs it to take it up.",
        Some(_) => "You have read this; you can speak of it now.",
        None => "",
    }
}