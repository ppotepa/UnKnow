//! The measures of a piece of furniture as it is shown, for the people who sit, lie or stand at it.

use crate::{inside, plan, solids, Setting};
use kernel::PlaceId;

/// Where and how high a body rests on a fixture, or stands at it. Metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rest {
    /// The middle of the floor the fixture takes, `[x, z]`.
    pub mid: [f64; 2],
    /// The degrees its front is turned: 0 to the south.
    pub turn: f64,
    /// From its middle to its front.
    pub deep: f64,
    /// The top of what one sits or lies on, over the floor.
    pub top: f64,
    /// The top of a counter where whoever serves has their hands, over the floor; 0 for other furniture.
    pub upper: f64,
    /// The top of the pillow of a bed.
    pub pillow: f64,
    /// The floor under the middle of the pillow of a bed.
    pub head: [f64; 2],
}

impl Setting {
    /// The measures of a fixture for a body whose place on it is `at` (`[x, z]` of the world), as it is shown.
    /// `None` where there is no such fixture.
    pub fn rest_of(&self, place: PlaceId, level: i8, fixture: usize, at: [f64; 2]) -> Option<Rest> {
        let town = &*self.town;
        let (b, on) = (town.building(place)?, town.level(place, level)?);
        let f = on.fixtures.get(fixture)?;
        let house = plan::house_of(town, place)?;
        let (d, free) = inside::furnish::shown(town, &house, b, on, f, false);
        let mesh = scenery::scene::solid_of(&d)?;
        let (lo, hi) = solids::extent(&mesh)?;
        let size = inside::furnish::sizes(town, f);
        let mesh = solids::Fit::onto(lo, hi, size, free).of(&mesh, [0.0; 3], 0.0);
        let (lo, hi) = solids::extent(&mesh)?;
        let (mid, turn) = (town.span(f.floor).mid(), plan::turn_of(f.facing));
        let (s, c) = turn.to_radians().sin_cos();
        // the body's place in the fixture's own frame
        let (dx, dz) = (at[0] - mid[0], at[1] - mid[1]);
        let x = dx * c - dz * s;
        let height = |z: f64, most: f64| solids::top_at(&mesh, x, z, most);
        let long = hi[2] - lo[2];
        let (top, pillow, head) = if matches!(f.kind, world::built::FixtureKind::Bed | world::built::FixtureKind::Cradle) {
            // the head board stands at the back, the pillow before it
            let z = lo[2] + 0.17 * long;
            let top = height(lo[2] + 0.6 * long, 0.9)?;
            (top, height(z, 0.9).unwrap_or(top).max(top), [mid[0] + x * c + z * s, mid[1] - x * s + z * c])
        } else {
            // under a table's top and under the back of a chair
            (height(dz * c + dx * s, 0.62).unwrap_or(0.0), 0.0, mid)
        };
        Some(Rest { mid, turn, deep: size[1] / 2.0, top, upper: 0.0, pillow, head })
    }
}
