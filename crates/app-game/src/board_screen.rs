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
use town::opportunity::{Opportunity, OpportunityId, OpportunityStatus, TaskView};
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
    /// The piece of work the paper stands for, when it is one, with its reward in coins.
    #[allow(dead_code)] // the paper keeps the piece of work it stands for
    pub opp: Option<OpportunityId>,
    pub reward: u32,
    /// Where the work stands, in words, when it is no longer open.
    pub status: Option<String>,
    /// The player follows this piece of work.
    pub tracked: bool,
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
        let opps = self.opportunities();
        self.board.shown(section).into_iter().zip(listing).map(|(i, l)| {
            let n = &self.board.notes[i];
            let opp = town::opportunity::id_of(n).and_then(|id| opps.iter().find(|o| o.id == id));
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
                opp: opp.map(|o| o.id),
                reward: opp.map_or(0, |o| o.reward),
                status: opp.and_then(|o| self.opportunity_status(o)),
                tracked: opp.is_some_and(|o| Some(o.id) == self.tracked),
            }
        }).collect()
    }

    /// Every piece of work the town offers, as one list: the board's notes, the requests, the leader's
    /// tasks and the winter shift (`town::opportunity::listed`; the chain and the shift are the game's).
    pub(crate) fn opportunities(&self) -> Vec<Opportunity> {
        let tasks: Vec<TaskView> = self
            .chain
            .as_ref()
            .map(|c| c.lead.leader.tasks().iter().map(|t| TaskView { id: t.id, author: t.author, wage: t.budget, deadline: t.deadline, state: t.state }).collect())
            .unwrap_or_default();
        let jobs: Vec<town::shift::Job> = self.shift_offer().into_iter().collect();
        town::opportunity::listed(&self.sim, &self.soc, &self.board, &self.life, kernel::CityId::default(), &tasks, &jobs, self.player)
    }

    /// The piece of work the paper under the cursor stands for.
    pub(crate) fn board_opportunity(&self) -> Option<Opportunity> {
        let id = town::opportunity::id_of(&self.board.notes[self.board_cursor()?])?;
        self.opportunities().into_iter().find(|o| o.id == id)
    }

    /// Where a piece of work stands, in words, when it is not open; who took it only when the player
    /// knows their name.
    pub(crate) fn opportunity_status(&self, o: &Opportunity) -> Option<String> {
        match o.status {
            OpportunityStatus::Open => None,
            OpportunityStatus::Taken(_) => Some("taken by you".to_string()),
            OpportunityStatus::TakenByOther(w) if self.known.named(w) => {
                let name = &self.sim.world().person(w).name;
                Some(format!("taken by {}", name.split(' ').next().unwrap_or(name)))
            }
            OpportunityStatus::TakenByOther(_) => Some("taken by someone".to_string()),
            OpportunityStatus::Done => Some("done".to_string()),
            OpportunityStatus::Lapsed => Some("no longer asked".to_string()),
        }
    }

    /// Track: follows the piece of work under the cursor (a line in the status), or stops following it.
    pub(crate) fn board_track(&mut self) {
        let Some(op) = self.board_opportunity() else { return self.say_toast("There is nothing to follow on this paper.".to_string()) };
        if self.tracked == Some(op.id) {
            self.tracked = None;
            self.say_toast("You stop following it.".to_string());
        } else {
            self.tracked = Some(op.id);
            self.say_toast("You follow it; the status shows it.".to_string());
        }
    }

    /// Find author: opens the map page on the issuer's place when the player knows it (the shift's place is
    /// on the paper; a trade seen at work tells where a person works), else says so.
    pub(crate) fn board_find_author(&mut self) {
        let Some(op) = self.board_opportunity() else { return self.say_toast("You do not know where to find them.".to_string()) };
        let works = self.known.get(op.issuer).is_some_and(|a| a.trade.is_some());
        let place = op.place.or_else(|| works.then(|| self.sim.world().person(op.issuer).work));
        let Some(place) = place else { return self.say_toast("You do not know where to find them.".to_string()) };
        if !self.learned.contains(&place) {
            self.learned.push(place);
        }
        self.board_close();
        self.open_section(6);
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
        if let Some(Err(why)) = self.board_opportunity().map(|op| town::opportunity::can_accept(&op, self.player)) {
            return self.say_toast(why.to_string());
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

/// The line of the status for the piece of work the player follows: its first words and its reward.
pub(crate) fn tracked_line(g: &Game) -> Option<String> {
    let id = g.tracked?;
    let op = g.opportunities().into_iter().find(|o| o.id == id)?;
    let words: String = op.text.chars().take(28).collect();
    Some(if op.reward > 0 { format!("Following: {words} ({} coins)", op.reward) } else { format!("Following: {words}") })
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
    if met(g, who) || posted_only(g, who) {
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
    // A face the player has only from the board is marked as posted: a second, different frame.
    if posted_only(g, who) {
        p.outline(Rect::new(x - 1, y - 1, side + 2, side + 2), pal::ACCENT);
    }
}

/// True when the player has met the person themselves (seen or greeted them), not only read of them.
fn met(g: &Game, who: PersonId) -> bool {
    g.known.get(who).is_some_and(|k| k.face.is_some_and(|f| f.how != crate::known::How::Board))
}

/// True when the player has the person only from the board (their face or their name was read there): the
/// portrait is drawn "as posted", in a second frame, and is not that of a personal acquaintance.
pub(crate) fn posted_only(g: &Game, who: PersonId) -> bool {
    use crate::known::How;
    !met(g, who) && g.known.get(who).is_some_and(|k| k.face.is_some_and(|f| f.how == How::Board) || k.name.is_some_and(|f| f.how == How::Board))
}

/// What the pointer met while the screen was drawn.
#[derive(Default, Debug)]
pub(crate) struct Hit {
    pub tab: Option<usize>,
    pub paper: Option<usize>,
    pub read: bool,
    pub note: bool,
    pub accept: bool,
    pub decline: bool,
    pub track: bool,
    pub find: bool,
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
    let each = (bar.w - 5 * 4) / 6;
    let accepts = matches!(crate::notices::section(g), Section::Work | Section::Requests);
    let on = !l.papers.is_empty();
    let acts = [("Read (E)", on), ("Note (J)", on), ("Accept (T)", on && accepts), ("Decline", on && accepts), ("Track", on && accepts), ("Find author", on && accepts)];
    for (k, (label, live)) in acts.into_iter().enumerate() {
        let r = bar.take_left(each);
        if k + 1 < 6 {
            bar.take_left(4);
        }
        if live {
            if ui.button(r, label) {
                match label {
                    "Read (E)" => hit.read = true,
                    "Note (J)" => hit.note = true,
                    "Accept (T)" => hit.accept = true,
                    "Decline" => hit.decline = true,
                    "Track" => hit.track = true,
                    _ => hit.find = true,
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

mod cards;
use cards::{card, sheet};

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
    } else if hit.decline {
        g.board_decline();
    } else if hit.track {
        g.board_track();
    } else if hit.find {
        g.board_find_author();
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
mod tests;
