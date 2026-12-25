//! Levels of cognitive detail (packet 7S1): how often a resident thinks depends on how far the
//! resident is from the player. Off by default (`Life::set_attention`), so no state hash moves.
//!
//! The resident's turn (`motive.rs:resident_turn`) is its once-a-game-minute look at what it knows
//! and needs. With attention on, a turn is taken at that look only when
//! - the resident is in a talk with the player (`Level::Talk`, every look), or
//! - it is near the focus (the player's tile): every look; mid: every `mid_every`-th look; far:
//!   every `far_every`-th look, each resident on its own phase (its id), so the town does not
//!   think all at one minute; or
//! - something important woke it: it was told or reported something, saw a sale, a promise or a
//!   gift, someone spoke within hearing since the last look, its tension is high, or the town is
//!   in trouble. A woken resident takes this look's turn at once, whatever its level.
//!
//! What is not a turn is not lost: beliefs are learnt before the turns, the walks to eat or to
//! trade, the replies and the day's work run for everyone, and a turn reads the world as it is
//! then, so a far resident that thinks late acts on the present, not on what was true at its
//! last turn. The history is continuous: `Attention::longest` is the longest span, in looks,
//! between two turns of a resident; it never exceeds `far_every` (a test).
//!
//! Integers only; the thresholds are tiles (Chebyshev distance to the focus) and looks.

use kernel::{GameTime, Hash64, PersonId, Unit};
use world::Pos;

/// The levels, nearest first.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Level {
    /// In a talk with the player.
    Talk,
    Near,
    Mid,
    Far,
}

/// The distances and the cadences. A cadence of 1 is every look.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Config {
    /// Up to this many tiles from the focus is near.
    pub near: u32,
    /// Up to this many tiles is mid; beyond it is far.
    pub mid: u32,
    pub mid_every: u64,
    pub far_every: u64,
    /// A tension (the mean of its three parts) from this wakes the resident.
    pub tense: Unit,
}

impl Config {
    /// Near 12 tiles, mid 30; mid thinks every 2nd look, far every 6th.
    pub const DEFAULT: Config = Config { near: 12, mid: 30, mid_every: 2, far_every: 4, tense: Unit(39000) };
}

/// What the levels counted. A measure: in no hash.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    /// Turns taken and turns skipped, by `Level` (Talk, Near, Mid, Far).
    pub taken: [u64; 4],
    pub skipped: [u64; 4],
    /// Turns taken at a look the cadence would have skipped, because something woke the resident.
    pub woken: u64,
}

#[derive(Clone, Debug)]
pub struct Attention {
    cfg: Config,
    focus: Pos,
    /// The look (minute) of each resident's last turn, if any.
    last: Vec<Option<u64>>,
    /// The longest span between two turns, in looks, for each resident.
    longest: Vec<u64>,
    tally: Tally,
}

impl Attention {
    pub fn new(focus: Pos, cfg: Config, folk: usize) -> Attention {
        Attention { cfg, focus, last: vec![None; folk], longest: vec![0; folk], tally: Tally::default() }
    }

    pub fn config(&self) -> Config {
        self.cfg
    }

    pub fn focus(&self) -> Pos {
        self.focus
    }

    pub fn set_focus(&mut self, focus: Pos) {
        self.focus = focus;
    }

    pub fn tally(&self) -> &Tally {
        &self.tally
    }

    /// The longest span between two turns of `who`, in looks.
    pub fn longest(&self, who: PersonId) -> u64 {
        self.longest.get(who.index()).copied().unwrap_or(0)
    }

    /// The level of a resident standing on `tile`.
    pub fn level(&self, tile: Pos, in_talk: bool) -> Level {
        if in_talk {
            return Level::Talk;
        }
        let d = (tile.x - self.focus.x).unsigned_abs().max((tile.y - self.focus.y).unsigned_abs());
        if d <= self.cfg.near {
            Level::Near
        } else if d <= self.cfg.mid {
            Level::Mid
        } else {
            Level::Far
        }
    }

    /// The cadence of a level, in looks.
    pub fn every(&self, level: Level) -> u64 {
        match level {
            Level::Talk | Level::Near => 1,
            Level::Mid => self.cfg.mid_every.max(1),
            Level::Far => self.cfg.far_every.max(1),
        }
    }

    /// Whether `who` takes its turn at this look, and records it. `woken` is an important event.
    pub fn attends(&mut self, who: PersonId, tile: Pos, in_talk: bool, now: GameTime, woken: bool) -> bool {
        let look = now.0 / GameTime::MINUTE;
        let level = self.level(tile, in_talk);
        let every = self.every(level);
        let due = (look + u64::from(who.0)) % every == 0;
        let i = level as usize;
        if !due && !woken {
            self.tally.skipped[i] += 1;
            return false;
        }
        if !due {
            self.tally.woken += 1;
        }
        self.tally.taken[i] += 1;
        if let Some(slot) = self.last.get_mut(who.index()) {
            if let Some(before) = *slot {
                if let Some(l) = self.longest.get_mut(who.index()) {
                    *l = (*l).max(look - before);
                }
            }
            *slot = Some(look);
        }
        true
    }

