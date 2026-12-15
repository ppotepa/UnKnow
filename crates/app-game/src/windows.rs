//! The notice board, trade, the winter register and the terms of a request as windows
//! inside the world's rectangle, drawn through `pane`, so that the side stays drawn
//! beside them. What the rows say, the cursor and what each key does are the game's
//! own; the words for the keys under the rows come from `keys`, as the key strip's do.

use crate::converse::Stage;
use crate::game::Game;
use kernel::PersonId;
use pane::widgets::window_height_of;
use pane::{Desk, Font, FrameSurface, Input, ListState, Painter, Pointer, Rect, Role, Theme};
use platform::Key;
use present::canvas::Canvas;
use present::palette as pal;
use town::demo::Phase;
use town::Section;

/// The window's id on its desk; one window is open at a time.
const ID: u32 = 1;
/// Pixels kept between a window and the edge of the world.
const MARGIN: i32 = 8;
/// The width a scroll bar takes from a list that scrolls (`Ui::list`).
const BAR: i32 = 7;
/// Where a row's words start, right of the cursor mark.
const TEXT_X: i32 = 14;
/// The board's column for an entry's author, and the least height of a row with one.
const AUTHOR_W: i32 = 40;
const WITH_AUTHOR: i32 = 32;

/// Which window is open.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Win {
    Board,
    Trade,
    Terms,
    Register,
}

/// The window the game's state asks for: a talk's trade or terms, then the board, then
/// the register.
pub(crate) fn state(g: &Game) -> Option<Win> {
    if let Some(c) = &g.conv {
        if c.group_id.is_some() {
            return None;
        }
        return match c.stage {
            Stage::Wares | Stage::Bid => Some(Win::Trade),
            Stage::Tone | Stage::Over if c.trade => Some(Win::Trade),
            Stage::Terms => Some(Win::Terms),
            _ => None,
        };
    }
    if g.reading.is_some() {
        return Some(Win::Board);
    }
    let w = g.winter.as_ref()?;
    (w.cursor.is_some() && w.clock.phase() == Phase::Open).then_some(Win::Register)
}

/// The window drawn now.
pub(crate) fn kind(g: &Game) -> Option<Win> {
    state(g)
}

/// The keys of a window, as (key, word): the words under its rows and the key strip
/// (`hints::strip_pairs`) both come from here.
pub(crate) fn keys(g: &Game, kind: Win) -> Vec<(&'static str, &'static str)> {
    match kind {
        Win::Board => crate::notices::KEYS.to_vec(),
        Win::Trade | Win::Terms => TRADE_KEYS.to_vec(),
        Win::Register => crate::winter_view::register_keys(g),
    }
}

/// The keys of trade and of the terms of a request.
const TRADE_KEYS: &[(&str, &str)] = &[("Arrows", "choose"), ("E", "confirm"), ("Esc", "back")];

/// How a line over or under the rows is drawn.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Ink {
    Plain,
    Faint,
    Accent,
    Bold,
}

/// One row of the window's list: its wrapped words, and on the board the entry's
/// author and whether it has been read.
#[derive(Clone, Debug)]
struct Row {
    lines: Vec<String>,
    author: Option<PersonId>,
    read: Option<bool>,
}

/// Where everything of the window stands, cut from the world by the frame's size.
#[derive(Clone, Debug)]
pub(crate) struct Layout {
    pub kind: Win,
    pub win: Rect,
    pub title: String,
    head: Vec<(String, Ink)>,
    pub tabs: Option<Rect>,
    pub list: Rect,
    rows: Vec<Row>,
    pub heights: Vec<i32>,
    pub cursor: usize,
    /// Pixels the list is scrolled by: the top of the first row shown.
    pub scroll: i32,
    foot: Vec<(String, Ink)>,
    /// Where the "more" marks go, over and under the rows, when they do not all fit.
    more: Option<(Rect, Rect)>,
}

impl Layout {
    /// Rows lie above the first one shown.
    pub fn more_above(&self) -> bool {
        self.more.is_some() && self.scroll > 0
    }

    /// Rows lie below the last one shown.
    pub fn more_below(&self) -> bool {
        self.more.is_some() && self.shown().last().is_some_and(|(i, _)| i + 1 < self.heights.len())
    }

