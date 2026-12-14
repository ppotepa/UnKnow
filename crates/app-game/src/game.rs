//! The state of a play session: the simulation, the player, and what is being said.

use crate::converse::Conversation;
use crate::room::hours;
use genesis::generate;
use kernel::rng::stream;
use kernel::{decay_toward, draw, draw_below, GameTime, Hash64, PersonId, PlaceId, Unit};
use overmind::{Persona, Society};
use platform::Key;
use sim::{Facing, Happening, ShockKind, Sim};
use voice::{Cue, Occasion, RuleVoice, Voice};
use world::items::{stock_for, Item};
use world::{Belief, Evidence, Feeling, Frame, Look, Params, PlaceKind, Pos, Sheet, Skill, Temperament, Tension, Tile};

/// How many times faster the player walks in the fast mode of the developer's run.
const FAST_WALK: i32 = 3;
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
}

/// An action a target offers.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Offer {
    Talk,
    Trade,
    /// Give a cut of meat to the person.
    Give,
    /// Give all the meat the player carries to the town's common store.
    Stores,
    Read,
    Strike,
    Enter,
    /// Enter a home nobody asked the player into.
    Intrude,
    Leave,
}

impl Offer {
    pub fn label(self) -> &'static str {
        match self {
            Offer::Talk => "Talk",
            Offer::Trade => "Trade",
            Offer::Give => "Give a cut of meat",
            Offer::Stores => "Give your meat to the stores",
            Offer::Read => "Read",
            Offer::Strike => "Strike",
            Offer::Enter => "Enter",
            Offer::Intrude => "Enter uninvited",
            Offer::Leave => "Leave",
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
    pub overlay: bool,
    pub bubbles: Vec<Bubble>,
    /// The people of the town as the Overmind sees them, the player last.
    pub soc: Society,
    /// The player's id: one after the last villager.
    pub player: PersonId,
    pub player_tension: Tension,
    /// The game minute up to which the player's tension has faded.
    faded: GameTime,
    pub offer: Option<OfferMenu>,
    /// The inventory screen, open with its cursor.
    pub inv: Option<usize>,
    /// The section of the player's book that is open, and its scroll.
    pub book: crate::book::Book,
    /// What the player knows of the people of the town.
    pub known: crate::known::Known,
    /// The mouse pointer and the walk a click began.
    pub pointer: crate::pointer::Pointer,
    pub conv: Option<Conversation>,
    /// Overhearers, with the frame their mark goes.
    pub marks: Vec<(PersonId, u64)>,
    /// Every operation carried out, in its spelling, until the caller takes it.
    pub log: Vec<String>,
    voice: RuleVoice,
    pub(crate) held: [bool; 4],
    /// True while the run key is held: the player walks twice as fast.
    pub(crate) running: bool,
    /// The event of the direction key last pressed, which a walk through a door answers to.
    pub(crate) pushed: Option<kernel::EventId>,
    happenings: Vec<sim::Timed>,
    /// The notice board on the square, and the board screen's cursor when it is open.
    pub board: crate::board::Board,
    pub reading: Option<usize>,
    /// The social life of the town: talk, news, the board's entries and each person's intents.
    pub life: town::Life,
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
    /// The events of happenings at the front of `happenings` written already.
    pre: Vec<Option<kernel::EventId>>,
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
                    if x.abs().max(y.abs()) == ring && world.map.walkable(p) {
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
        let life = town::Life::new(&sim, &mut soc);
        let mut game = Game {
            soc,
            player,
            player_tension: PLAYER_REST,
            faded: sim.now(),
            offer: None,
            inv: None,
            book: crate::book::Book::default(),
            known: crate::known::Known::default(),
            pointer: crate::pointer::Pointer::default(),
            conv: None,
            marks: Vec::new(),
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
            overlay: false,
            bubbles: Vec::new(),
            voice: RuleVoice,
            held: [false; 4],
            running: false,
            pushed: None,
            happenings: Vec::new(),
            board,
            reading: None,
            life,
            beasts,
            carrying: None,
            ended: None,
            toast: None,
            strikes: 0,
            room: None,
            outside: (0, 0),
            records: None,
            journal,
            pre: Vec::new(),
        };
        game.jot_run();
        // What the simulation reported as it began, such as the trouble, is
        // written before the first morning.
        game.prejot();
        game.sim.set_player(start);
        game.morning();
        game
    }

    /// The tile the player stands on.
    pub fn player_tile(&self) -> Pos {
        Pos::new(self.x.div_euclid(self.tile), self.y.div_euclid(self.tile))
    }

    /// The tile of the town the player is at: their own outdoors, the door's
    /// threshold while in a room.
    pub fn spot(&self) -> Pos {
        match self.room {
            Some(_) => Pos::new(self.outside.0.div_euclid(self.tile), self.outside.1.div_euclid(self.tile)),
            None => self.player_tile(),
        }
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
            Target::Board | Target::Beast(_) | Target::Door(_) | Target::Exit => return None,
            Target::Stall(at) => (at, None),
            Target::Store(id) => (self.sim.world().place(id).entry, Some(id)),
        };
        (0..self.sim.bodies().len() as u32).map(PersonId).filter(|&p| self.is_keeper(p)).find(|&p| {
            let body = &self.sim.bodies()[p.index()];
            let by = body.inside.is_none() && self.tile_of(p).steps_to(spot) <= 2;
            by || (place.is_some() && body.inside == place)
        })
    }

