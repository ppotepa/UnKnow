//! The teaching mode: the prompt by the ring, the key strip at the foot of the world and a
//! card at each first (the first person met, the first talk, the first board, the first
//! night ...). Packet HINT of the interface brief (`docs/gameplay.md`).
//!
//! Each frame `check` compares the player's state with the last frame's snapshot and fires a
//! card for a first that has not been shown. Cards are counted in frames, drawn in the
//! world for a few seconds and also written to the Hints thread of `Game::lines`. Nothing
//! here is in any hash and no rule reads it; with hints off nothing is drawn and no card is
//! fired.
//!
//! Deviation from the packet: `pane::hints` knows only seven triggers and its state cannot
//! be extended from outside the crate, so the cards and their queue are kept here, in the
//! same manner (a card stays `pane::hints::CARD_FRAMES` frames, one at a time, the rest wait).

use std::cell::RefCell;
use std::collections::VecDeque;

use crate::view::project::{self, Box4};
use crate::game::{Game, Offer, Target};
use crate::lines::{Source, Thread};
use pane::widgets;
use pane::{Font, FrameSurface, Input, Painter, Pointer, Rect, Role, Ui};

/// The height of a key strip of one row; each further row takes `ROW_H` more.
pub(crate) const STRIP_H: i32 = 16;
/// The height of one row of keys (as `pane::widgets::keys_from` draws it).
const ROW_H: i32 = 13;
/// The most rows the key strip takes; a key is never dropped while two rows hold it.
const MAX_ROWS: usize = 2;
/// Frames in half a second: a pulse switches this often.
const HALF_SECOND: u64 = 30;

/// A first, which brings a card.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum First {
    /// The first frames: the coins and the loaf in the pack, and what they are for.
    Purse,
    /// Something other than a stranger is in the ring.
    Target,
    /// A person not yet known by name is in the ring.
    Person,
    GreyBubble,
    Board,
    BoardRead,
    Talk,
    Shop,
    Bought,
    Name,
    Night,
    Hurt,
    Request,
    JournalEntry,
}

/// A card: its text and the widget of the side that pulses while it is up.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Card {
    pub first: First,
    pub text: &'static str,
    pub about: Option<&'static str>,
}

const fn card(first: First, text: &'static str, about: Option<&'static str>) -> Card {
    Card { first, text, about }
}

/// One card per first.
pub(crate) const CARDS: &[Card] = &[
    card(First::Purse, "You have 40 coins and a loaf. Buy at the inn's counter; give the loaf to someone who may be hungry.", None),
    card(First::Target, "The ring shows what you can act on. Press E to act.", None),
    card(First::Person, "You have not met this person. Press E to talk.", Some("people")),
    card(First::GreyBubble, "A grey bubble means someone is saying something you cannot make out yet. Stand closer.", None),
    card(First::Board, "This is the town board. Press E to read what is posted.", None),
    card(First::BoardRead, "What you read is kept in your journal. Press J to look at it.", Some("journal")),
    card(First::Talk, "Type a line and press Enter to say it. Esc folds the chat.", None),
    card(First::Shop, "At the counter, the arrows choose a ware and E buys it. Esc leaves.", None),
    card(First::Bought, "You bought something. Your things are under I.", None),
    card(First::Name, "You learnt a name. The people you know are listed under P.", Some("people")),
    card(First::Night, "It is night. People keep their own hours, and not everyone is about.", None),
    card(First::Hurt, "You are hurt. Rest, and keep away from what hurt you.", None),
    card(First::Request, "Someone asked you for something. It is kept under Requests (R).", Some("requests")),
    card(First::JournalEntry, "A new entry was written. Press J to read your journal.", Some("journal")),
];

/// What the last frame looked like, for the firsts that are a change.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Snap {
    health: u8,
    coins: u32,
    items: u32,
    beliefs: usize,
    named: usize,
}

