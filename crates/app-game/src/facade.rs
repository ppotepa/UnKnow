//! The facade of each building in view: its wall, roof, door, chimney, sign and wear, chosen from the
//! place's kind, the coins of the people who live and work in it, its hearth, the season and whether
//! it shows its light. The picture comes from `art::buildings::building` and is kept by the sprite cache.

use crate::game::Game;
use crate::view::sprites::{sprite, Placed, SpriteKey};
use art::buildings::{DoorKind, FacadeArt, RoofKind, WallKind};
use art::cell::Dice;
use kernel::Season;
use pane::{glyph, profession_id, IconId};
use world::{rooms, Place, PlaceKind};

/// The wealth of a building's people, from the mean coins of those who live or work in it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Wealth {
    Poor,
    Middling,
    Wealthy,
}

/// The band of an amount of coins: below 10 is poor, 10 to 40 middling, above 40 wealthy. Used for a
/// place's mean and for a person's own coins (the figures' clothes).
pub(crate) fn of_coins(coins: u64) -> Wealth {
    match coins {
        0..=9 => Wealth::Poor,
        10..=40 => Wealth::Middling,
        _ => Wealth::Wealthy,
    }
}

/// Mean coins of the people who live or work in the place; with no one in or at it, middling.
fn wealth_of(g: &Game, place: &Place) -> Wealth {
    let (mut sum, mut n) = (0u64, 0u64);
    for p in g.sim.world().people.iter().filter(|p| p.home == place.id || p.work == place.id) {
        sum += u64::from(g.soc.goods.get(p.id.index()).map_or(0, |h| h.coins));
        n += 1;
    }
    of_coins(if n == 0 { 20 } else { sum / n })
}

/// The trade that stands for a kind of place when no one works there.
fn default_trade(kind: PlaceKind) -> &'static str {
    match kind {
        PlaceKind::Tavern => "host",
        PlaceKind::Store => "trader",
        _ => "smith",
    }
}

/// The sign of a place: the profession icon of its first worker, 8 rows of 8 bits (bit 7 the left
/// pixel). The 8-pixel art of the icon is already 8 by 8, so it is used whole.
fn sign_rows(g: &Game, place: &Place) -> [u8; 8] {
    let worker = g.sim.world().people.iter().find(|p| p.work == place.id).map(|p| p.trade.as_str());
    let mut id = profession_id(worker.unwrap_or(""));
    if matches!(id, IconId::Unknown) {
        id = profession_id(default_trade(place.kind));
    }
    let icon = glyph(id, 8);
    let mut rows = [0u8; 8];
    for (i, row) in rows.iter_mut().enumerate() {
        *row = icon.rim.get(i).copied().unwrap_or(0) | icon.fill.get(i).copied().unwrap_or(0);
    }
    rows
}

/// The facade of a place. `lit` is the list of places that show their light now (`view::lighting::lit_places`).
pub(crate) fn facade_of(g: &Game, place: &Place, lit: &[&Place]) -> FacadeArt {
    let world = g.sim.world();
    let seed = world.params.seed ^ u64::from(place.id.0).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    let mut d = Dice::new(seed, 60);
    let wealth = wealth_of(g, place);
    let (wall, roof) = match (place.kind, wealth) {
        (PlaceKind::Shrine, _) => (WallKind::Stone, RoofKind::Slate),
        (PlaceKind::Tavern, _) => (WallKind::Timber, RoofKind::Shingle),
        (PlaceKind::Store | PlaceKind::Workshop, _) => {
            let wall = if d.chance(1, 2) { WallKind::Timber } else { WallKind::Boards };
            (wall, RoofKind::Shingle)
        }
        (PlaceKind::Farm, _) => (WallKind::Boards, RoofKind::Thatch),
        (PlaceKind::Home, Wealth::Poor) => (WallKind::Clay, RoofKind::Thatch),
        (PlaceKind::Home, Wealth::Middling) => {
            let wall = if d.chance(1, 2) { WallKind::Boards } else { WallKind::Timber };
            (wall, RoofKind::Shingle)
        }
        (PlaceKind::Home, Wealth::Wealthy) => (WallKind::Stone, RoofKind::Slate),
        (PlaceKind::Square | PlaceKind::Well, _) => (WallKind::Boards, RoofKind::Shingle),
    };
    let door = match place.kind {
        PlaceKind::Tavern => DoorKind::Double,
        PlaceKind::Shrine => DoorKind::Arch,
        PlaceKind::Store => DoorKind::Shop,
        _ => DoorKind::Plain,
    };
    let w = place.width.max(1);
    // The door is where people arrive; the footprint's bottom row holds it.
    let door_col = (place.entry.x - place.corner.x).clamp(0, w - 1) as u8;
    let hearth = rooms::lay(world, place.id).furniture.iter().any(|(f, _)| *f == rooms::Furn::Hearth);
    let chimney = hearth.then(|| {
        let col = if d.chance(1, 2) { w - 2 } else { 1 };
        col.clamp(0, w - 1) as u8
    });
    let sign = matches!(place.kind, PlaceKind::Tavern | PlaceKind::Store | PlaceKind::Workshop).then(|| sign_rows(g, place));
    let wear = match wealth {
        Wealth::Poor => (2 + d.below(2)) as u8,
        Wealth::Middling => 1,
        Wealth::Wealthy => 0,
    };
    let lit_here = lit.iter().any(|p| p.id == place.id);
    FacadeArt {
        wall,
        roof,
        chimney,
        smoke: chimney.is_some() && lit_here,
        sign,
        door_col,
        door,
        wear,
        snow: g.sim.now().season() == Season::Winter,
        lit: lit_here,
        seed,
    }
}

