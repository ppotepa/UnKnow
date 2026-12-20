//! The composer of a talk, at the foot of the chat (packet SAY).
//!
//! An open talk leaves the world and the side in view: the chat has the person's (or the
//! group's) thread open, and the composer shows the rows of the talk's current stage as
//! chips with the cursor. Every key still goes to `Game::talk_key`, so the stages, the
//! cursor, Esc stepping back and what a committed line costs in game time are the talk's
//! own (`converse.rs`, `group_conversation.rs`); choosing costs nothing. This module draws
//! the stage, keeps the focus in step with the talk and gives the chat its keys while a
//! talk is open.

use town::item_words::ItemWords;
use crate::converse::{Stage, GROUPS};
use crate::focus::Holder;
use crate::game::Game;
use pane::layout::Placed;
use pane::model::Composer;
use pane::widgets::{self, CHIP_ROW};
use pane::{Font, Rect, Role, Ui};
use platform::Key;

/// The exchanges a talk allows, as the old talk screen counted them.
const EXCHANGES: u8 = 6;
/// The keys that work while the composer has them, as (key, word): the help under the
/// chips and the key strip (`hints::strip_pairs`) both come from here. W and S move the
/// cursor as the arrows do.
pub(crate) const KEYS: &[(&str, &str)] = &[("Arrows", "choose"), ("E", "say"), ("Esc", "back"), ("Tab", "chat")];
/// The keys while the chat has borrowed them during a talk.
pub(crate) const CHAT_KEYS: &[(&str, &str)] = &[("Arrows", "scroll"), ("Tab", "talk"), ("Esc", "back")];
/// The least height left to the chat's lines when the composer grows into them.
const LINES_LEAST: i32 = 24;
/// The least height of the composer laid over the side while a talk is open.
const COMPOSER_LEAST: i32 = 44;

/// True while the open talk is one the composer shows: a talk or a group talk whose keys
/// go to `talk_key`, not a trade or the terms of a request (those are windows over the
/// world, `windows.rs`) and not under the winter register or the board.
pub(crate) fn talking(g: &Game) -> bool {
    g.conv.is_some() && g.winter_cursor().is_none() && g.reading.is_none() && crate::windows::state(g).is_none()
}

/// True while the composer is on show.
fn shown(g: &Game) -> bool {
    talking(g)
}

/// Keeps who holds the keys in step with the talk: the composer takes them when a talk
/// opens in the side (the chat may borrow them), and gives them back to the world when
/// it closes. A thread picked by hand is forgotten once the chat no longer has the keys.
pub(crate) fn sync(g: &mut Game) {
    // A talk takes the keys from the free line; the line is the composer's holder only while
    // no talk is open and the player gave it the keys (`State::line`).
    if talking(g) {
        g.say.line = false;
    }
    match (talking(g), g.focus.holder()) {
        (true, Holder::Composer | Holder::Chat) => {}
        (true, _) => {
            g.focus.give(Holder::Composer);
        }
        (false, Holder::Composer) if g.say.line => {}
        (false, Holder::Composer) => {
            g.focus.give(Holder::World);
        }
        _ => {}
    }
    if g.focus.holder() != Holder::Chat {
        g.side.pick.set(None);
    }
}

/// A key while a talk is open in the side, before the talk sees it. True when it was
/// taken here: Tab moves the keys between the composer and the chat, and while the chat
/// has them its keys scroll, change thread and open a journal entry. Every other key goes
/// on to the talk as it always has, so a talk plays the same with either layout.
pub(crate) fn key(g: &mut Game, key: Key, down: bool) -> bool {
    sync(g);
    if !shown(g) || key == Key::Hints {
        return false;
    }
    match g.focus.holder() {
        Holder::Chat => {
            if down {
                match key {
                    Key::Up | Key::Down | Key::Left | Key::Right => super::chat_cursor(g, key),
                    Key::Confirm => super::chat_confirm(g),
                    Key::Cancel | Key::Menu => {
                        g.focus.give(Holder::Composer);
                    }
                    _ => {}
                }
            }
            true
        }
        _ if key == Key::Menu => {
            if down {
                g.focus.give(Holder::Chat);
            }
            true
        }
        _ => false,
    }
}

