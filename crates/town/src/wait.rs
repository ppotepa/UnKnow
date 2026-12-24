//! How long a person the player talks to waits for the player's next line (packet LIVE).
//!
//! While a talk is open the world goes on at the talk's pace, one desk second being
//! `DESK_SECOND` game seconds. The person addressed is held in place (`sim::Sim::hold`)
//! and waits a length of game time that follows from who they are and how they stand
//! toward the player: the prototype's formula (`spikes/ui-pane/src/wait.rs`), worked out
//! in desk seconds at the talk's pace and kept on the town's clock. They grow restless at
//! `RESTLESS_AT` percent of the wait; each line the player says starts the wait again,
//! `SHRINK` percent as long. When the wait runs out, or the town calls them away (to bed,
//! on an errand, at the bell), they leave, and that is a report with its cause.
//!
//! All of it is integers; the wait is part of `Life::hash` while it lasts.

use kernel::{GameTime, Hash64, PersonId, Unit};
use overmind::Society;
use sim::{Call, Sim};
use world::Activity;

use crate::report::{Cause, What};
use crate::{Ctx, Life};

/// Game seconds that pass in one second at the player's desk while a talk is open: one
/// sixth of the walking pace, where a desk second is a game minute. The coordinator's
/// provisional answer to an open question of `docs/gameplay.md`.
pub const DESK_SECOND: u32 = 10;
/// The shortest and the longest wait, in game seconds (12 and 60 desk seconds).
pub const FLOOR: u32 = 12 * DESK_SECOND;
pub const CEILING: u32 = 60 * DESK_SECOND;
/// Restlessness shows at this share, in percent, of the current wait.
pub const RESTLESS_AT: u32 = 60;
/// Each line the player says shortens the next wait to this percent (never below `FLOOR`).
pub const SHRINK: u32 = 92;

/// What the formula reads about the person addressed, in the prototype's ranges.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Person {
    /// Temperament, percent.
    pub openness: u8,
    pub discipline: u8,
    pub sociability: u8,
    pub warmth: u8,
    pub neuroticism: u8,
    /// Tension, percent.
    pub anxiety: u8,
    pub irritability: u8,
    pub suspicion: u8,
    /// How they stand toward the player: familiarity 0 to 100, liking and trust -100 to 100.
    pub familiarity: u8,
    pub liking: i8,
    pub trust: i8,
    /// At work or on an errand.
    pub busy: bool,
}

fn pct(u: Unit) -> u8 {
    (u.0 as u32 * 100 / 65535) as u8
}

impl Person {
    /// The person `who` as they are now, facing `player`. A stranger stands toward the
    /// player as the town's view of them and the person's temperament make it.
    pub fn of(who: PersonId, player: PersonId, sim: &Sim, soc: &Society) -> Person {
        let t = soc.people[who.index()].temperament;
        let tension = sim.tension(who);
        let (r, _) = soc.standing(who, player);
        let activity = sim.bodies()[who.index()].activity;
        Person {
            openness: pct(t.openness),
            discipline: pct(t.discipline),
            sociability: pct(t.sociability),
            warmth: pct(t.warmth),
            neuroticism: pct(t.neuroticism),
            anxiety: pct(tension.anxiety),
            irritability: pct(tension.irritability),
            suspicion: pct(tension.suspicion),
            familiarity: r.familiarity.min(100),
            liking: r.liking,
            trust: r.trust,
            busy: matches!(activity, Activity::Work | Activity::Errand) || sim.errand(who).is_some(),
        }
    }
}

/// Game seconds this person waits for the player's next line.
///
/// In desk seconds: start at 20. Add a tenth of sociability and of warmth, a twentieth of
/// openness, discipline, familiarity and trust, and a tenth of liking (liking and trust
/// count against when below zero). Take away an eighth of irritability, a tenth of
/// anxiety, a twelfth of suspicion and a twentieth of neuroticism. A busy person keeps two
/// thirds. Held between 12 and 60, then times `DESK_SECOND`.
pub fn patience(p: &Person) -> u32 {
    let mut s: i32 = 20;
    s += p.sociability as i32 / 10;
    s += p.warmth as i32 / 10;
    s += p.openness as i32 / 20;
    s += p.discipline as i32 / 20;
    s += p.familiarity as i32 / 20;
    s += p.liking as i32 / 10;
    s += p.trust as i32 / 20;
    s -= p.irritability as i32 / 8;
    s -= p.anxiety as i32 / 10;
    s -= p.suspicion as i32 / 12;
    s -= p.neuroticism as i32 / 20;
    if p.busy {
        s = s * 2 / 3;
    }
    s.clamp((FLOOR / DESK_SECOND) as i32, 60) as u32 * DESK_SECOND
}

