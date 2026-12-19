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

/// The figure of a person for the world: their description, the way they face and the frame of
/// their walk (0 stands; 1 to 4 round a step).
fn dress(g: &Game, who: PersonId, facing: sim::Facing, stride: u32) -> crate::figures::Dress {
    let action = crate::figures::action_of(g, who, stride > 0);
    dress_for(g, who, facing, stride, action)
}

/// The figure of a person doing `action`, whatever the game says they do: the same description, with
/// the walk's step from `stride` for a walk or a run and the clock's for every other action.
pub(crate) fn dress_for(g: &Game, who: PersonId, facing: sim::Facing, stride: u32, action: art::people::Action) -> crate::figures::Dress {
    let mut person = crate::figures::of(g, who);
    person.action = action;
    person.carrying = crate::figures::carrying_of(g, who);
    crate::figures::alive(&mut person, g.anim, who, action == art::people::Action::Idle);
    let step = if action.strides() { stride.saturating_sub(1) as u8 } else { crate::figures::pose_step(g.anim, who) };
    crate::figures::Dress { who: person, seed: crate::figures::seed_of(who), facing: crate::figures::facing_of(facing), step }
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
    since: i64,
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
        let fresh = Shown { kind: want, since: age as i64 - 1000, out: None, seen: age };
        let e = all[who as usize].filter(|e| e.seen <= age).unwrap_or(fresh);
        let mut e = Shown { seen: age, ..e };
        if want != e.kind {
            e.out = (e.kind != 0).then_some((e.kind, age));
            e.kind = want;
            e.since = age as i64 + if e.out.is_some() { GONE as i64 } else { 0 };
        }
        let mut shown = None;
        if let Some((k, at)) = e.out {
            if age - at < GONE {
                shown = Some((k, sign_fade(age - at)));
            } else {
                e.out = None;
            }
        }
        if shown.is_none() && e.kind != 0 && age as i64 >= e.since {
            shown = Some((e.kind, sign_size((age as i64 - e.since) as u64, who as u64 * 9)));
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

/// How many pixels of a tile drawn 16 pixels wide stand up from its base: the rows from its
/// top down to the highest one that is not ground. 0 is flat (nothing stands on it and a figure
/// is always over it). All art stays inside its own tile, so nothing reaches above the top
/// edge; a fence with an arm to the north, a tree's crown, the well's roof and the stall's awning are rows of their own tile,
/// and walls, roofs and doors are standing all the way up. `the_tall_table_matches_the_art`
/// measures this against the art.
pub(crate) fn tall(tile: Tile) -> u8 {
    match tile {
        Tile::Grass | Tile::Tuft | Tile::Dirt | Tile::Path | Tile::Water | Tile::Field | Tile::Bridge | Tile::GateOpen => 0,
        Tile::Tree => 15,
        Tile::Rock => 11,
        Tile::Fence | Tile::Gate => 16,
        Tile::Well => 16,
        Tile::Stall => 16,
        Tile::Wall | Tile::Roof | Tile::Door => 16,
    }
}

/// The colours of the ground under a standing tile, which the standing part does not cover;
/// empty for a tile that is solid all over.
pub(crate) fn ground(tile: Tile) -> &'static [u8] {
    match tile {
        Tile::Tree | Tile::Rock | Tile::Fence | Tile::Gate | Tile::Well | Tile::Stall => &[pal::GRASS, pal::GRASS_ALT],
        _ => &[],
    }
}

/// How far above its base the board post reaches, at tile size 16: past the top of its tile.
pub(crate) const POST_HEIGHT: i32 = 20;

/// One thing in the depth order.
pub(crate) enum What {
    /// The standing part of a tile again: the tile, its variant, its mask, and its top in world pixels.
    Tile(Tile, u32, u8, i32),
    /// The bracket round a target, with its middle on the ground at the base.
    Ring,
    /// The board post; its base is the bottom of its tile.
    Post,
    /// A beast, with its age for the animation; its base is the bottom of its tile.
    Beast(overmind::Beast, crate::beasts::BeastPose, u64),
    /// A figure and the sign over its head (rows, ink, eighths grown), drawn with it.
    Person(crate::figures::Dress, Option<Sign>),
}

/// The sign over a head: the pattern rows, the ink and how many eighths it has grown.
pub(crate) type Sign = (&'static [u8; 8], u8, i32);

/// A thing with the world y of its base (a tile's bottom edge, a figure's feet), a rank that
/// settles a tie (tiles, the ring, the post and beasts, people) and its world x (the left edge of a tile or
/// the post, the middle of a figure).
pub(crate) struct Layer {
    pub base: i32,
    pub rank: u8,
    pub x: i32,
    pub what: What,
}

impl Layer {
    /// The box (x, y, w, h) in world pixels that it can cover.
    pub(crate) fn bounds(&self, t: i32) -> (i32, i32, i32, i32) {
        let u = (t / 16).max(1);
        match self.what {
            // The arms of a broad build reach a column past the 10 of the body on each side.
            What::Person(..) => crate::figures::bounds(self.x, self.base, t),
            What::Post => (self.x, self.base - (POST_HEIGHT + 1) * u, t, (POST_HEIGHT + 1) * u),
            What::Tile(..) => (self.x, self.base - t, t, t),
            What::Ring => (self.x - 6 * u, self.base - 2 * u, 12 * u, 4 * u),
            // The boar's snout is a pixel left of its tile.
            What::Beast(..) => (self.x - u, self.base - t, t + u, t),
        }
    }
}

fn overlaps(a: (i32, i32, i32, i32), b: (i32, i32, i32, i32)) -> bool {
    a.0 < b.0 + b.2 && b.0 < a.0 + a.2 && a.1 < b.1 + b.3 && b.1 < a.1 + a.3
}

/// A dropped item on the tile at (x, y): a shadow, and a few blocks in the colours of what it is.
fn pile(c: &mut Canvas, v: pane::Rect, (x, y): (i32, i32), t: i32, item: world::items::Item) {
    use present::palette as pal;
    use world::items::Item;
    if !v.contains(x, y) || !v.contains(x + t - 1, y + t - 1) {
        return;
    }
    let u = (t / 16).max(1);
    let (main, edge) = match item {
        Item::Bread => (pal::CROP, pal::TRUNK),
        Item::Meat => (pal::ROOF, pal::ROOF_ALT),
        Item::Hide => (pal::DOOR, pal::TRUNK),
        Item::Knife | Item::Spear | Item::Bow => (pal::ROCK_LIGHT, pal::ROCK_DARK),
        Item::Jerkin | Item::Coat => (pal::TRUNK, pal::INK),
        Item::Draught | Item::Tonic => (pal::WATER, pal::WATER_ALT),
    };
    let (bx, by) = (x + 4 * u, y + 8 * u);
    c.fill(bx - u, by + 3 * u, 10 * u, u, pal::SHADE);
    c.fill(bx, by, 8 * u, 3 * u, edge);
    c.fill(bx + u, by - u, 6 * u, 3 * u, main);
    c.fill(bx + 2 * u, by - u, 2 * u, u, pal::PAPER);
}

/// Draws a scene: the list from the back to the front, with the ring on the ground. Outdoors the
/// ring is in the list (over the tiles, under whatever stands on its tile); indoors it is drawn
/// first, under every figure, as it always was.
pub(crate) fn paint_scene(c: &mut Canvas, indoors: bool, ring_at: Option<(i32, i32)>, mut list: Vec<Layer>, cam: (i32, i32), t: i32) {
    if let Some((x, y)) = ring_at {
        if indoors {
            ring(c, x - cam.0, y - cam.1, (t / 16).max(1));
        } else {
            list.push(Layer { base: y, rank: 1, x, what: What::Ring });
        }
    }
    paint(c, list, cam, t);
}

/// Draws the list from the back to the front.
pub(crate) fn paint(c: &mut Canvas, mut list: Vec<Layer>, cam: (i32, i32), t: i32) {
    list.sort_by_key(|l| (l.base, l.rank, l.x));
    let u = (t / 16).max(1);
    for l in &list {
        let (x, y) = (l.x - cam.0, l.base - cam.1);
        match &l.what {
            What::Person(f, sign) => {
                crate::figures::draw(c, x, y, t, f);
                if let Some((rows, ink, eighths)) = sign {
                    sign_box(c, x, y - 21 * t / 16 - 2, u, rows, *ink, pal::INK, *eighths);
                }
            }
            What::Ring => ring(c, x, y, u),
            What::Post => crate::beasts::board_post(c, x, y - t, t),
            What::Beast(b, pose, age) => crate::beasts::posed(c, *b, *pose, x, y - t, t, *age),
            What::Tile(tile, variant, mask, top) => upright_again(c, *tile, x, top - cam.1, t, *variant, *mask),
        }
    }
}

/// Draws a tile again but for its ground, so that what is drawn under it shows round it.
/// One tile of the world at (x, y): the tile set's art, and for a gate the art crate's gate over its ground.
fn tile_here(c: &mut Canvas, x: i32, y: i32, t: i32, tile: Tile, variant: u32, age: u64, mask: u8) {
    tiles::tile_joined(c, x, y, t, art(tile), variant, age, mask);
    if matches!(tile, Tile::Gate | Tile::GateOpen) {
        gate_over(c, x, y, t, tile == Tile::GateOpen, variant, mask);
    }
    // Roads, rivers and shores: the art crate's joint cell by the neighbour mask, over the flat tile.
    match tile {
        Tile::Path => joint_over(c, x, y, art::joint::draw(art::joint::Kind::Road, mask & 15, variant as u64, t), false),
        Tile::Water => {
            let m = mask & 15;
            // A channel (two sides joined or fewer) is a river; wider water has a shore.
            let kind = if m.count_ones() <= 2 { art::joint::Kind::River } else { art::joint::Kind::Shore };
            // The water keeps its ripples: the cell's water pixels are not painted, its banks and land are.
            joint_over(c, x, y, art::joint::draw(kind, m, variant as u64, t), true);
        }
        _ => {}
    }
}

/// An art `Cell` over the canvas at (x, y); with `keep_water` its water pixels are left to the tile under it.
fn joint_over(c: &mut Canvas, x: i32, y: i32, cell: art::Cell, keep_water: bool) {
    for j in 0..cell.h {
        for i in 0..cell.w {
            let v = cell.px[(j * cell.w + i) as usize];
            if v != art::CLEAR && !(keep_water && (v == pal::WATER || v == pal::WATER_ALT)) {
                c.pixel(x + i, y + j, v);
            }
        }
    }
}

/// The gate of the art crate over its tile, turned to the fence line it stands in (`art::joint::gate`).
fn gate_over(c: &mut Canvas, x: i32, y: i32, t: i32, open: bool, variant: u32, mask: u8) {
    let cell = art::joint::gate(mask, open, variant as u64, t);
    for j in 0..cell.h {
        for i in 0..cell.w {
            let v = cell.px[(j * cell.w + i) as usize];
            if v != art::CLEAR {
                c.pixel(x + i, y + j, v);
            }
        }
    }
}

fn upright_again(c: &mut Canvas, tile: Tile, x: i32, y: i32, t: i32, variant: u32, mask: u8) {
    let colours = ground(tile);
    if colours.is_empty() {
        tile_here(c, x, y, t, tile, variant, 0, mask);
        return;
    }
    let mut scratch = platform::Frame::new(t.max(1) as usize, t.max(1) as usize);
    tile_here(&mut Canvas::new(&mut scratch), 0, 0, t, tile, variant, 0, mask);
    for py in 0..t {
        for px in 0..t {
            let colour = scratch.pixels[(py * t + px) as usize];
            if !colours.contains(&colour) {
                c.fill(x + px, y + py, 1, 1, colour);
            }
        }
    }
}

/// One figure to draw: feet, the figure, and a sign over the head in a colour.
type Actor = (i32, i32, crate::figures::Dress, u8, PersonId);

/// The world in `screen.world`. The board, trade, terms and the register are windows over
/// it (windows.rs); a talk is in the side's composer (side/composer.rs).
pub fn game(c: &mut Canvas, g: &Game) {
    let t = g.tile;
    let world = g.sim.world();
    // Everything below belongs to the world and is placed in its rectangle `v`.
    let v = g.screen.world;
    // The tiles that stand up (trees, walls, the well...), to be drawn again in their place in the depth order.
    let mut uprights: Vec<(i32, i32, Tile, u32, u8)> = Vec::new();
    // The camera keeps the player in the middle of the world, or shows the whole room.
    let (cam_x, cam_y) = g.camera();
    if let Some(r) = &g.room {
        crate::interior::room_with(c, r, (cam_x, cam_y), t, crate::screen::tuple(v), g.life.living().map(|l| &l.things));
    } else {
        let lit = lit_places(g);
        // The local light at this minute: none by day (`light::fade`), its sources from the lit places.
        let now = g.sim.now();
        let fade = light::fade(now.hour() * 60 + now.minute());
        let (nx, ny) = (v.w / t + 2, v.h / t + 2);
        let sources = if fade > 0 { light_sources(g, &lit) } else { Vec::new() };
        let (first_x, first_y) = ((cam_x + v.x).div_euclid(t), (cam_y + v.y).div_euclid(t));
        let shade = shade_for(&g.shade, now.hour() * 60 + now.minute(), &world.map, (first_x, first_y), (nx, ny), t);
        for ty in first_y..first_y + ny {
            for tx in first_x..first_x + nx {
                let variant = draw(world.params.seed, stream::TERRAIN, tx as i64 as u64, ty as i64 as u64, 0) as u32;
                let here = world.map.get(Pos::new(tx, ty));
                let mask = match here {
                    Tile::Fence | Tile::Gate | Tile::GateOpen => fence_mask(&world.map, tx, ty),
                    Tile::Wall if lit.iter().any(|p| in_footprint(p, tx, ty)) => tiles::LIT,
                    Tile::Path | Tile::Water => joint_mask(&world.map, tx, ty, here),
                    _ => 0,
                };
                tile_here(c, tx * t - cam_x, ty * t - cam_y, t, here, variant, g.anim, mask);
                if tall(here) > 0 {
                    uprights.push((tx, ty, here, variant, mask));
                } else if !sources.is_empty() {
                    lift_tile(c, v, &sources, &world.map, (tx, ty), (tx * t - cam_x, ty * t - cam_y), t, fade);
                } else {
                    if let Some(shade) = &shade {
                        shade_tile(c, v, shade.tile(tx, ty), (tx * t - cam_x, ty * t - cam_y), t);
                    }
                }
            }
        }
    }

    // What was dropped lies on its tile, under the figures.
    for &(_, at, item) in g.ground.iter().filter(|e| e.0 == g.room_place()) {
        pile(c, v, (at.x * t - cam_x, at.y * t - cam_y), t, item);
    }

    // People and the player, drawn from the back of the scene to the front.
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
    // north of a tall tile is under its standing part, a figure south of it is over it.
    let mut list: Vec<Layer> = Vec::new();
    for (y, x, f, kind, who) in &actors {
        let sign = track(who.0, *kind, g.anim).and_then(|(k, eighths)| match sign_rows(k) {
            (Some(rows), ink) => Some((rows, ink, eighths)),
            _ => None,
        });
        list.push(Layer { base: *y, rank: 3, x: *x, what: What::Person(*f, sign) });
    }
    if g.room.is_none() {
        let post = (g.board.at.x * t, g.board.at.y * t);
        list.push(Layer { base: post.1 + t, rank: 2, x: post.0, what: What::Post });
        for (i, b) in g.beasts.iter().enumerate() {
            let pose = crate::beasts::pose_of(g, i);
            if !b.alive && pose != crate::beasts::BeastPose::Dead {
                continue;
            }
            let what = What::Beast(b.beast, pose, g.anim + 31 * i as u64);
            list.push(Layer { base: b.at.y * t + t, rank: 2, x: b.at.x * t, what });
        }
        // Only the tall tiles a mover overlaps need drawing again.
        let boxes: Vec<(i32, i32, i32, i32)> = list.iter().map(|l| l.bounds(t)).collect();
        for (tx, ty, tile, variant, mask) in uprights {
            let rect = (tx * t, ty * t, t, t);
            if boxes.iter().any(|b| overlaps(*b, rect)) {
                list.push(Layer { base: ty * t + t, rank: 0, x: tx * t, what: What::Tile(tile, variant, mask, ty * t) });
            }
        }
    }
    let ring_at = ring_point(g).map(|(x, y)| (x + cam_x, y + cam_y));
    paint_scene(c, g.room.is_some(), ring_at, list, (cam_x, cam_y), t);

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
    if let Some((text, _)) = &g.toast {
        toast(c, v, text);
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

/// The buildings that show a light: those with someone inside who is awake, and a public place
/// while it is open (the inn at its hours). Their windows take the warm colour from the palette,
/// which follows the light of the minute, so a glow fades in as the light falls. Nothing is lit by
/// full day, where the colours are the same.
fn lit_places(g: &Game) -> Vec<&world::Place> {
    let now = g.sim.now();
    if !pal::glows(now.hour() * 60 + now.minute()) {
        return Vec::new();
    }
    let awake = |p: &world::Place| g.sim.bodies().iter().any(|b| b.inside == Some(p.id) && b.activity != Activity::Sleep);
    g.sim.world().places.iter().filter(|p| p.indoor && (awake(p) || g.public_open(p.id))).collect()
}

/// Whether the tile (x, y) lies in the footprint of a building.
fn in_footprint(p: &world::Place, x: i32, y: i32) -> bool {
    (p.corner.x..p.corner.x + p.width).contains(&x) && (p.corner.y..p.corner.y + p.height).contains(&y)
}

/// Reach of a lit window's light, in tiles: the ground in front of the wall.
const WINDOW_REACH: i32 = 2;
/// Reach of a hearth's light through the door of its building, in tiles.
const DOOR_REACH: i32 = 3;

/// The sources of local light in view: each window of a lit building (a wall tile of its front
/// row), and the door of a lit building whose room has a hearth, the fire seen through the door.
/// Lamps, torches and fires outside are not in the world, so there are none.
fn light_sources(g: &Game, lit: &[&world::Place]) -> Vec<light::Source> {
    let world = g.sim.world();
    let mut out = Vec::new();
    for p in lit {
        for y in p.corner.y..p.corner.y + p.height {
            for x in p.corner.x..p.corner.x + p.width {
                if world.map.get(Pos::new(x, y)) == Tile::Wall {
                    out.push(light::Source { x, y, reach: WINDOW_REACH });
                }
            }
        }
        if rooms::lay(world, p.id).furniture.iter().any(|(f, _)| *f == rooms::Furn::Hearth) {
            out.push(light::Source { x: p.entry.x, y: p.entry.y, reach: DOOR_REACH });
        }
    }
    out
}

/// How tall a tile stands for the shadow it throws, in 16ths of a tile: buildings 20, trees 14,
/// the well and the stall 12, rocks 6; fences and flat ground cast none.
fn cast_height(tile: Tile) -> u32 {
    match tile {
        Tile::Wall | Tile::Roof | Tile::Door => 20,
        Tile::Tree => 14,
        Tile::Well | Tile::Stall => 12,
        Tile::Rock => 6,
        _ => 0,
    }
}

/// The sun moves in steps of this many game minutes for the shadows; the mask is rebuilt on a step.
pub(crate) const SUN_STEP: u32 = 10;

/// The shadow mask of the visible tiles at one sun step: for each tile, the pixels (as
/// `py * t + px`) that the sun's shadow darkens, the dither included. Rebuilt only when the sun
/// step, the tile size, the tile range or the heights round it change.
#[derive(Default)]
pub(crate) struct ShadeCache(RefCell<ShadeState>);

#[derive(Default)]
struct ShadeState {
    key: Option<(u32, i32, i32, i32, i32, i32, u64)>,
    tiles: Vec<Vec<u16>>,
    builds: u32,
}

impl ShadeCache {
    /// How many times the mask has been built.
    #[cfg(test)]
    pub(crate) fn builds(&self) -> u32 {
        self.0.borrow().builds
    }
}

/// The sun of a minute, held to its step.
fn stepped_sun(minute: u32) -> (u32, Option<light::Sun>) {
    let m = minute % (24 * 60) / SUN_STEP * SUN_STEP;
    (m, light::sun(m))
}

/// The pixels of one flat tile that the shadow darkens, as `py * t + px`.
fn shade_pixels(sun: &light::Sun, map: &world::Map, tile: (i32, i32), t: i32) -> Vec<u16> {
    let height = |x: i32, y: i32| cast_height(map.get(Pos::new(x, y)));
    let near = (tile.1 - 3..=tile.1 + 3).any(|y| (tile.0 - 3..=tile.0 + 3).any(|x| height(x, y) > 0));
    let mut out = Vec::new();
    if !near {
        return out;
    }
    for py in 0..t {
        for px in 0..t {
            let (wx, wy) = (tile.0 * t + px, tile.1 * t + py);
            if art::lighting::lit_pixel(sun.strength, wx, wy) && light::shadow_at(sun, t, wx, wy, height) {
                out.push((py * t + px) as u16);
            }
        }
    }
    out
}

/// The mask of the visible tile range, borrowed from the cache.
struct Shade<'a> {
    state: std::cell::Ref<'a, ShadeState>,
    first: (i32, i32),
    nx: i32,
}

impl Shade<'_> {
    fn tile(&self, tx: i32, ty: i32) -> &[u16] {
        let (i, j) = (tx - self.first.0, ty - self.first.1);
        if i < 0 || j < 0 || i >= self.nx {
            return &[];
        }
        self.state.tiles.get((j * self.nx + i) as usize).map_or(&[], |v| v.as_slice())
    }
}

/// Makes the mask current for the tile range (rebuilding it only if something it depends on has
/// changed) and gives it back; `None` by night.
fn shade_for<'a>(cache: &'a ShadeCache, minute: u32, map: &world::Map, first: (i32, i32), n: (i32, i32), t: i32) -> Option<Shade<'a>> {
    let (step, sun) = stepped_sun(minute);
    let sun = sun?;
    // The heights of the tiles the shadows can come from: the range and four tiles round it.
    let mut hash = 0xcbf29ce484222325u64;
    for y in first.1 - 4..first.1 + n.1 + 4 {
        for x in first.0 - 4..first.0 + n.0 + 4 {
            hash = (hash ^ u64::from(cast_height(map.get(Pos::new(x, y))))).wrapping_mul(0x100000001b3);
        }
    }
    let key = (step, t, first.0, first.1, n.0, n.1, hash);
    {
        let mut s = cache.0.borrow_mut();
        if s.key != Some(key) {
            s.tiles.clear();
            for ty in first.1..first.1 + n.1 {
                for tx in first.0..first.0 + n.0 {
                    s.tiles.push(shade_pixels(&sun, map, (tx, ty), t));
                }
            }
            s.key = Some(key);
            s.builds += 1;
        }
    }
    Some(Shade { state: cache.0.borrow(), first, nx: n.0 })
}

