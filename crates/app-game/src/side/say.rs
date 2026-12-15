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

use crate::focus::Holder;
use crate::game::{Bubble, Game};
use crate::lines::{Source, Thread};
use crate::room::Furn;
use kernel::PersonId;
use pane::{Rect, Ui};
use platform::{InputEvent, Key};
use town::handle::{self, Stand};
use town::speech::{Delivery, Reach, Utter, Volume};
#[path = "slash.rs"]
pub(crate) mod slash;
use town::Ctx;
use world::things::{At, Kind, ThingId};
use world::Pos;

/// The most characters (code points) a line holds.
pub(crate) const MAX_CHARS: usize = 200;
/// What is drawn for a cluster the font has no glyph for, such as an emoji or a letter
/// outside ASCII. The text itself is kept as typed.
pub(crate) const FALLBACK: char = '?';
/// Frames a reply's speech bubble stays up.
const BUBBLE_FRAMES: u64 = 210;

// ---------------------------------------------------------------------------------------
// Grapheme clusters: a small segmenter for the cases a keyboard makes.
// ---------------------------------------------------------------------------------------

const ZWJ: char = '\u{200D}';

/// A character that joins the one before it into one cluster: a variation selector, a skin
/// tone, a combining mark, the keycap, a tag.
fn extends(c: char) -> bool {
    matches!(c as u32,
        0x0300..=0x036F | 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF | 0x20D0..=0x20FF | 0xFE00..=0xFE0F | 0xFE20..=0xFE2F
        | 0x1F3FB..=0x1F3FF | 0xE0020..=0xE007F)
}

fn regional(c: char) -> bool {
    matches!(c as u32, 0x1F1E6..=0x1F1FF)
}

/// The byte offsets where a cluster starts, and the length of the text as the last one.
///
/// A cluster is a base character with the characters that extend it; a zero-width joiner
/// binds the character after it, so a family or a person with a profession is one; two
/// regional indicators make one flag; a carriage return and a line feed make one.
pub(crate) fn boundaries(s: &str) -> Vec<usize> {
    let mut out = Vec::new();
    let mut it = s.char_indices().peekable();
    while let Some((start, first)) = it.next() {
        out.push(start);
        let mut flags = usize::from(regional(first));
        let mut last = first;
        while let Some(&(_, next)) = it.peek() {
            let join = extends(next)
                || next == ZWJ
                || last == ZWJ
                || (first == '\r' && next == '\n' && last == '\r')
                || (regional(next) && flags == 1 && regional(last));
            if !join {
                break;
            }
            flags += usize::from(regional(next));
            last = next;
            it.next();
        }
    }
    out.push(s.len());
    out
}

/// The text as the font draws it: one glyph for each cluster, the fallback glyph for a
/// cluster that is not plain printable ASCII. Plain text comes back unchanged.
pub(crate) fn shown(s: &str) -> String {
    if s.chars().all(|c| (' '..='~').contains(&c)) {
        return s.to_string();
    }
    let b = boundaries(s);
    b.windows(2)
        .map(|w| {
            let cluster = &s[w[0]..w[1]];
            let mut cs = cluster.chars();
            match (cs.next(), cs.next()) {
                (Some(c), None) if (' '..='~').contains(&c) => c,
                _ => FALLBACK,
            }
        })
        .collect()
}

// ---------------------------------------------------------------------------------------
// The line editor.
// ---------------------------------------------------------------------------------------

/// A line of text with a cursor, edited by cluster.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Editor {
    text: String,
    /// Byte offset of the cursor in `text`.
    at: usize,
}

impl Editor {
    pub(crate) fn text(&self) -> &str {
        &self.text
    }

    /// The cursor's byte offset.
    pub(crate) fn cursor(&self) -> usize {
        self.at
    }

    /// Puts a character in at the cursor. Control characters and anything past the most
    /// are dropped. True when it went in.
    pub(crate) fn insert(&mut self, c: char) -> bool {
        if c.is_control() || self.text.chars().count() >= MAX_CHARS {
            return false;
        }
        self.text.insert(self.at, c);
        self.at += c.len_utf8();
        true
    }