    /// The rows wholly shown, with their rectangles.
    pub fn shown(&self) -> Vec<(usize, Rect)> {
        let mut top = 0;
        let mut out = Vec::new();
        for (i, &h) in self.heights.iter().enumerate() {
            let r = Rect::new(self.list.x, self.list.y + top - self.scroll, self.list.w, h);
            if r.y >= self.list.y && r.y + r.h <= self.list.y + self.list.h {
                out.push((i, r));
            }
            top += h;
        }
        out
    }
}

/// The width a window would like, before the world's width is known.
fn wanted_width(kind: Win) -> i32 {
    match kind {
        Win::Board => 460,
        Win::Trade | Win::Terms => 380,
        Win::Register => 520,
    }
}

/// The composer's question at a stage of trade or of terms, as the talk worded it.
fn question(g: &Game) -> String {
    let Some(c) = &g.conv else { return String::new() };
    match c.stage {
        Stage::Wares => format!("You have {} coins. Buy or sell:", g.life.coins(&g.soc, g.player)),
        Stage::Bid => c.deal.map_or(String::new(), |d| format!("You: the {} ... for how much?", d.item.name())),
        Stage::Terms => "You: I will do it ... for how much?".to_string(),
        Stage::Tone => format!("You: {} ... how?", c.act.name()),
        Stage::Over => "The talk is over.".to_string(),
        _ => String::new(),
    }
}

/// A window's words: its title, the lines over the rows, each row's words with the
/// author of a board entry and whether it was read, the lines under them, and the cursor.
type Words = (String, Vec<(String, Ink)>, Vec<(String, Option<PersonId>, Option<bool>)>, Vec<(String, Ink)>, usize);

/// The title, the lines over the rows, the rows' words and the lines under them.
fn words(g: &Game, kind: Win) -> Words {
    let world = g.sim.world();
    match kind {
        Win::Board => {
            let shown = g.board.shown(crate::notices::section(g));
            let rows: Vec<_> = shown.iter().map(|&i| {
                let n = &g.board.notes[i];
                (n.text.clone(), n.author, Some(n.read))
            }).collect();
            let head = if rows.is_empty() { vec![("Nothing is posted here.".to_string(), Ink::Plain)] } else { Vec::new() };
            let mut foot = Vec::new();
            // The board keeps only so many entries of a section on view: say how many are not.
            let held = g.board.notes.iter().filter(|n| n.section == crate::notices::section(g)).count().saturating_sub(rows.len());
            if held > 0 {
                foot.push((format!("v {held} more on the board"), Ink::Accent));
            }
            let hint = crate::notices::read_hint(g);
            if !hint.is_empty() {
                foot.push((hint.to_string(), Ink::Faint));
            }
            foot.push((crate::hints::words(&keys(g, kind)), Ink::Faint));
            let cursor = g.reading.unwrap_or(0).min(rows.len().saturating_sub(1));
            (format!("Notice board of {}", world.name), head, rows, foot, cursor)
        }
        Win::Trade | Win::Terms => {
            let Some(c) = &g.conv else { return (String::new(), Vec::new(), Vec::new(), Vec::new(), 0) };
            let who = g.known.face_label(world, c.who);
            let title = if kind == Win::Trade { format!("Trade with {who}") } else { format!("Terms with {who}") };
            let mut head = Vec::new();
            if !c.said.is_empty() {
                head.push((c.said.clone(), Ink::Faint));
            }
            if !c.line.is_empty() {
                head.push((c.line.clone(), Ink::Plain));
            }
            if !c.overheard.is_empty() {
                let names: Vec<String> = c.overheard.iter().map(|&p| g.mind_names().seen(p)).collect();
                head.push((format!("Overheard by {}.", names.join(", ")), Ink::Accent));
            }
            head.push((question(g), Ink::Bold));
            let rows = g.menu().into_iter().map(|r| (r.label, None, None)).collect();
            let foot = vec![(crate::hints::words(&keys(g, kind)), Ink::Faint)];
            (title, head, rows, foot, c.cursor)
        }
        Win::Register => {
            let [date, goal, pack, story] = crate::winter_view::register_text(g).unwrap_or_default();
            let head = vec![(goal, Ink::Bold), (pack, Ink::Plain), (story, Ink::Faint)];
            let rows = g.winter_rows().into_iter().map(|(_, label)| (label, None, None)).collect();
            let foot = vec![(crate::hints::words(&keys(g, kind)), Ink::Faint)];
            (format!("One More Bowl    {date}"), head, rows, foot, g.winter_cursor().unwrap_or(0))
        }
    }
}