/// Darkens the pixels of one flat tile that are in the shadow mask, at its place `at` on the screen.
fn shade_tile(c: &mut Canvas, v: pane::Rect, mask: &[u16], at: (i32, i32), t: i32) {
    for &p in mask {
        let (sx, sy) = (at.0 + i32::from(p) % t, at.1 + i32::from(p) / t);
        if !v.contains(sx, sy) {
            continue;
        }
        if let Some(dark) = c.at(sx, sy).and_then(pal::shaded) {
            c.pixel(sx, sy, dark);
        }
    }
}

/// Whether a tile stops light: the walls and roofs of buildings, their doors, trees and rocks.
fn stops_light(map: &world::Map, x: i32, y: i32) -> bool {
    matches!(map.get(Pos::new(x, y)), Tile::Wall | Tile::Roof | Tile::Door | Tile::Tree | Tile::Rock)
}

/// Lifts the ground of one flat tile at its place on the screen `at`, `t` pixels a tile, where the
/// local light reaches it: the intensity from the sources that see the tile, scaled by the fade of
/// the minute, decides by a dither (`art::lighting::lit_pixel`) which pixels take the lifted colour of
/// their ground (`palette::lifted`). The pattern is fixed to the world, not the camera.
#[allow(clippy::too_many_arguments)]
fn lift_tile(c: &mut Canvas, v: pane::Rect, sources: &[light::Source], map: &world::Map, tile: (i32, i32), at: (i32, i32), t: i32, fade: u32) {
    let seen = light::seen_by(sources, tile, |x, y| stops_light(map, x, y));
    if seen.is_empty() {
        return;
    }
    for py in 0..t {
        for px in 0..t {
            let (sx, sy) = (at.0 + px, at.1 + py);
            if !v.contains(sx, sy) {
                continue;
            }
            let (wx, wy) = (tile.0 * t + px, tile.1 * t + py);
            let f = light::intensity_at(&seen, t, wx, wy) * fade / light::FULL;
            if f == 0 || !art::lighting::lit_pixel(f, wx, wy) {
                continue;
            }
            if let Some(lifted) = c.at(sx, sy).and_then(pal::lifted) {
                c.pixel(sx, sy, lifted);
            }
        }
    }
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

/// The most the camera moves in one frame, in sixteenths of a tile: half a tile, so that it
/// keeps up with the player at a run.
const CAM_STEP: i32 = 8;
/// How many tiles the camera leads the player's walk.
const LEAD_TILES: i32 = 2;
/// Frames the lead is held after the last step before the camera settles back.
const LEAD_HOLD: u32 = 12;
/// The most the world is zoomed: whole steps of pixel scale, 1 to this.
pub(crate) const ZOOM_MAX: i32 = 3;

/// Where the camera stands against the player: `off` is the camera's centre minus the player's
/// feet, in world pixels. It is a pure function of the player's moves, one frame at a time.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Cam {
    pub off: (i32, i32),
    prev: Option<(i32, i32)>,
    dir: (i32, i32),
    still: u32,
}

