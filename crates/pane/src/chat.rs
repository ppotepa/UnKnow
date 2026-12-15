//! The chat: threads of lines with their sources. Plain data, no drawing.

use crate::model::Portrait;

/// Who said it to whom, as the player met it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Source {
    /// What the player said: drawn in the accent colour.
    Said,
    Told,
    /// Heard in the same place, dimmed.
    Overheard,
    Read,
    Happened,
    /// "Saw: ..." lines: what the character saw, dimmed.
    Seen,
    /// A call, said loudly by the player: drawn in the dark frame tone.
    Called,
    Hint,
}

/// A thread of the chat.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ThreadId {
    Here,
    Person(u32),
    Board,
    Hints,
}

/// One line of the chat.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Line {
    pub day: u32,
    pub minute: u16,
    pub speaker: String,
    pub text: String,
    pub source: Source,
    /// The journal entry this line opens.
    pub entry: Option<u32>,
    /// Who said it, for the portrait in the margin (`Chat::set_portrait`); none when the
    /// speaker is not known by sight or the line is nobody's.
    pub who: Option<u32>,
}

/// A thread: its lines and how many are unread.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Thread {
    pub id: ThreadId,
    pub title: String,
    pub lines: Vec<Line>,
    pub unread: u32,
}

/// All threads, in a fixed order: Here, people in order of first contact, Board, Hints.
#[derive(Clone, Debug)]
pub struct Chat {
    threads: Vec<Thread>,
    open: usize,
    /// Days before this one have already been folded.
    folded: u32,
    /// The small portraits of speakers, by `Line::who`.
    portraits: Vec<(u32, Portrait)>,
}

fn thread(id: ThreadId, title: &str) -> Thread {
    Thread { id, title: title.to_string(), lines: Vec::new(), unread: 0 }
}

impl Default for Chat {
    fn default() -> Self {
        Chat::new()
    }
}

impl Chat {
    /// Three threads: Here, Board, Hints. Here is open.
    pub fn new() -> Chat {
        Chat {
            threads: vec![
                thread(ThreadId::Here, "Here"),
                thread(ThreadId::Board, "Board"),
                thread(ThreadId::Hints, "Hints"),
            ],
            open: 0,
            folded: 0,
            portraits: Vec::new(),
        }
    }

    fn index(&self, id: ThreadId) -> Option<usize> {
        self.threads.iter().position(|t| t.id == id)
    }

    /// The index of a thread, made at first contact for a person (before Board).
    fn ensure(&mut self, id: ThreadId, title: &str) -> usize {
        if let Some(i) = self.index(id) {
            return i;
        }
        let at = self.threads.len() - 2;
        self.threads.insert(at, thread(id, title));
        if self.open >= at {
            self.open += 1;
        }
        at
    }

    fn add(&mut self, i: usize, line: Line, count: bool) {
        let t = &mut self.threads[i];
        t.lines.push(line);
        if count && i != self.open {
            t.unread += 1;
        }
    }

    /// Adds a line. Overheard goes to Here only, Read to Board, Hint to Hints.
    /// A line in a person's thread is also shown in Here, and is not
    /// counted unread there when the person's thread is the open one.
    pub fn push(&mut self, to: ThreadId, title: &str, line: Line) {
        let to = match line.source {
            Source::Overheard => ThreadId::Here,
            Source::Read => ThreadId::Board,
            Source::Hint => ThreadId::Hints,
            _ => to,
        };
        self.place(to, title, line);
    }

    /// Like `push`, for a stream that holds what was read: a Read line goes to the thread
    /// given (the dock passes Here, so that the stream is one list). Overheard and Hint lines
    /// still go to Here and Hints.
    pub fn push_in(&mut self, to: ThreadId, title: &str, line: Line) {
        let to = match line.source {
            Source::Overheard => ThreadId::Here,
            Source::Hint => ThreadId::Hints,
            _ => to,
        };
        self.place(to, title, line);
    }