/// The picture of a building in the world, at `t` pixels a tile, with its foot at the bottom-left
/// corner of its footprint: the picture's bottom edge lies on the footprint's bottom edge.
#[cfg(test)]
pub(crate) fn building_sprite(g: &Game, place: &Place, t: i32, lit: &[&Place]) -> Placed {
    sprite_of(place, facade_of(g, place, lit), t)
}

/// The picture of a building with a facade already worked out (the view keeps facades an hour: view/scene.rs).
pub(crate) fn sprite_of(place: &Place, facade: FacadeArt, t: i32) -> Placed {
    let (w, h) = (place.width.clamp(1, 255) as u8, place.height.clamp(1, 255) as u8);
    let cell = sprite(SpriteKey::Building(place.id.0, facade, w, h, t), || art::buildings::building(&facade, w, h, t));
    let fy = cell.h;
    Placed { x: place.corner.x * t, y: (place.corner.y + place.height) * t, cell, fx: 0, fy }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game() -> Game {
        Game::new(&world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() }, 32)
    }

    fn first(places: &[Place], pred: impl Fn(&Place) -> bool) -> &Place {
        places.iter().find(|p| pred(p)).expect("the world has this kind of place")
    }

    #[test]
    fn two_homes_of_different_wealth_look_different() {
        let mut g = game();
        let places = g.sim.world().places.clone();
        let homes: Vec<_> = places.iter().filter(|p| p.kind == PlaceKind::Home).map(|p| p.id).collect();
        assert!(homes.len() >= 2, "the world has two homes");
        let (rich, poor) = (homes[0], homes[1]);
        // The people who live in the first home are rich, those in the second poor.
        for p in g.sim.world().people.clone() {
            let coins = if p.home == rich {
                90
            } else if p.home == poor {
                0
            } else {
                continue;
            };
            if let Some(h) = g.soc.goods.get_mut(p.id.index()) {
                h.coins = coins;
            }
        }
        let a = facade_of(&g, first(&places, |p| p.id == rich), &[]);
        let b = facade_of(&g, first(&places, |p| p.id == poor), &[]);
        assert_ne!((a.wall, a.roof), (b.wall, b.roof), "a rich home and a poor one are built differently");
    }

    #[test]
    fn the_inn_has_a_sign_and_a_double_door() {
        let g = game();
        let places = g.sim.world().places.clone();
        let inn = first(&places, |p| p.kind == PlaceKind::Tavern);
        let f = facade_of(&g, inn, &[]);
        assert!(f.sign.is_some(), "the inn shows a sign");
        assert_eq!(f.door, DoorKind::Double);
    }

    #[test]
    fn the_same_game_gives_the_same_facade() {
        let (a, b) = (game(), game());
        let places = a.sim.world().places.clone();
        for p in &places {
            assert_eq!(facade_of(&a, p, &[]), facade_of(&b, p, &[]), "place {:?}", p.id);
        }
    }

    #[test]
    fn a_building_sprite_sits_on_its_footprint() {
        let g = game();
        let places = g.sim.world().places.clone();
        let p = first(&places, |p| p.indoor);
        let t = 16;
        let s = building_sprite(&g, p, t, &[]);
        assert_eq!((s.x, s.y), (p.corner.x * t, (p.corner.y + p.height) * t), "the foot is the footprint's bottom-left corner");
        assert_eq!((s.fx, s.fy), (0, s.cell.h), "the foot pixel is the cell's bottom-left corner");
        assert_eq!(s.cell.w, p.width * t);
    }
}
