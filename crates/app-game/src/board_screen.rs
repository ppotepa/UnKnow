//! The notice board as its own screen: a cork board with papers pinned to it, one tab for each
//! section (news and rumours, jobs, requests, market), and three actions told apart. Read opens a
//! paper and puts what it says into the player's mind. Note writes it in the journal. Accept takes
//! up a job or a request, by the town's own paths (`town::Life::take_up`, the winter shift).
//! The screen is a window of `windows.rs` over the world; this file holds what is on it, what its
//! keys and clicks do, and the lines the probe reads.

use crate::game::Game;
use art::paper;
use kernel::PersonId;
use pane::widgets::fit;
use pane::{Desk, Font, Input, Painter, Pointer, Rect, Role, Theme};
use platform::Key;
use present::palette as pal;
use std::cell::RefCell;
use std::collections::HashMap;
use town::{Answer, Cause, Ctx, Section, Source};

/// Pixels kept between the screen and the edge of the world.
const MARGIN: i32 = 8;
/// The widest and tallest the screen is.
const WIDE: i32 = 560;
const TALL: i32 = 400;
/// A paper's least width and its height, and the gap between papers.
const PAPER_W: i32 = 118;
const PAPER_H: i32 = 66;
const GAP: i32 = 8;
/// The height of the tab row, and of the row of action buttons.
const TABS_H: i32 = 16;
const BAR_H: i32 = 16;

/// What the player has done at the board that the town does not keep: the day they last
/// looked, the papers they wrote in the journal, and the paper open to be read in full.
#[derive(Clone, Debug, Default)]
pub struct View {
    /// The day the board was last closed; papers posted after it are new.
    pub seen: Option<u32>,
    /// The ids of the papers written in the journal.
    pub noted: Vec<u32>,
    /// The id of the paper open in full.
    pub paper: Option<u32>,
}

/// The title of a section's tab: in full, and short for a narrow screen.
pub(crate) fn tab_title(s: Section, short: bool) -> &'static str {
    let long = ["News and rumours", "Jobs", "Requests", "Market"];
    let brief = ["News", "Jobs", "Requests", "Market"];
    if short { brief[s as usize] } else { long[s as usize] }
}

/// The labels of the four tabs, each with how many papers it holds. The selected tab is drawn
/// bold, which `pane` does not measure, so its label carries a little room at its end.
fn tab_labels(g: &Game, short: bool) -> Vec<String> {
    Section::ALL.iter().enumerate().map(|(i, s)| {
        let n = g.board.notes.iter().filter(|n| n.section == *s).count();
        let text = format!("{} ({n})", tab_title(*s, short));
        let room = if i == g.board_tab.min(Section::ALL.len() - 1) { text.len() / 4 } else { 0 };
        format!("{text}{}", " ".repeat(room))
    }).collect()
}

/// One paper as the board shows it.
#[derive(Clone, Debug)]
pub(crate) struct Paper {
    /// Its index in `Board::notes`.
    pub note: usize,
    pub id: u32,
    pub category: &'static str,
    pub date: String,
    /// New to the player and not yet read.
    pub marked: bool,
    pub read: bool,
    pub noted: bool,
    pub author: Option<PersonId>,
    pub text: String,
}

/// Where everything of the screen stands.
#[derive(Clone, Debug)]
pub(crate) struct Layout {
    pub win: Rect,
    pub tabs: Rect,
    pub cork: Rect,
    pub bar: Rect,
    pub short_tabs: bool,
    pub papers: Vec<Paper>,
    /// The papers wholly in view, as (index in `papers`, rectangle).
    pub shown: Vec<(usize, Rect)>,
    pub cursor: usize,
    pub above: bool,
    pub below: bool,
    pub foot: Vec<String>,
}

impl Game {
    /// The papers of the open section, in the board's order, as the player is shown them.
    pub(crate) fn papers(&self) -> Vec<Paper> {
        let section = crate::notices::section(self);
        let today = self.sim.now().day() as u32;
        let listing = self.board.listing(section, today, self.board_view.seen);
        self.board.shown(section).into_iter().zip(listing).map(|(i, l)| {
            let n = &self.board.notes[i];
            Paper {
                note: i,
                id: n.id,
                category: l.category,
                date: l.date(),
                marked: l.new && !n.read,
                read: n.read,
                noted: self.board_view.noted.contains(&n.id),
                author: n.author,
                text: n.text.clone(),
            }
        }).collect()
    }

    /// The paper open in full, if there is one under the cursor.
    pub(crate) fn open_paper(&self) -> Option<usize> {
        let id = self.board_view.paper?;
        self.board_cursor().filter(|&i| self.board.notes[i].id == id)
    }

