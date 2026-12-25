//! The state of a play session: the simulation, the player, and what is being said.

use crate::claims;
use crate::converse::Conversation;

use genesis::generate;
use know::claim::Claim;
use kernel::rng::stream;
use kernel::{decay_toward, draw, draw_below, GameTime, Hash64, PersonId, PlaceId, Unit};
use overmind::{Persona, Society};
use platform::Key;
use sim::{Facing, Floor, Happening, ShockKind, Sim};
use voice::{Cue, Occasion, RuleVoice};
use world::items::{stock_for, Item};
use world::things::{Lot, Operation};
use world::{Evidence, Feeling, Look, Params, PlaceKind, Pos, Sheet, Skill, Temperament, Tension, Tile};
#[cfg(test)]
use know::fx::Belief;
#[cfg(test)]
use world::Gist;

/// The steps the game makes in one second of the player's time.
pub(crate) const STEPS_PER_SECOND: u32 = 60;
/// Frames a speech bubble stays up.
const BUBBLE_FRAMES: u64 = 210;
/// Frames between remarks made in passing near the player.
const PASSING_EVERY: u64 = 200;
/// How far, in tiles, the player hears people.
const EARSHOT: u32 = 9;
/// How far, in tiles, the player sees what happens and learns of it.
const SIGHT: u32 = 6;

/// Something the player can act on.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Target {
    Person(PersonId),
    /// A stall on the square, by its tile.
    Stall(Pos),
    /// The store, by its place.
    Store(PlaceId),
    /// The notice board on the square.
    Board,
    /// A beast of the wild, by its index in `Game::beasts`.
    Beast(usize),
    /// The door of a building, from outside.
    Door(PlaceId),
    /// The outer door of the building the player is in, from inside.
    Exit,
    /// A thing of the street that offers actions (a tree, a well, a gate...), by its tile.
    Object(Pos),
    /// A piece of furniture that offers actions (a chest, a bed, a hatch...).
    Fixture(Fix),
}

/// An action a target offers.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Offer {
    Talk,
    Trade,
    /// Listen to a group conversation at the player's current place.
    Listen,
    /// Give a cut of meat to the person.
    Give,
    /// Give the loaf of bread the player carries to the person.
    GiveBread,
    /// Give a hide the player carries to the person (it settles a request "bring a hide").
    GiveHide,
    /// Give wood the player carries to the person.
    GiveWood,
    /// Give herbs the player carries to the person.
    GiveHerbs,
    /// Give all the meat the player carries to the town's common store.
    Stores,
    Read,
    Strike,
    Enter,
    /// Enter a home nobody asked the player into.
    Intrude,
    Leave,
    /// An action on an object of `world::capabilities`.
    Use(world::capabilities::Action),
}

impl Offer {
    pub fn label(self) -> &'static str {
        match self {
            Offer::Talk => "Talk",
            Offer::Trade => "Trade",
            Offer::Listen => "Listen to the conversation",
            Offer::Give => "Give a cut of meat",
            Offer::GiveBread => "Give a loaf of bread",
            Offer::GiveHide => "Give a hide",
            Offer::GiveWood => "Give wood",
            Offer::GiveHerbs => "Give herbs",
            Offer::Stores => "Give your meat to the stores",
            Offer::Read => "Read",
            Offer::Strike => "Strike",
            Offer::Enter => "Enter",
            Offer::Intrude => "Enter uninvited",
            Offer::Leave => "Leave",
            Offer::Use(a) => a.label(),
        }
    }
}

/// The small menu of what the chosen target offers.
pub struct OfferMenu {
    pub target: Target,
    pub cursor: usize,
}

/// Something the player dropped, and where it lies: the floor and the position on it, in units.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Dropped {
    pub floor: Floor,
    pub x: i32,
    pub y: i32,
    pub item: Item,
}

/// A line floating over someone's head.
pub struct Bubble {
    pub who: PersonId,
    pub text: String,
    /// The frame at which it disappears.
    pub until: u64,
}

