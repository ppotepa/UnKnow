//! The music director: reads the situation each frame and says what the music should play.
//! Pure: no `Game`, no sound. Packet DIR; the rules are §3 of docs/music-implementation.md.

use audio::{Cue, ThemeId};

/// Frames of Fear after the last fright (6 s at 60 frames a second).
const FEAR_FRAMES: u32 = 360;
/// Frames between two steps down of Fear's intensity (3 s).
const FEAR_STEP: u32 = 180;
/// Frames a calmer theme must be wished for before it replaces the current one (1 s).
const SETTLE_FRAMES: u32 = 60;
/// Frames an intensity must have been lower before it drops (3 s).
const DROP_FRAMES: u32 = 180;
/// Tension from which the town's mood theme is wished.
const TENSION_THEME: u16 = 40_000;
/// Tension from which Day is livelier and Night is not silent.
const TENSION_LIVELY: u16 = 20_000;

/// What the director needs to know about this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(not(test), allow(dead_code))]
pub struct Situation {
    /// `Some(recognised)` while in a conversation.
    pub talking: Option<bool>,
    /// The player is in the tavern.
    pub in_tavern: bool,
    /// Game hour, 0 to 23.
    pub hour: u8,
    /// Town mood level, 0 to 65535.
    pub tension: u16,
    /// A fright or shock near the player this frame.
    pub fright: bool,
    /// The dinner bell rang this frame.
    pub bell: bool,
    /// Start of a run, or the title.
    pub title: bool,
}

/// What the music is told to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(not(test), allow(dead_code))]
pub enum Order {
    /// Move to this theme and intensity.
    Cue(Cue),
    /// Play this theme's stinger at once.
    Stinger(ThemeId),
}

/// The music director. Keep one for the whole run and call `update` every frame.
#[derive(Clone, Debug, Default)]
#[cfg_attr(not(test), allow(dead_code))]
pub struct Director {
    /// The theme the music is on (or was last moved to).
    current: Option<ThemeId>,
    /// The intensity the music is on.
    level: u8,
    /// Frames the intensity has been lower than wished.
    low_frames: u32,
    /// A calmer theme waiting for its settle time.
    pending: Option<ThemeId>,
    /// Frames the pending theme has been wished in a row.
    pending_frames: u32,
    /// Frames of Fear left.
    fear_left: u32,
    /// Frames since the last fright.
    fear_age: u32,
    /// The last cue given, so that an unchanged one is not repeated.
    emitted: Option<Cue>,
}

#[cfg_attr(not(test), allow(dead_code))]
impl Director {
    /// A director that has heard nothing yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// Called once per game frame (60 per second). Returns orders to give the music this frame (usually none).
    pub fn update(&mut self, s: &Situation) -> Vec<Order> {
        let mut out = Vec::new();
        if s.fright {
            if self.fear_left == 0 {
                out.push(Order::Stinger(ThemeId::Fear));
            }
            self.fear_left = FEAR_FRAMES;
            self.fear_age = 0;
        }
        if s.bell {
            out.push(Order::Stinger(ThemeId::Hearth));
        }
        let wish = self.wish(s);
        self.settle(wish, s);
        if let Some(theme) = self.current {
            self.ease(theme, s);
            let cue = Cue {
                theme,
                intensity: self.level,
            };
            if self.emitted != Some(cue) {
                out.push(Order::Cue(cue));
                self.emitted = Some(cue);
            }
        }
        if self.fear_left > 0 {
            self.fear_left -= 1;
            self.fear_age = self.fear_age.saturating_add(1);
        }
        out
    }

    /// The theme wished this frame, by precedence.
    fn wish(&self, s: &Situation) -> ThemeId {
        if self.fear_left > 0 {
            return ThemeId::Fear;
        }
        if let Some(recognised) = s.talking {
            return if recognised {
                ThemeId::Friend
            } else {
                ThemeId::Stranger
            };
        }
        if s.title {
            return ThemeId::Hearth;
        }
        if s.tension >= TENSION_THEME {
            return ThemeId::Tension;
        }
        if s.in_tavern {
            return ThemeId::Tavern;
        }
        if s.hour >= 21 || s.hour < 5 {
            ThemeId::Night
        } else {
            ThemeId::Day
        }
    }

