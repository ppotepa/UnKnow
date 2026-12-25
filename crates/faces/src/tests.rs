use super::*;
use crate::folk::Known;
use art::people::{Accessory, Action, Age, Bearing, BodyWear, Healing, Hurt, HurtKind, HurtPart, Cut, Dirt, FacialHair, Garment, Gear, Held, Marks, Mood, Outfit, Pattern, Shape};

fn count(px: &[u8], other: &[u8]) -> usize {
    px.iter().zip(other).filter(|(a, b)| a != b).count()
}

#[test]
fn a_portrait_fills_its_size_with_palette_colours_and_repeats() {
    let who = Person::from_seed(7);
    for (shot, w, h) in [(Shot::Bust, 42, 60), (Shot::Bust, 96, 96), (Shot::Face, 12, 12)] {
        let px = portrait(Mode::Flat, &who, 7, shot, w, h, Motion::default());
        assert_eq!(px.len() as i32, w * h);
        assert!(px.iter().all(|&p| p < 128), "no clear pixel and no shadow copy");
        assert_eq!(px, portrait(Mode::Flat, &who, 7, shot, w, h, Motion::default()));
    }
}

/// A person in a plain shirt with a short cut, nothing on the head or over the shirt, and an unmarked face.
fn bare(seed: u64) -> Person {
    let who = Person { body: BodyWear::Nothing, held: Held::Nothing, outfit: Outfit::Plain, accessory: Accessory::Nothing, pattern: Pattern::Plain, marks: Marks::default(), ..Person::from_seed(seed) };
    Person { cut: Cut::Crop, gear: Gear::None, garment: Garment::Shirt, facial: FacialHair::None, ..who }
}

#[test]
fn what_the_person_wears_and_feels_shows() {
    let bare = bare(3);
    let px = portrait(Mode::Flat, &bare, 3, Shot::Bust, 48, 48, Motion::default());
    let changes = [
        ("a hat", Person { gear: Gear::Beret, ..bare }, 60),
        ("mail", Person { body: BodyWear::Mail, ..bare }, 60),
        ("a jerkin", Person { body: BodyWear::Jerkin, ..bare }, 30),
        ("a knife", Person { held: Held::Knife, ..bare }, 20),
        ("a spear", Person { held: Held::Spear, ..bare }, 20),
        ("no hair", Person { cut: Cut::Shaved, ..bare }, 60),
        ("a smile", Person { mood: Mood::Smile, ..bare }, 8),
        ("a frown", Person { mood: Mood::Frown, ..bare }, 8),
        ("alarm", Person { mood: Mood::Surprise, ..bare }, 8),
    ];
    for (name, who, least) in changes {
        let n = count(&px, &portrait(Mode::Flat, &who, 3, Shot::Bust, 48, 48, Motion::default()));
        assert!(n >= least, "{name} changes only {n} pixels");
    }
    assert!(count(&px, &portrait(Mode::Flat, &bare, 4, Shot::Bust, 48, 48, Motion::default())) > 100, "another seed is another face");
}

#[test]
fn a_face_blinks_looks_aside_and_speaks_its_words_from_the_clock_alone() {
    let line = "Hello! I sold the bread to Bran.";
    let speaking: Vec<Motion> = (0..60).map(|b| Motion::at(3, b * HOLD, Some((line, b * HOLD)))).collect();
    for shape in [Mouth::Shut, Mouth::Small, Mouth::Wide, Mouth::Open, Mouth::Round] {
        assert!(speaking.iter().any(|m| m.mouth == shape), "{shape:?} is never shown");
    }
    assert_eq!(speaking[59].mouth, Mouth::Rest, "the line is over after eight seconds");
    let idle: Vec<Motion> = (0..600).map(|b| Motion::at(3, b * HOLD, None)).collect();
    let shut = idle.iter().filter(|m| m.lids == 2).count();
    assert!((18..=24).contains(&shut), "{shut} blinks in 80 seconds");
    assert!(idle.iter().any(|m| m.gaze != 0) && idle.iter().all(|m| m.mouth == Mouth::Rest));
    assert!((0..HOLD).all(|k| Motion::at(3, 40 * HOLD + k, None) == idle[40]), "a picture holds");
    assert_ne!(idle, (0..600).map(|b| Motion::at(4, b * HOLD, None)).collect::<Vec<_>>(), "two people keep their own time");
}