/// What the composer asks at the talk's current stage.
fn question(g: &Game) -> String {
    let Some(c) = &g.conv else { return String::new() };
    if c.group_id.is_some() {
        return match c.stage {
            Stage::Act => "Who do you want to address?",
            Stage::Topic => "What do you want to share?",
            Stage::Tone => "Who may hear it?",
            _ => "Your options",
        }
        .to_string();
    }
    match c.stage {
        Stage::Group => "You:".to_string(),
        Stage::Act => format!("You: {} ...", GROUPS[c.group].0.to_lowercase()),
        Stage::Topic => format!("You: {} ... about what?", c.act.name()),
        Stage::Tone => format!("You: {} ... how?", c.act.name()),
        Stage::Over => "The talk is over.".to_string(),
        Stage::Wares => format!("You have {} coins. Buy or sell:", g.life.coins(&g.soc, g.player)),
        Stage::Bid => c.deal.map_or(String::new(), |d| format!("You: the {} ... for how much?", d.item.name())),
        Stage::Terms => "You: I will do it ... for how much?".to_string(),
    }
}

/// The one small line over the question: how far the talk has gone and who overheard the
/// last exchange, worded as the character knows them. A group shows the people in it.
pub(crate) fn note(g: &Game) -> String {
    let Some(c) = &g.conv else { return String::new() };
    let names = g.mind_names();
    if let Some(id) = c.group_id {
        let members: Vec<String> = g
            .group_conversation_here()
            .filter(|(here, _)| *here == id)
            .map(|(_, m)| m.into_iter().map(|p| if p == g.player { "you".to_string() } else { names.seen(p) }).collect())
            .unwrap_or_default();
        return if members.is_empty() { "A group conversation".to_string() } else { format!("A group: {}", members.join(", ")) };
    }
    let mut out = format!("Exchange {} of {EXCHANGES}", c.talk.exchanges());
    // How the person addressed is waiting, in words only (packet LIVE).
    if let Some(w) = g.life.waiting().filter(|w| w.who == c.who) {
        out = format!("{} {out}", town::wait::sign(w.mood));
    }
    if !c.overheard.is_empty() {
        let who: Vec<String> = c.overheard.iter().map(|&p| names.seen(p)).collect();
        out.push_str(&format!(" - overheard by {}", who.join(", ")));
    }
    out
}

/// The labels of the rows of the current stage, as `Game::menu` gives them.
fn labels(g: &Game) -> Vec<String> {
    g.menu().into_iter().map(|r| r.label).collect()
}

/// The note wrapped to a composer `w` wide: every word of it, none cut.
fn note_lines(g: &Game, font: &Font, w: i32) -> Vec<String> {
    font.wrap_as(&note(g), (w - 12).max(1), Role::Body)
}

/// The question wrapped to a composer `w` wide, leaving room for the count of the row on
/// its first line: every word of it, none cut.
fn question_lines(g: &Game, font: &Font, w: i32) -> Vec<String> {
    let room = (w - 12).max(1);
    let n = g.menu().len();
    let cursor = g.conv.as_ref().map_or(0, |c| c.cursor);
    let count = if n > 1 { format!("{}/{n}", cursor.min(n - 1) + 1) } else { String::new() };
    let count_w = if count.is_empty() { 0 } else { font.measure_as(&count, Role::Body) + 6 };
    let mut out = font.wrap_as(&question(g), (room - count_w).max(1), Role::Body);
    if out.is_empty() {
        out.push(String::new());
    }
    out
}

/// The height of the head: the note's lines and the question's.
fn head_h(font: &Font, notes: usize, asks: usize) -> i32 {
    3 + (notes + asks) as i32 * font.line
}