    /// A key while the board is open: Left and Right switch sections, Up and Down move among the
    /// papers, E or Enter reads the one under the cursor (and again puts it back on the cork), J
    /// notes it, T accepts it, Backspace puts an open paper back, Esc puts the board away.
    pub fn board_key(&mut self, key: Key) {
        let Some(cursor) = self.reading else { return };
        let n = self.board.shown(crate::notices::section(self)).len().max(1);
        let tabs = Section::ALL.len();
        let open = self.open_paper().is_some();
        match key {
            Key::Left => self.open_tab(self.board_tab + tabs - 1),
            Key::Right => self.open_tab(self.board_tab + 1),
            Key::Up | Key::Down => {
                let next = if key == Key::Up { (cursor + n - 1) % n } else { (cursor + 1) % n };
                self.reading = Some(next);
                // A paper open stays open on the next one, which is read as it opens.
                if open {
                    self.board_read();
                }
            }
            Key::Confirm if open => self.board_view.paper = None,
            Key::Confirm => self.board_read(),
            Key::Page(4) => self.board_note(),
            Key::Talk => self.board_accept(),
            Key::Delete => self.board_decline(),
            Key::Cancel | Key::Menu => self.board_close(),
            Key::Backspace if open => self.board_view.paper = None,
            _ => {}
        }
    }

    /// Puts the board away; what is posted by now is no longer new to the player.
    pub(crate) fn board_close(&mut self) {
        self.reading = None;
        self.board_view.paper = None;
        self.board_view.seen = Some(self.sim.now().day() as u32);
    }

    /// Read: opens the paper under the cursor in full, and its words go into the player's mind.
    pub(crate) fn board_read(&mut self) {
        let Some(i) = self.board_cursor() else { return };
        self.board_view.paper = Some(self.board.notes[i].id);
        self.read_note(i);
    }

    /// Note: writes the paper under the cursor in the journal, once. It does not read it and does
    /// not take anything up.
    pub(crate) fn board_note(&mut self) {
        let Some(i) = self.board_cursor() else { return };
        let n = &self.board.notes[i];
        if self.board_view.noted.contains(&n.id) {
            return self.say_toast("It is in your journal already.".to_string());
        }
        let line = format!("From the board, day {}, {}: {}", n.day, n.category().to_lowercase(), n.text);
        self.board_view.noted.push(n.id);
        self.diary.push(line);
        self.say_toast("Written in your journal.".to_string());
    }

    /// Accept: takes up the job or request under the cursor. Only on the Jobs and Requests tabs, and
    /// only after the paper is read.
    pub(crate) fn board_accept(&mut self) {
        let Some(i) = self.board_cursor() else { return };
        let n = self.board.notes[i].clone();
        if !matches!(n.section, Section::Work | Section::Requests) {
            return self.say_toast("There is nothing to take up on this paper.".to_string());
        }
        if !n.read {
            return self.say_toast("Read it first; then you can take it up.".to_string());
        }
        let text = match n.source {
            _ if crate::tasks::task_of(&n).is_some() => self.accept_task(crate::tasks::task_of(&n).unwrap_or(0)),
            Source::Request(id) => self.accept_request(id, n.author),
            Source::Hands(place, _) => self.accept_work(place),
            _ => "There is nothing to take up on this paper.".to_string(),
        };
        self.say_toast(text);
    }

    /// Give back: the player returns a leader's task they took (packet 7G8); it is open again.
    pub(crate) fn board_decline(&mut self) {
        let Some(i) = self.board_cursor() else { return };
        let text = match crate::tasks::task_of(&self.board.notes[i]) {
            Some(id) => self.decline_task(id),
            None => "There is nothing to give back here.".to_string(),
        };
        self.say_toast(text);
    }

    /// The player offers to do a request for its posted reward; the author answers.
    fn accept_request(&mut self, id: u32, author: Option<PersonId>) -> String {
        let today = self.sim.now().day() as u32;
        let Some(r) = self.life.request(id).filter(|r| r.open() && !r.beast_gone(&self.sim)) else {
            return "Nobody asks for this any more.".to_string();
        };
        let Some(with) = author.filter(|a| r.backs(*a)).or(r.backers.first().map(|b| b.0)) else {
            return "Nobody stands behind this request.".to_string();
        };
        if !r.may_offer(self.player, today) {
            return if r.terms_of(self.player).is_some_and(|t| t.answer == Answer::Agree) {
                "You have taken this up already.".to_string()
            } else {
                "You cannot take this up today.".to_string()
            };
        }
        let reward = r.reward();
        let cause = Cause::event(self.journal.cause());
        let mut cx = Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
        let (answer, paid) = self.life.take_up(self.player, with, id, reward, cause, &mut cx);
        let reports = self.life.take();
        self.write_town(&reports);
        let who = self.mind_names().seen(with);
        match answer {
            Answer::Agree => format!("You take it up for {who}: {paid} coins when it is done and known."),
            Answer::Counter => format!("{who} offers {paid} coins; speak to them to settle it."),
            _ => format!("{who} would not have you do it."),
        }
    }