#[test]
fn each_motion_is_a_picture_of_its_own_and_leaves_the_clothes_alone() {
    // Short hair: long hair lies on the shoulders and goes with the head.
    let who = bare(2);
    for mode in [Mode::Flat, Mode::Solid] {
        let draw = |motion| portrait(mode, &who, 2, Shot::Bust, 72, 72, motion);
        let still = draw(Motion::default());
        let mut seen = vec![still.clone()];
        for motion in [
            Motion { lids: 1, ..Motion::default() },
            Motion { lids: 2, ..Motion::default() },
            Motion { gaze: 1, ..Motion::default() },
            Motion { mouth: Mouth::Small, ..Motion::default() },
            Motion { mouth: Mouth::Open, ..Motion::default() },
            Motion { mouth: Mouth::Round, ..Motion::default() },
            Motion { mouth: Mouth::Open, nod: true, ..Motion::default() },
        ] {
            let px = draw(motion);
            assert!(!seen.contains(&px), "{mode:?} {motion:?} looks like another");
            // A nod moves the shadow of the head on the neck.
            assert!(motion.nod || px[66 * 72..] == still[66 * 72..], "{mode:?} {motion:?} moves the shoulders");
            seen.push(px);
        }
        assert_eq!(draw(Motion::default()), still, "back at rest it is the first picture");
    }
}

#[test]
fn no_pixel_of_a_face_shines_at_night() {
    use present::palette::{INK, PALETTES, PAPER};
    let night = PALETTES.iter().find(|p| p.name == "night").expect("the night palette");
    for mode in [Mode::Flat, Mode::Solid] {
        for seed in 0..12 {
            let px = portrait(mode, &Person::from_seed(seed), seed, Shot::Bust, 42, 60, Motion::default());
            assert!(px.contains(&INK), "{mode:?} {seed}: no outline");
            let paper = px.iter().filter(|i| **i == PAPER).count();
            assert_eq!(paper, 0, "{mode:?} {seed}");
            let brightest = px.iter().map(|i| night.colors[*i as usize]).map(|c| c.r.max(c.g).max(c.b)).max();
            assert!(brightest < Some(190), "{mode:?} {seed}: {brightest:?}");
        }
    }
}

/// Every kind of a thing the signature can name is a picture of its own on the card, in both modes: at least so many
/// pixels (6 or 2 of a hundred, or ten) are not those of any other kind.
#[test]
fn every_kind_of_a_look_shows_in_both_modes() {
    use {Cut as C, FacialHair as F, Garment as T, Gear as G};
    let base = bare(3);
    let none = Marks::default();
    let dirty = |dirt_kind| Marks { dirt: 2, dirt_kind, ..none };
    let marks = [
        none,
        Marks { scar: 2, ..none },
        Marks { bandage: 2, ..none },
        Marks { bruise: 2, ..none },
        Marks { pallor: 2, ..none },
        Marks { rings: 2, ..none },
        Marks { hollow: 2, ..none },
        Marks { flush: 2, ..none },
        Marks { wet: 2, ..none },
        dirty(Dirt::Soot),
        dirty(Dirt::Flour),
        dirty(Dirt::Clay),
        dirty(Dirt::Sawdust),
        dirty(Dirt::Ink),
        dirty(Dirt::Soil),
    ];
    let cuts = [
        C::Buzz, C::Crop, C::SidePart, C::Tousled, C::CloseCurls, C::Curls, C::Bowl, C::ShavedSides, C::Long, C::Waves, C::Ringlets, C::CentrePart, C::HalfUp,
        C::Bob, C::Ponytail, C::HighTail, C::Braid, C::TwinBraids, C::Crown, C::LowBun, C::Bun, C::Receding, C::Tonsure, C::Forelock, C::Shaved,
    ];
    let gear = [G::None, G::Coif, G::Kerchief, G::Headscarf, G::Hood, G::FeltCap, G::Beret, G::Brimmed, G::Straw, G::Helmet];
    let facial = [F::None, F::Stubble, F::Moustache, F::LongMoustache, F::Sideburns, F::Goatee, F::Trimmed, F::Beard, F::LongBeard, F::BraidedBeard];
    let garments = [T::Shirt, T::Tunic, T::LacedShirt, T::Kaftan, T::Gown, T::Robe, T::FurCoat];
    let ends = |set: fn(&mut Shape, i8)| {
        [-2, 2].map(|value| {
            let mut shape = Shape::default();
            set(&mut shape, value);
            Person { shape, ..base }
        })
    };
    let kinds: Vec<(&str, usize, Vec<Person>)> = vec![
        ("cut", 150, cuts.map(|cut| Person { cut, ..base }).to_vec()),
        ("gear", 150, gear.map(|gear| Person { gear, ..base }).to_vec()),
        ("facial hair", 10, facial.map(|facial| Person { facial, ..base }).to_vec()),
        ("garment", 50, garments.map(|garment| Person { garment, ..base }).to_vec()),
        ("body wear", 50, [BodyWear::Nothing, BodyWear::Jerkin, BodyWear::Mail].map(|body| Person { body, ..base }).to_vec()),
        ("weave", 50, [Pattern::Plain, Pattern::Stripes, Pattern::Check, Pattern::Patches].map(|pattern| Person { pattern, ..base }).to_vec()),
        (
            "over",
            50,
            [Outfit::Plain, Outfit::Apron, Outfit::LeatherApron, Outfit::Smock, Outfit::Tabard, Outfit::Waistcoat].map(|outfit| Person { outfit, ..base }).to_vec(),
        ),
        (
            "neck",
            40,
            [Accessory::Nothing, Accessory::Pouch, Accessory::Scarf, Accessory::Tape, Accessory::Chain].map(|accessory| Person { accessory, ..base }).to_vec(),
        ),
        ("mark", 8, marks.map(|marks| Person { marks, ..base }).to_vec()),
        ("years", 8, [(9, 0), (30, 0), (50, 1), (64, 2), (85, 3)].map(|(years, grey)| Person { years, grey, ..base }).to_vec()),
        ("bridge", 8, ends(|s, v| s.bridge = v).to_vec()),
        ("lips", 8, ends(|s, v| s.lips = v).to_vec()),
        ("tilt", 8, ends(|s, v| s.eye_tilt = v).to_vec()),
        ("chin", 8, ends(|s, v| s.chin = v).to_vec()),
        ("ears", 8, ends(|s, v| s.ears = v).to_vec()),
    ];
    let mut alike = Vec::new();
    for mode in [Mode::Flat, Mode::Solid] {
        for (kind, least, people) in &kinds {
            let drawn: Vec<Vec<u8>> = people.iter().map(|who| portrait(mode, who, 3, Shot::Bust, 42, 60, Motion::default())).collect();
            for (i, a) in drawn.iter().enumerate() {
                for (j, b) in drawn.iter().enumerate().skip(i + 1) {
                    let n = count(a, b);
                    if n < *least {
                        alike.push(format!("{mode:?} {kind}: {i} and {j} differ in {n} pixels"));
                    }
                }
            }
        }
    }
    assert!(alike.is_empty(), "{alike:#?}");
}

