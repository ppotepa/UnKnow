//! The walk the held keys ask for: how fast it is, and one frame of it over the floor, into doors and onto stairs.

use super::*;

/// What each axis of a walk keeps when two are held, in 256ths: one over the square root of two.
const BOTH_AXES: i32 = 181;

impl Game {
    /// Units the player walks in one frame: the world's walking or running speed, at least one unit, times the player's
    /// rate (speeds.rs). Fast time (F4, `pace`) does not change it: it speeds the world, not the walk.
    pub fn walk_speed(&self) -> i32 {
        let params = &self.sim.world().params;
        // Centimetres a second of the player's time.
        let cm = i32::from(if self.running { params.tempo.player_run } else { params.tempo.player_walk });
        // A tile's centimetres, once for each frame of a second: a speed over this is in tiles a frame.
        let tile_frames = i32::from(params.tile_cm) * crate::game::STEPS_PER_SECOND as i32;
        ((cm * UNIT + tile_frames / 2) / tile_frames).max(1) * self.speeds.of(crate::speeds::Rate::Player) as i32
    }

    /// Whether the run key is down.
    pub(crate) fn runs(&self) -> bool {
        self.running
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
        let speed = self.walk_speed();
        // Two keys held go no faster than one.
        let units = if dx != 0 && dy != 0 { ((speed * BOTH_AXES + 128) / 256).max(1) } else { speed };
        for _ in 0..units {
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
