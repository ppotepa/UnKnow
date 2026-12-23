use super::*;
use art::people::{Accessory, BodyWear, Cut, Dirt, FacialHair, Garment, Gear, Held, Marks, Mood, Outfit, Pattern, Shape};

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
    who.with_cut(Cut::Crop).with_gear(Gear::None).with_garment(Garment::Shirt).with_facial(FacialHair::None)
}

#[test]
fn what_the_person_wears_and_feels_shows() {
    let bare = bare(3);
    let px = portrait(Mode::Flat, &bare, 3, Shot::Bust, 48, 48, Motion::default());
    let changes = [
        ("a hat", bare.with_gear(Gear::Beret), 60),
        ("mail", Person { body: BodyWear::Mail, ..bare }, 60),
        ("a jerkin", Person { body: BodyWear::Jerkin, ..bare }, 30),
        ("a knife", Person { held: Held::Knife, ..bare }, 20),
        ("a spear", Person { held: Held::Spear, ..bare }, 20),
        ("no hair", bare.with_cut(Cut::Shaved), 60),
        ("a smile", Person { mood: Mood::Smile, ..bare }, 8),
        ("a frown", Person { mood: Mood::Frown, ..bare }, 8),
        ("alarm", Person { mood: Mood::Surprise, ..bare }, 8),
        ("a blink", Person { blink: true, ..bare }, 4),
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
        ("cut", 150, cuts.map(|cut| base.with_cut(cut)).to_vec()),
        ("gear", 150, gear.map(|gear| base.with_gear(gear)).to_vec()),
        ("facial hair", 10, facial.map(|facial| base.with_facial(facial)).to_vec()),
        ("garment", 50, garments.map(|garment| base.with_garment(garment)).to_vec()),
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
