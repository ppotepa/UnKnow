//! The people: households, names, trades, temperament, looks and daily routines.
use kernel::{stream, PersonId, PlaceId, Unit};
use world::roster;
use world::{Activity, Bio, Character, Kin, Liking, Look, Person, Place, PlaceKind, Sex, Slot, Temperament, Tension};

use crate::names;
use crate::rng::Rng;

/// Trade of the person who stands by a stall on the square from 09:00 to 17:00.
pub const STALL_KEEPER: &str = "stallkeeper";
/// Trade of the one who keeps the store, there from 09:00 to 17:00.
pub const STORE_KEEPER: &str = "keeper";

/// Sizes of the households, each from one to four, that add up to `people`.
pub fn household_sizes(seed: u64, people: u16) -> Vec<u8> {
    let mut rng = Rng::new(seed, stream::GENESIS, 2);
    let mut left = people as u32;
    let mut sizes = Vec::new();
    while left > 0 {
        let want = match rng.below(10) {
            0..=1 => 1,
            2..=5 => 2,
            6..=8 => 3,
            _ => 4,
        };
        let size = want.min(left);
        sizes.push(size as u8);
        left -= size;
    }
    sizes
}

/// A workplace of the town and who works it, by shift (`roster::workplace`).
pub(crate) struct Job {
    pub(crate) place: PlaceId,
    pub(crate) kind: PlaceKind,
    pub(crate) first: &'static str,
    pub(crate) later: &'static str,
}

/// The number of the place at `at` among the places of its kind, from 0, in the order of `places` (which is the
/// order of their ids: `geometry` and `towns` number a place by its position in the vector). The one definition of
/// the index that picks a pair of trades: `jobs` and the commuters' `later_trade` both use it.
pub(crate) fn nth_of_kind(places: &[Place], at: usize) -> usize {
    places[..at].iter().filter(|q| q.kind == places[at].kind).count()
}

struct Hubs {
    tavern: PlaceId,
    square: PlaceId,
    well: PlaceId,
    store: PlaceId,
    shrine: PlaceId,
}

fn find(places: &[Place], kind: PlaceKind) -> PlaceId {
    places.iter().find(|p| p.kind == kind).map_or(PlaceId(0), |p| p.id)
}

/// The jobs of the town, in order: the stall on the square first, so that a small town always
/// has its keeper; then every place whose kind the pack gives a workplace, the nth place of a
/// kind taking the pack's pair `n % k` (`roster::workplace`).
pub(crate) fn jobs(places: &[Place]) -> Vec<Job> {
    let mut jobs = Vec::new();
    if let (Some(sq), Some((first, later))) = (places.iter().find(|p| p.kind == PlaceKind::Square), roster::workplace(PlaceKind::Square, 0)) {
        jobs.push(Job { place: sq.id, kind: PlaceKind::Square, first, later });
    }
    for (i, p) in places.iter().enumerate() {
        // The square has its one stall above; a second square adds no second job.
        if p.kind == PlaceKind::Square {
            continue;
        }
        let nth = nth_of_kind(places, i);
        let Some((first, later)) = roster::workplace(p.kind, nth) else { continue };
        jobs.push(Job { place: p.id, kind: p.kind, first, later });
    }
    jobs
}

fn rest_part(base: Unit, noise: Unit) -> Unit {
    let low = Unit::from_percent(5).0 as u32;
    let span = Unit::from_percent(35).0 as u32 - low;
    let x = (base.0 as u32 * 2 + noise.0 as u32) / 3;
    Unit((low + x * span / 65535) as u16)
}

fn mean(a: Unit, b: Unit) -> Unit {
    Unit(((a.0 as u32 + b.0 as u32) / 2) as u16)
}

/// How a day differs from the plain one: a stint in the open in the middle of
/// town (a stall, the well, the watch on the square) or a meal in the field.
struct Outdoors {
    stint: Option<PlaceId>,
    field_meal: bool,
    /// A keeper who stays at the post through the day.
    post: bool,
}

/// Which outdoor part of the day, if any, goes with a workplace and a draw.
fn outdoors(kind: PlaceKind, hubs: &Hubs, rng: &mut Rng) -> Outdoors {
    let field_meal = kind == PlaceKind::Farm && rng.percent(85);
    let stint = match kind {
        PlaceKind::Shrine => Some(hubs.square),
        PlaceKind::Tavern if rng.percent(60) => Some(hubs.well),
        PlaceKind::Workshop if rng.percent(60) => Some(hubs.square),
        _ => None,
    };
    Outdoors { stint, field_meal, post: false }
}

