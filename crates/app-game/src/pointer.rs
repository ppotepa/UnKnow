//! The mouse. A left click on a person, a beast, a door, the board, a stall, a well or a tree
//! walks the player there by a path over walkable tiles and acts on arrival; a click on
//! a row of a list of offers, a window or the register chooses it (the side's
//! own clicks are `side::click`); the wheel scrolls lists.
//! Scripted plays use words for it: `Click:320:200`, `RClick`, `Wheel:-1`,
//! `Move:320:200`; each click and wheel step is written to the chronicle.
//!
//! A right click on a person, a beast, a door, the board, a stall, a well, a tree or a piece of
//! furniture opens a small menu of what it offers (`Menu`): a look at it, the offers its list
//! holds, a chat. A row that is chosen walks up first, then acts; a row that cannot be done now is
//! dimmed and says why when chosen. A right click on bare ground, or while something is open, goes
//! back as Esc does. Running is the player's own (Shift, `Game::set_running`): a walk by a click
//! runs while it is held, as a walk by the keys does.

use crate::game::{Game, Offer, OfferMenu, Target};
use chronicle::Kind;
use kernel::{EventId, PersonId, PlaceId};
use platform::{Key, Mouse};
use present::canvas::Canvas;
use present::palette as pal;
use present::ui;
use std::collections::{HashMap, VecDeque};
use world::{PlaceKind, Pos};

/// How far, in tiles, a path may wander from where it starts.
const SEARCH: i32 = 48;
/// Frames between new plans of a walk, for a goal that moves.
const REPLAN: u64 = 15;
/// Frames without moving after which a walk is given up.
const STUCK: u32 = 24;
/// Frames a mark that an act ended in (done or failed) stays.
pub(crate) const ENDED_FRAMES: u64 = 48;
/// The height of one row of the menu.
const ROW: i32 = 14;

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
    /// A tree, a well or a stall of the street, or a piece of furniture of the room, by its tile.
    Thing(Pos),
}

/// What a left click on a goal does when the player arrives, with no act chosen from a menu.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum LeftClick {
    /// The list of offers of the target opens.
    List(Target),
    /// A line is typed to the person.
    Chat,
    /// A look at the thing.
    Look,
    /// Nothing: the goal offers nothing and has no line to say.
    Nothing,
}

/// What a row of the right-click menu does.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Act {
    /// A line about the thing, worded as its card is.
    Look,
    /// Type a line to the person (organic speech has no menu talk).
    Chat,
    /// One of the offers of its list.
    Do(Offer),
}

impl Act {
    pub fn label(self) -> &'static str {
        match self {
            Act::Look => "Look",
            Act::Chat => "Chat",
            Act::Do(o) => o.label(),
        }
    }
}

/// The right-click menu: the thing, where it opened and its rows (the act and whether it can be
/// done now). Drawn only; in no hash.
#[derive(Clone, Debug)]
pub struct Menu {
    pub goal: Goal,
    pub at: (i32, i32),
    pub rows: Vec<(Act, bool)>,
}

/// How the last act on a thing ended, until a frame.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Ended {
    pub goal: Goal,
    pub ok: bool,
    pub until: u64,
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
    /// What to do on arrival; none opens the list of offers, as a left click does.
    then: Option<Act>,
}

/// The pointer: where it is, whether to draw it, and the walk its last click began.
#[derive(Clone, Debug, Default)]
pub struct Pointer {
    pub x: i32,
    pub y: i32,
    pub shown: bool,
    pub(crate) route: Option<Route>,
    /// The right-click menu, while it is open. In no hash.
    pub(crate) menu: Option<Menu>,
    /// The thing in reach and since which frame, for the fade of its mark. In no hash.
    pub(crate) reach: Option<(Goal, u64)>,
    /// How the last act ended, for its mark. In no hash.
    pub(crate) ended: Option<Ended>,
}

impl Pointer {
    /// What a walk under way is for.
    pub(crate) fn walking_to(&self) -> Option<Goal> {
        self.route.as_ref().map(|r| r.goal)
    }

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
            Goal::Thing(p) => h.u8(6).i32(p.x).i32(p.y),
        };
        h.u64(r.planned).u8(r.indoors as u8).i32(r.last.0).i32(r.last.1).u32(r.still);
        h.u32(r.path.len() as u32);
        for p in &r.path { h.i32(p.x).i32(p.y); }
        // A walk that goes on to an act says so; a plain walk hashes as it always did.
        if let Some(a) = r.then {
            h.u8(match a { Act::Look => 1, Act::Chat => 2, Act::Do(_) => 3 });
        }
    }
}

