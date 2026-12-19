//! The player's side: status, what is in the ring, the book and the chat, drawn by
//! `pane` beside the world from the same layout table the screen was cut from.
//! Each widget's model is built by one function from the player's own state
//! (decision 37): what the character has seen, heard or read.
//!
//! Who holds the keys is `crate::focus`: the book takes them by an arrow, Tab or a tab
//! letter, and its rows answer Enter and the pointer. A talk is in the composer
//! (composer.rs); the board, trade, terms and the register's menu are windows over the
//! world (windows.rs).

pub(crate) mod book;
pub(crate) mod chat;
pub(crate) mod composer;
pub(crate) mod say;
pub(crate) mod focus;
pub(crate) mod research;
pub(crate) mod status;

use town::item_words::ItemWords;
pub(crate) use book::Hand;
pub(crate) use chat::State as ChatState;

use crate::game::Game;
use kernel::time::Weekday;
use kernel::{GameTime, Season};
use pane::chat::{Chat, ThreadId};
use pane::widgets::{self, Side};
use pane::{Font, FrameSurface, Input, Painter, Pointer, Rect, Role, Theme, Ui};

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
    // A talk's composer is laid over the foot of the side (or grows into the chat's lines
    // in a table that has a `composer` node), and is drawn apart.
    let talk = composer::place(g, &font, &mut placed);
    if talk.is_some() {
        placed.retain(|p| p.id != "composer");
    }
    // The dock's thread row is hidden: the chat is one stream, drawn by `draw_chat` below.
    placed.retain(|p| !matches!(p.id.as_str(), "threads" | "lines"));
    if g.screen.hidden {
        placed.retain(|p| !matches!(p.id.as_str(), "side" | "status" | "focus" | "book"));
    }
    let input = Input { pointer: pointer(g), nav: Vec::new() };
    let (status, focus, book, chat, composer) = (status::model(g), focus::model(g), book::model(g), chat::model(g), chat::composer(g));
    let side = g.screen.side;
    let open = chat::open_thread(g);
    g.side.show(open);
    let mut scroll = g.side.scroll.get();
    g.side.anchor(chat.threads().iter().find(|t| t.id == ThreadId::Here).map_or(0, |t| t.lines.len()), &mut scroll);
    let mut surface = FrameSurface::new(frame);
    let mut painter = Painter::new(&mut surface);
    painter.set_clip(side);
    let mut ui = Ui::docked(&mut painter, &theme, &font, &input, side, false);
    let models = Side { status: &status, focus: &focus, book: &book, chat: &chat, composer: &composer };
    // The book is drawn apart, with its cursor; the dock's widgets in their own clip; everything else as one call.
    let (books, rest): (Vec<_>, Vec<_>) = placed.into_iter().partition(|p| p.id == "book");
    if g.screen.layout == crate::screen::Layout::Full && g.screen.hidden {
        draw_bar(ui.p, g, &status, &theme, &font);
    }
    // The widgets a hint card is about pulse while the card is up (hints.rs).
    let pulses = crate::hints::pulses(g);
    widgets::side_pulsing(&mut ui, &rest, &models, g.focus.widget(), &pulses, &mut scroll);
    for p in books {
        let cursor = book::cursor(g);
        widgets::book_at(&mut ui, p.rect, &book, cursor.is_some(), &pulses, cursor);
    }
    if let Some(r) = talk {
        // Every key but the chat's goes to the talk, whoever was last given the keys.
        composer::draw(&mut ui, r, g, g.focus.holder() != crate::focus::Holder::Chat);
    }
    // The chat: the dock at rest, or the open box over the foot of the world and the side.
    let resting = g.screen.layout == crate::screen::Layout::Overlay && g.screen.hidden && !say::typing(g);
    if let Some(area) = chat_rect_for(g, &chat).filter(|_| !resting) {
        draw_chat(&mut ui, area, g, &chat, g.focus.widget() == "lines", &mut scroll);
    }
    g.side.scroll.set(scroll);
    g.side.see(g, open);
    // The register (the demo) is taller than the world at the smallest frame: it is drawn again,
    // over the dock.
    if g.winter_cursor().is_some() && crate::windows::kind(g).is_none() {
        crate::winter_view::draw(&mut present::canvas::Canvas::new(frame), g);
    }
    crate::audible::draw(frame, g);
    if strip_drawn(g) {
        crate::hints::draw(frame, g, &focus.offers);
    }
    research::draw_over(frame, g);
    draw_grab(frame, g, &theme, &font);
}

