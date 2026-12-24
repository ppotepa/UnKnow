//! What the painter reads beside the layer it paints: the worlds, the light and what the light sees.
use crate::paint::crowd::Crowd;
use crate::light::{Light, LitLamp};
use crate::shade::Shade;
use crate::world::World;
use std::sync::Arc;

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
}
impl Sight {
    /// The finer map of the sun, when there is one (`near`).
    pub fn near(&self) -> Option<&Shade> {
        self.near_used.then_some(&self.near_map)
    }
}
