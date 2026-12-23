//! The free line of the chat (packet T4/T5 of the living-world plan).
//!
//! With the living world on, the foot of the chat holds a line the player types free
//! English into (Unicode and emoji too) and sends into space with Enter. The line goes
//! through `Life::say` as a visitor standing where the player stands, so it is heard by
//! the rules of every other line: by distance, rooms and attention. The thread shows what
//! the player said, who turned to look and the replies that reached them, each speaker
//! worded as the character knows them (decision 37). Nothing typed is a command: the line
//! is perception only (rule W6).
//!
//! The chat unfolds while the player types (chat plan U6): the dock grows upward as an overlay
//! over the foot of the world and the side, to 35 % of the frame's height, with the stream
//! above and the input row at its foot (`side::mod` draws it; `screen::open_chat` places it).
//! T opens it, Enter sends and folds it back, Esc folds it back and drops the draft; nothing
//! unsent is speech. The world goes on while it is open and the player stands. The menu talk (`composer.rs`) is opened from the ring's offers (E, then
//! Talk), and it takes the keys from the line while a talk is open.
//!
//! Keys. In the box Left and Right move the cursor by one grapheme cluster, Home and End go to its start
//! and end, Backspace and Delete remove a cluster, Ctrl+V pastes the clipboard's text (the
//! adapter delivers it as `InputEvent::Paste`), Enter says the line, Shift+Enter calls it out.
//!
//! The text is stored exactly as typed. What the font cannot draw is drawn as the fallback
//! glyph [`FALLBACK`], one for each cluster, and stays unchanged in the text.

use town::item_words::ThingWords;
use crate::focus::Holder;
use crate::game::{Bubble, Game};
use crate::lines::{Source, Thread};
use crate::room::Furn;
use kernel::PersonId;
use pane::{Rect, Role, Ui};
use platform::Key;
use town::handle::{self, Stand};
use town::speech::{Delivery, Reach, Utter, Volume};
#[path = "slash.rs"]
pub(crate) mod slash;
use town::Ctx;
use world::things::{At, Kind, ThingId};
use world::Pos;

/// The most characters (code points) a line holds.
pub(crate) const MAX_CHARS: usize = 200;
/// What is drawn for a cluster of several characters, such as an emoji with a skin tone or a flag:
/// the font's box. A single character is drawn as typed (the font draws the box for one it lacks).
/// The text itself is kept as typed.
pub(crate) const FALLBACK: char = present::font::BOX;
/// Frames a reply's speech bubble stays up.
const BUBBLE_FRAMES: u64 = 210;

/// The channel a line is written with in the record when it was not a plain say: "whisper",
/// "whisper to NAME", "call" or "call to NAME"; `None` for a say. The stream reads it back
/// (`side::chat`) to mark whispers and calls.
pub(crate) fn channel(volume: Volume, to: Option<&str>) -> Option<String> {
    let word = match volume {
        Volume::Say => return None,
        Volume::Whisper => "whisper",
        Volume::Call => "call",
    };
    Some(match to {
        Some(n) => format!("{word} to {n}"),
        None => word.to_string(),
    })
}

mod editor;
pub(crate) use editor::{boundaries, shown, Editor};

// ---------------------------------------------------------------------------------------
// What the game keeps for the line.
// ---------------------------------------------------------------------------------------

/// The free line's state on `Game`. In no hash.
#[derive(Debug, Default)]
pub(crate) struct State {
    /// True when the line exists (the living world is on).
    pub(crate) on: bool,
    /// True while the player has given the line the keys (the composer's holder, no talk open).
    pub(crate) line: bool,
    /// Who the open box is addressed to (opened by Talk on a person); a plain line goes to them.
    pub(crate) to: Option<PersonId>,
    pub(crate) editor: Editor,
    /// Where the chat last placed the player's body.
    stand: Option<Stand>,
    /// The lines sent, oldest first, for Up and Down.
    pub(crate) history: Vec<String>,
    /// The line of `history` the box shows while Up and Down walk through them.
    browse: Option<usize>,
    /// Who the last line was meant to answer: the dots over their heads while a reply is due.
    pub(crate) waiting: Vec<PersonId>,
    /// Replies the town gave that the view holds back for the dots: speaker, words, frame they show
    /// (`living.rs`, in order of the frame).
    pub(crate) held: Vec<(PersonId, String, u64)>,
    /// The lines offered above the box, the one now in it, and whom and when they were made for.
    pub(crate) hints: Vec<String>,
    pub(crate) hint: Option<usize>,
    hints_for: Option<(PersonId, u64, usize)>,
    /// The names the last reply to the player spoke of.
    pub named: Vec<String>,
}

