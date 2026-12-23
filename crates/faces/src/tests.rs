use super::*;
use art::people::{BodyWear, HairStyle, HeadWear, Held, Mood};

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

#[test]
fn what_the_person_wears_and_feels_shows() {
    let bare = Person { head: HeadWear::Bare, body: BodyWear::Nothing, held: Held::Nothing, mood: Mood::Neutral, hair_style: HairStyle::Short, ..Person::from_seed(3) };
    let px = portrait(Mode::Flat, &bare, 3, Shot::Bust, 48, 48, Motion::default());
    let changes = [
        ("a hat", Person { head: HeadWear::Hat, ..bare }, 60),
        ("mail", Person { body: BodyWear::Mail, ..bare }, 60),
        ("a jerkin", Person { body: BodyWear::Jerkin, ..bare }, 30),
        ("a knife", Person { held: Held::Knife, ..bare }, 20),
        ("a spear", Person { held: Held::Spear, ..bare }, 20),
        ("no hair", Person { hair_style: HairStyle::Bald, ..bare }, 60),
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
    let who = Person { held: Held::Nothing, ..Person::from_seed(2) };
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
