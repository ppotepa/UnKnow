//! Draws a play session. Reads the game, never changes it.

use crate::converse::Stage;
use crate::game::{Game, Target};
use kernel::rng::stream;
use kernel::{draw, PersonId};
use std::cell::RefCell;
use platform::{SCREEN_H, SCREEN_W};
use present::canvas::Canvas;
use present::palette as pal;
use present::sprite::{self, Face, Figure};
use present::tiles::{self, TileArt};
use present::ui;
use world::{Activity, Expression, Look, Pos, Tile};

const W: i32 = SCREEN_W as i32;
const H: i32 = SCREEN_H as i32;

/// Which of the four neighbours of a fence tile are fences too, as `tiles::NORTH` and the others.
fn fence_mask(map: &world::Map, x: i32, y: i32) -> u8 {
    let mut mask = 0;
    for (dx, dy, bit) in [(0, -1, tiles::NORTH), (1, 0, tiles::EAST), (0, 1, tiles::SOUTH), (-1, 0, tiles::WEST)] {
        if map.get(Pos::new(x + dx, y + dy)) == Tile::Fence {
            mask |= bit;
        }
    }
    mask
}

fn art(tile: Tile) -> TileArt {
    match tile {
        Tile::Grass => TileArt::Grass,
        Tile::Tuft => TileArt::Tuft,
        Tile::Dirt => TileArt::Dirt,
        Tile::Path => TileArt::Path,
        Tile::Water => TileArt::Water,
        Tile::Tree => TileArt::Tree,
        Tile::Rock => TileArt::Rock,
        Tile::Field => TileArt::Field,
        Tile::Fence => TileArt::Fence,
        Tile::Wall => TileArt::Wall,
        Tile::Roof => TileArt::Roof,
        Tile::Door => TileArt::Door,
        Tile::Well => TileArt::Well,
        Tile::Stall => TileArt::Stall,
        Tile::Bridge => TileArt::Bridge,
    }
}

pub(crate) fn face(expression: Expression) -> Face {
    match expression {
        Expression::Content => Face::Content,
        Expression::Neutral => Face::Neutral,
        Expression::Worried => Face::Worried,
        Expression::Angry => Face::Angry,
        Expression::Wary => Face::Wary,
    }
}

fn facing(f: sim::Facing) -> sprite::Facing {
    match f {
        sim::Facing::Down => sprite::Facing::Down,
        sim::Facing::Up => sprite::Facing::Up,
        sim::Facing::Left => sprite::Facing::Left,
        sim::Facing::Right => sprite::Facing::Right,
    }
}

