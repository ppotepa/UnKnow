//! The mouse. A left click on a person, a beast, a door or the board walks the
//! player there by a path over walkable tiles and acts on arrival; a click on
//! a row of a menu chooses it; a click on a tab turns the book's page; a right
//! click goes back as X does; the wheel scrolls lists. Keys work as before.
//! Scripted plays use words for it: `Click:320:200`, `RClick`, `Wheel:-1`,
//! `Move:320:200`; each click and wheel step is written to the chronicle.

use crate::game::{Game, OfferMenu, Target};
use chronicle::Kind;
use kernel::{EventId, PersonId, PlaceId};
use platform::{Key, Mouse, SCREEN_W};
use present::canvas::Canvas;
use present::palette as pal;
use std::collections::{HashMap, VecDeque};
use world::{PlaceKind, Pos, Tile};

const W: i32 = SCREEN_W as i32;
/// How far, in tiles, a path may wander from where it starts.
const SEARCH: i32 = 48;
/// Frames between new plans of a walk, for a goal that moves.
const REPLAN: u64 = 15;
/// Frames without moving after which a walk is given up.
const STUCK: u32 = 24;

/// What a walk is for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Goal {
    Person(PersonId),
    Beast(usize),
    /// The front of a building's door.
    Door(PlaceId),
    Board,
    /// The door of the room the player is in.
    Exit,
    /// A bare tile: walk there, do nothing.
    Tile(Pos),
}

/// A walk under way.
#[derive(Clone, Debug)]
pub struct Route {
    goal: Goal,
    path: Vec<Pos>,
    planned: u64,
    indoors: bool,
    last: (i32, i32),
    still: u32,
}

/// The pointer: where it is, whether to draw it, and the walk its last click began.
#[derive(Clone, Debug, Default)]
pub struct Pointer {
    pub x: i32,
    pub y: i32,
    pub shown: bool,
    pub(crate) route: Option<Route>,
}

impl Pointer {
    pub fn hash_into(&self, h: &mut kernel::Hash64) {
        h.i32(self.x).i32(self.y).u8(self.shown as u8).u8(self.route.is_some() as u8);
        let Some(r) = &self.route else { return };
        match r.goal {
            Goal::Person(p) => h.u8(0).u32(p.0),
            Goal::Beast(k) => h.u8(1).u64(k as u64),
            Goal::Door(p) => h.u8(2).u32(p.0),
            Goal::Board => h.u8(3),
            Goal::Exit => h.u8(4),
            Goal::Tile(p) => h.u8(5).i32(p.x).i32(p.y),
        };
        h.u64(r.planned).u8(r.indoors as u8).i32(r.last.0).i32(r.last.1).u32(r.still);
        h.u32(r.path.len() as u32);
        for p in &r.path { h.i32(p.x).i32(p.y); }
    }
}

/// One scripted act of the mouse.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Word {
    Move(i32, i32),
    Click(i32, i32),
    RClick,
    Wheel(i32),
}

/// Reads a word of the mouse from a token of `--keys`, such as `Click:320:200`.
pub fn parse_word(token: &str) -> Option<Word> {
    let lower = token.to_ascii_lowercase();
    let mut parts = lower.split(':');
    let name = parts.next()?;
    let nums: Vec<i32> = parts.map(|p| p.parse().unwrap_or(0)).collect();
    match (name, nums.as_slice()) {
        ("click", [x, y]) => Some(Word::Click(*x, *y)),
        ("move", [x, y]) => Some(Word::Move(*x, *y)),
        ("rclick", _) => Some(Word::RClick),
        ("wheel", [n]) => Some(Word::Wheel(*n)),
        _ => None,
    }
}

/// True when a point lies in a rectangle (x, y, w, h).
fn inside(r: (i32, i32, i32, i32), x: i32, y: i32) -> bool {
    x >= r.0 && x < r.0 + r.2 && y >= r.1 && y < r.1 + r.3
}

impl Game {
    /// The mouse as the window reports it for one frame.
    pub fn mouse(&mut self, m: Mouse) {
        if m.over {
            self.pointer.x = m.x;
            self.pointer.y = m.y;
            self.pointer.shown = true;
        }
        if m.over && m.left.pressed {
            self.click(m.x, m.y);
        }
        if m.right.pressed {
            self.right_click();
        }
        if m.wheel != 0 {
            self.wheel(m.wheel);
        }
    }

