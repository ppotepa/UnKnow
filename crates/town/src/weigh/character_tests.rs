use super::*;
use crate::intent::{Intent, Kind, Rules, Weighing, Will, KINDS};
use kernel::PlaceId;
use world::Gist;

fn claim(maybe: bool) -> Claim {
    let g = Gist::new("Attack").agent(Who::Person(PersonId(9))).patient(Who::Person(PersonId(2))).at(Site::At(PlaceId(3)));
    Claim::from_gist(&if maybe { g.mode(Stance::Maybe) } else { g })
}

/// One situation with every kind of intent open.
fn weighing(c: &Claim, press: [u8; 5], pressure: u8, roll: u64, v: Vector) -> Weighing {
    let options = vec![
        Intent::tell(PersonId(2), c),
        Intent::warn(c),
        Intent::Avoid { place: PlaceId(3), until: 5 },
        Intent::ask(PersonId(4), c),
        Intent::post(c),
        Intent::request(c, 5),
        Intent::Offer { to: PersonId(2), thing: Stuff::Help },
        Intent::Nothing,
    ];
    Weighing { who: PersonId(1), claim: c.clone(), press, pressure: [pressure; 5], vector: v, options, own: false, roll }
}

fn flat() -> Vector {
    Vector { weight: [50; 5], bias: [0; KINDS] }
}

/// The character with one trait (by index in `NAMES`) set and the rest in the middle.
fn with(k: usize, value: u8) -> Character {
    let mut v = [50u8; 11];
    v[k] = value;
    Character::from_values(v)
}

const SITUATIONS: [[u8; 5]; 5] = [[60, 0, 40, 40, 40], [30, 0, 0, 30, 70], [90, 20, 60, 50, 20], [10, 10, 10, 10, 10], [50, 50, 0, 70, 0]];

fn top(w: &Weighing) -> Kind {
    Rules.choose(w)[0].intent.kind()
}

#[test]
fn a_middle_character_changes_nothing() {
    for maybe in [false, true] {
        let c = claim(maybe);
        let v = Vector { weight: [10, 20, 30, 40, 99], bias: [-10, -5, 0, 1, 5, 7, 10, 3] };
        assert_eq!(shaped(v, &Character::MID, &c), v);
    }
}

#[test]
fn two_people_in_the_same_situation_choose_differently_by_each_trait() {
    for (k, name) in world::character::NAMES.iter().enumerate() {
        let mut differ = 0;
        for maybe in [false, true] {
            let c = claim(maybe);
            for press in SITUATIONS {
                for pressure in [0u8, 50, 100] {
                    for roll in 0..60u64 {
                        let low = weighing(&c, press, pressure, roll * 0x9E37_79B9, shaped(flat(), &with(k, 0), &c));
                        let high = Weighing { vector: shaped(flat(), &with(k, 100), &c), ..low.clone() };
                        if top(&low) != top(&high) {
                            differ += 1;
                        }
                    }
                }
            }
        }
        assert!(differ > 0, "{name} never changes what is chosen");
    }
}

/// (trait index, kind, sign): the kind scores higher with the trait high when the sign is
/// positive and lower when negative, in the situation `c` of the test.
#[test]
fn each_trait_leans_the_documented_way() {
    use Kind::*;
    let table: [(usize, Kind, i32, bool); 14] = [
        (0, Ask, 1, false), (1, Nothing, 1, false), (1, Post, -1, false), (2, Avoid, -1, false), (3, Post, -1, true), (3, Tell, -1, true),
        (4, Warn, 1, false), (4, Offer, 1, false), (5, Post, 1, false), (6, Warn, 1, false), (7, Avoid, 1, false), (8, Request, -1, false), (9, Tell, 1, false), (10, Post, 1, false),
    ];
    for (k, kind, sign, maybe) in table {
        let c = claim(maybe);
        let w = weighing(&c, [60, 0, 40, 40, 40], 50, 0, flat());
        let at = |value: u8| {
            let v = shaped(flat(), &with(k, value), &c);
            let w = Weighing { vector: v, ..w.clone() };
            let i = w.options.iter().position(|o| o.kind() == kind).unwrap();
            Rules::score(&w, &w.options[i], i).0 as i32
        };
        assert!((at(100) - at(0)) * sign > 0, "{} should move {kind:?} by sign {sign}", world::character::NAMES[k]);
    }
}