/// The most lines Up can go back through.
const HISTORY: usize = 12;

/// A press of a key, from the window's events. `letter` is true when the adapter says the press came from the letter of the
/// key (`InputEvent::PressLetter`: Z and X, which are also Confirm and Cancel, and T). While the free line has the keys the
/// letter is typed by the character that follows it, in this poll or the next, so the press is not a key; Enter and Esc
/// (`letter` false) are always keys. Returns whether the "t" that follows is the letter of the T that opened the box, to be
/// dropped: the box was not open before the press and is open now.
pub(crate) fn press(g: &mut Game, key: Key, letter: bool) -> bool {
    let was_typing = typing(g);
    if letter && was_typing {
        return false;
    }
    g.key(key, true);
    letter && key == Key::Talk && !was_typing && typing(g)
}

/// True while the free line has the keys.
pub(crate) fn typing(g: &Game) -> bool {
    g.say.on && g.say.line && g.focus.holder() == Holder::Composer && !super::composer::talking(g)
}

/// A key while the line has the keys: true when it was taken. Releases and every key the
/// line does not use are taken too, so that typing never walks or opens a page.
pub(crate) fn key(g: &mut Game, key: Key, down: bool) -> bool {
    if !typing(g) {
        return false;
    }
    if !down {
        return true;
    }
    match key {
        Key::Left => g.say.editor.left(),
        Key::Right => g.say.editor.right(),
        Key::Home => g.say.editor.home(),
        Key::End => g.say.editor.end(),
        Key::Backspace => {
            g.say.hint = None;
            g.say.editor.backspace()
        }
        Key::Delete => {
            g.say.hint = None;
            g.say.editor.delete()
        }
        Key::Up => g.recall(true),
        Key::Down => g.recall(false),
        // Enter sends and closes the box; a line that cannot go stays in it, open.
        Key::Confirm => g.send_line(),
        // Esc cancels: the draft is dropped and nothing is sent.
        Key::Cancel => {
            g.close_line();
            g.focus.press(Key::Cancel, false);
        }
        // Tab leaves the box for the book and keeps the draft: T opens the box on it again.
        Key::Menu => {
            g.say.line = false;
            g.say.to = None;
            g.say.browse = None;
            g.focus.give(Holder::Book);
        }
        _ => {}
    }
    true
}

mod chips;
mod living;
pub(crate) use chips::{chip_at, chips_height, draw_chips};

/// One frame of the chat: the player's place is kept up to date, a reply that is due is
/// let out (the town's own tick comes only once a minute), and what was said is heard.
pub(crate) fn pulse(g: &mut Game) {
    g.sync_known();
    if !g.say.on {
        return;
    }
    g.sync_stand();
    if g.life.chat().waiting() && !g.sim.now().0.is_multiple_of(60) {
        g.town_tick();
    }
    g.hear_chat();
    g.refresh_hints();
    // A keeper who has turned away closes the open trade window.
    if g.conv.as_ref().is_some_and(|c| c.trade && g.life.shuns(c.who, g.player, g.sim.now())) {
        g.conv = None;
    }
    // The dots of a reply last while one is due.
    if !g.say.waiting.is_empty() && !g.life.chat().reply_pending(g.player) && g.say.held.is_empty() {
        g.say.waiting.clear();
    }
}

// ---------------------------------------------------------------------------------------
// Examining a table.
// ---------------------------------------------------------------------------------------

/// The kind of thing a piece of furniture stands for in the town's things, if any.
fn kind_of(f: Furn) -> Option<Kind> {
    match f {
        Furn::Table => Some(Kind::Table),
        Furn::Counter => Some(Kind::Counter),
        Furn::Shelf => Some(Kind::Shelf),
        _ => None,
    }
}