impl Snap {
    fn of(g: &Game) -> Snap {
        let me = g.player.index();
        let held = &g.soc.goods[me];
        Snap {
            health: g.soc.health[me],
            coins: g.life.coins(&g.soc, g.player),
            items: held.counts.iter().map(|&c| u32::from(c)).sum(),
            beliefs: g.soc.minds.held_of(g.player).len(),
            named: g.known.listed().filter(|(_, a)| a.name.is_some()).count(),
        }
    }
}

/// The cards shown, the one up with its frames left, those waiting, and the last snapshot.
#[derive(Clone, Default, Debug)]
pub(crate) struct Teach {
    shown: Vec<First>,
    queue: VecDeque<First>,
    card: Option<(First, u32)>,
    last: Option<Snap>,
}

fn card_of(f: First) -> &'static Card {
    CARDS.iter().find(|c| c.first == f).expect("every first has a card")
}

impl Teach {
    /// Whether the card of `f` was shown, is up or waits.
    fn has(&self, f: First) -> bool {
        self.shown.contains(&f) || self.queue.contains(&f) || self.card.is_some_and(|(c, _)| c == f)
    }

    /// The card of a first, once: it comes up now or waits behind the one up. None when it
    /// was already shown or waits.
    pub(crate) fn fire(&mut self, f: First) -> Option<&'static Card> {
        if self.has(f) {
            return None;
        }
        if self.card.is_none() {
            self.show(f);
        } else {
            self.queue.push_back(f);
        }
        Some(card_of(f))
    }

    fn show(&mut self, f: First) {
        self.shown.push(f);
        self.card = Some((f, pane::hints::CARD_FRAMES));
    }

    /// Takes the card of `f` away, up or waiting; the next waiting card comes up. It
    /// counts as shown and does not come again.
    fn drop(&mut self, f: First) {
        if self.queue.contains(&f) {
            self.queue.retain(|&q| q != f);
            self.shown.push(f);
        }
        if self.card.is_some_and(|(c, _)| c == f) {
            self.card = None;
            if let Some(next) = self.queue.pop_front() {
                self.show(next);
            }
        }
    }

    /// One frame passes with the card in view.
    fn tick(&mut self) {
        if let Some((_, left)) = &mut self.card {
            *left = left.saturating_sub(1);
            if *left == 0 {
                self.card = None;
                if let Some(next) = self.queue.pop_front() {
                    self.show(next);
                }
            }
        }
    }

    /// The card now up.
    pub(crate) fn card(&self) -> Option<&'static Card> {
        self.card.map(|(f, _)| card_of(f))
    }

    /// True on alternate half-seconds while the card about `widget` is up.
    fn pulses(&self, widget: &str, frame: u64) -> bool {
        self.card().is_some_and(|c| c.about == Some(widget)) && (frame / HALF_SECOND).is_multiple_of(2)
    }
}

/// The firsts that hold now, given the last frame's snapshot and this one's.
fn firsts(g: &Game, before: Option<&Snap>, now: &Snap) -> Vec<First> {
    let mut out = Vec::new();
    let new = |f: First| !g.teach.has(f);
    // Said once, at the start, while the player still carries what it speaks of.
    if new(First::Purse) && now.coins > 0 && g.soc.goods[g.player.index()].count(world::items::Item::Bread) > 0 {
        out.push(First::Purse);
    }
    // While a talk is open, what is in the ring is the person talked to: no card about it.
    match g.target().filter(|_| g.conv.is_none()) {
        Some(Target::Person(who)) if !g.known.recognised(who) => out.push(First::Person),
        Some(Target::Board) => out.push(First::Board),
        Some(_) => out.push(First::Target),
        None => {}
    }
    if new(First::GreyBubble) && g.lines.today().iter().any(|l| l.source == Source::TooFar) {
        out.push(First::GreyBubble);
    }
    if let Some(c) = &g.conv {
        if c.group_id.is_none() {
            out.push(if c.trade { First::Shop } else { First::Talk });
            if !c.trade && new(First::Request) && !g.request_rows(c.who).is_empty() {
                out.push(First::Request);
            }
        }
    } else if g.say.line && new(First::Talk) {
        // The typed line is open: its card says how to say a line.
        out.push(First::Talk);
    }
    if g.reading.is_some() {
        out.push(First::BoardRead);
    }
    if !(6..21).contains(&g.sim.now().hour()) {
        out.push(First::Night);
    }
    if let Some(b) = before {
        if now.named > b.named {
            out.push(First::Name);
        }
        if now.health < b.health {
            out.push(First::Hurt);
        }
        if now.items > b.items && now.coins < b.coins {
            out.push(First::Bought);
        }
        if now.beliefs > b.beliefs {
            out.push(First::JournalEntry);
        }
    }
    out
}

