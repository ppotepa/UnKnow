//! The state of a play session: the simulation, the player, and what is being said.

use crate::claims;
use crate::converse::Conversation;

use genesis::generate;
use know::claim::Claim;
use kernel::rng::stream;
use kernel::{decay_toward, draw, draw_below, GameTime, Hash64, PersonId, PlaceId, Unit};
use overmind::{Persona, Society};
use platform::Key;
use sim::{Facing, Happening, ShockKind, Sim};
use voice::{Cue, Occasion, RuleVoice};
use world::items::{stock_for, Item};
use world::things::{Lot, Operation};
use world::{Evidence, Feeling, Look, Params, PlaceKind, Pos, Sheet, Skill, Temperament, Tension, Tile};
#[cfg(test)]
use know::fx::Belief;
#[cfg(test)]
use world::Gist;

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
    /// The door of the room the player is in, from inside.
    Exit,
    /// A thing of the street or the room that offers actions (a tree, a chest, a bed...), by its tile.
    Object(Pos),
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

/// A line floating over someone's head.
pub struct Bubble {
    pub who: PersonId,
    pub text: String,
    /// The frame at which it disappears.
    pub until: u64,
}

pub struct Game {
    pub sim: Sim,
    /// Tile size in pixels.
    pub tile: i32,
    /// The player's feet, in world pixels.
    pub x: i32,
    pub y: i32,
    pub facing: Facing,
    /// Frames spent walking without a stop; drives the walk animation.
    pub walked: u32,
    pub look: Look,
    /// Frames since the session began.
    pub age: u64,
    /// Game seconds per frame.
    pub pace: u32,
    /// The developer's rates (speeds.rs). Each is at today's value unless a developer key moved it.
    pub(crate) speeds: crate::speeds::Speeds,
    /// The counter the animation reads (figures, signs, the walk cycle). It moves with `age` at the
    /// default animation rate. Not part of the game's state.
    pub(crate) anim: u64,
    /// The shadow mask of the visible tiles, rebuilt only when the sun step, map or camera range changes.
    pub(crate) shade: crate::view::ShadeCache,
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
    /// The world's pixel scale: 1, 2 or 3, whole steps. Not part of the game's state.
    pub(crate) zoom: i32,
    /// Scratch pixels for integer zoom. Rendering state only.
    pub(crate) zoom_frame: Option<platform::Frame>,
    /// Where the camera stands against the player. Not part of the game's state.
    pub(crate) cam: crate::view::Cam,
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
    /// The room the player is in, and where they stood outside its door.
    pub room: Option<crate::room::Room>,
    pub outside: (i32, i32),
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
    /// What the player dropped, where it lies: the place (None outdoors), the tile and the item.
    /// In the hash once something lies there, so a game that dropped nothing hashes as before.
    pub(crate) ground: Vec<(Option<kernel::PlaceId>, Pos, Item)>,
    /// The places the player has learned of (seen from the street or entered), for the map page.
    /// In no hash.
    pub(crate) learned: Vec<kernel::PlaceId>,
    /// What the player did to objects that the world does not keep (`objects.rs`). In the hash once used.
    pub(crate) used: crate::objects::Used,
    /// The leader of the town, when `--leader` is on (packet 7G8); off by default.
    pub(crate) chain: Option<town::chain::Chain>,
    /// The leader's tasks the player took.
    pub(crate) took: Vec<crate::tasks::Took>,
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
    pub fn new(params: &Params, tile: i32) -> Self {
        Game::start(params, tile, crate::journal::Journal::off())
    }