/// One easing step of an integer: a quarter of the way, at least one pixel, at most `max`, and
/// never past the goal, so that the camera does not overshoot.
fn ease(d: i32, max: i32) -> i32 {
    if d == 0 {
        return 0;
    }
    (d.abs() / 4).clamp(1, max).min(d.abs()) * d.signum()
}

impl Cam {
    /// One frame. `at` is the player's feet; `jump` the move that is a jump and not a walk;
    /// `room` how far the camera may stand from the player on each axis; `indoors` resets it.
    pub(crate) fn follow(&mut self, at: (i32, i32), tile: i32, room: (i32, i32), indoors: bool) {
        let prev = self.prev.replace(at);
        let delta = prev.map_or((0, 0), |p| (at.0 - p.0, at.1 - p.1));
        if indoors || delta.0.abs() > tile * 2 || delta.1.abs() > tile * 2 {
            *self = Cam { prev: Some(at), ..Cam::default() };
            return;
        }
        if delta == (0, 0) {
            self.still = self.still.saturating_add(1);
        } else {
            self.dir = (delta.0.signum(), delta.1.signum());
            self.still = 0;
        }
        let reach = |r: i32| (tile * LEAD_TILES).min(r * 3 / 4);
        let lead = if self.still < LEAD_HOLD { (self.dir.0 * reach(room.0), self.dir.1 * reach(room.1)) } else { (0, 0) };
        let max = (tile * CAM_STEP / 16).max(1);
        let one = |off: i32, delta: i32, lead: i32, room: i32| {
            let held = off - delta;
            (held + ease(lead - held, max)).clamp(-room, room)
        };
        self.off = (one(self.off.0, delta.0, lead.0, room.0), one(self.off.1, delta.1, lead.1, room.1));
    }
}

