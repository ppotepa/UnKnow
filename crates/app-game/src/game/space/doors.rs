//! The outer doors: walking through one, what a shut one says, and where the player stands at one.

use super::*;

impl Game {
    /// The building whose outer door the player pushes against from the step before it, going by `(dx, dy)`.
    pub(super) fn door_ahead(&self, dx: i32, dy: i32) -> Option<PlaceId> {
        let here = self.player_tile();
        let beyond = Pos::new(here.x + dx, here.y + dy);
        let world = self.sim.world();
        world.built.iter().find(|b| b.step == here && b.door.tile() == beyond).map(|b| b.place)
    }

    /// True when the player stands in the outer doorway of their building and goes out of it by `(dx, dy)`.
    pub(super) fn way_out(&self, dx: i32, dy: i32) -> bool {
        let Floor::In { level: 0, .. } = self.floor else { return false };
        let Some(level) = self.building().and_then(|b| b.level(0)) else { return false };
        let side = level.doorway_at(self.x, self.y).and_then(|o| level.openings[o].out);
        side.map(Side::step) == Some((dx, dy))
    }

    /// True when the player is at the outer door, inside.
    pub(crate) fn at_way_out(&self) -> bool {
        self.floor.level() == 0 && self.building().is_some_and(|b| {
            let (x, y) = b.door.middle();
            (x - self.x).abs().max((y - self.y).abs()) <= AT_DOOR
        })
    }

    /// Walking into a door: an open public place is entered; a home or a shut
    /// place stops the player in front of it.
    pub(super) fn push_door(&mut self, place: PlaceId) {
        if self.public_open(place) && self.shut_words(place).is_none() {
            let cause = self.pushed;
            self.journal.open(cause);
            self.enter(place);
            self.journal.close(cause);
            return;
        }
        if self.toast.is_none() {
            let home = self.sim.world().place(place).kind == PlaceKind::Home;
            let words = match self.shut_words(place) {
                Some(shut) => Some(shut),
                None if home && self.invited(place) => Some("This is a home. E goes in.".to_string()),
                None if home => Some("This is a home. E knocks, or goes in uninvited.".to_string()),
                None => None,
            };
            if let Some(words) = words {
                self.say_toast(words);
            }
        }
    }

    /// The player walks out through the outer door.
    pub(super) fn go_out(&mut self) {
        let cause = self.pushed;
        self.journal.open(cause);
        self.leave();
        self.journal.close(cause);
    }
}