    /// A session that keeps its chronicle in `journal` from the first event on.
    pub fn start(params: &Params, tile: i32, journal: crate::journal::Journal) -> Self {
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
        let look = Look { skin: pick(0, 4), hair: pick(1, 8), hair_style: pick(2, 2), cloth: pick(3, 8), build: 1 };
        let player = PersonId(world.people.len() as u32);
        let board = crate::board::Board::on_square(&world);
        let beasts = crate::wild::place(&world);
        let sim = Sim::new(world);
        let mut soc = Society::from_world(sim.world(), player_persona(), sim.now());
        let mine = &mut soc.goods[player.index()];
        mine.coins = 40;
        mine.add(Item::Bread, 1);
        mine.add(Item::Hide, 2);
        soc.health[player.index()] = 80;
        let language = lingua::english::port::English::without_settings();
        let life = town::Life::with_language(&sim, &mut soc, Box::new(language));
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
            tile,
            x: start.x * tile + tile / 2,
            y: start.y * tile + tile * 3 / 4,
            facing: Facing::Down,
            walked: 0,
            look,
            age: 0,
            pace: 1,
            speeds: crate::speeds::Speeds::default(),
            anim: 0,
            shade: Default::default(),
            dev: false,
            dev_view: false,
            frame_us: None,
            overlay: false,
            hints_on: true,
            fold: false,
            zoom: 1,
            zoom_frame: None,
            cam: Default::default(),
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
            room: None,
            outside: (0, 0),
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
            used: Default::default(),
            chain: None,
            took: Vec::new(),
        };
        game.jot_run();
        // What the simulation reported as it began, such as the trouble, is
        // written before the first morning.
        game.prejot();
        game.morning();
        game.sim.set_player(start);
        game.observing = true;
        game
    }

    /// The one rule for where a body stands: the tile of the centre line of its feet. The feet
    /// box is half a tile wide and a quarter tall and ends at `y`, so its centre is at
    /// `y - tile / 8`. The box never overlaps a solid tile, so this tile is never solid: after a
    /// bump the tile is the free one, on the near side.
    pub fn tile_at(&self, x: i32, y: i32) -> Pos {
        Pos::new(x.div_euclid(self.tile), (y - self.tile / 8).div_euclid(self.tile))
    }

    /// The tile the player stands on (`tile_at` their feet).
    pub fn player_tile(&self) -> Pos {
        self.tile_at(self.x, self.y)
    }

    /// True when feet may stand on a tile, outdoors or in the player's room. The one definition
    /// of collision and navigation: the player's walk, the pointer's planner and the probe's
    /// `goto` all ask it. A door tile outdoors is entered by a push, not stood on.
    pub fn standable(&self, p: Pos) -> bool {
        match &self.room {
            Some(r) => r.walkable(p),
            None => self.sim.world().map.walkable(p) && self.sim.world().map.get(p) != Tile::Door,
        }
    }

    /// The tile of the town the player is at: their own outdoors, the door's
    /// threshold while in a room.
    pub fn spot(&self) -> Pos {
        match self.room {
            Some(_) => self.tile_at(self.outside.0, self.outside.1),
            None => self.player_tile(),
        }
    }

    /// Turns the levels of cognitive detail on around the player (7S1): far residents take their
    /// turn less often; the focus follows the player's tile each step.
    pub fn enable_attention(&mut self) {
        self.life.set_attention(Some(self.spot()), town::attention::Config::DEFAULT);
    }

    /// Where a person's feet are, in world pixels, or in room pixels for one in the player's room.
    pub fn feet(&self, who: PersonId) -> (i32, i32) {
        if let Some(p) = self.seat(who) {
            return (p.x * self.tile + self.tile / 2, p.y * self.tile + self.tile * 3 / 4);
        }
        let body = &self.sim.bodies()[who.index()];
        (body.x * self.tile / 256, body.y * self.tile / 256 + self.tile / 4)
    }

    pub fn tile_of(&self, who: PersonId) -> Pos {
        if let Some(p) = self.seat(who) {
            return p;
        }
        let body = &self.sim.bodies()[who.index()];
        Pos::new(body.x.div_euclid(256), body.y.div_euclid(256))
    }

    /// The nearest thing in reach the player can act on: the notice board when
    /// standing at it, a person, a beast, then a stall or the store door with
    /// its keeper present.
    pub fn target(&self) -> Option<Target> {
        let here = self.player_tile();
        if let Some(room) = &self.room {
            if here == room.door_tile() {
                return Some(Target::Exit);
            }
            return self.nearest().map(Target::Person);
        }
        // The board or a door first when the player stands at it: people crowd the square.
        let door = self.sim.world().places.iter().find(|p| p.indoor && p.entry.steps_to(here) <= 1);
        let front = |p: &world::Place| Pos::new(p.entry.x, p.entry.y + 1);
        let store = |id: PlaceId| if self.sim.world().place(id).kind == PlaceKind::Store { Target::Store(id) } else { Target::Door(id) };
        if let Some(p) = door.filter(|p| front(p) == here) {
            return Some(store(p.id));
        }
        if self.board.at.steps_to(here) <= 1 {
            return Some(Target::Board);
        }
        if let Some(p) = self.nearest() {
            return Some(Target::Person(p));
        }
        if let Some(i) = self.beast_in_reach() {
            return Some(Target::Beast(i));
        }
        let map = &self.sim.world().map;
        for dy in -1..=1 {
            for dx in -1..=1 {
                let at = Pos::new(here.x + dx, here.y + dy);
                if map.get(at) == Tile::Stall && self.keeper(Target::Stall(at)).is_some() {
                    return Some(Target::Stall(at));
                }
            }
        }
        door.map(|p| store(p.id))
    }

    /// True for a person whose trade has goods to sell.
    pub fn is_keeper(&self, who: PersonId) -> bool {
        !stock_for(&self.soc.trades[who.index()]).is_empty()
    }

    /// Who trades for a target: the person, the keeper standing by the stall,
    /// or the store's keeper inside it or at its door.
    pub fn keeper(&self, target: Target) -> Option<PersonId> {
        let (spot, place) = match target {
            Target::Person(p) => return Some(p).filter(|&p| self.is_keeper(p)),
            Target::Board | Target::Beast(_) | Target::Door(_) | Target::Exit | Target::Object(_) => return None,
            Target::Stall(at) => (at, None),
            Target::Store(id) => (self.sim.world().place(id).entry, Some(id)),
        };
        (0..self.sim.bodies().len() as u32).map(PersonId).filter(|&p| self.is_keeper(p)).find(|&p| {
            let body = &self.sim.bodies()[p.index()];
            let by = body.inside.is_none() && self.tile_of(p).steps_to(spot) <= 2;
            by || (place.is_some() && body.inside == place)
        })
    }

    /// Organic normal play: the living world is on, speech is organic and the winter demo is not
    /// running. There T opens the typed line and no person offers the menu talk.
    pub(crate) fn typed_talk(&self) -> bool {
        self.say.on && self.winter.is_none() && self.life.speech_mode() == town::organic::SpeechMode::Organic
    }

    /// What a target offers: a person talks (by the menu, outside organic normal play), and a
    /// keeper trades too.
    pub fn offers(&self, target: Target) -> Vec<Offer> {
        let meat = self.soc.goods[self.player.index()].count(Item::Meat) > 0;
        let mut list = match target {
            Target::Person(p) => {
                let mut v = Vec::new();
                if !self.typed_talk() {
                    v.push(Offer::Talk);
                }
                if self.is_keeper(p) {
                    v.push(Offer::Trade);
                }
                v
            }
            Target::Board => vec![Offer::Read],
            Target::Beast(_) => vec![Offer::Strike],
            Target::Exit => vec![Offer::Leave],
            Target::Object(_) => crate::objects::offers(self, target),
            Target::Door(id) if self.sim.world().place(id).kind == PlaceKind::Home && !self.invited(id) => [vec![Offer::Intrude], crate::objects::offers(self, target)].concat(),
            Target::Door(_) => [vec![Offer::Enter], crate::objects::offers(self, target)].concat(),
            Target::Stall(_) => vec![Offer::Trade],
            Target::Store(_) if self.keeper(target).is_some() => vec![Offer::Enter, Offer::Trade],
            Target::Store(_) => vec![Offer::Enter],
        };
        if meat {
            self.meat_offers(target, &mut list);
        }
        if let Target::Person(p) = target {
            let loaf = Operation::Give(Lot::Count(Item::Bread, 1), p);
            if self.soc.goods[self.player.index()].count(Item::Bread) > 0 && self.allowed(&loaf, &[self.stand_of(p)]).is_ok() {
                list.push(Offer::GiveBread);
            }
        }
        if self.group_conversation_here().is_some() {
            list.push(Offer::Listen);
        }
        list
    }

    /// Adds what meat can be done with, and only what the check allows: a cut for a person
    /// within reach of the player, and everything for the common stores, at the store's door
    /// or inside it with its keeper. A door of another place is no taker.
    fn meat_offers(&self, target: Target, list: &mut Vec<Offer>) {
        let meat = self.soc.goods[self.player.index()].count(Item::Meat);
        let stores = |place| self.allowed(&Operation::Store(Lot::Count(Item::Meat, meat), place), &[]).is_ok();
        match target {
            Target::Person(p) => {
                let taker = [self.stand_of(p)];
                if self.allowed(&Operation::Give(Lot::Count(Item::Meat, 1), p), &taker).is_ok() {
                    list.push(Offer::Give);
                }
                if let Some(room) = self.room_place().filter(|_| self.keeps_store(p)) {
                    if stores(room) {
                        list.push(Offer::Stores);
                    }
                }
            }
            Target::Store(id) if self.keeper(target).is_some() && stores(id) => list.push(Offer::Stores),
            _ => {}
        }
    }

    /// True when the person works at the store the player is inside.
    fn keeps_store(&self, who: PersonId) -> bool {
        let world = self.sim.world();
        self.room_place().is_some_and(|room| world.place(room).kind == PlaceKind::Store && world.person(who).work == room)
    }

    /// The person where the player is nearest to them, within reach of a word.
    pub fn nearest(&self) -> Option<PersonId> {
        let reach = self.tile * 2;
        let mut best: Option<(i32, PersonId)> = None;
        for i in 0..self.player.0 {
            let who = PersonId(i);
            if !self.with_player(who) {
                continue;
            }
            let (px, py) = self.feet(who);
            let far = (px - self.x).abs().max((py - self.y).abs());
            if far <= reach && best.is_none_or(|(d, _)| far < d) {
                best = Some((far, who));
            }
        }
        best.map(|(_, who)| who)
    }

    pub fn key(&mut self, key: Key, down: bool) {
        if down {
            self.side.skip();
            self.stop_walk();
        }
        let event = if down { self.key_begin(key) } else { None };
        if event.is_some() && matches!(key.plain(), Key::Up | Key::Down | Key::Left | Key::Right) {
            self.pushed = event;
        }
        self.key_inner(key, down);
        // A talk that opened or closed moves the keys to or from the composer (side/composer.rs).
        crate::side::composer::sync(self);
        self.journal.close(event);
    }

    fn key_inner(&mut self, key: Key, down: bool) {
        // PageUp and PageDown turn the chat stream by a page while the side has the keys; they
        // never walk and are never typed, so they are taken before the typed line sees them.
        if matches!(key, Key::PageUp | Key::PageDown) {
            if down {
                crate::side::chat_page(self, key == Key::PageDown);
            }
            return;
        }
        // While the free line has the keys, they are its own (side/say.rs).
        if crate::side::say::key(self, key, down) {
            return;
        }
        // While a talk is in the side, Tab and the chat's keys are the side's; the rest go to the talk.
        if crate::side::composer::key(self, key, down) {
            return;
        }
        if key == Key::Hints {
            if down {
                self.hints_on = !self.hints_on;
            }
            return;
        }
        if key == Key::Fold {
            if down {
                self.fold = !self.fold;
            }
            return;
        }
        if !self.busy() {
            return self.key_side(key, down);
        }
        // A list of offers, a talk, a window or the register has the keys: the arrows (and
        // W, A, S, D) move its cursor, E or Enter chooses, Esc goes back.
        // The board takes J and T too: note and accept.
        if down && (self.reading.is_some() || !matches!(key, Key::Talk | Key::Page(_))) {
            self.press(key.plain());
        }
    }

    /// T in organic normal play opens the typed line, addressed to the nearest person in reach.
    fn type_to_nearest(&mut self) {
        match self.nearest() {
            Some(who) => self.open_line_to(who),
            None => self.open_line(),
        }
    }

    /// T opens a talk with the nearest person (the menu talk: old speech and the winter demo).
    fn talk_to_nearest(&mut self) {
        if let Some(who) = self.nearest() {
            self.held = [false; 4];
            self.walked = 0;
            self.bubbles.retain(|b| b.who != who);
            self.begin_talk(who);
        }
    }

    /// True when the side is not on show: folded away by V, in `Side` for good, in the other
    /// layouts until a talk needs it.
    pub(crate) fn side_hidden(&self) -> bool {
        self.fold && !(self.screen.layout != crate::screen::Layout::Side && self.conv.is_some())
    }

    /// A key while nothing is open over the world: W, A, S, D walk, the arrows move the
    /// side's cursor and the book lives in the side (`focus.rs`).
    fn key_side(&mut self, key: Key, down: bool) {
        use crate::focus::{Holder, Outcome};
        if let Some(slot) = crate::focus::walk_slot(key) {
            if !down {
                self.held[slot] = false;
            } else if let Outcome::Walk(slot) = self.focus.press(key, self.conv.is_some()) {
                self.held[slot] = true;
            }
            return;
        }
        if !down {
            return;
        }
        match key {
            // In organic normal play T opens the box to type in, addressed to the nearest person.
            // Old speech and the winter demo keep the menu talk with the nearest person.
            Key::Talk if self.typed_talk() => return self.type_to_nearest(),
            Key::Talk => return self.talk_to_nearest(),
            // In the demo, Tab opens the winter register as it always has.
            Key::Menu if self.winter.is_some() => return self.press(key),
            _ => {}
        }
        match self.focus.press(key, self.conv.is_some()) {
            Outcome::Pass => self.press(key.plain()),
            Outcome::Page(n) => {
                self.fold = false;
                crate::side::open_page(self, n)
            }
            Outcome::Cursor(Holder::Book, k) => crate::side::book_cursor(self, k),
            Outcome::Cursor(Holder::Chat, k) => crate::side::chat_cursor(self, k),
            Outcome::Confirm(Holder::Book) => crate::side::book_confirm(self),
            Outcome::Confirm(Holder::Chat) => crate::side::chat_confirm(self),
            _ => {}
        }
    }

    /// The book's section for a page key: 0 self, 1 things, 2 people, 3 requests, 4 journal, 5 gear, 6 map.
    pub(crate) fn page_section(page: u8) -> usize {
        match page {
            0 => 1,
            1 => 0,
            2 => 4,
            3 => 2,
            4 => 3,
            5 => 5,
            _ => 6,
        }
    }

    /// True while a list of offers, a talk, the register or the board is open.
    pub fn busy(&self) -> bool {
        self.winter_cursor().is_some() || self.offer.is_some() || self.conv.is_some() || self.reading.is_some()
    }

    pub(crate) fn press(&mut self, key: Key) {
        if self.winter_cursor().is_some() {
            self.winter_key(key);
            return;
        }
        if self.reading.is_some() {
            self.board_key(key);
            return;
        }
        if self.conv.is_some() {
            self.talk_key(key);
            return;
        }
        if self.offer.is_some() {
            self.offer_key(key);
            return;
        }
        match key {
            // In the demo, Tab opens the winter register again.
            Key::Menu => {
                if let Some(w) = &mut self.winter {
                    self.held = [false; 4];
                    self.walked = 0;
                    w.cursor = Some(0);
                }
            }
            Key::Confirm => {
                // A pile of what was dropped, underfoot or in front, is picked up.
                if self.pick_up_near() {
                    return;
                }
                // Acting on a table, counter or shelf with nobody and nothing else in reach; an object at hand
                // (a tree, a bed, a table, a chest) opens the list of what it offers.
                if self.target().is_none() {
                    let had = self.toast.is_some();
                    let said = self.act_facing();
                    // A table is looked at by the first E (the line says what lies on it), listed by the next.
                    if said && !had {
                        return;
                    }
                    if let Some(goal) = crate::objects::in_reach(self) {
                        if let Some(t) = self.target_of(goal) {
                            self.held = [false; 4];
                            self.walked = 0;
                            self.offer = Some(OfferMenu { target: t, cursor: 0 });
                            return;
                        }
                    }
                    if said {
                        return;
                    }
                }
                if let Some(target) = self.target() {
                    self.held = [false; 4];
                    self.walked = 0;
                    // A person with nothing to offer (organic normal play, no meat) has no list.
                    if !self.offers(target).is_empty() {
                        self.offer = Some(OfferMenu { target, cursor: 0 });
                    }
                }
            }
            // The town overlay (F2) is a developer's tool: without `--dev` the key does nothing.
            Key::Dev2 => {
                if self.dev {
                    self.overlay = !self.overlay;
                }
            }
            Key::Dev3 => {
                self.journal.awaits("shock", self.journal.cause());
                self.sim.shock(ShockKind::Fright, self.spot(), Unit::from_percent(80));
            }
            Key::Dev4 => self.pace = if self.pace == 1 { 60 } else { 1 },
            _ => {}
        }
    }

    /// A key while the offer menu is open.
    fn offer_key(&mut self, key: Key) {
        let Some(target) = self.offer.as_ref().map(|m| m.target) else { return };
        let offers = self.offers(target);
        let Some(menu) = self.offer.as_mut() else { return };
        match key {
            Key::Up => menu.cursor = (menu.cursor + offers.len() - 1) % offers.len(),
            Key::Down => menu.cursor = (menu.cursor + 1) % offers.len(),
            Key::Cancel => self.offer = None,
            Key::Confirm => {
                let (target, offer) = (menu.target, offers[menu.cursor]);
                self.offer = None;
                match (target, offer) {
                    (Target::Person(who), Offer::Talk) => {
                        self.bubbles.retain(|b| b.who != who);
                        self.begin_talk(who);
                    }
                    (_, Offer::Listen) => {
                        if let Some((id, _)) = self.group_conversation_here() {
                            self.begin_group_conversation(id);
                        }
                    }
                    (_, Offer::Trade) => {
                        if let Some(who) = self.keeper(target) {
                            self.bubbles.retain(|b| b.who != who);
                            self.begin_trade(who);
                        }
                    }
                    (Target::Person(who), Offer::Give) => {
                        self.give_meat(who);
                    }
                    (Target::Person(who), Offer::GiveBread) => {
                        self.give_bread(who);
                    }
                    (Target::Store(id), Offer::Stores) => {
                        self.store_meat(id);
                    }
                    (Target::Person(_), Offer::Stores) => {
                        if let Some(id) = self.room_place() {
                            self.store_meat(id);
                        }
                    }
                    (_, Offer::Read) => self.reading = Some(0),
                    (Target::Store(id) | Target::Door(id), Offer::Enter | Offer::Intrude) => self.enter(id),
                    (_, Offer::Leave) => self.leave(),
                    (t, Offer::Use(a)) => {
                        crate::objects::perform_offer(self, t, a);
                    }
                    (Target::Beast(i), Offer::Strike) => self.strike(i),
                    _ => {}
                }
            }
            _ => {}
        }
    }

    /// The player sees something happen `steps` away and remembers it; `event`
    /// is what they saw, for the chronicle. As for anyone, what is seen from
    /// beyond the reach of the player's senses is taken in with less detail.
    pub(crate) fn witness_claim(&mut self, claim: &Claim, steps: u32, event: Option<kernel::EventId>) {
        let now = self.sim.now();
        let senses = self.soc.people[self.player.index()].sheet.attribute(world::Attribute::Senses);
        let dark = !(6..21).contains(&now.hour());
        let reach = know::reach(senses, dark, false);
        let seed = self.sim.world().params.seed;
        let draw = know::Draw { seed, who: self.player, salt: now.0 };
        // What is taken in is the frame `muffled` lowers, wrapped once: the mind's rule is over the view.
        let took = self.soc.minds.muffled_claim(claim, steps.saturating_sub(reach), senses, draw, now.day() as u32);
        if !self.soc.minds.has_seen_claim(self.player, &took) {
            let belief = claims::learned(&took, 90, Evidence::Witnessed, 0, now);
            self.soc.minds.absorb_held(self.player, belief);
            let seen = overmind::spell_claim(&took, &self.mind_names());
            self.note_line_claim(crate::lines::Thread::Here, crate::lines::Source::Saw, None, seen, Some(&took));
            self.jot_learnt_claim(self.player, &took, "saw", &[event]);
        }
    }

    /// The frame form of `witness_claim`, for tests: the frame is taken as its claim.
    #[cfg(test)]
    pub(crate) fn witness(&mut self, claim: Gist, steps: u32, event: Option<kernel::EventId>) {
        self.witness_claim(&overmind::claim_of(&claim), steps, event);
    }

    /// What the player takes from a happening near them; `event` is the happening's own.
    fn learn_from(&mut self, h: Happening, event: Option<kernel::EventId>) {
        let here = self.player_tile();
        match h {
            Happening::Attacked { who, beast, at, .. } if self.room.is_none() && at.steps_to(here) <= SIGHT => {
                let claim = claims::attacked(&self.sim, beast, who, at, self.sim.now().day() as u32);
                self.witness_claim(&claim, at.steps_to(here), event);
            }
            Happening::Talk { a, b, heated } if self.with_player(a) && self.tile_of(a).steps_to(here) <= SIGHT => {
                let feeling = if heated { Feeling::Contempt } else { Feeling::Liking };
                let steps = self.tile_of(a).steps_to(here);
                self.witness_claim(&claims::felt(a, feeling, b), steps, event);
            }
            Happening::Incident { kind, at } if self.room.is_none() && at.steps_to(here) <= SIGHT => {
                let place = crate::board::nearest_place(self.sim.world(), at, None);
                let what = self.incident_code(kind, place);
                let claim = claims::incident_seen(what, place, self.sim.now().day() as u32);
                self.witness_claim(&claim, at.steps_to(here), event);
            }
            _ => {}
        }
    }

    /// Words a moment for one person through the voice.
    fn line(&mut self, who: PersonId, other: Option<PersonId>, occasion: Occasion) -> (String, bool) {
        let world = self.sim.world();
        let now = self.sim.now();
        let cue = Cue {
            speaker: world.person(who),
            tension: self.sim.tension(who),
            activity: self.sim.bodies()[who.index()].activity,
            occasion,
            hour: now.hour(),
            mood: self.sim.mood(),
            town: &world.name,
            other: other.map(|o| world.person(o)),
            salt: draw(world.params.seed, stream::VOICE, who.index() as u64, self.age, now.0),
        };
        self.voice.line_named(&cue)
    }

    pub(crate) fn blocked(&self, x: i32, y: i32) -> bool {
        // The player's feet are a box half a tile wide and a quarter tall.
        let half = self.tile / 4;
        let top = y - self.tile / 4;
        [(x - half, top), (x + half - 1, top), (x - half, y - 1), (x + half - 1, y - 1)].iter().any(|&(px, py)| !self.standable(Pos::new(px.div_euclid(self.tile), py.div_euclid(self.tile))))
    }

    /// Pixels the player walks in one frame. Running doubles it, and the player's rate (speeds.rs)
    /// multiplies it. Fast time (F4, `pace`) does not: it speeds the world, not the walk.
    pub fn walk_speed(&self) -> i32 {
        let base = (self.tile / 16).max(1);
        base * if self.running { 2 } else { 1 } * self.speeds.of(crate::speeds::Rate::Player) as i32
    }

    /// The player starts or stops running, as the run key goes down or up.
    pub fn set_running(&mut self, on: bool) {
        if self.running != on {
            self.running = on;
            self.jot_run_key(on);
        }
    }

    /// The place whose door the player is pushing against, going up with the
    /// feet box just under it.
    fn door_ahead(&self) -> Option<PlaceId> {
        let (x, y) = (self.x, self.y - self.tile / 4 - 1);
        let at = Pos::new(x.div_euclid(self.tile), y.div_euclid(self.tile));
        self.sim.world().places.iter().find(|p| p.indoor && p.entry == at).map(|p| p.id)
    }

    /// Walking into a door: an open public place is entered; a home or a shut
    /// place stops the player in front of it.
    fn push_door(&mut self, place: PlaceId) {
        if !self.public_open(place) {
            if self.toast.is_none() {
                let words = match self.shut_words(place) {
                    Some(shut) => Some(shut),
                    None if self.sim.world().place(place).kind == PlaceKind::Home && self.invited(place) => Some("This is a home. E goes in.".to_string()),
                    None if self.sim.world().place(place).kind == PlaceKind::Home => Some("This is a home. E knocks, or goes in uninvited.".to_string()),
                    None => None,
                };
                if let Some(words) = words {
                    self.say_toast(words);
                }
            }
            return;
        }
        self.held = [false; 4];
        self.walked = 0;
        let cause = self.pushed;
        self.journal.open(cause);
        self.enter(place);
        self.journal.close(cause);
    }

    fn walk(&mut self) {
        let dx = self.held[3] as i32 - self.held[2] as i32;
        let dy = self.held[1] as i32 - self.held[0] as i32;
        if dx == 0 && dy == 0 {
            self.walked = 0;
            return;
        }
        self.facing = if dy > 0 {
            Facing::Down
        } else if dy < 0 {
            Facing::Up
        } else if dx < 0 {
            Facing::Left
        } else {
            Facing::Right
        };
        // A pixel at a time, the axes apart, so the player slides along obstacles.
        let (mut moved, mut door) = (false, None);
        for _ in 0..self.walk_speed() {
            if dx != 0 && !self.blocked(self.x + dx, self.y) {
                self.x += dx;
                moved = true;
            }
            if dy != 0 && !self.blocked(self.x, self.y + dy) {
                self.y += dy;
                moved = true;
            } else if dy < 0 && self.room.is_none() {
                door = door.or(self.door_ahead());
            }
        }
        self.walked = if moved { self.walked + 1 } else { 0 };
        if let Some(place) = door {
            self.push_door(place);
        }
    }

    fn hears(&self, who: PersonId) -> bool {
        self.with_player(who) && self.tile_of(who).steps_to(self.player_tile()) <= EARSHOT
    }

    /// True when a bubble over `who` would be heard and would not cover another.
    fn room_to_speak(&self, who: PersonId) -> bool {
        // Bubbles of people standing together would cover each other, so one speaks at a time.
        let at = self.tile_of(who);
        let crowded = self.bubbles.iter().any(|b| b.who == who || self.tile_of(b.who).steps_to(at) < 6);
        self.hears(who) && self.bubbles.len() < 4 && !crowded && !self.talking_near(who)
    }

    /// In organic speech a resident's line exists only as an emission of `Chat`: the template
    /// voice, the legacy chat and the passing remarks are silent (their motive arrives in O03).
    fn legacy_voice_off(&self) -> bool {
        self.life.speech_mode() == town::organic::SpeechMode::Organic
    }

    fn say(&mut self, who: PersonId, other: Option<PersonId>, occasion: Occasion) {
        if self.legacy_voice_off() { return; }
        if self.hears(who) {
            let (text, named) = self.line(who, other, occasion);
            self.say_line(who, text, other.filter(|_| named));
        }
    }

    /// The limit on drawn bubbles cannot hide an audible name from memory.
    /// A person answers a gift in the player's hands: the words are written in the chat and
    /// float over their head, whatever the speech mode. Nothing in any rule reads them.
    pub(crate) fn thank(&mut self, who: PersonId, text: &str) {
        let line = self.line_at(self.sim.now(), crate::lines::Thread::Here, crate::lines::Source::Heard, Some(who), text.to_string(), None);
        self.lines.push(line);
        self.bubbles.retain(|b| b.who != who);
        self.bubbles.push(Bubble { who, text: text.to_string(), until: self.age + BUBBLE_FRAMES });
    }

    fn say_line(&mut self, who: PersonId, text: String, named: Option<PersonId>) {
        if self.legacy_voice_off() || !self.hears(who) { return; }
        if let Some(person) = named {
            self.hear_name(person, crate::known::How::Overheard, false);
        }
        self.note_line_claim(crate::lines::Thread::Here, crate::lines::Source::Heard, Some(who), text.clone(), None);
        if self.room_to_speak(who) {
            self.bubbles.push(Bubble { who, text, until: self.age + BUBBLE_FRAMES });
        }
    }

    /// Two people talk calmly. The one who stands lower speaks first, and greets
    /// one who stands well above them by name; news from a heeded teller is
    /// repeated aloud by the listener, naming the teller.
    fn chat_claim(&mut self, a: PersonId, b: PersonId, told: Option<&Claim>) {
        if self.legacy_voice_off() { return; }
        // A telling in view has its own bubble.
        if self.talked_now(a, b) {
            return;
        }
        let (sa, sb) = (self.soc.standing_of(a), self.soc.standing_of(b));
        let (low, high) = if sb < sa { (b, a) } else { (a, b) };
        if let Some(claim) = told.filter(|_| sa >= crate::board::HIGH) {
            let words = self.repeat_claim(b, a, claim);
            return self.say_line(b, words, Some(a));
        }
        if sa.abs_diff(sb) >= 25 {
            let seed = draw(self.sim.world().params.seed, stream::VOICE, low.0 as u64, high.0 as u64, self.sim.now().0);
            let words = phrase::greet_up(&self.names().short(high), seed);
            return self.say_line(low, words, Some(high));
        }
        self.say(low, Some(high), Occasion::Chat);
    }

    /// `who` passes on a claim they were told by `teller`, naming them.
    fn repeat_claim(&self, who: PersonId, teller: PersonId, claim: &Claim) -> String {
        let sheet = self.soc.people[who.index()].sheet;
        let frame = phrase::Utterance { act: talk::Act::Tell, tone: talk::Tone::Plain, claim: None, evidence: Some(Evidence::Told), source: Some(teller), confidence: Unit::from_percent(80), about: None }.with_claim(claim);
        let sp = phrase::Speaker { id: who, wits: sheet.attribute(world::Attribute::Wits), warmth: sheet.attribute(world::Attribute::Warmth), tension: self.sim.tension(who) };
        let seed = draw(self.sim.world().params.seed, stream::VOICE, who.0 as u64, 0x5245_5045, self.sim.now().0);
        phrase::say(&frame, &sp, PersonId(u32::MAX), self.sim.now().day() as u32, &self.names(), seed)
    }

    /// Advances the session by one frame.
    pub fn step(&mut self) {
        self.side.tick(&self.lines);
        self.step_world();
        self.follow();
    }

    fn step_world(&mut self) {
        if self.winter_finished() { return; }
        self.age += 1;
        if self.age.is_multiple_of(u64::from(self.speeds.of(crate::speeds::Rate::Animation))) {
            self.anim += 1;
        }
        self.refresh_known();
        crate::side::learn_places(self);
        crate::hints::check(self);
        // A talk that ended, or that the bell cut short, lets the person addressed go.
        self.keep_talk();
        // The world waits while the player chooses or looks at their things. While a talk
        // is open it goes on at the talk's pace and the player stands (packet LIVE).
        let talking = self.busy();
        if talking {
            if !self.talk_due() {
                return;
            }
        } else {
            self.follow_route();
            let before = self.player_tile();
            self.walk();
            if self.player_tile() != before && self.room.is_none() {
                self.sim.set_player(self.player_tile());
            }
        }
        // The developer's simulation rate: at zero the world stands still; the player and the frame do not.
        let rate = self.speeds.of(crate::speeds::Rate::Simulation);
        if rate == 0 {
            self.settle_frame();
            return;
        }
        self.keep_group_reach();
        self.hear_step();
        self.life.move_focus(self.spot());
        let seconds = (if talking { 1 } else { self.pace }) * rate;
        if !town::advance(self, seconds) { return; }
        if talking {
            self.watch_talk();
        }
        crate::room::roam(self);
        self.keep_group_reach();
        self.carry_home();
        self.hear_step();
        self.neighbour_approach();
        crate::side::say::pulse(self);

        if self.age.is_multiple_of(PASSING_EVERY) && !self.legacy_voice_off() {
            let near: Vec<PersonId> = (0..self.sim.bodies().len() as u32)
                .map(PersonId)
                .filter(|&who| self.hears(who))
                .collect();
            if !near.is_empty() {
                let seed = self.sim.world().params.seed;
                let pick = draw_below(seed, stream::VOICE, self.age, 0, self.sim.now().0, near.len() as u32);
                self.say(near[pick as usize], None, Occasion::Passing);
            }
        }
        self.settle_frame();
    }

    /// What ends a frame whatever the world did: bubbles, marks and the toast run out by the frame count.
    fn settle_frame(&mut self) {
        let age = self.age;
        self.bubbles.retain(|b| b.until > age);
        self.marks.retain(|m| m.1 > age);
        if self.toast.as_ref().is_some_and(|t| t.1 <= age) {
            self.toast = None;
        }
    }

    /// Advance the town without letting an absent or unconscious player observe it.
    pub(crate) fn catch_up_town(&mut self, seconds: u32) -> bool {
        self.observing = false;
        self.sim.clear_player();
        let finished = town::advance(self, seconds);
        self.sim.set_player(self.spot());
        self.observing = true;
        finished
    }

    /// Resolve pending events before any later change of context.
    pub(crate) fn prejot(&mut self) {
        let mut happenings = std::mem::take(&mut self.happenings);
        self.sim.drain_timed(&mut happenings);
        for timed in happenings.drain(..) {
            let event = self.jot_happening(&timed);
            if self.observing {
                self.learn_from(timed.what, event);
            }
            let told = self.town_step(&timed, event);
            if !self.observing {
                continue;
            }
            match timed.what {
                Happening::Talk { a, b, heated: true } => self.say(a, Some(b), Occasion::Quarrel),
                Happening::Talk { a, b, heated: false } => match told {
                    Some((speaker, claim)) => self.chat_claim(speaker, if speaker == a { b } else { a }, Some(&claim)),
                    None => self.chat_claim(a, b, None),
                },
                Happening::Startle { who } => self.say(who, None, Occasion::Startled),
                Happening::News { from, to, .. } => self.say(from, Some(to), Occasion::Rumour),
                _ => {}
            }
        }
        self.happenings = happenings;
    }

    /// The player's tension settles toward rest with time, a game minute at a time,
    /// by half in an hour.
    fn fade(&mut self) {
        let now = self.sim.now();
        let passed = now.since(self.faded);
        if passed < GameTime::MINUTE {
            return;
        }
        let t = &mut self.player_tension;
        let half = GameTime::HOUR;
        t.anxiety = decay_toward(t.anxiety, PLAYER_REST.anxiety, passed, half);
        t.irritability = decay_toward(t.irritability, PLAYER_REST.irritability, passed, half);
        t.suspicion = decay_toward(t.suspicion, PLAYER_REST.suspicion, passed, half);
        self.faded = now;
    }

    /// A hash of the session's state.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn hash(&self) -> u64 {
        let mut h = Hash64::new();
        h.bytes(b"session-v3").u64(town::domain_hash(&self.sim, &self.soc, &self.life, &self.board)).i32(self.x).i32(self.y).u64(self.age);
        h.u32(self.pace).i32(self.tile).u8(self.facing as u8).u8(self.running as u8).u64(self.faded.0);
        self.used.hash_into(&mut h);
        for key in self.held { h.u8(key as u8); }
        // The word before the board's cursor held the old full-screen book's cursor (shut:
        // u64::MAX) and the last word its scroll (0). Both stay as constants, so that the
        // digests of the baseline are unchanged.
        h.u64(u64::MAX).u64(self.reading.map_or(u64::MAX, |v| v as u64));
        h.u64(self.board_tab as u64).u64(self.book.section as u64).u64(0);
        for (place, at, item) in &self.ground {
            h.u32(place.map_or(u32::MAX, |p| p.0)).i32(at.x).i32(at.y).u8(*item as u8);
        }
        h.u8(self.offer.is_some() as u8);
        if let Some(menu) = &self.offer {
            h.u64(menu.cursor as u64);
            match menu.target {
                Target::Person(p) => h.u8(0).u32(p.0),
                Target::Stall(p) => h.u8(1).i32(p.x).i32(p.y),
                Target::Store(p) => h.u8(2).u32(p.0),
                Target::Board => h.u8(3),
                Target::Beast(k) => h.u8(4).u64(k as u64),
                Target::Door(p) => h.u8(5).u32(p.0),
                Target::Exit => h.u8(6),
                Target::Object(p) => h.u8(7).i32(p.x).i32(p.y),
            };
        }
        let t = self.player_tension;
        h.u16(t.anxiety.0).u16(t.irritability.0).u16(t.suspicion.0);
        h.u8(self.conv.is_some() as u8);
        if let Some(c) = &self.conv {
            h.u32(c.who.0).u8(c.stage as u8).u64(c.cursor as u64).u64(c.group as u64);
            h.u8(c.act as u8).u8(c.trade as u8).u8(c.town as u8).u32(c.request.unwrap_or(u32::MAX));
            h.u32(c.group_id.unwrap_or(u32::MAX))
                .u32(c.group_target.map_or(u32::MAX, |p| p.0))
                .u8(c.group_claim.is_some() as u8);
            if let Some(claim) = &c.group_claim { claim.hash_into(&mut h); }
            h.u8(c.reply.map_or(u8::MAX, |a| a as u8)).u8(c.topic.is_some() as u8);
            if let Some(f) = &c.topic { f.hash_into(&mut h); }
            c.talk.hash_into(&mut h);
            h.u8(c.deal.is_some() as u8);
            if let Some(d) = c.deal {
                h.u32(d.seller.0).u32(d.buyer.0).u8(d.item as u8).u32(d.count as u32).u32(d.coins);
            }
            h.bytes(c.line.as_bytes()).bytes(c.said.as_bytes());
        }
        h.u32(self.listening_group.unwrap_or(u32::MAX)).u32(self.group_lines.len() as u32);
        for line in &self.group_lines {
            h.u32(line.id).u32(line.from.0).u32(line.to.0).u8(line.private as u8)
                .bytes(line.text.as_bytes());
            line.claim.hash_into(&mut h);
        }
        for b in &self.bubbles {
            h.u32(b.who.index() as u32).u64(b.until).bytes(b.text.as_bytes());
        }
        for n in &self.board.notes {
            h.bytes(n.text.as_bytes()).u8(n.read as u8);
        }
        for b in &self.beasts {
            h.i32(b.at.x).i32(b.at.y).u8(b.alive as u8);
        }
        h.u32(self.strikes).u32(self.ended.unwrap_or(u32::MAX)).u8(self.carrying.is_some() as u8);
        h.u32(self.room_place().map_or(u32::MAX, |p| p.0));
        if let Some((deed, until)) = &self.carrying {
            claims::of_deed(&deed).hash_into(&mut h);
            h.i32(deed.at.x).i32(deed.at.y).u64(until.0);
        }
        h.i32(self.outside.0).i32(self.outside.1);
        if let Some(room) = &self.room {
            for pos in &room.spots { h.i32(pos.x).i32(pos.y); }
        }
        self.known.hash_into(&mut h);
        h.u64(self.board.size as u64);
        h.u64(self.sim.pending_hash());
        self.pointer.hash_into(&mut h);
        self.hearing.hash_into(&mut h);
        if let Some(w) = &self.winter { w.hash_into(&mut h); }
        h.finish()
    }
}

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
mod tests {
    use know::fx::GistForms;
    use super::*;