/// The gap drawn for a run of spaces, which the game's lines use to set parts apart
/// ("Up/Down choose   Z confirm") and which wrapping would close up.
const PART_GAP: i32 = 12;

/// Wraps a line whose parts are set apart by runs of spaces: the parts are packed into
/// lines no wider than `w`, kept apart by a tab, and a part too wide alone is wrapped by words.
fn wrap_spaced(font: &Font, text: &str, w: i32) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut line = String::new();
    let mut lw = 0;
    for part in text.split("  ").map(str::trim).filter(|p| !p.is_empty()) {
        let pw = font.measure_as(part, Role::Body);
        if lw > 0 && lw + PART_GAP + pw <= w {
            line.push('\t');
            line.push_str(part);
            lw += PART_GAP + pw;
            continue;
        }
        if lw > 0 {
            out.push(std::mem::take(&mut line));
        }
        let mut pieces = font.wrap_as(part, w, Role::Body);
        let last = pieces.pop().unwrap_or_default();
        out.extend(pieces);
        lw = font.measure_as(&last, Role::Body);
        line = last;
    }
    if !line.is_empty() {
        out.push(line);
    }
    out
}

/// Draws a line from `wrap_spaced`, its parts kept apart.
fn draw_spaced(font: &Font, p: &mut Painter, x: i32, y: i32, line: &str, c: u8, bold: bool) {
    let mut x = x;
    for part in line.split('\t') {
        x = font.draw_as(p, x, y, part, c, Role::text(bold)) + PART_GAP;
    }
}

/// The window's layout for the game as it stands, or none when no window is drawn.
pub(crate) fn layout(g: &Game, font: &Font) -> Option<Layout> {
    let kind = kind(g)?;
    let v = g.screen.world;
    let w = wanted_width(kind).min(v.w - 2 * MARGIN);
    // The content of a window `w` wide: its frame and margins taken off (`window_frame`).
    let cw = w - 10;
    let (title, head_words, row_words, foot_words, cursor) = words(g, kind);
    let wrap = |list: &[(String, Ink)]| -> Vec<(String, Ink)> {
        // Bold text is a pixel wider a letter than it measures.
        list.iter().flat_map(|(t, ink)| wrap_spaced(font, t, cw - if *ink == Ink::Bold { t.len().min(cw as usize / 4) as i32 } else { 0 }).into_iter().map(move |l| (l, *ink))).collect()
    };
    let head = wrap(&head_words);
    let foot = wrap(&foot_words);
    let gap = |n: usize| if n > 0 { n as i32 * font.line + 4 } else { 0 };
    let (head_h, foot_h) = (gap(head.len()), gap(foot.len()));
    let tabs_h = if kind == Win::Board { 20 } else { 0 };
    let text_w = cw - BAR - TEXT_X - 4 - if kind == Win::Board { AUTHOR_W + 4 } else { 0 };
    let rows: Vec<Row> = row_words.into_iter().map(|(t, author, read)| Row { lines: wrap_spaced(font, &t, text_w), author, read }).collect();
    let heights: Vec<i32> = rows.iter().map(|r| {
        let h = r.lines.len().max(1) as i32 * font.line + 6;
        if r.author.is_some() { h.max(WITH_AUTHOR) } else { h }
    }).collect();
    let fixed = head_h + tabs_h + foot_h;
    let most = v.h - 2 * MARGIN;
    let h = window_height_of(&[fixed, heights.iter().sum()]).min(most);
    let win = v.centred(w, h, MARGIN);
    let content = Rect::new(win.x + 5, win.y + 5 + pane::TITLE, win.w - 10, win.h - 10 - pane::TITLE);
    let tabs = (tabs_h > 0).then(|| Rect::new(content.x, content.y + head_h, content.w, 16));
    let mut list = Rect::new(content.x, content.y + head_h + tabs_h, content.w, (content.h - fixed).max(0));
    // Rows that do not all fit get a line of "more" over them and one under them.
    let more = (heights.iter().sum::<i32>() > list.h && list.h > 3 * font.line).then(|| {
        let top = Rect::new(list.x, list.y, list.w, font.line);
        let bottom = Rect::new(list.x, list.y + list.h - font.line, list.w, font.line);
        list = Rect::new(list.x, list.y + font.line, list.w, list.h - 2 * font.line);
        (top, bottom)
    });
    // The list starts late enough for the cursor's row to show.
    let cursor = cursor.min(heights.len().saturating_sub(1));
    let mut first = 0;
    while first < cursor && heights[first..=cursor].iter().sum::<i32>() > list.h {
        first += 1;
    }
    let scroll = heights[..first].iter().sum();
    Some(Layout { kind, win, title, head, tabs, list, rows, heights, cursor, scroll, foot, more })
}

