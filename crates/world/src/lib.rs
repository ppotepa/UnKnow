//! The world as generated: the map, the places and the people of one locality.
//!
//! This crate is data and small pure queries. Generation lives in `genesis`,
//! and everything that changes over time lives in `sim`.
#![forbid(unsafe_code)]

use kernel::{Hash64, PersonId, PlaceId, Unit};

/// The width of a tile in centimetres when nothing else is asked for.
pub const TILE_CM: u16 = 120;

/// The widths of a tile, in centimetres, a world can be built for. A narrower tile leaves no floor in a small house
/// (and below 65 a body's reach would pass the one cell around a cell that `built::Level::lattice` looks at); on a wider
/// one a cell is wider than the furniture is deep.
pub const TILE_CMS: std::ops::RangeInclusive<u16> = 90..=240;

/// Inputs of generation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Params {
    pub seed: u64,
    /// Tiles along each side of the square map.
    pub size: u16,
    /// How many people live in the locality.
    pub people: u16,
    /// Which authored world to generate.
    pub scenario: Scenario,
    /// The width of a tile in centimetres, one of `TILE_CMS`.
    pub tile_cm: u16,
    /// How fast the clock runs and how fast people go.
    pub tempo: Tempo,
}

/// Which world a generation makes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Scenario {
    /// The ordinary town.
    #[default]
    Town,
    /// A town and a hamlet with a forest band between them: *The Road to Somewhere*.
    Road,
    /// Two towns of 48 tiles on one map with a road between their squares (packet 8G5).
    Towns,
}

impl Default for Params {
    fn default() -> Self {
        Params { seed: 1, size: 96, people: 30, scenario: Scenario::Town, tile_cm: TILE_CM, tempo: Tempo::DEFAULT }
    }
}

/// A tile position. `x` grows to the east, `y` to the south.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct Pos {
    pub x: i32,
    pub y: i32,
}

impl Pos {
    pub const fn new(x: i32, y: i32) -> Self {
        Pos { x, y }
    }

    /// Steps needed to get from one tile to another when moving along the axes.
    pub fn steps_to(self, other: Pos) -> u32 {
        self.x.abs_diff(other.x) + self.y.abs_diff(other.y)
    }
}

/// What one tile of the map holds.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Tile {
    Grass,
    Tuft,
    Dirt,
    Path,
    Water,
    Tree,
    Rock,
    Field,
    Fence,
    Wall,
    Roof,
    Door,
    Well,
    Stall,
    Bridge,
    /// A gate in a fence line, shut: it blocks as the fence does. The generator lays none.
    Gate,
    /// The same gate, open: it can be walked through.
    GateOpen,
    /// A lamp on a post, a lantern on a bracket or a fire basket: it blocks walking and stands; decision 344.
    Lamp,
}

impl Tile {
    pub fn walkable(self) -> bool {
        use Tile::*;
        matches!(self, Grass | Tuft | Dirt | Path | Field | Door | Bridge | GateOpen)
    }
}

/// The tiles of a square map, row by row from the north-west corner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Map {
    size: i32,
    tiles: Vec<Tile>,
}

impl Map {
    pub fn new(size: u16, fill: Tile) -> Self {
        Map { size: size as i32, tiles: vec![fill; size as usize * size as usize] }
    }

    pub fn size(&self) -> i32 {
        self.size
    }

    pub fn contains(&self, p: Pos) -> bool {
        p.x >= 0 && p.y >= 0 && p.x < self.size && p.y < self.size
    }

    /// The tile at a position. Everything beyond the edge is forest.
    pub fn get(&self, p: Pos) -> Tile {
        if self.contains(p) {
            self.tiles[(p.y * self.size + p.x) as usize]
        } else {
            Tile::Tree
        }
    }

    /// Sets a tile. Positions beyond the edge are ignored.
    pub fn set(&mut self, p: Pos, tile: Tile) {
        if self.contains(p) {
            self.tiles[(p.y * self.size + p.x) as usize] = tile;
        }
    }

    pub fn walkable(&self, p: Pos) -> bool {
        self.contains(p) && self.get(p).walkable()
    }
}

/// What a place is for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum PlaceKind {
    Home,
    Farm,
    Workshop,
    Store,
    Tavern,
    Shrine,
    Square,
    Well,
}

/// A named spot people go to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    pub id: PlaceId,
    pub kind: PlaceKind,
    pub name: String,
    /// North-west corner and size of the footprint, in tiles.
    pub corner: Pos,
    pub width: i32,
    pub height: i32,
    /// The walkable tile where people arrive. For a building it is the door.
    pub entry: Pos,
    /// True for a building: whoever arrives goes inside and is not seen.
    pub indoor: bool,
}

