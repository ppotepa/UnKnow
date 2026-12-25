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
pub(crate) mod item_rows;
pub(crate) mod chat;
pub(crate) mod composer;
pub(crate) mod say;
pub(crate) mod focus;
pub(crate) mod frame;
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
    // What is in the ring and what it offers are asked once while this frame is drawn.
    let _once = crate::hints::once_a_frame();
    crate::windows::draw(frame, g);
    let Ok(mut placed) = crate::screen::solve(g.screen.table, g.screen.frame) else { return };
    let (theme, font) = self::frame::look(g, frame);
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
    let (status, focus, composer) = (status::model(g), focus::model(g), chat::composer(g));
    let side = g.screen.side;
    let open = chat::open_thread(g);
    g.side.show(open);
    let mut scroll = g.side.scroll.get();
    let stream = chat::Stream::of(g);
    g.side.anchor(stream.len(g), &mut scroll);
    // Only the lines that can show: those drawn, back from where the view is scrolled to, and a few
    // for the wheel of this frame.
    let chat = stream.tail(g, scroll.max(0) as usize + widgets::LINES_SHOWN + 4);
    let mut surface = FrameSurface::new(frame);
    let mut painter = Painter::new(&mut surface);
    painter.set_clip(side);
    let mut ui = Ui::docked(&mut painter, &theme, &font, &input, side, false);
    // The book is drawn apart, with its cursor; the dock's widgets in their own clip; everything else as one call.
    let (books, rest): (Vec<_>, Vec<_>) = placed.into_iter().partition(|p| p.id == "book");
    // The open page alone, and nothing of the book while it is not on show.
    let book = if books.is_empty() { Default::default() } else { book::model(g) };
    let models = Side { status: &status, focus: &focus, book: &book, chat: &chat, composer: &composer };
    let status_at = rest.iter().find(|p| p.id == "status").map(|p| p.rect);
    if g.screen.layout == crate::screen::Layout::Full && g.screen.hidden {
        draw_bar(ui.p, g, &status, &theme, &font);
    } else {
        // The other layouts have no bar: the piece of work the player follows gets its own line.
        draw_tracked(ui.p, g, &theme, &font);
        ui.p.set_clip(side);
    }
    // The widgets a hint card is about pulse while the card is up (hints.rs).
    let pulses = crate::hints::pulses(g);
    widgets::side_pulsing(&mut ui, &rest, &models, g.focus.widget(), &pulses, &mut scroll);
    if let Some(r) = status_at {
        ui.p.set_clip(side);
        crate::payoff::draw_status_mark(ui.p, &font, &theme, g, r);
    }
    for p in books {
        let cursor = book::cursor(g);
        let extras = item_rows::extras(g);
        widgets::book_with_rows(&mut ui, p.rect, &book, cursor.is_some(), &pulses, cursor, &extras);
        book::keep(g, p.rect, &extras);
    }
    if let Some(r) = talk {
        // Every key but the chat's goes to the talk, whoever was last given the keys.
        composer::draw(&mut ui, r, g, g.focus.holder() != crate::focus::Holder::Chat);
    }
    // The chat: the dock at rest, or the open box over the foot of the world and the side.
    let resting = g.screen.layout == crate::screen::Layout::Overlay && g.screen.hidden && !say::typing(g);
    // The input row and the wrapped lines are made once, for the height of the box and its drawing.
    let inp = say::typing(g).then(|| say::Input::of(g, &font, g.screen.frame.w));
    if let Some((area, wrapped)) = (!resting).then(|| chat_rect_for(g, &chat, inp.as_ref())).flatten() {
        draw_chat(&mut ui, area, g, &chat, inp.as_ref(), wrapped.as_ref(), g.focus.widget() == "lines", &mut scroll);
        // Only lines that were drawn have been seen.
        g.side.see(g, open);
    }
    g.side.scroll.set(scroll);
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
    // The piece of work the player follows, one line after the status.
    let text = match crate::board_screen::tracked_line(g) {
        Some(line) => pane::widgets::fit(font, &format!("{text}   {line}"), bar.w - 8),
        None => text,
    };
    // Coins the player was just paid, beside the purse.
    let text = match g.gain_now() {
        Some(n) => format!("{text}  +{n}"),
        None => text,
    };
    p.set_clip(bar);
    p.fill(bar, theme.frame);
    p.fill(Rect::new(bar.x, bar.y, bar.w, 13), theme.paper);
    font.draw_as(p, bar.x + 4, bar.y + 3, &text, theme.ink, Role::Body);
}

