//! How long a person waits for the player's next line, and whether they answer a plain line.
//! Pure integer prototype; all inputs are plain numbers in the game's own ranges.
//!
//! Units: the formula yields seconds at the player's desk at the usual pace
//! (6 to 60). One frame moves the town by one game second, so at 60 frames a
//! second one desk second is `GAME_SECONDS_PER_BEAT` = 60 game seconds, and
//! `patience` and `tick` speak game seconds. The wait is counted on the town's
//! clock so it is the same in the game and without the window. At the fast
//! pace (60 game seconds a frame) a wait passes sixty times sooner: suggest
//! the game drops to the usual pace while a talk is open.

/// What the model reads about the person addressed.
#[derive(Clone, Copy, Debug)]
pub struct Person {
    // Temperament, percent 0..=100.
    pub openness: u8,
    pub discipline: u8,
    pub sociability: u8,
    pub warmth: u8,
    pub neuroticism: u8,
    // Tension, percent 0..=100.
    pub anxiety: u8,
    pub irritability: u8,
    pub suspicion: u8,
    // Relation to the player.
    pub familiarity: u8, // 0..=100
    pub liking: i8,      // -100..=100
    pub trust: i8,       // -100..=100
    /// On an errand or at work.
    pub busy: bool,
}

/// Game seconds that pass in one second at the player's desk at the usual pace.
pub const GAME_SECONDS_PER_BEAT: u32 = 60;
/// Bounds in game seconds (6 and 60 desk seconds).
pub const FLOOR: u32 = 6 * GAME_SECONDS_PER_BEAT;
pub const CEILING: u32 = 60 * GAME_SECONDS_PER_BEAT;

/// Game seconds this person waits for the player's next line.
///
/// The formula below gives desk seconds (6..=60); the result is that times 60.
///
/// Start at 20. Add a tenth of sociability and of warmth, a twentieth of
/// openness, discipline and familiarity and of trust (trust counts negative
/// when below zero), and a tenth of liking (negative when disliked). Subtract
/// an eighth of irritability, a tenth of anxiety, a twelfth of suspicion and a
/// twentieth of neuroticism. A busy person keeps two thirds of the result.
/// The result is held between FLOOR (6) and CEILING (60).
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
    s.clamp(6, 60) as u32 * GAME_SECONDS_PER_BEAT
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mood {
    Attending,
    Restless,
    Leaving,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Restless,
    Left,
}

/// Restlessness shows at this share (percent) of the current wait.
pub const RESTLESS_AT: u32 = 60;
/// Each line the player says shortens the next wait to this percent (never below FLOOR).
pub const SHRINK: u32 = 85;

#[derive(Clone, Debug)]
pub struct Wait {
    length: u32,
    elapsed: u32,
    mood: Mood,
}

impl Wait {
    pub fn new(p: &Person) -> Wait {
        Wait { length: patience(p), elapsed: 0, mood: Mood::Attending }
    }

    /// Length of the current wait in seconds.
    pub fn length(&self) -> u32 {
        self.length
    }

    /// Advance by `seconds`. One call gives at most one event: if a large step
    /// crosses both marks, `Restless` comes now and `Left` on the next call
    /// (even `tick(0)`), so each is seen once and in order.
    pub fn tick(&mut self, seconds: u32) -> Option<Event> {
        if self.mood == Mood::Leaving {
            return None;
        }
        self.elapsed = self.elapsed.saturating_add(seconds);
        if self.mood == Mood::Attending && self.elapsed >= self.length * RESTLESS_AT / 100 {
            self.mood = Mood::Restless;
            return Some(Event::Restless);
        }
        if self.mood == Mood::Restless && self.elapsed >= self.length {
            self.mood = Mood::Leaving;
            return Some(Event::Left);
        }
        None
    }

    /// The player said a line: the wait starts again, shorter by SHRINK percent.
    /// No effect once the person has left.
    pub fn spoke(&mut self) {
        if self.mood == Mood::Leaving {
            return;
        }
        self.length = (self.length * SHRINK / 100).max(FLOOR);
        self.elapsed = 0;
        self.mood = Mood::Attending;
    }

    pub fn mood(&self) -> Mood {
        self.mood
    }

