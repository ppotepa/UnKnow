//! Draws a play session: the world in solids (`stage`), and over it, in pixels of the frame, what belongs to the
//! interface. Where a place of the world is on the frame is `project`'s to say. Reads the game, never changes it but for
//! the drawing's own memory.

use crate::game::{Game, Target};
use kernel::PersonId;
use present::canvas::Canvas;
use present::palette as pal;
use present::ui;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use world::{Activity, Expression, PlaceKind};

mod compose;
mod dark;
mod flat;
mod marks;
mod pick;
pub(crate) mod project;
mod signs;
mod sky;
mod stage;
mod zoom;
pub(crate) use compose::sky_of;
pub(crate) use signs::{sign_box, sign_height};
pub(crate) use stage::{burns, Stage};
pub(crate) use zoom::ZOOM_MAX;

/// Whether the parts of a frame are timed: only the frame bench switches it on.
static TIMED: AtomicBool = AtomicBool::new(false);
/// Microseconds and calls of each timed part since the timing was switched on.
static PARTS: Mutex<BTreeMap<&'static str, (u64, u64)>> = Mutex::new(BTreeMap::new());

/// Runs `f`, and while the bench times the parts of a frame adds its time and one call under `name`.
pub(crate) fn span<T>(name: &'static str, f: impl FnOnce() -> T) -> T {
    if !TIMED.load(Ordering::Relaxed) {
        return f();
    }
    let from = std::time::Instant::now();
    let out = f();
    let us = from.elapsed().as_micros() as u64;
    if let Ok(mut parts) = PARTS.lock() {
        let part = parts.entry(name).or_default();
        *part = (part.0 + us, part.1 + 1);
    }
    out
}

/// Switches the timing of the parts on, from nothing, or off.
pub(crate) fn time_parts(on: bool) {
    if let Some(mut parts) = PARTS.lock().ok().filter(|_| on) {
        parts.clear();
    }
    TIMED.store(on, Ordering::Relaxed);
}

/// The parts timed so far: name, microseconds, calls.
pub(crate) fn parts() -> Vec<(&'static str, u64, u64)> {
    PARTS.lock().map_or_else(|_| Vec::new(), |p| p.iter().map(|(&name, &(us, calls))| (name, us, calls)).collect())
}

fn percent(value: kernel::Unit) -> u32 {
    value.0 as u32 * 100 / 65535
}

/// A small sign over the head, in the manner of handheld RPGs, so that a mood
/// reads from across the screen where a face of a dozen pixels does not.
/// Each byte is a row, the left pixel in the high bit. A neutral face gets none.
pub(crate) fn mark(expression: Expression) -> Option<&'static [u8; 8]> {
    match expression {
        // A note: humming.
        Expression::Content => Some(&[0x0E, 0x0B, 0x08, 0x08, 0x38, 0x78, 0x30, 0x00]),
        Expression::Neutral => None,
        // An exclamation mark.
        Expression::Worried => Some(&[0x18, 0x18, 0x18, 0x18, 0x18, 0x00, 0x18, 0x00]),
        // A bolt.
        Expression::Angry => Some(&[0x0C, 0x18, 0x30, 0x7E, 0x0C, 0x18, 0x30, 0x00]),
        // A question mark.
        Expression::Wary => Some(&[0x3C, 0x66, 0x06, 0x0C, 0x18, 0x00, 0x18, 0x00]),
    }
}

