//! The looks a developer tries on while playing: F5 how the people are drawn, F6 how the background is drawn, F7 how
//! the people are built, F8 how large the points of the picture are; with Shift the one before. They change the picture
//! and nothing of the game's state.
//!
//! People and background take the same ten looks (`solid::looks::WORLD_LOOKS`), each by itself. The first of each list
//! is the game's own, from its style files.

use crate::game::Game;
use present::canvas::Canvas;
use platform::Key;
use present::palette as pal;
use solid::looks::WORLD_LOOKS;
use present::ui;
use solid::styles::{Rendering, Set};
use solid::{Drawing, Renderer, Styling, Val};

/// The style of the drawing, as the workshop of the pictures wrote it.
const STYLE: &str = include_str!("world-style.json");
/// The sizes of the points beside those of the looks: what a control calls them, and the lines of the picture (0: as many
/// as the screen has).
const POINTS: [(&str, f64); 2] = [("smaller", 540.0), ("as the screen's", 0.0)];
/// How long the name of what was put on is shown, in steps of the pictures.
const SAID: u64 = 240;

/// What is worn. Two pictures of one world in the same looks are the same.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Worn {
    /// How the people are drawn: 0 the game's own, else the place in `WORLD_LOOKS` and one.
    pub people: usize,
    /// How the background is drawn, in the same way.
    pub ground: usize,
    /// How the people are built: a place in `faces::builds`, or the game's own.
    pub build: Option<usize>,
    /// The size of the points: 0 that of the look, else the place in `POINTS` and one.
    pub points: usize,
}

/// What is worn, and what to say of it.
#[derive(Default)]
pub(crate) struct LooksOn {
    pub worn: Worn,
    said: Option<(String, u64)>,
}

impl Worn {
    /// The styling of the world in these looks.
    pub fn styling(self) -> Styling {
        let mut s = Val::parse(STYLE).ok().and_then(|v| Styling::read(&v).ok()).unwrap_or_else(solid::looks::start);
        // the people of the street follow its background in the file: here each goes its own way
        if let Some(of) = s.of(Renderer::AboveLive).from {
            let mut live = s.of(of).clone();
            live.own.extend(s.of(Renderer::AboveLive).own.iter().copied());
            *s.of_mut(Renderer::AboveLive) = live;
        }
        for (look, layers) in [(self.ground, [Renderer::AboveStill, Renderer::RoomStill]), (self.people, [Renderer::AboveLive, Renderer::RoomLive])] {
            if let Some(look) = look.checked_sub(1).and_then(|n| WORLD_LOOKS.get(n)) {
                for layer in layers {
                    *s.of_mut(layer) = Rendering::fresh(look);
                }
            }
        }
        if let Some((_, lines)) = self.points.checked_sub(1).and_then(|n| POINTS.get(n)) {
            for layer in Renderer::ALL {
                s.set(layer, "lines", Set::Number(*lines));
            }
        }
        // in a room, as on the street, who moves is drawn in points as large as those behind them
        let lines = solid::style_for(&s, Renderer::RoomStill).lines;
        s.set(Renderer::RoomLive, "lines", Set::Number(lines));
        // two things only a still layer has: light that spills, which who moves takes from there, and a picture made fine
        // and then small
        for layer in [Renderer::AboveLive, Renderer::RoomLive] {
            s.set(layer, "bloom", Set::Number(0.0));
            if solid::style_for(&s, layer).draw == Drawing::Fine {
                s.set(layer, "draw", Set::Draw(Drawing::Pixels));
            }
        }
        s
    }
}

/// The place after `at` in a ring of `n`, or the one before.
fn next(at: usize, n: usize, back: bool) -> usize {
    (at + if back { n - 1 } else { 1 }) % n
}

/// Takes F5 to F8; true when the key was one of them. Without `--dev` they do nothing.
pub(crate) fn key(g: &mut Game, key: Key, down: bool) -> bool {
    if !matches!(key, Key::Dev5 | Key::Dev6 | Key::Dev7 | Key::Dev8) {
        return false;
    }
    if !down || !g.dev {
        return true;
    }
    let (back, worn) = (g.runs(), &mut g.looks_on.worn);
    let (what, name, at, of) = if key == Key::Dev7 {
        let builds = faces::builds();
        let of = builds.len() + 1;
        let at = next(worn.build.map_or(0, |n| n + 1), of, back);
        worn.build = at.checked_sub(1);
        ("Build", worn.build.map(|n| builds[n].clone()), at, of)
    } else if key == Key::Dev8 {
        worn.points = next(worn.points, POINTS.len() + 1, back);
        ("Points", worn.points.checked_sub(1).map(|n| POINTS[n].0.to_string()), worn.points, POINTS.len() + 1)
    } else {
        let (what, look) = if key == Key::Dev5 { ("People", &mut worn.people) } else { ("World", &mut worn.ground) };
        let of = WORLD_LOOKS.len() + 1;
        *look = next(*look, of, back);
        (what, look.checked_sub(1).map(|n| WORLD_LOOKS[n].name.to_string()), *look, of)
    };
    let name = name.unwrap_or_else(|| "the game's own".into());
    g.looks_on.said = Some((format!("{what}: {name} ({}/{of})", at + 1), g.anim + SAID));
    true
}

/// The name of what was put on last, for a while, at the right of the head of the world: the other panels leave it free.
pub(crate) fn draw(c: &mut Canvas, g: &Game) {
    let Some((text, _)) = g.looks_on.said.as_ref().filter(|(_, until)| g.anim < *until) else { return };
    let (v, w) = (g.screen.world, c.text_width(text, 1) + 16);
    let x = v.x + v.w - w - 4;
    ui::panel(c, x, v.y + 4, w, 20);
    c.text(x + 8, v.y + 10, text, pal::INK, 1);
}

#[cfg(test)]
mod tests {
    use super::*;
    use solid::style_for;

    #[test]
    fn people_and_background_change_each_by_themselves() {
        let own = Worn::default().styling();
        let of = |s: &Styling| Renderer::ALL.map(|r| style_for(s, r));
        for n in 1..=WORLD_LOOKS.len() {
            let people = of(&Worn { people: n, ..Worn::default() }.styling());
            assert_eq!([&people[0], &people[2]], [&of(&own)[0], &of(&own)[2]], "the background stays in look {n} of the people");
            let ground = of(&Worn { ground: n, ..Worn::default() }.styling());
            assert_eq!(ground[1], of(&own)[1], "the people of the street stay in look {n} of the background");
            assert_eq!([&people[1], &people[3]].map(|live| (live.bloom, live.draw == Drawing::Fine)), [(0.0, false); 2], "what only a still layer has, in look {n}");
            assert_eq!(ground[0], solid::styles::world_look(&WORLD_LOOKS[n - 1], 1.0));
        }
    }

    #[test]
    fn the_keys_go_round_and_need_the_developer() {
        let mut g = crate::session(&crate::parse_options(&["--seed".to_string(), "1".to_string()]), false);
        g.key(Key::Dev5, true);
        assert_eq!(g.looks_on.worn, Worn::default());
        g.dev = true;
        let before = g.hash();
        for k in [Key::Dev5, Key::Dev6, Key::Dev7, Key::Dev8] {
            g.key(k, true);
        }
        assert_eq!(g.looks_on.worn, Worn { people: 1, ground: 1, build: Some(0), points: 1 });
        for _ in 0..WORLD_LOOKS.len() {
            g.key(Key::Dev5, true);
        }
        assert_eq!(g.looks_on.worn.people, 0);
        assert_eq!(before, g.hash(), "a look is no part of the game");
    }
}