fn shown(who: &Person, action: Action, picture: u16, turn: u8) -> Drawn {
    figure(who, 3, &Stance { now: Moment { action, picture }, ..Stance::at(turn, action) }, 64)
}

#[test]
fn a_figure_stands_on_its_foot_and_lies_when_it_sleeps() {
    for turn in 0..8 {
        let up = shown(&bare(3), Action::Idle, 0, turn);
        let below = up.cell.h - up.foot.1;
        assert!((0..=14).contains(&below), "{turn}: {below} rows under the ground line");
        assert!((54..=106).contains(&up.cell.h), "{turn}: {} rows tall at a tile of 64", up.cell.h);
        assert!((0..up.cell.w).contains(&up.foot.0));
        for action in [Action::Sleep, Action::Death] {
            // from the side one who lies is low; from high above they are as long as they are
            let low = |action| figure(&bare(3), 3, &Stance { indoors: true, ..Stance::at(turn, action) }, 32);
            let (up, down) = (low(Action::Idle), low(action));
            assert!(down.cell.h * 3 < up.cell.h * 2, "{turn} {action:?}: {} rows", down.cell.h);
        }
    }
    assert!(shown(&bare(3), Action::Idle, 0, 0).cell.px.iter().all(|&p| p < 128 || p == art::CLEAR));
}

/// What the signature names is on the figure too: the same person is seen on the street and on the card.
#[test]
fn what_a_person_wears_holds_and_suffers_shows_on_the_figure() {
    let bare = bare(3);
    let hurt = |part, depth| {
        let mut marks = Marks::default();
        marks.hurts[0] = Hurt { kind: HurtKind::Cut, part, right: false, depth, healing: Healing::Fresh };
        Person { marks, ..bare }
    };
    let changes = [
        ("a hat", Person { gear: Gear::Brimmed, ..bare }),
        ("no hair", Person { cut: Cut::Shaved, ..bare }),
        ("a long beard", Person { facial: FacialHair::LongBeard, ..bare }),
        ("a gown", Person { garment: Garment::Gown, ..bare }),
        ("mail", Person { body: BodyWear::Mail, ..bare }),
        ("an apron", Person { outfit: Outfit::Apron, ..bare }),
        ("a knife", Person { held: Held::Knife, ..bare }),
        ("a spear", Person { held: Held::Spear, ..bare }),
        ("a bow", Person { held: Held::Bow, ..bare }),
        ("a load", Person { carrying: true, ..bare }),
        ("bare feet", Person { barefoot: !bare.barefoot, ..bare }),
        ("a child", Person { age: Age::Child, years: 7, ..bare }),
        ("a wound on the face", hurt(HurtPart::Cheek, 3)),
        ("a wound on an arm", hurt(HurtPart::Arm, 3)),
        ("a wound on a leg", hurt(HurtPart::Leg, 3)),
        ("a frown", Person { mood: Mood::Frown, ..bare }),
        ("alarm", Person { mood: Mood::Surprise, ..bare }),
        ("a wary face", Person { mood: Mood::Wary, ..bare }),
    ];
    let still = shown(&bare, Action::Idle, 0, 0);
    for (name, who) in changes {
        assert_ne!(shown(&who, Action::Idle, 0, 0), still, "{name} does not show");
    }
}