/// What belongs to the interface and lies over the world, in pixels of the frame: the flat pictures, the marks, words
/// over heads, panels, lists. In the dark of a passage nothing of the world has a place on the frame.
fn over_world(c: &mut Canvas, g: &Game) {
    let v = g.screen.world;
    span("flat::draw", || flat::draw(c, g));
    span("signs::draw", || signs::draw(c, g));
    crate::combat::draw(c, g);
    // The marks of what can be acted on: in reach, chosen, walked to, done or failed (hover.rs).
    span("hover::marks", || crate::hover::marks(&mut c.part(0, 0, v.x + v.w, v.y + v.h), g));
    crate::combat::words(c, g);
    // The developer's view of the world (devview.rs): clipped to the world, under the panels below.
    if g.developer_view() {
        crate::devview::draw(c, g);
    }
    if g.overlay && !g.indoors() {
        counts(c, g);
    }

    // In organic speech the bubbles are the projection of what the player perceived (bubbles.rs).
    let legacy = g.life.speech_mode() != town::organic::SpeechMode::Organic;
    for b in g.bubbles.iter().filter(|_| legacy) {
        // A speaker who went indoors or walked off the screen takes the bubble along.
        if !g.with_player(b.who) {
            continue;
        }
        if let Some((x, y)) = project::head(g, b.who) {
            ui::bubble_in(c, crate::screen::tuple(v), x, y, &b.text);
        }
    }

    span("bubbles::draw_talks", || crate::bubbles::draw_talks(c, g));
    // The side's status says where, when and how the player is; its key strip (hints.rs)
    // says which keys work now.
    if let Some((text, until)) = &g.toast {
        toast(c, g, v, text, *until);
    }
    if let Some(menu) = &g.offer {
        offers(c, g, menu.target, menu.cursor);
    }
    if g.overlay {
        overlay(c, g);
    }
    crate::looks_on::draw(c, g);
}

/// A line about what just happened, over the hint at the foot of the world.
fn toast(c: &mut Canvas, g: &Game, v: pane::Rect, text: &str, until: u64) {
    let (lines, (x, y, w, h)) = toast_layout(c, v, text);
    // A toast the board caused is drawn beside the board window, which would cover the foot of the world.
    let (x, y) = crate::board_screen::toast_beside(g, until, v, w, h).unwrap_or((x, y));
    ui::panel(c, x, y, w, h);
    for (i, l) in lines.iter().enumerate() {
        c.text(x + 8, y + 5 + i as i32 * 12, l, pal::INK, 1);
    }
}

/// The toast's lines and its rectangle (x, y, w, h), centred at the foot of the world `v`.
pub(crate) fn toast_layout(c: &Canvas, v: pane::Rect, text: &str) -> (Vec<String>, (i32, i32, i32, i32)) {
    let lines = ui::wrap(text, v.w - 64);
    let width = lines.iter().map(|l| c.text_width(l, 1)).max().unwrap_or(0) + 16;
    let h = lines.len() as i32 * 12 + 8;
    let rect = (v.x + (v.w - width) / 2, v.y + v.h - 34 - h, width, h);
    (lines, rect)
}

fn activity(a: Activity) -> &'static str {
    match a {
        Activity::Sleep => "asleep",
        Activity::Home => "at home",
        Activity::Work => "working",
        Activity::Meal => "eating",
        Activity::Social => "with others",
        Activity::Errand => "on an errand",
        Activity::Worship => "at worship",
    }
}