fn routine(rng: &mut Rng, home: PlaceId, work: PlaceId, t: &Temperament, hubs: &Hubs, out: &Outdoors) -> Vec<Slot> {
    let slot = |minute: u32, activity, place| Slot { minute: minute as u16, activity, place };
    let late = t.discipline.complement().0 as u32;
    let wake = 330 + late * 90 / 65535 + rng.below(30);
    let work_start = wake + 30 + rng.below(45);
    let stint_start = 630 + rng.below(40);
    let meal = if out.stint.is_some() { 840 + rng.below(30) } else { 720 + rng.below(60) };
    let mut meal_place = if rng.chance(Unit((t.sociability.0 as u32 * 4 / 10) as u16)) { hubs.tavern } else { home };
    if out.field_meal || out.post {
        meal_place = work;
    }
    let work_again = meal + 40 + rng.below(20);
    let mut slots = vec![
        slot(wake, Activity::Home, home),
        slot(work_start, Activity::Work, work),
        slot(meal, Activity::Meal, meal_place),
        slot(work_again, Activity::Work, work),
    ];
    if let Some(place) = out.stint {
        slots.insert(2, slot(stint_start, Activity::Work, place));
    } else if !out.post && rng.percent(35) {
        let place = if rng.percent(50) { hubs.well } else { hubs.store };
        slots.push(slot(930 + rng.below(60), Activity::Errand, place));
    }
    if !out.post && rng.percent(18) {
        slots.push(slot(1000 + rng.below(40), Activity::Worship, hubs.shrine));
    }
    let evening = 1080 + rng.below(60);
    if rng.chance(t.sociability) {
        let place = if rng.percent(55) { hubs.tavern } else { hubs.square };
        slots.push(slot(evening, Activity::Social, place));
    } else {
        slots.push(slot(evening, Activity::Home, home));
    }
    slots.push(slot(1260 + late * 60 / 65535 + rng.below(30), Activity::Sleep, home));
    slots
}

/// The people of the locality, household by household; `homes` is where each household lives.
pub fn people(seed: u64, places: &[Place], homes: &[PlaceId], sizes: &[u8], families: &[String]) -> Vec<Person> {
    people_in(seed, places, homes, sizes, families, false)
}