impl Game {
    /// The part of the world's rectangle the world is drawn in at this zoom: one zoomed pixel
    /// is `zoom` frame pixels, so the view holds a zoomth of the width and the height.
    pub(crate) fn view(&self) -> pane::Rect {
        let (v, z) = (self.screen.world, self.zoom.clamp(1, ZOOM_MAX));
        pane::Rect::new(v.x, v.y, (v.w + z - 1) / z, (v.h + z - 1) / z)
    }

    /// The camera follows the player; called once a frame after the step.
    pub(crate) fn follow(&mut self) {
        let v = self.view();
        let room = ((v.w / 2 - self.tile * 3 / 2).max(0), (v.h / 2 - self.tile * 3 / 2).max(0));
        let at = (self.x, self.y);
        self.cam.follow(at, self.tile, room, self.room.is_some());
    }

    /// Zoom one whole step in or out (`by` is +1 or -1), with a word in a toast. The same
    /// step again at an end of the range changes nothing and says nothing.
    pub(crate) fn zoom_by(&mut self, by: i32) {
        let to = (self.zoom + by.signum()).clamp(1, ZOOM_MAX);
        if to != self.zoom {
            self.zoom = to;
            self.toast = Some((format!("Zoom {to}x"), self.age + 120));
        }
    }

