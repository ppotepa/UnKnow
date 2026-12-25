//! Names and words of the session: selectors of the town's people, first names, the clock, the world a seed makes.

use kernel::{GameTime, PersonId};

use super::Scene;
use crate::dialogs::scenario::Sel;

/// The selector a word names in `world`: a number is a person's id; a trade is the first of that trade;
/// otherwise the first resident with that first name.
pub(super) fn selector(world: &world::World, word: &str, seed: u64) -> Result<Sel, String> {
    if let Ok(n) = word.parse::<u32>() {
        return if world.people.iter().any(|p| p.id.0 == n) {
            Ok(Sel::Id(n))
        } else {
            Err(format!("nobody has the id {n} in the town of seed {seed}"))
        };
    }
    if let Some(p) = world.people.iter().find(|p| p.trade.eq_ignore_ascii_case(word)) {
        return Ok(Sel::Role(p.trade.clone()));
    }
    if let Some(p) = world.people.iter().find(|p| first_name(&p.name).eq_ignore_ascii_case(word)) {
        return Ok(Sel::Id(p.id.0));
    }
    Err(format!("nobody matches {word:?} in the town of seed {seed}"))
}

/// The person a selector finds in `world`, the same way `play::setup` finds the resident.
pub(super) fn person_of(world: &world::World, sel: &Sel) -> Option<PersonId> {
    match sel {
        Sel::Id(n) => world.people.iter().find(|p| p.id.0 == *n).map(|p| p.id),
        Sel::Role(r) => world.people.iter().find(|p| &p.trade == r).map(|p| p.id),
        Sel::Name(n) => world.people.iter().find(|p| crate::dialogs::play::named(p, n)).map(|p| p.id),
    }
}

pub(crate) fn first_name(name: &str) -> String {
    name.split_whitespace().next().unwrap_or("someone").to_string()
}

/// The clock of a game second: `d1 10:00` for the first day of the session, which began on game day `day0`.
pub(super) fn clock_text(now: u64, day0: u64) -> String {
    let in_day = now % GameTime::DAY;
    format!("d{} {:02}:{:02}", now / GameTime::DAY - day0 + 1, in_day / 3600, in_day % 3600 / 60)
}

/// The world `build_town` makes for a seed: the same people, traits aside.
pub(super) fn genesis_world(seed: u64, small: bool) -> Result<world::World, String> {
    let (size, people) = if small { (44, 16) } else { (world::Params::default().size, world::Params::default().people) };
    genesis::try_generate(&world::Params { seed, size, people, ..world::Params::default() }).map_err(|e| e.to_string())
}

/// The profile name `build_town` takes: the scene's profile, or with its switches the `profile+switch+...` form
/// (the base set of switches is every one for the full profile, none otherwise).
pub(super) fn profile_text(scene: &Scene) -> String {
    if scene.switches.is_empty() {
        return scene.profile.clone();
    }
    let mut names: Vec<String> = if scene.profile == "full" {
        town::features::Organic::NAMES.iter().map(|n| n.to_string()).collect()
    } else {
        Vec::new()
    };
    for (name, on) in &scene.switches {
        names.retain(|n| n != name);
        if *on {
            names.push(name.clone());
        }
    }
    if names.is_empty() {
        format!("{}+none", scene.profile)
    } else {
        format!("{}+{}", scene.profile, names.join("+"))
    }
}