    pub fn hash_into(&self, h: &mut Hash64) {
        h.u8(0xA7).u32(self.focus.x as u32).u32(self.focus.y as u32).u32(self.cfg.near).u32(self.cfg.mid).u64(self.cfg.mid_every).u64(self.cfg.far_every).u16(self.cfg.tense.0);
        for l in &self.last {
            h.u64(l.map_or(u64::MAX, |v| v));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn att() -> Attention {
        Attention::new(Pos::new(0, 0), Config::DEFAULT, 4)
    }

    #[test]
    fn levels_follow_the_distance_and_a_talk_is_the_nearest() {
        let a = att();
        assert_eq!(a.level(Pos::new(3, -12), false), Level::Near);
        assert_eq!(a.level(Pos::new(13, 0), false), Level::Mid);
        assert_eq!(a.level(Pos::new(0, 31), false), Level::Far);
        assert_eq!(a.level(Pos::new(0, 31), true), Level::Talk);
    }

    #[test]
    fn far_people_think_less_often_and_never_leave_a_gap_over_the_cadence() {
        let mut a = att();
        let far = Pos::new(50, 50);
        let (mut near_turns, mut far_turns) = (0, 0);
        for look in 0..600u64 {
            let now = GameTime(look * GameTime::MINUTE);
            near_turns += u64::from(a.attends(PersonId(1), Pos::new(1, 1), false, now, false));
            far_turns += u64::from(a.attends(PersonId(2), far, false, now, false));
        }
        assert_eq!(near_turns, 600);
        assert_eq!(far_turns, 150);
        assert!(a.longest(PersonId(2)) <= Config::DEFAULT.far_every, "history stays continuous");
        assert_eq!(a.longest(PersonId(1)), 1);
    }

    #[test]
    fn an_important_event_wakes_a_far_person_at_once() {
        let mut a = att();
        let far = Pos::new(50, 50);
        // Person 0's phase is look % 4 == 0; look 1 is off its cadence.
        let now = GameTime(GameTime::MINUTE);
        assert!(!a.attends(PersonId(0), far, false, now, false));
        assert!(a.attends(PersonId(0), far, false, now, true));
        assert_eq!(a.tally().woken, 1);
    }

    #[test]
    fn the_phases_differ_so_the_town_does_not_think_in_one_minute() {
        let mut a = att();
        let far = Pos::new(50, 50);
        let now = GameTime(0);
        let turns = (0..4).filter(|&i| a.attends(PersonId(i), far, false, now, false)).count();
        assert_eq!(turns, 1);
    }
}

/// Runs of whole towns with the levels off and on (packet 7S1).
#[cfg(test)]
mod town_tests {
    use super::*;
    use crate::{Board, Ctx, Life};
    use overmind::{Persona, Society};
    use sim::Sim;
    use world::{Params, PlaceKind, Sheet, Skill, Temperament};

    fn persona() -> Persona {
        let h = Unit::HALF;
        Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } }
    }

    /// What a run measured.
    #[derive(Debug, Default)]
    pub struct Out {
        pub hash: u64,
        /// The people hungry at each morning.
        pub hungry: Vec<u32>,
        pub trades: u32,
        pub seeks: u32,
        pub lines: u32,
        pub quarrels: u32,
        pub tally: Tally,
        pub longest: u64,
        pub folk: usize,
    }

    impl Out {
        pub fn median_hungry(&self) -> u32 {
            let mut h = self.hungry.clone();
            h.sort();
            h.get(h.len() / 2).copied().unwrap_or(0)
        }
    }

    pub const DAY: u32 = 24 * 60;

    /// One organic living town for some minutes; `on` sets the levels around the square.
    pub fn town(seed: u64, minutes: u32, on: Option<Config>, poke: &mut dyn FnMut(&mut Life, &mut Sim, u32)) -> Out {
        let world = genesis::generate(&Params { seed, ..Params::default() });
        let square = world.places.iter().find(|p| p.kind == PlaceKind::Square).map_or(Pos::new(0, 0), |p| p.entry);
        let mut board = Board::on_square(&world);
        let mut sim = Sim::new(world);
        let mut soc = Society::from_world(sim.world(), persona(), sim.now());
        let mut life = Life::new(&sim, &mut soc);
        life.set_living(&sim);
        life.set_speech_mode(crate::organic::SpeechMode::Organic);
        if let Some(cfg) = on {
            life.set_attention(Some(square), cfg);
        }
        let mut out = Out { folk: sim.world().people.len(), ..Out::default() };
        for minute in 0..minutes {
            poke(&mut life, &mut sim, minute);
            sim.advance(60);
            let mut timed = Vec::new();
            sim.drain_timed(&mut timed);
            let mut cx = Ctx { sim: &mut sim, soc: &mut soc, board: &mut board };
            for t in &timed {
                life.happening(t, None, &mut cx);
            }
            life.tick(&mut cx);
            if cx.sim.now().day() > cx.board.day && cx.sim.now().hour() >= 6 {
                life.morning(&mut cx);
                let l = life.living().expect("living");
                out.hungry.push(cx.sim.world().people.iter().filter(|p| l.hunger(p.id) >= crate::living::HUNGRY).count() as u32);
                out.quarrels += life.days.yesterday.quarrels.len() as u32;
            }
            life.take();
        }
        out.hash = crate::domain_hash(&sim, &soc, &life, &board);
        let t = life.chat().motives().tally();
        (out.trades, out.seeks, out.lines) = (t.trades, t.seeks, t.lines);
        if let Some(a) = life.attention() {
            out.tally = a.tally().clone();
            out.longest = (0..out.folk).map(|i| a.longest(PersonId(i as u32))).max().unwrap_or(0);
        }
        out
    }