    /// Plays a fixed script: walk around, speed time up, frighten the square, talk.
    fn play(seed: u64) -> Game {
        let mut g = Game::new(&Params { seed, ..Params::default() }, 32);
        let script = [
            (Key::WalkRight, 90),
            (Key::WalkDown, 60),
            (Key::Dev4, 400),
            (Key::Dev3, 200),
            (Key::WalkLeft, 120),
            (Key::Confirm, 30),
            (Key::Cancel, 30),
            (Key::WalkUp, 90),
        ];
        for (key, frames) in script {
            g.key(key, true);
            for _ in 0..frames {
                g.step();
            }
            g.key(key, false);
        }
        g
    }

    fn hold_for(g: &mut Game, key: Key, frames: u32) {
        g.key(key, true);
        for _ in 0..frames {
            g.step();
        }
        g.key(key, false);
    }

    #[test]
    fn w_a_s_d_walk_and_the_arrows_do_not() {
        for (letter, arrow) in [(Key::WalkRight, Key::Right), (Key::WalkLeft, Key::Left), (Key::WalkUp, Key::Up), (Key::WalkDown, Key::Down)] {
            let (mut a, mut b) = (Game::new(&Params::default(), 32), Game::new(&Params::default(), 32));
            let start = (a.x, a.y);
            hold_for(&mut a, letter, 20);
            hold_for(&mut b, arrow, 20);
            assert_eq!((b.x, b.y), start, "{arrow:?} walked");
            if letter == Key::WalkRight {
                assert_ne!((a.x, a.y), start, "the player did not move");
            }
        }
    }

