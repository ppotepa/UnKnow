//! Draws a play session's world. Reads the game, never changes it.

use crate::game::{Game, Target};
use kernel::PersonId;
use std::cell::RefCell;
use present::canvas::Canvas;
use present::light;
use present::palette as pal;
use present::tiles::{self, TileArt};
use present::ui;
use world::{rooms, Activity, Expression, Pos, Tile};

/// Which of the four neighbours of a fence tile are fences too: the neighbour rule of `world::joint`,
/// the same one the studio's fence sheets are drawn from.
fn fence_mask(map: &world::Map, x: i32, y: i32) -> u8 {
    world::joint::mask_at(map, Pos::new(x, y), |t| world::joint::is_fence_line(t))
}

/// Which neighbours of a road or water tile join it, by the same rule (`world::joint`): a path joins paths,
/// bridges and doors; water joins water and bridges. A wall tile is a house's wall, not a free-standing wall,
/// so it keeps its own art (the art crate's joined wall is for town walls, which the world does not have).
fn joint_mask(map: &world::Map, x: i32, y: i32, tile: Tile) -> u8 {
    let p = Pos::new(x, y);
    match tile {
        Tile::Path => world::joint::mask_at(map, p, |t| matches!(t, Tile::Path | Tile::Bridge | Tile::Door)),
        Tile::Water => world::joint::mask_at(map, p, |t| matches!(t, Tile::Water | Tile::Bridge)),
        _ => 0,
    }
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
        // A gate is the ground under it (grass shut, dirt open) with the art crate's gate drawn over it (`gate_over`).
        Tile::Gate => TileArt::Grass,
        Tile::GateOpen => TileArt::Dirt,
        // A lamp stands on grass; its post and light are drawn over it (`lamp_over`, decision 344).
        Tile::Lamp => TileArt::Grass,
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

mod signs;
pub(crate) use signs::{sign_box};
use signs::{track, sign_rows, kind_of};
#[cfg(test)]
use signs::{POP, GONE, sign_size, sign_fade};
mod layers;
pub(crate) use layers::{What, Layer, paint_scene};
#[cfg(test)]
pub(crate) use layers::paint;
use layers::pile;
mod lighting;
#[cfg(test)]
use lighting::lit_places;
mod bands;
mod camera;
/// The pictures of the depth list, kept once drawn (decision 342).
pub(crate) mod sprites;
/// Lamps' light with shadows, light on a figure, shade on standing tiles.
pub(crate) mod lights;
/// The light of the frame over the world, and the world's things over the ground (decision 349).
mod lightmap;
mod cover;
mod compose;
pub(crate) use compose::sky_of;
/// The shadows of the silhouettes on the ground: sun, moon and lamps (decision 348).
mod shadows;
mod trees;
mod ground_cache;
mod props;
mod scene;
mod outdoor;
mod room;
/// The light of a room: its levels, its fires and its windows as points, the state of its fires (decision 350).
mod room_light;
/// The point lights and levels of a frame (decision 350).
pub(crate) mod sources;
mod water;
mod weather;
pub(crate) use camera::{ZOOM_MAX, Cam};
#[cfg(test)]
use camera::{CAM_STEP, LEAD_HOLD};

fn percent(value: kernel::Unit) -> u32 {
    value.0 as u32 * 100 / 65535
}

/// How many pixels of a tile drawn 16 pixels wide stand up from its base: the rows from its
/// top down to the highest one that is not ground. 0 is flat (nothing stands on it and a figure
/// is always over it). All art stays inside its own tile, so nothing reaches above the top
/// edge; a fence with an arm to the north, a tree's crown, the well's roof and the stall's awning are rows of their own tile,
/// and walls, roofs and doors are standing all the way up. `the_tall_table_matches_the_art`
/// measures this against the art.
pub(crate) fn tall(tile: Tile) -> u8 {
    match tile {
        Tile::Grass | Tile::Tuft | Tile::Dirt | Tile::Path | Tile::Water | Tile::Field | Tile::Bridge | Tile::GateOpen => 0,
        // A tree is a sprite of its own (view/trees.rs); its tile is ground.
        Tile::Tree => 0,
        Tile::Rock => 11,
        Tile::Fence | Tile::Gate => 16,
        Tile::Well => 16,
        Tile::Stall => 16,
        Tile::Wall | Tile::Roof | Tile::Door => 16,
        Tile::Lamp => 16,
    }
}

/// The colours of the ground under a standing tile, which the standing part does not cover;
/// empty for a tile that is solid all over.
pub(crate) fn ground(tile: Tile) -> &'static [u8] {
    match tile {
        Tile::Rock | Tile::Fence | Tile::Gate | Tile::Well | Tile::Stall | Tile::Lamp => &[pal::GRASS, pal::GRASS_ALT],
        _ => &[],
    }
}


