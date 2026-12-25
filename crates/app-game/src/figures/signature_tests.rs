use super::*;
use crate::game::Game;
use std::collections::BTreeMap;

fn town(seed: u64) -> Game {
    Game::new(&world::Params { seed, size: 64, people: 30, ..world::Params::default() })
}

fn look_of(skin: u8, hair: u8) -> Look {
    Look { skin, hair, hair_style: 0, cloth: 3, build: 1 }
}

fn residents(g: &Game) -> impl Iterator<Item = PersonId> + '_ {
    g.sim.world().people.iter().map(|p| p.id)
}

#[test]
fn the_same_record_always_gives_the_same_description() {
    let g = town(1);
    for who in residents(&g) {
        assert_eq!(of(&g, who), of(&g, who));
    }
}

#[test]
fn every_trade_of_the_game_has_clothes_of_its_own() {
    let plain = person_of(PersonId(3), look_of(1, 2), 30, &Holdings::default());
    let covered = Look { hair_style: 3, ..look_of(1, 2) };
    for &trade in world::social::trades() {
        let facts = Facts { trade, ..Facts::default() };
        let differs = (0..8).any(|i| {
            let id = PersonId(i);
            let of = |look, facts: &Facts| person_with(id, look, 30, &Holdings::default(), facts);
            of(look_of(1, 2), &facts) != of(look_of(1, 2), &Facts::default()) || of(covered, &facts) != of(covered, &Facts::default())
        });
        assert!(differs, "{trade} wears nothing of its own");
    }
    let smith = person_with(PersonId(3), look_of(1, 2), 30, &Holdings::default(), &Facts { trade: "smith", ..Facts::default() });
    assert_eq!((plain.outfit, smith.outfit), (Outfit::Plain, Outfit::LeatherApron));
}

/// A trade and a full purse teach a body how to move; a child has learnt neither.
#[test]
fn the_bearing_follows_the_trade_and_the_purse() {
    let of = |trade, estate, age| person_with(PersonId(3), look_of(1, 2), age, &Holdings::default(), &Facts { trade, estate, ..Facts::default() }).bearing;
    let rich = ESTATES[1];
    assert_eq!([of("warden", rich, 40), of("smith", rich, 40)], [Bearing::Guard, Bearing::Labourer]);
    assert_eq!([of("clerk", 60, 40), of("clerk", rich, 40)], [Bearing::Scholar, Bearing::Proud]);
    assert_eq!([of("keeper", 60, 40), of("", 60, 40), of("smith", 60, 9)], [Bearing::Trader, Bearing::Plain, Bearing::Plain]);
}

/// The words for a stranger name the kind of hair from the look; the picture stays within that kind, by sex.
#[test]
fn the_cut_is_of_the_kind_the_words_name() {
    use Cut::*;
    for i in 0..400 {
        for hair_style in 0..4 {
            for (sex, wed) in [(Sex::Man, false), (Sex::Woman, false), (Sex::Woman, true)] {
                let facts = Facts { sex, wed, ..Facts::default() };
                let who = person_with(PersonId(i), Look { hair_style, ..look_of(1, 2) }, 30, &Holdings::default(), &facts);
                let woman = sex == Sex::Woman;
                assert_eq!(who.woman, woman);
                match (woman, hair_style) {
                    (false, 0) => assert!(matches!(who.cut, Buzz | Crop | SidePart | Tousled | CloseCurls | Curls | Bowl | ShavedSides)),
                    (false, 1) => assert!(matches!(who.cut, Long | Waves | Bob | Bowl | SidePart)),
                    (false, 2) => assert!(matches!(who.cut, Receding | Tonsure | Forelock | Shaved) && who.gear == Gear::None),
                    (false, _) => assert_ne!(who.gear, Gear::None),
                    (true, 0) => assert!(matches!(who.cut, Bob | Crown | LowBun | Bun | Braid)),
                    (true, _) => assert!(matches!(who.cut, Long | Waves | CentrePart | HalfUp | Ponytail | Braid | TwinBraids | Crown | LowBun | Bun)),
                }
                if woman {
                    assert_eq!(who.facial, FacialHair::None);
                    assert!(hair_style != 3 || who.gear != Gear::None);
                    assert!(matches!(who.garment, Garment::Gown | Garment::FurCoat));
                } else {
                    assert_ne!(who.garment, Garment::Gown);
                }
            }
        }
    }
}

#[test]
fn a_wife_is_drawn_as_a_woman_and_her_husband_as_a_man() {
    let mut couples = 0;
    for seed in 1..=3 {
        let g = town(seed);
        let w = g.sim.world();
        for who in residents(&g) {
            for &(o, kind) in &w.bio(who).expect("a generated town has bios").kin {
                if kind == Kin::Spouse {
                    assert_ne!(of(&g, who).woman, of(&g, o).woman, "town {seed}: {who:?} and {o:?}");
                    assert_eq!(of(&g, who).woman, w.person(who).sex == Sex::Woman);
                    couples += 1;
                }
            }
        }
    }
    assert!(couples > 0);
}