    /// Plays one scripted act of the mouse.
    pub fn word(&mut self, w: Word) {
        match w {
            Word::Move(x, y) => {
                self.pointer.x = x;
                self.pointer.y = y;
                self.pointer.shown = true;
            }
            Word::Click(x, y) => {
                self.pointer.shown = true;
                self.click(x, y);
            }
            Word::RClick => self.right_click(),
            Word::Wheel(n) => self.wheel(n),
        }
    }

    /// Writes a mouse act as the chronicle writes a key, and makes it the scope of what follows.
    fn jot_mouse(&mut self, word: &str) -> Option<EventId> {
        if !self.journal.on {
            return None;
        }
        let id = self.jot(Kind::Key, &format!("{word} on:{}", self.screen_word()), &[]);
        self.journal.open(id);
        id
    }

    /// A left click at a point of the screen.
    pub fn click(&mut self, x: i32, y: i32) {
        self.pointer.x = x;
        self.pointer.y = y;
        let event = self.jot_mouse(&format!("Click:{x}:{y}"));
        if self.winter_cursor().is_some() {
            if let Some(i) = crate::winter_view::row(self, x, y) {
                if let Some(w) = &mut self.winter { w.cursor = Some(i); }
                self.press(Key::Confirm);
            }
        } else if self.reading.is_some() {
            self.click_notices(x, y);
        } else if self.conv.is_some() {
            self.click_talk(x, y);
        } else if self.offer.is_some() {
            self.click_offer(x, y);
        } else if self.inv.is_some() {
            self.click_book(x, y);
        } else {
            self.click_world(x, y);
        }
        self.journal.close(event);
    }

    /// A right click: back, as X does.
    pub fn right_click(&mut self) {
        let event = self.jot_mouse("RClick");
        if self.busy() {
            self.press(Key::Cancel);
        } else {
            self.pointer.route = None;
            self.held = [false; 4];
        }
        self.journal.close(event);
    }

    /// The wheel: positive steps scroll up, negative down.
    pub fn wheel(&mut self, steps: i32) {
        let event = self.jot_mouse(&format!("Wheel:{steps}"));
        let by = -steps.signum();
        if self.winter_cursor().is_some() {
            if by != 0 { self.press(if by > 0 { Key::Down } else { Key::Up }); }
        } else if let Some(c) = self.reading {
            let n = self.board.shown(crate::notices::section(self)).len();
            self.reading = Some((c as i32 + by).clamp(0, n.saturating_sub(1) as i32) as usize);
        } else if let Some(rows) = self.conv.as_ref().map(|_| self.menu().len()) {
            if let Some(c) = self.conv.as_mut() {
                c.cursor = (c.cursor as i32 + by).clamp(0, rows.saturating_sub(1) as i32) as usize;
            }
        } else if let Some(target) = self.offer.as_ref().map(|m| m.target) {
            let n = self.offers(target).len();
            if let Some(m) = self.offer.as_mut() {
                m.cursor = (m.cursor as i32 + by).clamp(0, n.saturating_sub(1) as i32) as usize;
            }
        } else if let Some(c) = self.inv {
            if self.book.section == 0 {
                let n = self.inventory().len();
                self.inv = Some((c as i32 + by).clamp(0, n.saturating_sub(1) as i32) as usize);
            } else {
                self.scroll_book(by);
            }
        }
        self.journal.close(event);
    }

    /// A click on a row of the talk's menu.
    fn click_talk(&mut self, x: i32, y: i32) {
        if !(24..W - 24).contains(&x) {
            return;
        }
        let hit = crate::view::composer_rows(self).into_iter().find(|(_, ry, cell)| y >= ry - 2 && y < ry - 2 + cell.len().max(1) as i32 * 16 + 4);
        if let (Some((i, ..)), Some(c)) = (hit, self.conv.as_mut()) {
            c.cursor = i;
            self.press(Key::Confirm);
        }
    }

    /// A click on a row of the offer menu.
    fn click_offer(&mut self, x: i32, y: i32) {
        let Some(target) = self.offer.as_ref().map(|m| m.target) else { return };
        let (rect, top, _) = crate::view::offer_layout(self, target);
        if !inside(rect, x, y) {
            return;
        }
        let row = (y - rect.1 - top + 2).div_euclid(14);
        if (0..self.offers(target).len() as i32).contains(&row) && y >= rect.1 + top - 2 {
            if let Some(m) = self.offer.as_mut() {
                m.cursor = row as usize;
            }
            self.press(Key::Confirm);
        }
    }

