//! What the painter reads beside the layer it paints: the worlds, the light and what the light sees.
use crate::paint::crowd::Crowd;
use crate::light::{Light, LitLamp};
use crate::shade::Shade;
use crate::world::World;
use std::sync::Arc;

/// What a picture is given where people are seen from near, in a talk face to face or on a card: by default nothing of
/// it, and they are drawn as on a street seen from above. It counts for the people among those who move, not for a flame
/// or a door, and for nothing that stands still.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Close {
    /// The sun reaches so far round a person, 0 to 1: 0 leaves the hard edge of light that the still world has.
    pub wrap: f64,
    /// Where the finer points of a person differ they are averaged, not voted.
    pub blend: bool,
    /// Every finer point of those who move is asked, also where they are lit as a crowd (`View::few`).
    pub whole: bool,
    /// A light from beside the eye.
    pub fore: Option<Fore>,
    /// The skins of a palette made of the scene are the skins of those who will be drawn, in light and shade
    /// (`View::draw`).
    pub skins: bool,
}
/// A light on a person from beside the eye (`Close::fore`): a face against a window is not all shade.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fore {
    /// How strong it is where it falls straight on.
    pub strength: f64,
    /// How much of the light of the place is left under it, 0 to 1.
    pub keep: f64,
    /// How far it stands to the right of the eye and above it, as shares of the way from what it lights to the eye.
    pub side: f64,
    pub up: f64,
}
impl Fore {
    /// How much of it falls at `at` on a surface that faces `n`, seen from `eye`: 0 to 1.
    pub(crate) fn falls(&self, eye: [f64; 3], at: [f64; 3], n: [f64; 3]) -> f64 {
        let d = [eye[0] - at[0], eye[1] - at[1], eye[2] - at[2]];
        let far = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(1e-6);
        // to the right of the way to the eye, level; and up
        let level = d[0].hypot(d[2]).max(1e-6);
        let (side, up) = (self.side * far, self.up * far);
        let to = [d[0] + d[2] / level * side, d[1] + up, d[2] - d[0] / level * side];
        let long = (to[0] * to[0] + to[1] * to[1] + to[2] * to[2]).sqrt();
        ((n[0] * to[0] + n[1] * to[1] + n[2] * to[2]) / long).max(0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::Fore;

    #[test]
    fn a_light_from_beside_the_eye_falls_on_what_faces_it() {
        let (eye, at) = ([0.0, 1.6, 2.0], [0.0, 1.6, 0.0]);
        let straight = Fore { strength: 1.0, keep: 1.0, side: 0.0, up: 0.0 };
        assert!((straight.falls(eye, at, [0.0, 0.0, 1.0]) - 1.0).abs() < 1e-12);
        assert_eq!((straight.falls(eye, at, [0.0, 0.0, -1.0]), straight.falls(eye, at, [1.0, 0.0, 0.0])), (0.0, 0.0));
        // to the right of the eye and above it: the cheek on that side takes more than the other, the brow more than the chin
        let beside = Fore { side: 0.7, up: 0.5, ..straight };
        let (r, l) = (2.0_f64.sqrt() / 2.0, -(2.0_f64.sqrt()) / 2.0);
        assert!(beside.falls(eye, at, [r, 0.0, r]) > beside.falls(eye, at, [l, 0.0, r]) + 0.3);
        assert!(beside.falls(eye, at, [0.0, r, r]) > beside.falls(eye, at, [0.0, l, r]) + 0.3);
        // the eye may stand at the place itself
        assert!(beside.falls(at, at, [0.0, 0.0, 1.0]).is_finite());
    }
}

/// The worlds and their light at a moment: the fields of the mock-up's `View` that its painter reads.
#[derive(Clone)]
pub struct Sight {
    /// What stands still (`F`): ground, things, and last the things that can be used.
    pub world: Arc<World>,
    /// What moves (`P`): `None` while the still picture is made. Ids from `P0` on are its triangles.
    pub movers: Option<Arc<World>>,
    pub light: Light,
    /// The lamps that are lit, strongest first.
    pub lamps: Vec<LitLamp>,
    /// What the sun sees of the still world (`sunMap`).
    pub sun_map: Shade,
    /// What the sky sees of it (`skyMap`).
    pub sky_map: Shade,
    /// What the sun sees of those who move (`own`). Good only while there are movers.
    pub own: Shade,
    /// Whether any of them stands in the sun, so that `own` is asked.
    pub own_used: bool,
    /// The light of each of those who move, when they are lit one by one (`View::few`).
    pub crowd: Option<Crowd>,
    /// What the sun sees round the place looked at, finer (`nearMap`). Read it through `near`.
    pub near_map: Shade,
    /// Whether `near_map` is in use.
    pub near_used: bool,
    /// The camera stands in a room.
    pub inside: bool,
    /// How much what lives stands out against the rest, 0 to 1 (`standOut`).
    pub stand_out: f64,
    /// What people are given where they are seen from near.
    pub close: Close,
}
impl Sight {
    /// The finer map of the sun, when there is one (`near`).
    pub fn near(&self) -> Option<&Shade> {
        self.near_used.then_some(&self.near_map)
    }
}
