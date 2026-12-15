//! The record of every line the player's character heard, said, read or saw.
//!
//! Nothing is drawn from it yet and no rule reads it: it is in no hash and
//! changes no outcome. The chat in the side will read it later. A person is
//! stored by identity and worded as the character knows them when drawn
//! (decision 37); `text` holds the words only, without a "Name:" prefix.
// Nothing reads the record yet.
#![allow(dead_code)]

use kernel::{GameTime, PersonId};
use know::claim::Claim;
#[cfg(test)]
use overmind::claim_of;
#[cfg(test)]
use world::Frame;

use crate::game::Game;

/// The most lines of the current day kept; past it the oldest are dropped.
pub(crate) const MOST_LINES: usize = 2000;

/// Whose conversation a line belongs to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Thread {
    /// What is around the character: toasts, passers-by, overheard talk, what is seen.
    Here,
    /// The talk with one person, and their replies.
    Person(PersonId),
    /// A conversation of several people, by its id.
    Group(u32),
    /// What was read at the board or the register.
    Board,
    Hints,
}

/// How the character came by a line.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Source {
    Heard,
    Said,
    Read,
    Saw,
    /// A talk in view but too far to make out: the line has no words.
    TooFar,
    /// A card of the teaching mode, kept so that it can be read again.
    Hint,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) struct Line {
    pub day: u32,
    /// Seconds into the day.
    pub second: u32,
    pub thread: Thread,
    pub source: Source,
    pub speaker: Option<PersonId>,
    pub text: String,
    pub claim: Option<Claim>,
}

/// Today's lines word for word, and the earlier days as counts.
///
/// At most `MOST_LINES` lines of today are kept: when one more arrives the
/// oldest is dropped.
#[derive(Clone, Default, Debug)]
pub(crate) struct Lines {
    today: Vec<Line>,
    earlier: Vec<(u32, u32)>,
}

impl Lines {
    pub fn new() -> Lines {
        Lines::default()
    }

    /// Adds a line. A line of a new day folds the earlier days into counts first.
    pub fn push(&mut self, line: Line) {
        if self.today.first().is_some_and(|first| first.day != line.day) {
            self.fold();
        }
        if self.today.len() >= MOST_LINES {
            self.today.remove(0);
        }
        self.today.push(line);
    }

    /// Like `push`, but a line already kept for the same talk (same day,
    /// second and speaker, in `Here`, heard or too far) is replaced: a talk
    /// caught better as the character comes nearer is still one line.
    pub fn catch(&mut self, line: Line) {
        let same = |l: &Line| {
            l.day == line.day && l.second == line.second && l.thread == Thread::Here
                && l.speaker == line.speaker && matches!(l.source, Source::Heard | Source::TooFar)
        };
        match self.today.iter_mut().rev().find(|l| same(l)) {
            Some(old) => *old = line,
            None => self.push(line),
        }
    }

    fn fold(&mut self) {
        for line in self.today.drain(..) {
            match self.earlier.last_mut() {
                Some(last) if last.0 == line.day => last.1 += 1,
                _ => self.earlier.push((line.day, 1)),
            }
        }
    }

    pub fn today(&self) -> &[Line] {
        &self.today
    }

    pub fn in_thread(&self, t: Thread) -> impl Iterator<Item = &Line> {
        self.today.iter().filter(move |l| l.thread == t)
    }

    /// Each thread once, the one with the most recent line first.
    pub fn threads(&self) -> Vec<Thread> {
        let mut out: Vec<Thread> = Vec::new();
        for line in self.today.iter().rev() {
            if !out.contains(&line.thread) {
                out.push(line.thread);
            }
        }
        out
    }

    /// `(day, number of lines)` for the days folded away.
    pub fn earlier(&self) -> &[(u32, u32)] {
        &self.earlier
    }
}

impl Game {
    /// Records a line at the present game time.
    #[cfg(test)]
    pub(crate) fn note_line(&mut self, thread: Thread, source: Source, speaker: Option<PersonId>, text: String, claim: Option<Frame>) {
        self.note_line_claim(thread, source, speaker, text, claim.as_ref().map(claim_of).as_ref());
    }

