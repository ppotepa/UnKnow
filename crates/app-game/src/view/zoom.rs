//! The zoom: how large the picture of the world is, and the wheel that changes it.

use super::*;

/// The most the world is zoomed: whole steps of pixel scale, 1 to this.
pub(crate) const ZOOM_MAX: i32 = 3;

impl Game {
    /// The picture of the world: it has points of its own (`view::frame`), `screen.fine` times finer than the interface
    /// and a zoomth of that in size.
    pub(crate) fn view(&self) -> pane::Rect {
        let (v, f, z) = (self.screen.world, self.screen.fine.max(1), self.zoom.clamp(1, ZOOM_MAX));
        pane::Rect::new(0, 0, (v.w * f + z - 1) / z, (v.h * f + z - 1) / z)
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

    /// The mouse as the game reads it: a wheel step over the world with nothing open zooms.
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
        m
    }
}