    pub fn left(&self) -> bool {
        self.mood == Mood::Leaving
    }
}

/// Chance in thousandths that the person declines a plain line.
///
/// Start at 30. Add 3 per percent of irritability, 2 per percent of
/// suspicion, 1 per percent of anxiety, 3 per point of dislike and 2 per point
/// of distrust (only below zero), and 60 if busy. Subtract 1 per percent of
/// warmth and 1 per point of liking, trust and (a fifth of) familiarity when
/// above zero. Scale by (weight + 50) / 100, so a weight-50 line is neutral,
/// a heavy one (100) is 1.5 times likelier, a trifle (1) half as likely.
/// Held between 5 and 900 thousandths: never impossible, never certain.
pub fn refusal_permille(p: &Person, line_weight: u8) -> u32 {
    let mut c: i32 = 30;
    c += 3 * p.irritability as i32 + 2 * p.suspicion as i32 + p.anxiety as i32;
    c += 3 * (-(p.liking as i32)).max(0) + 2 * (-(p.trust as i32)).max(0);
    if p.busy {
        c += 60;
    }
    c -= p.warmth as i32;
    c -= (p.liking as i32).max(0) + (p.trust as i32).max(0) + p.familiarity as i32 / 5;
    let w = line_weight.min(100) as i32;
    c = c * (w + 50) / 100;
    c.clamp(5, 900) as u32
}

/// Whether the person declines a plain line. `draw` is any number from the
/// game's seeded generator (taken modulo 1000). `line_weight` is 1..=100 for a
/// line the player offers on their own; the caller passes 0 for a line the
/// person asked for (an answer to their question), which is always answered.
pub fn brushes_off(p: &Person, line_weight: u8, draw: u32) -> bool {
    if line_weight == 0 {
        return false;
    }
    draw % 1000 < refusal_permille(p, line_weight)
}