    /// The player takes a shift the board speaks of, as at the register.
    fn accept_work(&mut self, place: kernel::PlaceId) -> String {
        match self.shift_offer().filter(|j| j.work == place) {
            Some(job) if self.start_trial(job, self.player) => {
                self.catch_up_town(kernel::GameTime::HOUR as u32);
                format!("You take the shift: {} coins when the hour is done.", job.wage)
            }
            _ => "Nobody needs a hand there that you can give now.".to_string(),
        }
    }

    /// What a paper says of the player's doings with it, for its open sheet.
    fn standing(&self, p: &Paper) -> Vec<String> {
        let mut out = Vec::new();
        if p.read {
            out.push("Read.".to_string());
        }
        if p.noted {
            out.push("In your journal.".to_string());
        }
        let n = &self.board.notes[p.note];
        if let Source::Request(id) = n.source {
            if let Some(t) = self.life.request(id).and_then(|r| r.terms_of(self.player)) {
                out.push(match t.answer {
                    Answer::Agree => format!("You agreed to do it for {} coins.", t.reward),
                    Answer::Counter => format!("They offered {} coins; you have not answered.", t.reward),
                    Answer::Decline => "They would not have you do it.".to_string(),
                    Answer::Paid => "Done, and you were paid.".to_string(),
                    _ => "That is over.".to_string(),
                });
            }
        }
        out
    }
}

/// The least height of the cork, so that a paper open in full has room.
const SHEET_MIN: i32 = 190;

/// The screen's layout for the game as it stands: as tall as the most papers of any tab need
/// (and a paper open in full), but no taller than the world leaves room for.
pub(crate) fn layout(g: &Game, font: &Font) -> Layout {
    // Clear of the key strip over the foot of the world.
    let most = TALL.min(g.screen.world.h - 2 * MARGIN - crate::hints::strip_height(g));
    let l = layout_at(g, font, most);
    let cols = ((l.cork.inset(6).w + GAP) / (PAPER_W + GAP)).max(1) as usize;
    let rows = Section::ALL.iter().map(|s| g.board.shown(*s).len().div_ceil(cols)).max().unwrap_or(0) as i32;
    let want = (rows * (PAPER_H + GAP) + 16).max(SHEET_MIN);
    if l.cork.h > want { layout_at(g, font, most - (l.cork.h - want)) } else { l }
}

/// The layout in a window `h` tall.
fn layout_at(g: &Game, font: &Font, h: i32) -> Layout {
    let v = g.screen.world;
    let w = WIDE.min(v.w - 2 * MARGIN);
    let win = v.centred(w, h, MARGIN);
    let mut content = Rect::new(win.x + 5, win.y + 5 + pane::TITLE, win.w - 10, win.h - 10 - pane::TITLE);
    let full: i32 = tab_labels(g, false).iter().map(|t| font.measure_as(t, Role::Body) + 24).sum();
    let short_tabs = full > content.w;
    let tabs = content.take_top(TABS_H);
    content.take_top(4);
    let keys = crate::hints::words(crate::notices::KEYS);
    let mut foot = font.wrap_as("Read opens it. Note writes it in your journal. Accept takes on a job or request.", content.w, Role::Body);
    foot.extend(font.wrap_as(&keys, content.w, Role::Body));
    let foot_h = foot.len() as i32 * font.line + 4;
    content.take_bottom(foot_h);
    let bar = content.take_bottom(BAR_H);
    content.take_bottom(4);
    let cork = content;
    let papers = g.papers();
    let cursor = g.reading.unwrap_or(0).min(papers.len().saturating_sub(1));
    let inner = cork.inset(6);
    let cols = ((inner.w + GAP) / (PAPER_W + GAP)).max(1);
    let pw = ((inner.w - (cols - 1) * GAP) / cols).min(PAPER_W + 30);
    let rows = ((inner.h + GAP) / (PAPER_H + GAP)).max(1);
    let row_of = |i: usize| i as i32 / cols;
    let first = (row_of(cursor) - rows + 1).max(0);
    let total_rows = if papers.is_empty() { 0 } else { row_of(papers.len() - 1) + 1 };
    let shown = papers.iter().enumerate().filter(|(i, _)| (first..first + rows).contains(&row_of(*i))).map(|(i, p)| {
        let (c, r) = (i as i32 % cols, row_of(i) - first);
        // A little different place for each paper, from its number.
        let (jx, jy) = ((p.id as i32 * 7) % 5 - 2, (p.id as i32 * 3) % 4);
        let used = cols * pw + (cols - 1) * GAP;
        let x = inner.x + (inner.w - used) / 2 + c * (pw + GAP) + jx;
        (i, Rect::new(x.max(inner.x), inner.y + r * (PAPER_H + GAP) + jy, pw, PAPER_H))
    }).collect();
    Layout { win, tabs, cork, bar, short_tabs, shown, cursor, above: first > 0, below: first + rows < total_rows, papers, foot }
}