/// How the player knows the author of a board entry: the first name once the name is
/// learnt, else what can be seen of them if that fits the column, else "someone".
fn author_label(g: &Game, font: &Font, who: PersonId) -> String {
    let world = g.sim.world();
    if g.known.named(who) {
        let name = &world.person(who).name;
        return name.split(' ').next().unwrap_or(name).to_string();
    }
    let seen = g.known.describe(world, who);
    if font.measure_as(&seen, Role::Body) <= AUTHOR_W { seen } else { "someone".to_string() }
}

/// What the pointer met while a window was drawn.
#[derive(Default, Debug)]
struct Hit {
    tab: Option<usize>,
    row: Option<usize>,
    close: bool,
    /// Rows whose author's face the player knows: where to draw the portrait, and whose.
    portraits: Vec<(Rect, PersonId)>,
}

/// Draws the open window with `pane` and answers where the pointer is on it: the same
/// call draws and hit-tests, so a click can never miss what is drawn.
fn paint(p: &mut Painter, g: &Game, theme: &Theme, pointer: Pointer) -> Hit {
    let font = Font::proportional();
    let Some(l) = layout(g, &font) else { return Hit::default() };
    let world = g.screen.world;
    let input = Input { pointer, nav: Vec::new() };
    let mut desk = Desk::default();
    desk.open_in(ID, l.win, world);
    desk.begin(&input, world);
    let (mut ui, close) = desk.ui(ID, p, theme, &font, &input, &l.title);
    let t = *theme;
    let color = |ink: Ink| match ink {
        Ink::Plain | Ink::Bold => t.ink,
        Ink::Faint => t.faint,
        Ink::Accent => t.accent,
    };
    let area = ui.area;
    let mut y = area.y;
    for (line, ink) in &l.head {
        draw_spaced(&font, ui.p, area.x, y, line, color(*ink), *ink == Ink::Bold);
        y += font.line;
    }
    let mut hit = Hit { close, ..Hit::default() };
    if let Some(r) = l.tabs {
        let labels: Vec<String> = Section::ALL.iter().map(|s| crate::notices::tab_label(g, *s)).collect();
        let labels: Vec<&str> = labels.iter().map(String::as_str).collect();
        let mut sel = g.board_tab.min(labels.len() - 1);
        if ui.tabs(r, &labels, &mut sel) {
            hit.tab = Some(sel);
        }
    }
    let mut st = ListState { cursor: l.cursor, scroll: l.scroll };
    let board = l.kind == Win::Board;
    let mut portraits = Vec::new();
    let rows = &l.rows;
    hit.row = ui.list(l.list, &mut st, &l.heights, &mut |ui, i, r, look| {
        let row = &rows[i];
        if look.selected {
            font.draw_as(ui.p, r.x + 4, r.y + 3, ">", look.ink, Role::Heading);
        }
        let mut x = r.x + TEXT_X;
        if board {
            if let Some(a) = row.author {
                let known_face = g.known.get(a).is_some_and(|k| k.face.is_some());
                let cell = Rect::new(x, r.y + 2, AUTHOR_W, WITH_AUTHOR - 4);
                if known_face {
                    portraits.push((cell, a));
                } else {
                    let first = pane::widgets::fit(&font, &author_label(g, &font, a), AUTHOR_W);
                    font.draw_as(ui.p, x, r.y + 3, &first, look.faint, Role::Body);
                }
            }
            x += AUTHOR_W + 4;
            let mark = if row.read == Some(true) { "*" } else { "-" };
            font.draw_as(ui.p, x - 2, r.y + 3, mark, look.ink, Role::Body);
            x += 6;
        }
        for (k, line) in row.lines.iter().enumerate() {
            draw_spaced(&font, ui.p, x, r.y + 3 + k as i32 * font.line, line, look.ink, false);
        }
    });
    hit.portraits = portraits;
    if let Some((top, bottom)) = l.more {
        if l.more_above() {
            font.draw_as(ui.p, top.x + top.w / 2 - 14, top.y, "^ more", t.faint, Role::Body);
        }
        if l.more_below() {
            font.draw_as(ui.p, bottom.x + bottom.w / 2 - 14, bottom.y + 1, "v more", t.faint, Role::Body);
        }
    }
    let mut y = l.list.y + l.list.h + 4;
    for (line, ink) in &l.foot {
        draw_spaced(&font, ui.p, area.x, y, line, color(*ink), *ink == Ink::Bold);
        y += font.line;
    }
    hit
}