/// One frame of the teaching mode: keeps the snapshot, lets the card up count its frames
/// while it can be seen, and fires the cards of the firsts that hold now. With hints off
/// nothing fires, so a first that comes while they are off is not shown later.
pub(crate) fn check(g: &mut Game) {
    // The marks of what can be acted on follow the player whether or not the hints show.
    crate::hover::tick(g);
    let now = Snap::of(g);
    let before = g.teach.last.replace(now);
    if !g.hints_on {
        return;
    }
    // Once the player talks, the card that says to talk to a stranger has done its work.
    if g.conv.is_some() || g.say.line {
        g.teach.drop(First::Person);
    }
    if !held(g) {
        g.teach.tick();
    }
    for f in firsts(g, before.as_ref(), &now) {
        if let Some(card) = g.teach.fire(f) {
            g.note_line_claim(Thread::Hints, Source::Hint, None, card.text.to_string(), None);
        }
    }
}

/// What is in the ring and what targets offer, as far as one frame has asked.
#[derive(Default)]
struct Ring {
    target: Option<Option<Target>>,
    offers: Vec<(Target, Vec<Offer>)>,
}

thread_local! {
    /// The answers of the frame being drawn; none outside one. View state, in no hash.
    static FRAME: RefCell<Option<Ring>> = const { RefCell::new(None) };
}

/// While it lives, `target` and `offers` answer each question once. The drawer of a frame holds one: it reads the
/// game and changes nothing, so the answers stay true until it is dropped.
pub(crate) struct OnceAFrame(());

pub(crate) fn once_a_frame() -> OnceAFrame {
    FRAME.with(|f| *f.borrow_mut() = Some(Ring::default()));
    OnceAFrame(())
}

impl Drop for OnceAFrame {
    fn drop(&mut self) {
        FRAME.with(|f| *f.borrow_mut() = None);
    }
}

/// `Game::target`, asked once a frame.
pub(crate) fn target(g: &Game) -> Option<Target> {
    if let Some(t) = FRAME.with(|f| f.borrow().as_ref().and_then(|r| r.target)) {
        return t;
    }
    let t = g.target();
    FRAME.with(|f| {
        if let Some(r) = f.borrow_mut().as_mut() {
            r.target = Some(t);
        }
    });
    t
}

/// `Game::offers` of a target, its `allowed` checks run once a frame.
pub(crate) fn offers(g: &Game, t: Target) -> Vec<Offer> {
    if let Some(o) = FRAME.with(|f| f.borrow().as_ref().and_then(|r| r.offers.iter().find(|o| o.0 == t).map(|o| o.1.clone()))) {
        return o;
    }
    let o = g.offers(t);
    FRAME.with(|f| {
        if let Some(r) = f.borrow_mut().as_mut() {
            r.offers.push((t, o.clone()));
        }
    });
    o
}

/// The widgets of the side that pulse now.
pub(crate) fn pulses(g: &Game) -> Vec<&'static str> {
    if !g.hints_on {
        return Vec::new();
    }
    ["people", "requests", "journal", "chat"].into_iter().filter(|w| g.teach.pulses(w, g.age)).collect()
}

/// The strip and the prompt are shown: hints on.
fn shown(g: &Game) -> bool {
    g.hints_on
}