    /// A click in the book: a tab turns the page; on the things page a row is used.
    fn click_book(&mut self, x: i32, y: i32) {
        if let Some(tab) = crate::book::tab_at(x, y) {
            self.open_section(tab);
        } else if self.book.section == 0 && (180..W - 32).contains(&x) && y >= 116 {
            let row = ((y - 116) / 22) as usize;
            if row < self.inventory().len().min(10) {
                self.inv = Some(row);
                self.press(Key::Confirm);
            }
        }
    }

    /// Where the camera stands: the world pixel at the frame's top left, chosen
    /// so that the player stands in the middle of `screen.world` (or the room is
    /// shown whole in it). A world pixel minus the camera is a frame pixel.
    pub(crate) fn camera(&self) -> (i32, i32) {
        let v = self.screen.world;
        let (x, y) = match &self.room {
            Some(r) => crate::interior::camera(r, self.x, self.y, self.tile, (v.w, v.h)),
            None => (self.x - v.w / 2, self.y - v.h / 2 - self.tile / 4),
        };
        (x - v.x, y - v.y)
    }

    /// A frame pixel as a world pixel, or none when it is outside `screen.world`.
    pub(crate) fn to_world(&self, x: i32, y: i32) -> Option<(i32, i32)> {
        let (cx, cy) = self.camera();
        self.screen.world.contains(x, y).then_some((x + cx, y + cy))
    }

    /// What lies under a point of the street or the room, in world pixels.
    pub(crate) fn hit(&self, wx: i32, wy: i32) -> Goal {
        let t = self.tile;
        let people = (0..self.player.0).map(PersonId).filter(|&p| self.with_player(p)).filter_map(|p| {
            let (fx, fy) = self.feet(p);
            let near = (wx - fx).abs() <= t / 2 && wy <= fy + 4 && wy >= fy - t * 3 / 2;
            near.then_some(((wx - fx).abs() + (wy - fy + t / 2).abs(), p))
        });
        if let Some((_, p)) = people.min() {
            return Goal::Person(p);
        }
        let tile = Pos::new(wx.div_euclid(t), wy.div_euclid(t));
        if self.room.is_some() {
            return if self.room.as_ref().is_some_and(|r| r.door_tile() == tile) { Goal::Exit } else { Goal::Tile(tile) };
        }
        if let Some(i) = self.beasts.iter().position(|b| b.alive && b.at == tile) {
            return Goal::Beast(i);
        }
        if tile == self.board.at || (tile.x == self.board.at.x && tile.y + 1 == self.board.at.y) {
            return Goal::Board;
        }
        let building = self.sim.world().places.iter().find(|p| p.indoor && (p.corner.x..p.corner.x + p.width).contains(&tile.x) && (p.corner.y..p.corner.y + p.height).contains(&tile.y));
        building.map_or(Goal::Tile(tile), |p| Goal::Door(p.id))
    }

    /// A click on the street or in the room: walk to what is under it.
    fn click_world(&mut self, x: i32, y: i32) {
        let Some((wx, wy)) = self.to_world(x, y) else { return };
        let goal = self.hit(wx, wy);
        self.held = [false; 4];
        self.pointer.route = None;
        if self.arrived(goal) {
            self.arrive(goal);
        } else if let Some(path) = self.plan(goal) {
            let route = Route { goal, path, planned: self.age, indoors: self.room.is_some(), last: (self.x, self.y), still: 0 };
            self.pointer.route = Some(route);
        }
    }

    /// The tile a walk heads for, and how many steps from it still count as there.
    fn goal_tile(&self, goal: Goal) -> Option<(Pos, u32)> {
        Some(match goal {
            Goal::Person(p) => (self.tile_of(p), 1),
            Goal::Beast(i) => (self.beasts.get(i)?.at, 1),
            Goal::Door(id) => {
                let e = self.sim.world().place(id).entry;
                (Pos::new(e.x, e.y + 1), 0)
            }
            Goal::Board => (self.board.at, 1),
            Goal::Exit => (self.room.as_ref()?.door_tile(), 0),
            Goal::Tile(p) => (p, 0),
        })
    }

    /// True when the player is where the walk was for.
    fn arrived(&self, goal: Goal) -> bool {
        let here = self.player_tile();
        match goal {
            Goal::Person(p) => {
                let (px, py) = self.feet(p);
                self.with_player(p) && (px - self.x).abs().max((py - self.y).abs()) <= self.tile * 2
            }
            Goal::Beast(i) => self.beasts.get(i).is_some_and(|b| b.alive && b.at.steps_to(here) <= 1) && self.room.is_none(),
            _ => self.goal_tile(goal).is_some_and(|(t, slack)| t.steps_to(here) <= slack),
        }
    }