/// As `people`. With `prototype` set, the trades are exactly the ten of the prototype town:
/// the three second-shift trades (cook, clerk, acolyte) go to the first people left without
/// a job, and nobody draws a home trade.
pub fn people_in(seed: u64, places: &[Place], homes: &[PlaceId], sizes: &[u8], families: &[String], prototype: bool) -> Vec<Person> {
    let jobs = jobs(places);
    let hubs = Hubs {
        tavern: find(places, PlaceKind::Tavern),
        square: find(places, PlaceKind::Square),
        well: find(places, PlaceKind::Well),
        store: find(places, PlaceKind::Store),
        shrine: find(places, PlaceKind::Shrine),
    };
    let total: usize = sizes.iter().map(|s| *s as usize).sum();

    // The first jobs go to people picked at random, so every workplace has a worker.
    let mut order: Vec<usize> = (0..total).collect();
    let mut shuffle = Rng::new(seed, stream::GENESIS, 20);
    for i in (1..order.len()).rev() {
        let j = shuffle.below(i as u32 + 1) as usize;
        order.swap(i, j);
    }
    let mut assigned: Vec<Option<usize>> = vec![None; total];
    for (job, person) in order.iter().take(jobs.len()).enumerate() {
        assigned[*person] = Some(job);
    }
    // The prototype's second-shift trades: the next people in the shuffle, one for each.
    let mut second: Vec<Option<usize>> = vec![None; total];
    if prototype {
        for (k, kind) in [PlaceKind::Tavern, PlaceKind::Store, PlaceKind::Shrine].into_iter().enumerate() {
            if let (Some(person), Some(job)) = (order.get(jobs.len() + k), jobs.iter().position(|j| j.kind == kind)) {
                second[*person] = Some(job);
            }
        }
    }

    let mut out = Vec::with_capacity(total);
    for (h, size) in sizes.iter().enumerate() {
        let home = homes[h];
        let family_hair = Rng::new(seed, stream::APPEARANCE, 5000 + h as u64).below(8) as u8;
        for _ in 0..*size {
            let i = out.len();
            let mut r = Rng::new(seed, stream::GENESIS, 1000 + i as u64);
            let temperament = Temperament {
                openness: r.mean2(),
                discipline: r.mean2(),
                sociability: r.mean2(),
                warmth: r.mean2(),
                neuroticism: r.mean2(),
            };
            let age = (16 + (r.below(65) + r.below(65)) / 2) as u8;

            let (work, trade) = match assigned[i] {
                Some(j) => (jobs[j].place, jobs[j].first),
                None if second[i].is_some() => {
                    let job = &jobs[second[i].unwrap_or(0)];
                    (job.place, job.later)
                }
                None => {
                    let wanted = match r.below(100) {
                        0..=39 => Some(PlaceKind::Farm),
                        40..=59 => Some(PlaceKind::Workshop),
                        60..=69 => Some(PlaceKind::Tavern),
                        70..=79 => Some(PlaceKind::Store),
                        80..=84 => Some(PlaceKind::Shrine),
                        _ if prototype => Some(PlaceKind::Farm),
                        _ => None,
                    };
                    let choices: Vec<&Job> = jobs.iter().filter(|j| Some(j.kind) == wanted).collect();
                    if choices.is_empty() {
                        (home, *r.pick(roster::home_trades()))
                    } else {
                        let job = choices[r.below(choices.len() as u32) as usize];
                        (job.place, job.later)
                    }
                }
            };

            let mut lr = Rng::new(seed, stream::APPEARANCE, i as u64);
            let look = Look {
                skin: lr.below(4) as u8,
                hair: if lr.percent(70) { family_hair } else { lr.below(8) as u8 },
                hair_style: lr.below(4) as u8,
                cloth: lr.below(8) as u8,
                build: lr.below(3) as u8,
            };

            let t = temperament;
            let rest = Tension {
                anxiety: rest_part(t.neuroticism, r.unit()),
                irritability: rest_part(mean(t.neuroticism, t.warmth.complement()), r.unit()),
                suspicion: rest_part(mean(t.neuroticism, t.openness.complement()), r.unit()),
            };
            let mut rr = Rng::new(seed, stream::ROUTINE, i as u64);
            let mut day = outdoors(places[work.index()].kind, &hubs, &mut rr);
            day.post = trade == STALL_KEEPER || (trade == STORE_KEEPER && places[work.index()].kind == PlaceKind::Store);
            let routine = routine(&mut rr, home, work, &t, &hubs, &day);

            let sheet = world::Sheet::from_temperament(&temperament, kernel::draw(seed, kernel::stream::GENESIS, i as u64, 0x5EE7, 0));
            out.push(Person {
                id: PersonId(i as u32),
                // Named once the sexes of every home are settled.
                name: String::new(),
                trade: trade.to_string(),
                age,
                sex: if kernel::draw_below(seed, stream::GENESIS, 7407, i as u64, 0, 2) == 0 { Sex::Man } else { Sex::Woman },
                look,
                temperament,
                home,
                work,
                routine,
                rest,
                sheet,
                character: draw_character(seed, i),
            });
        }
    }
    // The couple of a home is a man and a woman: the second takes the sex the first has not.
    for &home in homes {
        if let Some((first, second)) = couple(&out, home) {
            out[second.0 as usize].sex = match out[first.0 as usize].sex {
                Sex::Man => Sex::Woman,
                Sex::Woman => Sex::Man,
            };
        }
    }
    name_all(seed, &mut out, sizes, families);
    out
}

/// The couple of a home: its eldest adult and the eldest other adult within 15 years of them.
fn couple(people: &[Person], home: PlaceId) -> Option<(PersonId, PersonId)> {
    let mut mates: Vec<&Person> = people.iter().filter(|p| p.home == home && p.age >= 18).collect();
    mates.sort_by_key(|p| (std::cmp::Reverse(p.age), p.id));
    let first = *mates.first()?;
    let second = mates.iter().skip(1).find(|p| first.age - p.age <= 15)?;
    Some((first.id, second.id))
}

