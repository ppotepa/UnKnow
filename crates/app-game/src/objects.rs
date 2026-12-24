//! The use of objects (packet 6G3): what the player can do to a tree, a well, a chest, a bed, a
//! chair, a fire, a table, a gate, a door. The table of what each offers and the rule of each
//! action are `world::capabilities`; this file reads the game for what a rule asks (the axe in the
//! hands, the hour, whether the thing stands open), does the change the rule names through the
//! rules that already exist (the ledger's felling, the terrain's swing of a gate, the handle's
//! open, close, take and put), spends the time, and says the result in a line. The same actions
//! are offered by the key (E opens the small list of offers of what is in reach) and by the
//! mouse (the right-click menu), and the probe lists and performs them.

use town::item_words::ThingWords;
use crate::game::{Fix, Game, Offer, Target};
use crate::hover::{self, Piece};
use crate::pointer::Goal;
use kernel::PlaceId;
use town::handle::{self, Deed, Done};
use world::capabilities::{self as cap, Action, Change, Ctx, Object};
use world::built::FixtureKind;
use world::terrain::{Edit, MATURE};
use world::things::{At, Kind, ThingId};
use world::{PlaceKind, Pos};

/// What the player has done to objects that the world does not keep itself: the doors they shut, the hatches they
/// opened.
/// (A tree felled, a gate swung, a chest opened live in the terrain and the things.)
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Used {
    pub shut: Vec<PlaceId>,
    /// The buildings whose cellar hatch stands open.
    pub hatches: Vec<PlaceId>,
}

impl Used {
    pub(crate) fn hash_into(&self, h: &mut kernel::Hash64) {
        if !self.shut.is_empty() {
            h.u8(0xD7);
            for p in &self.shut {
                h.u32(p.0);
            }
        }
        if !self.hatches.is_empty() {
            h.u8(0xD8);
            for p in &self.hatches {
                h.u32(p.0);
            }
        }
    }
}

/// The object a piece of the street or the room is, if it is one.
fn of_piece(p: Piece) -> Option<Object> {
    Some(match p {
        Piece::Tree => Object::Tree,
        Piece::Well => Object::Well,
        Piece::Stone => Object::Stone,
        Piece::Fence => Object::Fence,
        Piece::Gate => Object::Gate,
        Piece::Stall => return None,
        Piece::Fixture(f) => match f {
            FixtureKind::Bed => Object::Bed,
            FixtureKind::Bench | FixtureKind::Chair | FixtureKind::Stool => Object::Chair,
            FixtureKind::Hearth | FixtureKind::Oven | FixtureKind::Forge => Object::Fire,
            FixtureKind::Table => Object::Table,
            // A hatch opens and shuts as a chest's lid does.
            FixtureKind::Chest | FixtureKind::Hatch => Object::Chest,
            _ => return None,
        },
    })
}

/// The object at a goal: a thing of the street or the room, or the door of a building.
pub(crate) fn object_of(g: &Game, goal: Goal) -> Option<Object> {
    match goal {
        Goal::Thing(_) | Goal::Fixture(_) => of_piece(hover::piece_at(g, goal)?),
        Goal::Door(id) if g.sim.world().place(id).kind != PlaceKind::Store => Some(Object::Door),
        _ => None,
    }
}

/// The tile of an object's goal.
fn tile_of(g: &Game, goal: Goal) -> Option<Pos> {
    match goal {
        Goal::Thing(p) => Some(p),
        Goal::Door(id) => Some(g.sim.world().place(id).entry),
        _ => None,
    }
}