/// One scripted act of the mouse.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Word {
    Move(i32, i32),
    Click(i32, i32),
    /// A press at the first point, the pointer carried to the second, the button let go there.
    Drag(i32, i32, i32, i32),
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
        ("drag", [x, y, u, v]) => Some(Word::Drag(*x, *y, *u, *v)),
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
            // A drag begins and ends on the side's book, which `main`'s `press_keys` answers; the
            // pointer only follows it.
            Word::Drag(_, _, x, y) => {
                self.pointer.x = x;
                self.pointer.y = y;
                self.pointer.shown = true;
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
        self.side.skip();
        self.pointer.x = x;
        self.pointer.y = y;
        let event = self.jot_mouse(&format!("Click:{x}:{y}"));
        // The board, trade, terms and the register are windows (windows.rs); a talk's rows
        // are in the side's composer, which `side::click` answers.
        // A talk's or the board's click lands in the side or its window, else nowhere.
        let elsewhere = self.conv.is_some() || self.reading.is_some();
        if self.pointer.menu.is_some() && self.busy() {
            self.pointer.menu = None;
        }
        if self.pointer.menu.is_some() {
            self.click_menu(x, y);
        } else if crate::windows::click(self, x, y) || elsewhere {
            // Answered, or nothing in the world to click.
        } else if self.winter_cursor().is_some() {
            if let Some(i) = crate::winter_view::row(self, x, y) {
                if let Some(w) = &mut self.winter { w.cursor = Some(i); }
                self.press(Key::Confirm);
            }
        } else if self.offer.is_some() {
            self.click_offer(x, y);
        } else if self.click_pile(x, y) {
            // A pile of what was dropped, within reach, is picked up.
        } else if crate::side::say::click_furniture(self, x, y) {
            // A table, counter or shelf in a room: what the character sees on it.
        } else {
            self.click_world(x, y);
        }
        self.journal.close(event);
    }

    /// A right click: on a thing that offers something, its menu opens at the pointer; else
    /// back, as Esc does.
    pub fn right_click(&mut self) {
        let event = self.jot_mouse("RClick");
        if self.busy() {
            self.pointer.menu = None;
            self.press(Key::Cancel);
        } else if self.pointer.menu.take().is_some() {
            // A second right click puts the menu away.
        } else if !self.open_menu() {
            self.pointer.route = None;
            self.held = [false; 4];
        }
        self.journal.close(event);
    }

    /// The wheel: positive steps scroll up, negative down.
    pub fn wheel(&mut self, steps: i32) {
        let event = self.jot_mouse(&format!("Wheel:{steps}"));
        let by = -steps.signum();
        self.side.add_wheel(steps);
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
        } else {
            let (x, y) = (self.pointer.x, self.pointer.y);
            crate::side::book_wheel(self, x, y, steps);
        }
        self.journal.close(event);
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

    /// Where the camera stands: the world pixel at the frame's top left, chosen
    /// so that the player stands in the middle of `screen.world` (or the room is
    /// shown whole in it). A world pixel minus the camera is a frame pixel.
    pub(crate) fn camera(&self) -> (i32, i32) {
        let v = self.view();
        let (x, y) = match &self.room {
            Some(r) => crate::interior::camera(r, self.x, self.y, self.tile, (v.w, v.h)),
            None => (self.x + self.cam.off.0 - v.w / 2, self.y + self.cam.off.1 - v.h / 2 - self.tile / 4),
        };
        (x - v.x, y - v.y)
    }

    /// A frame pixel as a world pixel, or none when it is outside `screen.world`.
    pub(crate) fn to_world(&self, x: i32, y: i32) -> Option<(i32, i32)> {
        let (cx, cy) = self.camera();
        self.view().contains(x, y).then_some((x + cx, y + cy))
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
            return if self.room.as_ref().is_some_and(|r| r.door_tile() == tile) {
                Goal::Exit
            } else if crate::hover::piece(self, tile).is_some() {
                Goal::Thing(tile)
            } else {
                Goal::Tile(tile)
            };
        }
        if let Some(i) = self.beasts.iter().position(|b| b.alive && b.at == tile) {
            return Goal::Beast(i);
        }
        // The board stands on its tile and its post rises a little over the tile above it, where the well
        // may be: only that overhang is the board.
        let overhang = tile.x == self.board.at.x && tile.y + 1 == self.board.at.y && wy >= self.board.at.y * t - 6 * (t / 16).max(1);
        if tile == self.board.at || overhang {
            return Goal::Board;
        }
        if crate::hover::piece(self, tile).is_some() {
            return Goal::Thing(tile);
        }
        let building = self.sim.world().places.iter().find(|p| p.indoor && (p.corner.x..p.corner.x + p.width).contains(&tile.x) && (p.corner.y..p.corner.y + p.height).contains(&tile.y));
        building.map_or(Goal::Tile(tile), |p| Goal::Door(p.id))
    }

    /// A click on the street or in the room: walk to what is under it.
    fn click_world(&mut self, x: i32, y: i32) {
        let Some((wx, wy)) = self.to_world(x, y) else { return };
        let goal = self.hit(wx, wy);
        self.go_then(goal, None);
    }

    /// Walks to a goal and acts there: at once when the player is there already. `then` none is
    /// what a left click does (the list of offers). A walk that cannot be made says so when an
    /// act was asked for by a menu.
    pub(crate) fn go_then(&mut self, goal: Goal, then: Option<Act>) {
        self.held = [false; 4];
        self.pointer.route = None;
        if then == Some(Act::Look) {
            return self.arrive(goal, then);
        }
        if self.arrived(goal) {
            self.arrive(goal, then);
        } else if let Some(path) = self.plan(goal) {
            let route = Route { goal, path, planned: self.age, indoors: self.room.is_some(), last: (self.x, self.y), still: 0, then };
            self.pointer.route = Some(route);
        } else {
            self.fail(goal, then.is_some().then_some("There is no way there."));
        }
    }

    /// An act that did not happen: its mark says so, and a line when there is one to say.
    fn fail(&mut self, goal: Goal, why: Option<&str>) {
        if matches!(goal, Goal::Tile(_)) {
            return;
        }
        if let Some(why) = why {
            self.say_toast(why.to_string());
        }
        self.pointer.ended = Some(crate::pointer::Ended { goal, ok: false, until: self.age + ENDED_FRAMES });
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
            Goal::Thing(p) => (p, 1),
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

    /// What the player can act on at a goal, as the keys see it: the person, the beast, the door
    /// (a store's door when it is a store's), the board, a stall that has its keeper, the way out.
    pub(crate) fn target_of(&self, goal: Goal) -> Option<Target> {
        let world = self.sim.world();
        Some(match goal {
            Goal::Person(p) => Target::Person(p),
            Goal::Beast(i) => Target::Beast(i),
            Goal::Door(id) if world.place(id).kind == PlaceKind::Store => Target::Store(id),
            Goal::Door(id) => Target::Door(id),
            Goal::Board => Target::Board,
            Goal::Exit => Target::Exit,
            Goal::Thing(p) if self.room.is_none() && world.map.get(p) == world::Tile::Stall && self.keeper(Target::Stall(p)).is_some() => Target::Stall(p),
            Goal::Thing(p) if crate::objects::object_of(self, goal).is_some() => Target::Object(p),
            Goal::Thing(_) | Goal::Tile(_) => return None,
        })
    }

    /// What a left click on a goal does with no act chosen: the list of offers, else a chat, else
    /// a look at a thing, else nothing. The probe's `click` answers with the same rule.
    pub(crate) fn left_click_act(&self, goal: Goal) -> LeftClick {
        match self.target_of(goal) {
            Some(t) if !matches!(t, Target::Object(_)) && !self.offers(t).is_empty() => LeftClick::List(t),
            _ if matches!(goal, Goal::Person(_)) && self.typed_talk() => LeftClick::Chat,
            _ if matches!(goal, Goal::Thing(_)) => LeftClick::Look,
            _ => LeftClick::Nothing,
        }
    }

    /// The player is there: what was asked for is done (a left click opens what the place
    /// offers, or looks at what offers nothing), and the thing's mark says how it went.
    fn arrive(&mut self, goal: Goal, then: Option<Act>) {
        if matches!(goal, Goal::Tile(_)) {
            return;
        }
        self.held = [false; 4];
        self.walked = 0;
        let ok = match then {
            Some(act) => self.perform(goal, act),
            None => match self.left_click_act(goal) {
                LeftClick::List(t) => {
                    self.offer = Some(OfferMenu { target: t, cursor: 0 });
                    true
                }
                LeftClick::Chat => self.perform(goal, Act::Chat),
                LeftClick::Look => self.perform(goal, Act::Look),
                LeftClick::Nothing => return,
            },
        };
        let until = self.age + ENDED_FRAMES;
        self.pointer.ended = Some(Ended { goal, ok, until });
    }

    /// Does one act of the menu at a goal the player has reached. False when it could not be done,
    /// which is said in a line.
    fn perform(&mut self, goal: Goal, act: Act) -> bool {
        match act {
            Act::Look => {
                let text = crate::hover::look(self, goal);
                self.say_toast(text);
                true
            }
            Act::Chat => match goal {
                Goal::Person(who) if self.typed_talk() => {
                    self.open_line_to(who);
                    true
                }
                _ => self.cannot(),
            },
            Act::Do(offer) => {
                let Some(target) = self.target_of(goal) else { return self.cannot() };
                let Some(at) = self.offers(target).iter().position(|o| *o == offer) else { return self.cannot() };
                self.offer = Some(OfferMenu { target, cursor: at });
                self.press(Key::Confirm);
                true
            }
        }
    }

    fn cannot(&mut self) -> bool {
        self.say_toast("That cannot be done just now.".to_string());
        false
    }

    /// The rows a thing offers, each with whether it can be done now: a look, a chat, and the
    /// offers of its list. A way in that is shut is dimmed.
    pub(crate) fn menu_rows(&self, goal: Goal) -> Vec<(Act, bool)> {
        if matches!(goal, Goal::Tile(_)) {
            return Vec::new();
        }
        let mut rows = vec![(Act::Look, true)];
        if matches!(goal, Goal::Person(_)) && self.typed_talk() {
            rows.push((Act::Chat, true));
        }
        if let Some(target) = self.target_of(goal) {
            for offer in self.offers(target) {
                // Listening is to a talk where the player stands, not to the thing clicked.
                if offer == Offer::Listen || offer == Offer::Use(world::capabilities::Action::Look) {
                    continue;
                }
                rows.push((Act::Do(offer), self.why_not(goal, Act::Do(offer)).is_none()));
            }
        }
        rows
    }

    /// Why a row cannot be done now, in a line, or none when it can.
    pub(crate) fn why_not(&self, goal: Goal, act: Act) -> Option<String> {
        match (goal, act) {
            (Goal::Door(id), Act::Do(Offer::Enter | Offer::Intrude)) => self.shut_words(id),
            (_, Act::Do(Offer::Use(a))) => crate::objects::why(self, goal, a),
            _ => None,
        }
    }

    /// Opens the menu of the thing under the pointer. False when nothing there offers anything.
    fn open_menu(&mut self) -> bool {
        let (x, y) = (self.pointer.x, self.pointer.y);
        let Some((wx, wy)) = self.to_world(x, y) else { return false };
        let goal = self.hit(wx, wy);
        let rows = self.menu_rows(goal);
        if rows.is_empty() {
            return false;
        }
        self.held = [false; 4];
        self.pointer.menu = Some(Menu { goal, at: (x, y), rows });
        true
    }

    /// A left click while the menu is open: a row is chosen, or the menu is put away.
    fn click_menu(&mut self, x: i32, y: i32) {
        let Some(menu) = self.pointer.menu.take() else { return };
        let Some(i) = menu_row(self, &menu, x, y) else { return };
        let (act, can) = menu.rows[i];
        if !can {
            let why = self.why_not(menu.goal, act).unwrap_or_else(|| "That cannot be done just now.".to_string());
            return self.fail(menu.goal, Some(&why));
        }
        self.go_then(menu.goal, Some(act));
    }

    /// True when the player's feet may stand on a tile, outdoors or in the room.
    fn passable(&self, p: Pos) -> bool {
        self.standable(p)
    }

    /// The tiles to walk, nearest first and the start left out, to reach the
    /// goal; found by breadth first search over walkable tiles.
    pub(crate) fn plan(&self, goal: Goal) -> Option<Vec<Pos>> {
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
            return self.arrive(r.goal, r.then);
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
                None => return self.fail(r.goal, None),
            }
        }
        if r.still >= STUCK {
            return self.fail(r.goal, None);
        }
        if let Some(next) = r.path.first() {
            let dead = self.walk_speed();
            let (dx, dy) = (next.x * self.tile + self.tile / 2 - self.x, next.y * self.tile + self.tile * 3 / 4 - self.y);
            self.held = [dy < -dead, dy > dead, dx < -dead, dx > dead];
        }
        self.pointer.route = Some(r);
    }

    /// Drops any walk begun by a click, and the menu: any key puts both away.
    pub(crate) fn stop_walk(&mut self) {
        self.pointer.route = None;
        self.pointer.menu = None;
    }
}