/// The weekday, the day of the season and the season of the world's clock, as the bar says them:
/// "Friday 5 autumn". With `short` the weekday is its first three letters ("Fri 5 autumn").
fn calendar_words(now: GameTime, short: bool) -> String {
    let day = match now.weekday() {
        Weekday::Monday => "Monday",
        Weekday::Tuesday => "Tuesday",
        Weekday::Wednesday => "Wednesday",
        Weekday::Thursday => "Thursday",
        Weekday::Friday => "Friday",
        Weekday::Saturday => "Saturday",
        Weekday::Sunday => "Sunday",
    };
    let day = if short { &day[..3] } else { day };
    let season = match now.season() {
        Season::Spring => "spring",
        Season::Summer => "summer",
        Season::Autumn => "autumn",
        Season::Winter => "winter",
    };
    format!("{day} {} {season}", now.day_of_season_from_one())
}

/// The one-line status bar of the `Full` layout, along the top of the world: place, day and
/// time, how the character feels, coins.
fn draw_bar(p: &mut Painter, g: &Game, s: &pane::model::Status, theme: &Theme, font: &Font) {
    let world = g.screen.world;
    let bar = Rect::new(world.x, world.y, world.w, 14);
    let now = g.sim.now();
    let text = |short: bool| {
        format!("{}   Day {}, {}  {:02}:{:02} {}   {}   {} coins", s.place, s.day, calendar_words(now, short), s.hour, s.minute, s.part, s.health_word, s.coins)
    };
    // The full weekday first; the three letters of it when the line would not fit the bar.
    let full = text(false);
    let text = if font.measure_as(&full, Role::Body) > bar.w - 8 { text(true) } else { full };
    p.set_clip(bar);
    p.fill(bar, theme.frame);
    p.fill(Rect::new(bar.x, bar.y, bar.w, 13), theme.paper);
    font.draw_as(p, bar.x + 4, bar.y + 3, &text, theme.ink, Role::Body);
}

/// An item being dragged from the book: its mark and name by the pointer, and the card of the
/// character outlined while the pointer is over it (where the item would be put on).
fn draw_grab(frame: &mut platform::Frame, g: &Game, theme: &Theme, font: &Font) {
    let Some((item, _, _)) = g.hand.grab.filter(|_| book::carrying(g)) else { return };
    let (x, y) = (g.pointer.x, g.pointer.y);
    let mut surface = FrameSurface::new(frame);
    let mut painter = Painter::new(&mut surface);
    let bounds = painter.bounds();
    painter.set_clip(bounds);
    if book::figure_at(g, x, y) {
        if let Some(card) = book::card_rect(g) {
            painter.outline(card, theme.accent);
            painter.outline(card.inset(1), theme.accent);
        }
    }
    let name = item.name();
    let w = font.measure_as(name, Role::Body) + 22;
    let at = Rect::new((x + 8).min(bounds.w - w).max(0), (y + 8).min(bounds.h - 14).max(0), w, 14);
    painter.fill(at, theme.frame);
    painter.fill(at.inset(1), theme.paper);
    painter.bits(at.x + 3, at.y + 3, &pane::icon(theme.seed, &item.count_words(1)), 1, theme.ink);
    font.draw_as(&mut painter, at.x + 14, at.y + 3, name, theme.ink, Role::Body);
}