    /// The mouse as the game reads it at this zoom: over the world a point of the frame is a
    /// point of the zoomed view, and a wheel step with nothing open zooms.
    pub(crate) fn zoomed_mouse(&mut self, mut m: platform::Mouse) -> platform::Mouse {
        let s = self.screen;
        let over_world = s.world.contains(m.x, m.y) && (self.side_hidden() || !s.side.contains(m.x, m.y)) && !s.dock.is_some_and(|d| d.contains(m.x, m.y));
        if !m.over || !over_world {
            return m;
        }
        let quiet = self.conv.is_none() && self.offer.is_none() && self.reading.is_none() && self.pointer.menu.is_none() && self.winter_cursor().is_none();
        if m.wheel != 0 && quiet {
            self.zoom_by(m.wheel);
            m.wheel = 0;
        }
        if self.zoom > 1 {
            m.x = s.world.x + (m.x - s.world.x) / self.zoom;
            m.y = s.world.y + (m.y - s.world.y) / self.zoom;
        }
        m
    }
}

/// Draws the world, the side and the pointer into `frame`. At a zoom above one the world is
/// drawn at its smaller view and each pixel of it repeated `zoom` times each way, so that the
/// scale is always whole and the pixels stay square; the side is drawn after, at its own scale.
pub fn frame(frame: &mut platform::Frame, g: &mut Game) {
    let z = g.zoom.clamp(1, ZOOM_MAX);
    if z == 1 {
        game(&mut Canvas::new(frame), g);
        crate::side::draw(frame, g);
        crate::pointer::draw(&mut Canvas::new(frame), g);
        crate::devview::top(&mut Canvas::new(frame), g);
        return;
    }
    let (real, view) = (g.screen, g.view());
    let mut small = g.zoom_frame.take().filter(|scratch| scratch.size() == frame.size())
        .unwrap_or_else(|| platform::Frame::new(frame.w, frame.h));
    small.pixels.fill(0);
    small.palette = frame.palette;
    g.screen.world = view;
    g.zoom = 1;
    game(&mut Canvas::new(&mut small), g);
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
    crate::side::draw(frame, g);
    if !pointer_in_world {
        crate::pointer::draw(&mut Canvas::new(frame), g);
    }
    crate::devview::top(&mut Canvas::new(frame), g);
}

