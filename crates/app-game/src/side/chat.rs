//! The chat in the side: today's lines from the record of what the character heard,
//! said, read and saw, in threads, each speaker worded as the character knows them.
//!
//! What the side remembers of its own (which line of each thread the player has had
//! open, how far the lines are scrolled, the wheel not yet used) lives in `State` on
//! `Game`, in no hash and read by no rule.

use std::cell::{Cell, OnceCell, RefCell};
use std::collections::HashMap;

use crate::game::Game;
use crate::lines::{Line, Source, Thread};
use kernel::PersonId;
use know::claim::Claim;
use pane::chat::{self, Chat, ThreadId};
use pane::model::Composer;

/// Thread ids of group conversations are kept apart from those of people by this bit.
const GROUP: u32 = 1 << 31;

/// What the chat keeps between frames.
#[derive(Debug)]
pub(crate) struct State {
    /// How many lines of each thread of the record the player has had in view.
    seen: RefCell<Vec<(Thread, usize)>>,
    /// How far back from the newest line the open thread is scrolled.
    pub(crate) scroll: Cell<i32>,
    /// The thread the scroll belongs to.
    shown: Cell<Option<Thread>>,
    /// Wheel steps not yet given to the chat.
    wheel: Cell<i32>,
    /// The thread chosen by Left and Right while the chat has the keys; forgotten when it
    /// gives them up (`composer::sync`).
    pub(crate) pick: Cell<Option<Thread>>,
    /// How many lines the stream had when it was last drawn (see `anchor`).
    stream: Cell<usize>,
    /// The letter-by-letter effect for villagers' lines (`--typewriter`); off unless asked for.
    pub(crate) typewriter: Cell<bool>,
    /// The typed-out line: how many lines the record had, how many frames the newest has been
    /// coming, and whether it is complete (a key or a click completes it).
    typing: Cell<(usize, u32, bool)>,
    /// The newest words of each person who spoke lately, with the steps since: their portrait says them.
    voices: RefCell<Vec<(PersonId, String, u32)>>,
}

/// Steps after which a line is over for the portraits, however long it was.
const VOICE_STEPS: u32 = 1800;

impl Default for State {
    fn default() -> Self {
        State {
            seen: RefCell::default(),
            scroll: Cell::new(0),
            shown: Cell::new(None),
            wheel: Cell::new(0),
            pick: Cell::new(None),
            stream: Cell::new(0),
            typewriter: Cell::new(false),
            // No line is typed out for what was there before the first frame.
            typing: Cell::new((usize::MAX, 0, true)),
            voices: RefCell::default(),
        }
    }
}

/// Frames of the game for each letter of a line that is being typed out.
pub(crate) const FRAMES_PER_LETTER: u32 = 2;

impl State {
    /// Remembers wheel steps for the next time the side is drawn.
    pub(crate) fn add_wheel(&self, steps: i32) {
        self.wheel.set(self.wheel.get().saturating_add(steps));
    }

    /// The wheel steps since the last frame drawn, taken.
    pub(crate) fn take_wheel(&self) -> i32 {
        self.wheel.replace(0)
    }

    /// Keeps the view where it is when a line comes while the player is scrolled back: the
    /// scroll counts from the newest line, so it grows with the stream. At the bottom (0) the
    /// view stays on the newest line and so follows the new one.
    pub(crate) fn anchor(&self, n: usize, scroll: &mut i32) {
        let before = self.stream.replace(n);
        if *scroll > 0 && n > before && before > 0 {
            *scroll += (n - before) as i32;
        }
    }

