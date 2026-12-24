//! The ready scenes (`town.js` of `spikes/world-2d5`): plain descriptions, as the mock-up's page saves them.
//!
//! x to the east, z to the south (toward the camera), metres.
use crate::rooms::room_scene;
use solid::Val;

mod farm;
mod market;
mod people;
mod street;
mod winter;

pub use people::someone;

/// The camera the scenes of the street are looked at with.
pub const STREET_VIEW: &str = r#"{"at":[0,1,-0.5],"yaw":0,"pitch":45,"roll":0,"span":15,"fov":0}"#;
/// The names of the ready scenes, in the mock-up's order.
pub const NAMES: [&str; 6] = ["street", "market", "farm", "winter", "room", "tavern"];

/// Reads one of the descriptions of this module; the tests read them all.
fn read(text: &str) -> Val {
    Val::parse(text).unwrap_or(Val::Null)
}
/// A scene under the open sky from its descriptions.
fn outside(ground: &str, things: &[&str], people: &[&str], light: &str) -> Val {
    let people = people.iter().map(|p| {
        let mut p = read(p);
        let one = someone(p.n("person"));
        p.set("person", one);
        p
    });
    let mut s = Val::map();
    s.set("ground", read(ground)).set("things", Val::List(things.iter().map(|t| read(t)).collect()));
    s.set("people", Val::List(people.collect())).set("camera", read(STREET_VIEW)).set("light", read(light));
    s
}

/// A ready scene by its name.
pub fn scene(name: &str) -> Option<Val> {
    Some(match name {
        "street" => outside(street::GROUND, street::THINGS, street::PEOPLE, street::LIGHT),
        "market" => outside(market::GROUND, market::THINGS, market::PEOPLE, market::LIGHT),
        "farm" => outside(farm::GROUND, farm::THINGS, farm::PEOPLE, farm::LIGHT),
        "winter" => outside(winter::GROUND, winter::THINGS, winter::PEOPLE, winter::LIGHT),
        "room" => room_scene(&Val::map()),
        "tavern" => room_scene(&read(r#"{"trade":"tavern","wide":10,"deep":7.5,"wealth":60,"seed":5}"#)),
        _ => return None,
    })
}
/// All ready scenes by name, in the mock-up's order.
pub fn scenes() -> Vec<(&'static str, Val)> {
    NAMES.iter().filter_map(|name| Some((*name, scene(name)?))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_description_can_be_read() {
        for (ground, things, people, light) in [
            (street::GROUND, street::THINGS, street::PEOPLE, street::LIGHT),
            (market::GROUND, market::THINGS, market::PEOPLE, market::LIGHT),
            (farm::GROUND, farm::THINGS, farm::PEOPLE, farm::LIGHT),
            (winter::GROUND, winter::THINGS, winter::PEOPLE, winter::LIGHT),
        ] {
            for text in things.iter().chain(people).chain([&ground, &light, &STREET_VIEW]) {
                assert!(Val::parse(text).is_ok(), "{text}");
            }
        }
    }
}