// ---------------------------------------------------------------------------------------
// The menu on the screen.
// ---------------------------------------------------------------------------------------

/// Where the menu stands: its rectangle (x, y, w, h), the distance from its top to the first row,
/// and its title. Kept inside the world.
pub(crate) fn menu_layout(g: &Game, m: &Menu) -> ((i32, i32, i32, i32), i32, Vec<String>) {
    let title = crate::hover::under(g, m.goal).map(|(label, _)| crate::hover::capital(&label)).unwrap_or_default();
    let v = g.screen.world;
    let title = ui::wrap(&title, (v.w - 80).min(240));
    let widest = m.rows.iter().map(|r| r.0.label().chars().count() + 2).chain(title.iter().map(|l| l.chars().count())).max().unwrap_or(0) as i32;
    let w = (widest * 8 + 24).max(96);
    let top = 10 + title.len() as i32 * 12;
    let h = top + m.rows.len() as i32 * ROW + 6;
    let x = (m.at.0 + 6).clamp(v.x + 2, (v.x + v.w - w - 2).max(v.x + 2));
    let y = (m.at.1 + 6).clamp(v.y + 2, (v.y + v.h - h - 2).max(v.y + 2));
    ((x, y, w, h), top, title)
}

/// The row of the menu at a point, or none outside its rows.
pub(crate) fn menu_row(g: &Game, m: &Menu, x: i32, y: i32) -> Option<usize> {
    let (rect, top, _) = menu_layout(g, m);
    if !inside(rect, x, y) || y < rect.1 + top - 2 {
        return None;
    }
    let row = (y - rect.1 - top + 2).div_euclid(ROW);
    (0..m.rows.len() as i32).contains(&row).then_some(row as usize)
}

