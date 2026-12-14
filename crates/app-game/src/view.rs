//! Draws a play session. Reads the game, never changes it.

use crate::converse::Stage;
use crate::game::{Game, Target};
use kernel::rng::stream;
use kernel::{draw, PersonId};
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

fn percent(value: kernel::Unit) -> u32 {
    value.0 as u32 * 100 / 65535
}

/// One figure to draw: feet, the figure, and a sign over the head in a colour.
type Actor = (i32, i32, Figure, Option<&'static [u8; 8]>, u8);

pub fn game(c: &mut Canvas, g: &Game) {
    if g.conv.is_some() {
        talk_screen(c, g);
        return;
    }
    if g.inv.is_some() {
        crate::things::inventory(c, g);
        return;
    }
    if g.reading.is_some() {
        crate::beasts::board_screen(c, g);
        return;
    }
    let t = g.tile;
    let world = g.sim.world();
    // The camera keeps the player in the middle of the screen, or shows the whole room.
    let (cam_x, cam_y) = match &g.room {
        Some(r) => crate::interior::camera(r, g.x, g.y, t),
        None => (g.x - W / 2, g.y - H / 2 - t / 4),
    };
    if let Some(r) = &g.room {
        crate::interior::room(c, r, (cam_x, cam_y), t);
    } else {
        let (first_x, first_y) = (cam_x.div_euclid(t), cam_y.div_euclid(t));
        for ty in first_y..=first_y + H / t + 1 {
            for tx in first_x..=first_x + W / t + 1 {
                let variant = draw(world.params.seed, stream::TERRAIN, tx as i64 as u64, ty as i64 as u64, 0) as u32;
                let here = world.map.get(Pos::new(tx, ty));
                let mask = if here == Tile::Fence { fence_mask(&world.map, tx, ty) } else { 0 };
                tiles::tile_joined(c, tx * t - cam_x, ty * t - cam_y, t, art(here), variant, g.age, mask);
            }
        }
    }

    // People and the player, drawn from the back of the scene to the front.
    let step = (g.age / 8) as u32 % 2 + 1;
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
        if x < cam_x - t || x > cam_x + W + t || y < cam_y - t || y > cam_y + H + 2 * t {
            continue;
        }
        let look = world.person(who).look;
        let expression = g.sim.tension(who).expression();
        let (turn, walking) = if g.room.is_some() { (sim::Facing::Down, false) } else { (body.facing, body.moving) };
        let figure = figure(look, turn, face(expression), if walking { step } else { 0 });
        let heard = g.marks.iter().any(|m| m.0 == who);
        actors.push((y, x, figure, if heard { Some(&EAR) } else { mark(expression) }, if heard { pal::ACCENT } else { pal::INK }));
    }
    let stride = if g.walked > 0 { (g.walked / 8) % 2 + 1 } else { 0 };
    actors.push((g.y, g.x, figure(g.look, g.facing, Face::Neutral, stride), None, pal::INK));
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
        for b in g.beasts.iter().filter(|b| b.alive) {
            crate::beasts::beast(c, b.beast, b.at.x * t - cam_x, b.at.y * t - cam_y, t, g.age);
        }
    }
    for (y, x, f, sign, ink) in &actors {
        sprite::person(c, x - cam_x, y - cam_y, u, f);
        if let Some(rows) = sign {
            let (side, left, top) = (8 * u + 4, x - cam_x - 4 * u - 2, y - cam_y - 23 * u - 8 * u - 6);
            c.fill(left, top, side, side, pal::PAPER);
            c.outline(left, top, side, side, pal::INK);
            c.pattern(left + 2, top + 2, &rows[..], 8, u as u32, *ink);
        }
    }

    if g.overlay && g.room.is_none() {
        counts(c, g, cam_x, cam_y);
    }

    for b in &g.bubbles {
        let (x, y) = g.feet(b.who);
        // A speaker who went indoors or walked off the screen takes the bubble along.
        let seen = (0..W).contains(&(x - cam_x)) && (0..H + t).contains(&(y - cam_y));
        if seen && g.with_player(b.who) {
            ui::bubble(c, x - cam_x, y - cam_y - t * 23 / 16, &b.text);
        }
    }

    header(c, g);
    if let Some((text, _)) = &g.toast {
        toast(c, text);
    }
    if let Some(menu) = &g.offer {
        offers(c, g, menu.target, menu.cursor);
    } else if g.target().is_some() {
        hint(c, "Z act   Tab your things");
    } else {
        hint(c, "Tab your things");
    }
    if g.overlay {
        overlay(c, g);
    }
}

fn header(c: &mut Canvas, g: &Game) {
    let now = g.sim.now();
    let world = g.sim.world();
    let text = format!(
        "{}   day {}  {:02}:{:02}   health {}{}",
        g.room_place().map_or(&world.name, |p| &world.place(p).name),
        now.day() + 1,
        now.hour(),
        now.minute(),
        g.soc.health[g.player.index()],
        if g.pace > 1 { "  >>" } else { "" }
    );
    let width = c.text_width(&text, 1) + 16;
    ui::panel(c, 4, 4, width, 18);
    c.text(12, 9, &text, pal::INK, 1);
}