/// How the person addressed is, as the player can see it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mood {
    Attending,
    Restless,
    Leaving,
}

/// What the player may see of a mood: no number, no meter.
pub fn sign(mood: Mood) -> &'static str {
    use lingua::stock::Stock;
    crate::speech::default_tongue().fixed(&match mood {
        Mood::Attending => Stock::MoodAttending,
        Mood::Restless => Stock::MoodRestless,
        Mood::Leaving => Stock::MoodLeaving,
    })
}

/// Why a person left a talk. The words are stable tags of the chronicle.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Why {
    /// They waited as long as they would.
    Patience,
    /// Their round sent them to bed.
    Sleep,
    /// An errand with a deadline called them away.
    Called,
    /// The winter bell rang.
    Bell,
}

impl Why {
    pub const ALL: [Why; 4] = [Why::Patience, Why::Sleep, Why::Called, Why::Bell];

    /// The word in the chronicle's line.
    pub fn word(self) -> &'static str {
        match self {
            Why::Patience => "patience",
            Why::Sleep => "sleep",
            Why::Called => "called",
            Why::Bell => "bell",
        }
    }
}

/// What a look at the wait found.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Watch {
    /// The person grew restless.
    Restless,
    /// The person left, for this reason; the report is in `Life::take`.
    Left(Why),
}

/// The wait of the person the player is talking to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Wait {
    pub who: PersonId,
    /// The player.
    pub with: PersonId,
    /// The length of the current wait, in game seconds.
    pub length: u32,
    /// When the current wait began: the talk's start or the player's last line.
    pub since: GameTime,
    /// When the talk began.
    pub began: GameTime,
    pub mood: Mood,
    /// Lines the player has said since the talk began.
    pub lines: u32,
}

impl Wait {
    /// Game seconds of the current wait gone by at `now`.
    pub fn elapsed(&self, now: GameTime) -> u32 {
        now.since(self.since).min(u32::MAX as u64) as u32
    }

    /// Looks at the wait at `now`. One look gives at most one change: when a long step
    /// crosses both marks, restlessness comes now and leaving at the next look.
    fn tick(&mut self, now: GameTime) -> Option<Watch> {
        let gone = self.elapsed(now);
        match self.mood {
            Mood::Attending if gone >= self.length * RESTLESS_AT / 100 => {
                self.mood = Mood::Restless;
                Some(Watch::Restless)
            }
            Mood::Restless if gone >= self.length => {
                self.mood = Mood::Leaving;
                Some(Watch::Left(Why::Patience))
            }
            _ => None,
        }
    }

    /// The player said a line: the wait starts again, shorter.
    fn spoke(&mut self, now: GameTime) {
        if self.mood == Mood::Leaving {
            return;
        }
        self.length = (self.length * SHRINK / 100).max(FLOOR);
        self.since = now;
        self.mood = Mood::Attending;
        self.lines += 1;
    }

    /// The player is typing a line: the wait starts again at its present length.
    fn held(&mut self, now: GameTime) {
        if self.mood == Mood::Leaving {
            return;
        }
        self.since = now;
        self.mood = Mood::Attending;
    }

    fn hash_into(&self, h: &mut Hash64) {
        h.bytes(b"wait").u32(self.who.0).u32(self.with.0).u32(self.length).u64(self.since.0).u64(self.began.0);
        h.u8(self.mood as u8).u32(self.lines);
    }
}