pub(crate) fn figure(look: Look, f: sim::Facing, face: Face, stride: u32) -> Figure {
    Figure {
        skin: look.skin,
        hair: look.hair,
        hair_style: look.hair_style,
        cloth: look.cloth,
        build: look.build,
        facing: facing(f),
        face,
        stride,
        dip: 0,
        blink: false,
    }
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

/// A standing figure breathes and blinks, each person out of step with the rest by their id.
/// Only the frame counter and the id decide, so the game is not touched.
fn alive(mut f: Figure, age: u64, who: u32) -> Figure {
    if f.stride == 0 {
        f.dip = ((age + 37 * who as u64) / 45 % 2) as u8;
        f.blink = (age + 53 * who as u64) % 210 < 7;
    }
    f
}

/// The step frame, 1 to 4, of a walker: a new frame every six frames, people out of step by id.
fn stride(age: u64, who: u32) -> u32 {
    ((age / 6 + who as u64) % 4 + 1) as u32
}

/// Frames a sign takes to grow, and to go.
const POP: u64 = 10;
const GONE: u64 = 8;

/// Size of a sign in eighths of full, `t` frames after it began: it grows past full, settles,
/// then pulses gently between 8 and 9.
pub(crate) fn sign_size(t: u64, phase: u64) -> i32 {
    if t < POP {
        return [2, 4, 6, 9, 8][(t / 2) as usize];
    }
    8 + ((t + phase) / 24 % 2) as i32
}

/// Size of a sign `t` frames after it began to go: it shrinks away.
pub(crate) fn sign_fade(t: u64) -> i32 {
    [7, 6, 4, 3, 2, 1, 1, 0][t.min(GONE - 1) as usize]
}

/// What a person's sign did last: its kind (0 for none), when it began, and the kind
/// that is going and since when.
#[derive(Clone, Copy)]
struct Shown {
    kind: u8,
    since: u64,
    out: Option<(u8, u64)>,
    seen: u64,
}

thread_local! {
    /// One small timer per person, kept by the drawing alone: the game does not know of it.
    static SIGNS: RefCell<Vec<Option<Shown>>> = const { RefCell::new(Vec::new()) };
}

/// Follows a person's sign by the frame counter. Returns the kind to draw and its size in
/// eighths, or none. A sign that is already there when first seen counts as old.
fn track(who: u32, want: u8, age: u64) -> Option<(u8, i32)> {
    SIGNS.with(|all| {
        let mut all = all.borrow_mut();
        if all.len() <= who as usize {
            all.resize(who as usize + 1, None);
        }
        let fresh = Shown { kind: want, since: age.saturating_sub(1000), out: None, seen: age };
        let e = all[who as usize].filter(|e| e.seen <= age).unwrap_or(fresh);
        let mut e = Shown { seen: age, ..e };
        if want != e.kind {
            e.out = (e.kind != 0).then_some((e.kind, age));
            e.kind = want;
            e.since = age + if e.out.is_some() { GONE } else { 0 };
        }
        let mut shown = None;
        if let Some((k, at)) = e.out {
            if age - at < GONE {
                shown = Some((k, sign_fade(age - at)));
            } else {
                e.out = None;
            }
        }
        if shown.is_none() && e.kind != 0 && age >= e.since {
            shown = Some((e.kind, sign_size(age - e.since, who as u64 * 9)));
        }
        all[who as usize] = Some(e);
        shown
    })
}

/// The sign for a kind: 1 to 4 are the moods, 5 an overheard word.
fn sign_rows(kind: u8) -> (Option<&'static [u8; 8]>, u8) {
    let mood = |e| (mark(e), pal::INK);
    match kind {
        1 => mood(Expression::Content),
        2 => mood(Expression::Worried),
        3 => mood(Expression::Angry),
        4 => mood(Expression::Wary),
        _ => (Some(&EAR), pal::ACCENT),
    }
}

fn kind_of(expression: Expression, heard: bool) -> u8 {
    match (heard, expression) {
        (true, _) => 5,
        (_, Expression::Content) => 1,
        (_, Expression::Worried) => 2,
        (_, Expression::Angry) => 3,
        (_, Expression::Wary) => 4,
        (_, Expression::Neutral) => 0,
    }
}

/// Draws a sign over a head: a box standing on `bottom`, centred on `cx`, `eighths` of full size.
/// While small it is an empty box; the sign shows once it is nearly full.
#[allow(clippy::too_many_arguments)]
pub(crate) fn sign_box(c: &mut Canvas, cx: i32, bottom: i32, u: i32, rows: &[u8; 8], ink: u8, edge: u8, eighths: i32) {
    let side = (8 * u + 4) * eighths / 8;
    if side < 3 {
        return;
    }
    let (left, top) = (cx - side / 2, bottom - side);
    c.fill(left, top, side, side, pal::PAPER);
    c.outline(left, top, side, side, edge);
    if eighths >= 7 {
        let off = (side - 8 * u) / 2;
        c.pattern(left + off, top + off, &rows[..], 8, u as u32, ink);
    }
}

fn percent(value: kernel::Unit) -> u32 {
    value.0 as u32 * 100 / 65535
}

/// One figure to draw: feet, the figure, and a sign over the head in a colour.
type Actor = (i32, i32, Figure, u8, PersonId);

pub fn game(c: &mut Canvas, g: &Game) {
    if g.conv.is_some() {
        talk_screen(c, g);
        return;
    }
    if g.inv.is_some() {
        crate::book::book(c, g);
        return;
    }
    if g.reading.is_some() {
        crate::beasts::board_screen(c, g);
        return;
    }
    let t = g.tile;
    let world = g.sim.world();
    // Everything below belongs to the world and is placed in its rectangle `v`.
    let v = g.screen.world;
    // The camera keeps the player in the middle of the world, or shows the whole room.
    let (cam_x, cam_y) = g.camera();
    if let Some(r) = &g.room {
        crate::interior::room(c, r, (cam_x, cam_y), t, crate::screen::tuple(v));
    } else {
        let lit = lit_places(g);
        let (first_x, first_y) = ((cam_x + v.x).div_euclid(t), (cam_y + v.y).div_euclid(t));
        for ty in first_y..=first_y + v.h / t + 1 {
            for tx in first_x..=first_x + v.w / t + 1 {
                let variant = draw(world.params.seed, stream::TERRAIN, tx as i64 as u64, ty as i64 as u64, 0) as u32;
                let here = world.map.get(Pos::new(tx, ty));
                let mask = match here {
                    Tile::Fence => fence_mask(&world.map, tx, ty),
                    Tile::Wall if lit.iter().any(|r| (r.0..r.0 + r.2).contains(&tx) && (r.1..r.1 + r.3).contains(&ty)) => tiles::LIT,
                    _ => 0,
                };
                tiles::tile_joined(c, tx * t - cam_x, ty * t - cam_y, t, art(here), variant, g.age, mask);
            }
        }
    }

    // People and the player, drawn from the back of the scene to the front.
    let target = match (g.offer.as_ref(), g.target()) {
        (Some(menu), _) => Some(menu.target),
        (None, t) => t,
    };
    let mut actors: Vec<Actor> = Vec::new();
    for (i, body) in g.sim.bodies().iter().enumerate() {
        let who = PersonId(i as u32);
        if !g.with_player(who) {
            continue;
        }
        let (x, y) = g.feet(who);
        let (left, top) = (cam_x + v.x, cam_y + v.y);
        if x < left - t || x > left + v.w + t || y < top - t || y > top + v.h + 2 * t {
            continue;
        }
        let look = world.person(who).look;
        let expression = g.sim.tension(who).expression();
        let (turn, walking) = if g.room.is_some() { (sim::Facing::Down, false) } else { (body.facing, body.moving) };
        let figure = alive(figure(look, turn, face(expression), if walking { stride(g.age, who.0) } else { 0 }), g.age, who.0);
        let heard = g.marks.iter().any(|m| m.0 == who);
        actors.push((y, x, figure, kind_of(expression, heard), who));
    }
    let step = if g.walked > 0 { (g.walked / 6) % 4 + 1 } else { 0 };
    actors.push((g.y, g.x, alive(figure(g.look, g.facing, Face::Neutral, step), g.age, g.player.0), 0, g.player));
    actors.sort_by_key(|a| (a.0, a.1));
    let u = t / 16;
    let at = match target {
        Some(Target::Person(who)) => {
            let (x, y) = g.feet(who);
            ring(c, x - cam_x, y - cam_y, u);
            None
        }
        Some(Target::Stall(at)) => Some(at),
        Some(Target::Store(id) | Target::Door(id)) => Some(world.place(id).entry),
        Some(Target::Board) => Some(g.board.at),
        Some(Target::Beast(i)) => Some(g.beasts[i].at),
        Some(Target::Exit) => g.room.as_ref().map(|r| r.door_tile()),
        None => None,
    };
    if let Some(at) = at {
        ring(c, at.x * t + t / 2 - cam_x, at.y * t + t - cam_y, u);
    }
    if g.room.is_none() {
        crate::beasts::board_post(c, g.board.at.x * t - cam_x, g.board.at.y * t - cam_y, t);
        for (i, b) in g.beasts.iter().enumerate().filter(|(_, b)| b.alive) {
            crate::beasts::beast(c, b.beast, b.at.x * t - cam_x, b.at.y * t - cam_y, t, g.age + 31 * i as u64);
        }
    }
    for (y, x, f, kind, who) in &actors {
        sprite::person(c, x - cam_x, y - cam_y, u, f);
        if let Some((k, eighths)) = track(who.0, *kind, g.age) {
            if let (Some(rows), ink) = sign_rows(k) {
                sign_box(c, x - cam_x, y - cam_y - 23 * u - 2, u, rows, ink, pal::INK, eighths);
            }
        }
    }

    if g.overlay && g.room.is_none() {
        counts(c, g, cam_x, cam_y);
    }

    for b in &g.bubbles {
        let (x, y) = g.feet(b.who);
        // A speaker who went indoors or walked off the screen takes the bubble along.
        let seen = (v.x..v.x + v.w).contains(&(x - cam_x)) && (v.y..v.y + v.h + t).contains(&(y - cam_y));
        if seen && g.with_player(b.who) {
            ui::bubble_in(c, crate::screen::tuple(v), x - cam_x, y - cam_y - t * 23 / 16, &b.text);
        }
    }

    crate::bubbles::draw_talks(c, g, (cam_x, cam_y));
    crate::portrait::corner(c, g);
    // With a side beside the world, its status strip says what the header said.
    if !g.screen.has_side() {
        header(c, g);
    }
    if let Some((text, _)) = &g.toast {
        toast(c, v, text);
    }
    if let Some(menu) = &g.offer {
        offers(c, g, menu.target, menu.cursor);
    } else if let Some(w) = &g.winter {
        if w.cursor.is_none() {
            hint(c, v, &format!("Z act   Tab winter & pack   Day {}/{}   Bell 20:00", w.clock.day(g.sim.now()), w.clock.span.days()));
        }
    } else if g.target().is_some() {
        hint(c, v, "Z act   Tab your things");
    } else {
        hint(c, v, "Tab your things");
    }
    if g.overlay {
        overlay(c, g);
    }
    crate::winter_view::draw(c, g);
}

/// The footprints (x, y, width, height) of the buildings that show a light: at dusk and
/// at night, those with someone inside who is awake.
fn lit_places(g: &Game) -> Vec<(i32, i32, i32, i32)> {
    if !pal::windows_lit(g.sim.now().hour()) {
        return Vec::new();
    }
    let awake = |p: &world::Place| g.sim.bodies().iter().any(|b| b.inside == Some(p.id) && b.activity != Activity::Sleep);
    g.sim.world().places.iter().filter(|p| p.indoor && awake(p)).map(|p| (p.corner.x, p.corner.y, p.width, p.height)).collect()
}

fn header(c: &mut Canvas, g: &Game) {
    let text = header_text(g);
    let (x, y, w, h) = header_rect(g.screen.world, c.text_width(&text, 1));
    ui::panel(c, x, y, w, h);
    c.text(x + 8, y + 5, &text, pal::INK, 1);
}

/// Where the header of a text `text_w` pixels wide stands: the world's top left.
pub(crate) fn header_rect(v: pane::Rect, text_w: i32) -> (i32, i32, i32, i32) {
    (v.x + 4, v.y + 4, text_w + 16, 18)
}

/// The header's line: where, the day, the time, health and the fast pace.
pub(crate) fn header_text(g: &Game) -> String {
    let now = g.sim.now();
    let world = g.sim.world();
    format!(
        "{}   day {}  {:02}:{:02}   health {}{}",
        g.room_place().map_or(&world.name, |p| &world.place(p).name),
        g.winter.as_ref().map_or_else(|| now.day() + 1, |w| 1 + now.day().saturating_sub(w.clock.start.day())),
        now.hour(),
        now.minute(),
        g.soc.health[g.player.index()],
        if g.pace > 1 { "  >>" } else { "" }
    )
}

/// A line about what just happened, over the hint at the foot of the world.
fn toast(c: &mut Canvas, v: pane::Rect, text: &str) {
    let (lines, (x, y, w, h)) = toast_layout(c, v, text);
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

fn hint(c: &mut Canvas, v: pane::Rect, text: &str) {
    let (lines, (x, y, w, h)) = hint_layout(c, v, text);
    ui::panel(c, x, y, w, h);
    for (i, l) in lines.iter().enumerate() {
        c.text(x + 8, y + 5 + i as i32 * 12, l, pal::INK, 1);
    }
}

/// The hint's lines and its rectangle (x, y, w, h), centred at the foot of the world `v`:
/// one line when it fits, else wrapped by words and growing upward.
pub(crate) fn hint_layout(c: &Canvas, v: pane::Rect, text: &str) -> (Vec<String>, (i32, i32, i32, i32)) {
    let lines = if c.text_width(text, 1) + 16 <= v.w - 8 { vec![text.to_string()] } else { ui::wrap(text, v.w - 24) };
    let width = lines.iter().map(|l| c.text_width(l, 1)).max().unwrap_or(0) + 16;
    let h = 18 + (lines.len() as i32 - 1).max(0) * 12;
    (lines, (v.x + (v.w - width) / 2, v.y + v.h - 8 - h, width, h))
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
    ui::panel(c, x, y, w, 208);
    let mood = g.sim.mood();
    c.text(x + 8, y + 6, "town mood", pal::INK, 1);
    ui::meter(c, x + 8, y + 18, "anxiety", mood.anxiety.0);
    ui::meter(c, x + 8, y + 32, "irritab.", mood.irritability.0);
    ui::meter(c, x + 8, y + 46, "suspicion", mood.suspicion.0);
    let outdoors = g.sim.bodies().iter().filter(|b| b.inside.is_none()).count();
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
    standing(c, g, x, y + 212, w);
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

/// A bracket on the ground around the feet of the target in reach.
fn ring(c: &mut Canvas, x: i32, y: i32, u: i32) {
    let (hw, hh) = (6 * u, 2 * u);
    c.fill(x - hw + 2 * u, y - hh, 2 * hw - 4 * u, 2, pal::ACCENT);
    c.fill(x - hw + 2 * u, y + hh - 2, 2 * hw - 4 * u, 2, pal::ACCENT);
    c.fill(x - hw, y - hh + u, 2, 2 * hh - 2 * u, pal::ACCENT);
    c.fill(x + hw - 2, y - hh + u, 2, 2 * hh - 2 * u, pal::ACCENT);
    c.fill(x - hw + 1, y - hh + 1, 2 * u, 2, pal::ACCENT);
    c.fill(x + hw - 2 * u - 1, y - hh + 1, 2 * u, 2, pal::ACCENT);
    c.fill(x - hw + 1, y + hh - 3, 2 * u, 2, pal::ACCENT);
    c.fill(x + hw - 2 * u - 1, y + hh - 3, 2 * u, 2, pal::ACCENT);
}

/// The menu of what a target offers.
/// Where the offer menu of a target stands: its rectangle (x, y, w, h), the
/// distance from its top to the first row, and the lines of its title.
pub(crate) fn offer_layout(g: &Game, target: Target) -> ((i32, i32, i32, i32), i32, Vec<String>) {
    let world = g.sim.world();
    let title = match (target, g.keeper(target)) {
        (Target::Person(who), _) => g.known.title(world, who),
        (Target::Stall(_), Some(k)) => format!("A stall, kept by {}", g.known.short_label(world, k)),
        (Target::Store(id), Some(k)) => format!("{}, kept by {}", world.place(id).name, g.known.short_label(world, k)),
        (Target::Board, _) => format!("The notice board of {}", world.name),
        (Target::Beast(i), _) => crate::beasts::title(g.beasts[i].beast).to_string(),
        _ => "Nobody keeps it now".to_string(),
    };
    let rows = g.offers(target).len() as i32;
    let v = g.screen.world;
    let title = ui::wrap(&title, v.w - 80);
    let widest = title.iter().map(|l| l.chars().count() as i32 * 8).max().unwrap_or(0);
    let w = widest.max("Give your meat to the stores".len() as i32 * 8 + 12).max(120) + 24;
    let top = 12 + title.len() as i32 * 12;
    let h = top + rows * 14 + 14;
    ((v.x + (v.w - w) / 2, v.y + v.h - h - 8, w, h), top, title)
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
    c.text(x + 10, y + h - 14, "Z choose  X back", pal::SHADE, 1);
}

/// The developer's count of people inside each building, over its door.
fn counts(c: &mut Canvas, g: &Game, cam_x: i32, cam_y: i32) {
    let t = g.tile;
    for place in g.sim.world().places.iter().filter(|p| p.indoor) {
        let n = g.sim.bodies().iter().filter(|b| b.inside == Some(place.id)).count();
        let text = n.to_string();
        let (x, y) = (place.entry.x * t - cam_x + t / 2 - 8, place.entry.y * t - cam_y - 14);
        let v = g.screen.world;
        if (v.x - t..v.x + v.w).contains(&x) && (v.y - t..v.y + v.h).contains(&y) {
            ui::panel(c, x, y, c.text_width(&text, 1) + 8, 12);
            c.text(x + 4, y + 2, &text, pal::INK, 1);
        }
    }
}

/// Lines of text wrapped by words for a scale; none is cut.
fn wrapped(text: &str, width: i32, scale: i32) -> Vec<String> {
    ui::wrap(text, width / scale)
}

/// Their line in the talk: large when it fits in four rows, small otherwise,
/// so that the whole of it shows. Gives the lines, the scale and the row step.
pub(crate) fn their_line(text: &str) -> (Vec<String>, u32, i32) {
    let big = wrapped(text, W - 80, 2);
    if big.len() <= 4 {
        return (big, 2, 20);
    }
    (wrapped(text, W - 80, 1), 1, 12)
}

/// The full-screen panel of a talk: the person large, their line, and the player's menu.
fn talk_screen(c: &mut Canvas, g: &Game) {
    let Some(conv) = &g.conv else { return };
    if let Some(id) = conv.group_id {
        group_talk_screen(c, g, conv, id);
        return;
    }
    let who = conv.who;
    let person = g.sim.world().person(who);
    c.clear(pal::SHADE);
    ui::panel(c, 8, 8, W - 16, H - 16);

    // The portrait: the map sprite at eight pixels a unit, with the face of their tension.
    ui::panel(c, 24, 24, 136, 200);
    c.fill(27, 27, 130, 194, pal::GRASS);
    let expression = g.sim.tension(who).expression();
    let f = figure(person.look, sim::Facing::Down, face(expression), 0);
    sprite::person(c, 92, 214, 8, &f);
    if let Some(rows) = mark(expression) {
        ui::panel(c, 128, 30, 26, 26);
        c.pattern(133, 35, &rows[..], 8, 2, pal::INK);
    }

    // Who they are and how the talk stands.
    c.text(180, 30, &g.known.face_label(g.sim.world(), who), pal::INK, 2);
    let met = g.soc.minds.relation(who, g.player).familiarity > 3;
    let trade = g.known.get(who).and_then(|a| a.trade.as_ref()).filter(|_| g.known.recognised(who)).map_or(String::new(), |t| format!("{}  -  ", t.1));
    let about = format!("{trade}{}", if met { "knows you" } else { "a stranger to them" });
    c.text(180, 54, &about, pal::INK, 1);
    let count = format!("exchange {} of 6", conv.talk.exchanges());
    c.text(180, 68, &count, pal::SHADE, 1);
    crate::things::player_badge(c, g, W - 76, 30);
    let said = wrapped(&conv.said, W - 264, 1);
    for (i, line) in said.iter().enumerate() {
        c.text(180, 92 + i as i32 * 12, line, pal::SHADE, 1);
    }
    if !conv.overheard.is_empty() {
        let names: Vec<String> = conv.overheard.iter().map(|&p| g.mind_names().seen(p)).collect();
        let text = format!("Overheard by {}.", names.join(", "));
        for (i, line) in wrapped(&text, W - 264, 1).iter().enumerate() {
            c.text(180, 96 + (said.len() + i) as i32 * 12, line, pal::ACCENT, 1);
        }
    }

    // Their line.
    ui::panel(c, 24, 232, W - 48, 96);
    let (lines, scale, step) = their_line(&conv.line);
    for (i, line) in lines.iter().enumerate() {
        c.text(40, 242 + i as i32 * step, line, pal::INK, scale);
    }

    composer(c, g);
}

fn group_talk_screen(c: &mut Canvas, g: &Game, conv: &crate::converse::Conversation, id: u32) {
    c.clear(pal::SHADE);
    ui::panel(c, 8, 8, W - 16, H - 16);
    c.text(32, 29, "Group conversation", pal::INK, 2);
    if let Some((_, members)) = g.group_conversation_here().filter(|(here, _)| *here == id) {
        let names = g.mind_names();
        for (index, &who) in members.iter().enumerate() {
            let label = if who == g.player { "You".to_string() } else { names.seen(who) };
            let column = index % 2;
            let row = index / 2;
            let x = 32 + column as i32 * (W / 2 - 16);
            let y = 52 + row as i32 * 24;
            for (i, line) in wrapped(&label, W / 2 - 48, 1).iter().take(2).enumerate() {
                c.text(x, y + i as i32 * 10, line, pal::SHADE, 1);
            }
        }
    }
    ui::panel(c, 24, 126, W - 48, 202);
    let rows: Vec<_> = conv.line.lines().chain(conv.said.lines())
        .flat_map(|line| wrapped(line, W - 80, 1)).collect();
    for (row, line) in rows.iter().skip(rows.len().saturating_sub(15)).enumerate() {
        c.text(40, 138 + row as i32 * 12, line, pal::INK, 1);
    }
    composer(c, g);
}

/// The rows of the player's menu that show: each with its index, the pixel
/// row it starts at and its wrapped lines. The window starts late enough for
/// the cursor row to show.
pub(crate) fn composer_rows(g: &Game) -> Vec<(usize, i32, Vec<String>)> {
    let Some(conv) = &g.conv else { return Vec::new() };
    let (y, w, h) = (336, W - 48, 128);
    let cells: Vec<Vec<String>> = g.menu().iter().map(|r| wrapped(&r.label, w - 56, 2)).collect();
    let height = |i: usize| cells[i].len().max(1) as i32 * 16 + 4;
    let budget = h - 24 - 18;
    let mut first = 0;
    while first < conv.cursor && (first..=conv.cursor).map(height).sum::<i32>() > budget {
        first += 1;
    }
    let mut out = Vec::new();
    let mut ry = y + 24;
    for (i, cell) in cells.iter().enumerate().skip(first) {
        if ry + height(i) > y + 24 + budget {
            break;
        }
        out.push((i, ry, cell.clone()));
        ry += height(i);
    }
    out
}

/// The player's menu: where the choice stands, a window of rows, and the keys.
fn composer(c: &mut Canvas, g: &Game) {
    let Some(conv) = &g.conv else { return };
    let (x, y, w, h) = (24, 336, W - 48, 128);
    ui::panel(c, x, y, w, h);
    let title = if conv.group_id.is_some() {
        match conv.stage {
            Stage::Act => "Who do you want to address?",
            Stage::Topic => "What do you want to share?",
            Stage::Tone => "Who may hear it?",
            _ => "Your options",
        }.to_string()
    } else { match conv.stage {
        Stage::Group => "You:".to_string(),
        Stage::Act => format!("You: {} ...", crate::converse::GROUPS[conv.group].0.to_lowercase()),
        Stage::Topic => format!("You: {} ... about what?", conv.act.name()),
        Stage::Tone => format!("You: {} ... how?", conv.act.name()),
        Stage::Over => "The talk is over.".to_string(),
        Stage::Wares => format!("You have {} coins. Buy or sell:", g.soc.goods[g.player.index()].coins),
        Stage::Bid => conv.deal.map_or(String::new(), |d| format!("You: the {} ... for how much?", d.item.name())),
        Stage::Terms => "You: I will do it ... for how much?".to_string(),
    } };
    c.text(x + 12, y + 8, &title, pal::INK, 1);
    let rows = g.menu();
    for (i, ry, cell) in composer_rows(g) {
        let height = cell.len().max(1) as i32 * 16 + 4;
        if i == conv.cursor {
            c.fill(x + 8, ry - 2, w - 16, height - 1, pal::ACCENT);
            c.text(x + 16, ry, ">", pal::PAPER, 2);
        }
        for (k, line) in cell.iter().enumerate() {
            c.text(x + 40, ry + k as i32 * 16, line, if i == conv.cursor { pal::PAPER } else { pal::INK }, 2);
        }
    }
    if rows.len() > 1 {
        let more = format!("{}/{}", conv.cursor + 1, rows.len());
        c.text(x + w - 12 - c.text_width(&more, 1), y + 8, &more, pal::SHADE, 1);
    }
    c.text(x + 12, y + h - 14, "Up/Down choose   Z confirm   X back", pal::SHADE, 1);
}

#[cfg(test)]
mod tests {
    use super::*;
    use platform::Frame;

    #[test]
    fn a_sign_grows_holds_and_shrinks_away() {
        let up: Vec<i32> = (0..POP).map(|t| sign_size(t, 0)).collect();
        assert!(up[0] <= 3 && up[..8].windows(2).all(|w| w[0] <= w[1]) && up[7] == 9, "{up:?}");
        for phase in [0, 11, 40] {
            assert!((POP..400).all(|t| (8..=9).contains(&sign_size(t, phase))));
        }
        let down: Vec<i32> = (0..GONE).map(sign_fade).collect();
        assert!(down.windows(2).all(|w| w[0] >= w[1]) && down[0] < 8 && down[GONE as usize - 1] == 0, "{down:?}");
    }

    #[test]
    fn the_timer_of_a_sign_follows_it_in_and_out() {
        let who = 900;
        // Already there when first seen: full size at once.
        assert!(matches!(track(who, 2, 5000), Some((2, 8..=9))));
        // It goes: shrinking, then nothing.
        assert!(matches!(track(who, 0, 5001), Some((2, e)) if e < 8));
        assert_eq!(track(who, 0, 5001 + GONE), None);
        // A new one grows from small.
        assert!(matches!(track(who, 3, 5100), Some((3, e)) if e <= 3));
        assert!(matches!(track(who, 3, 5100 + POP + 2), Some((3, 8..=9))));
    }

    #[test]
    fn people_breathe_out_of_step_and_walkers_cycle() {
        let base = figure(Look::default(), sim::Facing::Down, Face::Neutral, 0);
        let dips: Vec<Vec<u8>> = (0..4).map(|who| (0..200).map(|a| alive(base, a, who).dip).collect()).collect();
        assert!(dips.iter().all(|d| d.contains(&0) && d.contains(&1)));
        assert!(dips[0] != dips[1] && dips[1] != dips[2]);
        assert!((0..400).any(|a| alive(base, a, 3).blink));
        assert_eq!((0..4).map(|a| stride(a * 6, 0)).collect::<Vec<_>>(), [1, 2, 3, 4]);
        assert!(alive(figure(Look::default(), sim::Facing::Down, Face::Neutral, 2), 0, 0) == figure(Look::default(), sim::Facing::Down, Face::Neutral, 2));
    }

    /// Writes the signs growing and going to `target-A/shots/signs.ppm` to look at.
    #[test]
    #[ignore]
    fn write_the_strip_of_signs() {
        let mut fr = Frame::new();
        pal::apply(&pal::PALETTES[0], &mut fr);
        let mut c = Canvas::new(&mut fr);
        c.clear(pal::GRASS);
        let sizes: Vec<i32> = (0..POP).map(|t| sign_size(t, 0)).chain([8, 9, 8, 9]).chain((0..GONE).map(sign_fade)).collect();
        for (i, e) in sizes.iter().enumerate() {
            let mark = mark(Expression::Worried).unwrap();
            sign_box(&mut c, 20 + i as i32 * 36, 60, 2, mark, pal::INK, pal::INK, *e);
        }
        let mut out = b"P6\n640 480\n255\n".to_vec();
        for &p in fr.pixels.iter() {
            let rgb = fr.palette[p as usize];
            out.extend([rgb.r, rgb.g, rgb.b]);
        }
        std::fs::write("../../target-A/shots/signs.ppm", out).unwrap();
    }
}
