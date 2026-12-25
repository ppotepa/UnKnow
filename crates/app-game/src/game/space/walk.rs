//! The walk the held keys ask for: how fast it is, and one frame of it over the floor, into doors and onto stairs.

use super::*;

impl Game {
    /// Units the player walks in one frame. Running doubles it, and the player's rate (speeds.rs)
    /// multiplies it. Fast time (F4, `pace`) does not: it speeds the world, not the walk.
    pub fn walk_speed(&self) -> i32 {
        UNIT / 16 * if self.running { 2 } else { 1 } * self.speeds.of(crate::speeds::Rate::Player) as i32
    }

    /// The player starts or stops running, as the run key goes down or up.
    pub fn set_running(&mut self, on: bool) {
        if self.running != on {
            self.running = on;
            self.jot_run_key(on);
        }
    }

    /// One frame of the walk the held keys ask for: over the floor, along what is in the way, through the outer door
    /// and over the stairs.
    pub(in crate::game) fn walk(&mut self) {
        let dx = self.held[3] as i32 - self.held[2] as i32;
        let dy = self.held[1] as i32 - self.held[0] as i32;
        if dx == 0 && dy == 0 {
            (self.walked, self.climbed) = (0, false);
            return;
        }
        self.facing = facing_of((dx, dy), self.facing);
        // A unit at a time, the axes apart, so the player slides along obstacles.
        let (mut x, mut y, start) = (self.x, self.y, Cell::of(self.x, self.y));
        let mut stopped = Vec::new();
        for _ in 0..self.walk_speed() {
            for (sx, sy) in [(dx, 0), (0, dy)] {
                if (sx, sy) == (0, 0) || stopped.contains(&(sx, sy)) {
                    continue;
                }
                if self.blocked(x + sx, y + sy) {
                    stopped.push((sx, sy));
                } else {
                    (x, y) = (x + sx, y + sy);
                }
            }
        }
        if (x, y) != (self.x, self.y) {
            self.move_to(self.floor, x, y);
            self.walked += 1;
            if Cell::of(x, y) != start {
                self.climbed = false;
            }
        } else {
            self.walked = 0;
        }
        for (sx, sy) in stopped {
            if self.way_out(sx, sy) {
                return self.go_out();
            }
            if let Some(place) = self.door_ahead(sx, sy).filter(|_| !self.indoors()) {
                return self.push_door(place);
            }
        }
        // Who came up the stairs with the key held does not go down again with the same press.
        if !self.climbed && self.indoors() {
            for (sx, sy) in [(dx, 0), (0, dy)] {
                if (sx, sy) != (0, 0) && self.climb(sx, sy) {
                    return;
                }
            }
        }
    }
}
