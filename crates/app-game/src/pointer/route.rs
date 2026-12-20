//! The walk a click begins: the click on the world, the goal, the route and the arrival.

use super::*;

impl Game {
    /// A click on the street or in the room: walk to what is under it.
    pub(super) fn click_world(&mut self, x: i32, y: i32) {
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
    pub(super) fn fail(&mut self, goal: Goal, why: Option<&str>) {
        if matches!(goal, Goal::Tile(_)) {
            return;
        }
        if let Some(why) = why {
            self.say_toast(why.to_string());
        }
        self.pointer.ended = Some(crate::pointer::Ended { goal, ok: false, until: self.age + ENDED_FRAMES });
    }

    /// The tile a walk heads for, and how many steps from it still count as there.
    pub(super) fn goal_tile(&self, goal: Goal) -> Option<(Pos, u32)> {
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
    pub(super) fn arrived(&self, goal: Goal) -> bool {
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
    pub(super) fn arrive(&mut self, goal: Goal, then: Option<Act>) {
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
    pub(super) fn perform(&mut self, goal: Goal, act: Act) -> bool {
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

    pub(super) fn cannot(&mut self) -> bool {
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
    pub(super) fn open_menu(&mut self) -> bool {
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

    /// True when the player's feet may stand on a tile, outdoors or in the room.
    pub(super) fn passable(&self, p: Pos) -> bool {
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