thread_local! {
    /// The cork and the papers, drawn once for a size.
    static CELLS: RefCell<HashMap<(u8, u64, i32, i32), art::Cell>> = RefCell::new(HashMap::new());
}

/// Runs `f` on a piece of the board's art, drawn once and kept.
fn cell<R>(kind: u8, seed: u64, w: i32, h: i32, f: impl FnOnce(&art::Cell) -> R) -> R {
    CELLS.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() > 256 {
            c.clear();
        }
        let cell = c.entry((kind, seed, w, h)).or_insert_with(|| match kind {
            0 => paper::cork(seed, w, h),
            1 => paper::paper(seed, w, h, false),
            2 => paper::paper(seed, w, h, true),
            _ => paper::pin(seed),
        });
        f(cell)
    })
}

fn blit(p: &mut Painter, x: i32, y: i32, c: &art::Cell) {
    p.blit(x, y, c.w, &c.px, art::CLEAR);
}

/// How the player knows the author of a paper: the first name once the name is learnt, else what
/// can be seen of them if that fits `room` pixels, else "someone".
pub(crate) fn author_label(g: &Game, font: &Font, who: PersonId, room: i32) -> String {
    let world = g.sim.world();
    if g.known.named(who) {
        let name = &world.person(who).name;
        return name.split(' ').next().unwrap_or(name).to_string();
    }
    let seen = g.known.describe(world, who);
    if font.measure_as(&seen, Role::Body) <= room { seen } else { "someone".to_string() }
}

/// An author's small portrait at `scale`, when the player has seen their face; else a plain
/// frame with a question mark.
fn portrait(p: &mut Painter, g: &Game, who: PersonId, x: i32, y: i32, scale: i32) {
    let side = 10 * scale;
    if g.known.get(who).is_some_and(|k| k.face.is_some()) {
        let chip = crate::figures::chip(&crate::figures::of(g, who), crate::figures::seed_of(who));
        let mut px = Vec::with_capacity((side * side) as usize);
        for j in 0..side {
            for i in 0..side {
                px.push(chip.px[((j / scale) * chip.w + i / scale) as usize]);
            }
        }
        p.blit(x, y, side, &px, chip.clear);
    } else {
        p.fill(Rect::new(x, y, side, side), pal::GRASS_ALT);
        let font = Font::proportional();
        font.draw_as(p, x + side / 2 - 2, y + side / 2 - 4, "?", pal::INK, Role::Body);
    }
    p.outline(Rect::new(x, y, side, side), pal::INK);
}

/// What the pointer met while the screen was drawn.
#[derive(Default, Debug)]
pub(crate) struct Hit {
    pub tab: Option<usize>,
    pub paper: Option<usize>,
    pub read: bool,
    pub note: bool,
    pub accept: bool,
    pub close: bool,
    pub sheet: bool,
}

/// Draws the screen with `pane` and answers where the pointer is on it: the same call draws and
/// hit-tests, so a click can never miss what is drawn.
pub(crate) fn paint(p: &mut Painter, g: &Game, theme: &Theme, pointer: Pointer) -> Hit {
    let font = Font::proportional();
    let l = layout(g, &font);
    let world = g.screen.world;
    let input = Input { pointer, nav: Vec::new() };
    let mut desk = Desk::default();
    desk.open_in(1, l.win, world);
    desk.begin(&input, world);
    let title = format!("Notice board of {}", g.sim.world().name);
    let (mut ui, close) = desk.ui(1, p, theme, &font, &input, &title);
    let mut hit = Hit { close, ..Hit::default() };
    let t = *theme;
    // The tabs.
    let labels = tab_labels(g, l.short_tabs);
    let labels: Vec<&str> = labels.iter().map(String::as_str).collect();
    let mut sel = g.board_tab.min(labels.len() - 1);
    if ui.tabs(l.tabs, &labels, &mut sel) {
        hit.tab = Some(sel);
    }
    // The cork.
    let seed = g.sim.world().params.seed;
    cell(0, seed, l.cork.w, l.cork.h, |c| blit(ui.p, l.cork.x, l.cork.y, c));
    let open = g.open_paper().and_then(|i| l.papers.iter().position(|p| p.note == i));
    if l.papers.is_empty() {
        let line = "Nothing is posted here.";
        let w = font.measure_as(line, Role::Body) + 12;
        let r = Rect::new(l.cork.x + (l.cork.w - w) / 2, l.cork.y + 14, w, font.line + 8);
        ui.p.fill(r, pal::PAPER);
        ui.p.outline(r, pal::INK);
        font.draw_as(ui.p, r.x + 6, r.y + 4, line, pal::INK, Role::Body);
    }
    match open {
        Some(k) => {
            let r = sheet(&mut ui, g, &font, &l, &l.papers[k]);
            hit.sheet = ui.clicked(r);
        }
        None => {
            for &(k, r) in &l.shown {
                let paper = &l.papers[k];
                card(&mut ui, g, &font, r, paper, k == l.cursor, seed);
                if ui.clicked(r) {
                    hit.paper = Some(k);
                }
            }
        }
    }
    if l.above && open.is_none() {
        font.draw_as(ui.p, l.cork.x + l.cork.w - 50, l.cork.y + 8, "^ more", pal::PAPER, Role::Body);
    }
    if l.below && open.is_none() {
        font.draw_as(ui.p, l.cork.x + l.cork.w - 50, l.cork.y + l.cork.h - 14, "v more", pal::PAPER, Role::Body);
    }
    // The three actions, told apart: each has its own button and key.
    let mut bar = l.bar;
    let each = (bar.w - 2 * 6) / 3;
    let accepts = matches!(crate::notices::section(g), Section::Work | Section::Requests);
    let on = !l.papers.is_empty();
    let read_r = bar.take_left(each);
    bar.take_left(6);
    let note_r = bar.take_left(each);
    bar.take_left(6);
    let accept_r = bar;
    for (r, label, live) in [(read_r, "Read (E)", on), (note_r, "Note (J)", on), (accept_r, "Accept (T)", on && accepts)] {
        if live {
            if ui.button(r, label) {
                match label {
                    "Read (E)" => hit.read = true,
                    "Note (J)" => hit.note = true,
                    _ => hit.accept = true,
                }
            }
        } else {
            ui.well(r);
            let w = font.measure_as(label, Role::Body);
            font.draw_as(ui.p, r.x + (r.w - w) / 2, r.y + (r.h - 8) / 2, label, t.faint, Role::Body);
        }
    }
    let mut y = l.bar.y + l.bar.h + 3;
    for (k, line) in l.foot.iter().enumerate() {
        let c = if k + 1 == l.foot.len() { t.faint } else { t.ink };
        font.draw_as(ui.p, ui.area.x, y, line, c, Role::Body);
        y += font.line;
    }
    hit
}

