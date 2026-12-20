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

/// The text as the font draws it: one glyph for each cluster. A single character is drawn as
/// itself (the font draws its box when it has no glyph for it); a cluster of several characters
/// is drawn as one fallback glyph. Plain text comes back unchanged.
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
                (Some(c), None) => c,
                _ => FALLBACK,
            }
        })
        .collect()
}

// ---------------------------------------------------------------------------------------
// The line editor.
// ---------------------------------------------------------------------------------------

/// Pasted text as one line: each line break or tab (a pair of them too) is one space, and
/// every other control character is dropped.
fn flat(s: &str) -> String {
    let mut out = String::new();
    let mut cs = s.chars().peekable();
    while let Some(c) = cs.next() {
        match c {
            '\r' if cs.peek() == Some(&'\n') => {}
            '\r' | '\n' | '\t' => out.push(' '),
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
    out
}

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
        let s = flat(s);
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

    /// Replaces the text, the cursor at its end.
    pub(crate) fn set(&mut self, text: &str) {
        self.text = text.chars().filter(|c| !c.is_control()).take(MAX_CHARS).collect();
        self.at = self.text.len();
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
    /// The lines sent, oldest first, for Up and Down.
    history: Vec<String>,
    /// The line of `history` the box shows while Up and Down walk through them.
    browse: Option<usize>,
    /// Who the last line was meant to answer: the dots over their heads while a reply is due.
    pub(crate) waiting: Vec<PersonId>,
}

/// The most lines Up can go back through.
const HISTORY: usize = 12;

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

/// Whether the character that follows a press of T (the window sends the key and then the
/// letter) is the "t" of the key that has just opened the box, to be dropped: the box was not
/// open before the press and is open now.
pub(crate) fn is_opening_letter(key: Key, was_typing: bool, now_typing: bool, next: Option<&InputEvent>) -> bool {
    key == Key::Talk && !was_typing && now_typing && matches!(next, Some(InputEvent::Char('t' | 'T')))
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
                self.say.browse = None;
                self.say.editor.insert(c);
            }
        }
    }

    /// Up (`older`) or Down while the box has the keys: the line sent before the one shown, or
    /// the one after it; past the newest the box is empty again.
    fn recall(&mut self, older: bool) {
        let n = self.say.history.len();
        let at = match (self.say.browse, older) {
            (None, true) => n.checked_sub(1),
            (None, false) => return,
            (Some(i), true) => Some(i.saturating_sub(1)),
            (Some(i), false) => (i + 1 < n).then_some(i + 1),
        };
        self.say.browse = at;
        match at {
            Some(i) => {
                let text = self.say.history[i].clone();
                self.say.editor.set(&text);
            }
            None => {
                self.say.editor.take();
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
        self.say.browse = None;
        self.say.editor.take();
    }

    /// T opens the box to type in and gives it the keys. Anything held or walked towards stops,
    /// so that typing never moves the player; the world goes on.
    pub(crate) fn open_line(&mut self) {
        self.held = [false; 4];
        self.stop_walk();
        // Shift is held to run, never to call: a key held down at T is let go of here, and the
        // window loop passes no Shift while the box has the keys.
        self.set_running(false);
        self.say.browse = None;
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
            None if parsed.plain => slash::vocative(self, &parsed.text).or(self.say.to.filter(|&p| slash::in_reach(self, p))),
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
        let channel = if parsed.plain {
            None
        } else if volume == Volume::Say {
            name.as_ref().map(|n| format!("say to {n}"))
        } else {
            channel(volume, name.as_deref())
        };
        let text = match channel {
            Some(c) => format!("{c}: {}", parsed.text),
            None => parsed.text,
        };
        self.note_line_claim(Thread::Here, Source::Said, Some(self.player), text, None);
        self.waiting_on(to, &deliveries);
        if self.say.history.last().map(String::as_str) != Some(raw) {
            self.say.history.push(raw.to_string());
            if self.say.history.len() > HISTORY {
                self.say.history.remove(0);
            }
        }
        self.say.browse = None;
        Some(deliveries)
    }

    /// Who a reply may come from: those the line was said to who took it up. They show the dots
    /// of a reply that is due (`bubbles::draw_pending`).
    fn waiting_on(&mut self, to: Option<PersonId>, deliveries: &[Delivery]) {
        let mut who: Vec<PersonId> = deliveries
            .iter()
            .filter(|d| d.listener != self.player && (d.reach == Reach::Responding || (Some(d.listener) == to && d.reach == Reach::Attentive)))
            .map(|d| d.listener)
            .collect();
        who.sort();
        who.dedup();
        self.say.waiting = who;
    }

    /// A line that cannot go: a notice only, never a line of the chat.
    fn refuse(&mut self, text: String) {
        self.toast = Some((text, self.age + 240));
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
            self.note_line_claim(Thread::Here, Source::Heard, Some(who), text.clone(), None);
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
    // The dots of a reply last while one is due.
    if !g.say.waiting.is_empty() && !g.life.chat().reply_pending(g.player) {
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
        assert_eq!(e.text(), "Hi 👍🏽 thereline break ");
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
    fn what_the_font_lacks_is_drawn_as_one_box_per_cluster() {
        assert_eq!(shown("Hello"), "Hello");
        assert_eq!(shown("Hi 👍🏽!"), "Hi \u{FFFD}!");
        assert_eq!(shown("zażółć"), "zażółć");
        assert_eq!(shown("🇵🇱 👨\u{200D}👩\u{200D}👧"), "\u{FFFD} \u{FFFD}");
        assert_eq!(shown("😀"), "😀", "a single character the font lacks is drawn as the box by the font");
    }

    #[test]
    fn typed_text_keeps_non_ascii() {
        let mut e = Editor::default();
        typed(&mut e, "Zażółć gęślą ßæø “ok” – …");
        assert_eq!(e.text(), "Zażółć gęślą ßæø “ok” – …");
        assert_eq!(e.cursor(), e.text().len());
        let drawn = shown(e.text());
        assert_eq!(drawn, e.text(), "every letter is drawn as itself");
        assert!(drawn.chars().all(present::font::covers), "a letter of the line has no glyph");
    }

    #[test]
    fn the_key_hints_fit_the_third_of_the_width_and_always_name_esc() {
        let font = pane::Font::proportional();
        assert_eq!(keys_for(&font, 10_000), "Enter say  /c call  Esc cancel");
        assert_eq!(keys_for(&font, 0), "");
        for w in [640, 960] {
            let keys = keys_for(&font, w / 3);
            assert!(keys.contains("Esc"), "{w}: {keys:?}");
            assert!(font.measure_as(keys, Role::Body) <= w / 3, "{w}: {keys:?} is wider than its third");
        }
    }

    #[test]
    fn the_head_is_short_and_a_long_name_is_cut_with_two_dots() {
        let long = "a broad middle-aged balding stranger in yellow";
        assert_eq!(head_name("Kan"), "Kan");
        assert_eq!(head_name("abcdefghijklmnopqr"), "abcdefghijklmnopqr");
        assert_eq!(head_name("abcdefghijklmnopqrs"), "abcdefghijklmnop..");
        // A description loses its article and keeps its end: strangers of one build differ there.
        assert_eq!(head_name(long), "..stranger in yellow");
        assert_eq!(head_name("a tall man"), "tall man");
        assert!(head_name(long).chars().count() <= pane::widgets::LABEL_MOST);
        assert_eq!(head_text(None, false, 0), "To nobody:");
        assert_eq!(head_text(None, false, 3), "To 3 near:");
        assert_eq!(head_text(None, true, 3), "Call:");
        assert_eq!(head_text(Some("Kan"), false, 3), "To Kan:");
        assert_eq!(head_text(Some(long), false, 0), "To ..stranger in yellow:");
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
                let head = head_text(name.map(head_name).as_deref(), false, 2);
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

    #[test]
    fn a_pasted_line_break_is_a_space_and_never_joins_two_words() {
        let mut e = Editor::default();
        e.paste("one\r\ntwo\nthree\rfour\tfive\u{1}");
        assert_eq!(e.text(), "one two three four five");
    }

    #[test]
    fn the_t_that_opens_the_box_is_not_typed_into_it() {
        let t = InputEvent::Char('t');
        assert!(is_opening_letter(Key::Talk, false, true, Some(&t)));
        assert!(is_opening_letter(Key::Talk, false, true, Some(&InputEvent::Char('T'))));
        // Not when the box was open already, did not open, or another letter follows.
        assert!(!is_opening_letter(Key::Talk, true, true, Some(&t)), "a T typed into an open box is a letter");
        assert!(!is_opening_letter(Key::Talk, false, false, Some(&t)));
        assert!(!is_opening_letter(Key::Talk, false, true, Some(&InputEvent::Char('h'))));
        assert!(!is_opening_letter(Key::Talk, false, true, None));
        assert!(!is_opening_letter(Key::Act, false, true, Some(&t)));
    }

    #[test]
    fn a_draft_wraps_after_a_space_and_the_rows_join_end_to_start() {
        let font = pane::Font::proportional();
        let text: Vec<char> = "the grain is late again this week and the cart has not come".chars().collect();
        assert_eq!(draft_rows(&font, &[], 100), vec![(0, 0)]);
        let one = draft_rows(&font, &text, 10_000);
        assert_eq!(one, vec![(0, text.len())]);
        let rows = draft_rows(&font, &text, 90);
        assert!(rows.len() > 2);
        assert_eq!((rows[0].0, rows.last().unwrap().1), (0, text.len()));
        for w in rows.windows(2) {
            assert_eq!(w[0].1, w[1].0);
        }
        for &(a, b) in &rows {
            let w: i32 = text[a..b].iter().map(|&c| font.advance_as(c, Role::Body)).sum();
            assert!(w <= 90, "a row of {w} px");
            // A break falls after a space where the row had one.
            if b < text.len() && text[a..b].contains(&' ') {
                assert_eq!(text[b - 1], ' ');
            }
        }
        // A word wider than the row is cut where it stands.
        let long: Vec<char> = "x".repeat(60).chars().collect();
        assert!(draft_rows(&font, &long, 50).len() > 1);
    }

    // ---- packets 1G1 to 1G6: the keyboard, the head, the dots, the names ----

    use crate::known::How;
    use crate::{parse_options, session};

    /// A living game with the player one tile from an outdoor townsperson, the name not learnt.
    fn beside_someone() -> (Game, PersonId) {
        let mut g = session(&parse_options(&[]), false);
        g.hints_on = false;
        let a = (0..g.player.0).map(PersonId).find(|&p| g.sim.bodies()[p.index()].inside.is_none()).expect("nobody is outdoors");
        let at = g.tile_of(a);
        g.x = (at.x + 1) * g.tile + g.tile / 2;
        g.y = at.y * g.tile + g.tile / 2;
        g.sim.set_player(g.player_tile());
        (g, a)
    }

    fn first_name(g: &Game, p: PersonId) -> String {
        g.sim.world().person(p).name.split(' ').next().unwrap().to_string()
    }

    #[test]
    fn tab_leaves_the_box_and_keeps_the_draft_and_esc_drops_it() {
        let (mut g, _) = beside_someone();
        g.open_line();
        for c in "Hello th".chars() {
            g.typed(c);
        }
        assert!(key(&mut g, Key::Menu, true));
        assert!(!typing(&g), "Tab leaves the box");
        assert_eq!(g.say.editor.text(), "Hello th", "the draft is kept");
        // T opens the box again on the same draft.
        g.open_line();
        assert!(typing(&g));
        assert_eq!(g.say.editor.text(), "Hello th");
        assert!(key(&mut g, Key::Cancel, true));
        assert_eq!(g.say.editor.text(), "", "Esc drops it");
    }

    #[test]
    fn up_recalls_the_lines_sent_and_down_walks_back_to_an_empty_box() {
        let (mut g, _) = beside_someone();
        for line in ["Good day.", "Any bread?"] {
            g.open_line();
            for c in line.chars() {
                g.typed(c);
            }
            g.typed('\r');
            assert!(!typing(&g) && g.say.editor.text().is_empty());
        }
        g.open_line();
        assert!(key(&mut g, Key::Up, true));
        assert_eq!(g.say.editor.text(), "Any bread?", "Up recalls the last line sent");
        assert!(key(&mut g, Key::Up, true));
        assert_eq!(g.say.editor.text(), "Good day.");
        assert!(key(&mut g, Key::Up, true));
        assert_eq!(g.say.editor.text(), "Good day.", "no line before the first");
        assert!(key(&mut g, Key::Down, true));
        assert_eq!(g.say.editor.text(), "Any bread?");
        assert!(key(&mut g, Key::Down, true));
        assert_eq!(g.say.editor.text(), "", "past the newest the box is empty");
        // The same line twice is kept once.
        g.say.editor.set("Any bread?");
        g.typed('\r');
        g.open_line();
        key(&mut g, Key::Up, true);
        key(&mut g, Key::Up, true);
        assert_eq!(g.say.editor.text(), "Good day.");
    }

    #[test]
    fn shift_does_not_change_enter_and_a_call_is_the_slash_command() {
        let (mut g, a) = beside_someone();
        // The run key held when T is pressed is let go of: a line typed after it is a plain say.
        g.set_running(true);
        g.open_line();
        assert!(!g.running);
        assert!(!g.say.to.is_some_and(|p| p != a));
        for c in "Hello there".chars() {
            g.typed(c);
        }
        g.typed('\r');
        let said = g.life.chat().emissions().last().expect("an emission").volume;
        assert_eq!(said, Volume::Say, "Enter says");
        g.open_line();
        for c in "/c Help!".chars() {
            g.typed(c);
        }
        assert_eq!(head_of(&g), "Call:");
        g.typed('\r');
        assert_eq!(g.life.chat().emissions().last().unwrap().volume, Volume::Call);
    }

    #[test]
    fn the_head_says_who_hears_and_follows_a_typed_name() {
        let (mut g, a) = beside_someone();
        let name = first_name(&g, a);
        g.open_line();
        // Nobody named: the head counts who is in reach.
        let near = slash::in_reach_count(&g);
        assert!(near >= 1);
        assert_eq!(head_of(&g), format!("To {near} near:"));
        // The name is not learnt yet: it names nobody.
        for c in format!("{name}, hello").chars() {
            g.typed(c);
        }
        assert_eq!(addressee(&g), None);
        g.known.introduce(a, How::Greeted, 0);
        assert_eq!(addressee(&g), Some(a));
        assert_eq!(head_of(&g), format!("To {name}:"));
        // The head follows the typing: with the name gone it counts again.
        for _ in 0..name.chars().count() + 2 {
            g.typed('\u{8}');
        }
        for c in "hello".chars() {
            g.typed(c);
        }
        assert_eq!(head_of(&g), format!("To {near} near:"));
        // A whisper goes to the one it names alone; a command that names nobody is for nobody.
        g.say.editor.take();
        for c in "/w Nobody psst".chars() {
            g.typed(c);
        }
        assert_eq!(head_of(&g), "To nobody:");
    }

    #[test]
    fn the_box_opened_on_a_person_shows_them_on_the_head_and_the_card() {
        let (mut g, a) = beside_someone();
        g.known.introduce(a, How::Greeted, 0);
        g.open_line_to(a);
        assert_eq!(addressee(&g), Some(a));
        assert_eq!(head_of(&g), format!("To {}:", first_name(&g, a)));
        assert_eq!(crate::side::focus::target(&g), Some(crate::game::Target::Person(a)), "the card shows the person talked to");
        // A person who walked out of reach is no longer who the line is for.
        g.x += (slash::REACH_TILES + 3) * g.tile;
        g.sim.set_player(g.player_tile());
        assert!(!slash::in_reach(&g, a));
        assert_eq!(addressee(&g), None);
        assert_ne!(crate::side::focus::target(&g), Some(crate::game::Target::Person(a)));
    }

    #[test]
    fn nobody_turns_to_look_lines_in_the_stream_after_a_line_is_said() {
        let (mut g, _) = beside_someone();
        g.open_line();
        for c in "Hello there".chars() {
            g.typed(c);
        }
        g.typed('\r');
        for _ in 0..200 {
            g.step();
        }
        assert!(g.lines.today().iter().all(|l| !l.text.contains("turn to look") && !l.text.contains("turns to look")));
        let chat = crate::side::chat::model(&g);
        assert!(chat.threads().iter().flat_map(|t| &t.lines).all(|l| !l.text.starts_with("Saw")));
    }

    #[test]
    fn a_reply_to_the_player_is_plain_ink_and_whispers_and_calls_are_marked() {
        use pane::chat::Source as S;
        let (mut g, a) = beside_someone();
        let day = g.sim.now().day() as u32;
        let me = g.player;
        let push = |g: &mut Game, second: u32, source: Source, who: PersonId, text: &str| {
            g.lines.push(crate::lines::Line { day, second, thread: Thread::Here, source, speaker: Some(who), text: text.into(), claim: None });
        };
        push(&mut g, 10, Source::Said, me, "whisper to Kan: psst");
        push(&mut g, 20, Source::Said, me, "call: Help!");
        push(&mut g, 30, Source::Heard, a, "Good day to you.");
        push(&mut g, 40, Source::Heard, a, "The weather is turning.");
        g.hearing.speech.mark_reply_for_test(day, 30, a);
        let chat = crate::side::chat::model(&g);
        let lines = &chat.threads()[0].lines;
        assert_eq!(lines.iter().map(|l| l.source).collect::<Vec<_>>(), [S::Said, S::Called, S::Told, S::Overheard]);
        assert!(lines[0].text.starts_with("whisper to Kan: "), "a whisper is marked by its channel");
    }

    #[test]
    fn a_pending_reply_shows_three_dots_over_the_villager_until_one_speaks() {
        let (mut g, a) = beside_someone();
        g.known.introduce(a, How::Greeted, 0);
        g.open_line_to(a);
        for c in "Hello, do you have bread today?".chars() {
            g.typed(c);
        }
        g.typed('\r');
        let mut frame = crate::screen::test_frame();
        let mut seen = false;
        let mut due = 0;
        for _ in 0..400 {
            if g.life.chat().reply_pending(g.player) && g.say.waiting.contains(&a) {
                due += 1;
                let c = present::canvas::Canvas::new(&mut frame);
                let boxes = crate::bubbles::rects(&c, &g, g.camera());
                let (x, y) = g.feet(a);
                let (cx, cy) = g.camera();
                seen |= boxes.iter().any(|b| (b.0..b.0 + b.2 + 40).contains(&(x - cx)) && b.1 + b.3 <= y - cy);
            }
            g.step();
        }
        assert!(due > 0, "no reply was due to the line");
        assert!(seen, "a reply was due for {due} frames and no dots were placed over the villager");
    }

    #[test]
    fn a_name_a_villager_says_in_the_players_hearing_makes_the_stranger_named() {
        let (mut g, a) = beside_someone();
        let name = first_name(&g, a);
        assert!(!g.known.named(a) && !g.known.recognised(a));
        // A line that names someone else, said to the player, is told: the name is heard, the face not tied.
        let other = (0..g.player.0).map(PersonId).find(|&p| p != a && first_name(&g, p) != name).unwrap();
        let other_name = first_name(&g, other);
        g.learn_names(a, &format!("Have you met {other_name}? A good baker."), true, true);
        assert!(g.known.named(other) && !g.known.recognised(other));
        assert_eq!(g.known.get(other).unwrap().name.unwrap().how, How::Told(a));
        // The speaker's own name, said near and seen, is learnt with the face.
        g.learn_names(a, &format!("My name is {name}."), true, true);
        assert!(g.known.named(a) && g.known.recognised(a), "the stranger is named");
        // A word that opens a sentence is not a name unless a comma follows it.
        let (mut h, b) = beside_someone();
        let n = first_name(&h, b);
        h.learn_names(b, &format!("{n} you say"), false, true);
        assert!(!h.known.named(b), "an opening word is not a name");
        h.learn_names(b, &format!("{n}, come in."), false, true);
        assert!(h.known.named(b));
    }

    #[test]
    fn a_villager_who_says_their_name_in_the_players_hearing_becomes_named_end_to_end() {
        let (mut g, a) = beside_someone();
        let name = first_name(&g, a);
        assert!(!g.known.named(a));
        g.sync_known();
        g.sync_stand();
        let at = g.tile_of(a);
        let from = Stand { who: a, place: g.sim.bodies()[a.index()].inside, tile: at };
        let id = g.life.next_line_id();
        let utter = Utter { id, speaker: a, from, text: format!("Good day to you. My name is {name}."), volume: Volume::Say, to: None };
        {
            let mut cx = Ctx { sim: &mut g.sim, soc: &mut g.soc, board: &mut g.board };
            g.life.say(utter, &mut cx);
        }
        g.project_speech();
        assert!(g.known.named(a), "the villager said their name aloud beside the player");
    }
}
