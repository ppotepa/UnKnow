//! The player's side: status, what is in the ring, the book and the chat, drawn by
//! `pane` beside the world from the same layout table the screen was cut from.
//! Each widget's model is built by one function from the player's own state
//! (decision 37): what the character has seen, heard or read.
//!
//! The side does not take keys yet: no key changes behaviour because of it. While an
//! old full-screen screen is open (talk, book, board, shop, the register's menu) the
//! world takes the whole frame as before and the side is not drawn.

mod book;
mod chat;
mod focus;
mod status;

use crate::game::Game;
use crate::screen::Screen;
use pane::widgets::{self, Side};
use pane::{Font, FrameSurface, Input, Painter, Pointer, Theme, Ui};

/// True while an old screen covers the whole frame.
pub(crate) fn covered(g: &Game) -> bool {
    g.conv.is_some() || g.inv.is_some() || g.reading.is_some() || g.winter_cursor().is_some()
}

/// The screen to use now: the chosen one, or the whole frame while an old screen covers it.
pub(crate) fn screen_for(g: &Game, chosen: Screen) -> Screen {
    if covered(g) { Screen::whole() } else { chosen }
}

/// The pointer as the side reads it: where the game's mouse is in frame pixels, far away
/// when it is not over the frame. Clicks are not passed yet.
fn pointer(g: &Game) -> Pointer {
    if g.pointer.shown {
        Pointer { x: g.pointer.x, y: g.pointer.y, ..Default::default() }
    } else {
        Pointer { x: -1000, y: -1000, ..Default::default() }
    }
}

