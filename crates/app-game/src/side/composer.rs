//! The composer of a talk, at the foot of the chat (packet SAY).
//!
//! An open talk leaves the world and the side in view: the chat has the person's (or the
//! group's) thread open, and the composer shows the rows of the talk's current stage as
//! chips with the cursor. Every key still goes to `Game::talk_key`, so the stages, the
//! cursor, Esc stepping back and what a committed line costs in game time are the talk's
//! own (`converse.rs`, `group_conversation.rs`); choosing costs nothing. This module draws
//! the stage, keeps the focus in step with the talk and gives the chat its keys while a
//! talk is open.

use town::item_words::ItemWords;
use crate::converse::{Stage, GROUPS};
use crate::focus::Holder;
use crate::game::Game;
use pane::layout::Placed;
use pane::model::Composer;
use pane::widgets::{self, CHIP_ROW};
use pane::{Font, Rect, Role, Ui};
use platform::Key;

/// The exchanges a talk allows, as the old talk screen counted them.
const EXCHANGES: u8 = 6;
/// The keys that work while the composer has them, as (key, word): the help under the
/// chips and the key strip (`hints::strip_pairs`) both come from here. W and S move the
/// cursor as the arrows do.
pub(crate) const KEYS: &[(&str, &str)] = &[("Arrows", "choose"), ("E", "say"), ("Esc", "back"), ("Tab", "chat")];
/// The keys while the chat has borrowed them during a talk.
pub(crate) const CHAT_KEYS: &[(&str, &str)] = &[("Arrows", "scroll"), ("Tab", "talk"), ("Esc", "back")];
/// The least height left to the chat's lines when the composer grows into them.
const LINES_LEAST: i32 = 24;
/// The least height of the composer laid over the side while a talk is open.
const COMPOSER_LEAST: i32 = 44;

/// True while the open talk is one the composer shows: a talk or a group talk whose keys
/// go to `talk_key`, not a trade or the terms of a request (those are windows over the
/// world, `windows.rs`) and not under the winter register or the board.
pub(crate) fn talking(g: &Game) -> bool {
    g.conv.is_some() && g.winter_cursor().is_none() && g.reading.is_none() && crate::windows::state(g).is_none()
}

/// True while the composer is on show.
fn shown(g: &Game) -> bool {
    talking(g)
}

/// Keeps who holds the keys in step with the talk: the composer takes them when a talk
/// opens in the side (the chat may borrow them), and gives them back to the world when
/// it closes. A thread picked by hand is forgotten once the chat no longer has the keys.
pub(crate) fn sync(g: &mut Game) {
    // A talk takes the keys from the free line; the line is the composer's holder only while
    // no talk is open and the player gave it the keys (`State::line`).
    if talking(g) {
        g.say.line = false;
    }
    match (talking(g), g.focus.holder()) {
        (true, Holder::Composer | Holder::Chat) => {}
        (true, _) => {
            g.focus.give(Holder::Composer);
        }
        (false, Holder::Composer) if g.say.line => {}
        (false, Holder::Composer) => {
            g.focus.give(Holder::World);
        }
        _ => {}
    }
    if g.focus.holder() != Holder::Chat {
        g.side.pick.set(None);
    }
}

/// A key while a talk is open in the side, before the talk sees it. True when it was
/// taken here: Tab moves the keys between the composer and the chat, and while the chat
/// has them its keys scroll, change thread and open a journal entry. Every other key goes
/// on to the talk as it always has, so a talk plays the same with either layout.
pub(crate) fn key(g: &mut Game, key: Key, down: bool) -> bool {
    sync(g);
    if !shown(g) || key == Key::Hints {
        return false;
    }
    match g.focus.holder() {
        Holder::Chat => {
            if down {
                match key {
                    Key::Up | Key::Down | Key::Left | Key::Right => super::chat_cursor(g, key),
                    Key::Confirm => super::chat_confirm(g),
                    Key::Cancel | Key::Menu => {
                        g.focus.give(Holder::Composer);
                    }
                    _ => {}
                }
            }
            true
        }
        _ if key == Key::Menu => {
            if down {
                g.focus.give(Holder::Chat);
            }
            true
        }
        _ => false,
    }
}