/// The height the key strip takes at the foot of the world, none when it is not shown.
pub(crate) fn strip_height(g: &Game) -> i32 {
    if !shown(g) {
        return 0;
    }
    let font = Font::proportional();
    let pairs = fit_strip(&font, &strip_pairs(g), g.screen.world.w);
    strip_height_of(&font, &pairs, g.screen.world.w)
}

/// The height of a strip of `pairs` in a world `w` wide.
fn strip_height_of(font: &Font, pairs: &[(&str, &str)], w: i32) -> i32 {
    STRIP_H + (strip_rows(font, pairs, w) as i32 - 1) * ROW_H
}

/// Pairs of (key, word) as one line of text: "Arrows choose   E read   Esc close". The
/// words under a window's rows are made from the same pairs as the key strip.
pub(crate) fn words(pairs: &[(&str, &str)]) -> String {
    pairs.iter().map(|(k, d)| format!("{k} {d}")).collect::<Vec<_>>().join("   ")
}

/// The keys that work now, as (key, word), most useful first.
///
/// This is the one place to change when key routing changes (`Game::key_inner`,
/// `Game::key_side` and `focus.rs` decide what a key does; this list must say the same).
/// What is open over the world gives its own keys, the same that are written under its rows.
pub(crate) fn strip_pairs(g: &Game) -> Vec<(&'static str, &'static str)> {
    use crate::focus::Holder;
    let holder = g.focus.holder();
    let open: Option<Vec<(&'static str, &'static str)>> = if let Some(menu) = &g.offer {
        Some(crate::view::offer_keys(offers(g, menu.target).len()))
    } else if let Some(kind) = crate::windows::state(g) {
        Some(crate::windows::keys(g, kind))
    } else if g.winter_cursor().is_some() {
        Some(crate::winter_view::register_keys(g))
    } else if crate::side::composer::talking(g) {
        Some(if holder == Holder::Chat { crate::side::composer::CHAT_KEYS } else { crate::side::composer::KEYS }.to_vec())
    } else {
        None
    };
    if let Some(mut out) = open {
        out.push(("H", "hints"));
        return out;
    }
    // The typed line takes the letters, H among them: only what the line does is named.
    if crate::side::say::typing(g) {
        let mut out = if g.say.editor.text().is_empty() { vec![("Esc", "cancel")] } else { vec![("Enter", "say"), ("Esc", "cancel")] };
        if let Some(who) = crate::side::say::addressee(g) {
            let held = g.offers(Target::Person(who));
            if held.contains(&Offer::Trade) {
                out.push(("/trade", "trade"));
            }
            if held.iter().any(|o| matches!(o, Offer::Give | Offer::GiveBread | Offer::GiveHide | Offer::GiveWood | Offer::GiveHerbs)) {
                out.push(("/give", "give"));
            }
        }
        return out;
    }
    let mut out: Vec<(&'static str, &'static str)> = Vec::new();
    if matches!(holder, Holder::World | Holder::Book | Holder::Chat) {
        out.push(("WASD", "walk"));
        // E acts on the target only when it offers something (in organic play a person may offer nothing).
        let at = target(g);
        if g.typed_talk() && matches!(at, Some(Target::Person(_))) {
            out.push(("E", "talk"));
        } else if at.is_some_and(|t| !offers(g, t).is_empty()) {
            out.push(("E", "act"));
        }
        // In organic normal play T opens the typed line for nobody, whoever is near (`Game::typed_talk`).
        if g.typed_talk() {
            out.push(("T", "say"));
        } else if g.nearest().is_some() {
            out.push(("T", "talk"));
        }
    }
    match holder {
        // In the demo, Tab opens the winter register again (`Game::key_side`).
        Holder::World => {
            out.push(("Tab", if g.winter.is_some() { "register" } else { "side" }));
        }
        Holder::Book => {
            out.push(("Arrows", "move"));
            // Enter uses a thing; the other pages are read.
            if g.book.section == 0 {
                out.push(("Enter", "use"));
            }
            out.push(("Tab", if g.winter.is_some() { "register" } else { "chat" }));
            out.push(("Esc", "back"));
        }
        Holder::Chat => {
            out.push(("Arrows", "scroll"));
            out.push(("Tab", if g.winter.is_some() { "register" } else { "world" }));
            out.push(("Esc", "back"));
        }
        // The composer and a window are open things, answered above.
        Holder::Composer | Holder::Window => {}
    }
    // V folds the side away or brings it back (4G3: the 60 to 40 layout with a fold key).
    // The book letters come before H, so that a narrow world drops them first; H is last.
    if holder == Holder::World {
        out.push(("V", if g.fold { "unfold" } else { "fold" }));
        out.push(("N", "map"));
        out.push(("CIPRJGM", "book"));
    }
    out.push(("H", "hints"));
    out
}