/// Draws the menu: the title, the rows (the one under the pointer marked, a row that cannot be
/// done now dimmed).
fn draw_menu(c: &mut Canvas, g: &Game, m: &Menu) {
    let ((x, y, w, h), top, title) = menu_layout(g, m);
    ui::panel(c, x, y, w, h);
    for (k, line) in title.iter().enumerate() {
        c.text(x + 10, y + 6 + k as i32 * 12, line, pal::INK, 1);
    }
    c.fill(x + 8, y + top - 5, w - 16, 1, pal::SHADE);
    let over = menu_row(g, m, g.pointer.x, g.pointer.y);
    for (i, (act, can)) in m.rows.iter().enumerate() {
        let ry = y + top + i as i32 * ROW;
        let color = if *can { pal::INK } else { pal::SHADE };
        if over == Some(i) {
            c.text(x + 8, ry, ">", if *can { pal::ACCENT } else { pal::SHADE }, 1);
        }
        c.text(x + 20, ry, act.label(), color, 1);
    }
}

/// Rows of the little arrow, the left pixel in the high bit.
const ARROW: [u8; 12] = [0x80, 0xC0, 0xE0, 0xF0, 0xF8, 0xFC, 0xFE, 0xF8, 0xD8, 0x8C, 0x0C, 0x06];
/// Rows of the pointing hand shown over what can be acted on: the fingertip at the third column.
const HAND: [u8; 12] = [0x30, 0x30, 0x30, 0x37, 0x3F, 0x7F, 0x7F, 0x7E, 0x7E, 0x3C, 0x3C, 0x00];

/// Draws the menu and the pointer, with a pale edge so that it shows on any ground. Over a thing
/// that can be acted on, or a row that can be chosen, the pointer is a hand.
pub fn draw(c: &mut Canvas, g: &Game) {
    let p = &g.pointer;
    if !p.shown {
        return;
    }
    if g.winter_cursor().is_none() {
        crate::hover::draw(c, g);
        if let Some(m) = &p.menu {
            draw_menu(c, g, m);
        }
    }
    let (shape, dx): (&[u8; 12], i32) = if crate::hover::actionable(g) { (&HAND, -2) } else { (&ARROW, 0) };
    for (ex, ey) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
        c.pattern(p.x + dx + ex, p.y + ey, shape, 8, 1, pal::PAPER);
    }
    c.pattern(p.x + dx, p.y, shape, 8, 1, pal::INK);
}