    /// What a target offers: a person talks, and a keeper trades too.
    pub fn offers(&self, target: Target) -> Vec<Offer> {
        let meat = self.soc.goods[self.player.index()].count(Item::Meat) > 0;
        let mut list = match target {
            Target::Person(p) if self.is_keeper(p) => vec![Offer::Talk, Offer::Trade],
            Target::Person(_) => vec![Offer::Talk],
            Target::Board => return vec![Offer::Read],
            Target::Beast(_) => return vec![Offer::Strike],
            Target::Exit => return vec![Offer::Leave],
            Target::Door(id) if self.sim.world().place(id).kind == PlaceKind::Home && !self.invited(id) => return vec![Offer::Intrude],
            Target::Door(_) => return vec![Offer::Enter],
            Target::Stall(_) => return vec![Offer::Trade],
            Target::Store(_) if self.keeper(target).is_some() => vec![Offer::Enter, Offer::Trade],
            Target::Store(_) => vec![Offer::Enter],
        };
        if meat {
            self.meat_offers(target, &mut list);
        }
        list
    }

    /// Adds what meat can be done with: a cut for a person, and everything for
    /// the common stores, but only at the store, at its door with its keeper
    /// near or inside it with its keeper. A door of another place is no taker.
    fn meat_offers(&self, target: Target, list: &mut Vec<Offer>) {
        match target {
            Target::Person(p) => {
                list.push(Offer::Give);
                if self.keeps_store(p) {
                    list.push(Offer::Stores);
                }
            }
            Target::Store(_) if self.keeper(target).is_some() => list.push(Offer::Stores),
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
            self.stop_walk();
        }
        let event = if down { self.key_begin(key) } else { None };
        if event.is_some() && matches!(key, Key::Up | Key::Down | Key::Left | Key::Right) {
            self.pushed = event;
        }
        self.key_inner(key, down);
        self.journal.close(event);
    }

    fn key_inner(&mut self, key: Key, down: bool) {
        // While a menu or a talk is open, arrows move its cursor instead of the player.
        if self.busy() {
            if down {
                self.press(key);
            }
            return;
        }
        let slot = match key {
            Key::Up => 0,
            Key::Down => 1,
            Key::Left => 2,
            Key::Right => 3,
            _ => {
                if down {
                    self.press(key);
                }
                return;
            }
        };
        self.held[slot] = down;
    }

    /// True while a menu, a talk, the inventory or the board is open.
    pub fn busy(&self) -> bool {
        self.offer.is_some() || self.conv.is_some() || self.inv.is_some() || self.reading.is_some()
    }