/// Gives each person a first name of their sex and the family name of their household, no two
/// alike, and sees that no woman is bald on top.
fn name_all(seed: u64, people: &mut [Person], sizes: &[u8], families: &[String]) {
    let family_of = sizes.iter().enumerate().flat_map(|(h, size)| std::iter::repeat_n(&families[h], *size as usize));
    let mut used: Vec<String> = Vec::new();
    for (i, (p, family)) in people.iter_mut().zip(family_of).enumerate() {
        let mut nr = Rng::new(seed, stream::GENESIS, 3000 + i as u64);
        let mut first = names::first_name_of(p.sex, nr.below(names::FIRST_COUNT));
        let mut tries = 0;
        let mut k = nr.below(names::FIRST_COUNT);
        while used.contains(&format!("{first} {family}")) && tries < names::FIRST_COUNT {
            first = names::first_name_of(p.sex, k);
            k = (k + 1) % names::FIRST_COUNT;
            tries += 1;
        }
        p.name = format!("{first} {family}");
        used.push(p.name.clone());
        if p.sex == Sex::Woman && p.look.hair_style == 2 {
            p.look.hair_style = 1;
        }
    }
}

/// The pastime of a person, by a draw weighted by trade and temperament: a clerk or an acolyte reads more, the sociable
/// sing and dance, the reserved walk.
fn pastime(seed: u64, i: usize, p: &Person) -> world::Pastime {
    let bookish = matches!(p.trade.as_str(), "clerk" | "acolyte");
    let sociable = p.temperament.sociability.0 >= kernel::Unit::from_percent(60).0;
    let reserved = p.character.suspicion >= 65;
    let weight = |x: world::Pastime| -> u32 {
        match x {
            world::Pastime::Sing => if sociable { 5 } else { 2 },
            world::Pastime::Walk => if reserved { 8 } else { 3 },
            world::Pastime::Swim => 2,
            world::Pastime::Dance => if sociable { 5 } else { 1 },
            world::Pastime::Read => if bookish { 8 } else { 1 },
        }
    };
    let total: u32 = world::Pastime::ALL.into_iter().map(weight).sum();
    let mut left = kernel::draw_below(seed, stream::GENESIS, 7404, i as u64, 0, total);
    for x in world::Pastime::ALL {
        if left < weight(x) {
            return x;
        }
        left -= weight(x);
    }
    world::Pastime::Walk
}

/// Whole years person `i` has been at their trade: at most their age less 12, and for one who came to the town as an
/// adult at most the years since. 0 for one too young.
fn years_in_trade(seed: u64, i: usize, p: &Person, years_here: u8) -> u8 {
    let mut most = p.age.saturating_sub(12);
    if p.age.saturating_sub(years_here) >= 18 {
        most = most.min(years_here);
    }
    if most == 0 {
        return 0;
    }
    1 + kernel::draw_below(seed, stream::GENESIS, 7405, i as u64, 0, u32::from(most)) as u8
}

/// Who of the kin person `i` learnt the trade from: an elder of the household at the same trade; else, for about one in
/// three with no parent at home, a parent. The others learnt it from no kin.
fn learnt_from(seed: u64, i: usize, p: &Person, kin: &[(PersonId, Kin)], people: &[Person]) -> Option<Kin> {
    let at_home = kin.iter().find(|(id, _)| people.iter().any(|o| o.id == *id && o.trade == p.trade && o.age > p.age));
    if let Some(&(_, what)) = at_home {
        return Some(what);
    }
    let parent_at_home = kin.iter().any(|&(_, what)| what == Kin::Parent);
    (!parent_at_home && kernel::draw_below(seed, stream::GENESIS, 7406, i as u64, 0, 3) == 0).then_some(Kin::Parent)
}

