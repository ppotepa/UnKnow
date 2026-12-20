//! The camera and the zoom: how the view follows the player and how the game zooms and maps the mouse.

use super::*;

/// The most the camera moves in one frame, in sixteenths of a tile: half a tile, so that it
/// keeps up with the player at a run.
pub(super) const CAM_STEP: i32 = 8;
/// How many tiles the camera leads the player's walk.
pub(super) const LEAD_TILES: i32 = 2;
/// Frames the lead is held after the last step before the camera settles back.
pub(super) const LEAD_HOLD: u32 = 12;
/// The most the world is zoomed: whole steps of pixel scale, 1 to this.
pub(crate) const ZOOM_MAX: i32 = 3;

/// Where the camera stands against the player: `off` is the camera's centre minus the player's
/// feet, in world pixels. It is a pure function of the player's moves, one frame at a time.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Cam {
    pub off: (i32, i32),
    prev: Option<(i32, i32)>,
    dir: (i32, i32),
    still: u32,
}

/// One easing step of an integer: a quarter of the way, at least one pixel, at most `max`, and
/// never past the goal, so that the camera does not overshoot.
pub(super) fn ease(d: i32, max: i32) -> i32 {
    if d == 0 {
        return 0;
    }
    (d.abs() / 4).clamp(1, max).min(d.abs()) * d.signum()
}

impl Cam {
    /// One frame. `at` is the player's feet; `jump` the move that is a jump and not a walk;
    /// `room` how far the camera may stand from the player on each axis; `indoors` resets it.
    pub(crate) fn follow(&mut self, at: (i32, i32), tile: i32, room: (i32, i32), indoors: bool) {
        let prev = self.prev.replace(at);
        let delta = prev.map_or((0, 0), |p| (at.0 - p.0, at.1 - p.1));
        if indoors || delta.0.abs() > tile * 2 || delta.1.abs() > tile * 2 {
            *self = Cam { prev: Some(at), ..Cam::default() };
            return;
        }
        if delta == (0, 0) {
            self.still = self.still.saturating_add(1);
        } else {
            self.dir = (delta.0.signum(), delta.1.signum());
            self.still = 0;
        }
        let reach = |r: i32| (tile * LEAD_TILES).min(r * 3 / 4);
        let lead = if self.still < LEAD_HOLD { (self.dir.0 * reach(room.0), self.dir.1 * reach(room.1)) } else { (0, 0) };
        let max = (tile * CAM_STEP / 16).max(1);
        let one = |off: i32, delta: i32, lead: i32, room: i32| {
            let held = off - delta;
            (held + ease(lead - held, max)).clamp(-room, room)
        };
        self.off = (one(self.off.0, delta.0, lead.0, room.0), one(self.off.1, delta.1, lead.1, room.1));
    }
}

impl Game {
    /// The part of the world's rectangle the world is drawn in at this zoom: one zoomed pixel
    /// is `zoom` frame pixels, so the view holds a zoomth of the width and the height.
    pub(crate) fn view(&self) -> pane::Rect {
        let (v, z) = (self.screen.world, self.zoom.clamp(1, ZOOM_MAX));
        pane::Rect::new(v.x, v.y, (v.w + z - 1) / z, (v.h + z - 1) / z)
    }

    /// The camera follows the player; called once a frame after the step.
    pub(crate) fn follow(&mut self) {
        let v = self.view();
        let room = ((v.w / 2 - self.tile * 3 / 2).max(0), (v.h / 2 - self.tile * 3 / 2).max(0));
        let at = (self.x, self.y);
        self.cam.follow(at, self.tile, room, self.room.is_some());
    }

    /// Zoom one whole step in or out (`by` is +1 or -1), with a word in a toast. The same
    /// step again at an end of the range changes nothing and says nothing.
    pub(crate) fn zoom_by(&mut self, by: i32) {
        let to = (self.zoom + by.signum()).clamp(1, ZOOM_MAX);
        if to != self.zoom {
            self.zoom = to;
            self.toast = Some((format!("Zoom {to}x"), self.age + 120));
        }
    }

    /// The mouse as the game reads it at this zoom: over the world a point of the frame is a
    /// point of the zoomed view, and a wheel step with nothing open zooms.
    pub(crate) fn zoomed_mouse(&mut self, mut m: platform::Mouse) -> platform::Mouse {
        let s = self.screen;
        let over_world = s.world.contains(m.x, m.y) && (self.side_hidden() || !s.side.contains(m.x, m.y)) && !s.dock.is_some_and(|d| d.contains(m.x, m.y));
        if !m.over || !over_world {
            return m;
        }
        let quiet = self.conv.is_none() && self.offer.is_none() && self.reading.is_none() && self.pointer.menu.is_none() && self.winter_cursor().is_none();
        if m.wheel != 0 && quiet {
            self.zoom_by(m.wheel);
            m.wheel = 0;
        }
        if self.zoom > 1 {
            m.x = s.world.x + (m.x - s.world.x) / self.zoom;
            m.y = s.world.y + (m.y - s.world.y) / self.zoom;
        }
        m
    }
}