    /// Puts pasted text in at the cursor: control characters are dropped, and the text is
    /// cut at a cluster boundary where the line would pass its most. Returns how many
    /// characters went in.
    pub(crate) fn paste(&mut self, s: &str) -> usize {
        let s: String = s.chars().filter(|c| !c.is_control()).collect();
        let room = MAX_CHARS.saturating_sub(self.text.chars().count());
        let b = boundaries(&s);
        let mut taken = 0;
        let mut end = 0;
        for w in b.windows(2) {
            let n = s[w[0]..w[1]].chars().count();
            if taken + n > room {
                break;
            }
            taken += n;
            end = w[1];
        }
        self.text.insert_str(self.at, &s[..end]);
        self.at += end;
        taken
    }

    /// The cluster boundary before the cursor, or the start.
    fn before(&self) -> usize {
        boundaries(&self.text).into_iter().rev().find(|&b| b < self.at).unwrap_or(0)
    }

    /// The cluster boundary after the cursor, or the end.
    fn after(&self) -> usize {
        boundaries(&self.text).into_iter().find(|&b| b > self.at).unwrap_or(self.text.len())
    }

    pub(crate) fn left(&mut self) {
        self.at = self.before();
    }

    pub(crate) fn right(&mut self) {
        self.at = self.after();
    }

    pub(crate) fn home(&mut self) {
        self.at = 0;
    }

    pub(crate) fn end(&mut self) {
        self.at = self.text.len();
    }

    /// Removes the whole cluster before the cursor.
    pub(crate) fn backspace(&mut self) {
        let from = self.before();
        self.text.replace_range(from..self.at, "");
        self.at = from;
    }

    /// Removes the whole cluster after the cursor.
    pub(crate) fn delete(&mut self) {
        let to = self.after();
        self.text.replace_range(self.at..to, "");
    }

    /// The text, leaving the line empty.
    pub(crate) fn take(&mut self) -> String {
        self.at = 0;
        std::mem::take(&mut self.text)
    }
}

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
}

/// Whether a press of `key` followed by `next` in one batch of the window's events is the
/// letter that the next event types (Z and X are also Enter and Esc's logical keys).
pub(crate) fn is_letter(key: Key, next: Option<&InputEvent>) -> bool {
    let letter = match key {
        Key::Confirm => ['z', 'Z'],
        Key::Cancel => ['x', 'X'],
        _ => return false,
    };
    matches!(next, Some(InputEvent::Char(c)) if letter.contains(c))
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
        Key::Backspace => g.say.editor.backspace(),
        Key::Delete => g.say.editor.delete(),
        // Enter sends and closes the box; a line that cannot go stays in it, open.
        Key::Confirm => g.send_line(),
        // Esc cancels: the draft is dropped and nothing is sent.
        Key::Cancel => {
            g.close_line();
            g.focus.press(Key::Cancel, false);
        }
        // Tab leaves the box for the book, the draft dropped.
        Key::Menu => {
            g.close_line();
            g.focus.give(Holder::Book);
        }
        _ => {}
    }
    true
}

impl Game {
    /// Turns the living world on: real things in the town, and the free line in the chat.
    pub(crate) fn enable_living(&mut self) {
        if self.say.on {
            return;
        }
        self.life.set_living(&self.sim);
        self.say.on = true;
        self.sync_stand();
    }

    /// True while the free line has the keys.
    pub(crate) fn typing(&self) -> bool {
        typing(self)
    }

    /// A character typed by the player. It goes into the line when the line has the keys.
    pub(crate) fn typed(&mut self, c: char) {
        if !typing(self) {
            return;
        }
        match c {
            '\u{8}' => self.say.editor.backspace(),
            '\u{7f}' => self.say.editor.delete(),
            '\r' | '\n' => self.send_line(),
            c => {
                self.say.editor.insert(c);
            }
        }
    }

    /// Text pasted by the player. It goes into the line when the line has the keys.
    pub(crate) fn pasted(&mut self, text: &str) {
        if typing(self) {
            self.say.editor.paste(text);
        }
    }