/// The thing of the town that a fixture is: the town keeps the table, counter, shelf, barrel and chest things at the
/// middle of their fixtures.
pub(crate) fn thing_of(g: &Game, f: Fix) -> Option<ThingId> {
    let kind = match g.fixture(f)?.kind {
        FixtureKind::Table => Kind::Table,
        FixtureKind::Counter => Kind::Counter,
        FixtureKind::Shelf => Kind::Shelf,
        FixtureKind::Barrel => Kind::Barrel,
        FixtureKind::Chest => Kind::Chest,
        _ => return None,
    };
    let floor = g.fixture(f)?.floor;
    let things = &g.life.living()?.things;
    let here = |at: At| matches!(at, At::Floor { place, level, x, y } if (place, level) == (f.place, f.level) && floor.holds(x, y));
    things.ids().into_iter().find(|&id| things.get(id).is_some_and(|t| t.kind == kind && here(t.at)))
}

/// The thing of the town at a goal, when the goal is a fixture that holds things.
fn holder(g: &Game, goal: Goal) -> Option<ThingId> {
    match goal {
        Goal::Fixture(f) => thing_of(g, f),
        _ => None,
    }
}

/// The hatch at a goal.
fn hatch(g: &Game, goal: Goal) -> Option<Fix> {
    match goal {
        Goal::Fixture(f) => g.fixture(f).filter(|k| k.kind == FixtureKind::Hatch).map(|_| f),
        _ => None,
    }
}

/// What a rule asks of the game for this goal.
fn ctx(g: &Game, goal: Goal, o: Object) -> Ctx {
    let living = g.life.living();
    let now = g.sim.now();
    let at = tile_of(g, goal).unwrap_or(g.player_tile());
    let held = living.map(|l| l.things.held_by(g.player)).unwrap_or_default();
    let mut c = Ctx { minute: ((now.0 % kernel::GameTime::DAY) / 60) as u16, welcome: true, ..Ctx::default() };
    c.axe = living.is_some_and(|l| held.iter().any(|&id| l.things.get(id).is_some_and(|t| t.kind == Kind::Axe && t.condition > 0)));
    c.holds = !held.is_empty();
    match (o, goal) {
        (Object::Tree, _) => c.mature = living.is_some_and(|l| l.terrain.trees().iter().any(|t| t.pos == at && t.size == MATURE)),
        (Object::Door, Goal::Door(id)) => {
            c.open = !g.used.shut.contains(&id) && g.hours_shut(id).is_none();
            c.shut_by = g.hours_shut(id).map(|_| "The door is shut just now.");
        }
        (Object::Chest, _) => {
            c.open = match hatch(g, goal) {
                Some(f) => g.used.hatches.contains(&f.place),
                None => holder(g, goal).and_then(|id| living?.things.get(id)).is_some_and(|t| t.open),
            }
        }
        (Object::Gate, _) => c.open = g.sim.world().map.get(at) == world::Tile::GateOpen,
        (Object::Bed, _) => {
            c.welcome = match g.room_place() {
                // A bed of a home is the household's: the player may use it when welcomed, or when nobody is
                // there to be wronged by it.
                Some(pl) => g.sim.world().place(pl).kind != PlaceKind::Home || g.invited(pl) || g.inside(pl).is_empty(),
                None => false,
            }
        }
        (Object::Table, _) => {
            c.lies = holder(g, goal).zip(living).is_some_and(|(t, l)| !l.things.contents(t).is_empty());
        }
        _ => {}
    }
    c
}

/// The actions the key's list and the mouse's menu offer at a goal, the look first. A thing that
/// shuts or opens offers the one the state allows.
pub(crate) fn offered(g: &Game, goal: Goal) -> Vec<Action> {
    let Some(o) = object_of(g, goal) else { return Vec::new() };
    // The door of a home that is not theirs is not the player's to shut or open.
    if let Goal::Door(id) = goal {
        if g.sim.world().place(id).kind == PlaceKind::Home && !g.invited(id) {
            return Vec::new();
        }
    }
    let c = ctx(g, goal, o);
    let mut out: Vec<Action> = cap::actions(o)
        .iter()
        .copied()
        .filter(|&a| match a {
            // A door offers what undoes the player's own shutting, or the shutting of an open one.
            Action::Open if o == Object::Door => g.used.shut.contains(&door_id(goal)),
            Action::Close if o == Object::Door => c.open,
            Action::Open => !c.open,
            Action::Close => c.open,
            _ => true,
        })
        .collect();
    if o == Object::Door {
        out.retain(|a| *a != Action::Look);
    }
    out
}

