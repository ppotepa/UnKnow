//! The player's side: status, what is in the ring, the book and the chat, drawn by
//! `pane` beside the world from the same layout table the screen was cut from.
//! Each widget's model is built by one function from the player's own state
//! (decision 37): what the character has seen, heard or read.
//!
//! Who holds the keys is `crate::focus`: the book takes them by an arrow, Tab or a tab
//! letter, and its rows answer Enter and the pointer. A talk is in the composer
//! (composer.rs); the board, trade, terms and the register's menu are windows over the
//! world (windows.rs).

mod book;
pub(crate) mod chat;
pub(crate) mod composer;
pub(crate) mod say;
pub(crate) mod focus;
pub(crate) mod research;
pub(crate) mod status;

pub(crate) use chat::State as ChatState;

use crate::game::Game;
use pane::widgets::{self, Side};
use pane::{Font, FrameSurface, Input, Painter, Pointer, Theme, Ui};

/// The pointer as the side reads it: where the game's mouse is in frame pixels, far away
/// when it is not over the frame. Clicks are not passed yet.
fn pointer(g: &Game) -> Pointer {
    if g.pointer.shown {
        Pointer { x: g.pointer.x, y: g.pointer.y, wheel: g.side.take_wheel(), ..Default::default() }
    } else {
        Pointer { x: -1000, y: -1000, ..Default::default() }
    }
}

/// Draws the side into the screen's `side` rectangle, over whatever lies there.
pub(crate) fn draw(frame: &mut platform::Frame, g: &Game) {
    crate::windows::draw(frame, g);
    let Ok(mut placed) = crate::screen::solve(g.screen.table, g.screen.frame) else { return };
    let colors: [platform::Rgb; 64] = std::array::from_fn(|i| frame.palette[i]);
    let theme = Theme::generate(g.sim.world().params.seed, &colors);
    let font = Font::proportional();
    // A talk's composer grows into the chat's lines as its rows need, and is drawn apart.
    let talk = composer::place(g, &font, &mut placed);
    if talk.is_some() {
        placed.retain(|p| p.id != "composer");
    }
    // With the living world on, the composer's place holds the free line when no talk is open.
    let line = if talk.is_none() && g.say.on { pane::layout::find(&placed, "composer").map(|p| p.rect) } else { None };
    if line.is_some() {
        placed.retain(|p| p.id != "composer");
    }
    let input = Input { pointer: pointer(g), nav: Vec::new() };
    let (status, focus, book, chat, composer) = (status::model(g), focus::model(g), book::model(g), chat::model(g), chat::composer(g));
    let side = g.screen.side;
    let open = chat::open_thread(g);
    g.side.show(open);
    let mut scroll = g.side.scroll.get();
    let mut surface = FrameSurface::new(frame);
    let mut painter = Painter::new(&mut surface);
    painter.set_clip(side);
    let mut ui = Ui::docked(&mut painter, &theme, &font, &input, side, false);
    let models = Side { status: &status, focus: &focus, book: &book, chat: &chat, composer: &composer };
    // The book is drawn apart, with its cursor; everything else as one call.
    let (books, rest): (Vec<_>, Vec<_>) = placed.into_iter().partition(|p| p.id == "book");
    // The widgets a hint card is about pulse while the card is up (hints.rs).
    let pulses = crate::hints::pulses(g);
    widgets::side_pulsing(&mut ui, &rest, &models, g.focus.widget(), &pulses, &mut scroll);
    if let Some(r) = talk {
        // Every key but the chat's goes to the talk, whoever was last given the keys.
        composer::draw(&mut ui, r, g, g.focus.holder() != crate::focus::Holder::Chat);
    }
    if let Some(r) = line {
        say::draw(&mut ui, r, g, say::typing(g));
    }
    for p in books {
        let cursor = book::cursor(g);
        widgets::book_at(&mut ui, p.rect, &book, cursor.is_some(), &pulses, cursor);
    }
    g.side.scroll.set(scroll);
    g.side.see(g, open);
    crate::hints::draw(frame, g, &focus.offers);
    research::draw_over(frame, g);
}

/// A tab letter while the side takes the keys: the book opens that page (0 self .. 4 journal).
pub(crate) fn open_page(g: &mut Game, page: u8) {
    book::open_tab(g, page as usize);
}

/// An arrow while the book has the keys.
pub(crate) fn book_cursor(g: &mut Game, k: platform::Key) {
    book::arrow(g, k);
}

/// Enter while the book has the keys.
pub(crate) fn book_confirm(g: &mut Game) {
    book::confirm(g);
}