impl Life {
    /// The player opened a talk with `who`, standing at (`x`, `y`) in units: they stop, turn to the player
    /// and wait. A wait already running for someone else ends first, without a report.
    pub fn hold_talk(&mut self, who: PersonId, player: PersonId, x: i32, y: i32, cx: &mut Ctx) {
        if who.index() >= self.folk || who.index() >= cx.sim.bodies().len() {
            return;
        }
        if self.wait.is_some_and(|w| w.who != who) {
            self.end_talk(cx);
        }
        let now = cx.sim.now();
        let length = patience(&Person::of(who, player, cx.sim, cx.soc));
        self.wait = Some(Wait { who, with: player, length, since: now, began: now, mood: Mood::Attending, lines: 0 });
        cx.sim.hold(who, x, y);
    }

    /// The wait under way, if a talk holds someone.
    pub fn waiting(&self) -> Option<&Wait> {
        self.wait.as_ref()
    }

    /// True when `who` has been kept waiting past their ease: they are restless.
    pub fn kept_waiting(&self, who: PersonId) -> bool {
        self.wait.is_some_and(|w| w.who == who && w.mood == Mood::Restless)
    }

    /// The player said a line to the person waiting.
    pub fn talk_said(&mut self, now: GameTime) {
        if let Some(w) = self.wait.as_mut() {
            w.spoke(now);
        }
    }

    /// The player typed a character in the box of the talk: the wait of the person held starts again at
    /// its present length, and what a resident owes the player of its own question (a prompt, a closing)
    /// is put off, so that a line being typed is not met with "Well?". An input like a line said.
    pub fn talk_typing(&mut self, player: PersonId, now: GameTime) {
        if let Some(w) = self.wait.as_mut() {
            w.held(now);
        }
        self.chat.typing(player, now);
    }

    /// Looks at the wait now: the town may have called the person away, or the wait may
    /// have run out. A person who leaves is let go and reported.
    pub fn watch_talk(&mut self, cx: &mut Ctx) -> Option<Watch> {
        let w = self.wait.as_mut()?;
        let why = match cx.sim.called(w.who) {
            Some(Call::Sleep) => Some(Why::Sleep),
            Some(Call::Errand) => Some(Why::Called),
            None => None,
        };
        if let Some(why) = why {
            return Some(self.leave_talk(why, cx));
        }
        match w.tick(cx.sim.now()) {
            Some(Watch::Left(why)) => Some(self.leave_talk(why, cx)),
            other => other,
        }
    }

    /// The person waiting leaves the talk for `why`: one report, caused by the talk.
    pub fn leave_talk(&mut self, why: Why, cx: &mut Ctx) -> Watch {
        if let Some(w) = self.wait.take() {
            let waited = w.elapsed(cx.sim.now());
            let place = self.place_of(w.who, cx.sim);
            self.note(place, What::Waited { who: w.who, with: w.with, waited, why }, [Cause::Talk(w.who), Cause::None]);
            cx.sim.release(w.who);
        }
        Watch::Left(why)
    }

    /// The talk ended as talks do: the person is let go and takes up their round.
    pub fn end_talk(&mut self, cx: &mut Ctx) {
        if let Some(w) = self.wait.take() {
            cx.sim.release(w.who);
        }
    }