#[test]
fn two_wives_in_three_cover_their_heads() {
    let (mut covered, mut wives) = (0, 0);
    for seed in 1..=3 {
        let g = town(seed);
        let w = g.sim.world();
        for who in residents(&g) {
            if w.person(who).sex == Sex::Woman && first_kin(w, who, Kin::Spouse).is_some() {
                covered += usize::from(of(&g, who).gear != Gear::None);
                wives += 1;
            }
        }
    }
    assert!(covered * 100 >= wives * 45 && covered * 100 <= wives * 85, "{covered} of {wives}");
}

/// The hair of the picture is the hair of the words, at every age.
#[test]
fn the_words_for_the_hair_are_its_colour_in_the_picture() {
    for (hair, word) in [(5, "red-haired"), (2, "brown-haired"), (6, "grey-haired")] {
        for age in 20..90 {
            let who = person_of(PersonId(5), look_of(1, hair), age, &Holdings::default());
            let words = crate::looks::describe(look_of(1, hair), age, None);
            let drawn = match who.hair_color() {
                c if c == pal::HAIR + hair => word,
                pal::HAIR_AGE => "grey-haired",
                _ => "white-haired",
            };
            assert!(words.contains(drawn), "{age}: {words} is drawn {drawn}");
        }
    }
}

/// A purchase at the price of the thing leaves a person as well off as they were.
#[test]
fn buying_a_thing_makes_nobody_poor() {
    let before = Holdings { coins: 60, ..Holdings::default() };
    let mut after = Holdings { coins: before.coins - Item::Spear.base(), ..before };
    after.add(Item::Spear, 1);
    assert_eq!(worth(&before), worth(&after));
}

/// Wounds, hunger and rain show, and go when their cause has gone.
#[test]
fn the_state_of_a_person_shows_on_them_and_passes() {
    let mut g = town(1);
    let (who, me) = (PersonId(0), g.player);
    let well = of(&g, who).marks;
    assert_eq!(well.pallor, 0);
    for id in [who, me] {
        g.soc.health[id.index()] = 45;
        assert_eq!(of(&g, id).marks.pallor, 2);
        g.soc.health[id.index()] = 20;
        assert_eq!(of(&g, id).marks.pallor, 3);
        g.soc.health[id.index()] = 100;
        assert_eq!(of(&g, id).marks.pallor, 0);
    }
    assert_eq!(of(&g, who).marks, well);
    let smith = PersonId(g.sim.world().people.iter().position(|p| p.trade == "smith").expect("a smith") as u32);
    let mut sooty = 0;
    for _ in 0..24 {
        g.sim.advance(3600);
        let at_work = g.sim.bodies()[smith.index()].activity == world::Activity::Work;
        let marks = of(&g, smith).marks;
        assert_eq!((marks.dirt > 0, marks.dirt_kind), (at_work, Dirt::Soot));
        sooty += u32::from(at_work);
    }
    assert!((1..24).contains(&sooty), "the smith is at work {sooty} hours");
}

/// The two bounds of `ESTATES` leave some poor and some wealthy in every town, and most in the middle or near it.
#[test]
fn the_means_split_a_town() {
    let (mut all, mut n) = (Vec::new(), BTreeMap::new());
    for seed in 1..=3 {
        let g = town(seed);
        for who in residents(&g) {
            let estate = estate_of(&g, who);
            all.push(estate);
            *n.entry(format!("{:?}", means_of(estate))).or_insert(0) += 1;
        }
    }
    all.sort_unstable();
    let share = |means: &str| n.get(means).copied().unwrap_or(0) * 100 / all.len();
    for means in ["Poor", "Middling", "Wealthy"] {
        assert!((10..=70).contains(&share(means)), "{n:?}; the estates: {all:?}");
    }
}

/// Parents, children, brothers and sisters have one root; husband and wife each have their own.
#[test]
fn a_family_shares_one_face_and_a_couple_does_not() {
    let (mut families, mut couples) = (0, 0);
    for seed in 1..=3 {
        let g = town(seed);
        let w = g.sim.world();
        for who in residents(&g) {
            for &(kin, kind) in &w.bio(who).expect("a generated town has bios").kin {
                let (a, b) = (family_of(w, who), family_of(w, kin));
                match kind {
                    // The record counts a brother's wife as a sister too.
                    Kin::Sibling if [who, kin].iter().all(|&p| first_kin(w, p, Kin::Spouse).is_none()) => assert_eq!(a, b, "brothers and sisters"),
                    Kin::Sibling => {}
                    Kin::Parent => {
                        let first = w.bio(who).unwrap().kin.iter().filter(|(_, k)| *k == Kin::Parent).map(|(q, _)| *q).min();
                        if first == Some(kin) {
                            assert_eq!(a, b, "a child and the first of the parents");
                            assert!(a.is_some());
                            families += 1;
                        }
                    }
                    Kin::Spouse => {
                        assert!(a.is_none() || a != b, "husband and wife");
                        couples += 1;
                    }
                    Kin::Child => {}
                }
            }
        }
    }
    assert!(families > 0 && couples > 0, "{families} families, {couples} couples");
}