/// An arrow while the chat has the keys: Up and Down scroll its lines as the wheel does,
/// Left and Right open the thread before or after.
pub(crate) fn chat_cursor(g: &mut Game, k: platform::Key) {
    match k {
        // Straight to the scroll: the wheel reaches the lines only under the pointer. The
        // widget keeps it between the newest line and the first when it is drawn.
        platform::Key::Up => g.side.scroll.set(g.side.scroll.get() + 1),
        platform::Key::Down => g.side.scroll.set((g.side.scroll.get() - 1).max(0)),
        platform::Key::Left => chat::step_thread(g, -1),
        platform::Key::Right => chat::step_thread(g, 1),
        _ => {}
    }
}

/// Enter while the chat has the keys: the line nearest the foot of the view that carries a
/// claim opens the journal page of the book at that entry. Outside a talk the book takes
/// the keys with its cursor on the entry; in a talk the keys stay with the chat.
pub(crate) fn chat_confirm(g: &mut Game) {
    let Some(row) = chat::entry_in_view(g) else { return };
    book::open_tab(g, 4);
    if !composer::talking(g) {
        g.focus.give(crate::focus::Holder::Book);
    }
    g.focus.row = row as usize;
}

/// A left click at a frame pixel. True when it fell on the side, which then takes it: a
/// tab or row of the book acts as in `book::click`, the chat takes the keys. A click on
/// the world is left to the pointer.
pub(crate) fn click(g: &mut Game, x: i32, y: i32) -> bool {
    let Ok(mut placed) = crate::screen::solve(g.screen.table, g.screen.frame) else { return false };
    // While a talk is in the side a click on its composer chooses that row as Enter does; a
    // click on the world does nothing (the old talk screen's rows are not there to hit).
    if let Some(r) = composer::place(g, &Font::proportional(), &mut placed) {
        if r.contains(x, y) {
            if let Some(row) = composer::hit(g, r, x, y) {
                if let Some(c) = g.conv.as_mut() {
                    c.cursor = row;
                }
                g.focus.give(crate::focus::Holder::Composer);
                g.talk_key(platform::Key::Confirm);
                composer::sync(g);
            }
            return true;
        }
        if !g.screen.side.contains(x, y) {
            return true;
        }
    }
    if !g.screen.side.contains(x, y) {
        return false;
    }
    let at = |id: &str| pane::layout::find(&placed, id).map(|p| p.rect).filter(|r| r.contains(x, y));
    if let Some(r) = at("book") {
        let hit = book::hit(g, g.screen.frame, r, x, y);
        book::click(g, hit);
    } else if g.say.on && at("composer").is_some() {
        // A click on the free line puts the keys there.
        g.say.line = true;
        g.focus.give(crate::focus::Holder::Composer);
    } else if at("threads").or(at("lines")).or(at("composer")).is_some() {
        g.focus.give(crate::focus::Holder::Chat);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Target;
    use crate::lines::{Source, Thread};
    use crate::screen::Screen;
    use kernel::PersonId;
    use platform::{DEFAULT_H, DEFAULT_W};
    use present::canvas::Canvas;
    use world::Params;

    /// The demo town at noon, with the screen cut by the default table.
    fn noon() -> Game {
        let mut g = Game::new(&Params { seed: 1, size: 44, people: 16, ..Params::default() }, 32);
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
        let w = DEFAULT_W as i32;
        assert!((s.world.w - w * 60 / 100).abs() <= 1, "world {}", s.world.w);
        assert_eq!((s.world.x, s.world.y, s.world.h), (0, 0, DEFAULT_H as i32));
        assert_eq!(s.side.x, s.world.x + s.world.w);
        assert_eq!(s.side.x + s.side.w, w);
        assert_eq!(s.side.h, DEFAULT_H as i32);
    }

    #[test]
    fn the_side_draws_nothing_inside_the_world_and_fills_its_own_part() {
        const SENTINEL: u8 = 250;
        let mut g = noon();
        // The teaching mode draws its strip and cards in the world (hints.rs); it is off here.
        g.hints_on = false;
        let mut frame = crate::screen::test_frame();
        present::palette::apply(&present::palette::PALETTES[0], &mut frame);
        frame.pixels.fill(SENTINEL);
        draw(&mut frame, &g);
        let (v, s) = (g.screen.world, g.screen.side);
        let w = DEFAULT_W as i32;
        let at = |x: i32, y: i32| frame.pixels[(y * w + x) as usize];
        for y in 0..DEFAULT_H as i32 {
            for x in v.x..v.x + v.w {
                assert_eq!(at(x, y), SENTINEL, "the side drew at {x},{y} in the world");
            }
        }
        let touched = (s.y..s.y + s.h).flat_map(|y| (s.x..s.x + s.w).map(move |x| (x, y))).filter(|&(x, y)| at(x, y) != SENTINEL).count();
        assert_eq!(touched as i32, s.w * s.h, "the side leaves part of its rectangle undrawn");
    }

    #[test]
    fn the_world_layers_stay_out_of_the_side() {
        let mut frame = crate::screen::test_frame();
        let c = Canvas::new(&mut frame);
        let g = noon();
        let v = g.screen.world;
        let long = "The keeper of the store turns you away: the shelves are empty and the cart from the valley has not come since the snow began.";
        let (_, toast) = crate::view::toast_layout(&c, v, long);
        assert!(within(v, toast), "toast {toast:?}");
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
    fn the_status_says_where_when_and_how_the_player_is() {
        let g = noon();
        let s = status::model(&g);
        let now = g.sim.now();
        assert_eq!(s.place, g.sim.world().name);
        assert_eq!((u64::from(s.day), s.hour, s.minute), (now.day() + 1, now.hour(), now.minute()));
        assert_eq!(s.health, g.soc.health[g.player.index()]);
        assert_eq!(s.coins, g.soc.goods[g.player.index()].coins);
        let b = book::model(&g);
        assert_eq!(b.tab, 1);
        assert!(!b.self_lines.is_empty());
    }

    /// A game with the target put at its feet, the card read, and the player back.
    fn card_of(g: &mut Game, t: Target) -> pane::model::Focus {
        let menu = crate::game::OfferMenu { target: t, cursor: 0 };
        g.offer = Some(menu);
        let open = focus::model(g);
        g.offer = None;
        assert!(open.title == focus::model(g).title || g.target() != Some(t));
        open
    }

    #[test]
    fn every_kind_of_target_has_a_card() {
        let mut g = noon();
        let world = g.sim.world();
        let store = world.places.iter().find(|p| p.kind == world::PlaceKind::Store).unwrap().id;
        let home = world.places.iter().find(|p| p.kind == world::PlaceKind::Home).unwrap().id;
        let who = someone_in_the_ring(&mut g);
        let kinds = [Target::Person(who), Target::Stall(world::Pos::new(3, 3)), Target::Store(store), Target::Door(home), Target::Board, Target::Beast(0), Target::Exit];
        for t in kinds {
            if matches!(t, Target::Beast(_)) && g.beasts.is_empty() {
                continue;
            }
            let card = card_of(&mut g, t);
            assert!(!card.title.is_empty(), "{t:?}");
            assert!(!card.lines.is_empty(), "{t:?}");
            let plain = g.known.title(g.sim.world(), who);
            let text = card.lines.join(" ");
            assert!(!text.contains(&g.sim.world().person(who).name) || g.known.recognised(who) || !matches!(t, Target::Person(_)), "{plain}");
        }
    }

    #[test]
    fn the_open_list_shows_the_same_offers_with_the_cursor_marked() {
        let mut g = noon();
        let who = someone_in_the_ring(&mut g);
        g.soc.goods[g.player.index()].add(world::items::Item::Meat, 1);
        let t = Target::Person(who);
        let list: Vec<&str> = g.offers(t).iter().map(|o| o.label()).collect();
        assert!(list.len() >= 2);
        for cursor in 0..list.len() {
            g.offer = Some(crate::game::OfferMenu { target: t, cursor });
            let card = focus::model(&g);
            assert_eq!(card.lines.len(), list.len());
            for (i, (line, label)) in card.lines.iter().zip(&list).enumerate() {
                assert_eq!(line, &format!("{} {label}", if i == cursor { ">" } else { "-" }));
            }
        }
    }

    #[test]
    fn a_card_never_holds_a_number_from_another_mind() {
        let mut g = noon();
        let who = someone_in_the_ring(&mut g);
        let card = focus::model(&g);
        for l in &card.lines {
            for word in ["mood", "standing", "tension", "liking", "regard"] {
                assert!(!l.to_lowercase().contains(word), "{l}");
            }
        }
        assert!(card.lines.iter().any(|l| l.contains("not learnt their name")), "{:?} {who:?}", card.lines);
    }

    #[test]
    fn the_status_day_counts_from_the_start_in_a_normal_run_and_in_a_demo() {
        let mut g = noon();
        g.sim.advance(2 * 86_400);
        assert_eq!(u64::from(status::model(&g).day), g.sim.now().day() + 1);
        g.open_winter(town::demo::Span::Week, false);
        assert_eq!(status::model(&g).day, 1);
        g.sim.advance(86_400);
        assert_eq!(status::model(&g).day, 2);
        (g.x, g.y) = (-4000, -4000);
        assert!(focus::model(&g).lines.iter().any(|l| l.contains("bell rings at 20:00")));
    }
}