    /// Decides whether the wished theme replaces the current one this frame.
    fn settle(&mut self, wish: ThemeId, s: &Situation) {
        let Some(cur) = self.current else {
            self.switch(wish, s);
            return;
        };
        if cur == wish {
            self.pending = None;
            self.pending_frames = 0;
            return;
        }
        if immediate(cur) || immediate(wish) {
            self.switch(wish, s);
            return;
        }
        if self.pending == Some(wish) {
            self.pending_frames += 1;
        } else {
            self.pending = Some(wish);
            self.pending_frames = 1;
        }
        if self.pending_frames >= SETTLE_FRAMES {
            self.switch(wish, s);
        }
    }

    /// Moves to a theme at the intensity that theme wants now.
    fn switch(&mut self, theme: ThemeId, s: &Situation) {
        self.current = Some(theme);
        self.level = intensity(theme, s, self.fear_age);
        self.low_frames = 0;
        self.pending = None;
        self.pending_frames = 0;
    }

    /// Rises at once; falls only after it has been lower for 3 s (Fear falls on its own pace).
    fn ease(&mut self, theme: ThemeId, s: &Situation) {
        let want = intensity(theme, s, self.fear_age);
        if want >= self.level || theme == ThemeId::Fear {
            self.level = want;
            self.low_frames = 0;
        } else {
            self.low_frames += 1;
            if self.low_frames >= DROP_FRAMES {
                self.level = want;
                self.low_frames = 0;
            }
        }
    }
}

/// Conversation and Fear change at once; every other change waits for its settle time.
fn immediate(theme: ThemeId) -> bool {
    matches!(theme, ThemeId::Fear | ThemeId::Friend | ThemeId::Stranger)
}

