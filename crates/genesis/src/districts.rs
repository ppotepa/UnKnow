//! The town's districts (packet 2G5): a name for each part of what the generator lays out.
//! Derived from the places and the map and never stored in the world, so no state hash moves.
//! Ask `district_of_place` for a plot and `district_at` for a tile.
use world::{Place, PlaceKind, Pos, World};

/// How far from the middle of the square the centre reaches: the square and the first street
/// on each side.
pub const CENTRE_RADIUS: i32 = 8;

/// How far from a plot a tile still belongs to its district: its yard, the street in front.
pub const REACH: i32 = 4;

/// A part of the town.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, PartialOrd, Ord)]
pub enum District {
    /// The public space: the market square, the well and the first streets round them.
    Centre,
    /// Dwellings.
    Homes,
    /// The tavern, the store, the shrine and the workshops.
    Services,
    /// Fenced fields.
    Farms,
    /// Everything else: forest, rock, the stream's banks.
    Nature,
}

impl District {
    pub const ALL: [District; 5] = [
        District::Centre,
        District::Homes,
        District::Services,
        District::Farms,
        District::Nature,
    ];
}

/// The district a plot belongs to, by what it is for.
pub fn district_of_kind(kind: PlaceKind) -> District {
    match kind {
        PlaceKind::Square | PlaceKind::Well => District::Centre,
        PlaceKind::Home => District::Homes,
        PlaceKind::Tavern | PlaceKind::Store | PlaceKind::Shrine | PlaceKind::Workshop => {
            District::Services
        }
        PlaceKind::Farm => District::Farms,
    }
}

/// The district of one plot.
pub fn district_of_place(place: &Place) -> District {
    district_of_kind(place.kind)
}

/// Tiles from `p` to the plot's footprint (Chebyshev), 0 inside it.
fn distance(place: &Place, p: Pos) -> i32 {
    let dx = (place.corner.x - p.x)
        .max(p.x - (place.corner.x + place.width - 1))
        .max(0);
    let dy = (place.corner.y - p.y)
        .max(p.y - (place.corner.y + place.height - 1))
        .max(0);
    dx.max(dy)
}

/// The district a tile lies in: the centre within `CENTRE_RADIUS` of the square's middle, else
/// that of the nearest plot within `REACH` (the lowest id on a tie), else nature.
pub fn district_at(world: &World, p: Pos) -> District {
    let c = world.map.size() / 2;
    if (p.x - c).abs().max((p.y - c).abs()) <= CENTRE_RADIUS {
        return District::Centre;
    }
    world
        .places
        .iter()
        .map(|q| (distance(q, p), q))
        .filter(|(d, _)| *d <= REACH)
        .min_by_key(|(d, q)| (*d, q.id.0))
        .map_or(District::Nature, |(_, q)| district_of_place(q))
}