/// What the composer asks at the talk's current stage.
fn question(g: &Game) -> String {
    let Some(c) = &g.conv else { return String::new() };
    if c.group_id.is_some() {
        return match c.stage {
            Stage::Act => "Who do you want to address?",
            Stage::Topic => "What do you want to share?",
            Stage::Tone => "Who may hear it?",
            _ => "Your options",
        }
        .to_string();
    }
    match c.stage {
        Stage::Group => "You:".to_string(),
        Stage::Act => format!("You: {} ...", GROUPS[c.group].0.to_lowercase()),
        Stage::Topic => format!("You: {} ... about what?", c.act.name()),
        Stage::Tone => format!("You: {} ... how?", c.act.name()),
        Stage::Over => "The talk is over.".to_string(),
        Stage::Wares => format!("You have {} coins. Buy or sell:", g.life.coins(&g.soc, g.player)),
        Stage::Bid => c.deal.map_or(String::new(), |d| format!("You: the {} ... for how much?", d.item.name())),
        Stage::Terms => "You: I will do it ... for how much?".to_string(),
    }
}

/// The one small line over the question: how far the talk has gone and who overheard the
/// last exchange, worded as the character knows them. A group shows the people in it.
pub(crate) fn note(g: &Game) -> String {
    let Some(c) = &g.conv else { return String::new() };
    let names = g.mind_names();
    if let Some(id) = c.group_id {
        let members: Vec<String> = g
            .group_conversation_here()
            .filter(|(here, _)| *here == id)
            .map(|(_, m)| m.into_iter().map(|p| if p == g.player { "you".to_string() } else { names.seen(p) }).collect())
            .unwrap_or_default();
        return if members.is_empty() { "A group conversation".to_string() } else { format!("A group: {}", members.join(", ")) };
    }
    let mut out = format!("Exchange {} of {EXCHANGES}", c.talk.exchanges());
    // How the person addressed is waiting, in words only (packet LIVE).
    if let Some(w) = g.life.waiting().filter(|w| w.who == c.who) {
        out = format!("{} {out}", town::wait::sign(w.mood));
    }
    if !c.overheard.is_empty() {
        let who: Vec<String> = c.overheard.iter().map(|&p| names.seen(p)).collect();
        out.push_str(&format!(" - overheard by {}", who.join(", ")));
    }
    out
}

/// The labels of the rows of the current stage, as `Game::menu` gives them.
fn labels(g: &Game) -> Vec<String> {
    g.menu().into_iter().map(|r| r.label).collect()
}

/// The note wrapped to a composer `w` wide: every word of it, none cut.
fn note_lines(g: &Game, font: &Font, w: i32) -> Vec<String> {
    font.wrap_as(&note(g), (w - 12).max(1), Role::Body)
}

/// The question wrapped to a composer `w` wide, leaving room for the count of the row on
/// its first line: every word of it, none cut.
fn question_lines(g: &Game, font: &Font, w: i32) -> Vec<String> {
    let room = (w - 12).max(1);
    let n = g.menu().len();
    let cursor = g.conv.as_ref().map_or(0, |c| c.cursor);
    let count = if n > 1 { format!("{}/{n}", cursor.min(n - 1) + 1) } else { String::new() };
    let count_w = if count.is_empty() { 0 } else { font.measure_as(&count, Role::Body) + 6 };
    let mut out = font.wrap_as(&question(g), (room - count_w).max(1), Role::Body);
    if out.is_empty() {
        out.push(String::new());
    }
    out
}

/// The height of the head: the note's lines and the question's.
fn head_h(font: &Font, notes: usize, asks: usize) -> i32 {
    3 + (notes + asks) as i32 * font.line
}

/// What the chips' part needs besides the chips: the rule over them, the margin and the
/// help under them, as `widgets::composer` places them.
fn body_extra(font: &Font) -> i32 {
    1 + 3 + font.line + 1
}

/// The width `widgets::composer` lays its chips out in, for a composer `w` wide.
fn chip_w(w: i32) -> i32 {
    w - 4 - 6
}

/// The height the composer would like at a width: the head and every row of chips.
fn wanted(g: &Game, font: &Font, w: i32) -> i32 {
    let rows = widgets::composer_rows(font, &labels(g), chip_w(w)).len() as i32;
    head_h(font, note_lines(g, font, w).len(), question_lines(g, font, w).len()) + body_extra(font) + rows * CHIP_ROW
}

