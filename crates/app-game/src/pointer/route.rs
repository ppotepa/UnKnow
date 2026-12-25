//! The walk a click begins: the click on the world, the goal, the route and the arrival.
//!
//! What a click on the world reads: the picture last painted (`view::project::pick`), so it is for what the eye sees
//! there, as the painter has it by then. It is not read from the world's geometry. While there is no picture to read,
//! before the first one and in the dark of a passage, a click on the world (left or right) is not lost: it is kept
//! (`Pointer::pending`), the newest one only, and answered in the first frame of the walk that has a picture, at the
//! pixel it was made. A key, or a later click, puts it away; so does a talk, a list or a menu that is open by then.

use super::*;
use world::built::{units_of_tile, FixtureKind, UNIT};

/// What is said when a walk cannot be made.
const NO_WAY: &str = "There is no way there.";

impl Game {
    /// The free floor behind a door between two rooms, as seen from where the player stands.
    pub(crate) fn beyond(&self, level: i8, opening: usize) -> Option<Cell> {
        let r = self.building()?.level(level)?.openings.get(opening)?.cells.in_units();
        let mid = ((r.x0 + r.x1) / 2, (r.y0 + r.y1) / 2);
        // the wall runs along the longer side of the opening, or of its cells when it is square: both ways are asked
        let half = |a: i32| a / 2 + UNIT * 3 / 8;
        let sides = [(half(r.width()), 0), (-half(r.width()), 0), (0, half(r.height())), (0, -half(r.height()))];
        let free = sides.into_iter().filter_map(|(dx, dy)| self.cell_near(level, (mid.0 + dx, mid.1 + dy), i64::from(UNIT) * 3 / 10));
        let far = |c: &Cell| {
            let (x, y) = c.middle();
            (i64::from(x - self.x).pow(2) + i64::from(y - self.y).pow(2), *c)
        };
        free.max_by_key(far)
    }

    /// True when there is a picture of the world for a click to be read from.
    pub(super) fn pictured(&self) -> bool {
        self.stage.is_some() && !crate::view::waiting(self)
    }

    /// Keeps a click on the world that has no picture to be read from. False when there is one, or the point is not
    /// of the world.
    pub(super) fn keep_click(&mut self, x: i32, y: i32, right: bool, event: Option<EventId>) -> bool {
        if self.pictured() || !self.screen.world.contains(x, y) {
            return false;
        }
        self.pointer.pending = Some(Pending { x, y, right, event });
        true
    }

    /// A left click that reached the world: a pile, a piece of furniture, else a walk.
    pub(super) fn click_scene(&mut self, x: i32, y: i32) {
        // A pile of what was dropped, within reach, is picked up; a table, counter or shelf in a room shows what the
        // character sees on it.
        if !self.click_pile(x, y) && !crate::side::say::click_furniture(self, x, y) {
            self.click_world(x, y);
        }
    }

    /// Answers the click kept for want of a picture, once there is one.
    fn answer_pending(&mut self) {
        if !self.pictured() {
            return;
        }
        let Some(p) = self.pointer.pending.take() else { return };
        if self.busy() || self.offer.is_some() || self.pointer.menu.is_some() {
            return;
        }
        self.journal.open(p.event);
        if !p.right {
            self.click_scene(p.x, p.y);
        } else if !self.open_menu(p.x, p.y) {
            self.pointer.route = None;
            self.held = [false; 4];
        }
        self.journal.close(p.event);
    }

    /// A click on the street or in the room: walk to what is under it.
    fn click_world(&mut self, x: i32, y: i32) {
        if let Some(goal) = crate::view::project::pick(self, x, y) {
            self.go_then(goal, None);
        }
    }

    /// Walks to a goal and acts there: at once when the player is there already. `then` none is
    /// what a left click does (the list of offers). A walk that cannot be made says so.
    pub(crate) fn go_then(&mut self, goal: Goal, then: Option<Act>) {
        self.held = [false; 4];
        self.pointer.route = None;
        if then == Some(Act::Look) {
            return self.arrive(goal, then);
        }
        // Through a door between two rooms one walks to the floor behind it.
        let goal = match goal {
            Goal::Way(level, opening) => match self.beyond(level, opening) {
                Some(c) => Goal::Cell(level, c),
                None => return self.fail(goal, Some(NO_WAY)),
            },
            _ => goal,
        };
        if self.arrived(goal) {
            self.arrive(goal, then);
        } else if let Some(path) = self.plan(goal) {
            let route = Route { goal, path, planned: self.age, place: self.room_place(), last: (self.x, self.y), still: 0, then };
            self.pointer.route = Some(route);
        } else {
            self.fail(goal, Some(NO_WAY));
        }
    }

