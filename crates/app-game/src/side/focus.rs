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

/// What is in the ring: the person in a talk shown in the side, the target of an open list
/// of offers, else the nearest target.
pub(crate) fn target(g: &Game) -> Option<Target> {
    // While the box is open the card shows who the line is for, wherever the ring is.
    if super::say::typing(g) {
        if let Some(who) = super::say::addressee(g) {
            return Some(Target::Person(who));
        }
    }
    if let Some(c) = g.conv.as_ref().filter(|_| super::composer::talking(g)) {
        return Some(Target::Person(c.who));
    }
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
    match (t, known_keeper(g, t)) {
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

/// The keeper of a target when the player may name them: in sight (in the same room or
/// both outdoors), or their name was learnt from a sign or a talk. A keeper inside a
/// store the player stands outside of is not.
pub(crate) fn known_keeper(g: &Game, t: Target) -> Option<kernel::PersonId> {
    let k = g.keeper(t)?;
    let learnt = g.known.get(k).is_some_and(|a| a.name.is_some());
    (matches!(t, Target::Person(_)) || g.with_player(k) || learnt).then_some(k)
}

/// What the character knows of a target, a sentence each. While the list of offers is
/// open it is the list itself, the cursor's row marked, the same rows the world shows.
fn lines(g: &Game, t: Target) -> Vec<String> {
    if let Some(menu) = g.offer.as_ref().filter(|m| m.target == t) {
        return g.offers(t).iter().enumerate().map(|(i, o)| format!("{} {}", if i == menu.cursor { ">" } else { "-" }, o.label())).collect();
    }
    let world = g.sim.world();
    match t {
        Target::Person(who) => person_lines(g, who),
        Target::Stall(_) => vec!["Goods are sold here.".to_string()],
        Target::Store(id) => {
            let mut out = Vec::new();
            match (g.shut_words(id), crate::room::hours(g, id)) {
                (Some(shut), _) => out.push(shut),
                (None, Some((from, to))) => out.push(format!("Open from {from} to {to}.")),
                _ => {}
            }
            // Who is inside is said only when the player can see or has learnt it.
            if g.keeper(t).is_some() && known_keeper(g, t).is_some() {
                out.push("Someone keeps the counter.".to_string());
            }
            out
        }
        Target::Door(id) => match (g.shut_words(id), crate::room::hours(g, id)) {
            (Some(shut), _) => vec![shut],
            (None, Some((from, to))) => vec!["A way in.".to_string(), format!("Open from {from} to {to}.")],
            _ => vec!["A way in.".to_string()],
        },
        Target::Board => {
            let n = g.board.notes.len();
            vec![if n == 1 { "1 notice is pinned here.".to_string() } else { format!("{n} notices are pinned here.") }]
        }
        Target::Beast(_) => vec!["A wild animal. It may hurt you.".to_string()],
        Target::Exit => vec![format!("Back out to {}.", world.name)],
    }
}

/// How the character knows a person: the name and how it was learnt, the face, the work
/// seen. Nothing of the person's own mind.
fn person_lines(g: &Game, who: kernel::PersonId) -> Vec<String> {
    let world = g.sim.world();
    let day = |d: u32| super::status::day_number(g, u64::from(d));
    let mut out = Vec::new();
    match g.known.get(who) {
        Some(a) if a.linked => {
            let how = a.name.map_or_else(String::new, |f| format!(", {} on day {}", f.how.words(&|p| g.known.short_label(world, p)), day(f.day)));
            out.push(format!("You know them by name{how}."));
        }
        _ => out.push("You have not learnt their name.".to_string()),
    }
    if let Some(f) = g.known.get(who).and_then(|a| a.face) {
        out.push(format!("First seen on day {}.", day(f.day)));
    }
    if let Some((f, work)) = g.known.get(who).and_then(|a| a.trade.as_ref()) {
        out.push(format!("Seen at work as a {work}, day {}.", day(f.day)));
    }
    out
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
/// would reach them (in organic normal play T opens the typed chat, "Chat"), E opens the list
/// of everything else. None while a list or a menu already has the keys.
pub(crate) fn offers(g: &Game, t: Target) -> Vec<(char, String)> {
    if g.busy() {
        return Vec::new();
    }
    let talk = matches!(t, Target::Person(p) if g.nearest() == Some(p));
    let mut out = Vec::new();
    let mut rest: Vec<&str> = Vec::new();
    if talk && g.typed_talk() {
        out.push(('T', "Chat".to_string()));
    }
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
    let mut lines = vec![format!("You are {health}."), "Nobody and nothing is within reach.".to_string()];
    if let Some(w) = &g.winter {
        let (day, span) = (w.clock.day(g.sim.now()), w.clock.span.days());
        lines.push(format!("Day {day} of {span}. The bell rings at {:02}:{:02}.", w.clock.bell.hour(), w.clock.bell.minute()));
    }
    let figure = crate::view::figure(g.look, sim::Facing::Down, crate::view::face(g.player_tension.expression()), 0);
    Focus {
        title: "You".to_string(),
        lines,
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
    let mut scratch = platform::Frame::new(w as usize, h as usize);
    scratch.pixels.fill(CLEAR);
    // The feet stand at (fx, fy) on a scratch frame large enough for the figure.
    let (fx, fy) = (w / 2, h - 4);
    present::sprite::person(&mut present::canvas::Canvas::new(&mut scratch), fx, fy, UNIT, f);
    let stride = w;
    let mut px = vec![pal::GRASS; (w * h) as usize];
    for y in 0..h {
        for x in 0..w {
            let c = scratch.pixels[(y * stride + x) as usize];
            px[(y * w + x) as usize] = if c != CLEAR { c } else if y >= h - 6 { pal::PATH } else { pal::GRASS };
        }
    }
    Portrait { w, px, clear: CLEAR }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_store_does_not_name_a_keeper_who_is_inside_and_unseen() {
        let mut g = Game::new(&world::Params { seed: 2, size: 44, people: 16, ..world::Params::default() }, 32);
        g.sim.advance(10 * 3600);
        let store = (0..g.sim.world().places.len() as u32).map(kernel::PlaceId).find(|&id| {
            let t = Target::Store(id);
            g.sim.world().place(id).kind == PlaceKind::Store && g.keeper(t).is_some_and(|k| g.sim.bodies()[k.index()].inside == Some(id))
        });
        let Some(id) = store else { return };
        let t = Target::Store(id);
        let k = g.keeper(t).unwrap();
        g.known = Default::default();
        assert!(!g.with_player(k));
        assert_eq!(known_keeper(&g, t), None);
        assert_eq!(title(&g, t), g.sim.world().place(id).name);
        assert!(lines(&g, t).iter().all(|l| !l.contains("keeps the counter")));
        g.known.introduce(k, crate::known::How::Board, 0);
        assert_eq!(known_keeper(&g, t), Some(k));
        assert!(title(&g, t).contains("kept by"));
    }
}