    #[test]
    fn t_talks_to_a_person_in_reach_and_does_nothing_otherwise() {
        let mut g = Game::new(&Params { seed: 1, size: 44, people: 16, ..Params::default() }, 32);
        g.sim.advance(6 * 3600);
        let who = (0..g.sim.bodies().len() as u32).map(PersonId).find(|p| g.sim.bodies()[p.index()].inside.is_none() && g.with_player(*p)).expect("somebody outdoors");
        (g.x, g.y) = g.feet(who);
        assert_eq!(g.nearest(), Some(who));
        g.key(Key::Talk, true);
        g.key(Key::Talk, false);
        assert!(g.conv.is_some(), "no talk opened");

        let mut alone = Game::new(&Params::default(), 32);
        assert!(alone.nearest().is_none());
        let mut waited = Game::new(&Params::default(), 32);
        alone.key(Key::Talk, true);
        alone.key(Key::Talk, false);
        for _ in 0..10 {
            alone.step();
            waited.step();
        }
        assert!(alone.conv.is_none());
        assert_eq!(alone.hash(), waited.hash());
    }

    #[test]
    fn p_opens_the_people_page_and_h_toggles_hints_without_touching_the_hash() {
        let mut g = Game::new(&Params::default(), 32);
        let before = g.hash();
        g.key(Key::Hints, true);
        g.key(Key::Hints, false);
        assert!(!g.hints_on);
        assert_eq!(g.hash(), before);
        g.key(Key::Hints, true);
        assert!(g.hints_on);
        g.key(Key::Page(2), true);
        g.key(Key::Page(2), false);
        assert_eq!(g.focus.holder(), crate::focus::Holder::Book);
        assert_eq!(crate::book::SECTIONS[g.book.section], "People");
        g.key(Key::Page(3), true);
        assert_eq!(crate::book::SECTIONS[g.book.section], "Requests");
        g.key(Key::Cancel, true);
        assert_eq!(g.focus.holder(), crate::focus::Holder::World);
    }