    /// The player is there: what the place offers is put in a menu.
    fn arrive(&mut self, goal: Goal) {
        let world = self.sim.world();
        let target = match goal {
            Goal::Person(p) => Target::Person(p),
            Goal::Beast(i) => Target::Beast(i),
            Goal::Door(id) if world.place(id).kind == PlaceKind::Store => Target::Store(id),
            Goal::Door(id) => Target::Door(id),
            Goal::Board => Target::Board,
            Goal::Exit => Target::Exit,
            Goal::Tile(_) => return,
        };
        self.held = [false; 4];
        self.walked = 0;
        if !self.offers(target).is_empty() {
            self.offer = Some(OfferMenu { target, cursor: 0 });
        }
    }

    /// True when the player's feet may stand on a tile, outdoors or in the room.
    fn passable(&self, p: Pos) -> bool {
        match &self.room {
            Some(r) => r.walkable(p),
            None => self.sim.world().map.walkable(p) && self.sim.world().map.get(p) != Tile::Door,
        }
    }

    /// The tiles to walk, nearest first and the start left out, to reach the
    /// goal; found by breadth first search over walkable tiles.
    fn plan(&self, goal: Goal) -> Option<Vec<Pos>> {
        let start = self.player_tile();
        let (target, slack) = self.goal_tile(goal)?;
        let mut parent: HashMap<Pos, Pos> = HashMap::new();
        let mut queue = VecDeque::from([start]);
        parent.insert(start, start);
        while let Some(p) = queue.pop_front() {
            if p.steps_to(target) <= slack {
                let mut path = vec![];
                let mut at = p;
                while at != start {
                    path.push(at);
                    at = parent[&at];
                }
                path.reverse();
                return Some(path);
            }
            for (dx, dy) in [(0, -1), (0, 1), (-1, 0), (1, 0)] {
                let next = Pos::new(p.x + dx, p.y + dy);
                let far = (next.x - start.x).abs() > SEARCH || (next.y - start.y).abs() > SEARCH;
                if !far && !parent.contains_key(&next) && self.passable(next) {
                    parent.insert(next, p);
                    queue.push_back(next);
                }
            }
        }
        None
    }

    /// One frame of a walk begun by a click: holds the direction keys toward
    /// the next tile of the path, or acts on arrival.
    pub(crate) fn follow_route(&mut self) {
        let Some(mut r) = self.pointer.route.take() else { return };
        self.held = [false; 4];
        if r.indoors != self.room.is_some() {
            return;
        }
        if self.arrived(r.goal) {
            return self.arrive(r.goal);
        }
        r.still = if (self.x, self.y) == r.last { r.still + 1 } else { 0 };
        r.last = (self.x, self.y);
        let here = self.player_tile();
        while r.path.first() == Some(&here) {
            r.path.remove(0);
        }
        if r.path.is_empty() || self.age >= r.planned + REPLAN {
            match self.plan(r.goal) {
                Some(p) => (r.path, r.planned) = (p, self.age),
                None => return,
            }
        }
        if r.still >= STUCK {
            return;
        }
        if let Some(next) = r.path.first() {
            let dead = self.walk_speed();
            let (dx, dy) = (next.x * self.tile + self.tile / 2 - self.x, next.y * self.tile + self.tile * 3 / 4 - self.y);
            self.held = [dy < -dead, dy > dead, dx < -dead, dx > dead];
        }
        self.pointer.route = Some(r);
    }

    /// Drops any walk begun by a click.
    pub(crate) fn stop_walk(&mut self) {
        self.pointer.route = None;
    }
}

/// Rows of the little arrow, the left pixel in the high bit.
const ARROW: [u8; 12] = [0x80, 0xC0, 0xE0, 0xF0, 0xF8, 0xFC, 0xFE, 0xF8, 0xD8, 0x8C, 0x0C, 0x06];

/// Draws the pointer, with a pale edge so that it shows on any ground.
pub fn draw(c: &mut Canvas, g: &Game) {
    let p = &g.pointer;
    if !p.shown {
        return;
    }
    if g.winter_cursor().is_none() { crate::hover::draw(c, g); }
    for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
        c.pattern(p.x + dx, p.y + dy, &ARROW, 8, 1, pal::PAPER);
    }
    c.pattern(p.x, p.y, &ARROW, 8, 1, pal::INK);
}
