//! A sheet to judge faces and bodies by: `cargo run --release -p faces --example people_sheet -- OUT.png`.
//!
//! Ten people, a man and a woman of 8, 20, 35, 50 and 70 years: their heads from the front and from the side as near as
//! a talk shows them, then all of them whole, from the front and from the side.
mod png;

use art::people::{Action, Age, BodyWear, Build, Cut, FacialHair, Garment, Gear, Outfit, Person};
use faces::folk::{Crowd, Known, Shown};
use faces::Stance;
use solid::looks::start;
use solid::{Camera, Kit, Moment, Show, Styles, Take, View, ViewKind, World};
use std::sync::Arc;

const WIDE: usize = 1600;
const YEARS: [u8; 5] = [8, 20, 35, 50, 70];

fn floor() -> Arc<World> {
    let mut kit = Kit::new();
    let wood = kit.mat("#8b6f52", solid::Stuff::Wood, None);
    kit.block("floor", wood, [0.0, -0.25, 0.0], [20.0, 0.25, 12.0], Default::default());
    let mut world = World::new();
    world.take(&kit.mesh, &Take { ground: true, ..Take::default() });
    Arc::new(world)
}

fn picture(people: &[Shown], high: usize, camera: &Camera) -> Vec<u8> {
    let folk = Crowd::new().folk(people, usize::MAX);
    let mut view = View::new(WIDE, high);
    view.styled(&Styles::of(&mut start(), ViewKind::Room), false);
    view.set_world(floor(), &Moment { hour: 13.0, ..Moment::default() }, &Show { inside: true, ..Show::default() });
    view.look(camera);
    let mut work = view.start(usize::MAX, Some(Arc::clone(&folk.world)));
    while view.advance(&mut work).is_some() {}
    view.draw_live(Some(Arc::clone(&folk.world)), 0.0);
    view.compose()
}

fn main() {
    let Some(out) = std::env::args().nth(1) else {
        eprintln!("usage: people_sheet OUT.png");
        std::process::exit(2);
    };
    let people: Vec<Person> = (0..10u64)
        .map(|n| {
            let (woman, years) = (n % 2 == 1, YEARS[n as usize / 2]);
            let age = match years {
                0..=15 => Age::Child,
                16..=59 => Age::Adult,
                _ => Age::Old,
            };
            let cut = if woman { [Cut::Braid, Cut::Long, Cut::Bun, Cut::CentrePart, Cut::LowBun] } else { [Cut::Bowl, Cut::Crop, Cut::SidePart, Cut::Tousled, Cut::Receding] }[n as usize / 2];
            Person {
                woman,
                years,
                age,
                cut,
                build: [Build::Average, Build::Slight, Build::Average, Build::Stocky, Build::Average][n as usize / 2],
                skin: (n % 4) as u8,
                hair: (n % 6) as u8,
                grey: [0, 0, 0, 1, 3][n as usize / 2],
                wrinkles: [0, 0, 0, 1, 2][n as usize / 2],
                eyes: (n % 4) as u8,
                garment: if woman { Garment::Gown } else { Garment::Tunic },
                gear: Gear::None,
                body: BodyWear::Nothing,
                outfit: Outfit::Plain,
                facial: if !woman && years == 50 { FacialHair::Trimmed } else { FacialHair::None },
                ..Person::from_seed(n + 3)
            }
        })
        .collect();
    let known: Vec<Known> = people.iter().zip(1..).map(|(who, seed)| Known::new(who, seed)).collect();
    let stand = |apart: f64, turn: f64| -> Vec<Shown> {
        let all = known.iter().enumerate().map(|(i, who)| Shown {
            id: i as u32,
            who,
            stance: Stance::at(0, Action::Idle),
            at: [(i as f64 - 4.5) * apart, 0.0, 0.0],
            turn,
            passed: 0.0,
            clock: 1.0,
            hauls: false,
            with: None,
            on: None,
        });
        all.collect()
    };
    let mut sheet = Vec::new();
    // heads: grown people's eyes are near 1.6 m, a child's lower, so the picture is tall
    for turn in [0.0, 90.0] {
        let camera = Camera { at: [0.0, 1.38, 0.0], eye: Some([0.0, 1.5, 9.0]), fov: 5.6, ..Camera::default() };
        sheet.extend(picture(&stand(0.42, turn), 420, &camera));
    }
    for turn in [0.0, 90.0] {
        let camera = Camera { at: [0.0, 0.9, 0.0], eye: Some([0.0, 1.2, 14.0]), fov: 9.0, ..Camera::default() };
        sheet.extend(picture(&stand(0.85, turn), 420, &camera));
    }
    // three heads at a time, as near as a talk face to face shows them
    for (middle, turn) in [(3.0, 0.0), (6.0, 0.0), (8.0, 0.0), (3.0, 45.0), (6.0, 90.0)] {
        let x = (middle - 4.5) * 0.42;
        let camera = Camera { at: [x, 1.645, 0.0], eye: Some([x, 1.66, 9.0]), fov: 2.1, ..Camera::default() };
        sheet.extend(picture(&stand(0.42, turn), 420, &camera));
    }
    std::fs::write(&out, png::png(&sheet, WIDE, sheet.len() / 4 / WIDE)).expect("the picture is written");
    println!("{out}");
}