    fn place(&mut self, to: ThreadId, title: &str, line: Line) {
        let i = self.ensure(to, title);
        if matches!(to, ThreadId::Person(_)) {
            let seen = i == self.open;
            self.add(0, line.clone(), !seen);
        }
        self.add(i, line, true);
    }

    /// Opens a thread and clears its unread count.
    pub fn open(&mut self, id: ThreadId) {
        if let Some(i) = self.index(id) {
            self.open = i;
            self.threads[i].unread = 0;
        }
    }

    /// The open thread.
    pub fn opened(&self) -> &Thread {
        &self.threads[self.open]
    }

    /// Gives a speaker the small portrait drawn beside their lines.
    pub fn set_portrait(&mut self, who: u32, p: Portrait) {
        match self.portraits.iter_mut().find(|e| e.0 == who) {
            Some(e) => e.1 = p,
            None => self.portraits.push((who, p)),
        }
    }

    /// The portrait of a speaker, if one was given.
    pub fn portrait(&self, who: u32) -> Option<&Portrait> {
        self.portraits.iter().find(|e| e.0 == who).map(|e| &e.1)
    }

    /// All threads in order.
    pub fn threads(&self) -> &[Thread] {
        &self.threads
    }

    /// A mark in the line's margin. A picture review found two-letter codes for every
    /// source unreadable, so only a hint carries one; the other sources show in the line
    /// itself: the speaker's name before what was said, a dimmed line for what was
    /// overheard or seen, and the words "Read:" or "Saw:" given by the caller.
    pub fn mark(source: Source) -> &'static str {
        match source {
            Source::Hint => "?",
            Source::Said | Source::Told | Source::Overheard | Source::Read | Source::Happened | Source::Seen | Source::Called => "",
        }
    }

    /// Memory, not a transcript: lines of days before `today` are replaced, per
    /// thread and day, by what `remember` gives for that day, which may be none.
    /// A day is folded once; folding again changes nothing.
    pub fn fold(&mut self, today: u32, remember: &dyn Fn(ThreadId, u32) -> Vec<Line>) {
        let from = self.folded;
        for t in &mut self.threads {
            let old = std::mem::take(&mut t.lines);
            let mut seen: Vec<u32> = Vec::new();
            for line in old {
                if line.day >= today || line.day < from {
                    t.lines.push(line);
                } else if !seen.contains(&line.day) {
                    seen.push(line.day);
                    t.lines.extend(remember(t.id, line.day));
                }
            }
        }
        self.folded = self.folded.max(today);
    }

    /// The last `rows` lines of a thread, for drawing.
    pub fn tail(&self, id: ThreadId, rows: usize) -> &[Line] {
        match self.index(id) {
            Some(i) => {
                let l = &self.threads[i].lines;
                &l[l.len().saturating_sub(rows)..]
            }
            None => &[],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(day: u32, text: &str, source: Source) -> Line {
        Line { day, minute: 0, speaker: "A".into(), text: text.into(), source, entry: None, who: None }
    }

    fn ids(c: &Chat) -> Vec<ThreadId> {
        c.threads().iter().map(|t| t.id).collect()
    }

    #[test]
    fn order_of_threads() {
        let mut c = Chat::new();
        c.push(ThreadId::Person(7), "Ada", line(1, "hi", Source::Said));
        c.push(ThreadId::Person(3), "Bo", line(1, "yo", Source::Told));
        c.push(ThreadId::Person(7), "Ada", line(1, "again", Source::Said));
        assert_eq!(
            ids(&c),
            vec![ThreadId::Here, ThreadId::Person(7), ThreadId::Person(3), ThreadId::Board, ThreadId::Hints]
        );
    }

    #[test]
    fn routing_by_source() {
        let mut c = Chat::new();
        c.push(ThreadId::Person(1), "Ada", line(1, "psst", Source::Overheard));
        c.push(ThreadId::Here, "", line(1, "sign", Source::Read));
        c.push(ThreadId::Here, "", line(1, "tip", Source::Hint));
        assert_eq!(c.tail(ThreadId::Here, 9).len(), 1);
        assert_eq!(c.tail(ThreadId::Board, 9).len(), 1);
        assert_eq!(c.tail(ThreadId::Hints, 9).len(), 1);
        assert_eq!(c.threads().len(), 3);
    }

    #[test]
    fn push_in_keeps_a_read_line_in_the_thread_given() {
        let mut c = Chat::new();
        c.push_in(ThreadId::Here, "", line(1, "sign", Source::Read));
        c.push_in(ThreadId::Here, "", line(1, "psst", Source::Overheard));
        c.push_in(ThreadId::Here, "", line(1, "tip", Source::Hint));
        assert_eq!(c.tail(ThreadId::Here, 9).len(), 2);
        assert_eq!(c.tail(ThreadId::Board, 9).len(), 0);
        assert_eq!(c.tail(ThreadId::Hints, 9).len(), 1);
    }

    #[test]
    fn unread_and_clearing() {
        let mut c = Chat::new();
        c.push(ThreadId::Person(1), "Ada", line(1, "a", Source::Said));
        c.push(ThreadId::Person(1), "Ada", line(1, "b", Source::Said));
        assert_eq!(c.threads()[1].unread, 2);
        assert_eq!(c.threads()[0].unread, 0); // Here is open
        c.open(ThreadId::Person(1));
        assert_eq!(c.opened().id, ThreadId::Person(1));
        assert_eq!(c.opened().unread, 0);
        c.push(ThreadId::Person(1), "Ada", line(1, "c", Source::Said));
        assert_eq!(c.opened().unread, 0);
        assert_eq!(c.threads()[0].unread, 0); // seen in the open thread
        assert_eq!(c.tail(ThreadId::Here, 9).len(), 3);
        c.open(ThreadId::Board);
        c.push(ThreadId::Person(1), "Ada", line(1, "d", Source::Said));
        assert_eq!(c.threads()[0].unread, 1);
        assert_eq!(c.threads()[1].unread, 1);
    }

    #[test]
    fn fold_replaces_old_days_once() {
        let mut c = Chat::new();
        c.push(ThreadId::Person(1), "Ada", line(1, "long talk", Source::Said));
        c.push(ThreadId::Person(1), "Ada", line(1, "more", Source::Said));
        c.push(ThreadId::Person(1), "Ada", line(2, "today", Source::Said));
        let rem = |id: ThreadId, day: u32| {
            if id == ThreadId::Person(1) {
                vec![line(day, "she was kind", Source::Happened)]
            } else {
                vec![]
            }
        };
        c.fold(2, &rem);
        let l = c.tail(ThreadId::Person(1), 9);
        assert_eq!(l.len(), 2);
        assert_eq!(l[0].text, "she was kind");
        assert_eq!(l[1].text, "today");
        let before = c.clone().threads().to_vec();
        c.fold(2, &rem);
        assert_eq!(c.threads(), &before[..]);
        // Here forgot day 1 entirely.
        assert_eq!(c.tail(ThreadId::Here, 9).len(), 1);
    }

    #[test]
    fn forgotten_thread_stays_listed() {
        let mut c = Chat::new();
        c.push(ThreadId::Person(1), "Ada", line(1, "x", Source::Said));
        c.fold(5, &|_, _| vec![]);
        assert_eq!(ids(&c).len(), 4);
        assert!(c.tail(ThreadId::Person(1), 5).is_empty());
    }

    #[test]
    fn tail_takes_the_last() {
        let mut c = Chat::new();
        for i in 0..5 {
            c.push(ThreadId::Here, "", line(1, &i.to_string(), Source::Happened));
        }
        let t = c.tail(ThreadId::Here, 2);
        assert_eq!(t.len(), 2);
        assert_eq!(t[1].text, "4");
        assert_eq!(c.tail(ThreadId::Here, 99).len(), 5);
        assert!(c.tail(ThreadId::Person(9), 3).is_empty());
        assert_eq!(Chat::mark(Source::Said), "");
        assert_eq!(Chat::mark(Source::Hint), "?");
    }
}
