//! The notice board read close: four sections as tabs (news, work, requests,
//! goods), switched by Left and Right or a click on a tab; in each, the
//! entries the board shows, with the author's small portrait beside an entry
//! when the player knows the face, and the author's name otherwise.

use crate::game::Game;
use platform::{Key, SCREEN_H, SCREEN_W};
use present::canvas::Canvas;
use present::palette as pal;
use present::{sprite, ui};
use town::Section;

const W: i32 = SCREEN_W as i32;
const H: i32 = SCREEN_H as i32;
/// Where the list of entries starts and ends.
const TOP: i32 = 70;
const BOTTOM: i32 = H - 54;
/// Where an entry's words start, right of the author's column.
const TEXT_X: i32 = 76;
/// The width of an entry's words.
const TEXT_W: i32 = W - TEXT_X - 28;
/// The least height of an entry with an author, to fit the portrait.
const WITH_AUTHOR: i32 = 32;

/// A rectangle on the screen: x, y, width, height.
pub type Rect = (i32, i32, i32, i32);

/// One row of the open section: the entry's index on the board, its top and height.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Row {
    pub index: usize,
    pub y: i32,
    pub h: i32,
}

/// The section open on the board's screen.
pub fn section(g: &Game) -> Section {
    Section::ALL[g.board_tab.min(Section::ALL.len() - 1)]
}

/// The label of a section's tab, with how many entries it holds.
fn tab_label(g: &Game, s: Section) -> String {
    let n = g.board.notes.iter().filter(|n| n.section == s).count();
    format!("{} ({n})", s.title())
}

/// The rectangles of the four tabs.
pub fn tabs(g: &Game) -> [Rect; 4] {
    let mut x = 20;
    let mut out = [(0, 0, 0, 0); 4];
    for (i, s) in Section::ALL.iter().enumerate() {
        let w = tab_label(g, *s).len() as i32 * 8 + 16;
        out[i] = (x, 42, w, 20);
        x += w + 4;
    }
    out
}

/// The tab under a point, if any.
pub fn tab_at(g: &Game, x: i32, y: i32) -> Option<usize> {
    tabs(g).iter().position(|&(tx, ty, w, h)| x >= tx && x < tx + w && y >= ty && y < ty + h)
}

/// The words of an entry, wrapped.
fn cells(g: &Game, index: usize) -> Vec<String> {
    ui::wrap(&g.board.notes[index].text, TEXT_W)
}

/// The height of an entry's row.
fn height(g: &Game, index: usize) -> i32 {
    let text = cells(g, index).len() as i32 * 12 + 10;
    if g.board.notes[index].author.is_some() { text.max(WITH_AUTHOR) } else { text }
}

/// The rows of the open section that fit, starting late enough for the cursor's row to show.
pub fn rows(g: &Game) -> Vec<Row> {
    let shown = g.board.shown(section(g));
    let cursor = g.reading.unwrap_or(0).min(shown.len().saturating_sub(1));
    let mut first = 0;
    while first < cursor && (first..=cursor).map(|k| height(g, shown[k])).sum::<i32>() > BOTTOM - TOP {
        first += 1;
    }
    let mut out = Vec::new();
    let mut y = TOP;
    for &index in shown.iter().skip(first) {
        let h = height(g, index);
        if y + h > BOTTOM {
            break;
        }
        out.push(Row { index, y, h });
        y += h;
    }
    out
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
    /// Down move in one, Z reads, X closes.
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

    /// A click on the board's screen: a tab opens it; an entry is chosen and read.
    pub fn click_notices(&mut self, x: i32, y: i32) {
        if let Some(t) = tab_at(self, x, y) {
            self.open_tab(t);
            return;
        }
        let shown = self.board.shown(section(self));
        if let Some(row) = rows(self).into_iter().find(|r| y >= r.y - 3 && y < r.y + r.h) {
            self.reading = shown.iter().position(|&i| i == row.index);
            self.read_note(row.index);
        }
    }
}

/// The tab bar over the list.
fn tab_bar(c: &mut Canvas, g: &Game) {
    let open = g.board_tab;
    for (i, (x, y, w, h)) in tabs(g).into_iter().enumerate() {
        let on = i == open;
        c.fill(x, y, w, h, pal::INK);
        c.fill(x + 1, y + 1, w - 2, h - 2, if on { pal::ACCENT } else { pal::PAPER });
        c.text(x + 8, y + 6, &tab_label(g, Section::ALL[i]), if on { pal::PAPER } else { pal::INK }, 1);
    }
}

/// The author beside an entry: their small portrait when the player knows
/// the face, else their first name.
fn author(c: &mut Canvas, g: &Game, who: kernel::PersonId, y: i32, ink: u8) {
    let known_face = g.known.get(who).is_some_and(|a| a.face.is_some());
    if known_face {
        let person = g.sim.world().person(who);
        let f = crate::view::figure(person.look, sim::Facing::Down, crate::view::face(g.sim.tension(who).expression()), 0);
        c.fill(28, y - 2, 40, 28, pal::GRASS);
        c.outline(28, y - 2, 40, 28, pal::INK);
        sprite::person(c, 48, y + 24, 1, &f);
    } else {
        let name = &g.sim.world().person(who).name;
        c.text(26, y, name.split(' ').next().unwrap_or(name), ink, 1);
    }
}

/// The board read close.
pub fn screen(c: &mut Canvas, g: &Game) {
    c.clear(pal::SHADE);
    ui::panel(c, 8, 8, W - 16, H - 16);
    let title = format!("Notice board of {}", g.sim.world().name);
    c.text(24, 16, &title, pal::INK, 2);
    tab_bar(c, g);
    let cursor = g.board_cursor();
    let list = rows(g);
    if list.is_empty() {
        c.text(TEXT_X, TOP, "Nothing is posted here.", pal::INK, 1);
    }
    for row in &list {
        let on = Some(row.index) == cursor;
        if on {
            c.fill(20, row.y - 3, W - 40, row.h - 2, pal::ACCENT);
        }
        let ink = if on { pal::PAPER } else { pal::INK };
        let note = &g.board.notes[row.index];
        if let Some(a) = note.author {
            author(c, g, a, row.y, ink);
        }
        c.text(TEXT_X - 10, row.y, if note.read { "*" } else { "-" }, ink, 1);
        for (k, line) in cells(g, row.index).iter().enumerate() {
            c.text(TEXT_X, row.y + k as i32 * 12, line, ink, 1);
        }
    }
    let read = cursor.and_then(|i| g.board.notes.get(i)).filter(|n| n.read && n.claim.is_some());
    let hint = match read {
        Some(n) if n.section == Section::Requests => "You have read this. Find whoever posted or backs it to take it up.",
        Some(_) => "You have read this; you can speak of it now.",
        None => "",
    };
    c.text(24, H - 46, hint, pal::SHADE, 1);
    c.text(24, H - 30, "Left/Right section   Up/Down choose   Z read   X close", pal::SHADE, 1);
}
