//! A sheet of every cut of hair as the town draws it: `cargo run --release -p faces --example cuts_sheet -- OUT.png [HAIR]`.
//!
//! The heads are as large as those of a room of the game. Three rows of cuts, in the order of `CUTS`, each row seen from
//! the front, the side and behind. HAIR is the number of the colour, 0 to 7; 6 is grey.
mod png;

use art::people::{Action, BodyWear, Cut, Garment, Gear, Outfit, Person};
use faces::folk::{Crowd, Known, Shown};
use faces::Stance;
use solid::looks::start;
use solid::{Camera, Kit, Moment, Show, Styles, Take, View, ViewKind, World};
use std::sync::Arc;

const CUTS: [Cut; 25] = {
    use Cut::*;
    [
        Buzz, Crop, SidePart, Tousled, CloseCurls, Curls, Bowl, ShavedSides, Long, Waves, Ringlets, CentrePart, HalfUp, Bob, Ponytail, HighTail, Braid,
        TwinBraids, Crown, LowBun, Bun, Receding, Tonsure, Forelock, Shaved,
    ]
};
const ROW: usize = 9;
const SIZE: (usize, usize) = (1600, 250);
const APART: f64 = 0.46;

fn floor() -> Arc<World> {
    let mut kit = Kit::new();
    let wood = kit.mat("#8b6f52", solid::Stuff::Wood, None);
    kit.block("floor", wood, [0.0, -0.25, 0.0], [20.0, 0.25, 12.0], Default::default());
    let mut world = World::new();
    world.take(&kit.mesh, &Take { ground: true, ..Take::default() });
    Arc::new(world)
}

fn main() {
    let mut args = std::env::args().skip(1);
    let Some(out) = args.next() else {
        eprintln!("usage: cuts_sheet OUT.png [HAIR]");
        std::process::exit(2);
    };
    let hair = args.next().and_then(|n| n.parse().ok()).unwrap_or(5);
    let base = Person::from_seed(8);
    let known: Vec<Known> = CUTS
        .iter()
        .enumerate()
        .map(|(n, &cut)| {
            let woman = (8..21).contains(&n);
            let who = Person { cut, hair, grey: 0, years: 30, age: art::people::Age::Adult, woman, gear: Gear::None, body: BodyWear::Nothing, garment: Garment::Tunic, outfit: Outfit::Plain, facial: art::people::FacialHair::None, ..base };
            Known::new(&who, 3)
        })
        .collect();
    let mut sheet = Vec::new();
    for (row, cuts) in known.chunks(ROW).enumerate() {
        for turn in [30.0, 90.0, 180.0] {
            let people: Vec<Shown> = cuts
                .iter()
                .enumerate()
                .map(|(i, who)| Shown {
                    id: (row * ROW + i) as u32,
                    who,
                    stance: Stance::at(0, Action::Idle),
                    at: [(i as f64 - (ROW as f64 - 1.0) / 2.0) * APART, 0.0, 0.0],
                    turn,
                    passed: 0.0,
                    clock: 1.0,
                    hauls: false,
                    with: None,
                    on: None,
                })
                .collect();
            let folk = Crowd::new().folk(&people, usize::MAX);
            let mut view = View::new(SIZE.0, SIZE.1);
            view.styled(&Styles::of(&mut start(), ViewKind::Room), false);
            view.set_world(floor(), &Moment { hour: 13.0, ..Moment::default() }, &Show { inside: true, ..Show::default() });
            view.look(&Camera { at: [0.0, 1.52, 0.0], eye: Some([0.0, 1.9, 8.0]), fov: 4.7, ..Camera::default() });
            let mut work = view.start(usize::MAX, Some(Arc::clone(&folk.world)));
            while view.advance(&mut work).is_some() {}
            view.draw_live(Some(Arc::clone(&folk.world)), 0.0);
            sheet.extend(view.compose());
        }
    }
    std::fs::write(&out, png::png(&sheet, SIZE.0, sheet.len() / 4 / SIZE.0)).expect("the picture is written");
    println!("{out}: {CUTS:?}");
}
