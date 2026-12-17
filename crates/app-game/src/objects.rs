//! The use of objects (packet 6G3): what the player can do to a tree, a well, a chest, a bed, a
//! chair, a fire, a table, a gate, a door. The table of what each offers and the rule of each
//! action are `world::capabilities`; this file reads the game for what a rule asks (the axe in the
//! hands, the hour, whether the thing stands open), does the change the rule names through the
//! rules that already exist (the ledger's felling, the terrain's swing of a gate, the handle's
//! open, close, take and put), spends the time, and says the result in a line. The same actions
//! are offered by the key (E opens the small list of offers of what is in reach) and by the
//! mouse (the right-click menu), and the probe lists and performs them.

use crate::game::{Game, Offer, Target};
use crate::hover::{self, Piece};
use crate::pointer::Goal;
use kernel::PlaceId;
use town::handle::{self, Deed, Done, Stand};
use world::capabilities::{self as cap, Action, Change, Ctx, Object};
use world::rooms::Furn;
use world::terrain::{Edit, MATURE};
use world::things::{At, Kind, ThingId};
use world::{PlaceKind, Pos};

/// What the player has done to objects that the world does not keep itself: the doors they shut.
/// (A tree felled, a gate swung, a chest opened live in the terrain and the things.)
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Used {
    pub shut: Vec<PlaceId>,
}