    pub(crate) fn press(&mut self, key: Key) {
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
        if self.inv.is_some() {
            self.book_key(key);
            return;
        }
        match key {
            Key::Menu => {
                self.held = [false; 4];
                self.walked = 0;
                self.inv = Some(0);
            }
            Key::Confirm => {
                if let Some(target) = self.target() {
                    self.held = [false; 4];
                    self.walked = 0;
                    self.offer = Some(OfferMenu { target, cursor: 0 });
                }
            }
            Key::Dev2 => self.overlay = !self.overlay,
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
                    (_, Offer::Trade) => {
                        if let Some(who) = self.keeper(target) {
                            self.bubbles.retain(|b| b.who != who);
                            self.begin_trade(who);
                        }
                    }
                    (Target::Person(who), Offer::Give) => {
                        self.give_meat(who);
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
    pub(crate) fn witness(&mut self, claim: Frame, steps: u32, event: Option<kernel::EventId>) {
        let now = self.sim.now();
        let senses = self.soc.people[self.player.index()].sheet.attribute(world::Attribute::Senses);
        let dark = !(6..21).contains(&now.hour());
        let reach = know::reach(senses, dark, false);
        let seed = self.sim.world().params.seed;
        let draw = know::Draw { seed, who: self.player, salt: now.0 };
        let took = self.soc.minds.muffled(&claim, steps.saturating_sub(reach), senses, draw, now.day() as u32);
        let belief = Belief { claim: took, confidence: Unit::from_percent(90), evidence: Evidence::Witnessed, teller: None, via: None, hops: 0, acquired: now, worn: 0 };
        if self.soc.minds.holds(self.player, &took).is_none() {
            self.soc.minds.absorb(self.player, belief);
            self.jot_learnt(self.player, &took, "saw", &[event]);
        }
    }

    /// What the player takes from a happening near them; `event` is the happening's own.
    fn learn_from(&mut self, h: Happening, event: Option<kernel::EventId>) {
        let here = self.player_tile();
        match h {
            Happening::Attacked { who, beast, at, .. } if self.room.is_none() && at.steps_to(here) <= SIGHT => {
                let claim = town::attack_frame(&self.sim, beast, who, at, self.sim.now().day() as u32);
                self.witness(claim, at.steps_to(here), event);
            }
            Happening::Talk { a, b, heated } if self.with_player(a) && self.tile_of(a).steps_to(here) <= SIGHT => {
                let feeling = if heated { Feeling::Contempt } else { Feeling::Liking };
                let steps = self.tile_of(a).steps_to(here);
                self.witness(world::social::feels(a, feeling, b), steps, event);
            }
            Happening::Incident { kind, at } if self.room.is_none() && at.steps_to(here) <= SIGHT => {
                let place = crate::board::nearest_place(self.sim.world(), at, None);
                let what = self.incident_code(kind, place);
                self.witness(world::social::incident(what, place, self.sim.now().day() as u32), at.steps_to(here), event);
            }
            _ => {}
        }
    }

    /// Words a moment for one person through the voice.
    fn line(&mut self, who: PersonId, other: Option<PersonId>, occasion: Occasion) -> String {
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
        self.voice.say(&cue)
    }

    pub(crate) fn blocked(&self, x: i32, y: i32) -> bool {
        // The player's feet are a box half a tile wide and a quarter tall.
        let half = self.tile / 4;
        let top = y - self.tile / 4;
        let map = &self.sim.world().map;
        [(x - half, top), (x + half - 1, top), (x - half, y - 1), (x + half - 1, y - 1)].iter().any(|&(px, py)| {
            let p = Pos::new(px.div_euclid(self.tile), py.div_euclid(self.tile));
            !self.room.as_ref().map_or_else(|| map.walkable(p) && map.get(p) != Tile::Door, |r| r.walkable(p))
        })
    }

    /// Pixels the player walks in one frame. Running doubles it, and the fast
    /// mode of the developer's run multiplies it.
    pub fn walk_speed(&self) -> i32 {
        let base = (self.tile / 16).max(1);
        base * if self.running { 2 } else { 1 } * if self.pace > 1 { FAST_WALK } else { 1 }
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
            if hours(self, place).is_some() && self.toast.is_none() {
                self.say_toast(format!("{} is shut.", self.sim.world().place(place).name));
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
        self.hears(who) && self.bubbles.len() < 4 && !crowded
    }

    fn say(&mut self, who: PersonId, other: Option<PersonId>, occasion: Occasion) {
        if self.room_to_speak(who) {
            let text = self.line(who, other, occasion);
            self.hear_text(&text, crate::known::How::Overheard, false);
            self.bubbles.push(Bubble { who, text, until: self.age + BUBBLE_FRAMES });
        }
    }

    /// A bubble with given words.
    fn say_line(&mut self, who: PersonId, text: String) {
        if self.room_to_speak(who) {
            self.hear_text(&text, crate::known::How::Overheard, false);
            self.bubbles.push(Bubble { who, text, until: self.age + BUBBLE_FRAMES });
        }
    }

    /// Two people talk calmly. The one who stands lower speaks first, and greets
    /// one who stands well above them by name; news from a heeded teller is
    /// repeated aloud by the listener, naming the teller.
    fn chat(&mut self, a: PersonId, b: PersonId, told: Option<Frame>) {
        let (sa, sb) = (self.soc.standing_of(a), self.soc.standing_of(b));
        let (low, high) = if sb < sa { (b, a) } else { (a, b) };
        if let Some(claim) = told.filter(|_| sa >= crate::board::HIGH) {
            let words = self.repeat(b, a, claim);
            return self.say_line(b, words);
        }
        if sa.abs_diff(sb) >= 25 {
            let seed = draw(self.sim.world().params.seed, stream::VOICE, low.0 as u64, high.0 as u64, self.sim.now().0);
            let words = phrase::greet_up(&self.names().short(high), seed);
            return self.say_line(low, words);
        }
        self.say(low, Some(high), Occasion::Chat);
    }

    /// `who` passes on a claim they were told by `teller`, naming them.
    fn repeat(&self, who: PersonId, teller: PersonId, claim: Frame) -> String {
        let sheet = self.soc.people[who.index()].sheet;
        let frame = phrase::Utterance { act: talk::Act::Tell, tone: talk::Tone::Plain, claim: Some(claim), evidence: Some(Evidence::Told), source: Some(teller), confidence: Unit::from_percent(80), about: None };
        let sp = phrase::Speaker { id: who, wits: sheet.attribute(world::Attribute::Wits), warmth: sheet.attribute(world::Attribute::Warmth), tension: self.sim.tension(who) };
        let seed = draw(self.sim.world().params.seed, stream::VOICE, who.0 as u64, 0x5245_5045, self.sim.now().0);
        phrase::say(&frame, &sp, PersonId(u32::MAX), self.sim.now().day() as u32, &self.names(), seed)
    }

    /// Advances the session by one frame.
    pub fn step(&mut self) {
        self.age += 1;
        self.refresh_known();
        // The world waits while the player chooses, talks or looks at their things.
        if self.busy() {
            return;
        }
        self.follow_route();
        let before = self.player_tile();
        self.walk();
        if self.player_tile() != before && self.room.is_none() {
            self.sim.set_player(self.player_tile());
        }
        self.sim.advance(self.pace);
        crate::room::roam(self);
        self.fade();
        let now = self.sim.now();
        if now.day() > self.board.day && now.hour() >= 6 {
            self.morning();
        }
        self.carry_home();

        let mut happenings = std::mem::take(&mut self.happenings);
        self.sim.drain_timed(&mut happenings);
        let pre = std::mem::take(&mut self.pre);
        for (k, timed) in happenings.drain(..).enumerate() {
            let event = match pre.get(k) {
                Some(&written) => written,
                None => self.jot_happening(&timed),
            };
            let happening = timed.what;
            self.learn_from(happening, event);
            let told = self.town_step(&timed, event);
            match happening {
                Happening::Talk { a, b, heated: true } => self.say(a, Some(b), Occasion::Quarrel),
                Happening::Talk { a, b, heated: false } => self.chat(a, b, told),
                Happening::Startle { who } => self.say(who, None, Occasion::Startled),
                // People's reactions to an incident arrive as their own happenings.
                Happening::News { from, to } => self.say(from, Some(to), Occasion::Rumour),
                // An incident shows through the people it startles.
                _ => {}
            }
        }
        self.happenings = happenings;
        self.town_tick();

        if self.age.is_multiple_of(PASSING_EVERY) {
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
        let age = self.age;
        self.bubbles.retain(|b| b.until > age);
        self.marks.retain(|m| m.1 > age);
        if self.toast.as_ref().is_some_and(|t| t.1 <= age) {
            self.toast = None;
        }
    }

    /// Writes what the simulation reported so far, at its own times, before
    /// anything the game does next; the game takes it up at its next step as
    /// usual. Called after time jumps, so that the chronicle stays in order.
    pub(crate) fn prejot(&mut self) {
        if !self.journal.on {
            return;
        }
        let from = self.happenings.len();
        self.sim.drain_timed(&mut self.happenings);
        for k in from..self.happenings.len() {
            let timed = self.happenings[k];
            let event = self.jot_happening(&timed);
            self.pre.push(event);
        }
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
        h.u64(self.sim.hash()).u64(self.soc.hash()).i32(self.x).i32(self.y).u64(self.age);
        let t = self.player_tension;
        h.u16(t.anxiety.0).u16(t.irritability.0).u16(t.suspicion.0);
        if let Some(c) = &self.conv {
            h.u32(c.who.0).u8(c.talk.exchanges()).bytes(c.line.as_bytes());
        }
        for b in &self.bubbles {
            h.u32(b.who.index() as u32).bytes(b.text.as_bytes());
        }
        for n in &self.board.notes {
            h.bytes(n.text.as_bytes()).u8(n.read as u8);
        }
        for b in &self.beasts {
            h.i32(b.at.x).i32(b.at.y).u8(b.alive as u8);
        }
        h.u32(self.strikes).u32(self.ended.unwrap_or(u32::MAX)).u8(self.carrying.is_some() as u8);
        h.u32(self.room_place().map_or(u32::MAX, |p| p.0));
        h.u64(self.life.hash());
        h.finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Plays a fixed script: walk around, speed time up, frighten the square, talk.
    fn play(seed: u64) -> Game {
        let mut g = Game::new(&Params { seed, ..Params::default() }, 32);
        let script = [
            (Key::Right, 90),
            (Key::Down, 60),
            (Key::Dev4, 400),
            (Key::Dev3, 200),
            (Key::Left, 120),
            (Key::Confirm, 30),
            (Key::Cancel, 30),
            (Key::Up, 90),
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
        let mut g = Game::new(&Params { seed: 1, size: 44, people: 16 }, 32);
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
        let claim = world::social::deed(world::Verb::Give, near, world::Ref::Person(who), world::Thing::Item(7), g.place_here(), 0);
        g.soc.minds.learn(g.player, Belief { claim, confidence: Unit::from_percent(90), evidence: Evidence::Witnessed, teller: None, via: None, hops: 0, acquired: g.sim.now(), worn: 0 });
        g.begin_talk(who);
        let before = (g.soc.minds.beliefs(near).len(), g.soc.minds.relation(near, g.player));
        let mv = Move { actor: g.player, target: who, act: Act::Gossip, tone: Tone::Plain, topic: Some(claim) };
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
}
/// How a stranger takes a first move after a greeting, over the people of
/// ten demo towns. A report for tuning `talk`; one bound is checked.
#[cfg(test)]
mod stranger {
    use super::*;
    use world::About;
    use overmind::{Moment, Rules};
    use talk::{Act, Move, Outcome, Talk, Tone};

    /// Counts of yields, partly, holds and hardens for one kind of move: 0 tells a
    /// true deed, 1 asks whether a deed is true, 2 asks how they feel about someone.
    fn tally(kind: u8, tone: Tone, seeds: u64) -> [u32; 4] {
        let mut out = [0u32; 4];
        for seed in 1..=seeds {
            let n = Game::new(&Params { seed, size: 44, people: 16 }, 32).sim.bodies().len();
            for who in 0..n as u32 {
                let who = PersonId(who);
                let mut g = Game::new(&Params { seed, size: 44, people: 16 }, 32);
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
                let ex = g.soc.exchange(&mut Rules, &mut talk, Move { actor: g.player, target: who, act, tone, topic: Some(topic) }, &mut m).unwrap();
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