    /// An act that did not happen: its mark says so, and a line when there is one to say.
    pub(super) fn fail(&mut self, goal: Goal, why: Option<&str>) {
        if matches!(goal, Goal::Tile(_) | Goal::Cell(..)) {
            return;
        }
        if let Some(why) = why {
            self.say_toast(why.to_string());
        }
        self.pointer.ended = Some(crate::pointer::Ended { goal, ok: false, until: self.age + ENDED_FRAMES });
    }

    /// The tile a goal is at: a person's and a beast's own, a door's in the wall, a piece of furniture's middle. None
    /// for a goal that is gone.
    pub(crate) fn goal_at(&self, goal: Goal) -> Option<Pos> {
        let under = |x: i32, y: i32| Pos::new(x.div_euclid(UNIT), y.div_euclid(UNIT));
        Some(match goal {
            Goal::Person(p) => self.tile_of(p),
            Goal::Beast(i) => self.beasts.get(i)?.at,
            Goal::Door(id) => self.sim.world().place(id).entry,
            Goal::Board => self.board.at,
            Goal::Exit => self.building()?.door.tile(),
            Goal::Way(level, opening) => {
                let r = self.building()?.level(level)?.openings.get(opening)?.cells;
                Cell::new((r.x0 + r.x1) / 2, (r.y0 + r.y1) / 2).tile()
            }
            Goal::Thing(p) | Goal::Tile(p) => p,
            Goal::Cell(_, c) => c.tile(),
            Goal::Fixture(f) => {
                let f = self.fixture(f)?.floor;
                under((f.x0 + f.x1) / 2, (f.y0 + f.y1) / 2)
            }
        })
    }

    /// The tile of the street before a place: the step before the door of its building, else its entry.
    pub(crate) fn front_of(&self, place: PlaceId) -> Pos {
        let world = self.sim.world();
        world.building(place).map_or(world.place(place).entry, |b| b.step)
    }

    /// The tile of the street a walk heads for, and how many steps from it still count as there.
    fn goal_tile(&self, goal: Goal) -> Option<(Pos, u32)> {
        let slack = match goal {
            // a door is walked to from before it
            Goal::Door(id) => return Some((self.front_of(id), 0)),
            Goal::Person(_) | Goal::Beast(_) | Goal::Board | Goal::Thing(_) => 1,
            Goal::Tile(_) => 0,
            Goal::Exit | Goal::Way(..) | Goal::Cell(..) | Goal::Fixture(_) => return None,
        };
        Some((self.goal_at(goal)?, slack))
    }

    /// The cells of the building a walk may end on, the best first.
    fn goal_cells(&self, goal: Goal) -> Vec<(i8, Cell)> {
        let Some(b) = self.building() else { return Vec::new() };
        match goal {
            Goal::Exit => vec![(0, b.door)],
            Goal::Cell(level, c) => vec![(level, c)],
            Goal::Person(p) => {
                let body = &self.sim.bodies()[p.index()];
                let level = body.floor.level();
                self.cell_near(level, (body.x, body.y), 2 * i64::from(UNIT)).map(|c| (level, c)).into_iter().collect()
            }
            Goal::Fixture(at) => {
                let Some((level, f)) = b.level(at.level).and_then(|l| Some((l, l.fixtures.get(at.nr)?))) else { return Vec::new() };
                if matches!(f.kind, FixtureKind::Stairs | FixtureKind::Hatch) {
                    let ends = b.links_of(at.level).map(|l| l.0);
                    return ends.min_by_key(|c| f.floor.apart2(c.middle().0, c.middle().1)).map(|c| (at.level, c)).into_iter().collect();
                }
                let used = level.stations.iter().filter(|s| usize::from(s.fixture) == at.nr).map(|s| (at.level, s.stand));
                let mid = ((f.floor.x0 + f.floor.x1) / 2, (f.floor.y0 + f.floor.y1) / 2);
                used.chain(self.cell_near(at.level, mid, 3 * i64::from(UNIT)).map(|c| (at.level, c))).collect()
            }
            _ => Vec::new(),
        }
    }