/// The rectangle the chat is drawn in now: the dock at rest (the table's), and while the player
/// types the box over the foot of the world and the side (`screen::open_chat`). None without a dock.
pub(crate) fn chat_rect(g: &Game) -> Option<Rect> {
    let dock = g.screen.dock?;
    if !say::typing(g) {
        return Some(dock);
    }
    chat_rect_for(g, &chat::model(g))
}

/// As `chat_rect`, with the chat's model already built: the open box is as high as the lines of
/// the stream and the rows of the input need, within the share of the frame it may take.
fn chat_rect_for(g: &Game, chat: &Chat) -> Option<Rect> {
    let dock = g.screen.dock?;
    if !say::typing(g) {
        return Some(dock);
    }
    let font = Font::proportional();
    let frame = g.screen.frame;
    let want = widgets::lines_height(&font, chat, frame.w) + say::input_height(g, &font, frame.w);
    Some(crate::screen::open_chat(frame, dock.h, want))
}

/// True when the key strip is drawn this frame, with the prompt and card that come with it
/// (`hints::draw`). Not while the player types: the strip would lie over the open chat, and
/// its keys are on the input row (`say::draw`).
pub(crate) fn strip_drawn(g: &Game) -> bool {
    !say::typing(g)
}

/// True when the chat has no line in its stream (the thread `Here`, which holds what was said,
/// heard and overheard).
fn stream_is_empty(chat: &Chat) -> bool {
    chat.threads().iter().find(|t| t.id == ThreadId::Here).is_none_or(|t| t.lines.is_empty())
}

/// Draws the chat in `area` as one stream: the thread `Here`, with no tab row. While the player
/// types, the input row is at the foot of `area` (`say::draw`) and the box is outlined. An
/// empty stream shows a faint "Press T to chat." in place of the widget's "Nothing yet.".
fn draw_chat(ui: &mut Ui, area: Rect, g: &Game, chat: &Chat, focused: bool, scroll: &mut i32) {
    let old = ui.p.set_clip(area);
    let t = *ui.theme;
    let font = ui.font;
    let typing = say::typing(g);
    ui.p.fill(area, t.frame);
    let inp = typing.then(|| say::Input::of(g, font, area.w));
    let input_h = inp.as_ref().map_or(0, |i| say::box_height_rows(font, i.shown));
    // The full label of a name the head cut sits between the stream and the input row.
    let note = inp.as_ref().and_then(|i| i.note.clone());
    let note_h = if note.is_some() { say::note_height(font) } else { 0 };
    let stream = Rect::new(area.x, area.y, area.w, area.h - input_h - note_h);
    if stream_is_empty(chat) {
        ui.p.fill(stream, t.paper);
        // T opens the chat only in organic play; the old speech and the demo keep no free line.
        let empty = if g.typed_talk() { "Press T to chat." } else { "Nothing yet." };
        ui.label(stream.x + 6, stream.y + (stream.h - font.line) / 2, empty, t.faint);
    } else {
        let mut here = chat.clone();
        here.open(ThreadId::Here);
        let _ = widgets::lines(ui, stream, &here, focused, scroll);
    }
    if typing {
        let foot = stream.y + stream.h;
        if let Some(text) = &note {
            say::draw_note(ui, Rect::new(area.x, foot, area.w, note_h), text);
        }
        say::draw(ui, Rect::new(area.x, foot + note_h, area.w, input_h), g, true);
        ui.p.outline(area, t.accent);
    }
    ui.p.set_clip(old);
}

/// A tab letter while the side takes the keys: the book opens that page (0 self .. 4 journal).
pub(crate) fn open_page(g: &mut Game, page: u8) {
    book::open_tab(g, page as usize);
}

/// Places learned of, for the map (see `book::learn_places`).
pub(crate) use book::learn_places;

/// The wheel at a frame pixel: over the book it moves the chosen row. True when the book took it.
pub(crate) fn book_wheel(g: &mut Game, x: i32, y: i32, steps: i32) -> bool {
    if g.screen.hidden {
        return false;
    }
    let Ok(placed) = crate::screen::solve(g.screen.table, g.screen.frame) else { return false };
    if pane::layout::find(&placed, "book").is_some_and(|p| p.rect.contains(x, y)) && steps != 0 {
        book::wheel(g, steps);
        true
    } else {
        false
    }
}