    /// Where the chat places the player's body: the room they are in, and a tile that
    /// agrees with the townsfolk's own (a person inside is at their body's tile).
    fn chat_stand(&self) -> Stand {
        let place = self.room_place();
        let tile = match place {
            None => self.player_tile(),
            Some(p) => self
                .sim
                .bodies()
                .iter()
                .find(|b| b.inside == Some(p))
                .map(|b| Pos::new(b.x.div_euclid(256), b.y.div_euclid(256)))
                .unwrap_or(self.sim.world().place(p).entry),
        };
        Stand { who: self.player, place, tile }
    }

    /// Tells the town's speech whose names the player has learnt: a resident says no other.
    pub(crate) fn sync_known(&mut self) {
        let known: Vec<u32> = (0..self.player.0).filter(|&i| self.known.named(PersonId(i))).collect();
        self.life.set_known_names(known);
    }

    /// Tells the chat where the player stands, when that changed.
    fn sync_stand(&mut self) {
        let stand = self.chat_stand();
        if self.say.stand != Some(stand) {
            self.say.stand = Some(stand);
            self.life.set_visitors(vec![stand], self.soc.goods[self.player.index()].coins);
        }
    }

    /// Sends what is in the line: aloud, called out while Shift is held, or by a slash
    /// command (`/w`, `/c`, `/s`, `/to`). Nothing happens for an empty line. A line that
    /// cannot go (an unknown command, nobody near by that name) stays in the line.
    fn send_line(&mut self) {
        let raw = self.say.editor.text().to_string();
        if self.send(&raw).is_some() {
            self.close_line();
            self.focus.give(Holder::World);
        }
    }

    /// Closes the box to type in, dropping what was typed: an unsent draft is never speech.
    pub(crate) fn close_line(&mut self) {
        self.say.line = false;
        self.say.to = None;
        self.say.editor.take();
    }

    /// T opens the box to type in and gives it the keys. Anything held or walked towards stops,
    /// so that typing never moves the player; the world goes on.
    pub(crate) fn open_line(&mut self) {
        self.held = [false; 4];
        self.stop_walk();
        self.say.line = true;
        self.focus.give(Holder::Composer);
    }

    /// Talk on a person in organic speech: opens the box to type in, addressed to them.
    pub(crate) fn open_line_to(&mut self, who: PersonId) {
        self.open_line();
        self.say.to = Some(who);
    }

    /// The path of a sent line, apart from the editor: parses it, finds the addressee among
    /// those near, speaks it into the town and writes it in the thread as the player said
    /// it. The deliveries when it went; `None` when it did not.
    pub(crate) fn send(&mut self, raw: &str) -> Option<Vec<Delivery>> {
        if raw.trim().is_empty() {
            return None;
        }
        let parsed = match slash::parse(raw) {
            Ok(p) => p,
            Err(slash::Bad::Unknown(c)) => {
                self.refuse(format!("Unknown command {c}. Use /w, /c, /s or /to."));
                return None;
            }
            Err(slash::Bad::Empty) => return None,
        };
        let to = match &parsed.to {
            Some(name) => match slash::resolve(self, name) {
                Some(p) => Some(p),
                None => {
                    self.refuse("Nobody near answers to that.".to_string());
                    return None;
                }
            },
            None if parsed.plain => slash::vocative(self, &parsed.text).or(self.say.to),
            None => None,
        };
        let volume = if parsed.plain && self.running { Volume::Call } else { parsed.volume };
        self.sync_known();
        self.sync_stand();
        let from = self.chat_stand();
        let id = self.life.next_line_id();
        let utter = Utter { id, speaker: self.player, from, text: parsed.text.clone(), volume, to };
        let deliveries = {
            let mut cx = Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
            self.life.say(utter, &mut cx)
        };
        let name = to.map(|p| self.known.short_label(self.sim.world(), p));
        let channel = match (parsed.plain, volume, &name) {
            (true, _, _) | (false, Volume::Say, None) => None,
            (_, Volume::Whisper, Some(n)) => Some(format!("whisper to {n}")),
            (_, Volume::Whisper, None) => Some("whisper".to_string()),
            (_, Volume::Call, Some(n)) => Some(format!("call to {n}")),
            (_, Volume::Call, None) => Some("call".to_string()),
            (_, Volume::Say, Some(n)) => Some(format!("say to {n}")),
        };
        let text = match channel {
            Some(c) => format!("{c}: {}", parsed.text),
            None => parsed.text,
        };
        self.note_line(Thread::Here, Source::Said, Some(self.player), text, None);
        self.show_reactions(&deliveries);
        Some(deliveries)
    }