/// No two of a town's thirty have the same outline: the cut, the headgear, the beard, the garment and what is over it.
#[test]
fn thirty_residents_have_thirty_outlines() {
    for seed in 1..=3 {
        let g = town(seed);
        let mut seen: BTreeMap<String, Vec<u32>> = BTreeMap::new();
        for who in residents(&g) {
            let p = of(&g, who);
            let outline = format!("{:?} {:?} {:?} {:?} {:?} {:?} {:?}", p.cut, p.gear, p.facial, p.garment, p.outfit, p.build, p.age);
            seen.entry(outline).or_default().push(who.0);
        }
        let shared: Vec<_> = seen.iter().filter(|(_, who)| who.len() > 1).collect();
        assert!(shared.is_empty(), "town {seed}: {shared:?}");
    }
}

/// Writes the thirty residents of the town `TOWN` (1 if unset) to the PPM file named by `SHEET`: each as the figure, the
/// flat and the solid card, three times their size (`cargo test -p app-game town_sheet -- --ignored`).
#[test]
#[ignore]
fn town_sheet() {
    use faces::{Mode, Motion};
    let out = std::env::var("SHEET").expect("SHEET names the file");
    let g = town(std::env::var("TOWN").map_or(1, |t| t.parse().expect("a seed")));
    const CELL: usize = 122;
    const ROW: usize = 64;
    const ACROSS: usize = 6;
    const ZOOM: usize = 3;
    let people: Vec<PersonId> = residents(&g).collect();
    let (w, h) = (ACROSS * CELL, people.len().div_ceil(ACROSS) * ROW);
    let mut sheet = vec![pal::PAPER; w * h];
    for (i, &who) in people.iter().enumerate() {
        let (p, seed) = (of(&g, who), super::super::seed_of(who));
        let (x, y) = (i % ACROSS * CELL, i / ACROSS * ROW);
        let mut put = |px: &[u8], wide: usize, left: usize, top: usize| {
            for (k, &c) in px.iter().enumerate().filter(|(_, &c)| c != art::CLEAR) {
                sheet[(y + top + k / wide) * w + x + left + k % wide] = c;
            }
        };
        let stance = faces::Stance::at(0, art::people::Action::Idle);
        let faces::Drawn { cell, foot } = faces::figure(&Person { mood: Mood::Neutral, ..p }, seed, &stance, 32);
        put(&cell.px, cell.w as usize, (16 - foot.0).max(0) as usize, (58 - foot.1).max(0) as usize);
        for (mode, left) in [(Mode::Flat, 33), (Mode::Solid, 77)] {
            put(&super::super::card(mode, &p, seed, Motion::default()).px, 42, left, 2);
        }
        println!("{i}: {} {:?} {:?} {:?} {:?} {:?} {}", facts_of(&g, who).trade, p.cut, p.gear, p.facial, p.garment, p.outfit, p.years);
    }
    let mut file = format!("P6\n{} {}\n255\n", w * ZOOM, h * ZOOM).into_bytes();
    for i in 0..w * h * ZOOM * ZOOM {
        let (x, y) = (i % (w * ZOOM) / ZOOM, i / (w * ZOOM) / ZOOM);
        let c = pal::PALETTES[0].colors[sheet[y * w + x] as usize];
        file.extend([c.r, c.g, c.b]);
    }
    std::fs::write(out, file).expect("the sheet is written");
}

/// The owner's wish of 2026-12-25: whatever the seed and the size of the town, the player begins as a man in light
/// armour, with short hair that is not grey.
#[test]
fn the_player_begins_as_a_man_in_a_jerkin() {
    for seed in 1..=4 {
        for people in 12..=18 {
            let g = Game::new(&world::Params { seed, size: 44, people, ..world::Params::default() });
            let me = of(&g, g.player);
            assert!(!me.woman && me.garment != Garment::Gown, "seed {seed}, {people} people");
            assert_eq!((me.body, me.age, me.grey), (BodyWear::Jerkin, Age::Adult, 0), "seed {seed}, {people} people");
            assert!(me.hair < 6 && g.look.hair_style == 0, "seed {seed}, {people} people");
            assert!(Item::Jerkin.effect().guard > 0 && g.soc.goods[g.player.index()].count(Item::Jerkin) == 1);
        }
    }
}