/// While a talk is in the side, the composer shows its rows. In a table with a `composer` node
/// it grows upward into the chat's lines as far as its rows need, leaving the lines at least
/// `LINES_LEAST` pixels, when the lines stand right above it. In the docked table
/// (`screen::TABLE`), where the chat is a dock along the foot of the window, the composer is
/// laid over the foot of the side, as high as its rows need (not past three quarters of the
/// side), and the chat's dock stays in view. Gives the composer's rectangle.
pub(crate) fn place(g: &Game, font: &Font, placed: &mut [Placed]) -> Option<Rect> {
    if !shown(g) {
        return None;
    }
    let Some(ci) = placed.iter().position(|p| p.id == "composer") else {
        let side = placed.iter().find(|p| p.id == "side")?.rect;
        let h = wanted(g, font, side.w).max(COMPOSER_LEAST).min(side.h * 3 / 4).min(side.h);
        return Some(Rect::new(side.x, side.y + side.h - h, side.w, h));
    };
    let c = placed[ci].rect;
    let want = wanted(g, font, c.w);
    if let Some(li) = placed.iter().position(|p| p.id == "lines") {
        let l = placed[li].rect;
        let above = l.x == c.x && l.w == c.w && l.y + l.h == c.y;
        let grow = (want - c.h).clamp(0, (l.h - LINES_LEAST).max(0));
        if above && grow > 0 {
            placed[li].rect = Rect::new(l.x, l.y, l.w, l.h - grow);
            placed[ci].rect = Rect::new(c.x, c.y - grow, c.w, c.h + grow);
        }
    }
    Some(placed[ci].rect)
}

/// The options that show in `rows_max` rows of chips: whole rows, the cursor's among them.
/// Gives the first and one past the last index.
fn window(font: &Font, options: &[String], chosen: usize, w: i32, rows_max: usize) -> (usize, usize) {
    let rows = widgets::composer_rows(font, options, w);
    if options.is_empty() || rows.len() <= rows_max.max(1) {
        return (0, options.len());
    }
    let at = rows.iter().position(|r| r.iter().any(|c| c.0 == chosen)).unwrap_or(0);
    let keep = rows_max.max(1);
    let first = at.saturating_sub(keep - 1).min(rows.len() - keep);
    let start = rows[first].first().map_or(0, |c| c.0);
    let end = rows[first + keep - 1].last().map_or(options.len(), |c| c.0 + 1);
    (start, end)
}

/// The help that fits a composer `w` wide: all the keys of `KEYS`, then the same set
/// closer together, then fewer of them (the first ones, which matter most).
fn help(font: &Font, w: i32) -> String {
    let room = (w - 4) - 8;
    let close = |n: usize| KEYS[..n].iter().map(|(k, d)| format!("{k} {d}")).collect::<Vec<_>>().join("  ");
    let mut helps = vec![crate::hints::words(KEYS), close(KEYS.len())];
    helps.extend((1..KEYS.len()).rev().map(close));
    helps.iter().find(|h| font.measure_as(h, Role::Body) <= room).unwrap_or(&helps[helps.len() - 1]).clone()
}

/// The chips' model in the part `body` of the composer: the options that fit, the cursor
/// among them, the help. Also gives the first option shown, to read a click back.
pub(crate) fn model(g: &Game, font: &Font, body: Rect) -> (Composer, usize) {
    let all = labels(g);
    let chosen = g.conv.as_ref().map_or(0, |c| c.cursor).min(all.len().saturating_sub(1));
    let rows_max = ((body.h - body_extra(font)) / CHIP_ROW).max(1) as usize;
    let (start, end) = window(font, &all, chosen, chip_w(body.w), rows_max);
    let m = Composer { options: all[start..end].to_vec(), chosen: chosen.saturating_sub(start), hint: help(font, body.w) };
    (m, start)
}

/// The part of the composer `r` under its head, where the chips are.
fn body_of(g: &Game, font: &Font, r: Rect) -> Rect {
    let head = head_h(font, note_lines(g, font, r.w).len(), question_lines(g, font, r.w).len());
    Rect::new(r.x, r.y + head, r.w, (r.h - head).max(0))
}