impl Used {
    pub(crate) fn hash_into(&self, h: &mut kernel::Hash64) {
        if !self.shut.is_empty() {
            h.u8(0xD7);
            for p in &self.shut {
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
        Piece::Chest => Object::Chest,
        Piece::Stall => return None,
        Piece::Furn(f) => match f {
            Furn::Bed => Object::Bed,
            Furn::Bench => Object::Chair,
            Furn::Hearth => Object::Fire,
            Furn::Table => Object::Table,
            _ => return None,
        },
    })
}

/// The object at a goal: a thing of the street or the room, or the door of a building.
pub(crate) fn object_of(g: &Game, goal: Goal) -> Option<Object> {
    match goal {
        Goal::Thing(p) => of_piece(hover::piece(g, p)?),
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

/// The chest lying at a tile of the player's room, if the living world has one.
pub(crate) fn chest_at(g: &Game, p: Pos) -> Option<ThingId> {
    let room = g.room.as_ref()?;
    let things = &g.life.living()?.things;
    things.ids().into_iter().find(|&id| things.get(id).is_some_and(|t| t.kind == Kind::Chest && t.at == At::Room(room.place, p)))
}

/// The table thing of the room that the table of the room's plan at `p` stands for (the nth table
/// of the plan is the nth table thing, as a look at it counts).
fn table_at(g: &Game, p: Pos) -> Option<ThingId> {
    let room = g.room.as_ref()?;
    let things = &g.life.living()?.things;
    let same: Vec<Pos> = room.things.iter().filter(|t| t.0 == Furn::Table).map(|t| t.1).collect();
    let nth = same.iter().position(|&q| q == p)?;
    let here: Vec<ThingId> = things.ids().into_iter().filter(|&id| things.get(id).is_some_and(|t| t.kind == Kind::Table && matches!(t.at, At::Room(pl, _) if pl == room.place))).collect();
    (!here.is_empty()).then(|| here[nth % here.len()])
}

fn stand(g: &Game) -> Stand {
    Stand { who: g.player, place: g.room_place(), tile: g.player_tile() }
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
        (Object::Chest, _) => c.open = chest_at(g, at).and_then(|id| living?.things.get(id)).is_some_and(|t| t.open),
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
            c.lies = table_at(g, at).zip(living).is_some_and(|(t, l)| !l.things.contents(t).is_empty());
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
                text = format!("You fell the tree and take {wood} wood.");
                // The swing of the axe is the figure's chop, turned to the tree, for 48 frames.
                let me = g.player_tile();
                let (dx, dy) = (at.x - me.x, at.y - me.y);
                let turn = if dx.abs() > dy.abs() {
                    if dx < 0 { sim::Facing::Left } else { sim::Facing::Right }
                } else if dy < 0 {
                    sim::Facing::Up
                } else {
                    sim::Facing::Down
                };
                g.chop = Some((g.anim, turn));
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
        }
        Change::Put | Change::Take => match carry(g, at, out.change == Change::Put) {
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
            let id = chest_at(g, at).ok_or("Nothing is there.")?;
            let s = stand(g);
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

/// Puts the first thing in the hands on the table at `at`, or takes the first thing lying on it.
fn carry(g: &mut Game, at: Pos, put: bool) -> Result<String, String> {
    let table = table_at(g, at).ok_or("There is no table here.")?;
    let s = stand(g);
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
    let here = g.player_tile();
    let (fx, fy) = match g.facing {
        sim::Facing::Up => (0, -1),
        sim::Facing::Down => (0, 1),
        sim::Facing::Left => (-1, 0),
        sim::Facing::Right => (1, 0),
    };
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
mod tests {
    use super::*;
    use crate::screen::Screen;
    use world::Tile;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|a| a.to_string()).collect()
    }

    fn game() -> Game {
        let mut g = crate::session(&crate::parse_options(&args(&["--seed", "1"])), false);
        g.screen = Screen::from_table_at(crate::screen::TABLE, 960, 540).unwrap();
        g.sim.advance(8 * 3600);
        assert!(g.life.living().is_some(), "the living world is on by default");
        g
    }

    fn toast(g: &Game) -> String {
        g.toast.as_ref().map(|t| t.0.clone()).unwrap_or_default()
    }

    fn tile_of_kind(g: &Game, kind: Tile) -> Pos {
        let map = &g.sim.world().map;
        (0..map.size()).flat_map(|y| (0..map.size()).map(move |x| Pos::new(x, y))).find(|&p| map.get(p) == kind).expect("a tile of the kind")
    }

    fn held_kinds(g: &Game) -> Vec<Kind> {
        let l = g.life.living().unwrap();
        l.things.held_by(g.player).into_iter().filter_map(|id| l.things.get(id)).map(|t| t.kind).collect()
    }

    #[test]
    fn every_listed_kind_is_an_object_the_game_can_name() {
        // The table has all thirteen; the street and the rooms are mapped to eleven of them (a bush and a
        // flower have no tile in the town yet).
        let placed = [Object::Tree, Object::Stone, Object::Door, Object::Chest, Object::Bed, Object::Chair, Object::Well, Object::Fire, Object::Table, Object::Fence, Object::Gate];
        for o in placed {
            assert!(cap::OBJECTS.contains(&o));
        }
        assert_eq!(cap::OBJECTS.len(), 13);
    }

    #[test]
    fn felling_a_tree_needs_an_axe_and_makes_dirt_and_wood() {
        let mut g = game();
        let tree = tile_of_kind(&g, Tile::Tree);
        let goal = Goal::Thing(tree);
        assert_eq!(object_of(&g, goal), Some(Object::Tree));
        assert!(offered(&g, goal).contains(&Action::Fell));
        assert!(!perform(&mut g, goal, Action::Fell));
        assert_eq!(toast(&g), "You need an axe to fell a tree.");
        assert_eq!(g.sim.world().map.get(tree), Tile::Tree);
        grant_axe(&mut g).unwrap();
        assert!(why(&g, goal, Action::Fell).is_none());
        let before = g.sim.now();
        assert!(perform(&mut g, goal, Action::Fell), "{}", toast(&g));
        assert!(toast(&g).starts_with("You fell the tree and take 8 wood."), "{}", toast(&g));
        assert_eq!(g.sim.world().map.get(tree), Tile::Dirt, "the simulation sees the felled tree");
        assert!(held_kinds(&g).contains(&Kind::Wood));
        assert!(g.sim.now().0 >= before.0 + 20 * 60, "felling takes twenty minutes");
        assert_eq!(object_of(&g, goal), None, "a felled tree is no object");
    }

    #[test]
    fn a_door_the_player_shut_does_not_open_to_a_push_until_opened() {
        let mut g = game();
        let place = g.sim.world().places.iter().find(|p| p.indoor && p.kind == PlaceKind::Tavern).map(|p| p.id).expect("an inn");
        g.sim.advance(2 * 3600);
        let goal = Goal::Door(place);
        assert_eq!(object_of(&g, goal), Some(Object::Door));
        assert!(g.hours_shut(place).is_none(), "the inn is open at midday");
        assert_eq!(offered(&g, goal), vec![Action::Close]);
        assert!(perform(&mut g, goal, Action::Close));
        assert_eq!(offered(&g, goal), vec![Action::Open]);
        g.enter(place);
        assert!(g.room.is_none(), "a shut door is not entered");
        assert_eq!(toast(&g), "You have shut the door.");
        assert!(perform(&mut g, goal, Action::Open));
        g.enter(place);
        assert!(g.room.is_some());
    }

    /// The first room of a kind of place, entered, with the player standing beside the thing.
    fn into(g: &mut Game, kind: PlaceKind) -> PlaceId {
        let place = g.sim.world().places.iter().find(|p| p.kind == kind && p.indoor).map(|p| p.id).expect("a place");
        g.enter(place);
        assert!(g.room.is_some(), "{}", toast(g));
        place
    }

    #[test]
    fn a_chest_opens_and_closes_in_the_room() {
        let mut g = game();
        let place = into(&mut g, PlaceKind::Home);
        let w = g.room.as_ref().unwrap().w;
        let at = Pos::new(w - 2, 2);
        let goal = Goal::Thing(at);
        assert_eq!(object_of(&g, goal), Some(Object::Chest));
        g.x = (at.x - 1) * g.tile + g.tile / 2;
        g.y = at.y * g.tile + g.tile * 3 / 4;
        let id = chest_at(&g, at).unwrap();
        let open = |g: &Game| g.life.living().unwrap().things.get(id).unwrap().open;
        // The chest offers what its state allows: a lid that is up is shut, one that is down is lifted.
        let first = if open(&g) { Action::Close } else { Action::Open };
        assert_eq!(offered(&g, goal), vec![Action::Look, first]);
        assert!(perform(&mut g, goal, first), "{}", toast(&g));
        let was = open(&g);
        let second = if was { Action::Close } else { Action::Open };
        assert_eq!(offered(&g, goal), vec![Action::Look, second]);
        assert!(perform(&mut g, goal, second), "{}", toast(&g));
        assert_ne!(open(&g), was);
        let _ = place;
    }

    #[test]
    fn sleep_in_a_bed_passes_the_night() {
        let mut g = game();
        // At twenty past eight in the evening some home stands empty of people.
        let day = g.sim.now().0 % kernel::GameTime::DAY;
        g.sim.advance((20u64 * 3600 + 20 * 60).saturating_sub(day) as u32);
        let empty = g.sim.world().places.iter().find(|p| p.kind == PlaceKind::Home && g.inside(p.id).is_empty()).map(|p| p.id).expect("an empty home");
        g.enter(empty);
        assert!(g.room.is_some(), "{}", toast(&g));
        let bed = g.room.as_ref().unwrap().things.iter().find(|t| t.0 == Furn::Bed).map(|t| t.1).expect("a bed");
        let goal = Goal::Thing(bed);
        assert_eq!(object_of(&g, goal), Some(Object::Bed));
        // It is night: the night passes and the clock stands at six.
        assert!(g.sim.now().hour() >= 20, "{}", g.sim.now().hour());
        assert!(perform(&mut g, goal, Action::Sleep), "{}", toast(&g));
        assert_eq!(g.sim.now().hour(), 6, "{}", toast(&g));
        assert!(toast(&g).starts_with("You sleep until morning."), "{}", toast(&g));
    }

    #[test]
    fn drink_at_the_well_and_sit_and_warm() {
        let mut g = game();
        let well = tile_of_kind(&g, Tile::Well);
        let before = g.sim.now().0;
        assert!(perform(&mut g, Goal::Thing(well), Action::Drink));
        assert!(toast(&g).starts_with("You drink the cold water."), "{}", toast(&g));
        assert!(g.sim.now().0 >= before + 60);
        let mut g = game();
        into(&mut g, PlaceKind::Shrine);
        let bench = g.room.as_ref().unwrap().things.iter().find(|t| t.0 == Furn::Bench).map(|t| t.1).unwrap();
        assert_eq!(object_of(&g, Goal::Thing(bench)), Some(Object::Chair));
        assert!(perform(&mut g, Goal::Thing(bench), Action::Sit));
        let mut g = game();
        into(&mut g, PlaceKind::Tavern);
        let hearth = g.room.as_ref().unwrap().things.iter().find(|t| t.0 == Furn::Hearth).map(|t| t.1).unwrap();
        assert_eq!(object_of(&g, Goal::Thing(hearth)), Some(Object::Fire));
        assert!(perform(&mut g, Goal::Thing(hearth), Action::Warm));
    }

    #[test]
    fn a_table_takes_what_is_held_and_gives_it_back() {
        let mut g = game();
        into(&mut g, PlaceKind::Tavern);
        let at = g.room.as_ref().unwrap().things.iter().find(|t| t.0 == Furn::Table).map(|t| t.1).unwrap();
        let goal = Goal::Thing(at);
        g.x = at.x * g.tile + g.tile / 2;
        g.y = (at.y + 1) * g.tile + g.tile * 3 / 4;
        assert!(!perform(&mut g, goal, Action::Put), "nothing is held");
        assert_eq!(toast(&g), "You hold nothing to put down.");
        grant_axe(&mut g).unwrap();
        assert!(perform(&mut g, goal, Action::Put), "{}", toast(&g));
        assert!(!held_kinds(&g).contains(&Kind::Axe));
        assert_eq!(toast(&g), "You put the axe on the table.");
        assert!(perform(&mut g, goal, Action::Take) || toast(&g).contains("not yours"), "{}", toast(&g));
    }

    #[test]
    fn a_gate_swings_in_the_game_and_the_tile_lets_through() {
        let mut g = game();
        let free = tile_of_kind(&g, Tile::Grass);
        {
            let l = g.life.living_mut().unwrap();
            // A gate is laid where the generator laid none: through the terrain's own door.
            let mut t = l.terrain.clone();
            let _ = &mut t;
        }
        // The generator lays no gate, so one is set in the simulation's map by a terrain built for the test.
        let mut terrain = g.life.living().unwrap().terrain.clone();
        let mut map = terrain.map().clone();
        map.set(free, Tile::Gate);
        terrain = world::terrain::Terrain::new(map);
        g.life.living_mut().unwrap().terrain = terrain.clone();
        g.sim.set_terrain(&terrain);
        let goal = Goal::Thing(free);
        assert_eq!(object_of(&g, goal), Some(Object::Gate));
        assert!(!g.sim.world().map.walkable(free));
        assert_eq!(offered(&g, goal), vec![Action::Look, Action::Open]);
        assert!(perform(&mut g, goal, Action::Open), "{}", toast(&g));
        assert!(g.sim.world().map.walkable(free), "an open gate is walked through");
        assert_eq!(offered(&g, goal), vec![Action::Look, Action::Close]);
        assert!(perform(&mut g, goal, Action::Close));
        assert!(!g.sim.world().map.walkable(free));
    }

    #[test]
    fn what_the_player_did_to_nothing_leaves_the_hash_as_it_was() {
        let a = game();
        let b = game();
        assert_eq!(a.used, Used::default());
        assert_eq!(a.hash(), b.hash());
    }
}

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