    #[test]
    fn the_same_seed_and_inputs_give_the_same_session() {
        assert_eq!(play(3).hash(), play(3).hash());
        assert_ne!(play(3).hash(), play(4).hash());
    }

    #[test]
    fn the_player_starts_on_walkable_ground_and_stays_on_it() {
        for seed in 1..8 {
            let start = Game::new(&Params { seed, ..Params::default() }, 32);
            assert!(!start.blocked(start.x, start.y), "seed {seed} at the start");
            let end = play(seed);
            assert!(!end.blocked(end.x, end.y), "seed {seed} at the end");
        }
    }

    #[test]
    fn people_are_heard_within_a_game_day() {
        let mut g = Game::new(&Params::default(), 32);
        g.pace = 60;
        let mut heard = 0;
        for _ in 0..1440 {
            let before = g.bubbles.len();
            g.step();
            heard += g.bubbles.len().saturating_sub(before);
        }
        assert!(heard > 0, "nobody said anything near the square in a whole day");
    }

    use talk::{Act, Move, Tone};

    /// The demo town at noon.
    fn noon() -> Game {
        let mut g = Game::new(&Params { seed: 1, size: 44, people: 16, ..Params::default() }, 32);
        g.sim.advance(6 * 3600);
        g
    }

    fn outdoors(g: &Game) -> Vec<PersonId> {
        (0..g.sim.bodies().len() as u32).map(PersonId).filter(|p| g.sim.bodies()[p.index()].inside.is_none()).collect()
    }

