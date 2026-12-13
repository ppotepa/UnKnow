//! Draws a play session. Reads the game, never changes it.

use crate::game::Game;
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

fn face(expression: Expression) -> Face {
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

fn figure(look: Look, f: sim::Facing, face: Face, stride: u32) -> Figure {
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

fn percent(value: kernel::Unit) -> u32 {
    value.0 as u32 * 100 / 65535
}

pub fn game(c: &mut Canvas, g: &Game) {
    let t = g.tile;
    let world = g.sim.world();
    // The camera keeps the player in the middle of the screen.
    let (cam_x, cam_y) = (g.x - W / 2, g.y - H / 2 - t / 4);
    let (first_x, first_y) = (cam_x.div_euclid(t), cam_y.div_euclid(t));
    for ty in first_y..=first_y + H / t + 1 {
        for tx in first_x..=first_x + W / t + 1 {
            let variant = draw(world.params.seed, stream::TERRAIN, tx as i64 as u64, ty as i64 as u64, 0) as u32;
            tiles::tile(c, tx * t - cam_x, ty * t - cam_y, t, art(world.map.get(Pos::new(tx, ty))), variant, g.age);
        }
    }

    // People and the player, drawn from the back of the scene to the front.
    let step = (g.age / 8) as u32 % 2 + 1;
    let mut actors: Vec<(i32, i32, Figure)> = Vec::new();
    for (i, body) in g.sim.bodies().iter().enumerate() {
        if body.inside.is_some() {
            continue;
        }
        let who = PersonId(i as u32);
        let (x, y) = g.feet(who);
        if x < cam_x - t || x > cam_x + W + t || y < cam_y - t || y > cam_y + H + 2 * t {
            continue;
        }
        let look = world.person(who).look;
        let expression = g.sim.tension(who).expression();
        actors.push((y, x, figure(look, body.facing, face(expression), if body.moving { step } else { 0 })));
    }
    let stride = if g.walked > 0 { (g.walked / 8) % 2 + 1 } else { 0 };
    actors.push((g.y, g.x, figure(g.look, g.facing, Face::Neutral, stride)));
    actors.sort_by_key(|a| (a.0, a.1));
    for (y, x, f) in &actors {
        sprite::person(c, x - cam_x, y - cam_y, t / 16, f);
    }

    for b in &g.bubbles {
        let (x, y) = g.feet(b.who);
        // A speaker who went indoors or walked off the screen takes the bubble along.
        let seen = (0..W).contains(&(x - cam_x)) && (0..H + t).contains(&(y - cam_y));
        if seen && g.sim.bodies()[b.who.index()].inside.is_none() {
            ui::bubble(c, x - cam_x, y - cam_y - t * 23 / 16, &b.text);
        }
    }

    header(c, g);
    if let Some(d) = &g.dialogue {
        ui::dialogue(c, &d.name, &d.text);
    } else if g.nearest().is_some() {
        hint(c, "Z  talk");
    }
    if g.overlay {
        overlay(c, g);
    }
}

fn header(c: &mut Canvas, g: &Game) {
    let now = g.sim.now();
    let text = format!(
        "{}   day {}  {:02}:{:02}{}",
        g.sim.world().name,
        now.day() + 1,
        now.hour(),
        now.minute(),
        if g.pace > 1 { "  >>" } else { "" }
    );
    let width = c.text_width(&text, 1) + 16;
    ui::panel(c, 4, 4, width, 18);
    c.text(12, 9, &text, pal::INK, 1);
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
    let counts = format!("world {}%  outdoors {}/{}", world, outdoors, g.sim.bodies().len());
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
}