/// What the chips' part needs besides the chips: the rule over them, the margin and the
/// help under them, as `widgets::composer` places them.
fn body_extra(font: &Font) -> i32 {
    1 + 3 + font.line + 1
}

/// The width `widgets::composer` lays its chips out in, for a composer `w` wide.
fn chip_w(w: i32) -> i32 {
    w - 4 - 6
}

/// The height the composer would like at a width: the head and every row of chips.
fn wanted(g: &Game, font: &Font, w: i32) -> i32 {
    let rows = widgets::composer_rows(font, &labels(g), chip_w(w)).len() as i32;
    head_h(font, note_lines(g, font, w).len(), question_lines(g, font, w).len()) + body_extra(font) + rows * CHIP_ROW
}

/// While a talk is in the side, the composer shows its rows. In a table with a `composer` node
/// it grows upward into the chat's lines as far as its rows need, leaving the lines at least
/// `LINES_LEAST` pixels, when the lines stand right above it. In the docked table
/// (`screen::TABLE`), where the chat is a dock along the foot of the window, the composer is
/// laid over the foot of the side, as high as its rows need (not past three quarters of the
/// side), and the chat's dock stays in view. Gives the composer's rectangle.
pub(crate) fn place(g: &Game, font: &Font, placed: &mut [Placed]) -> Option<Rect> {
    if !shown(g) {
        return None;
    }
    let Some(ci) = placed.iter().position(|p| p.id == "composer") else {
        let side = placed.iter().find(|p| p.id == "side")?.rect;
        let h = wanted(g, font, side.w).max(COMPOSER_LEAST).min(side.h * 3 / 4).min(side.h);
        return Some(Rect::new(side.x, side.y + side.h - h, side.w, h));
    };
    let c = placed[ci].rect;
    let want = wanted(g, font, c.w);
    if let Some(li) = placed.iter().position(|p| p.id == "lines") {
        let l = placed[li].rect;
        let above = l.x == c.x && l.w == c.w && l.y + l.h == c.y;
        let grow = (want - c.h).clamp(0, (l.h - LINES_LEAST).max(0));
        if above && grow > 0 {
            placed[li].rect = Rect::new(l.x, l.y, l.w, l.h - grow);
            placed[ci].rect = Rect::new(c.x, c.y - grow, c.w, c.h + grow);
        }
    }
    Some(placed[ci].rect)
}

/// The options that show in `rows_max` rows of chips: whole rows, the cursor's among them.
/// Gives the first and one past the last index.
fn window(font: &Font, options: &[String], chosen: usize, w: i32, rows_max: usize) -> (usize, usize) {
    let rows = widgets::composer_rows(font, options, w);
    if options.is_empty() || rows.len() <= rows_max.max(1) {
        return (0, options.len());
    }
    let at = rows.iter().position(|r| r.iter().any(|c| c.0 == chosen)).unwrap_or(0);
    let keep = rows_max.max(1);
    let first = at.saturating_sub(keep - 1).min(rows.len() - keep);
    let start = rows[first].first().map_or(0, |c| c.0);
    let end = rows[first + keep - 1].last().map_or(options.len(), |c| c.0 + 1);
    (start, end)
}

/// The help that fits a composer `w` wide: all the keys of `KEYS`, then the same set
/// closer together, then fewer of them (the first ones, which matter most).
fn help(font: &Font, w: i32) -> String {
    let room = (w - 4) - 8;
    let close = |n: usize| KEYS[..n].iter().map(|(k, d)| format!("{k} {d}")).collect::<Vec<_>>().join("  ");
    let mut helps = vec![crate::hints::words(KEYS), close(KEYS.len())];
    helps.extend((1..KEYS.len()).rev().map(close));
    helps.iter().find(|h| font.measure_as(h, Role::Body) <= room).unwrap_or(&helps[helps.len() - 1]).clone()
}