    /// One frame of the game: starts the effect when a villager's line has come, and
    /// advances it.
    pub(crate) fn tick(&self, lines: &crate::lines::Lines) {
        let today = lines.today();
        let (n, frames, done) = self.typing.get();
        self.voices.borrow_mut().retain_mut(|v| {
            v.2 += 1;
            v.2 < VOICE_STEPS
        });
        if n < today.len() {
            for l in &today[n..] {
                if let (Some(who), Source::Said | Source::Heard) = (l.speaker, l.source) {
                    let words = if is_call(&l.text) { l.text.split_once(": ").map_or("", |w| w.1) } else { &l.text };
                    let mut voices = self.voices.borrow_mut();
                    voices.retain(|v| v.0 != who);
                    voices.push((who, words.to_string(), 0));
                }
            }
        }
        if today.len() == n {
            self.typing.set((n, frames.saturating_add(1), done));
        } else {
            let new = today.len() > n && n != usize::MAX;
            let villager = today.last().is_some_and(|l| l.source == Source::Heard && l.speaker.is_some() && !is_call(&l.text));
            self.typing.set((today.len(), 0, !(new && villager)));
        }
    }

    /// Any key or click: the line being typed is whole at once.
    pub(crate) fn skip(&self) {
        let (n, frames, _) = self.typing.get();
        self.typing.set((n, frames, true));
    }

    /// Runs `f` on the newest words of `who` and the steps since they came, when they spoke lately.
    pub(crate) fn with_voice<R>(&self, who: PersonId, f: impl FnOnce(Option<(&str, u64)>) -> R) -> R {
        let voices = self.voices.borrow();
        f(voices.iter().find(|v| v.0 == who).map(|v| (v.1.as_str(), u64::from(v.2))))
    }

    /// How many letters of the newest line show, when it is being typed out.
    fn letters(&self) -> Option<usize> {
        let (_, frames, done) = self.typing.get();
        (self.typewriter.get() && !done).then(|| 1 + (frames / FRAMES_PER_LETTER) as usize)
    }

    pub(super) fn seen_of(&self, t: Thread) -> usize {
        self.seen.borrow().iter().find(|s| s.0 == t).map_or(0, |s| s.1)
    }

    /// The thread `open` is on show: the scroll starts again when it is another one.
    pub(crate) fn show(&self, open: Thread) {
        if self.shown.get() != Some(open) {
            self.shown.set(Some(open));
            self.scroll.set(0);
        }
    }

    /// Every line of the open thread is now in view.
    pub(crate) fn see(&self, g: &Game, open: Thread) {
        let n = g.lines.in_thread(open).count();
        let mut seen = self.seen.borrow_mut();
        match seen.iter_mut().find(|s| s.0 == open) {
            Some(s) => s.1 = n,
            None => seen.push((open, n)),
        }
    }
}

/// How the character calls a speaker: "You", a name tied to a face, or what can be seen.
pub(crate) fn speaker(g: &Game, who: PersonId) -> String {
    if who == g.player {
        "You".to_string()
    } else {
        g.known.short_label(g.sim.world(), who)
    }
}

/// The chat's thread for a thread of the record, and its title.
fn thread(g: &Game, t: Thread) -> (ThreadId, String) {
    match t {
        Thread::Here => (ThreadId::Here, String::new()),
        Thread::Person(p) => (ThreadId::Person(p.0), speaker(g, p)),
        Thread::Group(id) => (ThreadId::Person(GROUP | id), "Group".to_string()),
        Thread::Board => (ThreadId::Board, String::new()),
        Thread::Hints => (ThreadId::Hints, String::new()),
    }
}

/// The thread the chat has open: one chosen by hand, else the one of the person or group
/// in talk, else the one of the newest line.
pub(crate) fn open_thread(g: &Game) -> Thread {
    if let Some(t) = g.side.pick.get() {
        return t;
    }
    if let Some(c) = &g.conv {
        let t = c.group_id.map_or(Thread::Person(c.who), Thread::Group);
        if g.lines.in_thread(t).next().is_some() {
            return t;
        }
    }
    g.lines.today().last().map_or(Thread::Here, |l| l.thread)
}

/// The thread of the record for a thread of the chat: the inverse of `thread`.
fn record_thread(id: ThreadId) -> Thread {
    match id {
        ThreadId::Here => Thread::Here,
        ThreadId::Person(n) if n & GROUP != 0 => Thread::Group(n & !GROUP),
        ThreadId::Person(n) => Thread::Person(PersonId(n)),
        ThreadId::Board => Thread::Board,
        ThreadId::Hints => Thread::Hints,
    }
}

