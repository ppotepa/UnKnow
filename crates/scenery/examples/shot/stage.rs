//! A scene made ready for a picture, as the mock-up's page does it: what burns is taken out of the still world and drawn
//! with what moves, a house is furnished before a camera looks into it, and a view is set up for one styling. Shared by
//! `shot` and `compare_frames`.
use scenery::rooms::{furnish, room_cameras};
use scenery::scene::{burning, movers_at, place_of, world_of};
use scenery::whole_of;
use solid::math::{add, app, ry, RAD};
use solid::{Camera, Moment, Show, Styles, Styling, Val, View, ViewKind, Weather, World};
use std::sync::Arc;

/// How strong the wind is when nothing is said (the page's `S.light.wind`).
pub const WIND: f64 = 0.5;

/// The first house of a scene.
pub fn first_house(scene: &Val) -> Option<usize> {
    scene.at("things").list().iter().position(|t| t.is("kind", "house"))
}

/// Furnishes a house that stands empty, as the page does before it is entered.
pub fn furnished(scene: &mut Val, house: usize) {
    let things = scene.at("things").list();
    if things.iter().any(|t| t.at("inside").num() == Some(house as f64)) {
        return;
    }
    let Some(described) = things.get(house) else {
        return;
    };
    let more = furnish(&whole_of(described), house);
    let mut all = things.to_vec();
    all.extend(more);
    scene.set("things", Val::List(all));
}

/// Set camera `n` of a house, moved from the house's own metres into the world.
pub fn room_camera(scene: &Val, house: usize, n: usize) -> Result<Camera, String> {
    let described = scene.at("things").list().get(house).ok_or("the scene has no such house")?;
    let cameras = room_cameras(&whole_of(described));
    let c = cameras.get(n).ok_or_else(|| format!("the room has {} cameras", cameras.len()))?;
    let (at, turn) = place_of(scene, described);
    let m = ry(turn * RAD);
    let there = |p| add(at, app(&m, p));
    Ok(Camera { at: there(c.at), eye: Some(there(c.eye)), ..c.camera() })
}

/// The still world of a scene and what moves in it at a moment. `folk`: the people, already taken into a world.
pub fn worlds(scene: &Val, clock: f64, folk: World) -> (Arc<World>, Arc<World>) {
    let (moving, without) = burning(scene, clock);
    let mut still = World::new();
    world_of(scene, &mut still, Some(&without));
    (Arc::new(still), Arc::new(movers_at(scene, folk, &moving, clock)))
}

/// The hour and weather of a scene's `light`.
pub fn moment(light: &Val) -> Moment {
    let plain = Moment::default();
    Moment { hour: light.at("hour").num_or(15.0), weather: Weather::named(light.s("weather")).unwrap_or(plain.weather), haze: light.at("haze").num_or(plain.haze) }
}

/// A view of `w` by `h` with the styles a styling has for a kind of view.
pub fn styled(w: usize, h: usize, styling: &mut Styling, kind: ViewKind) -> View {
    let mut view = View::new(w, h);
    view.styled(&Styles::of(styling, kind), false);
    view.wind = WIND;
    view
}

/// Gives the view its world, light and camera.
pub fn set(view: &mut View, world: &Arc<World>, moment: &Moment, camera: &Camera) {
    let show = Show { inside: camera.eye.is_some(), ..Show::default() };
    view.set_world(Arc::clone(world), moment, &show);
    view.look(camera);
}