/// Five broad traits, each from 0 to 1.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Temperament {
    pub openness: Unit,
    pub discipline: Unit,
    pub sociability: Unit,
    pub warmth: Unit,
    /// How hard events hit and how slowly calm returns.
    pub neuroticism: Unit,
}

/// The three parts of tension, each from 0 to 1.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Tension {
    pub anxiety: Unit,
    pub irritability: Unit,
    pub suspicion: Unit,
}

/// What a face shows.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Expression {
    Content,
    Neutral,
    Worried,
    Angry,
    Wary,
}

impl Tension {
    pub const ZERO: Tension = Tension { anxiety: Unit::ZERO, irritability: Unit::ZERO, suspicion: Unit::ZERO };

    /// The mean of the three parts.
    pub fn level(self) -> Unit {
        Unit(((self.anxiety.0 as u32 + self.irritability.0 as u32 + self.suspicion.0 as u32) / 3) as u16)
    }

    /// The face that goes with this tension: the strongest part shows once it
    /// passes 33%, and a mind with every part under 27% looks content. The bounds
    /// sit where towns actually differ: calm people rest near 20% to 28%, and
    /// people in a troubled town near 35% to 50%.
    pub fn expression(self) -> Expression {
        let (a, i, s) = (self.anxiety.0, self.irritability.0, self.suspicion.0);
        let top = a.max(i).max(s);
        if top < Unit::from_percent(27).0 {
            Expression::Content
        } else if top < Unit::from_percent(33).0 {
            Expression::Neutral
        } else if top == i {
            Expression::Angry
        } else if top == a {
            Expression::Worried
        } else {
            Expression::Wary
        }
    }
}

/// How a person looks. Each field indexes a small range the drawing code knows.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Look {
    /// 0 to 3.
    pub skin: u8,
    /// 0 to 7.
    pub hair: u8,
    /// 0 to 3: short, long, bald on top, covered.
    pub hair_style: u8,
    /// 0 to 7.
    pub cloth: u8,
    /// 0 to 2: slight, medium, broad.
    pub build: u8,
}

/// What a person is doing in a part of the day.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Activity {
    Sleep,
    Home,
    Work,
    Meal,
    Social,
    Errand,
    Worship,
}

/// One part of a daily routine: from this minute of the day, do this there.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Slot {
    /// Minute of the day, 0 to 1439.
    pub minute: u16,
    pub activity: Activity,
    pub place: PlaceId,
}

/// Man or woman. Names, the picture and the words of kin follow it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, Default)]
pub enum Sex {
    #[default]
    Man,
    Woman,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Person {
    pub id: PersonId,
    pub name: String,
    /// What they do for a living, as a lower-case noun: "farmer", "smith".
    pub trade: String,
    pub age: u8,
    pub sex: Sex,
    pub look: Look,
    pub temperament: Temperament,
    pub home: PlaceId,
    pub work: PlaceId,
    /// Sorted by minute, never empty. A slot lasts until the next one begins.
    pub routine: Vec<Slot>,
    /// The tension this person returns to when nothing happens.
    pub rest: Tension,
    /// What the person can do.
    pub sheet: Sheet,
    /// The eleven further traits (packet 5S5).
    pub character: Character,
}

impl Person {
    /// The slot in force at a minute of the day. Before the first slot of the
    /// day, the last slot of the previous day still holds.
    pub fn slot_at(&self, minute: u16) -> Slot {
        let mut current = *self.routine.last().expect("a routine is never empty");
        for slot in &self.routine {
            if slot.minute <= minute {
                current = *slot;
            }
        }
        current
    }
}

/// How another person is related to one: what they are to that person.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kin {
    Spouse,
    /// The other is this person's child.
    Child,
    /// The other is this person's parent.
    Parent,
    Sibling,
}

/// A thing a person is fond of; each is a mass noun the language has a word for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Liking {
    Bread,
    Fish,
    Milk,
    Salt,
    Wheat,
    Rain,
}

/// What a person does for its own sake.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pastime {
    Sing,
    Walk,
    Swim,
    Dance,
    Read,
}

impl Pastime {
    pub const ALL: [Pastime; 5] = [Pastime::Sing, Pastime::Walk, Pastime::Swim, Pastime::Dance, Pastime::Read];
}

