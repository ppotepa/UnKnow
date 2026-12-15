//! What the player can do to an object, in one table (packet 6G3, G-18).
//!
//! Each kind of object lists its actions; each action has one rule, a pure function of what the
//! player has and of the object's state, that says what it needs and what it does: a sentence, a
//! time cost in minutes and the change it asks the game to make. A rule that already exists
//! elsewhere is not repeated here: felling and the gate's swing are the terrain's (`terrain::Edit`),
//! opening, closing, taking and putting are the handle's (`things`), and the game does those
//! changes; this table only decides whether the action may be done now and what it costs. Where no
//! rule existed the smallest honest one is given: a look is a sentence, a bed passes the night, a
//! chair a rest. Nothing here makes an item from nothing.

use crate::Tile;

/// The objects that offer actions.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Object {
    Tree,
    Bush,
    Flowers,
    Stone,
    Door,
    Chest,
    Bed,
    Chair,
    Well,
    Fire,
    Table,
    Fence,
    Gate,
}

/// Every object, in the table's order.
pub const OBJECTS: [Object; 13] = [
    Object::Tree,
    Object::Bush,
    Object::Flowers,
    Object::Stone,
    Object::Door,
    Object::Chest,
    Object::Bed,
    Object::Chair,
    Object::Well,
    Object::Fire,
    Object::Table,
    Object::Fence,
    Object::Gate,
];

/// What may be done to an object.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    Look,
    Fell,
    Pick,
    Open,
    Close,
    Sleep,
    Sit,
    Drink,
    Warm,
    Put,
    Take,
}

impl Action {
    pub fn label(self) -> &'static str {
        match self {
            Action::Look => "Look",
            Action::Fell => "Fell",
            Action::Pick => "Pick",
            Action::Open => "Open",
            Action::Close => "Close",
            Action::Sleep => "Sleep",
            Action::Sit => "Sit",
            Action::Drink => "Drink",
            Action::Warm => "Warm yourself",
            Action::Put => "Put down",
            Action::Take => "Take",
        }
    }

    /// The action a word names, in any case: its first word of the label (`warm`, `put`).
    pub fn named(word: &str) -> Option<Action> {
        const ALL: [Action; 11] = [
            Action::Look, Action::Fell, Action::Pick, Action::Open, Action::Close, Action::Sleep,
            Action::Sit, Action::Drink, Action::Warm, Action::Put, Action::Take,
        ];
        let w = word.trim().to_ascii_lowercase();
        ALL.into_iter().find(|a| a.label().split(' ').next().is_some_and(|f| f.eq_ignore_ascii_case(&w)))
    }
}

impl Object {
    pub fn name(self) -> &'static str {
        match self {
            Object::Tree => "tree",
            Object::Bush => "bush",
            Object::Flowers => "flowers",
            Object::Stone => "stone",
            Object::Door => "door",
            Object::Chest => "chest",
            Object::Bed => "bed",
            Object::Chair => "chair",
            Object::Well => "well",
            Object::Fire => "fire",
            Object::Table => "table",
            Object::Fence => "fence",
            Object::Gate => "gate",
        }
    }

    /// The object a tile of the street is, if it is one.
    pub fn of_tile(t: Tile) -> Option<Object> {
        match t {
            Tile::Tree => Some(Object::Tree),
            Tile::Rock => Some(Object::Stone),
            Tile::Well => Some(Object::Well),
            Tile::Fence => Some(Object::Fence),
            Tile::Gate | Tile::GateOpen => Some(Object::Gate),
            Tile::Door => Some(Object::Door),
            _ => None,
        }
    }
}

/// The actions of an object, the look first.
pub fn actions(o: Object) -> &'static [Action] {
    use Action::*;
    match o {
        Object::Tree => &[Look, Fell],
        Object::Bush | Object::Flowers => &[Look, Pick],
        Object::Stone | Object::Fence => &[Look],
        Object::Door | Object::Chest | Object::Gate => &[Look, Open, Close],
        Object::Bed => &[Look, Sleep],
        Object::Chair => &[Look, Sit],
        Object::Well => &[Look, Drink],
        Object::Fire => &[Look, Warm],
        Object::Table => &[Look, Put, Take],
    }
}