    /// A line that cannot go: a notice only, never a line of the chat.
    fn refuse(&mut self, text: String) {
        self.toast = Some((text, self.age + 240));
    }

    /// What can be seen of a line's reach: who turned to look. Not who understood it, and
    /// not who let it pass.
    fn show_reactions(&mut self, deliveries: &[Delivery]) {
        let world = self.sim.world();
        let mut who: Vec<String> = deliveries
            .iter()
            .filter(|d| d.listener != self.player && matches!(d.reach, Reach::Attentive | Reach::Responding))
            .map(|d| self.known.short_label(world, d.listener))
            .collect();
        who.sort();
        who.dedup();
        if who.is_empty() {
            return;
        }
        let text = match who.as_slice() {
            [one] => format!("{one} turns to look at you."),
            [a, b] => format!("{a} and {b} turn to look at you."),
            [a, b, rest @ ..] => format!("{a}, {b} and {} more turn to look at you.", rest.len()),
            [] => return,
        };
        let mut cs = text.chars();
        let text = cs.next().map_or(String::new(), |f| f.to_uppercase().chain(cs).collect());
        self.note_line(Thread::Here, Source::Saw, None, text, None);
    }

    /// Replies that reached the player go into the thread, with a bubble over the speaker.
    fn hear_chat(&mut self) {
        for (spoken, heard) in self.life.take_speech() {
            let who: PersonId = spoken.utter.speaker;
            if who == self.player {
                continue;
            }
            let Some(d) = heard.iter().find(|d| d.listener == self.player && d.reach != Reach::OutOfRange) else { continue };
            let text = d.heard.clone();
            self.note_line(Thread::Here, Source::Heard, Some(who), text.clone(), None);
            if who.index() < self.sim.bodies().len() && self.with_player(who) && self.bubbles.len() < 4 && !self.bubbles.iter().any(|b| b.who == who) {
                self.bubbles.push(Bubble { who, text: shown(&text), until: self.age + BUBBLE_FRAMES });
            }
        }
    }
}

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

/// E with nothing else in reach: the nearest table, counter or shelf within a tile, if any.
pub(crate) fn act_on_furniture(g: &mut Game) -> bool {
    if !g.say.on {
        return false;
    }
    let here = g.player_tile();
    let Some(room) = g.room.as_ref() else { return false };
    let near = room
        .things
        .iter()
        .filter(|t| kind_of(t.0).is_some() && t.1.steps_to(here) <= 1)
        .min_by_key(|t| (t.1.steps_to(here), t.1.y, t.1.x))
        .map(|t| t.1);
    near.is_some_and(|at| examine(g, at))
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

/// The height of the input row of the box to type in: one row of text with a rule around it.
pub(crate) fn box_height(font: &pane::Font) -> i32 {
    font.line + 8
}

/// The key hints of the box, the longest of the three that fits in `width` pixels (the
/// fullest, then "Enter say  Esc cancel", then "Esc cancel"). Empty when none fits.
pub(crate) fn keys_for(font: &pane::Font, width: i32) -> &'static str {
    ["Enter say  Shift+Enter call  Esc cancel", "Enter say  Esc cancel", "Esc cancel"]
        .into_iter()
        .find(|k| font.measure(k, 1) <= width)
        .unwrap_or("")
}

/// The longest name the head of the box shows; a longer one is cut to 16 characters and "..".
pub(crate) const HEAD_NAME: usize = 18;

/// The least share of the row's width the text box keeps, in percent (chat plan U6).
pub(crate) const BOX_PERCENT: i32 = 60;

/// A name as the head shows it: at most `HEAD_NAME` characters, the last two ".." when cut.
pub(crate) fn head_name(name: &str) -> String {
    if name.chars().count() <= HEAD_NAME {
        name.to_string()
    } else {
        format!("{}..", name.chars().take(HEAD_NAME - 2).collect::<String>())
    }
}

