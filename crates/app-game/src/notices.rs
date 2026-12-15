//! The notice board read close: four sections as tabs (news and rumours, jobs, requests,
//! market), switched by Left and Right or a click on a tab; in each, the papers the board
//! shows. It is drawn as its own screen over the world (`board_screen.rs`, `windows.rs`).

use crate::game::Game;
use town::Section;

/// The section open on the board's screen.
pub fn section(g: &Game) -> Section {
    Section::ALL[g.board_tab.min(Section::ALL.len() - 1)]
}

/// The label of a section's tab, with how many papers it holds.
pub(crate) fn tab_label(g: &Game, s: Section) -> String {
    let n = g.board.notes.iter().filter(|n| n.section == s).count();
    format!("{} ({n})", crate::board_screen::tab_title(s, false))
}

impl Game {
    /// The board index of the paper under the cursor of the open section.
    pub fn board_cursor(&self) -> Option<usize> {
        let shown = self.board.shown(section(self));
        self.reading.and_then(|c| shown.get(c).copied())
    }

    /// Opens a section of the board, its cursor on the first paper and no paper open.
    pub fn open_tab(&mut self, tab: usize) {
        self.board_tab = tab % Section::ALL.len();
        self.reading = Some(0);
        self.board_view.paper = None;
    }
}

/// The keys of the board's screen, as (key, word): the words under its papers and the key
/// strip (`hints::strip_pairs`) both come from here.
pub(crate) const KEYS: &[(&str, &str)] = &[("Arrows", "choose"), ("E", "read"), ("J", "note"), ("T", "accept"), ("Esc", "close")];

