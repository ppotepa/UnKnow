//! The chat in the side: today's lines from the record of what the character heard,
//! said, read and saw, in threads, each speaker worded as the character knows them.

use crate::game::Game;
use crate::lines::{Line, Source, Thread};
use kernel::PersonId;
use pane::chat::{self, Chat, ThreadId};
use pane::model::Composer;

/// Thread ids of group conversations are kept apart from those of people by this bit.
const GROUP: u32 = 1 << 31;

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

/// One line of the record as the chat shows it.
fn line(g: &Game, l: &Line) -> chat::Line {
    let source = match (l.source, l.thread) {
        (Source::Said, _) => chat::Source::Said,
        (Source::Read, _) => chat::Source::Read,
        (Source::Saw, _) => chat::Source::Happened,
        (Source::Heard, Thread::Here) | (Source::TooFar, _) => chat::Source::Overheard,
        (Source::Heard, _) => chat::Source::Told,
    };
    let text = if l.source == Source::TooFar { "(too far to make out the words)".to_string() } else { l.text.clone() };
    chat::Line {
        day: l.day + 1,
        minute: (l.second / 60).min(u16::MAX as u32) as u16,
        speaker: l.speaker.map_or(String::new(), |p| speaker(g, p)),
        text,
        source,
        entry: None,
    }
}

/// Today's threads and lines; the thread of the newest line is open.
pub(crate) fn model(g: &Game) -> Chat {
    let mut c = Chat::new();
    for l in g.lines.today() {
        let (id, title) = thread(g, l.thread);
        c.push(id, &title, line(g, l));
    }
    if let Some(last) = g.lines.today().last() {
        c.open(thread(g, last.thread).0);
    }
    c
}

/// The composer: nothing to choose while nobody is in talk, only how to begin one.
pub(crate) fn composer(_g: &Game) -> Composer {
    Composer { options: Vec::new(), chosen: 0, hint: "T to talk".to_string() }
}