/// The head of the input row: "To NAME:" to someone in reach, else "Call:" or "Say:".
pub(crate) fn head_text(name: Option<&str>, running: bool) -> String {
    match name {
        Some(n) => format!("To {}:", head_name(n)),
        None => (if running { "Call:" } else { "Say:" }).to_string(),
    }
}

/// The full label above the input row, when the head cut the name: "To NAME:" in full, faint.
pub(crate) fn note_text(name: Option<&str>) -> Option<String> {
    name.filter(|n| n.chars().count() > HEAD_NAME).map(|n| format!("To {n}:"))
}

/// The name the box is addressed to, as the speech of the world knows it, if someone is in reach.
fn target_name(g: &Game) -> Option<String> {
    g.say.to.map(|p| g.known.short_label(g.sim.world(), p))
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
    let hw = font.measure(head, 1).max(font.measure("Call:", 1));
    let count_x = r.x + r.w - 6 - font.measure(count, 1);
    let bx = r.x + 6 + hw + 6;
    let box_min = r.w * BOX_PERCENT / 100;
    let keys = if keys_allowed { keys_for(font, count_x - 12 - bx - box_min) } else { "" };
    let kw = if keys.is_empty() { 0 } else { font.measure(keys, 1) + 6 };
    let boxr = Rect::new(bx, r.y + 2, (count_x - kw - 6 - bx).max(0), (r.h - 3).max(0));
    Row { boxr, keys, keys_x: count_x - kw, count_x }
}