#[test]
fn no_trait_moves_any_score_by_more_than_its_bound() {
    for k in 0..11 {
        for maybe in [false, true] {
            let c = claim(maybe);
            for press in SITUATIONS {
                for pressure in [0u8, 100] {
                    let w = weighing(&c, press, pressure, 3, flat());
                    for value in [0u8, 25, 75, 100] {
                        let w2 = Weighing { vector: shaped(flat(), &with(k, value), &c), ..w.clone() };
                        for (i, o) in w.options.iter().enumerate() {
                            let d = (Rules::score(&w, o, i).0 as i32 - Rules::score(&w2, o, i).0 as i32).abs();
                            assert!(d <= TRAIT_BOUND, "{} at {value} moved {:?} by {d}", world::character::NAMES[k], o.kind());
                        }
                    }
                }
            }
        }
    }
}

/// A boar seen near the town by someone unnamed: unclear cause, a fright.
fn boar() -> Claim {
    Claim::from_gist(&Gist::new("Frighten").agent(Who::Someone).patient(Who::Kind(0)).at(Site::InTown))
}

fn at_neuro(n: u8, c: &Claim, press: [u8; 5], pressure: u8, roll: u64) -> Weighing {
    weighing(c, read_worse(press, n, c), pressure, roll, nervous(flat(), n, c))
}

#[test]
fn a_middle_neuroticism_changes_nothing() {
    for c in [boar(), claim(true), claim(false)] {
        assert_eq!(read_worse([60, 0, 40, 40, 40], 50, &c), [60, 0, 40, 40, 40]);
        assert_eq!(nervous(flat(), 50, &c), flat());
    }
}

#[test]
fn only_an_unclear_threat_is_read_worse_and_by_one_step() {
    let c = boar();
    assert!(unclear(&c) && !unclear(&claim(false)) && unclear(&claim(true)));
    assert_eq!(read_worse([60, 0, 0, 0, 0], 100, &claim(false)), [60, 0, 0, 0, 0]);
    let mut last = 0;
    for n in 0..=100u8 {
        let p = read_worse([40, 9, 9, 9, 9], n, &c);
        assert!(p[0] >= last && p[0] <= 52 && p[1..] == [9, 9, 9, 9], "n {n}: {p:?}");
        last = p[0];
    }
    assert_eq!(read_worse([40, 0, 0, 0, 0], 100, &c)[0], 50);
    assert_eq!(read_worse([0, 5, 0, 0, 0], 100, &c)[0], 0, "no danger is not invented");
}

#[test]
fn a_nervous_person_leans_to_ask_and_pass_on_what_was_heard() {
    let (calm, tense) = (nervous(flat(), 0, &claim(true)), nervous(flat(), 100, &claim(true)));
    assert!(tense.bias[Kind::Ask as usize] > calm.bias[Kind::Ask as usize]);
    assert!(tense.bias[Kind::Tell as usize] > calm.bias[Kind::Tell as usize]);
    assert_eq!(nervous(flat(), 100, &claim(false)), flat());
}

#[test]
fn neuroticism_moves_no_score_by_more_than_the_bound() {
    for c in [boar(), claim(true), claim(false)] {
        for press in SITUATIONS {
            for pressure in [0u8, 100] {
                let w = weighing(&c, press, pressure, 3, flat());
                for n in [0u8, 25, 75, 100] {
                    let w2 = at_neuro(n, &c, press, pressure, 3);
                    for (i, o) in w.options.iter().enumerate() {
                        let d = (Rules::score(&w, o, i).0 as i32 - Rules::score(&w2, o, i).0 as i32).abs();
                        assert!(d <= TRAIT_BOUND, "neuroticism {n} moved {:?} by {d}", o.kind());
                    }
                }
            }
        }
    }
}

/// The boar of the brief: five people from calm to anxious, one situation, five reactions.
#[test]
fn the_boar_brings_five_reactions_by_neuroticism() {
    let c = boar();
    let mut seen = Vec::new();
    let mut asks = Vec::new();
    for n in [0u8, 25, 50, 75, 100] {
        let w = at_neuro(n, &c, [40, 0, 0, 10, 40], 50, 7);
        let mut r = Rules;
        let ch = r.choose(&w);
        let ask = w.options.iter().enumerate().find(|(_, o)| o.kind() == Kind::Ask).map(|(i, o)| Rules::score(&w, o, i).0).unwrap();
        asks.push(ask);
        seen.push((w.press[0], ch.iter().map(|x| (x.intent.kind(), x.score)).collect::<Vec<_>>()));
    }
    assert!(seen.windows(2).all(|p| p[0].0 <= p[1].0), "the safety press grows with neuroticism");
    assert!(asks.windows(2).all(|p| p[0] <= p[1]) && asks[0] < asks[4]);
    assert!(asks.windows(2).all(|p| p[0] < p[1]), "each of the five asks a little more: {asks:?}");
    assert_eq!(seen[0].1[0].0, Kind::Avoid, "the calm one keeps away: {seen:?}");
    assert_eq!(seen[4].1[0].0, Kind::Ask, "the anxious one first seeks confirmation: {seen:?}");
}