/// The developer's view of what the faces are meant to convey.
fn overlay(c: &mut Canvas, g: &Game) {
    let v = g.screen.world;
    let (x, y, w) = (v.x + v.w - 204, v.y + 28, 200);
    ui::panel(c, x, y, w, 232);
    let mood = g.sim.mood();
    c.text(x + 8, y + 6, "town mood", pal::INK, 1);
    ui::meter(c, x + 8, y + 18, "anxiety", mood.anxiety.0);
    ui::meter(c, x + 8, y + 32, "irritab.", mood.irritability.0);
    ui::meter(c, x + 8, y + 46, "suspicion", mood.suspicion.0);
    let outdoors = g.sim.bodies().iter().filter(|b| b.inside().is_none()).count();
    let world = percent(g.sim.world_mood().level());
    let counts = format!("world {}%  out {}/{}", world, outdoors, g.sim.bodies().len());
    c.text(x + 8, y + 62, &counts, pal::INK, 1);
    if let Some(who) = g.nearest() {
        let person = g.sim.world().person(who);
        let tension = g.sim.tension(who);
        c.text(x + 8, y + 80, &person.name, pal::INK, 1);
        let about = format!("{}, {}, {}", person.trade, person.age, activity(g.sim.bodies()[who.index()].activity));
        c.text(x + 8, y + 92, &about, pal::INK, 1);
        ui::meter(c, x + 8, y + 106, "anxiety", tension.anxiety.0);
        ui::meter(c, x + 8, y + 120, "irritab.", tension.irritability.0);
        ui::meter(c, x + 8, y + 134, "suspicion", tension.suspicion.0);
        let n = percent(person.temperament.neuroticism);
        c.text(x + 8, y + 150, &format!("neuroticism {n}%"), pal::INK, 1);
        let mut groups = String::from("groups");
        for id in g.sim.groups_of(who) {
            let kind = match g.sim.groups()[id.index()].kind {
                sim::GroupKind::Household => "home",
                sim::GroupKind::Crew => "crew",
            };
            groups.push_str(&format!(" {} {}%", kind, percent(g.sim.group_mood(id).level())));
        }
        c.text(x + 8, y + 162, &groups, pal::INK, 1);
    } else {
        c.text(x + 8, y + 80, "nobody within reach", pal::INK, 1);
    }
    c.text(x + 8, y + 180, "F1 palette  F2 overlay", pal::INK, 1);
    c.text(x + 8, y + 192, "F3 fright   F4 fast", pal::INK, 1);
    c.text(x + 8, y + 204, "F5 people  F6 world", pal::INK, 1);
    c.text(x + 8, y + 216, "F7 build   F8 points", pal::INK, 1);
    standing(c, g, x, y + 236, w);
}

/// The five people the town listens to most, with how much weight each carries,
/// and who holds the post that writes the board: a star by their name, or a
/// line of its own when they are not among the five. Long rows wrap.
fn standing(c: &mut Canvas, g: &Game, x: i32, y: i32, w: i32) {
    let post = g.soc.office();
    let top: Vec<PersonId> = g.soc.ranked().into_iter().filter(|&p| p != g.player).take(5).collect();
    let extra = post.filter(|o| !top.contains(o));
    let world = g.sim.world();
    let legend = match post {
        Some(p) => format!("* holds the post of {}", world.person(p).trade),
        None => "nobody holds the post".to_string(),
    };
    let rows: Vec<(String, String)> = top.iter().chain(extra.iter()).map(|&p| {
        let person = world.person(p);
        let first = person.name.split(' ').next().unwrap_or("");
        (format!("{}{} {}", if Some(p) == post { "*" } else { " " }, first, person.trade), g.soc.standing_of(p).to_string())
    }).collect();
    let wrapped: Vec<Vec<String>> = rows.iter().map(|(row, n)| ui::wrap(row, w - 28 - c.text_width(n, 1))).collect();
    let legend = ui::wrap(&legend, w - 16);
    let lines = wrapped.iter().map(|l| l.len().max(1)).sum::<usize>() + legend.len();
    ui::panel(c, x, y, w, 30 + lines as i32 * 12);
    c.text(x + 8, y + 6, "people listen to:", pal::INK, 1);
    let mut ry = y + 20;
    for (lines, (_, n)) in wrapped.iter().zip(&rows) {
        for (k, line) in lines.iter().enumerate() {
            c.text(x + 8, ry, line, pal::INK, 1);
            if k == 0 {
                c.text(x + w - 10 - c.text_width(n, 1), ry, n, pal::INK, 1);
            }
            ry += 12;
        }
    }
    for line in &legend {
        c.text(x + 8, ry, line, pal::SHADE, 1);
        ry += 12;
    }
}

/// The sign over an overhearer: an ear, drawn in the accent colour.
const EAR: [u8; 8] = [0x3C, 0x42, 0x5A, 0x4A, 0x0A, 0x12, 0x24, 0x18];

/// What the ring lies round: the target of the open list of offers, else the nearest one in reach.
fn ringed(g: &Game) -> Option<crate::pointer::Goal> {
    g.offer.as_ref().map(|m| m.target).or_else(|| g.target()).map(crate::hover::goal_of)
}