/// Draws the box to type in, in `r`: what the line does, the text with its cursor and how many
/// characters are left. It is drawn only while the player types (Enter says, Esc cancels).
pub(crate) fn draw(ui: &mut Ui, r: Rect, g: &Game, focused: bool) {
    let old = ui.p.set_clip(r);
    let t = *ui.theme;
    let font = ui.font;
    ui.p.fill(r, t.paper);
    ui.p.fill(Rect::new(r.x, r.y, r.w, 1), t.accent);
    let head = head_text(target_name(g).as_deref(), g.running);
    let n = g.say.editor.text().chars().count();
    let count = format!("{n}/{MAX_CHARS}");
    // With a note above the row, its keys are on the note line (`draw_note`).
    let row = row_layout(font, r, &head, &count, note(g).is_none());
    let mid = r.y + (r.h - font.line) / 2;
    ui.label(r.x + 6, mid, &head, t.faint);
    ui.label(row.count_x, mid, &count, t.faint);
    ui.label(row.keys_x, mid, row.keys, t.faint);
    // The box: a rule around the text, the text scrolled to keep the cursor in view.
    let boxr = row.boxr;
    ui.p.fill(boxr, if focused { t.accent } else { t.frame });
    let inner = Rect::new(boxr.x + 1, boxr.y + 1, (boxr.w - 2).max(0), (boxr.h - 2).max(0));
    ui.p.fill(inner, t.paper);
    let inside = ui.p.set_clip(inner);
    let text = g.say.editor.text();
    let b = boundaries(text);
    let glyphs: Vec<char> = shown(text).chars().collect();
    let cursor = b.iter().position(|&o| o >= g.say.editor.cursor()).unwrap_or(glyphs.len()).min(glyphs.len());
    let adv: Vec<i32> = glyphs.iter().map(|&c| font.advance(c, 1)).collect();
    let room_w = (inner.w - 6).max(1);
    let mut start = 0;
    while start < cursor && adv[start..cursor].iter().sum::<i32>() > room_w {
        start += 1;
    }
    let tx = inner.x + 3;
    let ty = inner.y + (inner.h - font.line) / 2;
    let visible: String = glyphs[start..].iter().collect();
    font.draw(ui.p, tx, ty, &visible, t.ink, 1, false);
    if focused {
        let cx = tx + adv[start..cursor].iter().sum::<i32>();
        ui.p.fill(Rect::new(cx, inner.y + 1, 1, (inner.h - 2).max(1)), t.accent);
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
    let tw = font.measure(text, 1);
    ui.label(r.x + 6, mid, text, t.faint);
    let keys = keys_for(font, r.w - 6 - tw - 12 - 6);
    ui.label(r.x + r.w - 6 - font.measure(keys, 1), mid, keys, t.faint);
    ui.p.set_clip(old);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn typed(e: &mut Editor, s: &str) {
        for c in s.chars() {
            e.insert(c);
        }
    }

    #[test]
    fn a_skin_tone_emoji_and_a_family_and_a_flag_are_one_cluster_each() {
        for s in ["👍🏽", "👨\u{200D}👩\u{200D}👧\u{200D}👦", "🇵🇱", "e\u{301}", "❤\u{FE0F}", "1\u{FE0F}\u{20E3}"] {
            assert_eq!(boundaries(s), vec![0, s.len()], "{s:?}");
        }
        // Two flags are two clusters; a letter next to an emoji is another.
        assert_eq!(boundaries("🇵🇱🇩🇪").len(), 3);
        assert_eq!(boundaries("a👍🏽b").len(), 4);
        assert_eq!(boundaries(""), vec![0]);
    }

    #[test]
    fn backspace_removes_a_whole_cluster_and_the_rest_stays_byte_for_byte() {
        let mut e = Editor::default();
        typed(&mut e, "Hi 👍🏽");
        e.backspace();
        assert_eq!(e.text(), "Hi ");
        let family = "👨\u{200D}👩\u{200D}👧";
        typed(&mut e, family);
        assert_eq!(e.text(), format!("Hi {family}"));
        e.backspace();
        assert_eq!(e.text(), "Hi ");
        typed(&mut e, "zażółć 🙂");
        assert_eq!(e.text(), "Hi zażółć 🙂");
        e.backspace();
        e.backspace();
        assert_eq!(e.text(), "Hi zażółć");
    }

    #[test]
    fn paste_inserts_at_the_cursor_and_is_cut_at_a_cluster_boundary() {
        let mut e = Editor::default();
        typed(&mut e, "ab");
        e.left();
        assert_eq!(e.paste("Hi 👍🏽 there"), 11);
        assert_eq!(e.text(), "aHi 👍🏽 thereb");
        assert_eq!(e.cursor(), 1 + "Hi 👍🏽 there".len());
        let mut e = Editor::default();
        e.paste("Hi 👍🏽 there");
        assert_eq!(e.text(), "Hi 👍🏽 there");
        e.paste("line\nbreak\t");
        assert_eq!(e.text(), "Hi 👍🏽 therelinebreak");
        // Room for one more character only: a two-character cluster does not fit and is not split.
        let mut e = Editor::default();
        e.paste(&"a".repeat(MAX_CHARS - 1));
        assert_eq!(e.paste("👍🏽x"), 0);
        assert_eq!(e.text().chars().count(), MAX_CHARS - 1);
        assert_eq!(e.paste("bc"), 1);
        assert_eq!(e.text().chars().count(), MAX_CHARS);
        assert!(e.text().ends_with('b'));
        // A long paste into an empty line stops exactly at the limit.
        let mut e = Editor::default();
        e.paste(&"👍🏽".repeat(150));
        assert_eq!(e.text().chars().count(), 200);
        assert_eq!(boundaries(e.text()).len(), 101);
    }

    #[test]
    fn the_cursor_moves_by_cluster_and_edits_in_the_middle() {
        let mut e = Editor::default();
        typed(&mut e, "a👍🏽b");
        e.left();
        e.left();
        assert_eq!(e.cursor(), 1);
        e.right();
        assert_eq!(e.cursor(), 1 + "👍🏽".len());
        e.left();
        e.delete();
        assert_eq!(e.text(), "ab");
        e.insert('X');
        assert_eq!(e.text(), "aXb");
        e.home();
        assert_eq!(e.cursor(), 0);
        e.backspace();
        assert_eq!(e.text(), "aXb");
        e.end();
        e.delete();
        assert_eq!(e.text(), "aXb");
        assert_eq!(e.take(), "aXb");
        assert_eq!((e.text(), e.cursor()), ("", 0));
    }

    #[test]
    fn a_line_holds_at_most_two_hundred_characters_and_no_control_characters() {
        let mut e = Editor::default();
        for _ in 0..250 {
            e.insert('a');
        }
        assert_eq!(e.text().chars().count(), MAX_CHARS);
        assert!(!e.insert('b'));
        let mut e = Editor::default();
        assert!(!e.insert('\n') && !e.insert('\u{8}') && !e.insert('\t'));
        assert_eq!(e.text(), "");
    }

    #[test]
    fn what_the_font_lacks_is_drawn_as_one_fallback_glyph_per_cluster() {
        assert_eq!(shown("Hello"), "Hello");
        assert_eq!(shown("Hi 👍🏽!"), "Hi ?!");
        assert_eq!(shown("zażółć"), "za????");
        assert_eq!(shown("🇵🇱 👨\u{200D}👩\u{200D}👧"), "? ?");
    }

    #[test]
    fn the_key_hints_fit_the_third_of_the_width_and_always_name_esc() {
        let font = pane::Font::proportional();
        assert_eq!(keys_for(&font, 10_000), "Enter say  Shift+Enter call  Esc cancel");
        assert_eq!(keys_for(&font, 0), "");
        for w in [640, 960] {
            let keys = keys_for(&font, w / 3);
            assert!(keys.contains("Esc"), "{w}: {keys:?}");
            assert!(font.measure(keys, 1) <= w / 3, "{w}: {keys:?} is wider than its third");
        }
    }

    #[test]
    fn the_head_is_short_and_a_long_name_is_cut_with_two_dots() {
        let long = "a broad middle-aged balding stranger in yellow";
        assert_eq!(head_name("Kan"), "Kan");
        assert_eq!(head_name("abcdefghijklmnopqr"), "abcdefghijklmnopqr");
        assert_eq!(head_name("abcdefghijklmnopqrs"), "abcdefghijklmnop..");
        assert_eq!(head_name(long), "a broad middle-a..");
        assert!(head_name(long).chars().count() <= HEAD_NAME);
        assert_eq!(head_text(None, false), "Say:");
        assert_eq!(head_text(None, true), "Call:");
        assert_eq!(head_text(Some("Kan"), false), "To Kan:");
        assert_eq!(head_text(Some(long), false), "To a broad middle-a..:");
        // The full label is shown above the row only when the head had to cut the name.
        assert_eq!(note_text(Some("Kan")), None);
        assert_eq!(note_text(None), None);
        assert_eq!(note_text(Some(long)), Some(format!("To {long}:")));
    }

    #[test]
    fn the_box_keeps_sixty_percent_of_the_row_with_a_long_name() {
        let font = pane::Font::proportional();
        let long = "a broad middle-aged balding stranger in yellow";
        for (w, h) in [(640, 480), (960, 540)] {
            let r = Rect::new(0, 0, w, box_height(&font));
            for name in [Some("Kan"), Some(long), None] {
                let head = head_text(name.map(head_name).as_deref(), false);
                let row = row_layout(&font, r, &head, "17/200", true);
                assert!(row.boxr.w * 100 >= w * BOX_PERCENT, "{w}x{h} {head:?}: the box is {} wide", row.boxr.w);
                assert!(row.boxr.x + row.boxr.w <= row.count_x, "{w}x{h} {head:?}: the box runs into the count");
                if !row.keys.is_empty() {
                    assert!(row.keys_x >= row.boxr.x + row.boxr.w, "{w}x{h}: the keys run into the box");
                }
                // With the keys held back (a note line has them) the box takes their room.
                let bare = row_layout(&font, r, &head, "17/200", false);
                assert!(bare.keys.is_empty() && bare.boxr.w >= row.boxr.w, "{w}x{h} {head:?}");
            }
        }
    }

    #[test]
    fn z_and_x_are_letters_only_when_a_character_follows() {
        assert!(is_letter(Key::Confirm, Some(&InputEvent::Char('z'))));
        assert!(is_letter(Key::Cancel, Some(&InputEvent::Char('X'))));
        assert!(!is_letter(Key::Confirm, None));
        assert!(!is_letter(Key::Confirm, Some(&InputEvent::Char('x'))));
        assert!(!is_letter(Key::Menu, Some(&InputEvent::Char('z'))));
    }
}