/// What the town holds of each person's kin, years in the town, likes, pastime and trade, from the seed (4S4).
/// Kin are the people who share the home (the household): the two eldest adults who are within 15
/// years of each other are spouses; of two others, one 16 years or more older is the other's parent,
/// and the rest are siblings. They come from a stream of their own (`stream::GENESIS`, marker 7400
/// and up), so no other draw moves.
pub fn bios(seed: u64, people: &[Person]) -> Vec<Bio> {
    const LIKINGS: [Liking; 6] = [Liking::Bread, Liking::Fish, Liking::Milk, Liking::Salt, Liking::Wheat, Liking::Rain];
    people
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let pair = couple(people, p.home);
            let kin: Vec<(PersonId, Kin)> = people
                .iter()
                .filter(|o| o.home == p.home && o.id != p.id)
                .map(|o| {
                    let wed = pair.is_some_and(|(a, b)| (p.id == a && o.id == b) || (p.id == b && o.id == a));
                    let kin = if wed {
                        Kin::Spouse
                    } else if p.age >= o.age + 16 {
                        Kin::Child
                    } else if o.age >= p.age + 16 {
                        Kin::Parent
                    } else {
                        Kin::Sibling
                    };
                    (o.id, kin)
                })
                .collect();
            let years_here = 1 + kernel::draw_below(seed, stream::GENESIS, 7400, i as u64, 0, (p.age as u32).saturating_sub(14).max(1)) as u8;
            let first = kernel::draw_below(seed, stream::GENESIS, 7401, i as u64, 0, LIKINGS.len() as u32) as usize;
            let second = kernel::draw_below(seed, stream::GENESIS, 7402, i as u64, 0, LIKINGS.len() as u32) as usize;
            // The second is kept when it is another thing and the draw of a third decides it (about half the people).
            let two = second != first && kernel::draw_below(seed, stream::GENESIS, 7403, i as u64, 0, 2) == 0;
            let years_in_trade = years_in_trade(seed, i, p, years_here);
            let learnt_from = if years_in_trade == 0 { None } else { learnt_from(seed, i, p, &kin, people) };
            Bio { years_here, kin, likes: [Some(LIKINGS[first]), two.then_some(LIKINGS[second])], pastime: Some(pastime(seed, i, p)), years_in_trade, learnt_from }
        })
        .collect()
}

/// The eleven further traits of person `i`, 0 to 100 each, the mean of two draws
/// (so most people are near the middle and a few are far from it). They come
/// from their own stream, so no other draw of the world moves with them.
pub fn draw_character(seed: u64, i: usize) -> Character {
    let mut r = Rng::new(seed, stream::CHARACTER, i as u64);
    let mut v = [0u8; 11];
    for x in v.iter_mut() {
        *x = ((r.below(101) + r.below(101)) / 2) as u8;
    }
    Character::from_values(v)
}

#[cfg(test)]
mod trade_years_tests {
    #[test]
    fn nobody_is_longer_at_a_trade_than_their_age_allows() {
        let w = crate::generate(&world::Params { seed: 1, ..world::Params::default() });
        for p in &w.people {
            let b = w.bio(p.id).expect("a biography");
            assert!(b.years_in_trade <= p.age.saturating_sub(12), "{}", p.name);
            assert!(p.age.saturating_sub(b.years_here) < 18 || b.years_in_trade <= b.years_here, "{}", p.name);
            assert!(b.learnt_from.is_none() || b.years_in_trade > 0, "{}", p.name);
        }
    }
}

#[cfg(test)]
mod sex_tests {
    use world::{Kin, Params, Sex, World};

    fn towns() -> impl Iterator<Item = World> {
        (1..=4).map(|seed| crate::generate(&Params { seed, ..Params::default() }))
    }

    #[test]
    fn every_couple_is_a_man_and_a_woman() {
        for w in towns() {
            for p in &w.people {
                for &(o, kin) in &w.bio(p.id).expect("a biography").kin {
                    if kin == Kin::Spouse {
                        assert_ne!(p.sex, w.person(o).sex, "{} and {}", p.name, w.person(o).name);
                    }
                }
            }
        }
    }

    #[test]
    fn no_woman_is_bald_on_top() {
        for w in towns() {
            assert!(w.people.iter().all(|p| p.sex == Sex::Man || p.look.hair_style != 2));
        }
    }

    #[test]
    fn a_name_tells_the_sex() {
        for w in towns() {
            for p in &w.people {
                let first = p.name.split(' ').next().expect("a first name");
                let ends = match p.sex {
                    Sex::Man => crate::names::MEN_ENDS,
                    Sex::Woman => crate::names::WOMEN_ENDS,
                };
                assert!(ends.iter().any(|e| first.ends_with(e)), "{first} {:?}", p.sex);
            }
        }
    }

    #[test]
    fn about_half_of_a_town_are_women() {
        let (mut women, mut all) = (0, 0);
        for w in towns() {
            women += w.people.iter().filter(|p| p.sex == Sex::Woman).count();
            all += w.people.len();
        }
        assert!(women * 100 >= all * 35 && women * 100 <= all * 65, "{women} of {all}");
    }
}