fn door_id(goal: Goal) -> PlaceId {
    match goal {
        Goal::Door(id) => id,
        _ => PlaceId(u32::MAX),
    }
}

/// Why an action cannot be done now, or none when it can.
pub(crate) fn why(g: &Game, goal: Goal, a: Action) -> Option<String> {
    let o = object_of(g, goal)?;
    let c = ctx(g, goal, o);
    match cap::rule(o, a, &c) {
        Ok(_) => None,
        Err(_) if o == Object::Door && a == Action::Open => g.hours_shut(door_id(goal)).or(Some("It is open already.".to_string())),
        Err(e) => Some(e.to_string()),
    }
}

/// The goal a target of the list stands for.
fn goal_of(t: Target) -> Option<Goal> {
    match t {
        Target::Object(p) => Some(Goal::Thing(p)),
        Target::Fixture(f) => Some(Goal::Fixture(f)),
        Target::Door(id) => Some(Goal::Door(id)),
        _ => None,
    }
}

/// The offers of an object's goal as list rows.
pub(crate) fn offers(g: &Game, t: Target) -> Vec<Offer> {
    goal_of(t).map(|goal| offered(g, goal).into_iter().map(Offer::Use).collect()).unwrap_or_default()
}

/// A row of the key's list was chosen.
pub(crate) fn perform_offer(g: &mut Game, t: Target, a: Action) -> bool {
    match goal_of(t) {
        Some(goal) => perform(g, goal, a),
        None => false,
    }
}

/// Does an action at a goal the player has reached: its rule decides, the change is made through
/// the rule that exists for it, time passes, and a line says how it went. False when refused.
pub(crate) fn perform(g: &mut Game, goal: Goal, a: Action) -> bool {
    let Some(o) = object_of(g, goal) else {
        g.say_toast("That cannot be done just now.".to_string());
        return false;
    };
    if a == Action::Look {
        let text = hover::look(g, goal);
        g.say_toast(text);
        return true;
    }
    if let Some(reason) = why(g, goal, a) {
        g.say_toast(reason);
        return false;
    }
    let c = ctx(g, goal, o);
    let Ok(out) = cap::rule(o, a, &c) else { return false };
    let at = tile_of(g, goal).unwrap_or(g.player_tile());
    let mut text = out.text.to_string();
    match out.change {
        Change::None => {}
        Change::Fell => match fell(g, at) {
            Ok(wood) => {
                g.swing_until = g.anim + 40;
                text = format!("You fell the tree and take {wood} wood.");
            }
            Err(e) => {
                g.say_toast(e);
                return false;
            }
        },
        Change::Open | Change::Close => {
            let open = out.change == Change::Open;
            if let Err(e) = swing(g, goal, o, at, open) {
                g.say_toast(e);
                return false;
            }
            if hatch(g, goal).is_some() {
                text = if open { "You lift the hatch.".to_string() } else { "You shut the hatch.".to_string() };
            }
        }
        Change::Put | Change::Take => match carry(g, goal, out.change == Change::Put) {
            Ok(t) => text = t,
            Err(e) => {
                g.say_toast(e);
                return false;
            }
        },
    }
    if out.minutes > 0 {
        let seconds = u32::from(out.minutes) * 60;
        g.catch_up_town(seconds);
        let now = g.sim.now();
        text = format!("{text} It is {:02}:{:02}.", now.hour(), now.minute());
    }
    g.say_toast(text);
    true
}