/// One figure to draw: feet, the figure, and a sign over the head in a colour.
type Actor = (i32, i32, crate::figures::Dress, u8, PersonId);

/// The world and what lies over it, unlit, on one canvas: for tests, on a screen as fine as its interface.
#[cfg(test)] pub fn game(c: &mut Canvas, g: &Game) { let _ = scene_lit(c, g); over_world(c, g); }

/// Draws the world into its own picture (`Game::view`), in world pixels: the scene, then the marks on it. Returns the
/// scene's indices before the marks and the frame's light on them (`compose::light` reads both).
fn scene_lit(c: &mut Canvas, g: &Game) -> (Vec<u8>, lightmap::LightMap) {
    let t = g.tile;
    let v = g.view();
    // The camera keeps the player in the middle of the world, or shows the whole room.
    let (cam_x, cam_y) = g.camera();
    let (nx, ny) = (v.w / t + 2, v.h / t + 2);
    let (first_x, first_y) = ((cam_x + v.x).div_euclid(t), (cam_y + v.y).div_euclid(t));
    // The local light of this frame (lamps and lit windows), built once and read by the ground, the figures and the night.
    let local = lights::lights(g, (first_x, first_y), (nx, ny));

    // People and the player, from the back of the scene to the front.
    let mut actors: Vec<Actor> = Vec::new();
    for (i, body) in g.sim.bodies().iter().enumerate() {
        let who = PersonId(i as u32);
        if !g.with_player(who) {
            continue;
        }
        let (x, y) = g.feet(who);
        let (left, top) = (cam_x + v.x, cam_y + v.y);
        // One who lies reaches over a tile to each side.
        if x < left - 2 * t || x > left + v.w + 2 * t || y < top - t || y > top + v.h + 2 * t {
            continue;
        }
        let expression = g.sim.tension(who).expression();
        let (turn, walking) = if g.room.is_some() { (sim::Facing::Down, false) } else { (body.facing, body.moving) };
        let figure = crate::figures::dress(g, who, turn, walking, (x, y));
        let heard = g.marks.iter().any(|m| m.0 == who);
        actors.push((y, x, figure, kind_of(expression, heard), who));
    }
    let me = crate::figures::dress(g, g.player, g.facing, g.walked > 0, (g.x, g.y));
    actors.push((g.y, g.x, me, 0, g.player));
    actors.sort_by_key(|a| (a.0, a.1));
    // One list, from the back of the scene to the front, by the base of each thing: a figure
    // north of a standing thing is under it, a figure south of it is over it. Built before the ground,
    // because the ground takes the shadows of everything in it (view/shadows.rs).
    let mut list: Vec<Layer> = Vec::new();
    for (y, x, f, kind, who) in &actors {
        let sign = track(who.0, *kind, g.anim).and_then(|(k, eighths)| match sign_rows(k) {
            (Some(rows), ink) => Some((rows, ink, eighths)),
            _ => None,
        });
        list.push(Layer { base: *y, rank: 3, x: *x, what: What::Person(*f, sign) });
    }

    // Indoors the room's own light (decision 350): its fires, candles and back-wall windows, no sun.
    let mut indoor = None;
    let shade = if let Some(r) = &g.room {
        let (sc, statics) = room::room(c, g, r, (cam_x, cam_y), v, &mut list);
        let shade = shadows::shadows(g, &list, &sc, (cam_x + v.x, cam_y + v.y, v.w, v.h), statics);
        indoor = Some(sc);
        shade
    } else {
        outdoor::outdoor(c, g, v, (cam_x, cam_y), (first_x, first_y), (nx, ny), &local, &mut list)
    };

    // What was dropped lies on its tile, under the figures.
    for &(_, at, item) in g.ground.iter().filter(|e| e.0 == g.room_place()) {
        pile(c, v, (at.x * t - cam_x, at.y * t - cam_y), t, item);
    }
    let ring_at = ring_point(g);
    // Which pixels the list's things cover, and how high: the light lights them as things, not as ground.
    let things = cover::cover(&list, (cam_x, cam_y), v, t);
    paint_scene(c, g.room.is_some(), ring_at, list, (cam_x, cam_y), t);
    crate::combat::draw(c, g, (cam_x, cam_y));
    let sc = match indoor {
        Some(sc) => sc,
        None => {
            scene::air(c, g, v, (cam_x, cam_y));
            sources::outdoor_scene(g, &local)
        }
    };
    let lit = (scene::snapshot(c, v, compose::spare()), lightmap::light_map(g, v, (cam_x, cam_y), &sc, &shade, &things));
    // The marks of what can be acted on: in reach, chosen, walked to, done or failed (hover.rs).
    crate::hover::marks(c, g, (cam_x, cam_y));
    lit
}

