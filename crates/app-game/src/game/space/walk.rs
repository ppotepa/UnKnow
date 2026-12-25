//! The walk the held keys ask for: how fast it is, and one frame of it over the floor, into doors and onto stairs.

use super::*;

use crate::turned::{Turned, AGAINST, WHOLE};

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
        // The keys go by the picture. A room is seen from where its camera stands, and a walk the mouse began goes by the
        // map.
        let north = Turned::default();
        let by_map = self.indoors() || self.pointer.walking_to().is_some();
        let step = if by_map { &north } else { &self.turned }.on_map((dx, dy));
        // the ways it goes, those it barely goes left out
        let of = |v: i32| if v.abs() < AGAINST { 0 } else { v.signum() };
        let (dx, dy) = (of(step.0), of(step.1));
        self.facing = facing_of((dx, dy), self.facing);
        // A unit at a time, the axes apart, so the player slides along obstacles.
        let (mut x, mut y, start) = (self.x, self.y, Cell::of(self.x, self.y));
        let mut stopped = Vec::new();
        let speed = self.walk_speed();
        // how far each axis has come after so many units of the way
        let come = |units: i32, part: i32| (units * part.abs() + WHOLE / 2) / WHOLE;
        for n in 1..=speed {
            for (sx, sy, part) in [(step.0.signum(), 0, step.0), (0, step.1.signum(), step.1)] {
                if come(n, part) == come(n - 1, part) || stopped.contains(&(sx, sy)) {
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
        for (sx, sy) in stopped.into_iter().filter(|s| *s == (dx, 0) || *s == (0, dy)) {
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
