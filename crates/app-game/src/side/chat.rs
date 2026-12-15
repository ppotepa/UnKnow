//! The chat in the side: today's lines from the record of what the character heard,
//! said, read and saw, in threads, each speaker worded as the character knows them.
//!
//! What the side remembers of its own (which line of each thread the player has had
//! open, how far the lines are scrolled, the wheel not yet used) lives in `State` on
//! `Game`, in no hash and read by no rule.

use std::cell::{Cell, RefCell};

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
}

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

    /// How many letters of the newest line show, when it is being typed out.
    fn letters(&self) -> Option<usize> {
        let (_, frames, done) = self.typing.get();
        (self.typewriter.get() && !done).then(|| 1 + (frames / FRAMES_PER_LETTER) as usize)
    }

    fn seen_of(&self, t: Thread) -> usize {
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
/// register and a tale first, then beliefs newest first (`book.rs`).
struct Entries {
    held: Vec<Claim>,
    before: usize,
}

impl Entries {
    fn of(g: &Game) -> Entries {
        let mut held: Vec<&know::Held> = g.soc.minds.held_of(g.player).iter().collect();
        held.sort_by(|a, b| (b.acquired, &b.claim).cmp(&(a.acquired, &a.claim)));
        let before = usize::from(g.winter.is_some()) + usize::from(g.life.tales.heard(g.player).is_some());
        Entries { held: held.into_iter().map(|h| h.claim.clone()).collect(), before }
    }

    /// The row of a line's claim: the view is compared with the claims held (`Claim`'s `==` is the view's).
    fn row(&self, claim: &know::claim::Claim) -> Option<u32> {
        self.held.iter().position(|c| c == claim).map(|i| (self.before + i) as u32)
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

/// One line of the record as the chat shows it. A talk too far to make out has no words.
fn line(g: &Game, entries: &Entries, l: &Line) -> (chat::Line, chat::Source) {
    let source = match (l.source, l.thread) {
        (Source::Said | Source::Heard, _) if is_call(&l.text) => chat::Source::Called,
        (Source::Said, _) => chat::Source::Said,
        (Source::Read, _) => chat::Source::Read,
        (Source::Saw, _) => chat::Source::Seen,
        (Source::Hint, _) => chat::Source::Hint,
        // A reply to the player is told in plain ink; talk between others is overheard, dimmed.
        (Source::Heard, Thread::Here) if l.speaker.is_some_and(|p| g.hearing.speech.was_to_me(l.day, l.second, p)) => chat::Source::Told,
        (Source::Heard, Thread::Here) | (Source::TooFar, _) => chat::Source::Overheard,
        (Source::Heard, _) => chat::Source::Told,
    };
    // The mark of the source is two letters; the words say it plainly where the speaker does not.
    // What the font cannot draw shows as its fallback glyph; the record keeps the text as it was typed.
    let words = super::say::shown(&l.text);
    let text = match l.source {
        Source::TooFar => "(too far to hear)".to_string(),
        Source::Read => format!("Read: {words}"),
        _ => words,
    };
    let line = chat::Line {
        day: l.day + 1,
        minute: (l.second / 60).min(u16::MAX as u32) as u16,
        speaker: l.speaker.map_or(String::new(), |p| speaker(g, p)),
        text,
        source,
        entry: l.claim.as_ref().filter(|_| l.source != Source::TooFar).and_then(|c| entries.row(c)),
        who: l.speaker.filter(|&p| p == g.player || g.known.named(p)).map(|p| p.0),
    };
    (line, source)
}

/// What stands first in Here when days before today were folded away.
fn earlier(g: &Game) -> Option<chat::Line> {
    let n: u32 = g.lines.earlier().iter().map(|e| e.1).sum();
    (n > 0).then(|| chat::Line {
        day: g.lines.today().first().map_or(0, |l| l.day + 1),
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
    let entries = Entries::of(g);
    let all = runs(g.lines.today());
    for (at, &(l, repeats, n)) in all.iter().enumerate() {
        let (mut shown, source) = line(g, &entries, l);
        // The newest line of a villager comes letter by letter when the effect is on.
        if at + 1 == all.len() && matches!(source, chat::Source::Told | chat::Source::Overheard) {
            if let Some(k) = g.side.letters() {
                shown.text = shown.text.chars().take(k).collect();
            }
        }
        if let Some(who) = shown.who.filter(|&w| c.portrait(w).is_none()) {
            let (look, expression) = if who == g.player.0 { (g.look, g.player_tension.expression()) } else { (g.sim.world().person(PersonId(who)).look, g.sim.tension(PersonId(who)).expression()) };
            c.set_portrait(who, super::focus::chip(look, crate::view::face(expression)));
        }
        if repeats > 1 {
            shown.text = format!("{} x{repeats}", shown.text);
        }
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
mod tests {
    use know::fx::FrameForms;
    use super::*;
    use kernel::PersonId;
    use world::Params;

    fn game() -> Game {
        let mut g = Game::new(&Params { seed: 1, size: 44, people: 16, ..Params::default() }, 32);
        g.sim.advance(6 * 3600);
        g.screen = crate::screen::Screen::from_table(crate::screen::TABLE).unwrap();
        g
    }

    fn said(g: &mut Game, t: Thread, s: Source, who: Option<PersonId>, text: &str) {
        g.note_line(t, s, who, text.to_string(), None);
    }

    fn marked(c: &Chat) -> Vec<ThreadId> {
        c.threads().iter().filter(|t| t.unread > 0).map(|t| t.id).collect()
    }

    fn ids(c: &Chat) -> Vec<ThreadId> {
        c.threads().iter().map(|t| t.id).collect()
    }

    #[test]
    fn threads_come_in_order_and_only_unseen_ones_carry_a_mark() {
        let mut g = game();
        let (a, b) = (PersonId(1), PersonId(2));
        said(&mut g, Thread::Person(a), Source::Heard, Some(a), "Good day.");
        said(&mut g, Thread::Board, Source::Read, None, "Bread is short.");
        said(&mut g, Thread::Person(b), Source::Heard, Some(b), "Well met.");
        let c = model(&g);
        assert_eq!(ids(&c), [ThreadId::Here, ThreadId::Person(1), ThreadId::Person(2), ThreadId::Board, ThreadId::Hints]);
        // Nothing has been had open yet: the newest line's thread is open and has no mark. What was
        // read is in the stream, so Here carries the mark and Board never does.
        assert_eq!(c.opened().id, ThreadId::Person(2));
        assert_eq!(marked(&c), [ThreadId::Here, ThreadId::Person(1)]);
        // Once a thread has been in view its lines no longer count; a later line does.
        for t in [Thread::Person(a), Thread::Board, Thread::Here, Thread::Person(b)] {
            g.side.see(&g, t);
        }
        let c = model(&g);
        assert!(marked(&c).is_empty(), "{:?} {:?}", marked(&c), c.threads().iter().map(|t| (t.id, t.unread, t.lines.len())).collect::<Vec<_>>());
        let me = g.player;
        said(&mut g, Thread::Person(a), Source::Said, Some(me), "And you.");
        let c = model(&g);
        assert_eq!(c.opened().id, ThreadId::Person(1));
        assert!(!marked(&c).contains(&ThreadId::Person(1)), "the open thread never has a mark");
        g.conv = None;
        said(&mut g, Thread::Person(b), Source::Heard, Some(b), "Again.");
        g.side.see(&g, Thread::Person(b));
        let c = model(&g);
        assert_eq!(c.opened().id, ThreadId::Person(2));
        assert!(marked(&c).contains(&ThreadId::Person(1)));
        assert!(!marked(&c).contains(&ThreadId::Person(2)));
    }

    #[test]
    fn a_person_in_talk_has_the_open_thread() {
        let mut g = game();
        let (a, b) = (PersonId(1), PersonId(2));
        said(&mut g, Thread::Person(a), Source::Heard, Some(a), "Good day.");
        said(&mut g, Thread::Person(b), Source::Heard, Some(b), "Well met.");
        assert_eq!(open_thread(&g), Thread::Person(b));
        g.begin_talk(a);
        assert_eq!(open_thread(&g), Thread::Person(a));
        assert_eq!(model(&g).opened().id, ThreadId::Person(1));
    }

    #[test]
    fn an_unknown_speaker_is_never_named_and_a_far_talk_has_no_words() {
        let mut g = game();
        let who = (0..g.player.0).map(PersonId).find(|p| !g.known.named(*p)).unwrap();
        let name = g.sim.world().person(who).name.clone();
        said(&mut g, Thread::Here, Source::TooFar, Some(who), "");
        said(&mut g, Thread::Here, Source::Heard, Some(who), "The well is low.");
        said(&mut g, Thread::Person(who), Source::Heard, Some(who), "Good day.");
        let c = model(&g);
        let all: Vec<&chat::Line> = c.threads().iter().flat_map(|t| t.lines.iter()).collect();
        assert!(all.len() >= 3);
        for l in &all {
            for part in name.split_whitespace() {
                assert!(!l.speaker.split(|ch: char| !ch.is_alphabetic()).any(|w| w == part), "{l:?} names {part}");
            }
        }
        for t in c.threads() {
            for part in name.split_whitespace() {
                assert!(!t.title.split(|ch: char| !ch.is_alphabetic()).any(|w| w == part));
            }
        }
        let far = c.threads()[0].lines.iter().find(|l| l.text.contains("too far")).unwrap();
        assert!(far.text.len() < 24 && !far.text.contains("well"), "{}", far.text);
        // A far line that the record holds with words still shows none.
        let mut h = game();
        h.note_line(Thread::Here, Source::TooFar, Some(who), "secret words".to_string(), None);
        let c = model(&h);
        assert!(c.threads().iter().flat_map(|t| &t.lines).all(|l| !l.text.contains("secret")));
    }

    #[test]
    fn identical_remarks_in_one_hour_show_once_with_a_count_and_a_different_line_splits_the_run() {
        let mut g = game();
        let a = PersonId(1);
        for _ in 0..5 {
            said(&mut g, Thread::Here, Source::Heard, Some(a), "Fine weather.");
        }
        let texts = |g: &Game| -> Vec<String> { model(g).threads()[0].lines.iter().map(|l| l.text.clone()).collect() };
        assert_eq!(texts(&g), ["Fine weather. x5"]);
        said(&mut g, Thread::Here, Source::Heard, Some(a), "Rain soon.");
        said(&mut g, Thread::Here, Source::Heard, Some(a), "Fine weather.");
        said(&mut g, Thread::Here, Source::Heard, Some(a), "Fine weather.");
        assert_eq!(texts(&g), ["Fine weather. x5", "Rain soon.", "Fine weather. x2"]);
        // The record keeps every line.
        assert_eq!(g.lines.today().len(), 8);
        // Another speaker's words are not the same remark.
        said(&mut g, Thread::Here, Source::Heard, Some(PersonId(2)), "Fine weather.");
        assert_eq!(texts(&g).len(), 4);
        // A run is only within one game hour.
        let mut h = game();
        for second in [10, 20, 3700] {
            h.lines.push(Line { day: 0, second, thread: Thread::Here, source: Source::Heard, speaker: Some(a), text: "Hm.".into(), claim: None });
        }
        assert_eq!(texts(&h), ["Hm. x2", "Hm."]);
    }

    #[test]
    fn earlier_days_make_one_line() {
        let mut g = game();
        assert!(model(&g).threads()[0].lines.is_empty());
        for second in [1, 2] {
            g.lines.push(Line { day: 0, second, thread: Thread::Here, source: Source::Saw, speaker: None, text: "x".into(), claim: None });
        }
        g.lines.push(Line { day: 1, second: 1, thread: Thread::Here, source: Source::Saw, speaker: None, text: "y".into(), claim: None });
        let c = model(&g);
        assert_eq!(c.threads()[0].lines[0].text, "Earlier days: 2 lines; see the journal");
        assert_eq!(c.threads()[0].lines.len(), 2);
    }

    /// Forty beliefs of the player's, one per day: the load of the timing below.
    fn forty_beliefs(g: &mut Game) {
        for i in 0..40u32 {
            let claim = world::Frame::new(world::Verb::Flee).agent(world::Ref::Person(PersonId(i % 14 + 1))).on(world::When::Day(i));
            let acquired = g.sim.now();
            g.soc.minds.learn(g.player, know::fx::Belief { claim, confidence: kernel::Unit::from_percent(80), evidence: world::Evidence::Told, teller: None, via: None, hops: 1, acquired, worn: 0 });
        }
    }

    /// The time of the chat's model and of the book's three pages on a game with forty beliefs
    /// (docs/lingua.md 13.5, step 3G1f). Run in release: `cargo test --release -p app-game --features probe -- --ignored --nocapture models_timed`.
    #[test]
    #[ignore]
    fn models_timed_with_forty_beliefs() {
        let mut g = game();
        forty_beliefs(&mut g);
        let mut n = 0;
        let t = std::time::Instant::now();
        for _ in 0..1000 {
            n += model(&g).threads().len();
        }
        eprintln!("chat model, 1000 calls: {:?}", t.elapsed());
        let t = std::time::Instant::now();
        for _ in 0..1000 {
            n += g.journal_entries(560).len() + g.people_entries(560).len() + g.request_entries(560).len();
        }
        eprintln!("book pages, 1000 calls: {:?}", t.elapsed());
        assert!(n > 0);
    }

    /// Draws the side and gives back the frame.
    fn drawn(g: &Game) -> platform::Frame {
        let mut frame = crate::screen::test_frame();
        present::palette::apply(&present::palette::PALETTES[0], &mut frame);
        frame.pixels.fill(250);
        super::super::draw(&mut frame, g);
        frame
    }

    fn lines_rect(g: &Game) -> pane::Rect {
        let placed = crate::screen::solve(g.screen.table, g.screen.frame).unwrap();
        pane::layout::find(&placed, "lines").unwrap().rect
    }

    #[test]
    fn the_wheel_scrolls_the_chat_and_stops_at_the_first_line() {
        let mut g = game();
        for i in 0..30 {
            said(&mut g, Thread::Here, Source::Saw, None, &format!("thing {i}"));
        }
        let r = lines_rect(&g);
        g.pointer.shown = true;
        (g.pointer.x, g.pointer.y) = (r.x + r.w / 2, r.y + r.h / 2);
        drawn(&g);
        assert_eq!(g.side.scroll.get(), 0);
        g.wheel(2);
        drawn(&g);
        assert_eq!(g.side.scroll.get(), 2);
        g.wheel(-1);
        drawn(&g);
        assert_eq!(g.side.scroll.get(), 1);
        for _ in 0..40 {
            g.wheel(5);
            drawn(&g);
        }
        assert_eq!(g.side.scroll.get(), 29, "the first of thirty lines");
        // Another thread starts at the newest line again.
        said(&mut g, Thread::Person(PersonId(1)), Source::Heard, Some(PersonId(1)), "a note");
        drawn(&g);
        assert_eq!(g.side.scroll.get(), 0);
    }

    #[test]
    fn the_stream_is_one_list_in_the_order_of_the_record() {
        let mut g = game();
        let (a, b) = (PersonId(1), PersonId(2));
        said(&mut g, Thread::Here, Source::Heard, Some(a), "Fine weather.");
        said(&mut g, Thread::Person(a), Source::Heard, Some(a), "Good day.");
        said(&mut g, Thread::Board, Source::Read, None, "Bread is short.");
        said(&mut g, Thread::Person(b), Source::Heard, Some(b), "Well met.");
        said(&mut g, Thread::Here, Source::Saw, None, "A cart goes by.");
        let c = model(&g);
        let stream: Vec<&str> = c.threads().iter().find(|t| t.id == ThreadId::Here).unwrap().lines.iter().map(|l| l.text.as_str()).collect();
        assert_eq!(stream, ["Fine weather.", "Good day.", "Read: Bread is short.", "Well met.", "A cart goes by."]);
        // The newest line is in Here, so Here is the open thread.
        assert_eq!(c.opened().id, ThreadId::Here);
    }

    #[test]
    fn no_hint_lines_in_the_dock_stream() {
        let mut g = game();
        said(&mut g, Thread::Hints, Source::Hint, None, "Press H for the hints.");
        said(&mut g, Thread::Here, Source::Saw, None, "A cart goes by.");
        let c = model(&g);
        assert!(c.threads().iter().flat_map(|t| &t.lines).all(|l| !l.text.contains("Press H")), "{:?}", c.threads());
        let stream = &c.threads()[0].lines;
        assert_eq!(stream.len(), 1);
        assert_eq!(stream[0].text, "A cart goes by.");
        // The record keeps the hint; only the dock leaves it out.
        assert!(g.lines.today().iter().any(|l| l.source == Source::Hint));
    }

    #[test]
    fn calls_and_seen_lines_keep_their_own_sources() {
        let mut g = game();
        let me = g.player;
        said(&mut g, Thread::Here, Source::Said, Some(me), "call: Bread is ready!");
        said(&mut g, Thread::Here, Source::Said, Some(me), "Hello.");
        said(&mut g, Thread::Here, Source::Saw, None, "A cart goes by.");
        let c = model(&g);
        let lines = &c.threads()[0].lines;
        assert_eq!(lines.iter().map(|l| l.source).collect::<Vec<_>>(), [chat::Source::Called, chat::Source::Said, chat::Source::Seen]);
        assert_eq!(lines[1].speaker, "You");
    }

    #[test]
    fn page_keys_move_the_stream_by_a_page_and_stop_at_the_newest() {
        let mut g = game();
        for i in 0..30 {
            said(&mut g, Thread::Here, Source::Saw, None, &format!("thing {i}"));
        }
        drawn(&g); // the first draw starts the scroll of this thread at the newest line
        page(&g, false);
        assert_eq!(g.side.scroll.get(), PAGE_LINES);
        page(&g, false);
        assert_eq!(g.side.scroll.get(), 2 * PAGE_LINES);
        page(&g, true);
        assert_eq!(g.side.scroll.get(), PAGE_LINES);
        page(&g, true);
        page(&g, true);
        assert_eq!(g.side.scroll.get(), 0, "never below the newest line");
        for _ in 0..4 {
            page(&g, false);
        }
        drawn(&g);
        assert_eq!(g.side.scroll.get(), 29, "the widget keeps the view on the first of thirty lines");
    }

    fn over_the_lines(g: &mut Game) {
        let r = lines_rect(g);
        g.pointer.shown = true;
        (g.pointer.x, g.pointer.y) = (r.x + r.w / 2, r.y + r.h / 2);
    }

    fn here(g: &Game) -> Vec<String> {
        model(g).threads()[0].lines.iter().map(|l| l.text.clone()).collect()
    }

    #[test]
    fn history_keeps_every_line() {
        let mut g = game();
        for i in 0..150 {
            said(&mut g, Thread::Here, Source::Saw, None, &format!("thing {i}"));
        }
        let all = here(&g);
        assert_eq!(all.len(), 150, "no line is dropped from the history");
        assert_eq!((all[0].as_str(), all[149].as_str()), ("thing 0", "thing 149"));
        // The view can go back to the first line, past what one draw shows at most.
        over_the_lines(&mut g);
        drawn(&g);
        for _ in 0..80 {
            g.wheel(3);
            drawn(&g);
        }
        assert_eq!(g.side.scroll.get(), 149);
    }

    #[test]
    fn wheel_scrolls_the_history() {
        let mut g = game();
        for i in 0..40 {
            said(&mut g, Thread::Here, Source::Saw, None, &format!("thing {i}"));
        }
        over_the_lines(&mut g);
        let bottom = drawn(&g);
        g.wheel(3);
        let back = drawn(&g);
        assert_eq!(g.side.scroll.get(), 3);
        assert!(bottom.pixels != back.pixels, "the lines move");
        // A pointer elsewhere leaves the history where it is.
        g.pointer.shown = false;
        g.wheel(3);
        drawn(&g);
        assert_eq!(g.side.scroll.get(), 3);
        // PageUp and PageDown move it by a page while the chat has the keys.
        g.focus.give(crate::focus::Holder::Chat);
        g.key(platform::Key::PageUp, true);
        assert_eq!(g.side.scroll.get(), 3 + PAGE_LINES);
    }

    #[test]
    fn a_new_line_snaps_when_at_the_bottom() {
        let mut g = game();
        for i in 0..20 {
            said(&mut g, Thread::Here, Source::Saw, None, &format!("thing {i}"));
        }
        drawn(&g);
        said(&mut g, Thread::Here, Source::Saw, None, "a newer thing");
        drawn(&g);
        assert_eq!(g.side.scroll.get(), 0, "still at the newest line, which is the new one");
    }

    #[test]
    fn a_new_line_does_not_snap_when_scrolled_up() {
        let mut g = game();
        for i in 0..20 {
            said(&mut g, Thread::Here, Source::Saw, None, &format!("thing {i}"));
        }
        over_the_lines(&mut g);
        drawn(&g);
        g.wheel(3);
        drawn(&g);
        assert_eq!(g.side.scroll.get(), 3);
        said(&mut g, Thread::Here, Source::Saw, None, "a newer thing");
        said(&mut g, Thread::Here, Source::Saw, None, "and another");
        drawn(&g);
        assert_eq!(g.side.scroll.get(), 5, "the same lines stay in view, two more lie below");
    }

    #[test]
    fn typewriter_reveals_by_frame_and_a_key_completes() {
        let mut g = game();
        let a = PersonId(1);
        let words = "Good day to you, friend.";
        let shown = |g: &Game| here(g).last().cloned().unwrap();
        // Off by default: the whole line at once.
        g.side.tick(&g.lines);
        said(&mut g, Thread::Person(a), Source::Heard, Some(a), words);
        g.side.tick(&g.lines);
        assert_eq!(shown(&g), words);
        // On: a prefix that grows with the frames.
        let mut g = game();
        g.side.typewriter.set(true);
        g.side.tick(&g.lines);
        said(&mut g, Thread::Person(a), Source::Heard, Some(a), words);
        g.side.tick(&g.lines);
        assert_eq!(shown(&g), "G");
        for _ in 0..10 {
            g.side.tick(&g.lines);
        }
        assert_eq!(shown(&g), "Good d", "one letter in {FRAMES_PER_LETTER} frames");
        // The same frames give the same prefix.
        let mut h = game();
        h.side.typewriter.set(true);
        h.side.tick(&h.lines);
        said(&mut h, Thread::Person(a), Source::Heard, Some(a), words);
        for _ in 0..11 {
            h.side.tick(&h.lines);
        }
        assert_eq!(shown(&h), "Good d");
        // A key completes it; so does waiting long enough.
        g.key(platform::Key::PageUp, true);
        assert_eq!(shown(&g), words);
        for _ in 0..3 {
            g.side.tick(&g.lines);
        }
        assert_eq!(shown(&g), words, "it stays whole");
        for _ in 0..200 {
            h.side.tick(&h.lines);
        }
        assert_eq!(shown(&h), words);
        // The player's own line is never typed out; a click completes too.
        let me = g.player;
        said(&mut g, Thread::Person(a), Source::Said, Some(me), "Well met.");
        g.side.tick(&g.lines);
        assert_eq!(shown(&g), "Well met.");
        said(&mut g, Thread::Person(a), Source::Heard, Some(a), "Come in.");
        g.side.tick(&g.lines);
        assert_eq!(shown(&g), "C");
        g.click(1, 1);
        assert_eq!(shown(&g), "Come in.");
    }

    #[test]
    fn the_speaker_has_a_portrait() {
        let mut g = game();
        let me = g.player;
        let known = (0..me.0).map(PersonId).find(|p| g.known.named(*p));
        let stranger = (0..me.0).map(PersonId).find(|p| !g.known.named(*p)).unwrap();
        said(&mut g, Thread::Here, Source::Said, Some(me), "Hello.");
        said(&mut g, Thread::Here, Source::Heard, Some(stranger), "Good day.");
        if let Some(k) = known {
            said(&mut g, Thread::Here, Source::Heard, Some(k), "Well met.");
        }
        let c = model(&g);
        let lines = &c.threads()[0].lines;
        let mine = c.portrait(lines[0].who.expect("you are known to yourself")).expect("a portrait");
        assert_eq!((mine.w, mine.px.len()), (10, 100));
        assert!(mine.px.iter().any(|&p| p != mine.clear), "the figure is in it");
        assert_eq!(lines[1].who, None, "a stranger is described, not shown");
        if known.is_some() {
            assert!(c.portrait(lines[2].who.unwrap()).is_some());
        }
    }

    #[test]
    fn the_chat_draws_only_inside_its_rectangles() {
        let empty = game();
        let mut full = game();
        for i in 0..60 {
            let t = if i % 3 == 0 { Thread::Person(PersonId(1 + i % 5)) } else { Thread::Here };
            said(&mut full, t, Source::Heard, Some(PersonId(1 + i % 5)), "A long remark about the weather, the well and the bread that wraps over a few lines of the chat.");
        }
        let placed = crate::screen::solve(empty.screen.table, empty.screen.frame).unwrap();
        let rects: Vec<pane::Rect> = ["threads", "lines"].iter().map(|id| pane::layout::find(&placed, id).unwrap().rect).collect();
        let (a, b) = (drawn(&empty), drawn(&full));
        let w = platform::DEFAULT_W as i32;
        let inside = |x: i32, y: i32| rects.iter().any(|r| x >= r.x && y >= r.y && x < r.x + r.w && y < r.y + r.h);
        let mut changed = 0;
        for y in 0..platform::DEFAULT_H as i32 {
            for x in 0..w {
                let i = (y * w + x) as usize;
                if a.pixels[i] != b.pixels[i] {
                    assert!(inside(x, y), "the chat drew at {x},{y}");
                    changed += 1;
                }
            }
        }
        assert!(changed > 0);
    }
}
