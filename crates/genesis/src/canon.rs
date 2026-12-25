//! The canon of a world: the capital, its king, the sea, the mountains, the dragons that live there, a few legends with
//! their tales, the forebears of some of the old, and where each resident was born and left from (docs/lingua.md section
//! 22.16). A pure function of the seed with a stream of its own, so nothing else of the world moves when it is made.
use kernel::stream;
use kernel::{draw_below, PersonId};
use world::canon::{Canon, CanonId, CanonKind, Dir, Entry, Fact, Reality, Rel, Subject, Tale};
use world::{Kin, Params, Sex, World};

use crate::names;
use crate::rng::Rng;

/// The directions a fact can name.
const DIRS: [Dir; 4] = [Dir::North, Dir::East, Dir::South, Dir::West];

/// The age from which a person may have a forebear who saw a dragon.
const OLD: u8 = 60;

/// Separates the draws of the tales and of the lives from every other use of the stream.
const TALE: u64 = 0x5441_4C45;
const LIFE: u64 = 0x4C49_4645;
/// The age from which the parent of a root of a family is taken to be gone.
const ORPHANED: u8 = 45;

struct Builder {
    canon: Canon,
    /// Names no entry may take: the residents (whole and first), the places and the locality, and the entries so far.
    used: Vec<String>,
}

impl Builder {
    fn entry(&mut self, kind: CanonKind, concept: &'static str, name: Option<String>, reality: Reality, days_away: u8, rarity_permille: u16) -> CanonId {
        let id = CanonId(self.canon.entries.len() as u32);
        if let Some(n) = &name {
            self.used.push(n.clone());
        }
        self.canon.entries.push(Entry { id, kind, concept, name, reality, days_away, rarity_permille });
        id
    }

    fn fact(&mut self, subject: CanonId, rel: Rel, object: Option<CanonId>, years_ago: u16, reach: u8) {
        self.fact_of(Subject::Canon(subject), rel, object, years_ago, reach);
    }

    /// A fact about anyone, and its number.
    fn fact_of(&mut self, subject: Subject, rel: Rel, object: Option<CanonId>, years_ago: u16, reach: u8) -> u32 {
        let id = self.canon.facts.len() as u32;
        self.canon.facts.push(Fact { id, subject, rel, object, years_ago, reach });
        id
    }

    /// A name made by `make` that is not taken yet; after forty tries the last one stands.
    fn fresh(&self, rng: &mut Rng, make: impl Fn(&mut Rng) -> String) -> String {
        let mut name = make(rng);
        for _ in 0..40 {
            if !self.used.contains(&name) {
                break;
            }
            name = make(rng);
        }
        name
    }
}

/// A first name of a man or a woman: one draw picks both.
fn first_name(rng: &mut Rng) -> String {
    let k = rng.below(2 * names::FIRST_COUNT);
    let sex = if k < names::FIRST_COUNT { Sex::Man } else { Sex::Woman };
    names::first_name_of(sex, k % names::FIRST_COUNT)
}

/// A first name of the one sex asked.
fn first_name_of_a(sex: Sex) -> impl Fn(&mut Rng) -> String {
    move |rng| names::first_name_of(sex, rng.below(names::FIRST_COUNT))
}

