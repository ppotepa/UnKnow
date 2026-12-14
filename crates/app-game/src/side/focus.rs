//! The focus card: whoever or whatever is in the ring, worded as the character
//! knows it, with the actions whose key works now. With nothing in the ring it
//! shows the character.

use crate::game::{Game, Offer, Target};
use pane::model::{Focus, Portrait};
use present::palette as pal;
use world::PlaceKind;

/// The width and height of the small picture on the card.
const FACE: (i32, i32) = (42, 60);
/// Pixels of the figure per unit of the sprite.
const UNIT: i32 = 2;

/// What is in the ring: the target of an open list of offers, else the nearest target.
pub(crate) fn target(g: &Game) -> Option<Target> {
    match g.offer.as_ref() {
        Some(menu) => Some(menu.target),
        None => g.target(),
    }
}

/// The card of what is in the ring, from what the character knows of it.
pub(crate) fn model(g: &Game) -> Focus {
    let Some(t) = target(g) else { return yourself(g) };
    Focus { title: capital(&title(g, t)), lines: lines(g, t), offers: offers(g, t), portrait: portrait(g, t) }
}

/// A sentence with its first letter capital.
fn capital(s: &str) -> String {
    let mut cs = s.chars();
    cs.next().map_or(String::new(), |f| f.to_uppercase().chain(cs).collect())
}

/// The name of a target as the character may call it: a person by name only when the
/// name is tied to the face, else by what can be seen of them.
pub(crate) fn title(g: &Game, t: Target) -> String {
    let world = g.sim.world();
    match (t, g.keeper(t)) {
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
    }
}

/// What the character knows of a target, a sentence each.
fn lines(g: &Game, t: Target) -> Vec<String> {
    match t {
        Target::Person(who) if g.known.recognised(who) => vec!["You know them by name.".to_string()],
        Target::Person(_) => vec!["You have not learnt their name.".to_string()],
        _ => Vec::new(),
    }
}

/// The word for an offer on the card. A door says "Enter" whether or not the player was
/// asked in: which one it is would tell what the people inside think.
fn word(o: Offer) -> &'static str {
    match o {
        Offer::Intrude => Offer::Enter.label(),
        _ => o.label(),
    }
}

/// The actions with the key that does them now: T talks to the person in the ring when T
/// would reach them, E opens the list of everything else. None while a list or a menu
/// already has the keys.
pub(crate) fn offers(g: &Game, t: Target) -> Vec<(char, String)> {
    if g.busy() {
        return Vec::new();
    }
    let talk = matches!(t, Target::Person(p) if g.nearest() == Some(p));
    let mut out = Vec::new();
    let mut rest: Vec<&str> = Vec::new();
    for o in g.offers(t) {
        if o == Offer::Talk && talk {
            out.push(('T', word(o).to_string()));
        } else if !rest.contains(&word(o)) {
            rest.push(word(o));
        }
    }
    if let Some(first) = rest.first() {
        let label = if rest.len() > 1 { format!("{first} +{}", rest.len() - 1) } else { first.to_string() };
        out.push(('E', label));
    }
    out
}

/// The character's own card, with nothing in the ring.
fn yourself(g: &Game) -> Focus {
    let health = super::status::health_word(g.soc.health[g.player.index()]);
    let figure = crate::view::figure(g.look, sim::Facing::Down, crate::view::face(g.player_tension.expression()), 0);
    Focus {
        title: "You".to_string(),
        lines: vec![format!("You are {health}."), "Nobody and nothing is within reach.".to_string()],
        offers: Vec::new(),
        portrait: Some(picture(&figure)),
    }
}

/// The picture of a person in the ring, as the street shows them; none for anything else.
fn portrait(g: &Game, t: Target) -> Option<Portrait> {
    let Target::Person(who) = t else { return None };
    let look = g.sim.world().person(who).look;
    let face = crate::view::face(g.sim.tension(who).expression());
    Some(picture(&crate::view::figure(look, sim::Facing::Down, face, 0)))
}

/// A figure standing on grass, cut out as a block of palette indexes.
fn picture(f: &present::sprite::Figure) -> Portrait {
    const CLEAR: u8 = 255;
    let (w, h) = FACE;
    let mut scratch = platform::Frame::new();
    scratch.pixels.fill(CLEAR);
    // The feet stand at (fx, fy) on a scratch frame large enough for the figure.
    let (fx, fy) = (w / 2, h - 4);
    present::sprite::person(&mut present::canvas::Canvas::new(&mut scratch), fx, fy, UNIT, f);
    let stride = platform::SCREEN_W as i32;
    let mut px = vec![pal::GRASS; (w * h) as usize];
    for y in 0..h {
        for x in 0..w {
            let c = scratch.pixels[(y * stride + x) as usize];
            px[(y * w + x) as usize] = if c != CLEAR { c } else if y >= h - 6 { pal::PATH } else { pal::GRASS };
        }
    }
    Portrait { w, px, clear: CLEAR }
}