/// What the town holds of a person's past and kin besides the person record (question 4S4). Generated
/// from the seed with the people (`genesis::folk::bios`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Bio {
    /// Whole years since they came to the town, at least 1.
    pub years_here: u8,
    /// The people of the household who are kin, with what each is to this person.
    pub kin: Vec<(PersonId, Kin)>,
    /// One or two liked things.
    pub likes: [Option<Liking>; 2],
    /// What they do for fun; none only in a world built by hand.
    pub pastime: Option<Pastime>,
    /// Whole years in their trade; 0 for a child too young for one and in a world built by hand.
    pub years_in_trade: u8,
    /// What the one they learnt the trade from is to them, when it was kin.
    pub learnt_from: Option<Kin>,
}

/// One generated locality with the land around it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct World {
    pub params: Params,
    /// The locality's name.
    pub name: String,
    pub map: Map,
    /// Indexed by `PlaceId`.
    pub places: Vec<Place>,
    /// Indexed by `PersonId`.
    pub people: Vec<Person>,
    /// Indexed by `PersonId`; empty when a world is built without them (a test town).
    pub bios: Vec<Bio>,
    /// Where the beast lairs, in a clearing of the wild. `None` when the town
    /// has no walkable wild (only small towns have one).
    pub lair: Option<Pos>,
    /// The walkable tiles of the wild: paths and clearings in the forest ring,
    /// outside the built area, sorted by `(y, x)`. The lair is one of them.
    pub wild: Vec<Pos>,
    /// What is built on the places that are buildings, sorted by `place`.
    pub built: Vec<built::Building>,
    /// What lies beyond the simulation: a pure function of the seed, in no hash (`genesis::canon`).
    pub canon: canon::Canon,
}

impl World {
    pub fn place(&self, id: PlaceId) -> &Place {
        &self.places[id.index()]
    }

    pub fn person(&self, id: PersonId) -> &Person {
        &self.people[id.index()]
    }

    /// The plan of the building on a place, when one stands there.
    pub fn building(&self, place: PlaceId) -> Option<&built::Building> {
        self.built.binary_search_by_key(&place, |b| b.place).ok().map(|i| &self.built[i])
    }

    /// The kin, years in the town and likes of a person, when the world holds them.
    pub fn bio(&self, id: PersonId) -> Option<&Bio> {
        self.bios.get(id.index())
    }

    /// The married couples of a home, each once with the smaller id first, in the order of the ids; nobody is in two.
    /// Who shares a bed goes by this, both when beds are built and when they are given.
    pub fn couples(&self, home: PlaceId) -> Vec<(PersonId, PersonId)> {
        let residents: Vec<PersonId> = self.people.iter().filter(|p| p.home == home).map(|p| p.id).collect();
        let wed = |a: PersonId, b: PersonId| self.bio(a).is_some_and(|bio| bio.kin.contains(&(b, Kin::Spouse)));
        let mut out: Vec<(PersonId, PersonId)> = Vec::new();
        for (i, &a) in residents.iter().enumerate() {
            let single = |id: PersonId| !out.iter().any(|&(x, y)| x == id || y == id);
            if let Some(&b) = residents[i + 1..].iter().find(|&&b| single(a) && single(b) && wed(a, b)) {
                out.push((a, b));
            }
        }
        out
    }

    /// True when the tile is one of the walkable tiles of the wild.
    pub fn in_wild(&self, p: Pos) -> bool {
        self.wild.binary_search_by_key(&(p.y, p.x), |q| (q.y, q.x)).is_ok()
    }