/// How many rows `pairs` take in a world `w` wide, wrapping between pairs as
/// `pane::widgets::keys_from` does.
fn strip_rows(font: &Font, pairs: &[(&str, &str)], w: i32) -> usize {
    let (mut rows, mut x) = (1, 4);
    for (k, d) in pairs {
        let iw = font.measure_as(k, Role::Body) + 8 + 4 + font.measure_as(d, Role::Body);
        if x + iw > w - 4 && x > 4 {
            rows += 1;
            x = 4;
        }
        x += iw + 10;
    }
    rows
}

/// The pairs that fit `MAX_ROWS` rows of a world `w` wide, whole pairs only. Normally all
/// of them; only if two rows cannot hold them the least important (the one just before the
/// last) is dropped, and the last, `H hints`, stays.
pub(crate) fn fit_strip<'a>(font: &Font, pairs: &[(&'a str, &'a str)], w: i32) -> Vec<(&'a str, &'a str)> {
    let mut out = pairs.to_vec();
    while out.len() > 1 && strip_rows(font, &out, w) > MAX_ROWS {
        out.remove(out.len() - 2);
    }
    out
}

/// True while a window, a winter scene or the list of offers is open over the world: a card
/// is held (not drawn, its frames not counted) until they close, so it never covers them.
pub(crate) fn held(g: &Game) -> bool {
    g.offer.is_some() || crate::windows::state(g).is_some() || g.winter_cursor().is_some()
}

/// Draws the prompt, the card and the key strip over the world. `offers` are the keys of
/// what is in the ring, as the focus card words them.
pub(crate) fn draw(frame: &mut platform::Frame, g: &Game, offers: &[(char, String)]) {
    if !shown(g) {
        return;
    }
    let v = crate::winter_view::strip_area(g);
    // What stands over heads, which the card and the prompt keep clear of.
    let mut avoid = if g.teach.card().is_some() || !offers.is_empty() { crate::bubbles::rects(&present::canvas::Canvas::new(frame), g) } else { Vec::new() };
    avoid.extend(crate::minimap::covers(g));
    let (theme, font) = crate::side::frame::look(g, frame);
    let input = Input { pointer: Pointer { x: -1000, y: -1000, ..Default::default() }, nav: Vec::new() };
    let mut surface = FrameSurface::new(frame);
    let mut painter = Painter::new(&mut surface);
    painter.set_clip(v);
    let mut ui = Ui::docked(&mut painter, &theme, &font, &input, v, false);
    let pairs = fit_strip(&font, &strip_pairs(g), v.w);
    let strip_h = strip_height_of(&font, &pairs, v.w);
    let above = Rect::new(v.x, v.y, v.w, (v.h - strip_h).max(0));
    if !offers.is_empty() {
        draw_prompt(&mut ui, g, above, offers, &avoid);
    }
    if let Some(c) = g.teach.card().filter(|_| !held(g)) {
        // under the two buttons in the corner
        let down = crate::audible::audible_rects(g).map_or(0, |r| (r[0].y + r[0].h - v.y - 4).clamp(0, above.h));
        draw_card(&mut ui, Rect::new(above.x, above.y + down, above.w, above.h - down), c.text, &[avoid.as_slice(), &heads(g)].concat());
    }
    widgets::keys_from(&mut ui, Rect::new(v.x, v.y + v.h - strip_h, v.w, strip_h), &pairs);
}