/// One paper pinned to the cork: its pin, its category and day, the first words, the author's
/// portrait and name; a mark when it is new, a tick when read, a bookmark when noted.
fn card(ui: &mut pane::Ui, g: &Game, font: &Font, r: Rect, p: &Paper, chosen: bool, seed: u64) {
    cell(if p.read { 2 } else { 1 }, seed ^ p.id as u64, r.w, r.h, |c| blit(ui.p, r.x, r.y, c));
    if chosen {
        ui.p.outline(r.inset(-1), pal::ACCENT);
        ui.p.outline(r.inset(-2), pal::ACCENT);
    }
    cell(3, seed ^ p.id as u64, 6, 6, |c| blit(ui.p, r.x + r.w / 2 - 3, r.y - 3, c));
    let x = r.x + 5;
    let mut y = r.y + 6;
    font.draw_as(ui.p, x, y, p.category, pal::ACCENT, Role::Body);
    let day = font.measure_as(&p.date, Role::Body);
    font.draw_as(ui.p, r.x + r.w - 6 - day, y, &p.date, pal::SHADE, Role::Body);
    y += font.line + 1;
    let lines = font.wrap_as(&p.text, r.w - 10, Role::Body);
    for (k, line) in lines.iter().take(2).enumerate() {
        let more = k == 1 && lines.len() > 2;
        let text = if more { fit(font, &format!("{line} ..."), r.w - 10) } else { line.clone() };
        font.draw_as(ui.p, x, y + k as i32 * font.line, &text, pal::INK, Role::Body);
    }
    let foot = r.y + r.h - 14;
    match p.author {
        Some(a) => {
            portrait(ui.p, g, a, x, foot, 1);
            let name = fit(font, &author_label(g, font, a, r.w - 50), r.w - 56);
            font.draw_as(ui.p, x + 13, foot + 1, &name, pal::SHADE, Role::Body);
        }
        None => {
            font.draw_as(ui.p, x, foot + 1, "The town", pal::SHADE, Role::Body);
        }
    }
    // The marks, at the foot's right end: new, noted, read.
    let mut mx = r.x + r.w - 6;
    let mut mark = |ui: &mut pane::Ui, text: &str, back: u8, ink: u8| {
        let w = font.measure_as(text, Role::Body) + 4;
        mx -= w;
        ui.p.fill(Rect::new(mx, foot, w, 11), back);
        font.draw_as(ui.p, mx + 2, foot + 1, text, ink, Role::Body);
        mx -= 2;
    };
    if p.marked {
        mark(ui, "NEW", pal::ACCENT, pal::PAPER);
    } else if p.noted {
        mark(ui, "J", pal::SHADE, pal::PAPER);
    } else if p.read {
        mark(ui, "ok", pal::PAPER, pal::SHADE);
    }
}