/// The line of the piece of work the player follows, along the top of the world, in the layouts that have
/// no status bar there. Nothing is drawn when nothing is followed.
fn draw_tracked(p: &mut Painter, g: &Game, theme: &Theme, font: &Font) {
    let Some(line) = crate::board_screen::tracked_line(g) else { return };
    let world = g.screen.world;
    let bar = Rect::new(world.x, world.y, world.w, 14);
    p.set_clip(bar);
    p.fill(bar, theme.frame);
    p.fill(Rect::new(bar.x, bar.y, bar.w, 13), theme.paper);
    font.draw_as(p, bar.x + 4, bar.y + 3, &pane::widgets::fit(font, &line, bar.w - 8), theme.ink, Role::Body);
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
    let inp = say::Input::of(g, &Font::proportional(), g.screen.frame.w);
    chat_rect_for(g, &chat::Stream::of(g).tail(g, widgets::LINES_SHOWN), Some(&inp)).map(|r| r.0)
}

/// As `chat_rect`, with the chat's stream and, while the player types, the input row already
/// built: the open box is as high as the lines of the stream and the rows of the input need,
/// within the share of the frame it may take. The wrapped lines come back for the drawing.
fn chat_rect_for(g: &Game, chat: &Chat, inp: Option<&say::Input>) -> Option<(Rect, Option<widgets::Wrapped>)> {
    let dock = g.screen.dock?;
    let Some(inp) = inp else {
        return Some((dock, None));
    };
    let font = Font::proportional();
    let frame = g.screen.frame;
    let wrapped = widgets::wrap_lines(&font, chat, frame.w);
    let want = wrapped.height(&font) + inp.height(&font) + say::chips_height(g, &font, frame.w);
    Some((crate::screen::open_chat(frame, dock.h, want), Some(wrapped)))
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
#[allow(clippy::too_many_arguments)]
fn draw_chat(ui: &mut Ui, area: Rect, g: &Game, chat: &Chat, inp: Option<&say::Input>, wrapped: Option<&widgets::Wrapped>, focused: bool, scroll: &mut i32) {
    let old = ui.p.set_clip(area);
    let t = *ui.theme;
    let font = ui.font;
    let typing = inp.is_some();
    ui.p.fill(area, t.frame);
    let input_h = inp.map_or(0, |i| say::box_height_rows(font, i.shown));
    // The full label of a name the head cut sits between the stream and the input row.
    let note = inp.and_then(|i| i.note.as_deref());
    let note_h = if note.is_some() { say::note_height(font) } else { 0 };
    let chips_h = if typing { say::chips_height(g, font, area.w) } else { 0 };
    let stream = Rect::new(area.x, area.y, area.w, area.h - input_h - note_h - chips_h);
    if stream_is_empty(chat) {
        ui.p.fill(stream, t.paper);
        // T opens the chat only in organic play; the old speech and the demo keep no free line.
        let empty = if g.typed_talk() { "Press T to chat." } else { "Nothing yet." };
        ui.label(stream.x + 6, stream.y + (stream.h - font.line) / 2, empty, t.faint);
    } else {
        let _ = widgets::lines_wrapped(ui, stream, chat, focused, scroll, wrapped);
    }
    if let Some(inp) = inp {
        let foot = stream.y + stream.h;
        if chips_h > 0 {
            say::draw_chips(ui, Rect::new(area.x, foot, area.w, chips_h), g);
        }
        if let Some(text) = note {
            say::draw_note(ui, Rect::new(area.x, foot + chips_h, area.w, note_h), text);
        }
        say::draw(ui, Rect::new(area.x, foot + chips_h + note_h, area.w, input_h), inp, true);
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
    if say::typing(g) {
        if let Some(i) = say::chip_at(g, x, y) {
            g.take_hint(i);
            return true;
        }
    }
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
mod tests;
