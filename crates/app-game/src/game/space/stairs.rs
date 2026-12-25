//! The ways between the levels of a building: the stairs and the hatches.

use super::*;

impl Game {
    /// The stairs or the hatch of the link that starts where the player stands, and where it leads.
    fn link_here(&self) -> Option<(Fix, (i8, Cell))> {
        let Floor::In { place, level } = self.floor else { return None };
        let b = self.building()?;
        let here = Cell::of(self.x, self.y);
        let (_, there, _) = b.links_of(level).find(|l| l.0 == here)?;
        // the flight or the hatch stands on the plan of one of the two levels, or of both
        let link = b.links.iter().find(|l| (l.low == (level, here) && l.high == there) || (l.high == (level, here) && l.low == there))?;
        let stored = |nr: i8| {
            let k = usize::from(if nr == link.low.0 { link.low_fixture } else { link.high_fixture }?);
            let far = b.level(nr)?.fixtures.get(k)?.floor.apart2(self.x, self.y);
            Some((far, Fix { place, level: nr, nr: k }))
        };
        // for a link that does not name them, the nearest such fixture of the two levels
        let near = |nr: i8| {
            let l = b.level(nr)?;
            let ways = l.fixtures.iter().enumerate().filter(|(_, f)| matches!(f.kind, FixtureKind::Stairs | FixtureKind::Hatch));
            ways.map(|(k, f)| (f.floor.apart2(self.x, self.y), k)).min().map(|(far, k)| (far, Fix { place, level: nr, nr: k }))
        };
        let named = [stored(level), stored(there.0)].into_iter().flatten().min_by_key(|f| f.0);
        let fix = named.or_else(|| [near(level), near(there.0)].into_iter().flatten().min_by_key(|f| f.0))?.1;
        Some((fix, there))
    }

    /// Goes on over the stairs when the player stands at an end of them and walks toward them by `(dx, dy)`. A hatch
    /// must stand open. True when the player is on another level now.
    pub(super) fn climb(&mut self, dx: i32, dy: i32) -> bool {
        let Some((fix, _)) = self.link_here() else { return false };
        let Some(f) = self.fixture(fix) else { return false };
        let (cx, cy) = ((f.floor.x0 + f.floor.x1) / 2, (f.floor.y0 + f.floor.y1) / 2);
        if (cx - self.x) * dx + (cy - self.y) * dy <= 0 {
            return false;
        }
        self.go_over()
    }

    /// Takes the player over the stairs or through the hatch they stand at the end of. False when there is none, or the
    /// hatch is shut.
    pub(crate) fn go_over(&mut self) -> bool {
        let Some((fix, (level, cell))) = self.link_here() else { return false };
        if self.fixture(fix).is_some_and(|f| f.kind == FixtureKind::Hatch) && !self.sim.doors.hatches.contains(&fix.place) {
            if self.toast.is_none() {
                self.say_toast("The hatch is shut.".to_string());
            }
            return false;
        }
        let (x, y) = cell.middle();
        self.move_to(Floor::In { place: fix.place, level }, x, y);
        self.climbed = true;
        self.bubbles.clear();
        true
    }
}