    /// Opens a talk with the first person outdoors and makes three moves.
    fn three_moves() -> Game {
        let mut g = noon();
        let who = outdoors(&g)[0];
        g.begin_talk(who);
        g.make_move(Act::Ask, Tone::Plain, None);
        g.make_move(Act::Praise, Tone::Warm, None);
        let told = g.soc.minds.beliefs(g.player).first().map(|b| b.claim);
        g.make_move(Act::Tell, Tone::Plain, told);
        g
    }

    #[test]
    fn a_scripted_talk_ends_in_the_same_state_twice() {
        let start = noon().hash();
        let (a, b) = (three_moves(), three_moves());
        assert_eq!(a.hash(), b.hash());
        assert_ne!(a.hash(), start);
        assert!(!a.log.is_empty() && a.conv.as_ref().unwrap().talk.exchanges() >= 2);
    }

    #[test]
    fn a_talk_never_passes_six_exchanges() {
        let mut g = noon();
        let who = outdoors(&g)[1];
        g.begin_talk(who);
        for _ in 0..10 {
            g.make_move(Act::Praise, Tone::Warm, None);
        }
        let conv = g.conv.as_ref().unwrap();
        assert!(conv.talk.exchanges() <= 6);
        assert_eq!(conv.stage, crate::converse::Stage::Over);
    }

