use super::*;
use art::people::{BodyWear, HairStyle, HeadWear, Held, Mood};

fn count(px: &[u8], other: &[u8]) -> usize {
    px.iter().zip(other).filter(|(a, b)| a != b).count()
}

#[test]
fn a_portrait_fills_its_size_with_palette_colours_and_repeats() {
    let who = Person::from_seed(7);
    for (shot, w, h) in [(Shot::Bust, 42, 60), (Shot::Bust, 96, 96), (Shot::Face, 12, 12)] {
        let px = portrait(&who, 7, shot, w, h);
        assert_eq!(px.len() as i32, w * h);
        assert!(px.iter().all(|&p| p < 128), "no clear pixel and no shadow copy");
        assert_eq!(px, portrait(&who, 7, shot, w, h));
    }
}

#[test]
fn what_the_person_wears_and_feels_shows() {
    let bare = Person { head: HeadWear::Bare, body: BodyWear::Nothing, held: Held::Nothing, mood: Mood::Neutral, hair_style: HairStyle::Short, ..Person::from_seed(3) };
    let px = portrait(&bare, 3, Shot::Bust, 48, 48);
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
        let n = count(&px, &portrait(&who, 3, Shot::Bust, 48, 48));
        assert!(n >= least, "{name} changes only {n} pixels");
    }
    assert!(count(&px, &portrait(&bare, 4, Shot::Bust, 48, 48)) > 100, "another seed is another face");
}