    /// `note_line` with the claim the line carried.
    pub(crate) fn note_line_claim(&mut self, thread: Thread, source: Source, speaker: Option<PersonId>, text: String, claim: Option<&Claim>) {
        // In organic speech what is said and heard around the character reaches the chat only
        // as the projection of an emission (`note_speech_line`): no transcript-only speech.
        if thread == Thread::Here
            && matches!(source, Source::Said | Source::Heard)
            && self.life.speech_mode() == town::organic::SpeechMode::Organic
        {
            return;
        }
        let line = self.line_at(self.sim.now(), thread, source, speaker, text, claim.cloned());
        self.lines.push(line);
    }

    /// Records the line of one emission as the player perceived it, at the time it was said.
    pub(crate) fn note_speech_line(&mut self, at: GameTime, source: Source, speaker: Option<PersonId>, text: String) {
        let line = self.line_at(at, Thread::Here, source, speaker, text, None);
        self.lines.push(line);
    }

    /// Records a talk heard at `at`, once however often it is caught better.
    #[cfg(test)]
    pub(crate) fn note_catch(&mut self, at: GameTime, source: Source, speaker: PersonId, text: String, claim: Option<Frame>) {
        self.note_catch_claim(at, source, speaker, text, claim.as_ref().map(claim_of).as_ref());
    }

    /// `note_catch` with the claim the line carried.
    pub(crate) fn note_catch_claim(&mut self, at: GameTime, source: Source, speaker: PersonId, text: String, claim: Option<&Claim>) {
        let line = self.line_at(at, Thread::Here, source, Some(speaker), text, claim.cloned());
        self.lines.catch(line);
    }

    pub(crate) fn line_at(&self, at: GameTime, thread: Thread, source: Source, speaker: Option<PersonId>, text: String, claim: Option<Claim>) -> Line {
        Line { day: at.day() as u32, second: at.second_of_day() as u32, thread, source, speaker, text, claim }
    }
}

#[cfg(test)]
mod tests {
    use know::fx::FrameForms;
    use super::*;

    fn line(day: u32, second: u32, thread: Thread, text: &str) -> Line {
        Line { day, second, thread, source: Source::Heard, speaker: None, text: text.to_string(), claim: None }
    }

    #[test]
    fn push_keeps_lines_in_order() {
        let mut l = Lines::new();
        l.push(line(1, 10, Thread::Here, "a"));
        l.push(line(1, 20, Thread::Board, "b"));
        l.push(line(1, 30, Thread::Here, "c"));
        let all: Vec<_> = l.today().iter().map(|x| x.text.as_str()).collect();
        assert_eq!(all, ["a", "b", "c"]);
        let here: Vec<_> = l.in_thread(Thread::Here).map(|x| x.text.as_str()).collect();
        assert_eq!(here, ["a", "c"]);
        assert!(l.earlier().is_empty());
    }

    #[test]
    fn threads_come_most_recent_first_each_once() {
        let mut l = Lines::new();
        l.push(line(1, 1, Thread::Here, "a"));
        l.push(line(1, 2, Thread::Person(PersonId(3)), "b"));
        l.push(line(1, 3, Thread::Group(7), "c"));
        l.push(line(1, 4, Thread::Here, "d"));
        assert_eq!(l.threads(), [Thread::Here, Thread::Group(7), Thread::Person(PersonId(3))]);
        assert!(Lines::new().threads().is_empty());
    }

    #[test]
    fn a_new_day_folds_the_earlier_ones_to_counts() {
        let mut l = Lines::new();
        l.push(line(1, 1, Thread::Here, "a"));
        l.push(line(1, 2, Thread::Here, "b"));
        l.push(line(2, 1, Thread::Here, "c"));
        assert_eq!(l.earlier(), [(1, 2)]);
        assert_eq!(l.today().len(), 1);
        l.push(line(2, 5, Thread::Board, "d"));
        l.push(line(4, 5, Thread::Here, "e"));
        assert_eq!(l.earlier(), [(1, 2), (2, 2)]);
        assert_eq!(l.today()[0].text, "e");
    }