    #[test]
    fn an_overhearer_changes_their_mind() {
        let mut g = noon();
        let people = outdoors(&g);
        let (who, near) = (people[0], people[1]);
        let claim = world::social::deed("Give", near, world::Who::Person(who), world::Stuff::Item(7), g.place_here(), 0);
        g.soc.minds.learn(g.player, Belief { claim, confidence: Unit::from_percent(90), evidence: Evidence::Witnessed, teller: None, via: None, hops: 0, acquired: g.sim.now(), worn: 0 });
        g.begin_talk(who);
        let before = (g.soc.minds.beliefs(near).len(), g.soc.minds.relation(near, g.player));
        let mv = Move { actor: g.player, target: who, act: Act::Gossip, tone: Tone::Plain, topic: Some(know::claim::Claim::from_gist(&claim)) };
        assert!(g.exchange_with(mv, &[(near, 0)], None));
        let after = (g.soc.minds.beliefs(near).len(), g.soc.minds.relation(near, g.player));
        assert_ne!(before, after);
        assert!(g.soc.minds.holds(near, &claim).is_some());
        assert!(g.marks.iter().any(|m| m.0 == near));
    }

    #[test]
    fn two_people_asked_about_a_third_differ_somewhere() {
        let g = noon();
        let n = g.sim.bodies().len() as u32;
        // For some third person, two others stand differently toward them.
        let differs = (0..n).any(|c| {
            let views: Vec<_> = (0..n).filter(|&a| a != c).map(|a| g.soc.minds.relation(PersonId(a), PersonId(c))).collect();
            views.iter().any(|v| v.liking > 20) && views.iter().any(|v| v.liking < -10)
        });
        assert!(differs);
    }