/// What the player has and what the object is, as far as a rule asks.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Ctx {
    /// An axe is in the player's hands.
    pub axe: bool,
    /// The tree is full grown.
    pub mature: bool,
    /// The minute of the day, 0 to 1439.
    pub minute: u16,
    /// The door, chest or gate stands open.
    pub open: bool,
    /// Why a door cannot be opened now (the place is shut), if it cannot.
    pub shut_by: Option<&'static str>,
    /// The bed's room welcomes the player.
    pub welcome: bool,
    /// The player holds something to put down.
    pub holds: bool,
    /// Something lies on the table.
    pub lies: bool,
}

/// What an action asks the game to change.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Change {
    /// Nothing changes: a sentence and the time.
    None,
    /// The tree is cut: the terrain's `Fell`, the wood into the hands.
    Fell,
    /// The door, chest or gate opens, or shuts.
    Open,
    Close,
    /// A thing goes from the hands onto the table, or the other way.
    Put,
    Take,
}

/// What an action does when it may be done.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Outcome {
    pub text: &'static str,
    /// Minutes of game time it takes.
    pub minutes: u16,
    pub change: Change,
}

/// Minutes from `minute` of the day to the next 06:00.
fn to_morning(minute: u16) -> u16 {
    (24 * 60 + 6 * 60 - minute % (24 * 60)) % (24 * 60)
}

/// The sentence of a look at an object.
pub fn look(o: Object) -> &'static str {
    match o {
        Object::Tree => "A tree. Its bark is rough.",
        Object::Bush => "A bush with small berries.",
        Object::Flowers => "Flowers, low in the grass.",
        Object::Stone => "A stone, too big to carry.",
        Object::Door => "A door.",
        Object::Chest => "A chest with an iron lock.",
        Object::Bed => "A bed. Someone sleeps here at night.",
        Object::Chair => "A seat, worn smooth by use.",
        Object::Well => "A well. The water is cold.",
        Object::Fire => "A fire. The embers are warm.",
        Object::Table => "A table.",
        Object::Fence => "A fence of rails and posts.",
        Object::Gate => "A gate in the fence.",
    }
}