/// Fells the tree at `at` with the axe in the hands: the ledger's rule. The wood comes to the hands
/// and the terrain's change reaches the simulation. Gives the wood taken.
fn fell(g: &mut Game, at: Pos) -> Result<u16, String> {
    let day = g.sim.now().day() as u32;
    let who = g.player;
    let world = g.sim.world().clone();
    let Some(l) = g.life.living_mut() else { return Err("You need an axe to fell a tree.".to_string()) };
    let Some(axe) = l.things.held_by(who).into_iter().find(|&id| l.things.get(id).is_some_and(|t| t.kind == Kind::Axe)) else {
        return Err("You need an axe to fell a tree.".to_string());
    };
    let wood = l.terrain.yield_of(at);
    match l.ledger.fell(&world, &mut l.things, &mut l.terrain, who, axe, at, day) {
        Ok(_) => {
            let terrain = l.terrain.clone();
            g.sim.set_terrain(&terrain);
            Ok(wood)
        }
        Err(_) => Err("The axe finds no hold.".to_string()),
    }
}

/// Opens or shuts a door, a chest or a gate.
fn swing(g: &mut Game, goal: Goal, o: Object, at: Pos, open: bool) -> Result<(), String> {
    match o {
        Object::Door => {
            let id = door_id(goal);
            if open {
                g.used.shut.retain(|p| *p != id);
            } else if !g.used.shut.contains(&id) {
                g.used.shut.push(id);
            }
            Ok(())
        }
        Object::Chest => {
            if let Some(f) = hatch(g, goal) {
                g.used.hatches.retain(|p| *p != f.place);
                if open {
                    g.used.hatches.push(f.place);
                }
                return Ok(());
            }
            let id = holder(g, goal).ok_or("Nothing is there.")?;
            let s = g.stand();
            let world = g.sim.world().clone();
            let l = g.life.living_mut().ok_or("Nothing is there.")?;
            let deed = if open { Deed::Open(id) } else { Deed::Close(id) };
            handle::act(&world, &mut l.things, &s, &[], &deed).map(|_| ()).map_err(|_| "You cannot reach it.".to_string())
        }
        Object::Gate => {
            let day = g.sim.now().day() as u32;
            let l = g.life.living_mut().ok_or("The gate will not move.")?;
            l.terrain.apply(Edit::Swing(at), day).map_err(|_| "The gate will not move.".to_string())?;
            let terrain = l.terrain.clone();
            g.sim.set_terrain(&terrain);
            Ok(())
        }
        _ => Ok(()),
    }
}

/// Puts the first thing in the hands on the table at a goal, or takes the first thing lying on it.
fn carry(g: &mut Game, goal: Goal, put: bool) -> Result<String, String> {
    let table = holder(g, goal).ok_or("There is no table here.")?;
    let s = g.stand();
    let who = g.player;
    let world = g.sim.world().clone();
    let l = g.life.living_mut().ok_or("There is no table here.")?;
    let (id, deed) = if put {
        let id = *l.things.held_by(who).first().ok_or("You hold nothing to put down.")?;
        (id, Deed::Put(id, At::On(table)))
    } else {
        let id = *l.things.contents(table).first().ok_or("Nothing is on it.")?;
        let qty = l.things.get(id).map_or(1, |t| t.qty);
        (id, Deed::Take(id, qty))
    };
    let kind = l.things.get(id).map_or("thing", |t| t.kind.name());
    match handle::act(&world, &mut l.things, &s, &[], &deed) {
        Ok(Done::Moved { .. }) if put => Ok(format!("You put the {kind} on the table.")),
        Ok(Done::Moved { .. }) => Ok(format!("You take the {kind} from the table.")),
        Ok(_) => Ok(String::new()),
        Err(_) => Err(if put { "It does not stay on the table.".to_string() } else { "It is not yours to take.".to_string() }),
    }
}