/// What the character sees on the piece of furniture `f` at `at` of the room they are in,
/// worded as a sentence, or none when the living world is off or this is no table, counter
/// or shelf.
///
/// The room's furniture is drawn by code and the town's things are seeded apart from it, so
/// the n-th table drawn is matched with the n-th table of the place among the things (by
/// kind, in order). Only what `handle::visible` shows from where the player stands is listed,
/// as kinds and counts; who owns a thing is never said.
pub(crate) fn look_at(g: &Game, f: Furn, at: Pos) -> Option<String> {
    let kind = kind_of(f)?;
    let living = g.life.living()?;
    let room = g.room.as_ref()?;
    let things = &living.things;
    let same: Vec<Pos> = room.things.iter().filter(|t| t.0 == f).map(|t| t.1).collect();
    let nth = same.iter().position(|&p| p == at)?;
    let here: Vec<ThingId> = things
        .ids()
        .into_iter()
        .filter(|&id| things.get(id).is_some_and(|t| t.kind == kind && matches!(t.at, At::Room(p, _) if p == room.place)))
        .collect();
    let name = kind.name();
    if here.is_empty() {
        return Some(format!("You see no {name} here that matters."));
    }
    let surface = here[nth % here.len()];
    let stand = Stand { who: g.player, place: Some(room.place), tile: g.player_tile() };
    let seen = handle::visible(things, &stand, &[]);
    let mut counts: Vec<(Kind, u32)> = Vec::new();
    for (id, _) in seen {
        let Some(t) = things.get(id) else { continue };
        if t.at != At::On(surface) && t.at != At::In(surface) {
            continue;
        }
        match counts.iter_mut().find(|c| c.0 == t.kind) {
            Some(c) => c.1 += u32::from(t.qty),
            None => counts.push((t.kind, u32::from(t.qty))),
        }
    }
    counts.sort();
    if counts.is_empty() {
        return Some(format!("Nothing is on the {name}."));
    }
    let list: Vec<String> = counts.iter().map(|&(k, n)| if n > 1 { format!("{} x{n}", k.name()) } else { k.name().to_string() }).collect();
    Some(format!("On the {name}: {}.", list.join(", ")))
}

/// Examines the piece of furniture at `at` in the player's room: the sentence goes to the
/// notices and into the thread. True when it was a table, counter or shelf.
fn examine(g: &mut Game, at: Pos) -> bool {
    let Some(f) = g.room.as_ref().and_then(|r| r.thing(at)) else { return false };
    match look_at(g, f, at) {
        Some(text) => {
            g.say_toast(text);
            true
        }
        None => false,
    }
}

/// Every table, counter and shelf of the room within four tiles in front of the player (and
/// any within one tile), nearest first, examined together: the sentences go to the notices.
/// `ahead` is the step of the way the player faces. True when there was any.
/// Only the probe calls it.
#[cfg(feature = "probe")]
pub(crate) fn examine_ahead(g: &mut Game, ahead: (i32, i32)) -> bool {
    if !g.say.on {
        return false;
    }
    let here = g.player_tile();
    let Some(room) = g.room.as_ref() else { return false };
    let mut found: Vec<(Furn, Pos)> = room
        .things
        .iter()
        .filter(|t| kind_of(t.0).is_some())
        .filter(|t| {
            let (dx, dy) = (t.1.x - here.x, t.1.y - here.y);
            let steps = t.1.steps_to(here);
            steps <= 1 || (steps <= 4 && dx * ahead.0 + dy * ahead.1 > 0)
        })
        .map(|t| (t.0, t.1))
        .collect();
    found.sort_by_key(|&(_, p)| (p.steps_to(here), p.y, p.x));
    let mut said = Vec::new();
    for (f, at) in found {
        if let Some(text) = look_at(g, f, at) {
            said.push(text);
        }
    }
    if said.is_empty() {
        return false;
    }
    g.say_toast(said.join(" "));
    true
}

/// A left click at a frame pixel on a table, counter or shelf of the room. True when it
/// was one and was examined, wherever the player stands in the room.
pub(crate) fn click_furniture(g: &mut Game, x: i32, y: i32) -> bool {
    if !g.say.on || g.room.is_none() {
        return false;
    }
    let Some((wx, wy)) = g.to_world(x, y) else { return false };
    let at = Pos::new(wx.div_euclid(g.tile), wy.div_euclid(g.tile));
    examine(g, at)
}