/// Draws the composer of the open talk in `r` and nowhere else: the note, the question
/// (with where the cursor stands among many rows), the chips and the help. Gives the
/// index of the row a click chose, if any.
pub(crate) fn draw(ui: &mut Ui, r: Rect, g: &Game, focused: bool) -> Option<usize> {
    let old = ui.p.set_clip(r);
    let t = *ui.theme;
    let font = ui.font;
    ui.p.fill(r, t.paper);
    ui.p.fill(Rect::new(r.x + 2, r.y, (r.w - 4).max(0), 1), t.frame);
    let x = r.x + 6;
    let notes = note_lines(g, font, r.w);
    for (i, l) in notes.iter().enumerate() {
        ui.label(x, r.y + 3 + i as i32 * font.line, l, t.faint);
    }
    let qy = r.y + 3 + notes.len() as i32 * font.line;
    let n = g.menu().len();
    let cursor = g.conv.as_ref().map_or(0, |c| c.cursor);
    let count = if n > 1 { format!("{}/{n}", cursor.min(n - 1) + 1) } else { String::new() };
    for (i, l) in question_lines(g, font, r.w).iter().enumerate() {
        font.draw_as(ui.p, x, qy + i as i32 * font.line, l, t.ink, Role::Heading);
    }
    if !count.is_empty() {
        ui.label(r.x + r.w - 6 - font.measure_as(&count, Role::Body), qy, &count, t.faint);
    }
    let body = body_of(g, font, r);
    let (m, start) = model(g, font, body);
    let choice = widgets::composer(ui, body, &m, false);
    if focused {
        // The mark of the widget with the keys, over the whole composer (`widgets::key_mark`).
        ui.p.fill(Rect::new(r.x, r.y, 3.min(r.w), r.h), t.accent);
        ui.p.fill(Rect::new(r.x, r.y, r.w, 2.min(r.h)), t.accent);
    }
    ui.p.set_clip(old);
    match choice {
        widgets::Choice::Option(i) => Some(start + i),
        _ => None,
    }
}

/// The row a click at (x, y) chooses in the composer drawn in `r`: found by drawing it
/// once more, off screen, with the click, so the click hits exactly what was drawn.
pub(crate) fn hit(g: &Game, r: Rect, x: i32, y: i32) -> Option<usize> {
    let f = g.screen.frame;
    let mut scratch = platform::Frame::new(f.w.max(1) as usize, f.h.max(1) as usize);
    let theme = pane::Theme::generate(g.sim.world().params.seed, &present::palette::PALETTES[0].colors);
    let font = Font::proportional();
    let input = pane::Input { pointer: pane::Pointer { x, y, down: false, pressed: true, released: true, wheel: 0 }, nav: Vec::new() };
    let mut surface = pane::FrameSurface::new(&mut scratch);
    let mut painter = pane::Painter::new(&mut surface);
    painter.set_clip(r);
    let mut ui = Ui::docked(&mut painter, &theme, &font, &input, r, false);
    draw(&mut ui, r, g, false)
}