/// Makes the canon of a world from the seed of its parameters.
pub fn generate(params: &Params, world: &World) -> Canon {
    let seed = params.seed;
    let mut rng = Rng::new(seed, stream::CANON, 0);
    let mut used: Vec<String> = Vec::new();
    for p in &world.people {
        used.push(p.name.clone());
        if let Some(first) = p.name.split(' ').next() {
            used.push(first.to_string());
        }
    }
    used.extend(world.places.iter().map(|p| p.name.clone()));
    used.push(world.name.clone());
    let mut b = Builder { canon: Canon::default(), used };

    // The capital and its king.
    let capital_days = rng.range(3, 6) as u8;
    let capital_name = b.fresh(&mut rng, names::locality);
    let capital = b.entry(CanonKind::Place, "Capital", Some(capital_name), Reality::Offstage, capital_days, 0);
    let king_name = b.fresh(&mut rng, first_name_of_a(Sex::Man));
    let king = b.entry(CanonKind::Person, "King", Some(king_name), Reality::Offstage, capital_days, 0);
    // The sea and the mountains, in two different directions.
    let sea_days = rng.range(4, 9) as u8;
    let sea = b.entry(CanonKind::Place, "Sea", None, Reality::Offstage, sea_days, 0);
    let mountain_days = rng.range(2, 5) as u8;
    let mountains = b.entry(CanonKind::Place, "Mountains", None, Reality::Offstage, mountain_days, 0);
    let sea_at = rng.below(DIRS.len() as u32) as usize;
    let mountains_at = (sea_at + 1 + rng.below(3) as usize) % DIRS.len();
    // The dragons: a legend that may be true, rare to the point of never.
    let rarity = rng.range(1, 5) as u16;
    let dragons = b.entry(CanonKind::Creature, "Dragon", None, Reality::Rare, mountain_days, rarity);

    for id in [capital, king, sea, mountains] {
        let reach = rng.range(85, 95) as u8;
        b.fact(id, Rel::Exists, None, 0, reach);
    }
    b.fact(dragons, Rel::Exists, None, 0, 60);
    b.fact(king, Rel::Rules, Some(capital), 0, 35);
    b.fact(sea, Rel::LiesToward(DIRS[sea_at]), None, 0, 40);
    b.fact(mountains, Rel::LiesToward(DIRS[mountains_at]), None, 0, 40);
    b.fact(dragons, Rel::LivesIn, Some(mountains), 0, 30);

    // Three to six legends: each is known to a few.
    for _ in 0..3 + rng.below(4) {
        let title = b.fresh(&mut rng, names::legend);
        let id = b.entry(CanonKind::Legend, "Legend", Some(title), Reality::Past, 0, 0);
        let reach = rng.range(20, 50) as u8;
        let ago = rng.range(60, 300) as u16;
        b.fact(id, Rel::Exists, None, ago, reach);
    }

    // A forebear of a third of the old, who saw a dragon.
    for p in world.people.iter().filter(|p| p.age >= OLD) {
        let mut own = Rng::new(seed, stream::CANON, 1 + u64::from(p.id.0));
        if own.below(3) != 0 {
            continue;
        }
        let concept = if own.below(2) == 0 { "Grandfather" } else { "Grandmother" };
        let sex = if concept == "Grandmother" { Sex::Woman } else { Sex::Man };
        let name = b.fresh(&mut own, first_name_of_a(sex));
        let ago = own.range(40, 60) as u16;
        let forebear = b.entry(CanonKind::Person, concept, Some(name), Reality::Past, 0, 0);
        b.fact(forebear, Rel::KinOf { who: p.id, kin: Kin::Parent }, None, ago, 10);
        b.fact(forebear, Rel::Saw, Some(dragons), ago, 15);
    }
    tales(&mut b, seed, capital, sea, mountains, dragons);
    lives(&mut b, seed, world);
    b.canon
}