// ---------------------------------------------------------------------------------------
// Drawing the line.
// ---------------------------------------------------------------------------------------

/// The height of the input row of the box to type in when the draft fills one row: one row of
/// text with a rule around it.
#[cfg(test)]
pub(crate) fn box_height(font: &pane::Font) -> i32 {
    box_height_rows(font, 1)
}

/// The height of the input row when the draft is drawn in `rows` rows.
pub(crate) fn box_height_rows(font: &pane::Font, rows: usize) -> i32 {
    rows.max(1) as i32 * font.line + 8
}

/// The most rows the draft is drawn in; a longer one scrolls to keep its cursor in view.
pub(crate) const DRAFT_ROWS: usize = 4;

/// The key hints of the box, the longest of the three that fits in `width` pixels (the
/// fullest, then "Enter say  Esc cancel", then "Esc cancel"). Empty when none fits.
pub(crate) fn keys_for(font: &pane::Font, width: i32) -> &'static str {
    ["Enter say  /c call  Esc cancel", "Enter say  Esc cancel", "Esc cancel"]
        .into_iter()
        .find(|k| font.measure_as(k, Role::Body) <= width)
        .unwrap_or("")
}

/// The longest name the head of the box shows; a longer one is cut to 16 characters and "..".
pub(crate) const HEAD_NAME: usize = 18;

/// The least share of the row's width the text box keeps, in percent (chat plan U6).
pub(crate) const BOX_PERCENT: i32 = 60;

/// A name as the head shows it: a name of at most `HEAD_NAME` characters whole, a longer one
/// cut with ".." at its end; a description loses its article and, when long, keeps its END
/// behind "..", as the stream's label does (`pane::widgets::short_speaker`), so that two
/// strangers of one build are told apart.
pub(crate) fn head_name(name: &str) -> String {
    if name.starts_with("a ") || name.starts_with("an ") {
        pane::widgets::short_speaker(name)
    } else if name.chars().count() <= HEAD_NAME {
        name.to_string()
    } else {
        format!("{}..", name.chars().take(HEAD_NAME - 2).collect::<String>())
    }
}

/// The head of the input row, which says who will hear the line: "To NAME:" for the person it is
/// addressed to, "Call:" for a call, else how many people stand in reach ("To nobody:",
/// "To 2 near:").
pub(crate) fn head_text(name: Option<&str>, call: bool, near: usize) -> String {
    match (name, call, near) {
        (Some(n), _, _) => format!("To {}:", head_name(n)),
        (None, true, _) => "Call:".to_string(),
        (None, false, 0) => "To nobody:".to_string(),
        (None, false, n) => format!("To {n} near:"),
    }
}

/// The full label above the input row, when the head cut the name: "To NAME:" in full, faint.
pub(crate) fn note_text(name: Option<&str>) -> Option<String> {
    name.filter(|n| head_name(n).contains("..")).map(|n| format!("To {n}:"))
}

/// Who the line in the box is for now: the person a plain line is addressed to by a name it
/// starts or ends with ("Mara, ..."), the one `/w` or `/to` names, else the person T opened the
/// box on. `None` for a line for no one in particular. The head, the focus card and the send
/// all read it, so what is shown is what happens.
pub(crate) fn addressee(g: &Game) -> Option<PersonId> {
    slash::addressee(g, g.say.editor.text(), g.say.to)
}

/// The name the box is addressed to, as the speech of the world knows it, if someone is in reach.
fn target_name(g: &Game) -> Option<String> {
    addressee(g).map(|p| g.known.short_label(g.sim.world(), p))
}

/// The head of the input row now.
fn head_of(g: &Game) -> String {
    let parsed = slash::parse(g.say.editor.text()).ok();
    let call = parsed.as_ref().is_some_and(|p| !p.plain && p.volume == Volume::Call) || g.running;
    // A whisper goes to the one it names and to nobody else.
    let alone = parsed.as_ref().is_some_and(|p| p.volume == Volume::Whisper);
    let near = if alone { 0 } else { slash::in_reach_count(g) };
    head_text(target_name(g).as_deref(), call, near)
}