/// Draws the open window over the world, after the world and before the side.
pub(crate) fn draw(frame: &mut platform::Frame, g: &Game) {
    if kind(g).is_none() {
        return;
    }
    let colors: [platform::Rgb; 64] = std::array::from_fn(|i| frame.palette[i]);
    let theme = Theme::generate(g.sim.world().params.seed, &colors);
    let pointer = if g.pointer.shown { Pointer { x: g.pointer.x, y: g.pointer.y, ..Default::default() } } else { Pointer { x: -1000, y: -1000, ..Default::default() } };
    let portraits = {
        let mut surface = FrameSurface::new(frame);
        let mut p = Painter::new(&mut surface);
        p.set_clip(g.screen.world);
        paint(&mut p, g, &theme, pointer).portraits
    };
    let mut c = Canvas::new(frame);
    for (r, who) in portraits {
        c.fill(r.x, r.y, r.w, r.h, pal::GRASS);
        c.outline(r.x, r.y, r.w, r.h, pal::INK);
        let d = crate::figures::Dress { who: crate::figures::of(g, who), seed: crate::figures::seed_of(who), facing: art::people::Facing::Down, step: 0 };
        crate::figures::draw(&mut c.part(r.x, r.y, r.w, r.h), r.w / 2, r.h - 2, (r.h * 2 / 3).max(16), &d);
    }
}