/// What a target is called, over its menu and in the side's focus. `keeper` is who the caller may name as keeping a
/// stall or a store.
pub(crate) fn title_of(g: &Game, target: Target, keeper: Option<PersonId>) -> String {
    let world = g.sim.world();
    match (target, keeper) {
        (Target::Person(who), _) => g.known.title(world, who),
        (Target::Stall(_), Some(k)) => format!("A stall, kept by {}", g.known.short_label(world, k)),
        (Target::Stall(_), None) => "A stall".to_string(),
        (Target::Store(id), Some(k)) => format!("{}, kept by {}", world.place(id).name, g.known.short_label(world, k)),
        (Target::Store(id), None) => world.place(id).name.clone(),
        (Target::Board, _) => format!("The notice board of {}", world.name),
        (Target::Beast(i), _) => crate::beasts::title(g.beasts[i].beast).to_string(),
        (Target::Door(id), _) if world.place(id).kind == PlaceKind::Home => "The door of a home".to_string(),
        (Target::Door(_), _) => "A door".to_string(),
        (Target::Exit, _) => "The way out".to_string(),
        (Target::Object(_) | Target::Fixture(_), _) => crate::hover::label(g, crate::hover::goal_of(target)).unwrap_or_else(|| "Something".to_string()),
    }
}

/// Where the offer menu of a target stands: its rectangle (x, y, w, h), the
/// distance from its top to the first row, and the lines of its title.
pub(crate) fn offer_layout(g: &Game, target: Target) -> ((i32, i32, i32, i32), i32, Vec<String>) {
    let title = match (target, g.keeper(target)) {
        (Target::Stall(_) | Target::Store(_), None) => "Nobody keeps it now".to_string(),
        (Target::Object(_) | Target::Fixture(_), keeper) => crate::hover::capital(&title_of(g, target, keeper)),
        (_, keeper) => title_of(g, target, keeper),
    };
    let rows = g.offers(target).len() as i32;
    let v = g.screen.world;
    let title = ui::wrap(&title, v.w - 80);
    let widest = title.iter().map(|l| l.chars().count() as i32 * 8).max().unwrap_or(0);
    let keys = crate::hints::words(&offer_keys(rows as usize));
    let w = widest.max("Give your meat to the stores".len() as i32 * 8 + 12).max(keys.chars().count() as i32 * 8 - 4).max(120) + 24;
    let top = 12 + title.len() as i32 * 12;
    let h = top + rows * 14 + 14;
    // The key strip (hints.rs) takes the foot of the world while it is shown.
    ((v.x + (v.w - w) / 2, v.y + v.h - h - 8 - crate::hints::strip_height(g), w, h), top, title)
}

fn offers(c: &mut Canvas, g: &Game, target: Target, cursor: usize) {
    let list = g.offers(target);
    let ((x, y, w, h), top, title) = offer_layout(g, target);
    ui::panel(c, x, y, w, h);
    for (k, line) in title.iter().enumerate() {
        c.text(x + 10, y + 8 + k as i32 * 12, line, pal::INK, 1);
    }
    for (i, offer) in list.iter().enumerate() {
        let row = y + top + i as i32 * 14;
        if i == cursor {
            c.text(x + 10, row, ">", pal::ACCENT, 1);
        }
        c.text(x + 22, row, offer.label(), pal::INK, 1);
    }
    c.text(x + 10, y + h - 14, &crate::hints::words(&offer_keys(list.len())), pal::SHADE, 1);
}

/// The keys of the list of offers, as (key, word): the words under its rows and the key
/// strip (`hints::strip_pairs`) both come from here.
pub(crate) const OFFER_KEYS: &[(&str, &str)] = &[("Arrows", "move"), ("E", "choose"), ("Esc", "back")];

/// The keys of a list of `rows` offers: the arrows only when there are two rows to move between.
pub(crate) fn offer_keys(rows: usize) -> Vec<(&'static str, &'static str)> {
    OFFER_KEYS.iter().copied().filter(|(k, _)| *k != "Arrows" || rows >= 2).collect()
}