#[cfg(test)]
mod tests {
    use know::fx::GistForms;
    use super::*;
    use crate::lines::{Source, Thread};
    use crate::screen::Screen;
    use pane::{FrameSurface, Input, Painter, Pointer, Theme};
    use present::canvas::Canvas;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|a| a.to_string()).collect()
    }

    fn split() -> Screen {
        Screen::from_table_at(crate::screen::TABLE, 960, 540).unwrap()
    }

    /// The same table at a smaller frame.
    fn small() -> Screen {
        Screen::from_table_at(crate::screen::TABLE, 640, 480).unwrap()
    }

    /// The baseline's talk shots: the register's rows down to a person, then into the talk.
    const TALK: &str = "Down,Down,Down,Down,Down,Down,Down,Down,Z,Z,Z";
    const REPLY: &str = "Down,Down,Down,Down,Down,Down,Down,Down,Z,Z,Z,Z,Z,Z";

    /// Plays keys one at a time, drawing each frame as the game shows it in between.
    fn played(list: &[&str], keys: &str, chosen: Screen) -> Game {
        let mut g = crate::session(&crate::parse_options(&args(list)), false);
        let mut frame = platform::Frame::new(chosen.frame.w as usize, chosen.frame.h as usize);
        g.screen = chosen;
        for token in keys.split(',') {
            crate::feed(&mut g, token);
            crate::view::game(&mut Canvas::new(&mut frame), &g);
            crate::side::draw(&mut frame, &g);
        }
        g
    }

    #[test]
    fn every_demo_script_of_the_baseline_gives_the_same_digest_at_two_frame_sizes() {
        let evening = [
            "choose:Wait,choose:Dawn,choose:Finish",
            "choose:Bread,choose:Wait,choose:Dawn,choose:Finish",
            "choose:Rent,choose:Wait,choose:Dawn,choose:Finish",
            "choose:Ask,choose:Share,choose:Sponsor,choose:Wait,choose:Dawn,choose:Finish",
            "choose:Promise,choose:Wait,choose:Dawn,choose:Finish",
            "Right:40,Down:20,Wait:300,Left:30,choose:Wait,choose:Dawn,choose:Finish",
        ];
        for seed in ["2", "127"] {
            let rows = evening.iter().map(|s| ("evening", *s)).chain([("week", evening[0])]);
            for (mode, script) in rows {
                let o = crate::parse_options(&args(&["--seed", seed, "--demo", mode, "--scenario", script]));
                let run = |s: Screen| crate::try_play_in(&o, s).expect("scripted play");
                let (a, b) = (run(split()), run(small()));
                assert_eq!(a.hash(), b.hash(), "{seed} {mode} {script}");
                assert_eq!(a.winter_summary(), b.winter_summary(), "{seed} {mode} {script}");
            }
        }
    }

    #[test]
    fn a_talk_by_the_keys_of_the_shots_gives_the_same_state_at_two_frame_sizes() {
        let demo = ["--seed", "1", "--demo", "evening"];
        let a = played(&demo, REPLY, split());
        let b = played(&demo, REPLY, small());
        assert!(a.conv.is_some() && b.conv.is_some(), "the keys reach a talk");
        assert_eq!(a.hash(), b.hash());
        assert_eq!(a.sim.now(), b.sim.now());
        // The talk is in the side, with the world beside it.
        assert!(shown(&a) && shown(&b));
        assert_eq!(a.focus.holder(), Holder::Composer);
        assert_eq!(b.focus.holder(), Holder::Composer);
    }

    #[test]
    fn a_group_talk_gives_the_same_state_at_two_frame_sizes() {
        use crate::game::Offer;
        let tap = |g: &mut Game, k: Key| {
            g.key(k, true);
            g.key(k, false);
        };
        // As the group conversation's own test plays it: listen, join, address, share, leave.
        let run = |s: Screen| {
            let mut g = Game::start(&world::Params { seed: 122, size: 44, people: 16, ..world::Params::default() }, 32, crate::journal::Journal::off());
            g.life.enable_group_conversations();
            g.catch_up_town(6 * 3600 + 70 * 60);
            g.place_player("board");
            g.screen = s;
            let claim = g.hunt_claim();
            let now = g.sim.now();
            g.soc.minds.learn(g.player, know::fx::Belief {
                claim, confidence: kernel::Unit::ONE, evidence: world::Evidence::Own, teller: None, via: None,
                hops: 0, acquired: now, worn: 0,
            });
            let target = g.target().expect("the group and its board are in reach");
            tap(&mut g, Key::Confirm);
            let listen = g.offers(target).iter().position(|o| *o == Offer::Listen).expect("Listen is offered");
            for _ in 0..listen {
                tap(&mut g, Key::Down);
            }
            tap(&mut g, Key::Confirm);
            assert!(g.conv.as_ref().is_some_and(|c| c.group_id.is_some()), "the group opens");
            assert!(shown(&g), "a group talk is in the side");
            for k in [Key::Down, Key::Confirm, Key::Down, Key::Confirm, Key::Confirm] {
                tap(&mut g, k);
            }
            let row = g.menu().iter().position(|r| matches!(&r.pick, crate::converse::Pick::GroupClaim(f) if *f.gist() == claim)).expect("the claim is a row");
            for _ in 0..row {
                tap(&mut g, Key::Down);
            }
            tap(&mut g, Key::Confirm);
            tap(&mut g, Key::Confirm);
            let id = g.conv.as_ref().and_then(|c| c.group_id).expect("still in the group");
            assert!(g.lines.in_thread(Thread::Group(id)).any(|l| l.source == Source::Said), "the player's turn is a line of the group's thread");
            assert_eq!(super::super::chat::open_thread(&g), Thread::Group(id));
            tap(&mut g, Key::Cancel);
            assert!(g.conv.is_none());
            (g.hash(), g.sim.now())
        };
        assert_eq!(run(split()), run(small()));
    }

    #[test]
    fn esc_at_the_first_stage_takes_leave_and_the_reply_lands_in_the_thread() {
        let demo = ["--seed", "1", "--demo", "evening"];
        let mut g = played(&demo, TALK, split());
        let who = g.conv.as_ref().expect("a talk").who;
        assert_eq!(g.conv.as_ref().unwrap().stage, Stage::Group);
        // The greeting's reply is the newest line of the person's thread, which the chat has open.
        let chat = super::super::chat::model(&g);
        assert_eq!(super::super::chat::open_thread(&g), Thread::Person(who));
        let line = &g.conv.as_ref().unwrap().line;
        assert_eq!(chat.opened().lines.last().map(|l| &l.text), Some(line));
        let before = g.lines.in_thread(Thread::Person(who)).count();
        let exchanges = g.conv.as_ref().unwrap().talk.exchanges();
        crate::feed(&mut g, "X");
        let c = g.conv.as_ref().expect("the leave-taking is answered first");
        assert_eq!(c.stage, Stage::Over);
        assert_eq!(c.talk.exchanges(), exchanges + 1);
        let new: Vec<_> = g.lines.in_thread(Thread::Person(who)).skip(before).collect();
        assert!(new.iter().any(|l| l.source == Source::Heard && l.text == c.line), "{new:?}");
        crate::feed(&mut g, "X");
        assert!(g.conv.is_none());
        assert_eq!(g.focus.holder(), Holder::World);
    }

    #[test]
    fn tab_lends_the_chat_the_keys_and_the_talk_waits() {
        let demo = ["--seed", "1", "--demo", "evening"];
        let mut g = played(&demo, TALK, split());
        let cursor = g.conv.as_ref().unwrap().cursor;
        crate::feed(&mut g, "Tab");
        assert_eq!(g.focus.holder(), Holder::Chat);
        crate::feed(&mut g, "Down,Up,Right");
        assert_eq!(g.conv.as_ref().unwrap().cursor, cursor, "the chat's keys do not move the talk");
        assert!(g.side.pick.get().is_some());
        crate::feed(&mut g, "Esc");
        assert_eq!(g.focus.holder(), Holder::Composer);
        assert!(g.side.pick.get().is_none());
        crate::feed(&mut g, "Down");
        assert_eq!(g.conv.as_ref().unwrap().cursor, cursor + 1);
    }

    /// Draws the composer alone into a frame filled with a sentinel.
    fn drawn(g: &Game, frame_size: (i32, i32), r: Rect) -> platform::Frame {
        let mut frame = platform::Frame::new(frame_size.0 as usize, frame_size.1 as usize);
        present::palette::apply(&present::palette::PALETTES[0], &mut frame);
        frame.pixels.fill(250);
        let colors: [platform::Rgb; 64] = std::array::from_fn(|i| frame.palette[i]);
        let theme = Theme::generate(1, &colors);
        let font = Font::proportional();
        let input = Input { pointer: Pointer { x: -1000, y: -1000, ..Default::default() }, nav: Vec::new() };
        let mut surface = FrameSurface::new(&mut frame);
        let mut painter = Painter::new(&mut surface);
        let mut ui = Ui::docked(&mut painter, &theme, &font, &input, Rect::new(0, 0, frame_size.0, frame_size.1), false);
        draw(&mut ui, r, g, true);
        frame
    }

    #[test]
    fn the_composer_draws_only_inside_its_rectangle_and_shows_the_cursor() {
        let demo = ["--seed", "1", "--demo", "evening"];
        let font = Font::proportional();
        // The first stage, the acts of "Tell" and its long list of topics.
        for keys in [TALK, "Down,Down,Down,Down,Down,Down,Down,Down,Z,Z,Z,Down,Z", "Down,Down,Down,Down,Down,Down,Down,Down,Z,Z,Z,Down,Z,Z"] {
            let mut g = played(&demo, keys, split());
            assert!(talking(&g), "{keys}");
            let n = g.menu().len();
            for (w, h) in [(640, 480), (960, 540), (1280, 720)] {
                g.screen = Screen::from_table_at(crate::screen::TABLE, w, h).unwrap();
                let mut placed = crate::screen::solve(g.screen.table, g.screen.frame).unwrap();
                let r = place(&g, &font, &mut placed).expect("the composer shows");
                let side = g.screen.side;
                assert!(side.contains(r.x, r.y) && side.contains(r.x + r.w - 1, r.y + r.h - 1), "{w}x{h}: the composer lies in the side");
                let dock = g.screen.dock.expect("the table has a dock");
                assert!(r.y + r.h <= dock.y, "{w}x{h}: the dock stays in view");
                for cursor in [0, n / 2, n - 1] {
                    g.conv.as_mut().unwrap().cursor = cursor;
                    let f = drawn(&g, (w, h), r);
                    for y in 0..h {
                        for x in 0..w {
                            if !r.contains(x, y) {
                                assert_eq!(f.pixels[(y * w + x) as usize], 250, "{keys} {w}x{h}: drawn at {x},{y}");
                            }
                        }
                    }
                    let body = body_of(&g, &font, r);
                    let (m, start) = model(&g, &font, body);
                    assert_eq!(start + m.chosen, cursor, "{keys} {w}x{h}: the cursor's row shows");
                    let shown = widgets::composer_rows(&font, &m.options, chip_w(r.w)).len() as i32;
                    assert!(body_extra(&font) + shown * CHIP_ROW <= body.h, "{keys} {w}x{h}: {shown} rows in {}", body.h);
                    if r.h >= wanted(&g, &font, r.w) {
                        assert_eq!(m.options.len(), n, "{keys} {w}x{h}: every row shows when there is room");
                    }
                    assert!(font.measure_as(&m.hint, Role::Body) <= body.w - 12, "{keys} {w}x{h}: the help fits");
                }
            }
        }
    }

    #[test]
    fn the_notes_and_the_question_wrap_whole_at_the_side_widths() {
        let font = Font::proportional();
        let mut g = played(&["--seed", "2", "--demo", "evening"], TALK, small());
        g.conv.as_mut().unwrap().overheard = (0..4).map(kernel::PersonId).collect();
        for w in [256, 384, 512] {
            let words = |ls: &[String]| ls.join(" ").split_whitespace().map(str::to_string).collect::<Vec<_>>();
            let note_words: Vec<String> = note(&g).split_whitespace().map(str::to_string).collect();
            assert_eq!(words(&note_lines(&g, &font, w)), note_words, "{w}: the note is whole");
            let ask: Vec<String> = question(&g).split_whitespace().map(str::to_string).collect();
            assert_eq!(words(&question_lines(&g, &font, w)), ask, "{w}: the question is whole");
            for l in note_lines(&g, &font, w).iter().chain(question_lines(&g, &font, w).iter()) {
                assert!(!l.ends_with("..") && font.measure_as(l, Role::Body) <= w - 12, "{w}: {l}");
            }
        }
    }

    #[test]
    fn the_chat_changes_thread_and_a_line_with_a_claim_opens_its_journal_entry() {
        let tap = |g: &mut Game, k: Key| {
            g.key(k, true);
            g.key(k, false);
        };
        let mut g = Game::new(&world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() }, 32);
        g.sim.advance(6 * 3600);
        g.screen = Screen::from_table(crate::screen::TABLE).unwrap();
        let claim = g.hunt_claim();
        let now = g.sim.now();
        g.soc.minds.learn(g.player, know::fx::Belief {
            claim, confidence: kernel::Unit::ONE, evidence: world::Evidence::Own, teller: None, via: None,
            hops: 0, acquired: now, worn: 0,
        });
        let who = kernel::PersonId(1);
        g.note_line(Thread::Person(who), Source::Heard, Some(who), "They say the boar is dead.".into(), Some(claim));
        g.note_line(Thread::Board, Source::Read, None, "A note.".into(), None);
        tap(&mut g, Key::Menu);
        tap(&mut g, Key::Menu);
        assert_eq!(g.focus.holder(), Holder::Chat);
        assert_eq!(super::super::chat::open_thread(&g), Thread::Board);
        // Enter on a thread whose lines carry no claim does nothing.
        tap(&mut g, Key::Confirm);
        assert_eq!(g.focus.holder(), Holder::Chat);
        tap(&mut g, Key::Left);
        assert_eq!(super::super::chat::open_thread(&g), Thread::Person(who));
        tap(&mut g, Key::Right);
        tap(&mut g, Key::Right);
        assert_eq!(super::super::chat::open_thread(&g), Thread::Hints);
        tap(&mut g, Key::Right);
        assert_eq!(super::super::chat::open_thread(&g), Thread::Here, "round again");
        tap(&mut g, Key::Right);
        tap(&mut g, Key::Confirm);
        assert_eq!(g.focus.holder(), Holder::Book);
        assert_eq!(super::super::book::tab(&g), 4);
        assert_eq!(g.focus.row, 0, "the newest belief is the journal's first entry");
        assert_eq!(g.side.pick.get(), None, "the picked thread is forgotten with the keys");
    }
}