pub struct Game {
    pub sim: Sim,
    /// Where the player stands: the floor and the position on it, in units (1/256 of a tile). `move_to` alone sets
    /// them (`game/space.rs`).
    pub floor: Floor,
    pub x: i32,
    pub y: i32,
    /// What a walker needs of the building the player is in.
    within: Option<space::Within>,
    /// The player came over stairs and has not walked off their end yet.
    climbed: bool,
    pub facing: Facing,
    /// Frames spent walking without a stop; drives the walk animation.
    pub walked: u32,
    pub look: Look,
    /// Frames since the session began.
    pub age: u64,
    /// How many times the world's clock runs: 1, or 60 in fast time (F4).
    pub pace: u32,
    /// Sixtieths of a game second owed to the town: what the steps so far did not make whole.
    pub clock_owed: u32,
    /// The developer's rates (speeds.rs). Each is at today's value unless a developer key moved it.
    pub(crate) speeds: crate::speeds::Speeds,
    /// The counter the animation reads (figures, signs, the walk cycle). It moves with `age` at the
    /// default animation rate. Not part of the game's state.
    pub(crate) anim: u64,
    /// True when the game was started with `--dev`; the developer keys need it.
    pub(crate) dev: bool,
    /// The developer view is on (collisions, paths, points, ids, seed, timings). Needs `dev`.
    pub(crate) dev_view: bool,
    /// Microseconds the last frame took to step and to draw by the platform's clock, for the developer
    /// view. None until the play loop has timed a frame (a picture has no loop and shows "-").
    pub(crate) frame_us: Option<(u32, u32)>,
    pub overlay: bool,
    /// Whether the hints show. Not part of the game's state, so not in the hash.
    pub(crate) hints_on: bool,
    /// Whether the player has folded the side away (V). Not part of the game's state.
    pub(crate) fold: bool,
    /// The world's zoom: 1, 2 or 3, whole steps. Not part of the game's state.
    pub(crate) zoom: i32,
    /// How the portraits are made (L). Not part of the game's state.
    pub(crate) portraits: faces::Mode,
    /// The looks tried on (F5 to F8). Not part of the game's state.
    pub(crate) looks_on: crate::looks_on::LooksOn,
    /// The side the street is seen from (Alt and the mouse). Not part of the game's state.
    pub(crate) turned: crate::turned::Turned,
    /// The world as it is drawn, made at the first frame (`view::frame`). Rendering state only.
    pub(crate) stage: Option<Box<crate::view::Stage>>,
    pub bubbles: Vec<Bubble>,
    /// The people of the town as the Overmind sees them, the player last.
    pub soc: Society,
    /// The player's id: one after the last villager.
    pub player: PersonId,
    pub player_tension: Tension,
    /// The game minute up to which the player's tension has faded.
    faded: GameTime,
    pub offer: Option<OfferMenu>,
    /// The section of the player's book that is open in the side.
    pub book: crate::book::Book,
    /// What the player knows of the people of the town.
    pub known: crate::known::Known,
    /// The mouse pointer and the walk a click began.
    pub pointer: crate::pointer::Pointer,
    /// Where the world and the side are drawn in the frame.
    pub(crate) screen: crate::screen::Screen,
    pub conv: Option<Conversation>,
    /// Group utterances the player actually heard, retained for the transcript.
    pub(crate) group_lines: Vec<crate::group_conversation::GroupLine>,
    /// A passive listen returns to play so the town clock can keep moving.
    pub(crate) listening_group: Option<u32>,
    /// Overhearers, with the frame their mark goes.
    pub marks: Vec<(PersonId, u64)>,
    /// The talks between townspeople in view, and what the player overheard of them.
    pub hearing: crate::bubbles::Hearing,
    /// Every operation carried out, in its spelling, until the caller takes it.
    pub log: Vec<String>,
    voice: RuleVoice,
    pub(crate) held: [bool; 4],
    /// True while the run key is held: the player walks twice as fast.
    pub(crate) running: bool,
    /// The animation frame until which the player swings the axe (set by a felling). In no hash.
    pub(crate) swing_until: u64,
    /// The last blow the player struck at a beast: which beast, how it went and the animation frame it fell on
    /// (6G2). In no hash.
    pub(crate) struck: Option<(usize, overmind::Blow, u64)>,
    /// The event of the direction key last pressed, which a walk through a door answers to.
    pub(crate) pushed: Option<kernel::EventId>,
    happenings: Vec<sim::Timed>,
    /// The notice board on the square, and the board screen's cursor when it is open.
    pub board: crate::board::Board,
    pub reading: Option<usize>,
    /// The section of the board open on its screen, by its place in `town::Section::ALL`.
    pub board_tab: usize,
    /// What the player did at the board that the town does not keep (`board_screen.rs`).
    pub board_view: crate::board_screen::View,
    /// The social life of the town: talk, news, the board's entries and each person's intents.
    pub life: town::Life,
    pub(crate) winter: Option<crate::ending::Session>,
    /// The beasts of the wild.
    pub beasts: Vec<crate::wild::Creature>,
    /// The kill the player is carrying home, until the given time.
    pub carrying: Option<(world::Deed, GameTime)>,
    /// The day the trouble ended, if it did.
    pub ended: Option<u32>,
    /// A short line shown at the foot of the screen until a frame.
    pub toast: Option<(String, u64)>,
    /// Strikes made so far; salts each strike's draws.
    pub strikes: u32,
    /// Every decision made, as `overmind::record` writes it, when recording.
    pub records: Option<Vec<String>>,
    /// The chronicle of the session, written through `jot.rs`.
    pub journal: crate::journal::Journal,
    /// False before arrival and during unconscious recovery.
    pub(crate) observing: bool,
    /// What the character heard, said, read and saw. In no hash; no rule reads it.
    pub(crate) lines: crate::lines::Lines,
    /// What the chat in the side keeps between frames. In no hash.
    pub(crate) side: crate::side::ChatState,
    /// Who holds the keys while the side is shown, and the book's cursor. In no hash.
    pub(crate) focus: crate::focus::Focus,
    /// The teaching mode's cards and the last frame's snapshot. In no hash; no rule reads it.
    pub(crate) teach: crate::hints::Teach,
    /// The player's own firsts, in words, for the journal: the first purchase and the first
    /// gift. Not hashed and no rule reads it.
    pub(crate) diary: Vec<String>,
    /// The free line of the chat: its text, whether it exists and what the town heard. In no hash.
    pub(crate) say: crate::side::say::State,
    /// The research panel (`--research`): None in player mode. Reads state only; in no hash.
    pub(crate) research: Option<crate::side::research::Research>,
    /// What the player lets be heard (the two buttons in the world's corner). In no hash.
    pub(crate) audible: crate::audible::Audible,
    /// What the mouse holds between a press and a release on the book. In no hash.
    pub(crate) hand: crate::side::Hand,
    /// What the player dropped, where it lies.
    /// In the hash once something lies there, so a game that dropped nothing hashes as before.
    pub(crate) ground: Vec<Dropped>,
    /// The places the player has learned of (seen from the street or entered), for the map page.
    /// In no hash.
    pub(crate) learned: Vec<kernel::PlaceId>,
    /// The leader of the town, when `--leader` is on (packet 7G8); off by default.
    pub(crate) chain: Option<town::chain::Chain>,
    /// The leader's tasks the player took.
    pub(crate) took: Vec<crate::tasks::Took>,
    /// The piece of work the player follows, shown as a line in the side's status. In no hash.
    pub(crate) tracked: Option<town::opportunity::OpportunityId>,
    /// The context marks over people are shown (the player holds the key for them). In no hash.
    pub(crate) alt_marks: bool,
    /// What over heads is worked out once a frame (`bubbles/cache.rs`). In no hash.
    pub(crate) bubble_cache: std::cell::RefCell<crate::bubbles::Cache>,
}