/// The developer's count of people inside each building, over its door.
fn counts(c: &mut Canvas, g: &Game) {
    let v = g.screen.world;
    for place in g.sim.world().places.iter().filter(|p| p.indoor) {
        let n = g.sim.bodies().iter().filter(|b| b.inside() == Some(place.id)).count();
        let text = n.to_string();
        let Some((x, y)) = project::spot_px(g, crate::game::spot_of_tile(place.entry), 230) else { continue };
        let (x, y) = (x - 8, y - 14);
        if (v.x - 16..v.x + v.w).contains(&x) && (v.y - 16..v.y + v.h).contains(&y) {
            ui::panel(c, x, y, c.text_width(&text, 1) + 8, 12);
            c.text(x + 4, y + 2, &text, pal::INK, 1);
        }
    }
}

/// The set camera the room is seen through; none out of doors and before the first picture.
#[cfg(any(test, feature = "probe"))]
pub(crate) fn camera(g: &Game) -> Option<setting::Looking> {
    g.stage.as_ref()?.setting.looking()
}

/// Where on the player's floor that camera stands, in units.
pub(crate) fn camera_spot(g: &Game) -> Option<(i32, i32)> {
    let setting = &g.stage.as_ref()?.setting;
    setting.spot_under(setting.looking()?.eye).map(|s| (s.x, s.y))
}

/// True while the dark of a passage or of the first picture lasts: the game waits.
pub(crate) fn waiting(g: &Game) -> bool {
    g.stage.as_ref().is_some_and(|s| s.passing.is_some())
}

/// Hands in the time of the frames to come, counted from any fixed start. A run of set turns and one the probe drives
/// tell it by their turns, so that the dark of a passage lasts the same number of them on every machine; the game as
/// played does not, and goes by the machine's clock.
pub(crate) fn hand_time(g: &mut Game, now: std::time::Duration) {
    let mut stage = Stage::of(g);
    stage.set_time(now);
    g.stage = Some(stage);
}

/// The threads the last step of a frame is split over: as many as `stage` gives the renderer.
fn threads() -> usize {
    static THREADS: OnceLock<usize> = OnceLock::new();
    *THREADS.get_or_init(|| std::thread::available_parallelism().map_or(4, |n| (n.get() * 3 / 4).clamp(2, 12)))
}

/// Draws the world, the interface and the pointer into `frame`. The world is a picture of its own, in finer points
/// (`Game::view`); the interface is drawn into the frame's pixels, which show the world wherever nothing was drawn on
/// them (`compose::HOLE`). `compose::finish` puts the two together, each at its own whole scale (decision 434).
pub fn frame(frame: &mut platform::Frame, g: &mut Game) {
    let mut stage = Stage::of(g);
    span("stage.tell", || stage.tell(g));
    span("stage.work", || stage.work());
    if stage.dark() {
        span("night", || stage.night());
    } else {
        dark::forget();
        span("paint", || stage.paint(g));
    }
    g.stage = Some(stage);
    compose::open(frame, g.screen.world);
    span("over_world", || over_world(&mut Canvas::new(frame), g));
    span("minimap::draw", || crate::minimap::draw(frame, g));
    span("side::draw", || crate::side::draw(frame, g));
    span("pointer", || crate::pointer::draw(&mut Canvas::new(frame), g));
    crate::devview::top(&mut Canvas::new(frame), g);
    if let Some(stage) = &g.stage {
        span("compose::finish", || compose::finish(frame, stage.picture(), &g.screen, g.zoom.clamp(1, ZOOM_MAX), threads()));
    }
}

/// What lies over the world, over the picture as it was last drawn.
#[cfg(test)]
pub(crate) fn game(c: &mut Canvas, g: &Game) {
    over_world(c, g);
}

/// Draws the picture of this moment to its end, so that every place of the world has its place on the frame.
#[cfg(any(test, feature = "probe"))]
pub(crate) fn settle(g: &mut Game) {
    let mut stage = Stage::of(g);
    stage.tell(g);
    stage.finish();
    dark::forget();
    stage.paint(g);
    g.stage = Some(stage);
}

/// `frame` with the picture of the world drawn to its end first: for a picture of one moment, where nothing goes on.
pub(crate) fn still(image: &mut platform::Frame, g: &mut Game) {
    let mut stage = Stage::of(g);
    stage.tell(g);
    stage.finish();
    g.stage = Some(stage);
    frame(image, g);
}