/// The box of a standing figure on the frame, with the sign over the head counted in, so that nothing is laid over a head.
fn figure_box(g: &Game, who: kernel::PersonId) -> Option<Box4> {
    let (x, y, w, h) = project::person_box(g, who)?;
    let sign = project::tile_px(g) / 2;
    Some((x, y - sign, w, h + sign))
}

/// The boxes the prompt keeps clear of, on the frame: the player's figure and head, the figure or
/// thing in the ring, and (given) the bubbles over heads. None when nothing is in the ring.
pub(crate) fn prompt_keep_clear(g: &Game, bubbles: &[Box4]) -> Option<(Box4, Vec<Box4>)> {
    let at = match g.offer.as_ref().map(|m| m.target).or_else(|| target(g))? {
        Target::Person(who) => figure_box(g, who)?,
        other => project::hold(g, crate::hover::goal_of(other))?,
    };
    let mut avoid: Vec<Box4> = figure_box(g, g.player).into_iter().collect();
    avoid.extend_from_slice(bubbles);
    Some((at, avoid))
}

/// The boxes of the heads in the picture, which the prompt and the card cover only when they have no other place.
fn heads(g: &Game) -> Vec<Box4> {
    // who is nowhere near the picture is left out before the dearer question
    let all = (0..=g.player.0).map(kernel::PersonId).filter(|&p| p == g.player || (project::may_show(g, p) && g.with_player(p)));
    all.filter_map(|p| project::person_box(g, p)).map(|(x, y, w, h)| (x, y, w, h / 4)).collect()
}

/// True when a box of the prompt lies over one of these.
fn over(b: Rect, boxes: &[Box4]) -> bool {
    boxes.iter().any(|a| b.x < a.0 + a.2 && a.0 < b.x + b.w && b.y < a.1 + a.3 && a.1 < b.y + b.h)
}

/// The place of the prompt `pw` by `ph` in `r`, beside the thing in the ring `at`: on its right
/// or its left, level with it or at its foot, the first that stays in `r` and covers none of the
/// boxes in `avoid` (the player's head, the bubbles) nor the thing itself. When all do, the least
/// bad is kept: the right, level.
pub(crate) fn prompt_place(r: Rect, at: Box4, pw: i32, ph: i32, avoid: &[Box4]) -> Rect {
    let level = at.1 + (at.3 - ph) / 2;
    let foot = at.1 + at.3 - ph;
    let (right, left) = (at.0 + at.2 + 4, at.0 - 4 - pw);
    let spots = [(right, level), (left, level), (right, foot), (left, foot), (right, at.1 + at.3 + 2), (left, at.1 + at.3 + 2)];
    let overlaps = |(x, y): (i32, i32), a: &Box4| x < a.0 + a.2 + 2 && a.0 < x + pw + 2 && y < a.1 + a.3 + 2 && a.1 < y + ph + 2;
    let inside = |&(x, y): &(i32, i32)| x >= r.x + 2 && y >= r.y + 2 && x + pw <= r.x + r.w - 2 && y + ph <= r.y + r.h - 2;
    let clear = |s: &(i32, i32)| inside(s) && !avoid.iter().any(|a| overlaps(*s, a)) && !overlaps(*s, &at);
    let (x, y) = spots.iter().copied().find(clear).unwrap_or(spots[0]);
    let x = x.clamp(r.x + 2, (r.x + r.w - pw - 2).max(r.x + 2));
    let y = y.clamp(r.y + 2, (r.y + r.h - ph - 2).max(r.y + 2));
    Rect::new(x, y, pw, ph)
}