/// Draws the side into the screen's `side` rectangle, over whatever lies there.
pub(crate) fn draw(frame: &mut platform::Frame, g: &Game) {
    if covered(g) || !g.screen.has_side() {
        return;
    }
    let Ok(placed) = crate::screen::solve(g.screen.table, g.screen.frame) else { return };
    let colors: [platform::Rgb; 64] = std::array::from_fn(|i| frame.palette[i]);
    let theme = Theme::generate(g.sim.world().params.seed, &colors);
    let font = Font::proportional();
    let input = Input { pointer: pointer(g), nav: Vec::new() };
    let (status, focus, book, chat, composer) = (status::model(g), focus::model(g), book::model(g), chat::model(g), chat::composer(g));
    let side = g.screen.side;
    let mut surface = FrameSurface::new(frame);
    let mut painter = Painter::new(&mut surface);
    painter.set_clip(side);
    let mut ui = Ui::docked(&mut painter, &theme, &font, &input, side, false);
    let models = Side { status: &status, focus: &focus, book: &book, chat: &chat, composer: &composer };
    widgets::side(&mut ui, &placed, &models, "none", &mut 0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Target;
    use crate::lines::{Source, Thread};
    use kernel::PersonId;
    use platform::{SCREEN_H, SCREEN_W};
    use present::canvas::Canvas;
    use world::Params;

    /// The demo town at noon, with the screen cut by the default table.
    fn noon() -> Game {
        let mut g = Game::new(&Params { seed: 1, size: 44, people: 16 }, 32);
        g.sim.advance(6 * 3600);
        g.screen = Screen::from_table(pane::layout::DEFAULT).unwrap();
        g
    }

    fn within(v: pane::Rect, (x, y, w, h): (i32, i32, i32, i32)) -> bool {
        x >= v.x && y >= v.y && x + w <= v.x + v.w && y + h <= v.y + v.h
    }

    #[test]
    fn the_default_table_gives_the_world_six_tenths() {
        let s = Screen::from_table(pane::layout::DEFAULT).unwrap();
        let w = SCREEN_W as i32;
        assert!((s.world.w - w * 60 / 100).abs() <= 1, "world {}", s.world.w);
        assert_eq!((s.world.x, s.world.y, s.world.h), (0, 0, SCREEN_H as i32));
        assert_eq!(s.side.x, s.world.x + s.world.w);
        assert_eq!(s.side.x + s.side.w, w);
        assert_eq!(s.side.h, SCREEN_H as i32);
        assert!(s.has_side() && !Screen::whole().has_side());
    }

    #[test]
    fn the_side_draws_nothing_inside_the_world_and_fills_its_own_part() {
        const SENTINEL: u8 = 250;
        let g = noon();
        let mut frame = platform::Frame::new();
        present::palette::apply(&present::palette::PALETTES[0], &mut frame);
        frame.pixels.fill(SENTINEL);
        draw(&mut frame, &g);
        let (v, s) = (g.screen.world, g.screen.side);
        let w = SCREEN_W as i32;
        let at = |x: i32, y: i32| frame.pixels[(y * w + x) as usize];
        for y in 0..SCREEN_H as i32 {
            for x in v.x..v.x + v.w {
                assert_eq!(at(x, y), SENTINEL, "the side drew at {x},{y} in the world");
            }
        }
        let touched = (s.y..s.y + s.h).flat_map(|y| (s.x..s.x + s.w).map(move |x| (x, y))).filter(|&(x, y)| at(x, y) != SENTINEL).count();
        assert_eq!(touched as i32, s.w * s.h, "the side leaves part of its rectangle undrawn");
    }

    #[test]
    fn the_world_layers_stay_out_of_the_side() {
        let mut frame = platform::Frame::new();
        let c = Canvas::new(&mut frame);
        let g = noon();
        let v = g.screen.world;
        let long = "The keeper of the store turns you away: the shelves are empty and the cart from the valley has not come since the snow began.";
        let header = crate::view::header_rect(v, c.text_width(&crate::view::header_text(&g), 1));
        assert!(within(v, header), "header {header:?}");
        for hint in ["Tab your things", "Z act   Tab your things", "Z act   Tab winter & pack   Day 1/2   Bell 20:00"] {
            let (_, r) = crate::view::hint_layout(&c, v, hint);
            assert!(within(v, r), "hint {r:?}");
        }
        let (_, toast) = crate::view::toast_layout(&c, v, long);
        assert!(within(v, toast), "toast {toast:?}");
    }

    #[test]
    fn an_old_full_screen_screen_takes_the_whole_frame_and_hides_the_side() {
        let mut g = noon();
        let split = g.screen;
        assert_eq!(screen_for(&g, split), split);
        g.inv = Some(0);
        assert_eq!(screen_for(&g, split), Screen::whole());
        let mut frame = platform::Frame::new();
        frame.pixels.fill(7);
        draw(&mut frame, &g);
        assert!(frame.pixels.iter().all(|&p| p == 7));
    }

    /// Words of a text, split at anything that is not a letter.
    fn has_word(text: &str, word: &str) -> bool {
        text.split(|c: char| !c.is_alphabetic()).any(|w| w == word)
    }

    /// A person standing where the player can act on them, with the player at their feet.
    fn someone_in_the_ring(g: &mut Game) -> PersonId {
        for i in 0..g.player.0 {
            let who = PersonId(i);
            if g.sim.bodies()[who.index()].inside.is_some() {
                continue;
            }
            (g.x, g.y) = g.feet(who);
            if g.target() == Some(Target::Person(who)) {
                return who;
            }
        }
        panic!("nobody outdoors can be put in the ring");
    }

    #[test]
    fn a_person_whose_name_is_not_known_is_worded_by_what_can_be_seen() {
        let mut g = noon();
        let who = someone_in_the_ring(&mut g);
        assert!(!g.known.named(who));
        let name = g.sim.world().person(who).name.clone();
        let seen = g.known.describe(g.sim.world(), who);
        let card = focus::model(&g);
        assert_eq!(card.title.to_lowercase(), seen.to_lowercase());
        assert_eq!(card.offers.first().map(|o| o.0), Some('T'));
        g.note_line(Thread::Person(who), Source::Heard, Some(who), "Good day to you.".to_string(), None);
        g.note_line(Thread::Here, Source::Heard, Some(who), "The well is low.".to_string(), None);
        let talk = chat::model(&g);
        let lines: Vec<&pane::chat::Line> = talk.threads().iter().flat_map(|t| t.lines.iter()).collect();
        assert!(lines.len() >= 2);
        for l in &lines {
            assert_eq!(l.speaker, seen);
        }
        for part in name.split_whitespace() {
            assert!(!has_word(&card.title, part), "the card names {part}");
            for th in talk.threads() {
                assert!(!has_word(&th.title, part), "a thread names {part}");
                assert!(th.lines.iter().all(|l| !has_word(&l.speaker, part)), "a line names {part}");
            }
        }
        // Once the name is tied to the face, both show it.
        g.known.introduce(who, crate::known::How::Greeted, 0);
        let first = name.split(' ').next().unwrap();
        assert!(has_word(&focus::model(&g).title, first));
        assert!(chat::model(&g).threads().iter().flat_map(|t| t.lines.iter()).all(|l| l.speaker == first));
    }

    #[test]
    fn with_nothing_in_the_ring_the_card_shows_the_character() {
        let mut g = noon();
        (g.x, g.y) = (-4000, -4000);
        assert_eq!(g.target(), None);
        let card = focus::model(&g);
        assert_eq!(card.title, "You");
        assert!(card.offers.is_empty() && card.portrait.is_some());
    }

    #[test]
    fn the_status_says_what_the_header_said() {
        let g = noon();
        let s = status::model(&g);
        let header = crate::view::header_text(&g);
        assert!(header.starts_with(&s.place));
        assert!(header.contains(&format!("day {}  {:02}:{:02}", s.day, s.hour, s.minute)), "{header}");
        assert!(header.ends_with(&format!("health {}", s.health)), "{header}");
        assert_eq!(s.coins, g.soc.goods[g.player.index()].coins);
        let b = book::model(&g);
        assert_eq!(b.tab, 1);
        assert!(!b.self_lines.is_empty());
    }
}