/// The rule of one action on one object: what it does, or why it cannot be done now. An action
/// the object does not list is refused as such.
pub fn rule(o: Object, a: Action, c: &Ctx) -> Result<Outcome, &'static str> {
    if !actions(o).contains(&a) {
        return Err("That cannot be done to this.");
    }
    let ok = |text, minutes, change| Ok(Outcome { text, minutes, change });
    match (o, a) {
        (_, Action::Look) => ok(look(o), 0, Change::None),
        (Object::Tree, Action::Fell) if !c.axe => Err("You need an axe to fell a tree."),
        (Object::Tree, Action::Fell) if !c.mature => Err("The tree is too young to fell."),
        (Object::Tree, Action::Fell) => ok("You fell the tree.", 20, Change::Fell),
        (Object::Bush, Action::Pick) => ok("You pick a handful of berries and eat them.", 5, Change::None),
        (Object::Flowers, Action::Pick) => ok("You pick a few flowers and smell them.", 2, Change::None),
        (Object::Door, Action::Open) if c.open => Err("It is open already."),
        (Object::Door, Action::Open) if c.shut_by.is_some() => Err(c.shut_by.unwrap_or("It is shut.")),
        (Object::Door, Action::Open) => ok("You open the door.", 0, Change::Open),
        (Object::Door, Action::Close) if !c.open => Err("It is shut already."),
        (Object::Door, Action::Close) => ok("You close the door.", 0, Change::Close),
        (Object::Chest, Action::Open) if c.open => Err("It is open already."),
        (Object::Chest, Action::Open) => ok("You lift the lid.", 0, Change::Open),
        (Object::Chest, Action::Close) if !c.open => Err("It is shut already."),
        (Object::Chest, Action::Close) => ok("You close the lid.", 0, Change::Close),
        (Object::Gate, Action::Open) if c.open => Err("It is open already."),
        (Object::Gate, Action::Open) => ok("You swing the gate open.", 0, Change::Open),
        (Object::Gate, Action::Close) if !c.open => Err("It is shut already."),
        (Object::Gate, Action::Close) => ok("You shut the gate.", 0, Change::Close),
        (Object::Bed, Action::Sleep) if !c.welcome => Err("It is not your bed."),
        (Object::Bed, Action::Sleep) if (6 * 60..20 * 60).contains(&c.minute) => Err("You are not tired; it is still day."),
        (Object::Bed, Action::Sleep) => Ok(Outcome { text: "You sleep until morning.", minutes: to_morning(c.minute), change: Change::None }),
        (Object::Chair, Action::Sit) => ok("You sit and rest a while.", 10, Change::None),
        (Object::Well, Action::Drink) => ok("You drink the cold water.", 1, Change::None),
        (Object::Fire, Action::Warm) => ok("You warm your hands at the fire.", 10, Change::None),
        (Object::Table, Action::Put) if !c.holds => Err("You hold nothing to put down."),
        (Object::Table, Action::Put) => ok("You put it on the table.", 0, Change::Put),
        (Object::Table, Action::Take) if !c.lies => Err("Nothing is on it."),
        (Object::Table, Action::Take) => ok("You take it from the table.", 0, Change::Take),
        _ => Err("That cannot be done to this."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY: Ctx = Ctx { axe: false, mature: true, minute: 12 * 60, open: false, shut_by: None, welcome: true, holds: false, lies: false };

    #[test]
    fn the_table_covers_every_listed_kind() {
        let names: Vec<&str> = OBJECTS.iter().map(|o| o.name()).collect();
        for want in ["tree", "bush", "flowers", "stone", "door", "chest", "bed", "chair", "well", "fire", "table", "fence", "gate"] {
            assert!(names.contains(&want), "{want} missing");
        }
        for o in OBJECTS {
            let list = actions(o);
            assert_eq!(list[0], Action::Look, "{} starts with a look", o.name());
            let c = Ctx { axe: true, open: true, holds: true, lies: true, ..DAY };
            assert_eq!(rule(o, Action::Look, &c).map(|r| r.change), Ok(Change::None));
            // Every other action of the list is refused or done, never "not listed".
            for &a in list {
                let r = rule(o, a, &c);
                assert_ne!(r, Err("That cannot be done to this."), "{} {}", o.name(), a.label());
            }
        }
    }

    #[test]
    fn an_action_not_listed_is_refused() {
        assert!(rule(Object::Stone, Action::Fell, &DAY).is_err());
        assert!(rule(Object::Well, Action::Sleep, &DAY).is_err());
    }

    #[test]
    fn fell_needs_an_axe() {
        assert_eq!(rule(Object::Tree, Action::Fell, &DAY), Err("You need an axe to fell a tree."));
        let c = Ctx { axe: true, ..DAY };
        assert_eq!(rule(Object::Tree, Action::Fell, &c).map(|r| (r.change, r.minutes)), Ok((Change::Fell, 20)));
        assert!(rule(Object::Tree, Action::Fell, &Ctx { mature: false, ..c }).is_err(), "a sapling is not felled");
    }

    #[test]
    fn a_chest_opens_and_closes() {
        assert_eq!(rule(Object::Chest, Action::Open, &DAY).map(|r| r.change), Ok(Change::Open));
        assert!(rule(Object::Chest, Action::Close, &DAY).is_err(), "a shut chest does not close");
        let open = Ctx { open: true, ..DAY };
        assert_eq!(rule(Object::Chest, Action::Close, &open).map(|r| r.change), Ok(Change::Close));
        assert!(rule(Object::Chest, Action::Open, &open).is_err());
    }

    #[test]
    fn a_door_that_the_place_shut_does_not_open() {
        let shut = Ctx { shut_by: Some("The door is shut for the night."), ..DAY };
        assert_eq!(rule(Object::Door, Action::Open, &shut), Err("The door is shut for the night."));
        assert_eq!(rule(Object::Door, Action::Open, &DAY).map(|r| r.change), Ok(Change::Open));
    }

    #[test]
    fn a_gate_swings_like_a_door() {
        assert_eq!(rule(Object::Gate, Action::Open, &DAY).map(|r| r.change), Ok(Change::Open));
        assert_eq!(rule(Object::Gate, Action::Close, &Ctx { open: true, ..DAY }).map(|r| r.change), Ok(Change::Close));
    }

    #[test]
    fn sleep_in_a_bed_passes_the_night() {
        let night = Ctx { minute: 22 * 60, ..DAY };
        assert_eq!(rule(Object::Bed, Action::Sleep, &night).map(|r| r.minutes), Ok(8 * 60));
        let small = Ctx { minute: 2 * 60, ..DAY };
        assert_eq!(rule(Object::Bed, Action::Sleep, &small).map(|r| r.minutes), Ok(4 * 60));
        assert!(rule(Object::Bed, Action::Sleep, &DAY).is_err(), "not by day");
        assert_eq!(rule(Object::Bed, Action::Sleep, &Ctx { welcome: false, ..night }), Err("It is not your bed."));
    }

    #[test]
    fn drink_at_the_well() {
        assert_eq!(rule(Object::Well, Action::Drink, &DAY).map(|r| r.minutes), Ok(1));
    }

    #[test]
    fn rest_and_warmth_take_time_and_change_nothing() {
        assert_eq!(rule(Object::Chair, Action::Sit, &DAY).map(|r| (r.minutes, r.change)), Ok((10, Change::None)));
        assert_eq!(rule(Object::Fire, Action::Warm, &DAY).map(|r| (r.minutes, r.change)), Ok((10, Change::None)));
        assert!(rule(Object::Bush, Action::Pick, &DAY).is_ok() && rule(Object::Flowers, Action::Pick, &DAY).is_ok());
    }

    #[test]
    fn a_table_takes_and_gives_back() {
        assert!(rule(Object::Table, Action::Put, &DAY).is_err());
        assert!(rule(Object::Table, Action::Take, &DAY).is_err());
        assert_eq!(rule(Object::Table, Action::Put, &Ctx { holds: true, ..DAY }).map(|r| r.change), Ok(Change::Put));
        assert_eq!(rule(Object::Table, Action::Take, &Ctx { lies: true, ..DAY }).map(|r| r.change), Ok(Change::Take));
    }

    #[test]
    fn a_fence_and_a_stone_are_only_looked_at() {
        assert_eq!(actions(Object::Fence), &[Action::Look]);
        assert_eq!(actions(Object::Stone), &[Action::Look]);
    }

    #[test]
    fn actions_are_named_by_a_word() {
        assert_eq!(Action::named("Fell"), Some(Action::Fell));
        assert_eq!(Action::named("warm"), Some(Action::Warm));
        assert_eq!(Action::named("put"), Some(Action::Put));
        assert_eq!(Action::named("dance"), None);
    }

    #[test]
    fn a_gate_swing_changes_the_terrain_and_the_way() {
        use crate::terrain::{Edit, Terrain};
        use crate::{Map, Pos};
        let mut m = Map::new(8, Tile::Grass);
        m.set(Pos::new(3, 3), Tile::Gate);
        let mut t = Terrain::new(m);
        assert!(!t.map().walkable(Pos::new(3, 3)), "a shut gate blocks");
        assert!(t.apply(Edit::Swing(Pos::new(3, 3)), 0).is_ok());
        assert_eq!(t.map().get(Pos::new(3, 3)), Tile::GateOpen);
        assert!(t.map().walkable(Pos::new(3, 3)), "an open gate lets through");
        assert!(t.apply(Edit::Swing(Pos::new(3, 3)), 0).is_ok());
        assert_eq!(t.map().get(Pos::new(3, 3)), Tile::Gate);
        assert!(t.apply(Edit::Swing(Pos::new(1, 1)), 0).is_err(), "grass does not swing");
    }
}
