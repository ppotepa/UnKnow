//! The canon of a world: the capital, its king, the sea, the mountains, the dragons that live there, a few legends and the
//! forebears of some of the old (docs/lingua.md#contracts-of-reading). A pure function of the seed with a stream of its own, so
//! nothing else of the world moves when it is made.
use kernel::stream;
use world::canon::{Canon, CanonId, CanonKind, Dir, Entry, Fact, Reality, Rel, Subject};
use world::{Kin, Params, World};

use crate::names;
use crate::rng::Rng;

/// The directions a fact can name.
const DIRS: [Dir; 4] = [Dir::North, Dir::East, Dir::South, Dir::West];

/// The age from which a person may have a forebear who saw a dragon.
const OLD: u8 = 60;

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
        let id = self.canon.facts.len() as u32;
        self.canon.facts.push(Fact { id, subject: Subject::Canon(subject), rel, object, years_ago, reach });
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

fn first_name(rng: &mut Rng) -> String {
    names::first_name_at(rng.below(names::FIRST_COUNT))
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
    let king_name = b.fresh(&mut rng, first_name);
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
        let name = b.fresh(&mut own, first_name);
        let ago = own.range(40, 60) as u16;
        let forebear = b.entry(CanonKind::Person, concept, Some(name), Reality::Past, 0, 0);
        b.fact(forebear, Rel::KinOf { who: p.id, kin: Kin::Parent }, None, ago, 10);
        b.fact(forebear, Rel::Saw, Some(dragons), ago, 15);
    }
    b.canon
}
