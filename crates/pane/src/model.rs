//! What each widget is given to draw: plain data, already in words.
//! No game types and no ids of the world. The chat and the hints have their own
//! modules (`chat`, `hints`) and are given as they are.

/// The status strip: where, when, how the character is, what they carry.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Status {
    pub place: String,
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
    /// The part of the day in the world's words, told after the hour ("midday", "dusk").
    pub part: String,
    /// How the character feels, in a word. The bar shows the same as a length.
    pub health_word: String,
    /// 0..=100, drawn as a meter only; never printed as a number.
    pub health: u8,
    pub coins: u32,
}

/// A small picture: a block of palette indexes, `w` wide, `clear` not drawn.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Portrait {
    pub w: i32,
    /// Shared, so that a picture that is kept is handed out without being copied.
    pub px: std::rc::Rc<[u8]>,
    pub clear: u8,
}

/// The card of whoever or whatever is in the ring.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Focus {
    pub title: String,
    /// What is known, one paragraph each.
    pub lines: Vec<String>,
    /// Each action with its key, as `hints::prompt` gives them.
    pub offers: Vec<(char, String)>,
    pub portrait: Option<Portrait>,
}

/// One person in the book: the name and what is known of them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Person {
    pub name: String,
    pub known: String,
}

/// One row of the gear page: an item carried, with its name and its words, or a worn slot
/// (`name` empty, the words say what fills it).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Gear {
    pub name: String,
    pub text: String,
}

/// The book: which tab is open and the words of every tab.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Book {
    /// 0 self, 1 things, 2 people, 3 requests, 4 journal, 5 gear, 6 map.
    pub tab: usize,
    pub self_lines: Vec<String>,
    pub things: Vec<String>,
    pub people: Vec<Person>,
    pub requests: Vec<String>,
    pub journal: Vec<String>,
    pub gear: Vec<Gear>,
    pub map: Map,
}

/// One row of the things page: the item's art (`IconId::Item` index), its name line, its stat line and the tooltip
/// that tells what it is.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ItemRow {
    pub item: u8,
    pub head: String,
    pub stat: String,
    pub tip: String,
}

/// One place on the map page: its name, what kind it is, its footprint in tiles, and whether the
/// player is in it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MapPlace {
    pub name: String,
    pub kind: String,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub here: bool,
}

/// The map page: the town's size in tiles, where the player stands, and the places the player
/// has learned of (only those; the rest of the town is not drawn).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Map {
    pub size: (i32, i32),
    pub you: (i32, i32),
    pub places: Vec<MapPlace>,
    /// The street tiles of the whole town, row by row, `size.0` to a row (empty when none).
    pub streets: Vec<bool>,
    /// The places marked as where the player is going: the piece of work they follow, when its place is known.
    pub marks: Vec<MapMark>,
    /// A line under the map: what the player follows has a place not known yet.
    pub note: String,
    /// The way from the player to the marked place along the streets, tile by tile (empty when none).
    pub route: Vec<(i32, i32)>,
}

/// A mark on the map: a ring round a place's block (in tiles) and a short label.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MapMark {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub label: String,
}

/// The bottom of the chat: what can be chosen now, and the line of help under it.
/// With no options the composer is idle and shows only its hint.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Composer {
    pub options: Vec<String>,
    pub chosen: usize,
    pub hint: String,
}

/// The prompt by the ring: where the ring is in the frame, and what it offers.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Prompt {
    pub at: (i32, i32),
    pub offers: Vec<(char, String)>,
}