    /// True when the player is where the walk was for.
    pub(crate) fn arrived(&self, goal: Goal) -> bool {
        let here = (self.floor.level(), Cell::of(self.x, self.y));
        match goal {
            Goal::Person(p) => self.close_by(p).is_some(),
            Goal::Exit => self.at_way_out(),
            Goal::Cell(level, c) => self.indoors() && here == (level, c),
            Goal::Fixture(at) => match self.fixture(at).map(|f| f.kind) {
                Some(FixtureKind::Stairs | FixtureKind::Hatch) => self.goal_cells(goal).contains(&here),
                _ => self.by_fixture(at),
            },
            _ if self.indoors() => false,
            Goal::Beast(i) => self.beasts.get(i).is_some_and(|b| b.alive && b.at.steps_to(self.player_tile()) <= 1),
            _ => self.goal_tile(goal).is_some_and(|(t, slack)| t.steps_to(self.player_tile()) <= slack),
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
            Goal::Thing(p) if world.map.get(p) == world::Tile::Stall && self.keeper(Target::Stall(p)).is_some() => Target::Stall(p),
            Goal::Thing(p) if crate::objects::object_of(self, goal).is_some() => Target::Object(p),
            Goal::Fixture(f) if crate::objects::object_of(self, goal).is_some() => Target::Fixture(f),
            Goal::Thing(_) | Goal::Tile(_) | Goal::Cell(..) | Goal::Way(..) | Goal::Fixture(_) => return None,
        })
    }

    /// What a left click on a goal does with no act chosen: through a door that stands open to all, the list of offers, else a chat, else
    /// a look at a thing, else nothing. The probe's `click` answers with the same rule.
    pub(crate) fn left_click_act(&self, goal: Goal) -> LeftClick {
        match self.target_of(goal) {
            Some(Target::Exit) => LeftClick::Through,
            Some(Target::Door(id) | Target::Store(id)) if self.public_open(id) && self.shut_words(id).is_none() => LeftClick::Through,
            // In typed speech a click on a person talks to them, as E does.
            _ if matches!(goal, Goal::Person(_)) && self.typed_talk() => LeftClick::Chat,
            Some(t) if !matches!(t, Target::Object(_) | Target::Fixture(_)) && !self.offers(t).is_empty() => LeftClick::List(t),
            _ if matches!(goal, Goal::Thing(_) | Goal::Fixture(_)) => LeftClick::Look,
            _ => LeftClick::Nothing,
        }
    }

    /// The player is there: what was asked for is done (a left click opens what the place
    /// offers, or looks at what offers nothing), and the thing's mark says how it went.
    pub(super) fn arrive(&mut self, goal: Goal, then: Option<Act>) {
        if matches!(goal, Goal::Tile(_) | Goal::Cell(..)) {
            return;
        }
        self.held = [false; 4];
        self.walked = 0;
        // Who walks up to stairs or to an open hatch goes on over them.
        let over = matches!(goal, Goal::Fixture(at) if self.fixture(at).is_some_and(|f| matches!(f.kind, FixtureKind::Stairs | FixtureKind::Hatch)));
        if over && then.is_none() && self.go_over() {
            return;
        }
        let ok = match then {
            Some(act) => self.perform(goal, act),
            None => match self.left_click_act(goal) {
                // the mark of the door is on its other side now
                LeftClick::Through => return if let Goal::Door(id) = goal { self.enter(id) } else { self.leave() },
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
    pub(super) fn perform(&mut self, goal: Goal, act: Act) -> bool {
        match act {
            Act::Look => {
                let text = crate::hover::look(self, goal);
                self.say_toast(text);
                true
            }
            Act::Chat => match goal {
                Goal::Person(who) if self.typed_talk() => {
                    self.talk_to(who);
                    true
                }
                _ => self.cannot(),
            },
            Act::Browse | Act::Trade | Act::Offer => match goal {
                Goal::Person(who) => {
                    self.bubbles.retain(|b| b.who != who);
                    self.begin_trade(who);
                    if act == Act::Offer {
                        self.say_toast("Choose one of your things to offer.".to_string());
                    }
                    self.conv.is_some()
                }
                _ => self.cannot(),
            },
            Act::AskWork => match goal {
                Goal::Person(who) if self.typed_talk() => {
                    self.open_line_to(who);
                    self.say_toast("Ask them what work there is.".to_string());
                    true
                }
                Goal::Person(who) => {
                    // The talk's first menu lists the requests this person answers for.
                    self.begin_menu_talk(who);
                    if let Some(c) = self.conv.as_mut() {
                        c.cursor = crate::converse::GROUPS.len();
                    }
                    self.conv.is_some()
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

    pub(super) fn cannot(&mut self) -> bool {
        self.say_toast("That cannot be done just now.".to_string());
        false
    }

    /// The rows a thing offers, each with whether it can be done now: a look, a chat, and the
    /// offers of its list. A way in that is shut is dimmed.
    #[allow(dead_code)]
    pub(crate) fn menu_rows(&self, goal: Goal) -> Vec<(Act, bool)> {
        self.menu_lines(goal).into_iter().map(|(act, can, _)| (act, can)).collect()
    }

    /// The rows of a thing's menu with the note shown beside each ("6 items"). A person's rows come from
    /// `town::interaction::available`: the base rows, and browse, trade, work and offer when they exist.
    pub(crate) fn menu_lines(&self, goal: Goal) -> Vec<(Act, bool, String)> {
        if matches!(goal, Goal::Tile(_) | Goal::Cell(..)) {
            return Vec::new();
        }
        // A person's menu starts with Talk (the typed line, greeted), then Look.
        let mut rows = Vec::new();
        if matches!(goal, Goal::Person(_)) && self.typed_talk() {
            rows.push((Act::Chat, true, String::new()));
        }
        rows.push((Act::Look, true, String::new()));
        if let Goal::Person(p) = goal {
            for a in town::interaction::available(&self.sim, &self.soc, &self.board, &self.life, self.player, p) {
                use town::interaction::InteractionKind as K;
                // One who has turned away from the visitor does not deal: no row that opens a trade.
                if matches!(a.kind, K::BrowseWares | K::Trade | K::OfferItem) && self.life.shuns(p, self.player, self.sim.now()) {
                    continue;
                }
                let (act, note) = match a.kind {
                    K::BrowseWares => (Act::Browse, if a.count == 1 { "1 item".to_string() } else { format!("{} items", a.count) }),
                    K::Trade => (Act::Trade, String::new()),
                    K::AskForWork => (Act::AskWork, format!("{} available", a.count)),
                    K::OfferItem => (Act::Offer, format!("{} wanted", a.count)),
                    // Talk and a look are the rows above; the way and what is known are not built yet.
                    K::Talk | K::Inspect | K::AskDirections | K::KnownInfo => continue,
                };
                rows.push((act, a.enabled, note));
            }
        }
        if let Some(target) = self.target_of(goal) {
            for offer in self.offers(target) {
                // Listening is to a talk where the player stands, not to the thing clicked.
                if offer == Offer::Listen || offer == Offer::Use(world::capabilities::Action::Look) {
                    continue;
                }
                // In typed speech Talk is the first row above.
                if offer == Offer::Talk && rows.iter().any(|r| r.0 == Act::Chat) {
                    continue;
                }
                // A person's trade is the Trade row above.
                if offer == Offer::Trade && rows.iter().any(|r| r.0 == Act::Trade) {
                    continue;
                }
                rows.push((Act::Do(offer), self.why_not(goal, Act::Do(offer)).is_none(), String::new()));
            }
        }
        rows
    }

    /// Why a row cannot be done now, in a line, or none when it can.
    pub(crate) fn why_not(&self, goal: Goal, act: Act) -> Option<String> {
        match (goal, act) {
            (Goal::Door(id), Act::Do(Offer::Enter | Offer::Intrude)) => self.shut_words(id),
            (_, Act::Do(Offer::Use(a))) => crate::objects::why(self, goal, a),
            (Goal::Person(p), Act::Browse | Act::Trade | Act::AskWork | Act::Offer) => {
                use town::interaction::InteractionKind as K;
                let kind = match act {
                    Act::Browse => K::BrowseWares,
                    Act::Trade => K::Trade,
                    Act::AskWork => K::AskForWork,
                    _ => K::OfferItem,
                };
                town::interaction::available(&self.sim, &self.soc, &self.board, &self.life, self.player, p).into_iter().find(|a| a.kind == kind).and_then(|a| a.why_not).map(str::to_string)
            }
            _ => None,
        }
    }

    /// Opens the menu of the thing at a pixel of the frame. False when nothing there offers anything.
    pub(super) fn open_menu(&mut self, x: i32, y: i32) -> bool {
        let Some(goal) = crate::view::project::pick(self, x, y) else { return false };
        let lines = self.menu_lines(goal);
        if lines.is_empty() {
            return false;
        }
        self.held = [false; 4];
        let rows = lines.iter().map(|l| (l.0, l.1)).collect();
        let notes = lines.into_iter().map(|l| l.2).collect();
        self.pointer.menu = Some(Menu { goal, at: (x, y), rows, notes });
        true
    }

    /// A left click while the menu is open: a row is chosen, or the menu is put away.
    pub(super) fn click_menu(&mut self, x: i32, y: i32) {
        let Some(menu) = self.pointer.menu.take() else { return };
        let Some(i) = menu_row(self, &menu, x, y) else { return };
        let (act, can) = menu.rows[i];
        if !can {
            let why = self.why_not(menu.goal, act).unwrap_or_else(|| "That cannot be done just now.".to_string());
            return self.fail(menu.goal, Some(&why));
        }
        self.go_then(menu.goal, Some(act));
    }

    /// What to walk to reach the goal, nearest first and the start left out: over the tiles of the street, or over the
    /// cells and the stairs of the building the player is in.
    pub(crate) fn plan(&mut self, goal: Goal) -> Option<Vec<Step>> {
        if self.indoors() {
            let way = self.goal_cells(goal).into_iter().find_map(|to| self.way_inside(to))?;
            return Some(way.into_iter().map(|(level, c)| (level, c.middle().0, c.middle().1)).collect());
        }
        let way = self.plan_tiles(goal)?;
        Some(way.into_iter().map(|p| (0, units_of_tile(p).0, units_of_tile(p).1)).collect())
    }

    /// The tiles to walk on the street, over those feet may stand on.
    fn plan_tiles(&self, goal: Goal) -> Option<Vec<Pos>> {
        let (target, slack) = self.goal_tile(goal)?;
        let order = [(0, -1), (0, 1), (-1, 0), (1, 0)];
        sim::Sim::search(self.player_tile(), SEARCH, order, |p| self.standable(p), |p| p.steps_to(target) <= slack)
    }

    /// True when the player is on the tile or the cell of a step.
    fn on_step(&self, (level, x, y): Step) -> bool {
        match self.indoors() {
            true => (level, Cell::of(x, y)) == (self.floor.level(), Cell::of(self.x, self.y)),
            false => self.player_tile() == Pos::new(x.div_euclid(UNIT), y.div_euclid(UNIT)),
        }
    }

    /// One frame of a walk begun by a click: holds the direction keys toward
    /// the next step of the path, or acts on arrival.
    pub(crate) fn follow_route(&mut self) {
        self.answer_pending();
        let Some(mut r) = self.pointer.route.take() else { return };
        self.held = [false; 4];
        if r.place != self.room_place() {
            return;
        }
        if self.arrived(r.goal) {
            return self.arrive(r.goal, r.then);
        }
        r.still = if (self.x, self.y) == r.last { r.still + 1 } else { 0 };
        r.last = (self.x, self.y);
        while r.path.first().is_some_and(|&s| self.on_step(s)) {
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
        if let Some(&(level, x, y)) = r.path.first() {
            if level != self.floor.level() {
                // The next step is the other end of the stairs the player stands at.
                if !self.go_over() {
                    return self.fail(r.goal, None);
                }
            } else {
                let dead = self.walk_speed();
                let (dx, dy) = (x - self.x, y - self.y);
                self.held = [dy < -dead, dy > dead, dx < -dead, dx > dead];
            }
        }
        self.pointer.route = Some(r);
    }

    /// Drops any walk begun by a click, with the direction it held, and the menu: any key puts both away.
    pub(crate) fn stop_walk(&mut self) {
        if self.pointer.route.take().is_some() {
            self.held = [false; 4];
        }
        self.pointer.menu = None;
        self.pointer.pending = None;
    }
}
