//! Draws a play session's world. Reads the game, never changes it.

use crate::game::{Game, Target};
use kernel::rng::stream;
use kernel::{draw, PersonId};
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
        // A lamp stands on grass; its post and light are drawn over it (`lamp_over`, decision 317).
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

/// The step frame, 1 to 4, of a walker: a new frame every six frames, people out of step by id.
fn stride(age: u64, who: u32) -> u32 {
    ((age / 6 + who as u64) % 4 + 1) as u32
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
use layers::{pile, tile_here};
mod lighting;
use lighting::{lit_places, in_footprint};
mod camera;
/// The pictures of the depth list, kept once drawn (decision 315).
pub(crate) mod sprites;
/// Lamps' light with shadows, light on a figure, shade on standing tiles.
pub(crate) mod lights;
/// The light of the frame over the world, and the world's things over the ground (decision 322).
mod lightmap;
mod cover;
mod compose;
pub(crate) use compose::sky_of;
/// The shadows of the silhouettes on the ground: sun, moon and lamps (decision 321).
mod shadows;
mod trees;
mod ground_cache;
mod props;
mod scene;
mod dress;
#[cfg(test)]
pub(crate) use dress::dress_for;
use dress::dress;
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

/// The world in `screen.world`. The board, trade, terms and the register are windows over
/// it (windows.rs); a talk is in the side's composer (side/composer.rs).
#[cfg(test)] pub fn game(c: &mut Canvas, g: &Game) { let _ = game_lit(c, g); }

/// The world, and outdoors its indices once drawn (before the marks over it) with the frame's light on them.
fn game_lit(c: &mut Canvas, g: &Game) -> Option<(Vec<u8>, lightmap::LightMap)> {
    let t = g.tile;
    let world = g.sim.world();
    // Everything below belongs to the world and is placed in its rectangle `v`.
    let v = g.screen.world;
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
        if x < left - t || x > left + v.w + t || y < top - t || y > top + v.h + 2 * t {
            continue;
        }
        let expression = g.sim.tension(who).expression();
        let (turn, walking) = if g.room.is_some() { (sim::Facing::Down, false) } else { (body.facing, body.moving) };
        let figure = dress(g, who, turn, if walking { stride(g.anim, who.0) } else { 0 });
        let heard = g.marks.iter().any(|m| m.0 == who);
        actors.push((y, x, figure, kind_of(expression, heard), who));
    }
    let step = if g.walked > 0 { (g.walked / (6 * g.speeds.of(crate::speeds::Rate::Animation))) % 4 + 1 } else { 0 };
    actors.push((g.y, g.x, dress(g, g.player, g.facing, step), 0, g.player));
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

    let mut shade = None;
    if let Some(r) = &g.room {
        crate::interior::room_with(c, r, (cam_x, cam_y), t, crate::screen::tuple(v), g.life.living().map(|l| &l.things), g.anim);
    } else {
        let lit = lit_places(g);
        let post = (g.board.at.x * t, g.board.at.y * t);
        list.push(Layer { base: post.1 + t, rank: 2, x: post.0, what: What::Post });
        for (i, b) in g.beasts.iter().enumerate() {
            let pose = crate::beasts::pose_of(g, i);
            if !b.alive && pose != crate::beasts::BeastPose::Dead {
                continue;
            }
            let what = What::Beast(b.beast, pose, g.anim + 31 * i as u64, crate::beasts::seed_of(g, i));
            let (kx, ky) = crate::combat::knock(g, i);
            // A beast's layer stands at the middle of its tile, where its shadow starts.
            list.push(Layer { base: b.at.y * t + t + ky, rank: 2, x: b.at.x * t + t / 2 + kx, what });
        }
        // Buildings, trees, yard props and lamps are pictures of their own, always in the depth order (decision 315).
        let burning: Vec<(i32, i32)> = local.lamps().iter().map(|l| (l.x, l.y)).collect();
        list.extend(scene::sprites(g, (first_x, first_y), (nx, ny), &burning));
        // The standing tiles (rocks, fences, gates, the well, stalls) stand in the list too, all of them: each is
        // drawn once, in its depth, and casts its shadow.
        let masks: Vec<(u32, u8)> = (first_y..first_y + ny)
            .flat_map(|ty| (first_x..first_x + nx).map(move |tx| (tx, ty)))
            .map(|(tx, ty)| {
                let variant = draw(world.params.seed, stream::TERRAIN, tx as i64 as u64, ty as i64 as u64, 0) as u32;
                let here = world.map.get(Pos::new(tx, ty));
                let mask = match here {
                    Tile::Fence | Tile::Gate | Tile::GateOpen => fence_mask(&world.map, tx, ty),
                    Tile::Wall if lit.iter().any(|p| in_footprint(p, tx, ty)) => tiles::LIT,
                    Tile::Path | Tile::Water => joint_mask(&world.map, tx, ty, here),
                    _ => 0,
                };
                (variant, mask)
            })
            .collect();
        let tile_of = |tx: i32, ty: i32| masks[((ty - first_y) * nx + (tx - first_x)) as usize];
        for ty in first_y..first_y + ny {
            for tx in first_x..first_x + nx {
                let here = world.map.get(Pos::new(tx, ty));
                if tall(here) > 0 && !scene::in_chunk(here) && !scene::drawn_by_sprite(g, tx, ty, here) {
                    let (variant, mask) = tile_of(tx, ty);
                    list.push(Layer { base: ty * t + t, rank: 0, x: tx * t, what: What::Tile(here, variant, mask, ty * t) });
                }
            }
        }
        // The shadows on the ground of all of it, by the sun, the moon and each lamp (view/shadows.rs).
        let sh = shadows::shadows(g, &list, &local, (cam_x + v.x, cam_y + v.y, v.w, v.h));
        // The ground in chunks drawn once (view/ground_cache.rs); only what moves or joins is drawn tile by tile.
        scene::ground(c, g, v, (cam_x, cam_y), (first_x, first_y), (nx, ny));
        for ty in first_y..first_y + ny {
            for tx in first_x..first_x + nx {
                let here = world.map.get(Pos::new(tx, ty));
                let (variant, mask) = tile_of(tx, ty);
                let at = (tx * t - cam_x, ty * t - cam_y);
                let by_sprite = scene::drawn_by_sprite(g, tx, ty, here);
                let standing = tall(here) > 0 && !scene::in_chunk(here) && !by_sprite;
                // A flat tile the chunks do not hold (a road, water, a bridge, an open gate) is drawn here.
                if !scene::in_chunk(here) && !by_sprite && !standing {
                    tile_here(c, at.0, at.1, t, here, variant, g.anim, mask);
                }
            }
        }
        scene::water(c, g, v, (cam_x, cam_y), ((first_x, first_y), (nx, ny)), local.windows(), local.lamps());
        shade = Some(sh);
    }

    // What was dropped lies on its tile, under the figures.
    for &(_, at, item) in g.ground.iter().filter(|e| e.0 == g.room_place()) {
        pile(c, v, (at.x * t - cam_x, at.y * t - cam_y), t, item);
    }
    let ring_at = ring_point(g).map(|(x, y)| (x + cam_x, y + cam_y));
    // Which pixels the list's things cover, and how high: the light lights them as things, not as ground.
    let things = shade.as_ref().map(|_| cover::cover(&list, (cam_x, cam_y), v, t));
    paint_scene(c, g.room.is_some(), ring_at, list, (cam_x, cam_y), t);
    crate::combat::draw(c, g, (cam_x, cam_y));
    let mut lit = None;
    if let (Some(sh), Some(things)) = (&shade, &things) {
        scene::air(c, g, v, (cam_x, cam_y));
        lit = Some((scene::snapshot(c, v), lightmap::light_map(g, v, (cam_x, cam_y), &local, sh, things)));
    }

    // The marks of what can be acted on: in reach, chosen, walked to, done or failed (hover.rs).
    crate::hover::marks(c, g, (cam_x, cam_y));
    // The developer's view of the world (devview.rs): clipped to the world, under the panels below.
    if g.developer_view() {
        crate::devview::draw(c, g, (cam_x, cam_y));
    }

    if g.overlay && g.room.is_none() {
        counts(c, g, cam_x, cam_y);
    }

    // In organic speech the bubbles are the projection of what the player perceived (bubbles.rs).
    let legacy = g.life.speech_mode() != town::organic::SpeechMode::Organic;
    for b in g.bubbles.iter().filter(|_| legacy) {
        let (x, y) = g.feet(b.who);
        // A speaker who went indoors or walked off the screen takes the bubble along.
        let seen = (v.x..v.x + v.w).contains(&(x - cam_x)) && (v.y..v.y + v.h + t).contains(&(y - cam_y));
        if seen && g.with_player(b.who) {
            ui::bubble_in(c, crate::screen::tuple(v), x - cam_x, y - cam_y - t * 23 / 16, &b.text);
        }
    }

    crate::bubbles::draw_talks(c, g, (cam_x, cam_y));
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
    lit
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

/// Where the ring stands, in frame pixels: at the feet of a person, else at the tile of the
/// target (of the open list of offers, else the nearest one in reach). The prompt is placed by it.
pub(crate) fn ring_point(g: &Game) -> Option<(i32, i32)> {
    let target = g.offer.as_ref().map(|m| m.target).or_else(|| g.target())?;
    let (cam_x, cam_y) = g.camera();
    let t = g.tile;
    let at = match target {
        Target::Person(who) => {
            let (x, y) = g.feet(who);
            return Some((x - cam_x, y - cam_y));
        }
        Target::Stall(at) => at,
        Target::Store(id) | Target::Door(id) => g.sim.world().place(id).entry,
        Target::Board => g.board.at,
        Target::Beast(i) => g.beasts[i].at,
        Target::Exit => g.room.as_ref().map(|r| r.door_tile())?,
        Target::Object(at) => at,
    };
    Some((at.x * t + t / 2 - cam_x, at.y * t + t - cam_y))
}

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


/// Draws the world, the side and the pointer into `frame`. At a zoom above one the world is
/// drawn at its smaller view and each pixel of it repeated `zoom` times each way, so that the
/// scale is always whole and the pixels stay square; the side is drawn after, at its own scale.
pub fn frame(frame: &mut platform::Frame, g: &mut Game) {
    let z = g.zoom.clamp(1, ZOOM_MAX);
    if z == 1 {
        let lit = game_lit(&mut Canvas::new(frame), g).map(|(base, map)| compose::world(g, base, &map));
        crate::minimap::draw(frame, g);
        crate::side::draw(frame, g);
        crate::pointer::draw(&mut Canvas::new(frame), g);
        crate::devview::top(&mut Canvas::new(frame), g);
        compose::finish(frame, lit.as_ref());
        return;
    }
    let (real, view) = (g.screen, g.view());
    let mut small = g.zoom_frame.take().filter(|scratch| scratch.size() == frame.size())
        .unwrap_or_else(|| platform::Frame::new(frame.w, frame.h));
    small.pixels.fill(0);
    small.palette = frame.palette;
    g.screen.world = view;
    g.zoom = 1;
    // The bubbles wait: they are drawn on the real frame below, so that their text keeps its size.
    g.pointer.combat.defer_bubbles = true;
    let lit = game_lit(&mut Canvas::new(&mut small), g).map(|(base, map)| compose::world(g, base, &map));
    g.pointer.combat.defer_bubbles = false;
    let pointer_in_world = g.pointer.shown && view.contains(g.pointer.x, g.pointer.y);
    if pointer_in_world {
        crate::pointer::draw(&mut Canvas::new(&mut small), g);
    }
    g.screen = real;
    g.zoom = z;
    let w = real.world;
    for y in w.y.max(0)..(w.y + w.h).min(frame.h as i32) {
        let from = (w.y + (y - w.y) / z) as usize * small.w;
        for x in w.x.max(0)..(w.x + w.w).min(frame.w as i32) {
            frame.pixels[y as usize * frame.w + x as usize] = small.pixels[from + (w.x + (x - w.x) / z) as usize];
        }
    }
    g.zoom_frame = Some(small);
    let lit = lit.map(|l| compose::scaled(l, w, z));
    // The camera is the same at every zoom (it reads `view()`); the bubbles map the world's
    // pixels onto the real frame themselves (`bubbles::on_frame`).
    let cam = g.camera();
    crate::bubbles::draw_talks(&mut Canvas::new(frame), g, cam);
    crate::minimap::draw(frame, g);
    crate::side::draw(frame, g);
    if !pointer_in_world {
        crate::pointer::draw(&mut Canvas::new(frame), g);
    }
    crate::devview::top(&mut Canvas::new(frame), g);
    compose::finish(frame, lit.as_ref());
}

#[cfg(test)]
mod tests;
