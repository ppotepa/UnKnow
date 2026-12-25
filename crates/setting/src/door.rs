//! A front door seen from before it, for the dark scene of a passage: its leaf and its frame as solids, and their picture.

use crate::plan::House;
use scenery::scene::solid_of;
use solid::math::V3;
use solid::tex::{wood, Wood};
use solid::{BoxOpt, Camera, Kit, Mesh, Moment, Show, Styles, Styling, Stuff, Take, View, ViewKind, World};
use std::sync::Arc;

/// A leaf that stands wide open would be a thin edge from before: it is shown so far open at the most.
const AJAR: f64 = 0.75;
/// The hour whose light falls on it.
const HOUR: f64 = 17.0;
/// How wide the posts are and how deep, in metres.
const POST: [f64; 2] = [0.11, 0.17];

/// A front door as it is seen from before it.
pub struct Door {
    house: House,
    frame: Mesh,
    camera: Camera,
    view: View,
    picture: Vec<u8>,
}
impl Door {
    /// The size of its picture in points.
    pub const SIZE: [usize; 2] = [260, 400];

    pub(crate) fn of(house: House, styling: &mut Styling) -> Door {
        let door = house.plan.door;
        let (floor, z) = (house.plan.storeys.first().map_or(0.0, |s| s.y), house.plan.d / 2.0);
        let mut k = Kit::new();
        let oak = k.mat("#5b4531", Stuff::Wood, wood(Wood { grain: 1.2, seed: house.d.n("seed") % 9.0, ..Wood::default() }));
        let step = k.mat("#7d766b", Stuff::Stone, None);
        let [wide, deep] = POST;
        for s in [-1.0, 1.0] {
            k.block("post", oak, [door.x + s * (door.wide + wide) / 2.0, floor, z - deep / 2.0], [wide, door.high, deep], BoxOpt::default());
        }
        k.block("lintel", oak, [door.x, floor + door.high, z - deep / 2.0], [door.wide + 2.0 * wide + 0.08, wide, deep + 0.02], BoxOpt::default());
        k.block("sill", step, [door.x, floor - 0.06, z - deep / 2.0 + 0.03], [door.wide + 2.0 * wide + 0.08, 0.075, deep + 0.1], BoxOpt::default());
        let high = door.high + wide + 0.06;
        let at: V3 = [door.x, floor - 0.06 + high / 2.0, z];
        let camera = Camera { at, yaw: 0.0, pitch: 0.0, span: high * 1.06, fov: 0.0, ..Camera::default() };
        let mut set = Styles::of(styling, ViewKind::Above);
        (set.still.lines, set.still.samples) = (0.0, 2.0);
        set.live = set.still.clone();
        let mut view = View::new(Door::SIZE[0], Door::SIZE[1]);
        view.styled(&set, false);
        Door { house, frame: k.mesh, camera, view, picture: Vec::new() }
    }
    /// The leaf, so far open (0 to 1), and the frame as a world of solids, in the metres of the house: its front looks to
    /// +z.
    pub fn world(&self, open: f64) -> World {
        let mut w = World::new();
        w.take(&self.frame, &Take { thing: 0, ..Take::default() });
        for (d, at, turn) in self.house.own_leaves(open.clamp(0.0, 1.0) * AJAR) {
            if let Some(leaf) = solid_of(&d) {
                w.take(&leaf, &Take { at, turn, thing: 1, ..Take::default() });
            }
        }
        w
    }
    /// The camera that looks at it, without perspective.
    pub fn camera(&self) -> &Camera {
        &self.camera
    }
    /// The picture with the leaf so far open: red, green, blue and opacity, `SIZE` points. Where neither leaf nor frame is
    /// seen it is clear, so that the game's light shows behind the leaf. It takes some milliseconds: draw the steps of the
    /// scene ahead.
    pub fn picture(&mut self, open: f64) -> &[u8] {
        let moment = Moment { hour: HOUR, ..Moment::default() };
        let world = Arc::new(self.world(open));
        self.view.set_world(world, &moment, &Show { most: 0, ..Show::default() }).look(&self.camera).draw(None);
        self.picture.clone_from(&self.view.still.out);
        // the painter fills what no solid takes with sky: that is made clear
        for (i, point) in self.picture.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let (x, y) = (i % Door::SIZE[0], i / Door::SIZE[0]);
            if self.view.at(x as f64 + 0.5, y as f64 + 0.5).is_none() {
                point[3] = 0;
            }
        }
        &self.picture
    }
}