/// A paper open in full over the cork: its words whole, who wrote it and when, what is offered,
/// and what the player has done with it.
fn sheet(ui: &mut pane::Ui, g: &Game, font: &Font, l: &Layout, p: &Paper) -> Rect {
    let seed = g.sim.world().params.seed;
    let r = l.cork.inset(8);
    cell(1, seed ^ p.id as u64, r.w - 2, r.h - 2, |c| blit(ui.p, r.x, r.y, c));
    cell(3, seed ^ p.id as u64, 6, 6, |c| blit(ui.p, r.x + r.w / 2 - 3, r.y - 3, c));
    let inner = r.inset(10);
    let mut y = inner.y;
    font.draw_as(ui.p, inner.x, y, p.category, pal::ACCENT, Role::Heading);
    let day = font.measure_as(&p.date, Role::Body);
    font.draw_as(ui.p, inner.x + inner.w - day, y + 1, &p.date, pal::SHADE, Role::Body);
    y += font.line + 4;
    // Who wrote it.
    let text_x = inner.x + 26;
    match p.author {
        Some(a) => {
            portrait(ui.p, g, a, inner.x, y, 2);
            font.draw_as(ui.p, text_x, y + 2, "Posted by", pal::SHADE, Role::Body);
            let name = fit(font, &author_label(g, font, a, inner.w - 40), inner.w - 30);
            font.draw_as(ui.p, text_x, y + 2 + font.line, &name, pal::INK, Role::Body);
        }
        None => {
            font.draw_as(ui.p, inner.x, y + 2, "Posted by", pal::SHADE, Role::Body);
            font.draw_as(ui.p, inner.x, y + 2 + font.line, "the town", pal::INK, Role::Body);
        }
    }
    y += 24;
    ui.p.fill(Rect::new(inner.x, y, inner.w, 1), pal::SHADE);
    y += 5;
    let standing = g.standing(p);
    let room = ((inner.y + inner.h - y) / font.line - standing.len() as i32 - 1).max(1) as usize;
    let lines = font.wrap_as(&p.text, inner.w, Role::Body);
    for (k, line) in lines.iter().take(room).enumerate() {
        let last = k + 1 == room && lines.len() > room;
        let text = if last { fit(font, &format!("{line} ..."), inner.w) } else { line.clone() };
        font.draw_as(ui.p, inner.x, y + k as i32 * font.line, &text, pal::INK, Role::Body);
    }
    let mut y = inner.y + inner.h - standing.len() as i32 * font.line;
    for s in &standing {
        font.draw_as(ui.p, inner.x, y, s, pal::SHADE, Role::Body);
        y += font.line;
    }
    r
}

/// Draws the screen over the world.
pub(crate) fn draw(frame: &mut platform::Frame, g: &Game) {
    let colors: [platform::Rgb; 64] = std::array::from_fn(|i| frame.palette[i]);
    let theme = Theme::generate(g.sim.world().params.seed, &colors);
    let pointer = if g.pointer.shown { Pointer { x: g.pointer.x, y: g.pointer.y, ..Default::default() } } else { Pointer { x: -1000, y: -1000, ..Default::default() } };
    let mut surface = pane::FrameSurface::new(frame);
    let mut p = Painter::new(&mut surface);
    p.set_clip(g.screen.world);
    paint(&mut p, g, &theme, pointer);
}

/// A left click on the screen: a tab opens its section, a paper is read, a button does its action,
/// the close mark puts the board away.
pub(crate) fn click(g: &mut Game, x: i32, y: i32) {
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
    } else if hit.sheet {
        g.board_view.paper = None;
    } else if let Some(k) = hit.paper {
        g.reading = Some(k);
        g.board_read();
    } else if hit.read {
        g.board_read();
    } else if hit.note {
        g.board_note();
    } else if hit.accept {
        g.board_accept();
    }
}