/// The chips' model in the part `body` of the composer: the options that fit, the cursor
/// among them, the help. Also gives the first option shown, to read a click back.
pub(crate) fn model(g: &Game, font: &Font, body: Rect) -> (Composer, usize) {
    let all = labels(g);
    let chosen = g.conv.as_ref().map_or(0, |c| c.cursor).min(all.len().saturating_sub(1));
    let rows_max = ((body.h - body_extra(font)) / CHIP_ROW).max(1) as usize;
    let (start, end) = window(font, &all, chosen, chip_w(body.w), rows_max);
    let m = Composer { options: all[start..end].to_vec(), chosen: chosen.saturating_sub(start), hint: help(font, body.w) };
    (m, start)
}

/// The part of the composer `r` under its head, where the chips are.
fn body_of(g: &Game, font: &Font, r: Rect) -> Rect {
    let head = head_h(font, note_lines(g, font, r.w).len(), question_lines(g, font, r.w).len());
    Rect::new(r.x, r.y + head, r.w, (r.h - head).max(0))
}

/// Draws the composer of the open talk in `r` and nowhere else: the note, the question
/// (with where the cursor stands among many rows), the chips and the help. Gives the
/// index of the row a click chose, if any.
pub(crate) fn draw(ui: &mut Ui, r: Rect, g: &Game, focused: bool) -> Option<usize> {
    let old = ui.p.set_clip(r);
    let t = *ui.theme;
    let font = ui.font;
    ui.p.fill(r, t.paper);
    ui.p.fill(Rect::new(r.x + 2, r.y, (r.w - 4).max(0), 1), t.frame);
    let x = r.x + 6;
    let notes = note_lines(g, font, r.w);
    for (i, l) in notes.iter().enumerate() {
        ui.label(x, r.y + 3 + i as i32 * font.line, l, t.faint);
    }
    let qy = r.y + 3 + notes.len() as i32 * font.line;
    let n = g.menu().len();
    let cursor = g.conv.as_ref().map_or(0, |c| c.cursor);
    let count = if n > 1 { format!("{}/{n}", cursor.min(n - 1) + 1) } else { String::new() };
    for (i, l) in question_lines(g, font, r.w).iter().enumerate() {
        font.draw_as(ui.p, x, qy + i as i32 * font.line, l, t.ink, Role::Heading);
    }
    if !count.is_empty() {
        ui.label(r.x + r.w - 6 - font.measure_as(&count, Role::Body), qy, &count, t.faint);
    }
    let body = body_of(g, font, r);
    let (m, start) = model(g, font, body);
    let choice = widgets::composer(ui, body, &m, false);
    if focused {
        // The mark of the widget with the keys, over the whole composer (`widgets::key_mark`).
        ui.p.fill(Rect::new(r.x, r.y, 3.min(r.w), r.h), t.accent);
        ui.p.fill(Rect::new(r.x, r.y, r.w, 2.min(r.h)), t.accent);
    }
    ui.p.set_clip(old);
    match choice {
        widgets::Choice::Option(i) => Some(start + i),
        _ => None,
    }
}

/// The row a click at (x, y) chooses in the composer drawn in `r`: found by drawing it
/// once more, off screen, with the click, so the click hits exactly what was drawn.
pub(crate) fn hit(g: &Game, r: Rect, x: i32, y: i32) -> Option<usize> {
    let f = g.screen.frame;
    let mut scratch = platform::Frame::new(f.w.max(1) as usize, f.h.max(1) as usize);
    let theme = pane::Theme::generate(g.sim.world().params.seed, &present::palette::PALETTES[0].colors);
    let font = Font::proportional();
    let input = pane::Input { pointer: pane::Pointer { x, y, down: false, pressed: true, released: true, wheel: 0 }, nav: Vec::new() };
    let mut surface = pane::FrameSurface::new(&mut scratch);
    let mut painter = pane::Painter::new(&mut surface);
    painter.set_clip(r);
    let mut ui = Ui::docked(&mut painter, &theme, &font, &input, r, false);
    draw(&mut ui, r, g, false)
}

#[cfg(test)]
mod tests;