/// Left or Right while the chat has the keys: the thread before or after the open one,
/// in the chat's order, round again at the ends.
pub(crate) fn step_thread(g: &Game, by: i32) {
    let c = model(g);
    let ids: Vec<ThreadId> = c.threads().iter().map(|t| t.id).collect();
    let n = ids.len() as i32;
    let at = ids.iter().position(|&t| t == c.opened().id).unwrap_or(0) as i32;
    let to = ids[(at + by).rem_euclid(n.max(1)) as usize];
    g.side.pick.set(Some(record_thread(to)));
}

/// The rows of the journal page a claim the character holds stands at: the page lists the
/// register and a tale first, then beliefs newest first (`book.rs`). Made once a model, and only
/// when a line with a claim asks.
#[derive(Default)]
struct Entries<'a>(OnceCell<HashMap<&'a Claim, u32>>);

impl<'a> Entries<'a> {
    /// The row of a line's claim: the view is compared with the claims held (`Claim`'s `==` is the view's).
    fn row(&self, g: &'a Game, claim: &Claim) -> Option<u32> {
        let rows = self.0.get_or_init(|| {
            let mut held: Vec<&know::Held> = g.soc.minds.held_of(g.player).iter().collect();
            held.sort_by(|a, b| (b.acquired, &b.claim).cmp(&(a.acquired, &a.claim)));
            let before = usize::from(g.winter.is_some()) + usize::from(g.life.tales.heard(g.player).is_some());
            let mut rows = HashMap::with_capacity(held.len());
            for (i, h) in held.into_iter().enumerate() {
                rows.entry(&h.claim).or_insert((before + i) as u32);
            }
            rows
        });
        rows.get(claim).copied()
    }
}

/// The journal entry of the line nearest the foot of the open thread's view that has one:
/// what Enter opens while the chat has the keys.
pub(crate) fn entry_in_view(g: &Game) -> Option<u32> {
    let c = model(g);
    let lines = &c.opened().lines;
    let end = lines.len().saturating_sub(g.side.scroll.get().max(0) as usize);
    lines[..end].iter().rev().find_map(|l| l.entry)
}

/// The chat thread a line of the dock's stream lands in. What was read joins Here, so the
/// stream is one list in the order of the record; a hint is not in the stream at all.
fn target(t: Thread, source: chat::Source) -> Thread {
    match source {
        chat::Source::Overheard | chat::Source::Read => Thread::Here,
        chat::Source::Hint => Thread::Hints,
        _ => t,
    }
}

/// Whether a line was called out, by the player or by someone heard: the line's text starts
/// with its channel, "call: " or "call to NAME: " (`say::channel`).
fn is_call(text: &str) -> bool {
    text.starts_with("call: ") || text.starts_with("call to ")
}

/// How the chat shows a line of the record: who said it and to whom.
fn source_of(g: &Game, l: &Line) -> chat::Source {
    match (l.source, l.thread) {
        (Source::Said | Source::Heard, _) if is_call(&l.text) => chat::Source::Called,
        (Source::Said, _) => chat::Source::Said,
        (Source::Read, _) => chat::Source::Read,
        (Source::Saw, _) => chat::Source::Seen,
        (Source::Hint, _) => chat::Source::Hint,
        // A reply to the player is told in plain ink; talk between others is overheard, dimmed.
        (Source::Heard, Thread::Here) if l.speaker.is_some_and(|p| g.hearing.speech.was_to_me(l.day, l.second, p)) => chat::Source::Told,
        (Source::Heard, Thread::Here) | (Source::TooFar, _) => chat::Source::Overheard,
        (Source::Heard, _) => chat::Source::Told,
    }
}