/// The probe's lines for the object in reach: `object NAME`, then `action N LABEL ok|dimmed: why`.
#[cfg_attr(not(feature = "probe"), allow(dead_code))]
pub(crate) fn probe_lines(g: &Game) -> Vec<String> {
    let Some(goal) = in_reach(g) else { return Vec::new() };
    let Some(o) = object_of(g, goal) else { return Vec::new() };
    let mut out = vec![format!("object {}", o.name())];
    let mut rows = vec![Action::Look];
    rows.extend(offered(g, goal).into_iter().filter(|a| *a != Action::Look));
    for (i, a) in rows.into_iter().enumerate() {
        let how = match why(g, goal, a) {
            None => "ok".to_string(),
            Some(w) => format!("dimmed: {w}"),
        };
        out.push(format!("action {} {} {how}", i + 1, a.label()));
    }
    out
}

/// The probe's `act NAME`: performs the action the word names on the object in reach.
#[cfg_attr(not(feature = "probe"), allow(dead_code))]
pub(crate) fn do_named(g: &mut Game, word: &str) -> Result<String, String> {
    let open = g.offer.as_ref().and_then(|m| goal_of(m.target));
    let goal = match open {
        Some(goal) => {
            g.offer = None;
            goal
        }
        None => in_reach(g).ok_or("nothing in reach to act on")?,
    };
    let o = object_of(g, goal).ok_or("nothing in reach offers actions")?;
    let a = Action::named(word).ok_or_else(|| format!("unknown action {word}"))?;
    if a != Action::Look && !offered(g, goal).contains(&a) {
        return Err(format!("the {} does not offer {}", o.name(), a.label()));
    }
    let ok = perform(g, goal, a);
    Ok(format!("{} {} {}", if ok { "done" } else { "refused" }, o.name(), a.label().to_ascii_lowercase()))
}

/// The object the player can act on now: the door at hand, else the thing faced or beside them
/// that offers more than a look.
pub(crate) fn in_reach(g: &Game) -> Option<Goal> {
    if g.busy() {
        return None;
    }
    if let Some(Target::Door(id)) = g.target() {
        return Some(Goal::Door(id)).filter(|&goal| !offered(g, goal).is_empty());
    }
    if g.indoors() {
        return g.fixtures_by_hand().into_iter().map(Goal::Fixture).find(|&goal| offered(g, goal).len() > 1);
    }
    let here = g.player_tile();
    let (fx, fy) = crate::game::step_of(g.facing);
    let ahead = Pos::new(here.x + fx, here.y + fy);
    let near = [(0, -1), (0, 1), (-1, 0), (1, 0)].into_iter().map(|(dx, dy)| Pos::new(here.x + dx, here.y + dy));
    std::iter::once(ahead).chain(near).map(Goal::Thing).find(|&goal| offered(g, goal).len() > 1)
}