    /// The wait in the town's hash. Nothing is written while no one waits.
    pub(crate) fn hash_wait(&self, h: &mut Hash64) {
        if let Some(w) = &self.wait {
            w.hash_into(h);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[allow(clippy::too_many_arguments)]
    fn t(o: u8, d: u8, so: u8, w: u8, n: u8, a: u8, i: u8, s: u8, f: u8, l: i8, tr: i8, b: bool) -> Person {
        Person { openness: o, discipline: d, sociability: so, warmth: w, neuroticism: n, anxiety: a, irritability: i, suspicion: s, familiarity: f, liking: l, trust: tr, busy: b }
    }

    /// The prototype's eight kinds of person.
    fn eight() -> [(&'static str, Person); 8] {
        [
            ("warm friend, leisure", t(60, 50, 70, 80, 30, 10, 10, 5, 80, 70, 70, false)),
            ("warm friend, at work", t(60, 50, 70, 80, 30, 10, 10, 5, 80, 70, 70, true)),
            ("stranger, leisure", t(50, 50, 50, 50, 50, 20, 20, 20, 0, 0, 0, false)),
            ("stranger, at work", t(50, 50, 50, 50, 50, 20, 20, 20, 0, 0, 0, true)),
            ("wary stranger", t(40, 50, 40, 40, 60, 40, 30, 70, 0, 0, -20, false)),
            ("irritable acquaintance", t(40, 40, 50, 40, 60, 30, 80, 30, 30, 0, 0, false)),
            ("dislikes the player", t(40, 50, 40, 30, 50, 20, 50, 50, 40, -60, -40, false)),
            ("frightened", t(40, 40, 40, 50, 80, 85, 20, 60, 10, 0, -10, false)),
        ]
    }

    #[test]
    fn the_eight_kinds_of_person_wait_in_the_prototypes_order() {
        let g: Vec<u32> = eight().iter().map(|(_, p)| patience(p)).collect();
        assert!(g[0] > g[1], "leisure waits longer than work, friend");
        assert!(g[2] > g[3], "leisure waits longer than work, stranger");
        assert!(g[0] > g[2], "a warm friend outwaits a stranger");
        assert!(g[1] > g[3], "a friend at work outwaits a stranger at work");
        assert!(g[2] > g[4], "a stranger outwaits a wary one");
        assert!(g[2] > g[5], "a stranger outwaits an irritable acquaintance");
        assert!(g[2] > g[6], "a stranger outwaits one who dislikes the player");
        assert!(g[2] > g[7], "a stranger outwaits a frightened one");
        // A patient friend at leisure waits longer than a wary stranger at work.
        let wary_at_work = Person { busy: true, ..eight()[4].1 };
        assert!(g[0] > patience(&wary_at_work));
        for w in g {
            assert!((FLOOR..=CEILING).contains(&w) && w % DESK_SECOND == 0);
        }
    }

    #[test]
    fn the_best_and_the_worst_are_held_at_the_ceiling_and_the_floor() {
        let best = t(100, 100, 100, 100, 0, 0, 0, 0, 100, 100, 100, false);
        let worst = t(0, 0, 0, 0, 100, 100, 100, 100, 0, -100, -100, true);
        assert_eq!(patience(&best), CEILING);
        assert_eq!(patience(&worst), FLOOR);
    }

    #[test]
    fn restless_at_sixty_percent_then_leaving_once_each_in_order() {
        let mut w = Wait { who: PersonId(1), with: PersonId(9), length: 300, since: GameTime(1000), began: GameTime(1000), mood: Mood::Attending, lines: 0 };
        assert_eq!(w.tick(GameTime(1000 + 179)), None);
        assert_eq!(w.tick(GameTime(1000 + 180)), Some(Watch::Restless));
        assert_eq!(w.tick(GameTime(1000 + 299)), None);
        assert_eq!(w.tick(GameTime(1000 + 300)), Some(Watch::Left(Why::Patience)));
        assert_eq!(w.tick(GameTime(1000 + 900)), None);
        // One long step gives restlessness now and leaving at the next look.
        let mut w = Wait { mood: Mood::Attending, ..w };
        assert_eq!(w.tick(GameTime(50_000)), Some(Watch::Restless));
        assert_eq!(w.tick(GameTime(50_000)), Some(Watch::Left(Why::Patience)));
    }

    #[test]
    fn each_line_shortens_the_next_wait_to_92_percent_down_to_the_floor() {
        let mut w = Wait { who: PersonId(1), with: PersonId(9), length: CEILING, since: GameTime(0), began: GameTime(0), mood: Mood::Restless, lines: 0 };
        w.spoke(GameTime(400));
        assert_eq!((w.length, w.since, w.mood, w.lines), (CEILING * SHRINK / 100, GameTime(400), Mood::Attending, 1));
        for _ in 0..40 {
            w.spoke(GameTime(400));
        }
        assert_eq!(w.length, FLOOR);
    }

    #[test]
    fn signs_and_tags_are_distinct() {
        assert_ne!(sign(Mood::Attending), sign(Mood::Restless));
        assert_ne!(sign(Mood::Restless), sign(Mood::Leaving));
        let words: Vec<_> = Why::ALL.iter().map(|w| w.word()).collect();
        assert_eq!(words, ["patience", "sleep", "called", "bell"]);
    }
}