/// One line of the record as the chat shows it. A talk too far to make out has no words.
fn line<'a>(g: &'a Game, entries: &Entries<'a>, l: &Line) -> (chat::Line, chat::Source) {
    let source = source_of(g, l);
    // The mark of the source is two letters; the words say it plainly where the speaker does not.
    // What the font cannot draw shows as its fallback glyph; the record keeps the text as it was typed.
    let words = super::say::shown(&l.text);
    let text = match l.source {
        Source::TooFar => "(too far to hear)".to_string(),
        Source::Read => format!("Read: {words}"),
        _ => words,
    };
    let line = chat::Line {
        day: super::status::day_number(g, u64::from(l.day)),
        minute: (l.second / 60).min(u16::MAX as u32) as u16,
        speaker: l.speaker.map_or(String::new(), |p| speaker(g, p)),
        text,
        source,
        entry: l.claim.as_ref().filter(|_| l.source != Source::TooFar).and_then(|c| entries.row(g, c)),
        who: l.speaker.filter(|&p| p == g.player || g.known.named(p)).map(|p| p.0),
    };
    (line, source)
}

/// One run of the record as the chat words it, its speaker's portrait given to `c`. `newest` is the
/// last run of the day: a villager's comes letter by letter when the effect is on.
fn worded<'a>(g: &'a Game, c: &mut Chat, entries: &Entries<'a>, l: &Line, repeats: u32, newest: bool) -> (chat::Line, chat::Source) {
    let (mut shown, source) = line(g, entries, l);
    if newest && matches!(source, chat::Source::Told | chat::Source::Overheard) {
        if let Some(k) = g.side.letters() {
            shown.text = shown.text.chars().take(k).collect();
        }
    }
    if let Some(who) = shown.who.filter(|&w| c.portrait(w).is_none()) {
        c.set_portrait(who, crate::figures::chip(g.portraits, &crate::figures::of(g, PersonId(who)), crate::figures::seed_of(PersonId(who)), 10));
    }
    if repeats > 1 {
        shown.text = format!("{} x{repeats}", shown.text);
    }
    (shown, source)
}

/// Whether a run is a line of the thread Here: every line but one of the board that was not read.
fn in_stream(g: &Game, l: &Line) -> bool {
    !matches!(l.thread, Thread::Board | Thread::Hints) || target(l.thread, source_of(g, l)) == Thread::Here
}

/// The stream as a frame draws it: the thread Here of `model` alone, found once and worded only
/// as far back as is shown. The other threads, and so the marks of the unread, are not built.
pub(crate) struct Stream<'a> {
    all: Vec<(&'a Line, u32, usize)>,
    /// The runs of `all` that are lines of Here.
    here: Vec<usize>,
}