/// What the player may see, for the composer line. No number, no meter.
pub fn sign(mood: Mood) -> &'static str {
    match mood {
        Mood::Attending => "They are listening.",
        Mood::Restless => "They glance away.",
        Mood::Leaving => "They turn to go.",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> Person {
        Person {
            openness: 50, discipline: 50, sociability: 50, warmth: 50, neuroticism: 50,
            anxiety: 20, irritability: 20, suspicion: 20,
            familiarity: 30, liking: 0, trust: 0, busy: false,
        }
    }

    fn pct() -> Vec<u8> { vec![0, 1, 7, 13, 25, 40, 50, 63, 77, 90, 99, 100] }
    fn rel() -> Vec<i8> { vec![-100, -77, -50, -13, -1, 0, 1, 13, 50, 77, 100] }

    type Set = fn(&mut Person, i32);
    fn inputs() -> Vec<(&'static str, Set, bool, Vec<i32>)> {
        let u: Vec<i32> = pct().into_iter().map(|v| v as i32).collect();
        let r: Vec<i32> = rel().into_iter().map(|v| v as i32).collect();
        vec![
            ("openness", |p, v| p.openness = v as u8, true, u.clone()),
            ("discipline", |p, v| p.discipline = v as u8, true, u.clone()),
            ("sociability", |p, v| p.sociability = v as u8, true, u.clone()),
            ("warmth", |p, v| p.warmth = v as u8, true, u.clone()),
            ("neuroticism", |p, v| p.neuroticism = v as u8, false, u.clone()),
            ("anxiety", |p, v| p.anxiety = v as u8, false, u.clone()),
            ("irritability", |p, v| p.irritability = v as u8, false, u.clone()),
            ("suspicion", |p, v| p.suspicion = v as u8, false, u.clone()),
            ("familiarity", |p, v| p.familiarity = v as u8, true, u.clone()),
            ("liking", |p, v| p.liking = v as i8, true, r.clone()),
            ("trust", |p, v| p.trust = v as i8, true, r.clone()),
            ("busy", |p, v| p.busy = v != 0, false, vec![0, 1]),
        ]
    }

    fn bases() -> Vec<Person> {
        let lo = Person { openness: 0, discipline: 0, sociability: 0, warmth: 0, neuroticism: 100,
            anxiety: 100, irritability: 100, suspicion: 100, familiarity: 0, liking: -100, trust: -100, busy: true };
        let hi = Person { openness: 100, discipline: 100, sociability: 100, warmth: 100, neuroticism: 0,
            anxiety: 0, irritability: 0, suspicion: 0, familiarity: 100, liking: 100, trust: 100, busy: false };
        vec![base(), lo, hi, Person { busy: true, ..base() }]
    }

    #[test]
    fn monotone_in_every_input() {
        for b in bases() {
            for (name, set, higher_good, vals) in inputs() {
                let mut last: Option<u32> = None;
                // walk values in the good direction (ascending if higher is good)
                let mut vs = vals.clone();
                if !higher_good { vs.reverse(); }
                for v in vs {
                    let mut p = b;
                    set(&mut p, v);
                    let t = patience(&p);
                    if let Some(l) = last {
                        assert!(t >= l, "{name}={v}: {t} < {l}");
                    }
                    last = Some(t);
                }
            }
        }
    }

    #[test]
    fn floor_and_ceiling_hold() {
        let mut seen_floor = false;
        for b in bases() {
            for (_, set, _, vals) in inputs() {
                for v in vals {
                    let mut p = b;
                    set(&mut p, v);
                    let t = patience(&p);
                    assert!((FLOOR..=CEILING).contains(&t));
                    seen_floor |= t == FLOOR;
                }
            }
        }
        assert!(seen_floor, "grid never reaches the floor");
    }

    #[test]
    fn the_best_reaches_the_ceiling_and_the_worst_the_floor_by_the_formula() {
        // The formula before the clamp, as the doc comment gives it.
        let raw = |p: &Person| -> i32 {
            let mut s = 20 + p.sociability as i32 / 10 + p.warmth as i32 / 10 + p.openness as i32 / 20
                + p.discipline as i32 / 20 + p.familiarity as i32 / 20 + p.liking as i32 / 10 + p.trust as i32 / 20
                - p.irritability as i32 / 8 - p.anxiety as i32 / 10 - p.suspicion as i32 / 12 - p.neuroticism as i32 / 20;
            if p.busy {
                s = s * 2 / 3;
            }
            s
        };
        let best = Person {
            openness: 100, discipline: 100, sociability: 100, warmth: 100, neuroticism: 0,
            anxiety: 0, irritability: 0, suspicion: 0, familiarity: 100, liking: 100, trust: 100, busy: false,
        };
        let worst = Person {
            openness: 0, discipline: 0, sociability: 0, warmth: 0, neuroticism: 100,
            anxiety: 100, irritability: 100, suspicion: 100, familiarity: 0, liking: -100, trust: -100, busy: true,
        };
        // Best: 20+10+10+5+5+5+10+5 = 70, above 60, so the clamp is what holds it.
        assert_eq!(raw(&best), 70);
        assert!(raw(&best) > 60);
        assert_eq!(patience(&best), CEILING);
        // Worst: 20-5-5-12... is far below 6, so the clamp lifts it.
        assert!(raw(&worst) < 6, "{}", raw(&worst));
        assert_eq!(patience(&worst), FLOOR);
    }

    #[test]
    fn tick_events_once_in_order_for_any_step() {
        for b in bases() {
            for step in [0u32, 1, 2, 3, 5, 7, 60, 1000, u32::MAX] {
                let mut w = Wait::new(&b);
                let mut ev = vec![];
                for _ in 0..5000 {
                    if let Some(e) = w.tick(step.max(if step == 0 { 1 } else { 0 })) { ev.push(e); }
                }
                assert_eq!(ev, vec![Event::Restless, Event::Left], "step {step}");
                assert!(w.left());
                assert_eq!(w.mood(), Mood::Leaving);
            }
            // one large step, then zero steps
            let mut w = Wait::new(&b);
            assert_eq!(w.tick(10_000), Some(Event::Restless));
            assert_eq!(w.tick(0), Some(Event::Left));
            assert_eq!(w.tick(0), None);
        }
    }

    #[test]
    fn spoke_restarts_and_shortens_to_floor() {
        let mut w = Wait::new(&bases()[2]);
        let mut prev = w.length();
        let mut hit_floor = false;
        for _ in 0..40 {
            w.tick(1);
            w.tick(prev); // may go restless
            w.spoke();
            assert_eq!(w.mood(), Mood::Attending);
            assert!(w.length() <= prev);
            assert!(w.length() >= FLOOR);
            hit_floor |= w.length() == FLOOR;
            prev = w.length();
        }
        assert!(hit_floor);
        assert!(!w.left());
        // a restart really restarts: no event right after speaking
        let mut w = Wait::new(&base());
        w.tick(w.length() * 6 / 10);
        w.spoke();
        assert_eq!(w.tick(1), None);
    }

    fn share(p: &Person, weight: u8) -> u32 {
        (0..1000).filter(|&d| brushes_off(p, weight, d)).count() as u32
    }

    #[test]
    fn brush_off_bounds() {
        let warm = Person { openness: 70, discipline: 60, sociability: 70, warmth: 85, neuroticism: 20,
            anxiety: 5, irritability: 5, suspicion: 5, familiarity: 80, liking: 70, trust: 70, busy: false };
        let foe = Person { openness: 30, discipline: 40, sociability: 30, warmth: 15, neuroticism: 70,
            anxiety: 40, irritability: 80, suspicion: 70, familiarity: 20, liking: -60, trust: -50, busy: false };
        assert!(share(&warm, 50) < 50, "warm: {}", share(&warm, 50));
        assert!(share(&foe, 50) > 600, "foe: {}", share(&foe, 50));
        for p in bases() {
            for w in [1u8, 50, 100] {
                let s = share(&p, w);
                assert!((5..=900).contains(&s), "never impossible nor certain: {s}");
            }
            // a line the person asked for (weight 0) is always answered
            assert_eq!(share(&p, 0), 0);
        }
    }

    #[test]
    fn signs_are_distinct() {
        assert_ne!(sign(Mood::Attending), sign(Mood::Restless));
        assert_ne!(sign(Mood::Restless), sign(Mood::Leaving));
    }

    #[test]
    fn table() {
        let t = |o, d, so, w, n, a, i, s, f, l, tr, b| Person {
            openness: o, discipline: d, sociability: so, warmth: w, neuroticism: n,
            anxiety: a, irritability: i, suspicion: s, familiarity: f, liking: l, trust: tr, busy: b,
        };
        let cases: Vec<(&str, Person)> = vec![
            ("warm friend, leisure", t(60, 50, 70, 80, 30, 10, 10, 5, 80, 70, 70, false)),
            ("warm friend, at work", t(60, 50, 70, 80, 30, 10, 10, 5, 80, 70, 70, true)),
            ("stranger, leisure", t(50, 50, 50, 50, 50, 20, 20, 20, 0, 0, 0, false)),
            ("stranger, at work", t(50, 50, 50, 50, 50, 20, 20, 20, 0, 0, 0, true)),
            ("wary stranger", t(40, 50, 40, 40, 60, 40, 30, 70, 0, 0, -20, false)),
            ("irritable acquaintance", t(40, 40, 50, 40, 60, 30, 80, 30, 30, 0, 0, false)),
            ("dislikes the player", t(40, 50, 40, 30, 50, 20, 50, 50, 40, -60, -40, false)),
            ("frightened", t(40, 40, 40, 50, 80, 85, 20, 60, 10, 0, -10, false)),
        ];
        let g: Vec<u32> = cases.iter().map(|(_, p)| patience(p)).collect();
        for ((name, p), g) in cases.iter().zip(&g) {
            println!("{:<24} {:>10} {:>10} {:>12}", name, g, g / GAME_SECONDS_PER_BEAT, share(p, 50));
        }
        // Order: each case that should wait longer does.
        assert!(g[0] > g[1], "leisure waits longer than work, friend");
        assert!(g[2] > g[3], "leisure waits longer than work, stranger");
        assert!(g[0] > g[2], "a warm friend outwaits a stranger");
        assert!(g[1] > g[3], "a friend at work outwaits a stranger at work");
        assert!(g[2] > g[4], "a stranger outwaits a wary one");
        assert!(g[2] > g[5], "a stranger outwaits an irritable acquaintance");
        assert!(g[2] > g[6], "a stranger outwaits one who dislikes the player");
        assert!(g[2] > g[7], "a stranger outwaits a frightened one");
    }
}