/// The intensity a theme asks for in this situation.
fn intensity(theme: ThemeId, s: &Situation, fear_age: u32) -> u8 {
    match theme {
        ThemeId::Fear => 3u8.saturating_sub(u8::try_from(fear_age / FEAR_STEP).unwrap_or(u8::MAX)),
        ThemeId::Tension => match s.tension {
            0..=49_999 => 1,
            50_000..=59_999 => 2,
            _ => 3,
        },
        ThemeId::Day => {
            if s.tension >= TENSION_LIVELY {
                3
            } else {
                2
            }
        }
        ThemeId::Night => {
            if s.tension >= TENSION_LIVELY {
                2
            } else {
                1
            }
        }
        ThemeId::Tavern | ThemeId::Friend | ThemeId::Stranger | ThemeId::Hearth => 2,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day() -> Situation {
        Situation {
            hour: 12,
            ..Situation::default()
        }
    }

    fn cue(theme: ThemeId, intensity: u8) -> Order {
        Order::Cue(Cue { theme, intensity })
    }

    /// Runs `n` frames of `s`; returns each frame's orders.
    fn run(d: &mut Director, s: &Situation, n: usize) -> Vec<Vec<Order>> {
        (0..n).map(|_| d.update(s)).collect()
    }

    /// The frames at which a cue was given, with the cue.
    fn cues(frames: &[Vec<Order>]) -> Vec<(usize, Cue)> {
        frames
            .iter()
            .enumerate()
            .flat_map(|(i, orders)| {
                orders.iter().filter_map(move |o| match o {
                    Order::Cue(c) => Some((i, *c)),
                    Order::Stinger(_) => None,
                })
            })
            .collect()
    }

    #[test]
    fn fright_gives_fear_at_once_with_a_stinger() {
        let mut d = Director::new();
        let first = d.update(&day());
        assert_eq!(first, vec![cue(ThemeId::Day, 2)]);
        let s = Situation {
            fright: true,
            ..day()
        };
        let orders = d.update(&s);
        assert!(orders.contains(&Order::Stinger(ThemeId::Fear)));
        assert!(orders.contains(&cue(ThemeId::Fear, 3)));
    }

    #[test]
    fn fear_holds_six_seconds_then_calm_returns() {
        let mut d = Director::new();
        d.update(&day());
        let fright = Situation {
            fright: true,
            ..day()
        };
        let mut frames = vec![d.update(&fright)];
        frames.extend(run(&mut d, &day(), 400));
        let got = cues(&frames);
        // frame 0 is the fright; Fear falls to 2 after 3 s, Day returns at 6 s
        assert!(got.contains(&(
            180,
            Cue {
                theme: ThemeId::Fear,
                intensity: 2
            }
        )));
        assert!(got.contains(&(
            360,
            Cue {
                theme: ThemeId::Day,
                intensity: 2
            }
        )));
        let calm = got.iter().find(|(_, c)| c.theme == ThemeId::Day);
        assert_eq!(calm.map(|(i, _)| *i), Some(360));
    }

    #[test]
    fn a_second_fright_restarts_fear() {
        let mut d = Director::new();
        d.update(&day());
        let fright = Situation {
            fright: true,
            ..day()
        };
        d.update(&fright);
        run(&mut d, &day(), 300);
        let again = d.update(&fright);
        // no second Fear stinger while Fear is still on; intensity back to 3
        assert_eq!(again, vec![cue(ThemeId::Fear, 3)]);
        let rest = run(&mut d, &day(), 359);
        assert!(cues(&rest).iter().all(|(_, c)| c.theme == ThemeId::Fear));
    }

    #[test]
    fn recognised_talk_gives_friend_and_stranger_gives_stranger_at_once() {
        let mut d = Director::new();
        d.update(&day());
        let friend = Situation {
            talking: Some(true),
            ..day()
        };
        assert_eq!(d.update(&friend), vec![cue(ThemeId::Friend, 2)]);
        let stranger = Situation {
            talking: Some(false),
            ..day()
        };
        assert_eq!(d.update(&stranger), vec![cue(ThemeId::Stranger, 2)]);
        assert_eq!(d.update(&day()), vec![cue(ThemeId::Day, 2)]);
    }

    #[test]
    fn alternating_the_tavern_every_frame_gives_at_most_two_cues() {
        let mut d = Director::new();
        let frames: Vec<Vec<Order>> = (0..300)
            .map(|i| {
                let s = Situation {
                    in_tavern: i % 2 == 1,
                    ..day()
                };
                d.update(&s)
            })
            .collect();
        assert!(cues(&frames).len() <= 2);
    }

    #[test]
    fn night_comes_after_one_second_of_wish() {
        let mut d = Director::new();
        run(&mut d, &day(), 60);
        let night = Situation {
            hour: 22,
            ..Situation::default()
        };
        let frames = run(&mut d, &night, 80);
        let got = cues(&frames);
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].0, 59, "Night at the 60th frame of the wish");
        assert_eq!(got[0].1.theme, ThemeId::Night);
        assert_eq!(got[0].1.intensity, 1, "Night is not silent at quiet tension");
    }

    #[test]
    fn no_cue_is_repeated_in_a_row() {
        let mut d = Director::new();
        let mut seq = Vec::new();
        for i in 0..2000usize {
            seq.push(Situation {
                in_tavern: (i / 37) % 2 == 0,
                hour: ((i / 50) % 24) as u8,
                tension: ((i / 13) % 7) as u16 * 10_000,
                talking: if (i / 90) % 5 == 0 {
                    Some(i % 2 == 0)
                } else {
                    None
                },
                fright: i % 401 == 0,
                ..Situation::default()
            });
        }
        let mut last: Option<Cue> = None;
        for s in &seq {
            for o in d.update(s) {
                if let Order::Cue(c) = o {
                    assert_ne!(Some(c), last);
                    last = Some(c);
                }
            }
        }
    }

    #[test]
    fn the_usual_levels_are_one_higher_and_fear_is_unchanged() {
        let quiet = day();
        let lively = Situation {
            tension: TENSION_LIVELY,
            ..day()
        };
        let night = |tension| Situation {
            hour: 23,
            tension,
            ..Situation::default()
        };
        assert_eq!(intensity(ThemeId::Day, &quiet, 0), 2);
        assert_eq!(intensity(ThemeId::Day, &lively, 0), 3);
        assert_eq!(intensity(ThemeId::Night, &night(0), 0), 1);
        assert_eq!(intensity(ThemeId::Night, &night(TENSION_LIVELY), 0), 2);
        assert_eq!(intensity(ThemeId::Tavern, &quiet, 0), 2);
        for theme in [ThemeId::Friend, ThemeId::Stranger, ThemeId::Hearth] {
            assert_eq!(intensity(theme, &quiet, 0), 2);
        }
        assert_eq!(intensity(ThemeId::Fear, &quiet, 0), 3);
        assert_eq!(intensity(ThemeId::Fear, &quiet, FEAR_STEP), 2);
    }

    #[test]
    fn tension_theme_starts_at_one_and_rises_with_the_mood() {
        let at = |tension| Situation {
            tension,
            ..day()
        };
        assert_eq!(intensity(ThemeId::Tension, &at(0), 0), 1);
        assert_eq!(intensity(ThemeId::Tension, &at(39_999), 0), 1);
        assert_eq!(intensity(ThemeId::Tension, &at(TENSION_THEME), 0), 1);
        assert_eq!(intensity(ThemeId::Tension, &at(50_000), 0), 2);
        assert_eq!(intensity(ThemeId::Tension, &at(60_000), 0), 3);
    }

    #[test]
    fn the_dinner_bell_gives_a_hearth_stinger() {
        let mut d = Director::new();
        d.update(&day());
        let bell = Situation {
            bell: true,
            ..day()
        };
        assert_eq!(d.update(&bell), vec![Order::Stinger(ThemeId::Hearth)]);
    }

    #[test]
    fn the_title_gives_hearth_and_high_tension_gives_tension_after_one_second() {
        let mut d = Director::new();
        let title = Situation {
            title: true,
            ..day()
        };
        assert_eq!(d.update(&title), vec![cue(ThemeId::Hearth, 2)]);

        let mut d = Director::new();
        d.update(&day());
        let mood = Situation {
            tension: 60_000,
            ..day()
        };
        let got = cues(&run(&mut d, &mood, 80));
        // Day rises to 3 at once (tension >= 20000); Tension replaces it after 1 s
        assert_eq!(
            got,
            vec![
                (
                    0,
                    Cue {
                        theme: ThemeId::Day,
                        intensity: 3
                    }
                ),
                (
                    59,
                    Cue {
                        theme: ThemeId::Tension,
                        intensity: 3
                    }
                ),
            ]
        );
    }
}

/// Player anxiety from which a fright is heard in the music (half of the scale).
const FRIGHT_ANXIETY: u16 = 32_768;

/// Reads this frame's situation from the game. `last` is the game time of the previous frame,
/// so that the dinner bell is heard once, on the frame its time is crossed.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn situation(g: &crate::game::Game, last: kernel::GameTime) -> Situation {
    use kernel::GameTime;
    let now = g.sim.now();
    let world = g.sim.world();
    Situation {
        talking: g.conv.as_ref().map(|c| g.known.recognised(c.who)),
        in_tavern: g.room.as_ref().is_some_and(|r| world.place(r.place).kind == world::PlaceKind::Tavern),
        hour: ((now.0 % GameTime::DAY) / GameTime::HOUR) as u8,
        tension: g.sim.mood().level().0,
        fright: g.player_tension.anxiety.0 >= FRIGHT_ANXIETY,
        bell: g.winter.as_ref().is_some_and(|w| last < w.clock.bell && now >= w.clock.bell),
        title: g.age < 240,
    }
}