/// A left click while a window is open: a tab opens its section, a row is chosen as Z
/// would choose it, the close mark goes back as X does. True when a window took the click.
pub(crate) fn click(g: &mut Game, x: i32, y: i32) -> bool {
    let Some(kind) = kind(g) else { return false };
    let f = g.screen.frame;
    let mut buffer = pane::Buffer::new(f.w, f.h);
    let hit = {
        let mut p = Painter::new(&mut buffer);
        p.set_clip(g.screen.world);
        let theme = Theme::generate(g.sim.world().params.seed, &[platform::Rgb::default(); 64]);
        paint(&mut p, g, &theme, Pointer { x, y, pressed: true, released: true, ..Default::default() })
    };
    if hit.close {
        g.press(Key::Cancel);
    } else if let Some(t) = hit.tab {
        g.open_tab(t);
    } else if let Some(i) = hit.row {
        match kind {
            Win::Board => {
                let shown = g.board.shown(crate::notices::section(g));
                if let Some(&note) = shown.get(i) {
                    g.reading = Some(i);
                    g.read_note(note);
                }
            }
            Win::Trade | Win::Terms => {
                if let Some(c) = g.conv.as_mut() {
                    c.cursor = i;
                }
                g.press(Key::Confirm);
            }
            Win::Register => {
                if let Some(w) = g.winter.as_mut() {
                    w.cursor = Some(i);
                }
                g.press(Key::Confirm);
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::screen::Screen;

    /// Frame sizes the windows are tried at.
    const SIZES: [(i32, i32); 4] = [(640, 480), (960, 540), (1280, 720), (1920, 1080)];

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|a| a.to_string()).collect()
    }

    /// A session from the command line's words, without a chronicle.
    fn session(list: &[&str]) -> Game {
        crate::session_old(&crate::parse_options(&args(list)), false)
    }

    fn within(outer: Rect, r: Rect) -> bool {
        r.x >= outer.x && r.y >= outer.y && r.x + r.w <= outer.x + outer.w && r.y + r.h <= outer.y + outer.h
    }

    /// The board read close, a trade at its wares and at a bid, the register, and terms.
    fn every_window() -> Vec<(Win, Game)> {
        let mut out = Vec::new();
        let mut g = session(&["--at", "board"]);
        crate::feed(&mut g, "Z,Z");
        out.push((Win::Board, g));
        let mut g = session(&["--at", "store"]);
        crate::feed(&mut g, "Z,Down,Z");
        out.push((Win::Trade, g));
        let mut g = session(&["--at", "store"]);
        crate::feed(&mut g, "Z,Down,Z,Z");
        out.push((Win::Trade, g));
        out.push((Win::Register, session(&["--demo", "evening"])));
        let mut g = session(&["--at", "board"]);
        let request = g.life.requests().first().map(|r| (r.id, r.author));
        let who = request.map_or(PersonId(0), |r| r.1);
        g.begin_talk(who);
        if let Some(c) = g.conv.as_mut() {
            c.request = request.map(|r| r.0);
            c.stage = Stage::Terms;
            c.cursor = 0;
        }
        out.push((Win::Terms, g));
        out
    }

    #[test]
    fn each_window_opens_from_its_keys_and_stays_wholly_inside_the_world() {
        let font = Font::proportional();
        for (want, mut g) in every_window() {
            assert_eq!(state(&g), Some(want));
            for (w, h) in SIZES {
                g.screen = Screen::from_table_at(crate::screen::TABLE, w, h).unwrap();
                let v = g.screen.world;
                let l = layout(&g, &font).expect("a window");
                assert!(within(v, l.win), "{want:?} {w}x{h}: {:?} in {v:?}", l.win);
                assert!(within(l.win, l.list), "{want:?} {w}x{h}: the list in the window");
                if let Some(t) = l.tabs {
                    assert!(within(l.win, t));
                }
                // As tall as its rows, unless they do not fit; then the cursor's row shows.
                let all: i32 = l.heights.iter().sum();
                assert!(l.list.h >= all || l.win.h == v.h - 2 * MARGIN, "{want:?} {w}x{h}");
                assert!(l.list.h <= all.max(0) || l.heights.is_empty(), "{want:?} {w}x{h}: a list taller than its rows");
                if !l.heights.is_empty() {
                    assert!(l.shown().iter().any(|(i, _)| *i == l.cursor), "{want:?} {w}x{h}: the cursor's row shows");
                }
                // Nothing is drawn outside the world.
                const SENTINEL: u8 = 250;
                let mut frame = platform::Frame::new(w as usize, h as usize);
                pal::apply(&pal::PALETTES[0], &mut frame);
                frame.pixels.fill(SENTINEL);
                draw(&mut frame, &g);
                let outside = (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).filter(|&(x, y)| !v.contains(x, y));
                assert!(outside.into_iter().all(|(x, y)| frame.pixels[(y * w + x) as usize] == SENTINEL), "{want:?} {w}x{h}");
                assert!(frame.pixels.iter().any(|&p| p != SENTINEL));
            }
        }
    }

    #[test]
    fn parts_set_apart_by_spaces_stay_apart_and_within_the_width() {
        let font = Font::proportional();
        let text = "Your pack    Bread 1    Coins 40    Filing takes 5 min";
        for w in [60, 120, 200, 400] {
            let lines = wrap_spaced(&font, text, w);
            for l in &lines {
                let width: i32 = l.split('\t').map(|p| font.measure_as(p, Role::Body)).sum::<i32>() + PART_GAP * (l.split('\t').count() as i32 - 1);
                assert!(width <= w, "{w}: {l:?}");
            }
            let words: Vec<String> = lines.iter().flat_map(|l| l.split(['\t', ' ']).map(str::to_string)).collect();
            assert_eq!(words.join(" "), text.split_whitespace().collect::<Vec<_>>().join(" "));
        }
        assert_eq!(wrap_spaced(&font, text, 400), vec!["Your pack\tBread 1\tCoins 40\tFiling takes 5 min".to_string()]);
    }

    #[test]
    fn a_long_list_scrolls_to_keep_the_cursor_in_view() {
        let font = Font::proportional();
        let mut g = session(&["--at", "board", "--board", "40"]);
        crate::feed(&mut g, "Z,Z");
        g.screen = Screen::from_table_at(crate::screen::TABLE, 640, 480).unwrap();
        let n = g.board.shown(crate::notices::section(&g)).len();
        assert!(n > 1);
        for _ in 0..n - 1 {
            crate::feed(&mut g, "Down");
            let l = layout(&g, &font).unwrap();
            assert!(l.shown().iter().any(|(i, _)| *i == l.cursor), "row {}", l.cursor);
        }
    }

    #[test]
    fn a_page_with_more_rows_than_fit_shows_it_and_scrolls_to_every_row() {
        let font = Font::proportional();
        let mut g = session(&["--at", "board", "--board", "40"]);
        crate::feed(&mut g, "Z,Z");
        g.screen = Screen::from_table_at(crate::screen::TABLE, 640, 320).unwrap();
        // A world too short for the page.
        g.screen.world.h = 260;
        let n = g.board.shown(crate::notices::section(&g)).len();
        let l = layout(&g, &font).unwrap();
        assert!(l.more_below() && !l.more_above(), "{:?} {:?} {} {:?}", l.more, l.list, l.scroll, l.heights);
        for _ in 0..n - 1 {
            crate::feed(&mut g, "Down");
        }
        let l = layout(&g, &font).unwrap();
        assert_eq!(l.cursor, n - 1);
        assert!(l.shown().iter().any(|(i, _)| *i == n - 1));
        assert!(l.more_above() && !l.more_below(), "at the bottom only above has more");
    }

    #[test]
    fn entries_the_board_does_not_show_are_counted_under_the_rows() {
        let font = Font::proportional();
        let mut g = session(&["--at", "board"]);
        crate::feed(&mut g, "Z,Z");
        let (_, _, rows, foot, _) = words(&g, Win::Board);
        let total = g.board.notes.iter().filter(|n| n.section == crate::notices::section(&g)).count();
        let held = total - rows.len();
        assert_eq!(foot.iter().any(|(t, _)| t.contains("more on the board")), held > 0);
        g.board.size = 1;
        let held = total - 1;
        assert!(held == 0 || layout(&g, &font).unwrap().foot.iter().any(|(t, _)| t.starts_with(&format!("v {held} more"))));
    }

    #[test]
    fn the_author_is_shown_as_the_player_knows_them() {
        let font = Font::proportional();
        let mut g = session(&["--at", "board"]);
        crate::feed(&mut g, "Z,Z");
        let who = g.board.notes.iter().filter_map(|n| n.author).find(|&a| !g.known.named(a)).expect("an unnamed author");
        let first = g.sim.world().person(who).name.split(' ').next().unwrap().to_string();
        assert!(!author_label(&g, &font, who).contains(&first));
        g.known.introduce(who, crate::known::How::Seen, 0);
        assert_eq!(author_label(&g, &font, who), first);
    }

    /// Plays keys one at a time, drawing each frame as the game shows it in between, and
    /// gives the state's hash.
    fn played(list: &[&str], keys: &str, chosen: Screen) -> (u64, Vec<Option<Win>>) {
        let mut g = session(list);
        g.screen = chosen;
        let mut frame = platform::Frame::new(chosen.frame.w as usize, chosen.frame.h as usize);
        let mut seen = Vec::new();
        for token in keys.split(',') {
            crate::feed(&mut g, token);
            crate::view::game(&mut Canvas::new(&mut frame), &g);
            crate::side::draw(&mut frame, &g);
            seen.push(kind(&g));
        }
        (g.hash(), seen)
    }

    #[test]
    fn the_board_and_the_shop_give_the_same_state_at_two_frame_sizes() {
        let large = Screen::from_table_at(crate::screen::TABLE, 960, 540).unwrap();
        let small = Screen::from_table_at(crate::screen::TABLE, 640, 480).unwrap();
        // The board's shot, then reading two entries and closing; the shop's shot, then a purchase.
        for (at, keys) in [("board", "Z,Z,Z,Down,Z,Right,Z,X"), ("store", "Z,Down,Z,Z,Z,X")] {
            let (a, windows) = played(&["--at", at], keys, large);
            let (b, also) = played(&["--at", at], keys, small);
            assert_eq!(a, b, "{at}");
            assert!(windows.iter().any(Option::is_some), "{at}: a window opened");
            assert_eq!(windows, also, "{at}");
        }
    }

    #[test]
    fn a_purchase_in_the_trade_window_moves_the_coins() {
        let mut g = session(&["--at", "store"]);
        let purse = g.soc.goods[g.player.index()].coins;
        crate::feed(&mut g, "Z,Down,Z,Z,Z");
        assert_eq!(kind(&g), Some(Win::Trade));
        assert!(g.soc.goods[g.player.index()].coins < purse);
    }

    #[test]
    fn the_seed_one_demo_scripts_give_the_same_digest_at_two_frame_sizes() {
        let walk = "Right:40,Down:20,Wait:300,Left:30,choose:Wait,choose:Dawn,choose:Finish";
        let scripts = [
            ("evening", "choose:Wait,choose:Dawn,choose:Finish"),
            ("evening", "choose:Bread,choose:Wait,choose:Dawn,choose:Finish"),
            ("evening", "choose:Rent,choose:Wait,choose:Dawn,choose:Finish"),
            ("evening", "choose:Ask,choose:Share,choose:Sponsor,choose:Wait,choose:Dawn,choose:Finish"),
            ("evening", "choose:Promise,choose:Wait,choose:Dawn,choose:Finish"),
            ("week", "choose:Wait,choose:Dawn,choose:Finish"),
            ("evening", walk),
        ];
        for (mode, script) in scripts {
            let o = crate::parse_options(&args(&["--seed", "1", "--demo", mode, "--scenario", script]));
            let run = |s: Screen| crate::try_play_in(&o, s).expect("scripted play");
            let large = run(Screen::from_table_at(crate::screen::TABLE, 960, 540).unwrap());
            let small = run(Screen::from_table_at(crate::screen::TABLE, 640, 480).unwrap());
            assert_eq!(large.hash(), small.hash(), "{mode} {script}");
            assert_eq!(large.winter_summary(), small.winter_summary(), "{mode} {script}");
        }
        // The register opens as a window.
        let g = session(&["--seed", "1", "--demo", "evening"]);
        assert_eq!(kind(&g), Some(Win::Register));
    }

    #[test]
    fn a_click_on_a_row_chooses_it_as_before() {
        let font = Font::proportional();
        let split = Screen::from_table_at(crate::screen::TABLE, 960, 540).unwrap();
        // The board: a click on the second entry reads it.
        let mut g = session(&["--at", "board"]);
        crate::feed(&mut g, "Z,Z");
        g.screen = split;
        let l = layout(&g, &font).unwrap();
        let shown = l.shown();
        let (i, r) = shown[1.min(shown.len() - 1)];
        let note = g.board.shown(crate::notices::section(&g))[i];
        assert!(!g.board.notes[note].read);
        g.click(r.x + r.w / 2, r.y + r.h / 2);
        assert_eq!(g.reading, Some(i));
        assert!(g.board.notes[note].read);
        // A tab opens its section.
        let t = l.tabs.unwrap();
        let first = font.measure_as(&crate::notices::tab_label(&g, Section::ALL[0]), Role::Body) + 22;
        g.click(t.x + first + 8, t.y + 8);
        assert_eq!(g.board_tab, 1);
        // The register: a click on a row picks it as Z does.
        let mut a = session(&["--seed", "1", "--demo", "evening"]);
        let mut b = session(&["--seed", "1", "--demo", "evening"]);
        a.screen = split;
        let l = layout(&a, &font).unwrap();
        let (i, r) = *l.shown().last().unwrap();
        a.click(r.x + 20, r.y + r.h / 2);
        for _ in 0..i {
            b.press(Key::Down);
        }
        b.press(Key::Confirm);
        assert_eq!(a.winter_cursor(), b.winter_cursor());
        assert_eq!(a.winter_rows().len(), b.winter_rows().len());
        // The close mark goes back as X does.
        let mut g = session(&["--at", "board"]);
        crate::feed(&mut g, "Z,Z");
        g.screen = split;
        let w = layout(&g, &font).unwrap().win;
        g.click(w.x + w.w - pane::TITLE / 2 - 2, w.y + 2 + pane::TITLE / 2);
        assert_eq!(g.reading, None);
    }

    #[test]
    fn a_note_read_in_the_window_lands_in_the_board_thread() {
        let mut g = session(&["--at", "board"]);
        crate::feed(&mut g, "Z,Z");
        let note = g.board_cursor().expect("an entry under the cursor");
        let before = g.lines.in_thread(crate::lines::Thread::Board).count();
        crate::feed(&mut g, "Z");
        let read: Vec<&crate::lines::Line> = g.lines.in_thread(crate::lines::Thread::Board).collect();
        assert_eq!(read.len(), before + 1);
        let last = read.last().unwrap();
        assert_eq!((last.source, &last.text), (crate::lines::Source::Read, &g.board.notes[note].text));
    }
}