    /// A hash of everything generated. Two worlds are equal when this is equal.
    pub fn hash(&self) -> u64 {
        let mut h = Hash64::new();
        h.u64(self.params.seed).u16(self.params.size).u16(self.params.people).u16(self.params.tile_cm);
        let t = self.params.tempo;
        h.u16(t.time_scale).u16(t.walk).u16(t.hurry).u8(t.child).u8(t.old).u16(t.player_walk).u16(t.player_run);
        h.bytes(self.name.as_bytes());
        for tile in &self.map.tiles {
            h.u8(*tile as u8);
        }
        for p in &self.places {
            h.u8(p.kind as u8).bytes(p.name.as_bytes());
            h.i32(p.corner.x).i32(p.corner.y).i32(p.width).i32(p.height);
            h.i32(p.entry.x).i32(p.entry.y).u8(p.indoor as u8);
        }
        for p in &self.people {
            h.bytes(p.name.as_bytes()).bytes(p.trade.as_bytes()).u8(p.age).u8(p.sex as u8);
            h.u8(p.look.skin).u8(p.look.hair).u8(p.look.hair_style).u8(p.look.cloth).u8(p.look.build);
            let t = p.temperament;
            h.u16(t.openness.0).u16(t.discipline.0).u16(t.sociability.0).u16(t.warmth.0).u16(t.neuroticism.0);
            h.u32(p.home.index() as u32).u32(p.work.index() as u32);
            for s in &p.routine {
                h.u16(s.minute).u8(s.activity as u8).u32(s.place.index() as u32);
            }
            h.u16(p.rest.anxiety.0).u16(p.rest.irritability.0).u16(p.rest.suspicion.0);
            h.bytes(&p.sheet.attributes).bytes(&p.sheet.skills);
            h.bytes(&p.character.values());
        }
        match self.lair {
            Some(l) => h.u8(1).i32(l.x).i32(l.y),
            None => h.u8(0),
        };
        for p in &self.wild {
            h.i32(p.x).i32(p.y);
        }
        h.u32(self.built.len() as u32);
        for b in &self.built {
            b.hash_into(&mut h);
        }
        h.finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn beyond_the_edge_is_forest_and_not_walkable() {
        let map = Map::new(4, Tile::Grass);
        assert_eq!(map.get(Pos::new(-1, 0)), Tile::Tree);
        assert!(!map.walkable(Pos::new(4, 0)));
        assert!(map.walkable(Pos::new(3, 3)));
    }

    /// Each decoration kind and whether it blocks movement, by `Tile::walkable` (the one definition):
    /// the standing ones (tree, rock, fence, gate shut, well, stall) block, the flat ones (tuft, bridge,
    /// gate open) do not.
    #[test]
    fn each_decoration_blocks_or_does_not_by_its_definition() {
        let table = [
            (Tile::Tuft, false),
            (Tile::Tree, true),
            (Tile::Rock, true),
            (Tile::Fence, true),
            (Tile::Gate, true),
            (Tile::GateOpen, false),
            (Tile::Well, true),
            (Tile::Stall, true),
            (Tile::Bridge, false),
            (Tile::Lamp, true),
        ];
        for (tile, blocks) in table {
            assert_eq!(!tile.walkable(), blocks, "{tile:?} blocks: {blocks}");
            let mut map = Map::new(4, Tile::Grass);
            map.set(Pos::new(1, 1), tile);
            assert_eq!(map.walkable(Pos::new(1, 1)), !blocks, "{tile:?} on the map");
        }
    }

    #[test]
    fn the_strongest_part_of_tension_shows_on_the_face() {
        let pct = Unit::from_percent;
        let t = |a, i, s| Tension { anxiety: pct(a), irritability: pct(i), suspicion: pct(s) };
        assert_eq!(t(5, 10, 15).expression(), Expression::Content);
        assert_eq!(t(30, 10, 15).expression(), Expression::Neutral);
        assert_eq!(t(70, 10, 15).expression(), Expression::Worried);
        assert_eq!(t(10, 60, 15).expression(), Expression::Angry);
        assert_eq!(t(10, 20, 55).expression(), Expression::Wary);
    }

    #[test]
    fn a_routine_wraps_around_midnight() {
        let slot = |minute, activity| Slot { minute, activity, place: PlaceId(0) };
        let person = Person {
            id: PersonId(0),
            name: String::new(),
            trade: String::new(),
            age: 30,
            sex: Sex::Man,
            look: Look::default(),
            temperament: Temperament {
                openness: Unit::HALF,
                discipline: Unit::HALF,
                sociability: Unit::HALF,
                warmth: Unit::HALF,
                neuroticism: Unit::HALF,
            },
            home: PlaceId(0),
            work: PlaceId(0),
            routine: vec![slot(360, Activity::Work), slot(1320, Activity::Sleep)],
            rest: Tension::ZERO,
            sheet: Sheet::new([5; 7], [Skill::Read, Skill::Speak, Skill::Charm]),
            character: Character::MID,
        };
        assert_eq!(person.slot_at(100).activity, Activity::Sleep);
        assert_eq!(person.slot_at(360).activity, Activity::Work);
        assert_eq!(person.slot_at(1400).activity, Activity::Sleep);
    }
}

pub mod built;
pub mod canon;
pub mod capabilities;
pub mod character;
pub mod items;
pub mod joint;
pub mod lamps;
pub mod roster;
pub mod sheet;
pub mod social;
pub mod tempo;
pub mod terrain;
pub mod things;
pub use character::Character;
pub use tempo::Tempo;
pub use sheet::{Attribute, Sheet, Skill};
pub use social::{beast, kind_code, kind_word, About, Deed, Evidence, Feeling, Relation};
pub use lingua::mcl::gist::{Gist, Moment, Site, Stance, Stuff, Who};
pub use lingua::mcl::rungs::{needs, takes, Facet};
mod namer;
pub use namer::{Namer, PlainNamer};