    #[test]
    fn keys_open_a_talk_with_the_person_in_reach() {
        let mut g = noon();
        let who = outdoors(&g)[0];
        let (x, y) = g.feet(who);
        // Stand where they stand.
        g.x = x;
        g.y = y;
        assert_eq!(g.target(), Some(Target::Person(who)));
        g.key(Key::Confirm, true);
        assert!(g.offer.is_some());
        g.key(Key::Confirm, true);
        assert!(g.conv.is_some());
        // Back at the top of the menu takes leave, and the talk is over.
        g.key(Key::Cancel, true);
        assert_eq!(g.conv.as_ref().unwrap().stage, crate::converse::Stage::Over);
    }

    #[test]
    fn offers_list_only_what_check_allows() {
        let mut g = noon();
        g.soc.goods[g.player.index()].add(Item::Meat, 1);
        let who = outdoors(&g)[0];
        let them = g.tile_of(who);
        let size = g.sim.world().map.size();
        let free: Vec<Pos> = (0..size).flat_map(|y| (0..size).map(move |x| Pos::new(x, y))).filter(|&t| g.standable(t)).collect();
        // The check's reach is the square of one tile around the person (as `town::handle` has it).
        let at = |d: i32| *free.iter().find(|t| (t.x - them.x).abs().max((t.y - them.y).abs()) == d).expect("a free tile");
        // Two tiles off, the person is in the pointer's reach but not the check's: no cut is offered.
        let far = at(2);
        g.place_player(&format!("{},{}", far.x, far.y));
        assert!(!g.offers(Target::Person(who)).contains(&Offer::Give));
        // One tile off, the check allows the gift and the menu lists it.
        let near = at(1);
        g.place_player(&format!("{},{}", near.x, near.y));
        assert!(g.offers(Target::Person(who)).contains(&Offer::Give));
    }
}
/// How a stranger takes a first move after a greeting, over the people of
/// ten demo towns. A report for tuning `talk`; one bound is checked.
#[cfg(test)]
mod organic_talk {
    use super::*;
    use crate::lines::{Source, Thread};

    /// Runs the seeded town two days and counts the resident lines the player could see, each
    /// with whether the speech channel of the town emitted it.
    fn two_days(mode: town::organic::SpeechMode) -> (u32, u32, u64) {
        let mut g = Game::new(&Params { seed: 1, size: 44, people: 16, ..Params::default() }, 32);
        g.life.set_speech_mode(mode);
        g.pace = 30;
        let end = g.sim.now().plus(2 * GameTime::DAY);
        let (mut shown, mut unemitted) = (0, 0);
        while g.sim.now() < end {
            g.step();
            shown += g.bubbles.len() as u32;
            let said: Vec<String> = g.life.chat().emissions().iter().map(|e| e.surface.clone()).collect();
            for line in g.lines.today() {
                if line.source == Source::Heard && line.thread == Thread::Here && line.speaker.is_some() {
                    shown += 1;
                    unemitted += u32::from(!said.contains(&line.text));
                }
            }
        }
        (shown, unemitted, g.hash())
    }

    #[test]
    fn organic_mode_has_no_line_outside_emissions() {
        let (shown, unemitted, _) = two_days(town::organic::SpeechMode::Organic);
        assert_eq!((shown, unemitted), (0, 0), "no template, chat or passing line may reach the player");
        // The old talk of the same town does speak, so the silence above is the mode's.
        let (old, _, _) = two_days(town::organic::SpeechMode::Old);
        assert!(old > 0, "the control town says something in two days");
    }

    #[test]
    fn organic_runs_are_deterministic() {
        let a = two_days(town::organic::SpeechMode::Organic).2;
        assert_eq!(a, two_days(town::organic::SpeechMode::Organic).2);
    }
}

#[cfg(test)]
mod stranger {
    use know::fx::GistForms;
    use super::*;
    use world::About;
    use overmind::{Moment, Rules};
    use talk::{Act, Move, Outcome, Talk, Tone};

    /// Counts of yields, partly, holds and hardens for one kind of move: 0 tells a
    /// true deed, 1 asks whether a deed is true, 2 asks how they feel about someone.
    fn tally(kind: u8, tone: Tone, seeds: u64) -> [u32; 4] {
        let mut out = [0u32; 4];
        for seed in 1..=seeds {
            let n = Game::new(&Params { seed, size: 44, people: 16, ..Params::default() }, 32).sim.bodies().len();
            for who in 0..n as u32 {
                let who = PersonId(who);
                let mut g = Game::new(&Params { seed, size: 44, people: 16, ..Params::default() }, 32);
                g.sim.advance(6 * 3600);
                // A true deed the listener does not hold, from someone else's own memory.
                let deed = (0..n as u32).flat_map(|q| g.soc.minds.beliefs(PersonId(q)).to_vec()).map(|b| b.claim)
                    .find(|c| c.is_deed() && g.soc.minds.holds(who, c).is_none() && c.subject() != Some(who));
                let held = g.soc.minds.beliefs(who).iter().map(|b| b.claim).find(|c| c.is_deed());
                let third = PersonId((who.0 + 1) % n as u32);
                let topic = match kind {
                    0 => deed,
                    1 => held.or(deed),
                    _ => Some(world::social::asks_feeling(who, third)),
                };
                let Some(topic) = topic else { continue };
                if kind == 0 { g.soc.minds.learn(g.player, Belief { claim: topic, confidence: Unit::from_percent(90), evidence: Evidence::Witnessed, teller: None, via: None, hops: 0, acquired: g.sim.now(), worn: 0 }); }
                let act = if kind == 0 { Act::Tell } else { Act::Ask };
                let mut tension: Vec<Tension> = (0..n as u32).map(|i| g.sim.tension(PersonId(i))).collect();
                tension.push(g.player_tension);
                let mut talk = Talk::new();
                let mut m = Moment { now: g.sim.now(), seed, mood: g.sim.mood(), place: g.place_here(), tension: &mut tension, near: &[], deal: None };
                g.soc.exchange(&mut Rules, &mut talk, Move { actor: g.player, target: who, act: Act::Greet, tone: Tone::Plain, topic: None }, &mut m);
                let ex = g.soc.exchange(&mut Rules, &mut talk, Move { actor: g.player, target: who, act, tone, topic: Some(know::claim::Claim::from_gist(&topic)) }, &mut m).unwrap();
                out[match ex.outcome { Outcome::Yields => 0, Outcome::Partly => 1, Outcome::Holds => 2, Outcome::Hardens => 3 }] += 1;
            }
        }
        out
    }

    #[test]
    #[ignore = "a report: cargo test -p app-game report -- --ignored --nocapture"]
    fn report() {
        for (kind, name) in [(0u8, "tell a deed"), (1, "ask is it true"), (2, "ask about someone")] {
            for tone in [Tone::Plain, Tone::Warm] {
                println!("{name} {tone:?}: yields/partly/holds/hardens {:?}", tally(kind, tone, 10));
            }
        }
    }

    #[test]
    fn a_fitting_specific_honest_move_gets_somewhere_with_most_strangers() {
        let [y, p, h, x] = tally(0, Tone::Plain, 3);
        assert!(y + p > h + x, "{:?}", [y, p, h, x]);
    }
}