    #[test]
    fn today_is_bounded_and_drops_the_oldest() {
        let mut l = Lines::new();
        for i in 0..(MOST_LINES as u32 + 5) {
            l.push(line(1, i, Thread::Here, &i.to_string()));
        }
        assert_eq!(l.today().len(), MOST_LINES);
        assert_eq!(l.today()[0].text, "5");
        assert_eq!(l.today().last().unwrap().second, MOST_LINES as u32 + 4);
    }

    #[test]
    fn a_talk_caught_better_replaces_its_line() {
        let mut l = Lines::new();
        let mut far = line(1, 9, Thread::Here, "");
        far.source = Source::TooFar;
        far.speaker = Some(PersonId(2));
        l.catch(far.clone());
        let mut near = far.clone();
        near.source = Source::Heard;
        near.text = "words".into();
        l.catch(near);
        assert_eq!(l.today().len(), 1);
        assert_eq!(l.today()[0].text, "words");
        far.second = 10;
        l.catch(far);
        assert_eq!(l.today().len(), 2);
    }

    use crate::game::Game;
    use talk::{Act, Tone};

    fn evening() -> Game {
        let args: Vec<String> = "--demo evening".split_whitespace().map(str::to_string).collect();
        crate::session_old(&crate::parse_options(&args), false)
    }

    fn town() -> Game {
        crate::session_old(&crate::parse_options(&[]), false)
    }

    /// Words of a text, split at anything that is not a letter.
    fn has_word(text: &str, word: &str) -> bool {
        text.split(|c: char| !c.is_alphabetic()).any(|w| w == word)
    }

    /// Lines that appeared since `from`, checked for names the player has not learnt.
    fn check_names(g: &Game, from: usize) {
        for line in &g.lines.today()[from..] {
            for i in 0..g.player.0 {
                let p = PersonId(i);
                if g.known.named(p) { continue; }
                for part in g.sim.world().person(p).name.split_whitespace() {
                    assert!(!has_word(&line.text, part), "{:?} names {part} before the player knows them", line);
                }
            }
        }
    }

    /// Plays a stretch of the evening on the square with a talk in it.
    fn play_square(g: &mut Game) -> Vec<(PersonId, String)> {
        g.place_player("board");
        let mut shown: Vec<(PersonId, String, u64)> = Vec::new();
        let mut checked = 0;
        for frame in 0..9000 {
            if frame == 40 {
                if g.typed_talk() {
                    // Organic play has no menu talk: the player greets the square in plain words.
                    assert!(g.send("Hello there.").is_some());
                } else if let Some(who) = g.nearest() {
                    g.begin_talk(who);
                    let claim = g.soc.minds.beliefs(g.player).first().map(|b| b.claim);
                    let before = g.lines.today().len();
                    let made = g.make_move(Act::Tell, Tone::Plain, claim);
                    let after = &g.lines.today()[before..];
                    // A said line (when the move was worded) and then the reply.
                    assert!(made || after.is_empty());
                    if made {
                        let conv = g.conv.as_ref().unwrap();
                        let reply = after.last().unwrap();
                        assert_eq!((reply.thread, reply.source, reply.speaker), (Thread::Person(who), Source::Heard, Some(who)));
                        assert_eq!(reply.text, conv.line);
                        let said = after.iter().filter(|l| l.source == Source::Said).collect::<Vec<_>>();
                        assert_eq!(said.len(), 1);
                        assert_eq!((said[0].thread, said[0].speaker), (Thread::Person(who), Some(g.player)));
                        assert_eq!(format!("You: {}", said[0].text), conv.said);
                    }
                    g.conv = None;
                }
            }
            g.step();
            for b in &g.bubbles {
                if !shown.iter().any(|s| s.0 == b.who && s.1 == b.text && s.2 == b.until) {
                    shown.push((b.who, b.text.clone(), b.until));
                }
            }
            for b in &g.hearing.speech.bubbles {
                if let (crate::bubbles::Mark::Words(w), true) = (&b.mark, b.who != g.player) {
                    if !shown.iter().any(|s| s.0 == b.who && &s.1 == w && s.2 == b.until) {
                        shown.push((b.who, w.clone(), b.until));
                    }
                }
            }
            check_names(g, checked);
            checked = g.lines.today().len();
        }
        shown.into_iter().map(|(w, t, _)| (w, t)).collect()
    }