impl<'a> Stream<'a> {
    pub(crate) fn of(g: &'a Game) -> Stream<'a> {
        let all = runs(g.lines.today());
        let here = (0..all.len()).filter(|&i| in_stream(g, all[i].0)).collect();
        Stream { all, here }
    }

    /// How many lines the whole stream has, the line for earlier days among them; none is worded.
    pub(crate) fn len(&self, g: &Game) -> usize {
        usize::from(g.lines.earlier().iter().any(|e| e.1 > 0)) + self.here.len()
    }

    /// The last `tail` lines of the stream, in a chat with Here open.
    pub(crate) fn tail(&self, g: &'a Game, tail: usize) -> Chat {
        super::frame::count(super::frame::Built::Chat);
        let mut c = Chat::new();
        if self.here.len() < tail {
            if let Some(first) = earlier(g) {
                c.push(ThreadId::Here, "", first);
            }
        }
        let entries = Entries::default();
        for &at in &self.here[self.here.len().saturating_sub(tail)..] {
            let (l, repeats, _) = self.all[at];
            let (shown, _) = worded(g, &mut c, &entries, l, repeats, at + 1 == self.all.len());
            c.push_in(ThreadId::Here, "", shown);
        }
        c
    }
}

/// What stands first in Here when days before today were folded away.
fn earlier(g: &Game) -> Option<chat::Line> {
    let n: u32 = g.lines.earlier().iter().map(|e| e.1).sum();
    (n > 0).then(|| chat::Line {
        day: g.lines.today().first().map_or(0, |l| super::status::day_number(g, u64::from(l.day))),
        minute: 0,
        speaker: String::new(),
        text: format!("Earlier days: {n} {}; see the journal", if n == 1 { "line" } else { "lines" }),
        source: chat::Source::Happened,
        entry: None,
        who: None,
    })
}

/// A thread to open so that a line for `to` counts as new: any other than `to` (and than Here,
/// whose copy of a person's line would not count then) with nothing new that opening would clear.
fn quiet(c: &Chat, to: ThreadId) -> ThreadId {
    let person = matches!(to, ThreadId::Person(_));
    c.threads()
        .iter()
        .find(|t| t.id != to && !(person && t.id == ThreadId::Here) && t.unread == 0)
        .map_or(ThreadId::Hints, |t| t.id)
}

/// Whether `b` repeats `a`: the same speaker said the same words the same way in the same
/// game hour of the same thread.
fn repeats(a: &Line, b: &Line) -> bool {
    a.speaker.is_some()
        && a.speaker == b.speaker
        && a.thread == b.thread
        && a.source == b.source
        && a.text == b.text
        && a.day == b.day
        && a.second / 3600 == b.second / 3600
}

/// The lines of today with each run of consecutive repeats (see `repeats`) as one: the first
/// line, how many there were, and the index in its thread of the run's last line. The record
/// stays whole; only what is shown collapses. A different line of the thread ends a run.
fn runs(lines: &[Line]) -> Vec<(&Line, u32, usize)> {
    let mut out: Vec<(&Line, u32, usize)> = Vec::new();
    // For each thread: how many lines it has had, and the run its latest line is in.
    let mut seen: Vec<(Thread, usize, usize)> = Vec::new();
    for l in lines.iter().filter(|l| l.source != Source::Hint) {
        let at = match seen.iter().position(|s| s.0 == l.thread) {
            Some(i) => i,
            None => {
                seen.push((l.thread, 0, usize::MAX));
                seen.len() - 1
            }
        };
        let n = seen[at].1;
        seen[at].1 += 1;
        match out.get_mut(seen[at].2) {
            Some(run) if repeats(run.0, l) => {
                run.1 += 1;
                run.2 = n;
            }
            _ => {
                out.push((l, 1, n));
                seen[at].2 = out.len() - 1;
            }
        }
    }
    out
}

/// Today's threads and lines. A thread has a mark when it holds lines the player has not
/// had open; the open thread (see `open_thread`) never has one. The dock shows the thread
/// Here alone, which holds every line said, heard and read, in the order of the record; hints
/// are left out (the hint card shows them).
///
/// The widget keeps its threads in the order of first contact (Here, people, Board, Hints).
pub(crate) fn model(g: &Game) -> Chat {
    let mut c = Chat::new();
    if let Some(first) = earlier(g) {
        c.push(ThreadId::Here, "", first);
    }
    let entries = Entries::default();
    let all = runs(g.lines.today());
    for (at, &(l, repeats, n)) in all.iter().enumerate() {
        let (shown, source) = worded(g, &mut c, &entries, l, repeats, at + 1 == all.len());
        let (id, title) = thread(g, target(l.thread, source));
        let to = id;
        // The widget counts a line as new in every thread but the open one, so the open one
        // is chosen to make this line count, or not, as the player has seen it.
        let seen = n < g.side.seen_of(l.thread);
        let known = c.threads().iter().any(|t| t.id == to);
        let apart = if seen && known { to } else if seen { ThreadId::Here } else { quiet(&c, to) };
        c.open(apart);
        c.push_in(id, &title, shown);
        if seen {
            // A thread made by this line could not be opened before it.
            c.open(to);
        }
    }
    c.open(thread(g, open_thread(g)).0);
    c
}

/// Lines a page of PageUp or PageDown moves the stream by.
pub(crate) const PAGE_LINES: i32 = 8;

/// PageUp (`down` false) or PageDown (`down` true) while the chat is open or has the keys: the
/// stream moves back or forward by a page. The widget keeps the view within its lines when drawn.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn page(g: &Game, down: bool) {
    let by = if down { -PAGE_LINES } else { PAGE_LINES };
    g.side.scroll.set((g.side.scroll.get() + by).max(0));
}

/// The composer: nothing to choose while nobody is in talk, only how to begin one.
pub(crate) fn composer(_g: &Game) -> Composer {
    Composer { options: Vec::new(), chosen: 0, hint: "T to talk".to_string() }
}

#[cfg(test)]
mod tests;
