use super::*;
use crate::folk::Known;
use art::people::{Accessory, Action, Age, Bearing, BodyWear, Healing, Hurt, HurtKind, HurtPart, Cut, FacialHair, Garment, Gear, Held, Marks, Mood, Outfit, Pattern, Person};

/// A person in a plain shirt with a short cut, nothing on the head or over the shirt, and an unmarked face.
fn bare(seed: u64) -> Person {
    let who = Person { body: BodyWear::Nothing, held: Held::Nothing, outfit: Outfit::Plain, accessory: Accessory::Nothing, pattern: Pattern::Plain, marks: Marks::default(), ..Person::from_seed(seed) };
    Person { cut: Cut::Crop, gear: Gear::None, garment: Garment::Shirt, facial: FacialHair::None, ..who }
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
