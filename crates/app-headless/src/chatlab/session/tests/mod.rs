//! Tests of a session of the chat lab, by theme: lines said, the scene commands and the looks. The tests of the
//! replay evidence are in `replay/tests.rs`, those of a late reply in `speech/tests.rs`.

use super::names::first_name;
use super::Event;

mod asked_back;
mod gaps;
mod lines;
mod neighbours;
mod look;
mod parity;
mod scene;
mod work;

fn first_person_with_unique_first_name(world: &world::World) -> (u32, String) {
    for p in &world.people {
        let first = first_name(&p.name);
        let count = world.people.iter().filter(|q| first_name(&q.name) == first).count();
        if count == 1 {
            return (p.id.0, first);
        }
    }
    panic!("no unique first name in the town of seed 1");
}

fn is_err(e: &Event) -> bool {
    matches!(e, Event::Err(_))
}

/// The value of the `/why` key `key` among `events`, if the look gave it.
fn why_value(events: &[Event], key: &str) -> Option<String> {
    events.iter().find_map(|e| match e {
        Event::Why { key: k, value } if k.as_str() == key => Some(value.clone()),
        _ => None,
    })
}