/// The size of the prompt for these offers: its rows are a key cap and a word.
fn prompt_size(font: &Font, offers: &[(char, String)], r: Rect) -> (i32, i32, Vec<(char, i32, String)>) {
    let max_label = (r.w - 4 - 6 - 6 - 2 - 4).max(0);
    let rows: Vec<(char, i32, String)> = offers
        .iter()
        .map(|(k, d)| {
            let cap = font.measure_as(&k.to_string(), Role::Body) + 8;
            (*k, cap, widgets::fit(font, d, (max_label - cap).max(0)))
        })
        .collect();
    let pw = rows.iter().map(|(_, cap, d)| cap + 4 + font.measure_as(d, Role::Body)).max().unwrap_or(0) + 12;
    (pw, rows.len() as i32 * 13 + 7, rows)
}

/// The prompt of what is in the ring: each action with its key, beside the figure (audit L5:
/// not over the player's head, not over a bubble).
fn draw_prompt(ui: &mut Ui, g: &Game, r: Rect, offers: &[(char, String)], bubbles: &[Box4]) {
    let Some((at, avoid)) = prompt_keep_clear(g, bubbles) else { return };
    let t = *ui.theme;
    let font = ui.font;
    let (pw, ph, rows) = prompt_size(font, offers, r);
    let all = [avoid.as_slice(), &heads(g)].concat();
    let b = Some(prompt_place(r, at, pw, ph, &all)).filter(|&b| !over(b, &all)).unwrap_or_else(|| prompt_place(r, at, pw, ph, &avoid));
    ui.p.fill(b, t.ink);
    ui.p.fill(b.inset(1), t.paper);
    ui.p.fill(Rect::new(b.x + 1, b.y + 1, 3, (b.h - 2).max(0)), t.frame);
    for (i, (k, cap, d)) in rows.iter().enumerate() {
        let y = b.y + 4 + i as i32 * 13;
        ui.key_cap(b.x + 6, y, &k.to_string());
        ui.label(b.x + 6 + cap + 4, y + 2, d, t.ink);
    }
}

/// The place of a card `w` by `h` in `r`: the top left, else the top right, the foot left or the
/// foot right, the first that covers none of the boxes in `avoid`; the top left when all do.
pub(crate) fn card_place(r: Rect, w: i32, h: i32, avoid: &[(i32, i32, i32, i32)]) -> (i32, i32) {
    let spots = [(r.x + 8, r.y + 8), (r.x + r.w - w - 8, r.y + 8), (r.x + 8, r.y + r.h - h - 8), (r.x + r.w - w - 8, r.y + r.h - h - 8)];
    let clear = |&(x, y): &(i32, i32)| !avoid.iter().any(|a| x < a.0 + a.2 + 2 && a.0 < x + w + 2 && y < a.1 + a.3 + 2 && a.1 < y + h + 2);
    spots.iter().copied().find(clear).unwrap_or(spots[0])
}

/// The card, by default top left of `r` and moved aside from the boxes in `avoid`, as pane's hint
/// widget draws it.
fn draw_card(ui: &mut Ui, r: Rect, text: &str, avoid: &[(i32, i32, i32, i32)]) {
    let t = *ui.theme;
    let font = ui.font;
    let cw = (r.w * 55 / 100).clamp(60, 190).min((r.w - 16).max(0));
    let max_lines = ((r.h - 18) / font.line).max(0) as usize;
    if max_lines == 0 || cw < 24 {
        return;
    }
    let mut lines = widgets::wrap2(font, text, cw - 16, cw - 16);
    if lines.len() > max_lines {
        lines.truncate(max_lines);
        if let Some(last) = lines.last_mut() {
            *last = widgets::fit(font, &format!("{last} .."), cw - 16);
        }
    }
    let bh = lines.len() as i32 * font.line + 8;
    let (bx, by) = card_place(r, cw, bh, avoid);
    let b = Rect::new(bx, by, cw, bh);
    ui.p.fill(b, t.ink);
    ui.p.fill(b.inset(1), t.paper);
    ui.p.fill(Rect::new(b.x + 1, b.y + 1, 3, (b.h - 2).max(0)), t.faint);
    for (i, l) in lines.iter().enumerate() {
        ui.label(b.x + 9, b.y + 5 + i as i32 * font.line, l, t.ink);
    }
}

#[cfg(test)]
mod tests;