/// Where the player's tension settles when nothing happens.
const PLAYER_REST: Tension = Tension { anxiety: Unit(9830), irritability: Unit(6554), suspicion: Unit(6554) };

/// The player's sheet and temperament: middling, a little better at talk.
fn player_persona() -> Persona {
    let h = Unit::HALF;
    Persona {
        sheet: Sheet::new([5, 6, 6, 6, 5, 5, 5], [Skill::Speak, Skill::Read, Skill::Charm]),
        temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h },
    }
}

impl Game {
    /// Turns research mode on (`--research`): the panel of the side. Call it after the minds and
    /// the affect model are set up, so that the panel reads their shape.
    pub fn enable_research(&mut self) {
        self.research = Some(crate::side::research::Research::new(self));
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn new(params: &Params) -> Self {
        Game::start(params, crate::journal::Journal::off())
    }

    /// A session that keeps its chronicle in `journal` from the first event on.
    pub fn start(params: &Params, journal: crate::journal::Journal) -> Self {
        Game::start_on(params, journal, sim::START_DAY)
    }

    /// `start` on another day of the calendar.
    pub(crate) fn start_on(params: &Params, journal: crate::journal::Journal, first: u64) -> Self {
        let world = generate(params);
        // The stranger arrives at the square.
        let mut start = Pos::new(world.map.size() / 2, world.map.size() / 2);
        if let Some(square) = world.places.iter().find(|p| p.kind == PlaceKind::Square) {
            start = square.entry;
        }
        'search: for ring in 0..world.map.size() {
            for y in -ring..=ring {
                for x in -ring..=ring {
                    let p = Pos::new(start.x + x, start.y + y);
                    // The outdoor rule of `standable`: no Game exists yet, and a door is entered by a push.
                    if x.abs().max(y.abs()) == ring && world.map.walkable(p) && world.map.get(p) != Tile::Door {
                        start = p;
                        break 'search;
                    }
                }
            }
        }
        let seed = params.seed;
        let pick = |what: u64, n: u32| draw_below(seed, stream::APPEARANCE, u64::MAX, what, 0, n) as u8;
        // A young man with short hair; the last two colours of hair are grey and white.
        let look = Look { skin: pick(0, 4), hair: pick(1, 6), hair_style: 0, cloth: pick(3, 8), build: 1 };
        let player = PersonId(world.people.len() as u32);
        let board = crate::board::Board::on_square(&world);
        let beasts = crate::wild::place(&world);
        let sim = Sim::starting(world, first);
        let mut soc = Society::from_world(sim.world(), player_persona(), sim.now());
        let mine = &mut soc.goods[player.index()];
        mine.coins = 40;
        mine.add(Item::Bread, 1);
        mine.add(Item::Hide, 2);
        // Light armour, worn from the first step.
        mine.add(Item::Jerkin, 1);
        mine.worn = Some(Item::Jerkin);
        soc.health[player.index()] = 80;
        let language = lingua::tongues::english_owned();
        let life = town::Life::with_language(&sim, &mut soc, language);
        let mut game = Game {
            soc,
            player,
            player_tension: PLAYER_REST,
            faded: sim.now(),
            offer: None,
            book: crate::book::Book::default(),
            known: crate::known::Known::default(),
            pointer: crate::pointer::Pointer::default(),
            screen: crate::screen::Screen::split(),
            conv: None,
            group_lines: Vec::new(),
            listening_group: None,
            marks: Vec::new(),
            hearing: Default::default(),
            log: Vec::new(),
            sim,
            floor: Floor::Out,
            x: 0,
            y: 0,
            within: None,
            climbed: false,
            facing: Facing::Down,
            walked: 0,
            look,
            age: 0,
            pace: 1,
            clock_owed: 0,
            speeds: crate::speeds::Speeds::default(),
            anim: 0,
            dev: false,
            dev_view: false,
            frame_us: None,
            overlay: false,
            hints_on: true,
            fold: false,
            zoom: 1,
            portraits: faces::Mode::default(),
            looks_on: crate::looks_on::LooksOn::default(),
            turned: crate::turned::Turned::default(),
            stage: None,
            bubbles: Vec::new(),
            voice: RuleVoice,
            held: [false; 4],
            running: false,
            swing_until: 0,
            struck: None,
            pushed: None,
            happenings: Vec::new(),
            board,
            reading: None,
            board_tab: 0,
            board_view: Default::default(),
            life,
            winter: None,
            beasts,
            carrying: None,
            ended: None,
            toast: None,
            strikes: 0,
            records: None,
            journal,
            observing: false,
            lines: crate::lines::Lines::new(),
            side: crate::side::ChatState::default(),
            focus: crate::focus::Focus::default(),
            teach: crate::hints::Teach::default(),
            diary: Vec::new(),
            say: crate::side::say::State::default(),
            research: None,
            audible: crate::audible::Audible::default(),
            hand: crate::side::Hand::default(),
            ground: Vec::new(),
            learned: Vec::new(),
            chain: None,
            took: Vec::new(),
            tracked: None,
            alt_marks: false,
            bubble_cache: Default::default(),
        };
        game.jot_run();
        // What the simulation reported as it began, such as the trouble, is
        // written before the first morning.
        game.prejot();
        game.morning();
        game.stand_on(start);
        game.observing = true;
        game
    }
}

mod query;
mod space;
pub(crate) use space::{facing_of, spot_of_tile, spot_on, step_of};
pub use space::Fix;
mod keys;
mod walking;
mod stepping;

impl town::Timeline for Game {
    fn simulation(&mut self) -> &mut sim::Sim { &mut self.sim }
    fn resolve(&mut self) { self.prejot(); }
    fn minute(&mut self) {
        self.fade();
        self.town_tick();
    }
    fn morning(&mut self) { Game::morning(self); }
    fn paused(&mut self) -> bool { self.winter_pause() }
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod combat_tests;
/// How a stranger takes a first move after a greeting, over the people of
/// ten demo towns. A report for tuning `talk`; one bound is checked.
#[cfg(test)]
mod organic_talk;

#[cfg(test)]
mod stranger;
