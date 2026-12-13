//! The state of a play session: the simulation, the player, and what is being said.

use genesis::generate;
use kernel::rng::stream;
use kernel::{draw, draw_below, Hash64, PersonId, Unit};
use platform::Key;
use sim::{Facing, Happening, ShockKind, Sim};
use voice::{Cue, Occasion, RuleVoice, Voice};
use world::{Look, Params, PlaceKind, Pos};

/// Frames a speech bubble stays up.
const BUBBLE_FRAMES: u64 = 210;
/// Frames between remarks made in passing near the player.
const PASSING_EVERY: u64 = 200;
/// How far, in tiles, the player hears people.
const EARSHOT: u32 = 9;

/// A line floating over someone's head.
pub struct Bubble {
    pub who: PersonId,
    pub text: String,
    /// The frame at which it disappears.
    pub until: u64,
}

/// The line shown in the dialogue box.
pub struct Dialogue {
    pub name: String,
    pub text: String,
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
    pub dialogue: Option<Dialogue>,
    voice: RuleVoice,
    held: [bool; 4],
    happenings: Vec<Happening>,
}

impl Game {
    pub fn new(params: &Params, tile: i32) -> Self {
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
        let mut game = Game {
            sim: Sim::new(world),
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
            dialogue: None,
            voice: RuleVoice,
            held: [false; 4],
            happenings: Vec::new(),
        };
        game.sim.set_player(start);
        game
    }

    /// The tile the player stands on.
    pub fn player_tile(&self) -> Pos {
        Pos::new(self.x.div_euclid(self.tile), self.y.div_euclid(self.tile))
    }

    /// Where a person's feet are, in world pixels.
    pub fn feet(&self, who: PersonId) -> (i32, i32) {
        let body = &self.sim.bodies()[who.index()];
        (body.x * self.tile / 256, body.y * self.tile / 256 + self.tile / 4)
    }

    fn tile_of(&self, who: PersonId) -> Pos {
        let body = &self.sim.bodies()[who.index()];
        Pos::new(body.x.div_euclid(256), body.y.div_euclid(256))
    }

    /// The person outdoors nearest to the player, within reach of a word.
    pub fn nearest(&self) -> Option<PersonId> {
        let reach = self.tile * 3 / 2;
        let mut best: Option<(i32, PersonId)> = None;
        for (i, body) in self.sim.bodies().iter().enumerate() {
            if body.inside.is_some() {
                continue;
            }
            let who = PersonId(i as u32);
            let (px, py) = self.feet(who);
            let far = (px - self.x).abs().max((py - self.y).abs());
            if far <= reach && best.is_none_or(|(d, _)| far < d) {
                best = Some((far, who));
            }
        }
        best.map(|(_, who)| who)
    }

    pub fn key(&mut self, key: Key, down: bool) {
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

    fn press(&mut self, key: Key) {
        match key {
            Key::Confirm if self.dialogue.is_some() => self.dialogue = None,
            Key::Confirm => {
                if let Some(who) = self.nearest() {
                    let text = self.line(who, None, Occasion::Addressed);
                    let name = self.sim.world().person(who).name.clone();
                    self.bubbles.retain(|b| b.who != who);
                    self.dialogue = Some(Dialogue { name, text });
                }
            }
            Key::Cancel => self.dialogue = None,
            Key::Dev2 => self.overlay = !self.overlay,
            Key::Dev3 => self.sim.shock(ShockKind::Fright, self.player_tile(), Unit::from_percent(80)),
            Key::Dev4 => self.pace = if self.pace == 1 { 60 } else { 1 },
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

    fn blocked(&self, x: i32, y: i32) -> bool {
        // The player's feet are a box half a tile wide and a quarter tall.
        let half = self.tile / 4;
        let top = y - self.tile / 4;
        let map = &self.sim.world().map;
        [(x - half, top), (x + half - 1, top), (x - half, y - 1), (x + half - 1, y - 1)]
            .iter()
            .any(|&(px, py)| !map.walkable(Pos::new(px.div_euclid(self.tile), py.div_euclid(self.tile))))
    }

    fn walk(&mut self) {
        let speed = (self.tile / 16).max(1);
        let dx = (self.held[3] as i32 - self.held[2] as i32) * speed;
        let dy = (self.held[1] as i32 - self.held[0] as i32) * speed;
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
        // Axes move separately so the player slides along obstacles.
        let mut moved = false;
        if dx != 0 && !self.blocked(self.x + dx, self.y) {
            self.x += dx;
            moved = true;
        }
        if dy != 0 && !self.blocked(self.x, self.y + dy) {
            self.y += dy;
            moved = true;
        }
        self.walked = if moved { self.walked + 1 } else { 0 };
    }

    fn hears(&self, who: PersonId) -> bool {
        self.sim.bodies()[who.index()].inside.is_none()
            && self.tile_of(who).steps_to(self.player_tile()) <= EARSHOT
    }

    fn say(&mut self, who: PersonId, other: Option<PersonId>, occasion: Occasion) {
        // Bubbles of people standing together would cover each other, so one speaks at a time.
        let at = self.tile_of(who);
        let crowded = self.bubbles.iter().any(|b| b.who == who || self.tile_of(b.who).steps_to(at) < 6);
        if !self.hears(who) || self.bubbles.len() >= 4 || crowded {
            return;
        }
        let text = self.line(who, other, occasion);
        self.bubbles.push(Bubble { who, text, until: self.age + BUBBLE_FRAMES });
    }

    /// Advances the session by one frame.
    pub fn step(&mut self) {
        self.age += 1;
        // The world waits while someone is talking to the player.
        if self.dialogue.is_some() {
            return;
        }
        let before = self.player_tile();
        self.walk();
        if self.player_tile() != before {
            self.sim.set_player(self.player_tile());
        }
        self.sim.advance(self.pace);

        let mut happenings = std::mem::take(&mut self.happenings);
        self.sim.drain(&mut happenings);
        for happening in happenings.drain(..) {
            match happening {
                Happening::Talk { a, b, heated } => {
                    let occasion = if heated { Occasion::Quarrel } else { Occasion::Chat };
                    self.say(a, Some(b), occasion);
                }
                Happening::Startle { who } => self.say(who, None, Occasion::Startled),
                // People's reactions to an incident arrive as their own happenings.
                Happening::News { from, to } => self.say(from, Some(to), Occasion::Rumour),
                // An incident shows through the people it startles.
                _ => {}
            }
        }
        self.happenings = happenings;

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
    }

    /// A hash of the session's state.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn hash(&self) -> u64 {
        let mut h = Hash64::new();
        h.u64(self.sim.hash()).i32(self.x).i32(self.y).u64(self.age);
        for b in &self.bubbles {
            h.u32(b.who.index() as u32).bytes(b.text.as_bytes());
        }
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
}