/// For each legend a hero and one of four tales of them.
fn tales(b: &mut Builder, seed: u64, capital: CanonId, sea: CanonId, mountains: CanonId, dragons: CanonId) {
    let legends: Vec<(CanonId, u16, u8)> = b
        .canon
        .entries
        .iter()
        .filter(|e| e.kind == CanonKind::Legend)
        .filter_map(|e| b.canon.facts_of(Subject::Canon(e.id)).find(|f| f.rel == Rel::Exists).map(|f| (e.id, f.years_ago, f.reach)))
        .collect();
    for (legend, ago, reach) in legends {
        let mut own = Rng::new(seed, stream::CANON, TALE + u64::from(legend.0));
        let concept: &'static str = own.pick(&["Soldier", "Hunter", "Stranger"]);
        let name = b.fresh(&mut own, first_name);
        let hero = b.entry(CanonKind::Person, concept, Some(name), Reality::Past, 0, 0);
        let steps = match own.below(4) {
            0 => vec![(Rel::CameTo, mountains), (Rel::Fought, dragons), (Rel::Died, mountains)],
            1 => vec![(Rel::CameTo, mountains), (Rel::Killed, dragons)],
            2 => vec![(Rel::FledFrom, capital), (Rel::CameTo, sea), (Rel::Saw, dragons)],
            _ => vec![(Rel::CameTo, sea), (Rel::Died, sea)],
        };
        let facts = steps.into_iter().map(|(rel, object)| b.fact_of(Subject::Canon(hero), rel, Some(object), ago, reach)).collect();
        b.canon.tales.push(Tale { legend, facts });
    }
}

/// The parent of `p` in the house, the one of the lowest number.
fn parent_at_home(world: &World, p: PersonId) -> Option<PersonId> {
    world.bio(p)?.kin.iter().filter(|(_, k)| *k == Kin::Parent).map(|(o, _)| *o).min()
}

/// `p` with the brothers and sisters of the house.
fn siblings(world: &World, p: PersonId) -> Vec<PersonId> {
    let mut all = vec![p];
    if let Some(bio) = world.bio(p) {
        all.extend(bio.kin.iter().filter(|(_, k)| *k == Kin::Sibling).map(|(o, _)| *o));
    }
    all
}

/// Whom the family of `p` comes from: the parent furthest up the house, else the first of the brothers and sisters.
fn root(world: &World, p: PersonId) -> PersonId {
    let mut at = p;
    for _ in 0..4 {
        let Some(up) = parent_at_home(world, at) else { break };
        at = up;
    }
    if at != p {
        return at;
    }
    siblings(world, p).into_iter().min().unwrap_or(p)
}

/// The towns beyond, where each resident was born and left from, and a parent for a family that has none in the house.
fn lives(b: &mut Builder, seed: u64, world: &World) {
    let mut rng = Rng::new(seed, stream::CANON, LIFE);
    let mut towns: Vec<CanonId> = Vec::new();
    for _ in 0..2 + rng.below(2) {
        let name = b.fresh(&mut rng, names::locality);
        let days = rng.range(1, 6) as u8;
        let town = b.entry(CanonKind::Place, "Town", Some(name), Reality::Offstage, days, 0);
        b.fact(town, Rel::Exists, None, 0, 30);
        towns.push(town);
    }
    for p in &world.people {
        let Some(bio) = world.bio(p.id) else { continue };
        let head = root(world, p.id);
        let town = towns[draw_below(seed, stream::CANON, LIFE, u64::from(head.0), 0, towns.len() as u32) as usize];
        b.fact_of(Subject::Person(p.id), Rel::BornIn, Some(town), u16::from(p.age), 0);
        b.fact_of(Subject::Person(p.id), Rel::Left, Some(town), u16::from(bio.years_here), 0);
    }
    for p in &world.people {
        if world.bio(p.id).is_none() || parent_at_home(world, p.id).is_some() || root(world, p.id) != p.id {
            continue;
        }
        let town = towns[draw_below(seed, stream::CANON, LIFE, u64::from(p.id.0), 0, towns.len() as u32) as usize];
        let gone = p.age >= ORPHANED;
        let name = b.fresh(&mut rng, first_name);
        let reality = if gone { Reality::Past } else { Reality::Offstage };
        let parent = b.entry(CanonKind::Person, "Parent", Some(name), reality, 0, 0);
        for child in siblings(world, p.id).into_iter().filter(|&c| parent_at_home(world, c).is_none()) {
            b.fact(parent, Rel::KinOf { who: child, kin: Kin::Parent }, None, 0, 0);
        }
        b.fact(parent, if gone { Rel::Died } else { Rel::LivesIn }, Some(town), 0, 0);
    }
}