#[cfg(test)]
mod tests {
    use super::*;
    use platform::Frame;
    use world::joint::{self, Joint};

    #[test]
    fn the_shadow_mask_is_built_once_per_sun_step_and_camera() {
        let mut g = Game::new(&world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() }, 32);
        g.sim.advance(9 * 3600);
        let mut f = Frame::new(960, 540);
        frame(&mut f, &mut g);
        assert_eq!(g.shade.builds(), 1);
        g.anim += 1;
        frame(&mut f, &mut g);
        assert_eq!(g.shade.builds(), 1, "same sun step and camera: no rebuild");
        g.sim.advance(5 * 60);
        frame(&mut f, &mut g);
        assert!(g.shade.builds() <= 2, "a step of {SUN_STEP} minutes rebuilds at most once");
        let before = g.shade.builds();
        g.sim.advance(15 * 60);
        frame(&mut f, &mut g);
        assert_eq!(g.shade.builds(), before + 1, "a later sun step rebuilds");
    }

    #[test]
    fn the_cached_shadow_is_the_direct_shadow() {
        let g = Game::new(&world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() }, 32);
        let map = &g.sim.world().map;
        let t = g.tile;
        let (first, n) = ((4, 4), (14, 10));
        for minute in [9 * 60 + 7, 12 * 60, 17 * 60 + 3] {
            let cache = ShadeCache::default();
            let shade = shade_for(&cache, minute, map, first, n, t).unwrap();
            let (_, sun) = stepped_sun(minute);
            let sun = sun.unwrap();
            let height = |x: i32, y: i32| cast_height(map.get(Pos::new(x, y)));
            let mut dark = 0;
            for ty in first.1..first.1 + n.1 {
                for tx in first.0..first.0 + n.0 {
                    let mask = shade.tile(tx, ty);
                    for py in 0..t {
                        for px in 0..t {
                            let (wx, wy) = (tx * t + px, ty * t + py);
                            let direct = art::lighting::lit_pixel(sun.strength, wx, wy) && light::shadow_at(&sun, t, wx, wy, height);
                            let near = (ty - 3..=ty + 3).any(|y| (tx - 3..=tx + 3).any(|x| height(x, y) > 0));
                            assert_eq!(mask.contains(&((py * t + px) as u16)), direct && near, "minute {minute} pixel {wx},{wy}");
                            dark += usize::from(direct && near);
                        }
                    }
                }
            }
            assert!(dark > 0, "minute {minute}: some shadow in the sample");
        }
    }

    #[test]
    fn the_live_fence_uses_the_shared_rule() {
        // Every neighbourhood of a fence: a fence in the middle, each of the 16 patterns of its sides.
        let mut map = world::Map::new(3, Tile::Grass);
        for m in joint::MASKS {
            map.set(Pos::new(1, 1), Tile::Fence);
            for (dx, dy, bit) in joint::SIDES {
                map.set(Pos::new(1 + dx, 1 + dy), if m & bit != 0 { Tile::Fence } else { Tile::Grass });
            }
            assert_eq!(fence_mask(&map, 1, 1), m, "mask {m}");
            assert_eq!(Joint::of(fence_mask(&map, 1, 1)), Joint::of(m), "shape of mask {m}");
        }
        // An open gate and a shut gate both join the fence. Grass breaks the line.
        for (base, gate, base_mask, gate_mask) in [
            (Pos::new(0, 1), Pos::new(2, 1), joint::WEST, joint::EAST),
            (Pos::new(1, 0), Pos::new(1, 2), joint::NORTH, joint::SOUTH),
            (Pos::new(1, 0), Pos::new(2, 1), joint::NORTH, joint::EAST),
        ] {
            let mut gate_line = world::Map::new(3, Tile::Grass);
            gate_line.set(Pos::new(1, 1), Tile::Fence);
            gate_line.set(base, Tile::Fence);
            for (tile, expected) in [(Tile::Gate, base_mask | gate_mask), (Tile::GateOpen, base_mask | gate_mask), (Tile::Grass, base_mask)] {
                gate_line.set(gate, tile);
                assert_eq!(fence_mask(&gate_line, 1, 1), expected, "{gate:?} {tile:?}");
            }
        }

        // A generated town exercises a mixture of fences, gates and gaps.
        let params = world::Params { seed: 1, size: 44, people: 16, scenario: world::Scenario::Town };
        let g = Game::start(&params, 32, crate::journal::Journal::off());
        let map = &g.sim.world().map;
        let mut shapes = std::collections::BTreeSet::new();
        for y in 0..map.size() {
            for x in 0..map.size() {
                let p = Pos::new(x, y);
                if map.get(p) != Tile::Fence {
                    continue;
                }
                let mask = fence_mask(map, x, y);
                let expected = joint::mask_at(map, p, |t| matches!(t, Tile::Fence | Tile::Gate | Tile::GateOpen));
                assert_eq!(mask, expected, "fence at {x},{y}");
                shapes.insert(mask);
            }
        }
        assert!(shapes.len() >= 4, "the sample town shows {} fence masks", shapes.len());
    }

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
    fn a_sign_seen_in_the_first_frames_is_full_size() {
        assert!(matches!(track(901, 1, 0), Some((1, 8..=9))));
        assert!(matches!(track(902, 1, 40), Some((1, 8..=9))));
    }

    #[test]
    fn walkers_cycle_through_four_frames() {
        assert_eq!((0..4).map(|a| stride(a * 6, 0)).collect::<Vec<_>>(), [1, 2, 3, 4]);
        assert_ne!(stride(0, 0), stride(0, 1), "people are out of step by id");
    }

    /// Writes the signs growing and going to `target-A/shots/signs.ppm` to look at.
    #[test]
    #[ignore]
    fn write_the_strip_of_signs() {
        let mut fr = Frame::new(640, 480);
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

    fn street() -> Game {
        let mut g = Game::new(&world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() }, 32);
        g.sim.advance(6 * 3600);
        g
    }

    #[test]
    fn zoom_reuses_and_clears_the_scratch_frame() {
        let mut g = street();
        g.zoom = 2;
        g.screen = crate::screen::Screen::from_table_at(crate::screen::TABLE, 960, 540).unwrap();
        let mut display = platform::Frame::new(960, 540);
        frame(&mut display, &mut g);
        let first = display.pixels.clone();
        let scratch = g.zoom_frame.as_mut().unwrap();
        let allocation = scratch.pixels.as_ptr();
        scratch.pixels.fill(255);
        frame(&mut display, &mut g);
        assert_eq!(g.zoom_frame.as_ref().unwrap().pixels.as_ptr(), allocation);
        assert_eq!(display.pixels, first);
    }

    #[test]
    fn zoom_preserves_pixels_and_hits_when_the_frame_is_resized() {
        let mut g = street();
        let expected = (g.x, g.y);
        let target = g.hit(expected.0, expected.1);
        for (width, height) in [(640, 360), (960, 540), (640, 480)] {
            g.screen = crate::screen::Screen::from_table_at(crate::screen::TABLE, width, height).unwrap();
            let world = g.screen.world;
            for zoom in 1..=ZOOM_MAX {
                g.zoom = zoom;
                let (camera_x, camera_y) = g.camera();
                let origin = (expected.0 - camera_x, expected.1 - camera_y);
                let pointer = platform::Mouse {
                    x: world.x + (origin.0 - world.x + 1) * zoom - 1,
                    y: world.y + (origin.1 - world.y + 1) * zoom - 1,
                    over: true,
                    ..Default::default()
                };
                let mouse = g.zoomed_mouse(pointer);
                assert_eq!((mouse.x, mouse.y), origin, "{width}x{height}, {zoom}x");
                let actual = g.to_world(mouse.x, mouse.y);
                assert_eq!(actual, Some(expected));
                assert_eq!(actual.map(|(x, y)| g.hit(x, y)), Some(target));

                let mut display = Frame::new(width as usize, height as usize);
                frame(&mut display, &mut g);
                if zoom == 1 {
                    continue;
                }
                let scratch = g.zoom_frame.as_mut().unwrap();
                assert_eq!(scratch.size(), display.size());
                let backing = scratch.pixels.as_ptr();
                scratch.pixels.fill(255);
                let mut reused = Frame::new(width as usize, height as usize);
                frame(&mut reused, &mut g);
                assert_eq!(g.zoom_frame.as_ref().unwrap().pixels.as_ptr(), backing);
                g.zoom_frame = None;
                let mut fresh = Frame::new(width as usize, height as usize);
                frame(&mut fresh, &mut g);
                assert_eq!(reused.pixels, fresh.pixels, "{width}x{height}, {zoom}x");
                let mouse = g.zoomed_mouse(pointer);
                assert_eq!(g.to_world(mouse.x, mouse.y), Some(expected));
            }
        }
    }

    #[test]
    fn zoom_is_whole_steps() {
        let mut g = street();
        assert_eq!(g.zoom, 1);
        let mut seen = vec![g.zoom];
        for _ in 0..5 {
            g.zoom_by(1);
            seen.push(g.zoom);
        }
        for _ in 0..5 {
            g.zoom_by(-1);
            seen.push(g.zoom);
        }
        assert_eq!(seen, [1, 2, 3, 3, 3, 3, 2, 1, 1, 1, 1]);
        g.zoom_by(1);
        assert_eq!(g.toast.as_ref().map(|t| t.0.as_str()), Some("Zoom 2x"));
        // The view always holds a whole share of the world, and a frame pixel is `zoom` square pixels.
        for z in 1..=ZOOM_MAX {
            g.zoom = z;
            let (v, w) = (g.view(), g.screen.world);
            assert!(v.w * z >= w.w && (v.w - 1) * z < w.w && v.h * z >= w.h && (v.h - 1) * z < w.h, "zoom {z}");
        }
        // The pointer over the world is read in the zoomed view, never at a fraction.
        g.zoom = 2;
        let w = g.screen.world;
        let m = g.zoomed_mouse(platform::Mouse { x: w.x + 101, y: w.y + 51, over: true, ..Default::default() });
        assert_eq!((m.x, m.y), (w.x + 50, w.y + 25));
    }

    #[test]
    fn camera_never_overshoots() {
        let mut cam = Cam::default();
        let (t, room) = (32, (200, 120));
        let max = t * CAM_STEP / 16;
        let mut at = (1000, 1000);
        cam.follow(at, t, room, false);
        let mut centre = |cam: &Cam, at: (i32, i32)| (at.0 + cam.off.0, at.1 + cam.off.1);
        let mut last = centre(&cam, at);
        // Walk right and then down, fast and slow, stop, walk back.
        let legs = [((2, 0), 90), ((0, 4), 40), ((0, 0), 60), ((-2, 0), 70), ((0, 0), 80)];
        for (step, frames) in legs {
            for i in 0..frames as u32 {
                at = (at.0 + step.0, at.1 + step.1);
                let before = cam.off;
                cam.follow(at, t, room, false);
                let now = centre(&cam, at);
                assert!((now.0 - last.0).abs() <= max && (now.1 - last.1).abs() <= max, "moved too far at {step:?} {i}");
                assert!(cam.off.0.abs() <= room.0 && cam.off.1.abs() <= room.1);
                // Standing still, the offset goes straight to its goal and never crosses it.
                if step == (0, 0) && i >= LEAD_HOLD {
                    assert!(cam.off.0.abs() <= before.0.abs() && cam.off.1.abs() <= before.1.abs(), "backed off {before:?} -> {:?}", cam.off);
                    assert!(cam.off.0 * before.0 >= 0 && cam.off.1 * before.1 >= 0, "crossed zero {before:?} -> {:?}", cam.off);
                }
                last = now;
            }
        }
        let _ = &mut centre;
        assert_eq!(cam.off, (0, 0), "settled on the player");
    }

    #[test]
    fn camera_leads_the_walk_and_settles() {
        let mut cam = Cam::default();
        let (t, room) = (32, (200, 120));
        let mut at = (500, 500);
        cam.follow(at, t, room, false);
        assert_eq!(cam.off, (0, 0));
        for _ in 0..60 {
            at.0 += 2;
            cam.follow(at, t, room, false);
        }
        assert!(cam.off.0 > t, "led only {} px walking right", cam.off.0);
        assert_eq!(cam.off.1, 0);
        for _ in 0..200 {
            cam.follow(at, t, room, false);
        }
        assert_eq!(cam.off, (0, 0));
        // The same walk twice gives the same camera, and a door jump takes it with the player.
        let again = |n: i32| {
            let mut c = Cam::default();
            let mut a = (0, 0);
            for _ in 0..n {
                a.1 -= 3;
                c.follow(a, t, room, false);
            }
            c.off
        };
        assert_eq!(again(30), again(30));
        assert!(again(30).1 < -t);
        cam.follow((at.0 + 900, at.1), t, room, false);
        assert_eq!(cam.off, (0, 0));
    }

    #[test]
    fn wider_screen_shows_more_tiles_not_stretched() {
        let count = |w: i32, h: i32| {
            let mut g = street();
            g.screen = crate::screen::Screen::from_table_at(crate::screen::TABLE, w, h).unwrap();
            let v = g.view();
            // Whole and partial tiles across and down; a tile is `g.tile` pixels square at every shape.
            ((v.w + g.tile - 1) / g.tile, (v.h + g.tile - 1) / g.tile, g.tile)
        };
        let (a, b, c) = (count(960, 540), count(960, 600), count(1260, 540));
        let wide = count(2520, 1080);
        // 16:10 at the same width is taller; 21:9 is wider than 16:9; the tile never changes.
        assert_eq!((a.2, b.2, c.2, wide.2), (32, 32, 32, 32));
        assert!(b.1 > a.1 && b.0 == a.0, "16:10 shows more rows: {a:?} {b:?}");
        assert!(c.0 > a.0 && c.1 == a.1, "21:9 shows more columns: {a:?} {c:?}");
        assert!(wide.0 > a.0 && wide.1 > a.1, "{a:?} {wide:?}");
        // Zoomed by 2, a screen of the same shape shows half the tiles across, never a fraction of a pixel.
        let mut g = street();
        g.zoom = 2;
        g.screen = crate::screen::Screen::from_table_at(crate::screen::TABLE, 960, 540).unwrap();
        assert_eq!(g.view().w, g.screen.world.w / 2);
    }

    /// Advances the town to a game hour of the day, however far that is ahead.
    fn clock_at(g: &mut Game, hour: u64) {
        let now = g.sim.now().0 % kernel::GameTime::DAY;
        let want = hour * kernel::GameTime::HOUR;
        g.sim.advance(((want + kernel::GameTime::DAY - now) % kernel::GameTime::DAY) as u32);
    }

    #[test]
    fn a_window_glows_when_its_people_are_home_at_night() {
        let mut g = Game::new(&world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() }, 32);
        let mut seen = 0;
        for hour in [19, 20, 21, 22] {
            clock_at(&mut g, hour);
            let lit = lit_places(&g);
            for b in g.sim.bodies() {
                let Some(place) = b.inside else { continue };
                let p = g.sim.world().place(place);
                if !p.indoor || b.activity == Activity::Sleep {
                    continue;
                }
                seen += 1;
                assert!(lit.iter().any(|q| q.id == p.id), "{} awake at {hour}:00 and not lit", p.name);
            }
        }
        assert!(seen > 0, "nobody awake indoors at night on seed 1");
        // Asleep: a house whose only people are asleep is dark at 2 o'clock.
        clock_at(&mut g, 2);
        let lit = lit_places(&g);
        let mut asleep_alone = 0;
        for p in g.sim.world().places.iter().filter(|p| p.indoor && !g.public_open(p.id)) {
            let inside: Vec<_> = g.sim.bodies().iter().filter(|b| b.inside == Some(p.id)).collect();
            if !inside.is_empty() && inside.iter().all(|b| b.activity == Activity::Sleep) {
                asleep_alone += 1;
                assert!(!lit.iter().any(|q| q.id == p.id), "{} asleep at 2:00 and lit", p.name);
            }
        }
        assert!(asleep_alone > 0, "nobody asleep indoors at 2:00 on seed 1");
    }

    #[test]
    fn the_inn_glows_while_open() {
        let mut g = Game::new(&world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() }, 32);
        let inn = g.sim.world().places.iter().find(|p| p.kind == world::PlaceKind::Tavern).expect("an inn").id;
        let name = g.sim.world().place(inn).name.clone();
        let shown = |g: &Game| lit_places(g).iter().any(|q| q.id == inn);
        clock_at(&mut g, 19);
        assert!(g.public_open(inn) && shown(&g), "open at 19:00 and not lit");
        clock_at(&mut g, 23);
        assert!(!g.public_open(inn), "shut at 23:00");
        let awake_inside = g.sim.bodies().iter().any(|b| b.inside == Some(inn) && b.activity != Activity::Sleep);
        assert_eq!(shown(&g), awake_inside, "{name} shut at 23:00 lit by the hours");
    }
}