/// What belongs to the interface and lies over the world, in pixels of the frame: words over heads, panels, lists. A
/// point of the world comes here through `Game::on_frame`.
fn over_world(c: &mut Canvas, g: &Game) {
    let v = g.screen.world;
    crate::combat::words(c, g);
    // The developer's view of the world (devview.rs): clipped to the world, under the panels below.
    if g.developer_view() {
        crate::devview::draw(c, g);
    }
    if g.overlay && g.room.is_none() {
        counts(c, g);
    }

    // In organic speech the bubbles are the projection of what the player perceived (bubbles.rs).
    let legacy = g.life.speech_mode() != town::organic::SpeechMode::Organic;
    for b in g.bubbles.iter().filter(|_| legacy) {
        let (x, y) = g.feet(b.who);
        // A speaker who went indoors or walked off the screen takes the bubble along.
        let (fx, fy) = g.on_frame((x, y));
        let seen = (v.x..v.x + v.w).contains(&fx) && (v.y..v.y + v.h + g.shown_size(g.tile)).contains(&fy);
        if seen && g.with_player(b.who) {
            let (hx, hy) = g.on_frame((x, y - over_head(g.tile)));
            ui::bubble_in(c, crate::screen::tuple(v), hx, hy, &b.text);
        }
    }

    crate::bubbles::draw_talks(c, g);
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
    if crate::windows::kind(g).is_none() {
        crate::winter_view::draw(c, g);
    }
}