    #[test]
    fn every_bubble_and_reply_of_an_evening_is_in_the_record_once() {
        let mut g = crate::session(&crate::parse_options(&[]), false);
        let bubbles = play_square(&mut g);
        assert!(!bubbles.is_empty(), "no bubble in the evening");
        let lines = g.lines.today();
        let replied = |l: &&Line| l.source == Source::Heard && (matches!(l.thread, Thread::Person(_)) || (g.typed_talk() && l.thread == Thread::Here));
        assert!(lines.iter().any(|l| replied(&l)), "no reply");
        for (who, text) in &bubbles {
            let here = lines.iter().filter(|l| l.thread == Thread::Here && l.source == Source::Heard && l.speaker == Some(*who) && &l.text == text).count();
            let group = lines.iter().filter(|l| matches!(l.thread, Thread::Group(_)) && l.speaker == Some(*who) && text.ends_with(l.text.as_str())).count();
            assert!(here + group >= 1, "bubble {text:?} of {who:?} is not in the record");
        }
        // No spoken line is recorded twice for the same moment.
        for (i, a) in lines.iter().enumerate() {
            if a.source == Source::Heard && a.thread == Thread::Here {
                assert!(!lines[i + 1..].iter().any(|b| b.day == a.day && b.second == a.second && b.speaker == a.speaker && b.text == a.text && b.thread == a.thread), "{a:?} twice");
            }
        }
    }

    #[test]
    fn reading_a_note_or_the_register_gives_a_read_line_in_the_board_thread() {
        let mut g = evening();
        let text = g.board.notes[0].text.clone();
        let before = g.lines.today().len();
        g.read_note(0);
        let new = &g.lines.today()[before..];
        assert_eq!(new.len(), 1);
        assert_eq!((new[0].thread, new[0].source, &new[0].text), (Thread::Board, Source::Read, &text));
        check_names(&g, before);
        let mut h = evening();
        let before = h.lines.today().len();
        crate::scenario::run(&mut h, "choose:Ask").unwrap();
        let new: Vec<_> = h.lines.today()[before..].iter().filter(|l| l.thread == Thread::Board).collect();
        assert_eq!(new.len(), 1, "{:?}", h.lines.today());
        assert_eq!(new[0].source, Source::Read);
        assert!(new[0].text.contains("loaves"), "{}", new[0].text);
    }

    #[test]
    fn the_record_changes_no_outcome() {
        let run = |clear: bool| {
            let mut g = town();
            g.place_player("board");
            for frame in 0..3000 {
                if clear && frame % 100 == 50 { g.lines = Lines::new(); }
                g.step();
            }
            if clear { g.lines = Lines::new(); }
            g.hash()
        };
        assert_eq!(run(false), run(true));
    }

    #[test]
    fn the_claim_forms_note_the_same_lines_as_the_frame_forms() {
        use world::{Ref, Verb};
        let params = world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() };
        let (mut a, mut b) = (Game::new(&params, 32), Game::new(&params, 32));
        let frames = [
            Some(world::Frame::new(Verb::Attack).agent(Ref::Person(PersonId(1))).patient(Ref::Person(PersonId(2)))),
            Some(world::social::asks_feeling(PersonId(1), PersonId(2))),
            None,
        ];
        for (i, f) in frames.iter().enumerate() {
            let c = f.as_ref().map(claim_of);
            let text = format!("line {i}");
            a.note_line(Thread::Board, Source::Read, Some(PersonId(1)), text.clone(), *f);
            b.note_line_claim(Thread::Board, Source::Read, Some(PersonId(1)), text.clone(), c.as_ref());
            let at = GameTime(a.sim.now().0 + i as u64);
            a.note_catch(at, Source::Heard, PersonId(2), text.clone(), *f);
            b.note_catch_claim(at, Source::Heard, PersonId(2), text, c.as_ref());
            assert_eq!(a.lines.today(), b.lines.today());
        }
        assert!(a.lines.today().len() >= 4);
        assert_eq!(a.lines.today()[0].claim, frames[0].as_ref().map(claim_of));
    }
}