/// An arrow while the book has the keys.
pub(crate) fn book_cursor(g: &mut Game, k: platform::Key) {
    book::arrow(g, k);
}

/// Enter while the book has the keys.
pub(crate) fn book_confirm(g: &mut Game) {
    book::confirm(g);
}

/// PageUp (`down` false) or PageDown (`down` true) while the dock has the keys (the book, the
/// chat or the composer of a talk, the typed line included): the chat's stream moves by a page.
/// The world and a window keep the keys, so the page keys do nothing there.
pub(crate) fn chat_page(g: &mut Game, down: bool) {
    use crate::focus::Holder;
    if matches!(g.focus.holder(), Holder::Book | Holder::Chat | Holder::Composer) {
        chat::page(g, down);
    }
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

/// The mouse as the window reports it for one frame: a press on the side is the side's (the
/// pointer still follows), the button coming up ends a drag from the book, and the game reads
/// the rest.
pub(crate) fn mouse(g: &mut Game, mut m: platform::Mouse) {
    if m.over && m.left.pressed && click(g, m.x, m.y) {
        m.left.pressed = false;
    }
    if m.left.released {
        release(g, m.x, m.y);
    }
    g.mouse(m);
}

/// The left button comes up at a frame pixel. True when it ended a drag of an item from the
/// book (onto the figure or the world, or put back), which the game then does not read as a
/// click.
pub(crate) fn release(g: &mut Game, x: i32, y: i32) -> bool {
    book::release(g, x, y)
}

/// Carries an item of the book's open page (things or gear) to the figure on the card or to the
/// world, as the mouse does: a press on its row, the pointer carried over, the button let go. For
/// the probe and for scripted pictures.
pub(crate) fn drag(g: &mut Game, item: world::items::Item, to_figure: bool) -> Result<(), String> {
    let (x, y) = book::row_pixel(g, item).ok_or_else(|| format!("{} is not on the open page of the book (open things or gear with I or G)", item.name()))?;
    let (u, v) = if to_figure {
        let card = book::card_rect(g).ok_or("the card is not on the screen")?;
        (card.x + 14, card.y + card.h / 2)
    } else {
        (g.screen.world.x + g.screen.world.w / 2, g.screen.world.y + g.screen.world.h / 2)
    };
    if click(g, x, y) {
        g.word(crate::pointer::Word::Move(u, v));
        release(g, u, v);
    }
    Ok(())
}

/// A left click at a frame pixel. True when it fell on the side, which then takes it: a
/// tab or row of the book acts as in `book::click`, the chat takes the keys. A click on
/// the world is left to the pointer.
pub(crate) fn click(g: &mut Game, x: i32, y: i32) -> bool {
    if crate::audible::click(g, x, y) {
        return true;
    }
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
    // A click on the chat (its dock, or the open box over the world while typing) never reaches
    // the world. On the dock it opens typing when the free line is on; otherwise it puts the keys
    // on the chat's lines.
    if chat_rect(g).is_some_and(|a| a.contains(x, y)) {
        if !say::typing(g) {
            if g.say.on && !g.busy() && crate::windows::kind(g).is_none() {
                g.open_line();
            } else {
                g.focus.give(crate::focus::Holder::Chat);
            }
        }
        return true;
    }
    if !g.screen.side.contains(x, y) {
        return false;
    }
    let at = |id: &str| pane::layout::find(&placed, id).map(|p| p.rect).filter(|r| r.contains(x, y));
    if let Some(r) = at("book") {
        let hit = book::hit(g, g.screen.frame, r, x, y);
        book::click(g, hit, x, y);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Target;
    use crate::lines::{Source, Thread};
    use crate::screen::Screen;
    use crate::focus::Holder;
    use kernel::PersonId;
    use platform::{Key, DEFAULT_H, DEFAULT_W};
    use present::canvas::Canvas;
    use world::Params;

    /// The demo town at noon, with the screen cut by the default table.
    fn noon() -> Game {
        let mut g = Game::new(&Params { seed: 1, size: 44, people: 16, ..Params::default() }, 32);
        g.sim.advance(6 * 3600);
        g.screen = Screen::from_table(crate::screen::TABLE).unwrap();
        g
    }

    /// The noon town with the living world on (the free line exists) at a frame of `w` by `h`.
    fn living_at(w: i32, h: i32) -> Game {
        let mut g = noon();
        g.enable_living();
        g.screen = Screen::from_table_at(crate::screen::TABLE, w, h).unwrap();
        g
    }

    /// The frame's pixels as drawn now.
    fn picture(g: &Game) -> Vec<u8> {
        let (w, h) = (g.screen.frame.w as usize, g.screen.frame.h as usize);
        let mut f = platform::Frame::new(w, h);
        present::palette::apply(&present::palette::PALETTES[0], &mut f);
        draw(&mut f, g);
        f.pixels
    }

    /// Lines for the stream: `n` remarks of a villager, each of one row.
    fn fill(g: &mut Game, n: usize) {
        for i in 0..n {
            g.note_line(Thread::Here, Source::Heard, Some(PersonId(1)), format!("Remark {i}."), None);
        }
    }

    #[test]
    fn typing_unfolds_the_chat_as_high_as_its_lines_and_at_most_a_third_of_the_frame() {
        let font = Font::proportional();
        for (w, h) in [(640, 480), (960, 540)] {
            let mut g = living_at(w, h);
            assert_eq!(chat_rect(&g), g.screen.dock, "at rest the chat is the dock");
            g.open_line();
            assert!(say::typing(&g));
            let dock = g.screen.dock.unwrap();
            // Nothing said yet: the box is no higher than the dock.
            let r = chat_rect(&g).unwrap();
            assert_eq!((r.y + r.h, r.h), (h, dock.h), "{w}x{h}: the box stands on the foot");
            // Three lines fit the dock; more make the box grow by exactly their rows, to the cap.
            fill(&mut g, 3);
            assert_eq!(chat_rect(&g).unwrap().h, dock.h, "{w}x{h}: three lines fit");
            fill(&mut g, 4);
            let seven = chat_rect(&g).unwrap().h;
            assert!(seven > dock.h && seven <= h * 35 / 100, "{w}x{h}: seven lines make it {seven}");
            fill(&mut g, 60);
            let r = chat_rect(&g).unwrap();
            assert_eq!((r.y + r.h, r.h), (h, h * 35 / 100), "{w}x{h}: many lines stop at 35 percent");
            // At the cap the stream above the input row keeps eight text rows.
            let stream = r.h - say::box_height(&font);
            assert!((stream - 6) / font.line >= 8, "{w}x{h}: the stream is {stream} high");
        }
    }

    #[test]
    fn a_long_draft_wraps_and_grows_the_box_without_passing_the_cap() {
        let font = Font::proportional();
        for (w, h) in [(640, 480), (960, 540)] {
            let mut g = living_at(w, h);
            fill(&mut g, 12);
            g.open_line();
            let short = chat_rect(&g).unwrap().h;
            for _ in 0..6 {
                g.say.editor.paste("the grain is late and the cart has not come ");
            }
            let inp = say::Input::of(&g, &font, w);
            assert!(inp.rows.len() > 1 && inp.shown > 1, "{w}x{h}: the draft is one row");
            assert!(inp.shown <= say::DRAFT_ROWS);
            let long = chat_rect(&g).unwrap().h;
            assert!(long >= short && long <= h * 35 / 100, "{w}x{h}: {short} then {long}");
            // The row the cursor is in is drawn, and every drawn row is whole inside the box.
            assert!(inp.first + inp.shown <= inp.rows.len());
            assert_eq!(inp.rows.last().unwrap().1, inp.glyphs.len());
        }
    }

    #[test]
    fn the_open_chat_leaves_the_status_and_focus_cards_and_the_player_in_view() {
        for (w, h) in [(640, 480), (960, 540)] {
            let mut g = living_at(w, h);
            g.open_line();
            let r = chat_rect(&g).unwrap();
            let placed = crate::screen::solve(g.screen.table, g.screen.frame).unwrap();
            for id in ["status", "focus"] {
                let card = pane::layout::find(&placed, id).unwrap().rect;
                assert!(card.y + card.h <= r.y, "{w}x{h}: {id} {card:?} meets the open chat {r:?}");
            }
            // The player is drawn with the feet at the middle of the world, a quarter tile down.
            let v = g.screen.world;
            let feet = v.y + v.h / 2 + g.tile / 4;
            assert!(feet + 8 <= r.y, "{w}x{h}: the player at {feet} is under the open chat from {}", r.y);
        }
    }

    #[test]
    fn opening_the_chat_draws_only_the_foot_of_the_frame() {
        let mut g = living_at(640, 480);
        g.hints_on = false;
        let closed = picture(&g);
        g.open_line();
        let open = picture(&g);
        let (w, r) = (g.screen.frame.w, chat_rect(&g).unwrap());
        assert_ne!(closed, open, "the box shows while typing");
        for y in 0..r.y {
            for x in 0..w {
                let i = (y * w + x) as usize;
                assert_eq!(closed[i], open[i], "drawn above the open chat at {x},{y}");
            }
        }
    }

    #[test]
    fn while_typing_no_key_strip_is_drawn_over_the_open_chat() {
        for (w, h) in [(640, 480), (960, 540)] {
            let mut g = living_at(w, h);
            assert!(strip_drawn(&g), "{w}x{h}: at rest the strip is drawn");
            fill(&mut g, 40);
            g.open_line();
            assert!(!strip_drawn(&g), "{w}x{h}: no strip while typing");
            let r = chat_rect(&g).unwrap();
            // The strip would sit at the foot of the world, inside the open chat: the skip matters.
            let (v, sh) = (g.screen.world, crate::hints::strip_height(&g));
            assert!(sh > 0, "{w}x{h}: the strip has keys to show");
            assert!(v.y + v.h > r.y && v.y + v.h - sh < r.y + r.h, "{w}x{h}: the strip would not meet the open chat");
            // The pixels of the open chat are the same with the strip on and off.
            let with = picture(&g);
            g.hints_on = false;
            let without = picture(&g);
            let fw = g.screen.frame.w;
            for y in r.y..r.y + r.h {
                for x in 0..fw {
                    let i = (y * fw + x) as usize;
                    assert_eq!(with[i], without[i], "{w}x{h}: a key strip is drawn in the open chat at {x},{y}");
                }
            }
        }
    }

    #[test]
    fn enter_and_esc_fold_the_chat_back_to_its_resting_dock() {
        let mut g = living_at(640, 480);
        let dock = g.screen.dock;
        g.open_line();
        g.typed('h');
        g.typed('i');
        assert_eq!(g.say.editor.text(), "hi");
        assert_eq!(chat_rect(&g).map(|r| r.h), dock.map(|d| d.h), "open with nothing said, as high as the dock");
        g.typed('\r');
        assert!(!say::typing(&g));
        assert_eq!(chat_rect(&g), dock, "Enter sends and folds back");
        let here = chat::model(&g);
        assert!(here.threads().iter().find(|t| t.id == ThreadId::Here).is_some_and(|t| t.lines.iter().any(|l| l.text == "hi")));
        g.open_line();
        g.typed('x');
        assert!(say::key(&mut g, Key::Cancel, true));
        assert!(!say::typing(&g) && g.say.editor.text().is_empty());
        assert_eq!(chat_rect(&g), dock, "Esc drops the draft and folds back");
    }

    #[test]
    fn a_click_on_the_dock_opens_typing_when_the_free_line_is_on() {
        let mut g = living_at(640, 480);
        let d = g.screen.dock.unwrap();
        let (x, y) = (d.x + d.w / 2, d.y + d.h / 2);
        assert!(click(&mut g, x, y));
        assert!(say::typing(&g), "a click on the dock opens the typed line");
        // While typing, a click on the box over the world is kept from the world (no walk).
        let r = chat_rect(&g).unwrap();
        assert!(click(&mut g, 5, r.y + 2));
        assert!(say::typing(&g));

        let mut quiet = noon();
        quiet.screen = Screen::from_table_at(crate::screen::TABLE, 640, 480).unwrap();
        assert!(!quiet.say.on);
        assert!(click(&mut quiet, x, y));
        assert!(!say::typing(&quiet));
        assert_eq!(quiet.focus.holder(), Holder::Chat, "without the free line the dock takes the keys");
    }

    /// Thirty lines in the stream, so that a page has room to move.
    fn thirty_lines(g: &mut Game) {
        for i in 0..30 {
            g.note_line(Thread::Here, Source::Saw, None, format!("thing {i}"), None);
        }
    }

    #[test]
    fn page_keys_scroll_the_stream_while_typing_and_neither_walk_nor_type() {
        let mut g = living_at(640, 480);
        thirty_lines(&mut g);
        picture(&g);
        g.open_line();
        g.typed('h');
        let tile = g.player_tile();
        g.key(Key::PageUp, true);
        g.key(Key::PageUp, false);
        assert_eq!(g.side.scroll.get(), chat::PAGE_LINES, "PageUp moves the stream back by a page");
        assert!(crate::side::say::typing(&g), "the typed line keeps the keys");
        assert_eq!(g.say.editor.text(), "h", "a page key is not typed");
        // The draw keeps the view: the open thread is unchanged, so the scroll stays.
        picture(&g);
        assert_eq!(g.side.scroll.get(), chat::PAGE_LINES, "the drawn stream keeps the view");
        // Steps come after the draws: the world may write a line into another thread, and the
        // next draw then starts that thread's scroll again (side/chat.rs `show`).
        for _ in 0..5 {
            g.step();
        }
        assert_eq!(g.player_tile(), tile, "a page key does not move the player");
        assert_eq!(g.say.editor.text(), "h");
        g.key(Key::PageDown, true);
        g.key(Key::PageDown, false);
        assert_eq!(g.side.scroll.get(), 0, "PageDown moves it forward again, never below the newest line");
        assert_eq!(g.say.editor.text(), "h");
    }

    #[test]
    fn page_keys_scroll_the_stream_while_the_dock_has_the_keys_and_the_world_keeps_them() {
        let mut g = living_at(640, 480);
        thirty_lines(&mut g);
        picture(&g);
        let tile = g.player_tile();
        g.key(Key::PageUp, true);
        g.key(Key::PageUp, false);
        assert_eq!(g.side.scroll.get(), 0, "the world holds the keys: the page keys do nothing there");
        g.focus.give(Holder::Chat);
        g.key(Key::PageUp, true);
        g.key(Key::PageUp, false);
        picture(&g);
        assert_eq!(g.side.scroll.get(), chat::PAGE_LINES, "the chat has the keys: PageUp pages back");
        for _ in 0..5 {
            g.step();
        }
        assert_eq!(g.player_tile(), tile, "a page key does not move the player");
        g.key(Key::PageDown, true);
        g.key(Key::PageDown, false);
        assert_eq!(g.side.scroll.get(), 0);
        assert!(!crate::side::say::typing(&g) && g.say.editor.text().is_empty(), "nothing typed");
    }

    #[test]
    fn the_wheel_scrolls_the_stream_while_typing() {
        let mut g = living_at(640, 480);
        thirty_lines(&mut g);
        g.open_line();
        picture(&g);
        let r = chat_rect(&g).unwrap();
        g.pointer.shown = true;
        (g.pointer.x, g.pointer.y) = (r.x + r.w / 2, r.y + 12);
        picture(&g);
        assert_eq!(g.side.scroll.get(), 0);
        g.wheel(2);
        picture(&g);
        assert_eq!(g.side.scroll.get(), 2, "the wheel over the stream scrolls it while the player types");
        assert!(crate::side::say::typing(&g));
        assert!(g.say.editor.text().is_empty());
    }

    #[test]
    fn the_resting_stream_is_empty_until_a_line_is_said_or_heard() {
        assert!(stream_is_empty(&Chat::new()), "the hint 'Press T to chat.' shows");
        let mut c = Chat::new();
        let line = |source| pane::chat::Line { day: 1, minute: 0, speaker: "You".into(), text: "hi".into(), source, entry: None, who: None };
        // A line read on the board is not in the stream.
        c.push(ThreadId::Here, "", line(pane::chat::Source::Read));
        assert!(stream_is_empty(&c));
        c.push(ThreadId::Here, "", line(pane::chat::Source::Said));
        assert!(!stream_is_empty(&c));
    }

    fn within(v: pane::Rect, (x, y, w, h): (i32, i32, i32, i32)) -> bool {
        x >= v.x && y >= v.y && x + w <= v.x + v.w && y + h <= v.y + v.h
    }

    #[test]
    fn the_default_table_gives_the_world_six_tenths_and_the_dock_the_foot() {
        let s = Screen::from_table(crate::screen::TABLE).unwrap();
        let (w, h) = (DEFAULT_W as i32, DEFAULT_H as i32);
        let dock = s.dock.unwrap();
        assert!((s.world.w - w * 60 / 100).abs() <= 1, "world {}", s.world.w);
        assert_eq!((s.world.x, s.world.y, s.world.h), (0, 0, h - dock.h));
        assert_eq!(s.side.x, s.world.x + s.world.w);
        assert_eq!(s.side.x + s.side.w, w);
        assert_eq!(s.side.h, h - dock.h);
        assert_eq!((dock.x, dock.w, dock.y + dock.h), (0, w, h));
    }

    #[test]
    fn the_side_draws_nothing_inside_the_world_and_fills_its_own_part_and_the_dock() {
        const SENTINEL: u8 = 250;
        let mut g = noon();
        // The teaching mode draws its strip and cards in the world (hints.rs); it is off here.
        g.hints_on = false;
        let mut frame = crate::screen::test_frame();
        present::palette::apply(&present::palette::PALETTES[0], &mut frame);
        frame.pixels.fill(SENTINEL);
        draw(&mut frame, &g);
        let (v, s, d) = (g.screen.world, g.screen.side, g.screen.dock.unwrap());
        let w = DEFAULT_W as i32;
        let at = |x: i32, y: i32| frame.pixels[(y * w + x) as usize];
        // The two sound buttons are the one thing drawn over the world (audible.rs).
        let buttons = crate::audible::audible_rects(&g).unwrap();
        for y in v.y..v.y + v.h {
            for x in v.x..v.x + v.w {
                if buttons.iter().any(|r| r.contains(x, y)) {
                    continue;
                }
                assert_eq!(at(x, y), SENTINEL, "the side drew at {x},{y} in the world");
            }
        }
        for r in [s, d] {
            let touched = (r.y..r.y + r.h).flat_map(|y| (r.x..r.x + r.w).map(move |x| (x, y))).filter(|&(x, y)| at(x, y) != SENTINEL).count();
            assert_eq!(touched as i32, r.w * r.h, "a part of {r:?} is left undrawn");
        }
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

    #[test]
    fn the_bar_says_the_weekday_and_the_season_of_the_clock() {
        const DAY: u64 = kernel::GameTime::DAY;
        // Day 60 of the world (the first day of the game, day 61 on the bar) is a Friday, the 5th of autumn.
        assert_eq!(calendar_words(kernel::GameTime(60 * DAY + 9 * 3600), false), "Friday 5 autumn");
        assert_eq!(calendar_words(kernel::GameTime(60 * DAY), true), "Fri 5 autumn");
        assert_eq!(calendar_words(kernel::GameTime(0), false), "Monday 1 spring");
        assert_eq!(calendar_words(kernel::GameTime(112 * DAY), false), "Monday 1 spring");
    }
}