/// The full label the box shows above its row, when the head had to cut the name (None otherwise).
pub(crate) fn note(g: &Game) -> Option<String> {
    note_text(target_name(g).as_deref())
}

/// The height of the faint line above the input row, when there is one.
pub(crate) fn note_height(font: &pane::Font) -> i32 {
    font.line + 4
}

/// The parts of the input row, solved for a row `r` wide: the box is at least `BOX_PERCENT` of it.
pub(crate) struct Row {
    /// The box to type in: a rule around the text.
    pub boxr: Rect,
    /// The key hints of the box (empty when they do not fit beside the box) and where they start.
    pub keys: &'static str,
    pub keys_x: i32,
    /// The count of characters, and where it starts.
    pub count_x: i32,
}

/// Solves the row `r` for a `head` at its left and a `count` at its right. The keys take what
/// is left beside the box, if the box keeps its share and `keys_allowed` (the note line above
/// the row holds them otherwise, `draw_note`).
pub(crate) fn row_layout(font: &pane::Font, r: Rect, head: &str, count: &str, keys_allowed: bool) -> Row {
    // The box starts at the same x for every head, as wide as the widest of them.
    let hw = font.measure_as(head, Role::Body).max(font.measure_as("Call:", Role::Body));
    let count_x = r.x + r.w - 6 - font.measure_as(count, Role::Body);
    let bx = r.x + 6 + hw + 6;
    let box_min = r.w * BOX_PERCENT / 100;
    let keys = if keys_allowed { keys_for(font, count_x - 12 - bx - box_min) } else { "" };
    let kw = if keys.is_empty() { 0 } else { font.measure_as(keys, Role::Body) + 6 };
    let boxr = Rect::new(bx, r.y + 2, (count_x - kw - 6 - bx).max(0), (r.h - 3).max(0));
    Row { boxr, keys, keys_x: count_x - kw, count_x }
}

/// The rows a draft is drawn in: ranges of glyph indices, each as wide as `width` allows,
/// broken after a space where there is one. Never empty; the ranges join end to start.
pub(crate) fn draft_rows(font: &pane::Font, glyphs: &[char], width: i32) -> Vec<(usize, usize)> {
    let mut rows = Vec::new();
    let (mut start, mut used, mut space) = (0, 0, None);
    let mut i = 0;
    while i < glyphs.len() {
        let a = font.advance_as(glyphs[i], Role::Body);
        if used + a > width && i > start {
            let end = space.filter(|&s| s > start).unwrap_or(i);
            rows.push((start, end));
            start = end;
            used = glyphs[start..i].iter().map(|&c| font.advance_as(c, Role::Body)).sum();
            space = None;
            continue;
        }
        used += a;
        i += 1;
        if glyphs[i - 1] == ' ' {
            space = Some(i);
        }
    }
    rows.push((start, glyphs.len()));
    rows
}

/// What the input row is made of for a row `w` wide: its head and count, where its parts go, and
/// the draft cut into rows with the ones shown.
pub(crate) struct Input {
    pub head: String,
    pub count: String,
    pub note: Option<String>,
    pub row: Row,
    pub glyphs: Vec<char>,
    pub rows: Vec<(usize, usize)>,
    /// The cursor as a glyph index.
    pub cursor: usize,
    /// The first row drawn, and how many are.
    pub first: usize,
    pub shown: usize,
}

impl Input {
    pub(crate) fn of(g: &Game, font: &pane::Font, w: i32) -> Input {
        let head = head_of(g);
        let n = g.say.editor.text().chars().count();
        let count = format!("{n}/{MAX_CHARS}");
        let note = note(g);
        let row = row_layout(font, Rect::new(0, 0, w, 0), &head, &count, note.is_none());
        let text = g.say.editor.text();
        let b = boundaries(text);
        let glyphs: Vec<char> = shown(text).chars().collect();
        let cursor = b.iter().position(|&o| o >= g.say.editor.cursor()).unwrap_or(glyphs.len()).min(glyphs.len());
        let rows = draft_rows(font, &glyphs, (row.boxr.w - 2 - 6).max(1));
        let at = rows.iter().rposition(|r| r.0 <= cursor).unwrap_or(0);
        let shown = rows.len().min(DRAFT_ROWS);
        let first = (at + 1).saturating_sub(shown).min(rows.len() - shown);
        Input { head, count, note, row, glyphs, rows, cursor, first, shown }
    }