/// How high over the feet words about a person hang, in world pixels at tile `t`: clear of a grown person's hat.
pub(crate) fn over_head(t: i32) -> i32 {
    t * 26 / 16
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

/// Where the ring stands, in world pixels: at the feet of a person, else at the tile of the
/// target (of the open list of offers, else the nearest one in reach). The prompt is placed by it.
pub(crate) fn ring_point(g: &Game) -> Option<(i32, i32)> {
    let target = g.offer.as_ref().map(|m| m.target).or_else(|| g.target())?;
    let t = g.tile;
    let at = match target {
        Target::Person(who) => return Some(g.feet(who)),
        Target::Stall(at) => at,
        Target::Store(id) | Target::Door(id) => g.sim.world().place(id).entry,
        Target::Board => g.board.at,
        Target::Beast(i) => g.beasts[i].at,
        Target::Exit => g.room.as_ref().map(|r| r.door_tile())?,
        Target::Object(at) => at,
    };
    Some((at.x * t + t / 2, at.y * t + t))
}

/// A bracket on the ground around the feet of the target in reach.
fn ring(c: &mut Canvas, x: i32, y: i32, u: i32) {
    // `u` is a sixteenth of a tile; it is also the width of the line, and `s` the step of its round corners.
    let (hw, hh, s) = (6 * u, 2 * u, (u / 2).max(1));
    c.fill(x - hw + 2 * u, y - hh, 2 * hw - 4 * u, u, pal::ACCENT);
    c.fill(x - hw + 2 * u, y + hh - u, 2 * hw - 4 * u, u, pal::ACCENT);
    c.fill(x - hw, y - hh + u, u, 2 * hh - 2 * u, pal::ACCENT);
    c.fill(x + hw - u, y - hh + u, u, 2 * hh - 2 * u, pal::ACCENT);
    c.fill(x - hw + s, y - hh + s, 2 * u, u, pal::ACCENT);
    c.fill(x + hw - 2 * u - s, y - hh + s, 2 * u, u, pal::ACCENT);
    c.fill(x - hw + s, y + hh - u - s, 2 * u, u, pal::ACCENT);
    c.fill(x + hw - 2 * u - s, y + hh - u - s, 2 * u, u, pal::ACCENT);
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
        (Target::Object(_), _) => crate::hover::capital(&crate::hover::under(g, crate::hover::goal_of(target)).map_or_else(String::new, |(label, _)| label)),
        (Target::Door(_) | Target::Exit, _) => crate::side::focus::title(g, target),
        _ => "Nobody keeps it now".to_string(),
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
    let (t, v) = (g.tile, g.screen.world);
    for place in g.sim.world().places.iter().filter(|p| p.indoor) {
        let n = g.sim.bodies().iter().filter(|b| b.inside == Some(place.id)).count();
        let text = n.to_string();
        let (x, y) = g.on_frame((place.entry.x * t + t / 2, place.entry.y * t));
        let (x, y) = (x - 8, y - 14);
        if (v.x - 16..v.x + v.w).contains(&x) && (v.y - 16..v.y + v.h).contains(&y) {
            ui::panel(c, x, y, c.text_width(&text, 1) + 8, 12);
            c.text(x + 4, y + 2, &text, pal::INK, 1);
        }
    }
}


/// Draws the world, the interface and the pointer into `frame`. The world is drawn into a picture of its own, in finer
/// pixels (`Game::view`); the interface into the frame's pixels, which show the world wherever nothing was drawn on them
/// (`compose::HOLE`). `compose::finish` puts the two together, each at its own whole scale (decision 434).
pub fn frame(frame: &mut platform::Frame, g: &mut Game) {
    let v = g.view();
    let size = (v.w.max(1) as usize, v.h.max(1) as usize);
    let mut world = g.world_frame.take().filter(|w| w.size() == size).unwrap_or_else(|| platform::Frame::new(size.0, size.1));
    world.pixels.fill(0);
    world.palette = frame.palette;
    let (scene, light) = scene_lit(&mut Canvas::new(&mut world), g);
    compose::light(g, &mut world, scene, &light);
    compose::open(frame, g.screen.world);
    over_world(&mut Canvas::new(frame), g);
    crate::minimap::draw(frame, g);
    crate::side::draw(frame, g);
    crate::pointer::draw(&mut Canvas::new(frame), g);
    crate::devview::top(&mut Canvas::new(frame), g);
    compose::finish(frame, &world, &g.screen, g.zoom.clamp(1, ZOOM_MAX));
    g.world_frame = Some(world);
}

#[cfg(test)]
mod tests;
