//! The fixtures a hand reaches: which one is where, which is near enough, which the player faces.

use super::*;

/// How far a hand reaches to a fixture, in units from the body's middle to its edge.
const HAND: i64 = 224;

impl Game {
    /// The fixture itself.
    pub(crate) fn fixture(&self, at: Fix) -> Option<&Fixture> {
        self.sim.world().building(at.place)?.level(at.level)?.fixtures.get(at.nr)
    }

    /// The fixture of the player's level at a position in units.
    pub(crate) fn fixture_at(&self, x: i32, y: i32) -> Option<Fix> {
        let Floor::In { place, level } = self.floor else { return None };
        let nr = self.building()?.level(level)?.fixture_at(x, y)?;
        Some(Fix { place, level, nr })
    }

    /// True when the player can lay a hand on a fixture: they stand by it, in the same room.
    pub(crate) fn by_fixture(&self, at: Fix) -> bool {
        if (self.room_place(), self.floor.level()) != (Some(at.place), at.level) {
            return false;
        }
        let Some((level, f)) = self.building().and_then(|b| b.level(at.level)).and_then(|l| Some((l, l.fixtures.get(at.nr)?))) else { return false };
        let near = (self.x.clamp(f.floor.x0, f.floor.x1 - 1), self.y.clamp(f.floor.y0, f.floor.y1 - 1));
        f.floor.apart2(self.x, self.y) <= HAND * HAND && level.together(near, (self.x, self.y))
    }

    /// The fixtures at hand that stand in the way, the one the player faces first, then by how near they are.
    pub(crate) fn fixtures_by_hand(&self) -> Vec<Fix> {
        let Floor::In { place, level } = self.floor else { return Vec::new() };
        let Some(l) = self.building().and_then(|b| b.level(level)) else { return Vec::new() };
        let (dx, dy) = step_of(self.facing);
        let mut near: Vec<(bool, i64, Fix)> = l
            .fixtures
            .iter()
            .enumerate()
            .filter(|(_, f)| f.kind.in_the_way())
            .map(|(nr, f)| (f.floor, Fix { place, level, nr }))
            .filter(|&(_, fix)| self.by_fixture(fix))
            .map(|(r, fix)| {
                let faced = (1..=HAND as i32 / 32).any(|k| r.holds(self.x + dx * k * 32, self.y + dy * k * 32));
                (!faced, r.apart2(self.x, self.y), fix)
            })
            .collect();
        near.sort();
        near.into_iter().map(|n| n.2).collect()
    }

    /// The fixture the player faces, near enough to lay a hand on.
    pub(crate) fn fixture_ahead(&self) -> Option<Fix> {
        let (dx, dy) = step_of(self.facing);
        (1..=HAND as i32 / 32).find_map(|k| self.fixture_at(self.x + dx * k * 32, self.y + dy * k * 32)).filter(|&f| self.by_fixture(f))
    }
}