/// The board's lines for the probe: the screen and its tab, the paper under the cursor, and the
/// papers of the tab. Empty while the board is shut.
#[cfg(feature = "probe")]
pub(crate) fn probe_lines(g: &Game) -> Vec<String> {
    if g.reading.is_none() {
        return Vec::new();
    }
    let section = crate::notices::section(g);
    let papers = g.papers();
    let mut out = vec![format!(
        "board tab={} papers={} cursor={} paper={}",
        tab_title(section, true).to_lowercase(),
        papers.len(),
        g.reading.unwrap_or(0),
        if g.open_paper().is_some() { "open" } else { "shut" },
    )];
    for (k, p) in papers.iter().enumerate() {
        let by = p.author.map_or("the town".to_string(), |a| g.mind_names().seen(a));
        let text: String = p.text.chars().take(60).collect();
        out.push(format!(
            "paper n={k} id={} category={} date=\"{}\" by=\"{by}\" new={} read={} noted={} text=\"{text}\"",
            p.id, p.category.to_lowercase(), p.date, u8::from(p.marked), u8::from(p.read), u8::from(p.noted),
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::screen::Screen;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|a| a.to_string()).collect()
    }

    /// A game at the board, the board open on its first tab, with every paper shown.
    fn at_board() -> Game {
        let mut g = crate::session_old(&crate::parse_options(&args(&["--at", "board", "--board", "12"])), false);
        crate::feed(&mut g, "Z,Z");
        assert!(g.reading.is_some(), "the board is open");
        g
    }

    /// Opens a tab and puts the cursor on the first paper whose note satisfies `want`.
    fn cursor_on(g: &mut Game, tab: usize, want: impl Fn(&town::Note) -> bool) -> usize {
        g.open_tab(tab);
        let k = g.papers().iter().position(|p| want(&g.board.notes[p.note])).expect("such a paper on the board");
        g.reading = Some(k);
        g.board_cursor().unwrap()
    }

    #[test]
    fn tabs_filter_by_category() {
        let mut g = at_board();
        assert_eq!(Section::ALL.map(|s| tab_title(s, false)), ["News and rumours", "Jobs", "Requests", "Market"]);
        let mut seen = 0;
        for (tab, s) in Section::ALL.into_iter().enumerate() {
            g.open_tab(tab);
            assert_eq!(crate::notices::section(&g), s);
            let papers = g.papers();
            let held = g.board.notes.iter().filter(|n| n.section == s).count();
            assert_eq!(papers.len(), held.min(12), "{s:?}: every paper of the section, and only those");
            assert!(papers.iter().all(|p| g.board.notes[p.note].section == s), "{s:?}");
            seen += papers.len();
        }
        assert_eq!(seen, g.board.notes.len(), "the four tabs hold all the papers");
        // Left and Right walk the tabs by key.
        g.open_tab(0);
        crate::feed(&mut g, "Right,Right");
        assert_eq!(g.board_tab, 2);
        crate::feed(&mut g, "Left,Left,Left");
        assert_eq!(g.board_tab, 3);
    }

    #[test]
    fn a_new_notice_is_marked_until_read() {
        let mut g = at_board();
        let marked: Vec<u32> = g.papers().iter().filter(|p| p.marked).map(|p| p.id).collect();
        assert!(marked.len() >= 2, "papers posted lately are marked: {marked:?}");
        let k = g.papers().iter().position(|p| p.marked).unwrap();
        g.reading = Some(k);
        let id = g.papers()[k].id;
        crate::feed(&mut g, "Z");
        let after = g.papers();
        assert!(!after[k].marked && after[k].read, "reading takes the mark away");
        assert_eq!(after.iter().filter(|p| p.marked).count(), marked.len() - 1, "the others keep theirs");
        // Put the board away and come back: what was read stays unmarked, and so does what was looked at.
        crate::feed(&mut g, "X,X");
        assert_eq!(g.reading, None);
        assert_eq!(g.board_view.seen, Some(g.sim.now().day() as u32));
        crate::feed(&mut g, "Z,Z");
        assert!(g.papers().iter().all(|p| p.id != id || !p.marked));
        // A paper posted after the player last looked is marked again.
        let today = g.sim.now().day() as u32;
        let newest = g.board.notes.iter().position(|n| n.section == Section::News).unwrap();
        g.board.notes[newest].day = today + 1;
        g.board.notes[newest].read = false;
        assert!(g.papers().iter().any(|p| p.note == newest && p.marked));
    }

    #[test]
    fn note_writes_the_journal() {
        let mut g = at_board();
        let i = cursor_on(&mut g, 0, |_| true);
        let text = g.board.notes[i].text.clone();
        let (before, page) = (g.diary.len(), g.journal_entries(560).len());
        crate::feed(&mut g, "J");
        let entries = g.journal_entries(560);
        assert_eq!(entries.len(), page + 1);
        let top: String = entries[0].lines.iter().map(|l| l.0.as_str()).collect::<Vec<_>>().join(" ");
        assert!(top.starts_with("From the board") && top.contains(text.split_whitespace().next().unwrap()), "{top}");
        assert!(g.papers().iter().find(|p| p.note == i).unwrap().noted);
        assert!(!g.board.notes[i].read, "noting does not read");
        // Once only.
        crate::feed(&mut g, "J");
        assert_eq!(g.diary.len(), before + 1);
    }

    #[test]
    fn accept_takes_the_job() {
        let mut g = at_board();
        let i = cursor_on(&mut g, 2, |n| matches!(n.source, Source::Request(_)));
        let Source::Request(id) = g.board.notes[i].source else { unreachable!() };
        // Not before reading.
        crate::feed(&mut g, "T");
        assert!(g.life.request(id).unwrap().terms_of(g.player).is_none(), "an unread paper is not taken up");
        crate::feed(&mut g, "Z,T");
        let t = g.life.request(id).unwrap().terms_of(g.player).expect("terms were made");
        assert_eq!(t.answer, Answer::Agree, "the posted reward is offered, and the author takes it");
        assert!(g.request_lines().iter().any(|e| e.iter().any(|(l, _)| l.contains("You agreed"))), "the book's requests page says so");
        // A second time says it is done already and changes nothing.
        crate::feed(&mut g, "T");
        assert_eq!(g.life.request(id).unwrap().terms.len(), 1);
    }

    #[test]
    fn read_note_accept_are_distinct() {
        let mut g = at_board();
        let i = cursor_on(&mut g, 2, |n| matches!(n.source, Source::Request(_)));
        let Source::Request(id) = g.board.notes[i].source else { unreachable!() };
        let state = |g: &Game| (g.board.notes[i].read, g.diary.len(), g.life.request(id).unwrap().terms.len());
        assert_eq!(state(&g), (false, state(&g).1, 0));
        let base = state(&g).1;
        // E reads: the paper is read and open; nothing is written or taken up.
        crate::feed(&mut g, "E");
        assert_eq!(state(&g), (true, base, 0));
        assert!(g.open_paper().is_some());
        // J notes: the journal gains a line; nothing is taken up.
        crate::feed(&mut g, "J");
        assert_eq!(state(&g), (true, base + 1, 0));
        // T accepts: terms are made; the journal does not change.
        crate::feed(&mut g, "T");
        assert_eq!(state(&g), (true, base + 1, 1));
        // Accept is for jobs and requests only: on the news it does nothing.
        let n = cursor_on(&mut g, 0, |_| true);
        let terms = |g: &Game| g.life.requests().iter().map(|r| r.terms.len()).sum::<usize>();
        let before = terms(&g);
        crate::feed(&mut g, "Z,T");
        assert!(g.board.notes[n].read);
        assert_eq!(terms(&g), before);
        assert!(g.toast.as_ref().is_some_and(|(t, _)| t.contains("nothing to take up")), "{:?}", g.toast);
    }

    #[test]
    fn the_screen_stays_in_the_world_at_both_sizes_and_a_paper_goes_back_by_key() {
        for (w, h) in [(960, 540), (640, 480)] {
            let mut g = at_board();
            g.screen = Screen::from_table_at(crate::screen::TABLE, w, h).unwrap();
            crate::feed(&mut g, "Z");
            let l = layout(&g, &Font::proportional());
            let v = g.screen.world;
            let within = |r: Rect| r.x >= v.x && r.y >= v.y && r.x + r.w <= v.x + v.w && r.y + r.h <= v.y + v.h;
            assert!(within(l.win), "{w}x{h}: {:?} in {v:?}", l.win);
            assert!(l.shown.iter().all(|(_, r)| within(*r)));
            assert!(l.shown.iter().any(|(k, _)| *k == l.cursor), "the cursor's paper shows");
        }
        let mut g = at_board();
        crate::feed(&mut g, "Z");
        assert!(g.open_paper().is_some());
        crate::feed(&mut g, "Backspace");
        assert!(g.open_paper().is_none() && g.reading.is_some(), "Backspace puts the paper back on the cork");
        crate::feed(&mut g, "Z,E");
        assert!(g.open_paper().is_none(), "E on an open paper puts it back");
        crate::feed(&mut g, "Z,X");
        assert_eq!(g.reading, None, "Esc puts the board away, an open paper with it");
        assert!(g.open_paper().is_none());
    }

    #[test]
    fn the_author_is_shown_as_the_player_knows_them() {
        let font = Font::proportional();
        let g0 = at_board();
        let mut g = g0;
        let who = g.board.notes.iter().filter_map(|n| n.author).find(|&a| !g.known.named(a)).expect("an unnamed author");
        let first = g.sim.world().person(who).name.split(' ').next().unwrap().to_string();
        assert!(!author_label(&g, &font, who, 40).contains(&first));
        g.known.introduce(who, crate::known::How::Seen, 0);
        assert_eq!(author_label(&g, &font, who, 40), first);
    }

    #[test]
    fn every_tab_and_an_open_paper_draw_inside_the_world() {
        for (w, h) in [(960, 540), (640, 480)] {
            let mut g = at_board();
            g.screen = Screen::from_table_at(crate::screen::TABLE, w, h).unwrap();
            let v = g.screen.world;
            for tab in 0..4 {
                for open in [false, true] {
                    g.open_tab(tab);
                    if open {
                        crate::feed(&mut g, "Z");
                    }
                    let mut frame = platform::Frame::new(w as usize, h as usize);
                    present::palette::apply(&present::palette::PALETTES[0], &mut frame);
                    frame.pixels.fill(250);
                    crate::windows::draw(&mut frame, &g);
                    let outside = (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).filter(|&(x, y)| !v.contains(x, y));
                    assert!(outside.into_iter().all(|(x, y)| frame.pixels[(y * w + x) as usize] == 250), "{w}x{h} tab {tab}");
                    assert!(frame.pixels.iter().any(|&p| p != 250));
                }
            }
        }
    }
}