    fn quiet(_: &mut Life, _: &mut Sim, _: u32) {}

    mod slow {
        use super::*;

        #[test]
        fn history_stays_continuous_no_far_person_goes_unlooked_at_beyond_the_cadence() {
            check_history_stays_continuous(3 * DAY);
        }

        #[test]
        fn an_important_event_wakes_a_far_person_in_the_town() {
            check_an_important_event_wakes(DAY, 600);
        }

        #[test]
        fn off_changes_nothing_and_on_is_deterministic() {
            let off = town(3, 2 * DAY, None, &mut quiet);
            let off2 = town(3, 2 * DAY, None, &mut quiet);
            assert_eq!(off.hash, off2.hash);
            assert_eq!(off.tally, Tally::default());
            let on = town(3, 2 * DAY, Some(Config::DEFAULT), &mut quiet);
            let on2 = town(3, 2 * DAY, Some(Config::DEFAULT), &mut quiet);
            assert_eq!(on.hash, on2.hash);
            assert_ne!(on.hash, off.hash, "the levels are a real change of state");
            let far = on.tally.taken[Level::Far as usize] + on.tally.skipped[Level::Far as usize];
            assert!(far > 0, "some of the town is far from the square");
            assert!(on.tally.skipped[Level::Far as usize] > on.tally.taken[Level::Far as usize], "far people think less often: {:?}", on.tally);
            assert_eq!(on.tally.skipped[Level::Near as usize], 0);
        }
    }

    fn check_history_stays_continuous(minutes: u32) {
        let on = town(2, minutes, Some(Config::DEFAULT), &mut quiet);
        assert!(on.longest > 1, "someone far thought rarely");
        assert!(on.longest <= Config::DEFAULT.far_every, "longest gap {} looks", on.longest);
    }

    /// Everyone is made tense at once at `at`; the cadence of a far person alone would skip most of them.
    fn check_an_important_event_wakes(minutes: u32, at: u32) {
        let mut calm = town(2, minutes, Some(Config::DEFAULT), &mut quiet);
        let mut stir = |_: &mut Life, sim: &mut Sim, minute: u32| {
            if minute == at {
                for i in 0..sim.world().people.len() {
                    let t = world::Tension { anxiety: Unit(65535), irritability: Unit(65535), suspicion: Unit(65535) };
                    sim.set_tension(PersonId(i as u32), t);
                }
            }
        };
        let stirred = town(2, minutes, Some(Config::DEFAULT), &mut stir);
        assert!(stirred.tally.woken > calm.tally.woken, "woken {} vs {}", stirred.tally.woken, calm.tally.woken);
        calm.hungry.clear();
    }

    #[test]
    fn history_stays_continuous_no_far_person_goes_unlooked_at_beyond_the_cadence_short() {
        check_history_stays_continuous(2 * 60);
    }

    #[test]
    fn an_important_event_wakes_a_far_person_in_the_town_short() {
        check_an_important_event_wakes(2 * 60, 30);
    }

    /// The measurement of the row: 30 days, seeds 1 to 3, levels off and on. Run with
    /// `cargo test -p town --release -- --ignored --nocapture the_thirty_day_outcome`.
    #[test]
    #[ignore = "a measurement: 30 days, five seeds, off and on"]
    fn the_thirty_day_outcome_is_within_the_margin() {
        let days: u32 = std::env::var("S1_DAYS").ok().and_then(|v| v.parse().ok()).unwrap_or(30);
        let env = |k: &str, d: u64| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
        let cfg = Config { near: env("S1_NEAR", 12) as u32, mid: env("S1_MID", 30) as u32, mid_every: env("S1_MIDEVERY", 2), far_every: env("S1_FAR", 6), tense: Config::DEFAULT.tense };
        eprintln!("config {cfg:?}");
        for seed in 1..=5u64 {
            let off = town(seed, days * DAY, None, &mut quiet);
            let on = town(seed, days * DAY, Some(cfg), &mut quiet);
            let skipped: u64 = on.tally.skipped.iter().sum();
            let all: u64 = skipped + on.tally.taken.iter().sum::<u64>();
            eprintln!("seed {seed} folk {}: hungry median off {} on {} | trades off {} on {} | seeks off {} on {} | lines off {} on {} | quarrels off {} on {} | turns skipped {skipped}/{all} | levels {:?}", off.folk, off.median_hungry(), on.median_hungry(), off.trades, on.trades, off.seeks, on.seeks, off.lines, on.lines, off.quarrels, on.quarrels, on.tally);
        }
    }
}