/// A line about what just happened, over the hint at the foot of the screen.
fn toast(c: &mut Canvas, text: &str) {
    let lines = ui::wrap(text, W - 64);
    let width = lines.iter().map(|l| c.text_width(l, 1)).max().unwrap_or(0) + 16;
    let h = lines.len() as i32 * 12 + 8;
    let (x, y) = ((W - width) / 2, H - 34 - h);
    ui::panel(c, x, y, width, h);
    for (i, l) in lines.iter().enumerate() {
        c.text(x + 8, y + 5 + i as i32 * 12, l, pal::INK, 1);
    }
}

fn hint(c: &mut Canvas, text: &str) {
    let width = c.text_width(text, 1) + 16;
    ui::panel(c, (W - width) / 2, H - 26, width, 18);
    c.text((W - width) / 2 + 8, H - 21, text, pal::INK, 1);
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
    let (x, y, w) = (W - 204, 28, 200);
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
fn offers(c: &mut Canvas, g: &Game, target: Target, cursor: usize) {
    let world = g.sim.world();
    let title = match (target, g.keeper(target)) {
        (Target::Person(who), _) => format!("{}, {}", world.person(who).name, world.person(who).trade),
        (Target::Stall(_), Some(k)) => format!("A stall, kept by {}", world.person(k).name),
        (Target::Store(id), Some(k)) => format!("{}, kept by {}", world.place(id).name, world.person(k).name),
        (Target::Board, _) => format!("The notice board of {}", world.name),
        (Target::Beast(i), _) => crate::beasts::title(g.beasts[i].beast).to_string(),
        _ => "Nobody keeps it now".to_string(),
    };
    let list = g.offers(target);
    let title = ui::wrap(&title, W - 80);
    let widest = title.iter().map(|l| c.text_width(l, 1)).max().unwrap_or(0);
    let w = widest.max(c.text_width("Give your meat to the stores", 1) + 12).max(120) + 24;
    let top = 12 + title.len() as i32 * 12;
    let h = top + list.len() as i32 * 14 + 14;
    let (x, y) = ((W - w) / 2, H - h - 8);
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
        if (-t..W).contains(&x) && (-t..H).contains(&y) {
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
    c.text(180, 30, &person.name, pal::INK, 2);
    let met = g.soc.minds.relation(who, g.player).familiarity > 3;
    let about = format!("{}, {}  -  {}", person.trade, person.age, if met { "knows you" } else { "a stranger to them" });
    c.text(180, 54, &about, pal::INK, 1);
    let count = format!("exchange {} of 6", conv.talk.exchanges());
    c.text(180, 68, &count, pal::SHADE, 1);
    crate::things::player_badge(c, g, W - 76, 30);
    let said = wrapped(&conv.said, W - 264, 1);
    for (i, line) in said.iter().enumerate() {
        c.text(180, 92 + i as i32 * 12, line, pal::SHADE, 1);
    }
    if !conv.overheard.is_empty() {
        let names: Vec<String> = conv.overheard.iter().map(|&p| g.names().short(p)).collect();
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

/// The player's menu: where the choice stands, a window of rows, and the keys.
fn composer(c: &mut Canvas, g: &Game) {
    let Some(conv) = &g.conv else { return };
    let (x, y, w, h) = (24, 336, W - 48, 128);
    ui::panel(c, x, y, w, h);
    let title = match conv.stage {
        Stage::Group => "You:".to_string(),
        Stage::Act => format!("You: {} ...", crate::converse::GROUPS[conv.group].0.to_lowercase()),
        Stage::Topic => format!("You: {} ... about what?", conv.act.name()),
        Stage::Tone => format!("You: {} ... how?", conv.act.name()),
        Stage::Over => "The talk is over.".to_string(),
        Stage::Wares => format!("You have {} coins. Buy or sell:", g.soc.goods[g.player.index()].coins),
        Stage::Bid => conv.deal.map_or(String::new(), |d| format!("You: the {} ... for how much?", d.item.name())),
    };
    c.text(x + 12, y + 8, &title, pal::INK, 1);
    let rows = g.menu();
    // Each row wraps by words; the window starts late enough for the cursor row to show.
    let cells: Vec<Vec<String>> = rows.iter().map(|r| wrapped(&r.label, w - 56, 2)).collect();
    let height = |i: usize| cells[i].len().max(1) as i32 * 16 + 4;
    let budget = h - 24 - 18;
    let mut first = 0;
    while first < conv.cursor && (first..=conv.cursor).map(height).sum::<i32>() > budget {
        first += 1;
    }
    let mut ry = y + 24;
    for (i, cell) in cells.iter().enumerate().skip(first) {
        if ry + height(i) > y + 24 + budget {
            break;
        }
        if i == conv.cursor {
            c.fill(x + 8, ry - 2, w - 16, height(i) - 1, pal::ACCENT);
            c.text(x + 16, ry, ">", pal::PAPER, 2);
        }
        for (k, line) in cell.iter().enumerate() {
            c.text(x + 40, ry + k as i32 * 16, line, if i == conv.cursor { pal::PAPER } else { pal::INK }, 2);
        }
        ry += height(i);
    }
    if rows.len() > 1 {
        let more = format!("{}/{}", conv.cursor + 1, rows.len());
        c.text(x + w - 12 - c.text_width(&more, 1), y + 8, &more, pal::SHADE, 1);
    }
    c.text(x + 12, y + h - 14, "Up/Down choose   Z confirm   X back", pal::SHADE, 1);
}