    /// The height the input row and the note above it take.
    pub(crate) fn height(&self, font: &pane::Font) -> i32 {
        box_height_rows(font, self.shown) + self.note.as_ref().map_or(0, |_| note_height(font))
    }
}

/// The height of the input row with its note, for a draft that is typed now, in a box `w` wide.
pub(crate) fn input_height(g: &Game, font: &pane::Font, w: i32) -> i32 {
    Input::of(g, font, w).height(font)
}

/// Draws the box to type in, in `r`: who hears the line, the text with its cursor, wrapped to as
/// many rows as it needs, and how many characters are left. It is drawn only while the player
/// types (Enter says, Esc cancels).
pub(crate) fn draw(ui: &mut Ui, r: Rect, g: &Game, focused: bool) {
    let old = ui.p.set_clip(r);
    let t = *ui.theme;
    let font = ui.font;
    ui.p.fill(r, t.paper);
    ui.p.fill(Rect::new(r.x, r.y, r.w, 1), t.accent);
    let inp = Input::of(g, font, r.w);
    let row = Row { boxr: Rect::new(r.x + inp.row.boxr.x, r.y + 2, inp.row.boxr.w, (r.h - 3).max(0)), keys: inp.row.keys, keys_x: r.x + inp.row.keys_x, count_x: r.x + inp.row.count_x };
    let mid = r.y + 4;
    ui.label(r.x + 6, mid, &inp.head, t.faint);
    ui.label(row.count_x, mid, &inp.count, t.faint);
    ui.label(row.keys_x, mid, row.keys, t.faint);
    // The box: a rule around the text, wrapped, the rows kept that hold the cursor.
    let boxr = row.boxr;
    ui.p.fill(boxr, if focused { t.accent } else { t.frame });
    let inner = Rect::new(boxr.x + 1, boxr.y + 1, (boxr.w - 2).max(0), (boxr.h - 2).max(0));
    ui.p.fill(inner, t.paper);
    let inside = ui.p.set_clip(inner);
    let tx = inner.x + 3;
    let top = inner.y + (inner.h - inp.shown as i32 * font.line) / 2;
    for (k, &(a, b)) in inp.rows[inp.first..inp.first + inp.shown].iter().enumerate() {
        let text: String = inp.glyphs[a..b].iter().collect();
        font.draw_as(ui.p, tx, top + k as i32 * font.line, &text, t.ink, Role::Body);
    }
    if focused {
        let at = inp.rows.iter().rposition(|r| r.0 <= inp.cursor).unwrap_or(0).clamp(inp.first, inp.first + inp.shown - 1);
        let from = inp.rows[at].0;
        let cx = tx + inp.glyphs[from..inp.cursor.max(from)].iter().map(|&c| font.advance_as(c, Role::Body)).sum::<i32>();
        ui.p.fill(Rect::new(cx, top + (at - inp.first) as i32 * font.line - 1, 1, font.line + 1), t.accent);
    }
    ui.p.set_clip(inside);
    ui.p.set_clip(old);
}

/// Draws the faint line above the input row, in `r`: the full label of a name the head cut, and
/// the key hints of the box at its right end, the longest that fit beside the label.
pub(crate) fn draw_note(ui: &mut Ui, r: Rect, text: &str) {
    let old = ui.p.set_clip(r);
    let t = *ui.theme;
    let font = ui.font;
    ui.p.fill(r, t.paper);
    let mid = r.y + (r.h - font.line) / 2;
    let tw = font.measure_as(text, Role::Body);
    ui.label(r.x + 6, mid, text, t.faint);
    let keys = keys_for(font, r.w - 6 - tw - 12 - 6);
    ui.label(r.x + r.w - 6 - font.measure_as(keys, Role::Body), mid, keys, t.faint);
    ui.p.set_clip(old);
}

#[cfg(test)]
mod cursor_tests;
#[cfg(test)]
mod letter_tests;

#[cfg(test)]
mod tests;