/// A probe aid: an axe in the player's hands, from the living world's things. The player owns none
/// otherwise; the town's ledger is not told, so a day-end balance of a probe run that grants one
/// is not meant to hold.
#[cfg_attr(not(feature = "probe"), allow(dead_code))]
pub(crate) fn grant_axe(g: &mut Game) -> Result<(), String> {
    let who = g.player;
    let l = g.life.living_mut().ok_or("the living world is off; start with --living on")?;
    l.things.spawn(Kind::Axe, At::Held(who), 1, world::things::Owner::Person(who)).map(|_| ()).map_err(|e| format!("{e:?}"))
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod reach_tests {
    use super::*;
    use crate::pointer::Act;
    use platform::Key;
    use world::Tile;

    fn game() -> Game {
        let mut g = crate::session(&crate::parse_options(&["--seed".to_string(), "1".to_string()]), false);
        g.screen = crate::screen::Screen::from_table_at(crate::screen::TABLE, 960, 540).unwrap();
        g.sim.advance(8 * 3600);
        g
    }

    /// The key and the mouse offer a tree's actions alike, and a row chosen by the key is done.
    #[test]
    fn the_key_and_the_menu_offer_the_same_actions_and_both_perform() {
        let mut g = game();
        let map = &g.sim.world().map;
        let tree = (0..map.size()).flat_map(|y| (0..map.size()).map(move |x| Pos::new(x, y))).find(|&p| map.get(p) == Tile::Tree && g.standable(Pos::new(p.x, p.y + 1))).unwrap();
        let stand = Pos::new(tree.x, tree.y + 1);
        g.place_player(&format!("{},{}", stand.x, stand.y));
        g.facing = sim::Facing::Up;
        g.step();
        let goal = Goal::Thing(tree);
        assert_eq!(in_reach(&g), Some(goal));
        // The mouse's menu: a look, then the actions.
        let rows: Vec<Act> = g.menu_rows(goal).into_iter().map(|r| r.0).collect();
        assert_eq!(rows, vec![Act::Look, Act::Do(Offer::Use(Action::Fell))]);
        // The key's list: the same, look first.
        g.press(Key::Confirm);
        let menu = g.offer.as_ref().expect("E opens the list of the tree");
        assert_eq!(menu.target, Target::Object(tree));
        assert_eq!(g.offers(Target::Object(tree)), vec![Offer::Use(Action::Look), Offer::Use(Action::Fell)]);
        // Choosing Fell without an axe says why, as a dimmed row of the menu does.
        g.press(Key::Down);
        g.press(Key::Confirm);
        assert_eq!(g.toast.as_ref().map(|t| t.0.as_str()), Some("You need an axe to fell a tree."));
        assert_eq!(g.why_not(goal, Act::Do(Offer::Use(Action::Fell))).as_deref(), Some("You need an axe to fell a tree."));
        // With an axe the same row is done.
        grant_axe(&mut g).unwrap();
        g.press(Key::Confirm);
        g.press(Key::Down);
        g.press(Key::Confirm);
        assert!(g.toast.as_ref().is_some_and(|t| t.0.starts_with("You fell the tree")), "{:?}", g.toast);
        assert_eq!(g.sim.world().map.get(tree), Tile::Dirt);
    }
}

#[cfg(test)]
mod requirement_18 {
    use super::*;
    use world::capabilities::OBJECTS;

    /// Every object of the table has a rule that does something for some state of the player and the
    /// thing; the kinds the town has are offered and performed in the tests of `tests` above (tree,
    /// door, chest, bed, chair, well, fire, table, gate); a stone and a fence offer a look.
    #[test]
    fn every_object_of_requirement_18_offers_its_actions() {
        let rich = Ctx { axe: true, mature: true, minute: 22 * 60, open: false, shut_by: None, welcome: true, holds: true, lies: true };
        for o in OBJECTS {
            let acts = cap::actions(o);
            assert!(!acts.is_empty() && acts[0] == Action::Look, "{}", o.name());
            let doable = acts.iter().filter(|&&a| cap::rule(o, a, &rich).is_ok() || cap::rule(o, a, &Ctx { open: true, ..rich }).is_ok()).count();
            assert_eq!(doable, acts.len(), "{}: an action offered that no state allows", o.name());
        }
        let mut g = crate::session(&crate::parse_options(&["--seed".to_string(), "1".to_string()]), false);
        g.screen = crate::screen::Screen::from_table_at(crate::screen::TABLE, 960, 540).unwrap();
        let map = g.sim.world().map.clone();
        let all = |t: world::Tile| (0..map.size()).flat_map(|y| (0..map.size()).map(move |x| Pos::new(x, y))).find(|&p| map.get(p) == t);
        for (tile, want) in [(world::Tile::Rock, Object::Stone), (world::Tile::Fence, Object::Fence)] {
            if let Some(p) = all(tile) {
                assert_eq!(object_of(&g, Goal::Thing(p)), Some(want));
                assert_eq!(offered(&g, Goal::Thing(p)), vec![Action::Look]);
                assert!(perform(&mut g, Goal::Thing(p), Action::Look));
                assert!(g.toast.as_ref().is_some_and(|t| !t.0.is_empty()));
            }
        }
    }
}