/// How people move comes from who they are: the calling, the years and the health.
#[test]
fn a_walk_tells_the_calling_the_years_and_the_health() {
    let plain = Person { bearing: Bearing::Plain, years: 30, marks: Marks::default(), mood: Mood::Neutral, ..bare(3) };
    let step = |who: &Person| match Known::new(who, 3).pace(Action::Walk) {
        Pace::Ground { way, .. } => way,
        other => panic!("a walk goes by {other:?}"),
    };
    let of = |bearing| Person { bearing, ..plain };
    assert!(step(&of(Bearing::Guard)) > step(&plain) && step(&plain) > step(&of(Bearing::Scholar)));
    assert!(step(&Person { age: Age::Old, years: 78, ..plain }) < step(&plain));
    let ill = Person { marks: Marks { pallor: 2, ..Marks::default() }, ..plain };
    assert!(step(&ill) < step(&plain));
    let all = [Bearing::Plain, Bearing::Guard, Bearing::Labourer, Bearing::Trader, Bearing::Scholar, Bearing::Proud];
    let walks: Vec<Drawn> = all.iter().map(|&b| shown(&of(b), Action::Walk, 3, 2)).collect();
    for (i, one) in walks.iter().enumerate() {
        assert!(walks[..i].iter().all(|other| other != one), "{:?} walks like another", all[i]);
    }
}

#[test]
fn pictures_follow_the_ground_or_the_clock_and_come_round() {
    let ground = Pace::Ground { way: 20, count: 24 };
    assert_eq!([0, 19, 20, 479, 480].map(|way| ground.picture(999, way)), [0, 0, 1, 23, 0]);
    let clock = |after| Pace::Clock { hold: 5, count: 4, after };
    let run = |after| (0..9).map(|n| clock(after).picture(n * 5, 0)).collect::<Vec<_>>();
    assert_eq!(run(After::Again), [0, 1, 2, 3, 0, 1, 2, 3, 0]);
    assert_eq!(run(After::Back), [0, 1, 2, 3, 2, 1, 0, 1, 2]);
    assert_eq!(run(After::Stay), [0, 1, 2, 3, 3, 3, 3, 3, 3]);
    let who = bare(3);
    let [walk, run] = [Action::Walk, Action::Run].map(|action| match Known::new(&who, 3).pace(action) {
        Pace::Ground { way, count } => way * u64::from(count),
        other => panic!("{action:?} goes by {other:?}"),
    });
    assert!(run > walk && walk > 256, "two steps of a walk go {walk} of 256 to a tile, of a run {run}");
}

/// Each action is a picture of its own and moves, but for the dead.
#[test]
fn every_action_has_its_own_moving_figure() {
    let who = bare(3);
    let mut seen: Vec<(Action, Drawn)> = Vec::new();
    for action in art::people::ACTIONS {
        let first = shown(&who, action, 0, 2);
        assert!(seen.iter().all(|(_, d)| *d != first), "{action:?} looks like another");
        let moves = (1..6).any(|n| shown(&who, action, n, 2) != first);
        assert_eq!(moves, action != Action::Death, "{action:?}");
        seen.push((action, first));
    }
}

#[test]
fn a_change_of_action_begins_with_the_old_and_ends_with_the_new() {
    let who = bare(3);
    let (idle, dig) = (Moment { action: Action::Idle, picture: 2 }, Moment { action: Action::Dig, picture: 4 });
    let at = |share| figure(&who, 3, &Stance { now: dig, from: Some((idle, share)), ..Stance::at(2, Action::Dig) }, 64);
    assert_eq!(at(16), shown(&who, Action::Dig, 4, 2));
    assert_ne!(at(8), at(16));
    assert_ne!(at(8), at(0));
    assert_eq!(Known::new(&who, 3).passing(Action::Walk, Action::Walk), 0);
    assert!(Known::new(&who, 3).passing(Action::Idle, Action::Attack) < Known::new(&who, 3).passing(Action::Idle, Action::Dig));
}
