//! People drawn by the art crate: the layered figure in the world, on the card and in the chat.
//!
//! `person_of` is the one place where a person's record (their look, age and what they hold) becomes
//! the art crate's description. It is a pure function: the same person always gives the same
//! description, and equipment worn or held changes only the layers it belongs to, so a change of
//! equipment shows at once in every picture. Pictures are drawn through the art crate's cache
//! (a store of its own, `cached`): one figure is drawn once for a description, a facing, a step and a size.

use art::people::{self, Action, Accessory, Age, BodyWear, Build, Clothing, Facing, FacialHair, HairStyle, HeadWear, Held, Mood, Outfit, Pattern, Person, Posture};
use art::Cell;
use kernel::{PersonId, Unit};
use pane::model::Portrait;
use present::canvas::Canvas;
use present::palette as pal;
use std::cell::RefCell;
use world::items::{Holdings, Item};
use world::{Expression, Look};

/// How old the player's character is.
pub(crate) const PLAYER_AGE: u8 = 28;

/// A small mix of a person's id, for the parts of a look the record has no field for: the garment,
/// the beard, a tied or curly head of hair and what is worn besides.
fn mix(id: PersonId) -> u64 {
    let mut z = (id.0 as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// What the record knows of a person beyond their look and goods: their trade, their coins and health,
/// how sociable they are, and a parent in their household if they are a child.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Facts<'a> {
    pub trade: &'a str,
    pub coins: u32,
    pub health: u8,
    pub sociability: Unit,
    pub parent: Option<PersonId>,
}

impl Default for Facts<'_> {
    /// A person of whom nothing but the look is known: middling, healthy, of middling sociability.
    fn default() -> Self {
        Facts { trade: "", coins: 20, health: 100, sociability: Unit(32_768), parent: None }
    }
}

/// The art crate's description of a person from their look, age and goods alone (the defaults of
/// `Facts`); the same as `person_with` with nothing else known.
#[cfg(test)]
pub(crate) fn person_of(id: PersonId, look: Look, age: u8, goods: &Holdings) -> Person {
    person_with(id, look, age, goods, &Facts::default())
}

/// The art crate's description of a person from their record: `look` and `age` as the world has
/// them, `goods` for what is worn on the body (a jerkin; a coat shows as mail, the grey armour the
/// crate has) and wielded (a knife, a spear or a bow in the hand). A person whose hair is covered
/// wears a cap in the cloth colour. `facts` gives the rest: the trade's working clothes, the wealth
/// (the clothes' trim and patches, the bare feet), the health (a bandage, a pale face), the age's
/// grey hair and stoop, the sociability's sway, and a child's nose and brow from a parent.
pub(crate) fn person_with(id: PersonId, look: Look, age: u8, goods: &Holdings, facts: &Facts) -> Person {
    let h = mix(id);
    let years = age;
    let age = match age {
        0..=15 => Age::Child,
        16..=59 => Age::Adult,
        _ => Age::Old,
    };
    let adult = age != Age::Child;
    let clothing = [Clothing::Tunic, Clothing::Tunic, Clothing::Coat, Clothing::Dress, Clothing::Dress, Clothing::Robe][(h % 6) as usize];
    let spare = (h >> 8) & 1 == 1;
    // One look in four of the first two kinds has one of the newer styles, chosen from the id's bits.
    let newer = (h >> 46) % 4 == 0;
    let (hair_style, head, head_color) = match look.hair_style % 4 {
        0 if newer => (if (h >> 49) % 2 == 0 { HairStyle::Receding } else { HairStyle::ShavedSides }, HeadWear::Bare, 0),
        0 => (if spare { HairStyle::Curly } else { HairStyle::Short }, HeadWear::Bare, 0),
        1 if newer => ([HairStyle::Braid, HairStyle::Bun, HairStyle::LongFringe][((h >> 48) % 3) as usize], HeadWear::Bare, 0),
        1 => (if spare { HairStyle::Tied } else { HairStyle::Long }, HeadWear::Bare, 0),
        2 => (HairStyle::Bald, HeadWear::Bare, 0),
        _ => (HairStyle::Short, HeadWear::Hat, look.cloth % 8),
    };
    let adult_man = adult && !matches!(clothing, Clothing::Dress);
    let beard = adult_man && (h >> 16) % 5 < 2;
    let facial = if beard {
        FacialHair::Beard
    } else if adult_man && (h >> 56) % 4 == 0 {
        if (h >> 58) % 2 == 0 {
            FacialHair::Stubble
        } else {
            FacialHair::Moustache
        }
    } else {
        FacialHair::None
    };
    // The record's wealth: a poor person's clothes are patched and their feet bare; the others have a trim.
    let wealth = crate::facade::of_coins(u64::from(facts.coins));
    let poor = wealth == crate::facade::Wealth::Poor;
    let trim = if poor { 0 } else { pal::TRIM + ((h >> 53) % 8) as u8 };
    let pattern = if poor {
        if (h >> 51) % 2 == 0 {
            Pattern::Patches
        } else {
            Pattern::Plain
        }
    } else {
        [Pattern::Plain, Pattern::Stripes, Pattern::Check, Pattern::Plain][((h >> 51) % 4) as usize]
    };
    // A child's nose and brow come from a parent; otherwise they are the id's own.
    let line = match facts.parent {
        Some(parent) if years < 16 => mix(parent),
        _ => h,
    };
    let skin = if facts.health > 0 && facts.health < 40 { (look.skin % 4).saturating_sub(1) } else { look.skin % 4 };
    let posture = if years >= 65 {
        Posture::Stooped
    } else if facts.sociability.0 >= 45_000 {
        Posture::Swaying
    } else {
        Posture::Straight
    };
    Person {
        build: [Build::Slight, Build::Average, Build::Stocky][(look.build % 3) as usize],
        age,
        skin,
        hair_style,
        hair: if years >= 50 { 8 + look.hair % 4 } else { look.hair % 8 },
        beard,
        clothing,
        cloth: look.cloth % 8,
        held: match goods.wielded {
            Some(Item::Knife) => Held::Knife,
            Some(Item::Spear) => Held::Spear,
            Some(Item::Bow) => Held::Bow,
            _ => Held::Nothing,
        },
        head,
        head_color,
        body: match goods.worn {
            Some(Item::Jerkin) => BodyWear::Jerkin,
            Some(Item::Coat) => BodyWear::Mail,
            _ => BodyWear::Nothing,
        },
        accessory: [Accessory::Nothing, Accessory::Nothing, Accessory::Nothing, Accessory::Pouch, Accessory::Scarf][((h >> 24) % 5) as usize],
        mood: Mood::Neutral,
        blink: false,
        breath: false,
        action: Action::Idle,
        carrying: false,
        brow: ((line >> 36) % 3) as u8,
        nose: ((line >> 32) % 4) as u8,
        eyes: ((h >> 34) % 4) as u8,
        freckles: (h >> 39) % 4 == 0,
        scar: (h >> 42) % 8 == 0,
        wrinkles: if years >= 60 {
            2
        } else if years >= 40 {
            1
        } else {
            0
        },
        trim,
        pattern,
        facial,
        posture,
        outfit: outfit_of(facts.trade),
        bandage: facts.health < 70,
        barefoot: poor,
    }
}

/// The working clothes of a trade: what it wears over its garment.
fn outfit_of(trade: &str) -> Outfit {
    match trade {
        "smith" => Outfit::LeatherApron,
        "cook" | "keeper" => Outfit::Apron,
        "farmer" => Outfit::StrawHat,
        "priest" => Outfit::Tabard,
        "hunter" => Outfit::Hood,
        "carpenter" => Outfit::Smock,
        _ => Outfit::Plain,
    }
}

/// The description of a person of the game, the player included: their record, and the expression
/// their feelings show now (the player's own tension for the player).
pub(crate) fn of(g: &crate::game::Game, who: PersonId) -> Person {
    let goods = g.soc.goods[who.index()];
    let health = g.soc.health[who.index()];
    if who == g.player {
        let facts = Facts { health, ..Facts::default() };
        Person { mood: mood_of(g.player_tension.expression()), ..person_with(who, g.look, PLAYER_AGE, &goods, &facts) }
    } else {
        let p = g.sim.world().person(who);
        let facts = Facts {
            trade: &p.trade,
            coins: goods.coins,
            health,
            sociability: p.temperament.sociability,
            parent: parent_of(g, p),
        };
        Person { mood: mood_of(g.sim.tension(who).expression()), ..person_with(who, p.look, p.age, &goods, &facts) }
    }
}

/// The adult of a child's household: the first grown person (16 or more) with the same home. None for
/// a grown person, or when no one of the household is grown.
fn parent_of(g: &crate::game::Game, p: &world::Person) -> Option<PersonId> {
    if p.age >= 16 {
        return None;
    }
    g.sim.world().people.iter().find(|q| q.home == p.home && q.age >= 16).map(|q| q.id)
}

/// A picture of a person to draw or find in the cache. Its key is the whole description (its `Debug`
/// text), so a change of any part (an age, a feature, a bandage) is a new picture; a figure also
/// carries its facing and its step. The art crate's `person_key` does not, and its asset cache can
/// draw only what that key carries, so the figures are drawn here, from the description itself.
struct LookKey<'a> {
    figure: bool,
    seed: u64,
    lod: i32,
    facing: Facing,
    step: u8,
    who: &'a Person,
}

fn look_key<'a>(kind: &str, seed: u64, lod: i32, facing: Facing, step: u8, who: &'a Person) -> LookKey<'a> {
    LookKey { figure: kind == "figure", seed, lod, facing, step, who }
}

impl LookKey<'_> {
    fn text(&self) -> String {
        if self.figure {
            format!("figure {} {} {:?} {} {:?}", self.seed, self.lod, self.facing, self.step, self.who)
        } else {
            format!("portrait {} {} {:?}", self.seed, self.lod, self.who)
        }
    }

    fn draw(&self) -> Cell {
        if self.figure {
            people::figure(self.who, self.facing, self.step, self.seed, self.lod)
        } else {
            people::portrait(self.who, self.seed, self.lod * 2)
        }
    }
}

/// The art crate's expression for a face of the game: a content face smiles, a worried one shows
/// surprise (brows up, mouth open), an angry one frowns, and a wary one is wary.
pub(crate) fn mood_of(e: Expression) -> Mood {
    match e {
        Expression::Content => Mood::Smile,
        Expression::Neutral => Mood::Neutral,
        Expression::Worried => Mood::Surprise,
        Expression::Angry => Mood::Frown,
        Expression::Wary => Mood::Wary,
    }
}

/// The blink and the breath of a figure at the animation frame `anim`, each person out of step with
/// the rest by their id. Only a standing figure (`standing`) breathes and blinks. A blink shuts the
/// eyes for one frame in 210; a breath lifts the body for 45 frames, then lets it down for 45.
pub(crate) fn alive(who: &mut Person, anim: u64, id: PersonId, standing: bool) {
    let n = id.0 as u64;
    who.breath = standing && (anim + 37 * n) / 45 % 2 == 1;
    who.blink = standing && (anim + 53 * n).is_multiple_of(210);
}

/// What a person does with their body now, from the game's own state (6G1): the walk or run of a
/// body that moves, a word spoken or heard (the hearing's talks, the open conversation), the swing of
/// the axe after a felling, the trade's work at the place of work; everything else stands. `moving`
/// is whether the person walks in this frame.
pub(crate) fn action_of(g: &crate::game::Game, who: PersonId, moving: bool) -> Action {
    // A body with no health lies dead; one nearly spent stands dazed (6G4).
    let health = g.soc.health[who.index()];
    if health == 0 {
        return Action::Death;
    }
    if moving {
        return if who == g.player && g.running { Action::Run } else { Action::Walk };
    }
    if who == g.player {
        let blow = g.struck.filter(|&(_, _, at)| g.anim >= at).map(|(_, b, at)| (b, g.anim - at));
        // The swing first; a beast that gored the player throws them back after it.
        return if blow.is_some_and(|(_, since)| since < SWING) {
            Action::Attack
        } else if blow.is_some_and(|(b, since)| since < BLOW && matches!(b, overmind::Blow::Wounded(_))) {
            // Armour worn braces against the gore (defend); bare, the body is thrown back (hit).
            if g.soc.goods[who.index()].worn.is_some_and(|a| a.effect().guard > 0) { Action::Defend } else { Action::Hit }
        } else if health <= STUNNED_BELOW {
            Action::Stunned
        } else if g.anim < g.swing_until {
            Action::Chop
        } else if g.conv.is_some() {
            Action::Listen
        } else {
            Action::Idle
        };
    }
    if g.conv.as_ref().is_some_and(|c| c.who == who) {
        return Action::Talk;
    }
    let mut action = None;
    for (_, t) in g.visible_talks() {
        if t.speaker == who {
            action = Some(Action::Talk);
            break;
        }
        if t.other == who {
            action = Some(Action::Listen);
        }
    }
    action.unwrap_or_else(|| {
        if health <= STUNNED_BELOW {
            return Action::Stunned;
        }
        let body = &g.sim.bodies()[who.index()];
        match body.activity {
            world::Activity::Work => work_action(&g.sim.world().person(who).trade),
            world::Activity::Sleep => Action::Sleep,
            _ => Action::Idle,
        }
    })
}

/// Frames of the player's swing at a beast, and of the whole blow with what it did (the hit taken after it).
const SWING: u64 = 14;
const BLOW: u64 = 40;

/// A standing body with this much health or less is dazed.
const STUNNED_BELOW: u8 = 8;

/// The motion of a trade at its work: the smith's and carpenter's hammer, the farmer's hoe, the
/// hands at the counter or bench of the rest of the trades that make or keep; none for those who only watch.
pub(crate) fn work_action(trade: &str) -> Action {
    match trade {
        "smith" | "carpenter" | "cooper" => Action::Hammer,
        "farmer" => Action::Dig,
        "newcomer" | "warden" | "acolyte" => Action::Idle,
        _ => Action::Tend,
    }
}

/// Whether a person carries a load in both arms: wood, planks, grain or flour in the hands.
pub(crate) fn carrying_of(g: &crate::game::Game, who: PersonId) -> bool {
    use world::things::Kind;
    g.life.living().is_some_and(|l| l.things.held_by(who).into_iter().any(|id| l.things.get(id).is_some_and(|t| matches!(t.kind, Kind::Wood | Kind::Plank | Kind::Grain | Kind::Flour))))
}

/// The frame of a standing action at the animation frame `anim`: a new one every eight frames, each
/// person out of step with the rest by their id.
pub(crate) fn pose_step(anim: u64, who: PersonId) -> u8 {
    ((anim / 8 + who.0 as u64) % 4) as u8
}

/// The seed the art crate draws a person's small details from.
pub(crate) fn seed_of(who: PersonId) -> u64 {
    who.0 as u64 + 1
}

/// One figure to draw: who, the seed of their details, the way they face and the step of their walk
/// (0 to 3; 0 also stands).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Dress {
    pub who: Person,
    pub seed: u64,
    pub facing: Facing,
    pub step: u8,
    /// Warm light from a lamp or a window at night: 0 (none) to 7 (the brightest), by `view::shades().warm`.
    pub light: u8,
}

pub(crate) fn facing_of(f: sim::Facing) -> Facing {
    match f {
        sim::Facing::Down => Facing::Down,
        sim::Facing::Up => Facing::Up,
        sim::Facing::Left => Facing::Left,
        sim::Facing::Right => Facing::Right,
    }
}

/// How many cells the cache keeps before it starts again: a few hundred looks at four facings,
/// four steps and a few sizes.
const CACHE_LIMIT: usize = 4096;

thread_local! {
    /// The drawn figures and portraits, kept by the drawing alone: the game does not know of them.
    static CACHE: RefCell<Store> = RefCell::new(Store::default());
}

/// The drawn pictures by their key text, each with the age of its last use, and how many draws made them.
#[derive(Default)]
struct Store {
    cells: std::collections::BTreeMap<String, (u64, Cell)>,
    next: u64,
    draws: usize,
}

impl Store {
    #[cfg(test)] fn len(&self) -> usize {
        self.cells.len()
    }

    #[cfg(test)]
    fn draws(&self) -> usize {
        self.draws
    }
}

/// Runs `f` on the cell of a key, drawn once and kept.
fn cached<R>(key: &LookKey, f: impl FnOnce(&Cell) -> R) -> R {
    CACHE.with(|c| {
        let mut c = c.borrow_mut();
        c.next += 1;
        let (age, text) = (c.next, key.text());
        if !c.cells.contains_key(&text) {
            if c.cells.len() >= CACHE_LIMIT {
                crate::view::sprites::evict_half(&mut c.cells);
            }
            let cell = key.draw();
            c.draws += 1;
            c.cells.insert(text.clone(), (age, cell));
        }
        c.cells.get_mut(&text).expect("the cell was just kept").0 = age;
        f(&c.cells[&text].1)
    })
}

/// How many cells the cache holds and how many draws made them, for tests.
#[cfg(test)]
pub(crate) fn cache_state() -> (usize, usize) {
    CACHE.with(|c| (c.borrow().len(), c.borrow().draws()))
}

/// The pixel box (x, y, w, h) that a figure of tile size `t` with its feet at (x, y) can cover.
pub(crate) fn bounds(x: i32, y: i32, t: i32) -> (i32, i32, i32, i32) {
    let (w, h) = people::figure_size(t);
    (x - w / 2, y - people::foot_row(t), w, h)
}

/// Draws a figure with the middle of its feet at (x, y), `t` pixels wide, a tile's width: the same
/// footprint and the same feet as the figures of the tile set.
pub(crate) fn draw(c: &mut Canvas, x: i32, y: i32, t: i32, d: &Dress) {
    let key = look_key("figure", d.seed, t, d.facing, d.step, &d.who);
    let (left, top, _, _) = bounds(x, y, t);
    let shadow = art::people::shadow(&d.who, t);
    cached(&key, |cell| {
        // The ground under the feet takes one step darker, whatever it is; the figure is drawn over it.
        for (k, &m) in shadow.px.iter().enumerate() {
            if m == art::people::SHADOW_MARK {
                let (i, j) = (k as i32 % shadow.w, k as i32 / shadow.w);
                if let Some(v) = c.at(left + i, top + j).map(pal::in_shadow) {
                    c.pixel(left + i, top + j, v);
                }
            }
        }
        // One handle on the warm maps for the whole figure; level 0 leaves every colour as it is.
        let shades = crate::view::shades();
        for j in 0..cell.h {
            for i in 0..cell.w {
                let v = cell.px[(j * cell.w + i) as usize];
                if v != art::CLEAR {
                    c.pixel(left + i, top + j, shades.warm(v, d.light));
                }
            }
        }
    });
}

/// Runs `f` on the cell of a figure drawn at tile size `t`, and on its foot in that cell: the same cell
/// `draw` blits, drawn once and kept.
pub(crate) fn with_cell<R>(d: &Dress, t: i32, f: impl FnOnce(&Cell, (i32, i32)) -> R) -> R {
    let key = look_key("figure", d.seed, t, d.facing, d.step, &d.who);
    let (left, top, _, _) = bounds(0, 0, t);
    cached(&key, |cell| f(cell, (-left, -top)))
}

/// The size of the card's picture, and the tile size its figure is drawn at.
pub(crate) const CARD: (i32, i32) = (42, 60);
const CARD_TILE: i32 = 40;

/// The card's picture of a person: the figure, front on, standing on grass with a strip of path,
/// with what they wear and hold.
pub(crate) fn card(who: &Person, seed: u64) -> Portrait {
    const CLEAR: u8 = 255;
    let (w, h) = CARD;
    let key = look_key("figure", seed, CARD_TILE, Facing::Down, 0, who);
    let mut px = vec![present::palette::GRASS; (w * h) as usize];
    for y in h - 6..h {
        px[(y * w) as usize..((y + 1) * w) as usize].fill(present::palette::PATH);
    }
    let (left, top, _, _) = bounds(w / 2, h - 4, CARD_TILE);
    let shadow = art::people::shadow(who, CARD_TILE);
    for (k, &m) in shadow.px.iter().enumerate() {
        let (x, y) = (left + k as i32 % shadow.w, top + k as i32 / shadow.w);
        if m == art::people::SHADOW_MARK && (0..w).contains(&x) && (0..h).contains(&y) {
            let at = (y * w + x) as usize;
            px[at] = pal::in_shadow(px[at]);
        }
    }
    cached(&key, |cell| {
        for j in 0..cell.h {
            for i in 0..cell.w {
                let v = cell.px[(j * cell.w + i) as usize];
                let (x, y) = (left + i, top + j);
                if v != art::CLEAR && (0..w).contains(&x) && (0..h).contains(&y) {
                    px[(y * w + x) as usize] = v;
                }
            }
        }
    });
    Portrait { w, px, clear: CLEAR }
}

/// The chat's small portrait: the art crate's portrait of the person at 12 pixels, without its
/// border (the chat's margin has its own), 10 by 10.
pub(crate) fn chip(who: &Person, seed: u64) -> Portrait {
    let key = look_key("portrait", seed, 6, Facing::Down, 0, who);
    let mut px = Vec::with_capacity(100);
    cached(&key, |cell| {
        for y in 1..11 {
            for x in 1..11 {
                px.push(cell.get(x, y));
            }
        }
    });
    Portrait { w: 10, px, clear: 255 }
}

/// The bust of a person, `size` pixels square (48, 72, 96): the art crate's portrait, head and shoulders, with what
/// they wear and hold drawn from the same description as their figure. The cell is kept in the cache by its size.
pub(crate) fn bust(who: &Person, seed: u64, size: i32) -> Portrait {
    let key = look_key("portrait", seed, size / 2, Facing::Down, 0, who);
    let mut px = Vec::with_capacity((size * size) as usize);
    cached(&key, |cell| {
        for y in 0..size {
            for x in 0..size {
                px.push(cell.get(x, y));
            }
        }
    });
    Portrait { w: size, px, clear: art::CLEAR }
}

#[cfg(test)]
mod tests;

/// Writes the player's street and card without and with a knife in hand, as BMP files, to the folder
/// named by the environment variable `PICS` (`cargo test -p app-game --release knife_pictures -- --ignored`).
#[cfg(test)]
#[test]
#[ignore]
fn knife_pictures() {
    let dir = std::env::var("PICS").expect("PICS names the folder");
    let mut g = crate::game::Game::new(&world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() }, 32);
    for (w, h) in [(960usize, 540usize), (640, 480)] {
        g.screen = crate::screen::Screen::from_table_at(crate::screen::TABLE, w as i32, h as i32).unwrap();
        for (name, item) in [("bare", None), ("knife", Some(Item::Knife)), ("jerkin", Some(Item::Jerkin))] {
            let goods = &mut g.soc.goods[g.player.index()];
            (goods.wielded, goods.worn) = match item {
                Some(Item::Jerkin) => (Some(Item::Knife), item),
                _ => (item, None),
            };
            let mut frame = platform::Frame::new(w, h);
            present::palette::apply(&present::palette::PALETTES[0], &mut frame);
            crate::view::frame(&mut frame, &mut g);
            std::fs::write(format!("{dir}/player-{name}-{w}x{h}.bmp"), crate::shot::bmp(&frame)).unwrap();
            // The card's picture of the player, four times the size, on its own.
            let card = card(&of(&g, g.player), seed_of(g.player));
            let mut small = platform::Frame::new(CARD.0 as usize * 4, CARD.1 as usize * 4);
            present::palette::apply(&present::palette::PALETTES[0], &mut small);
            for (i, &p) in card.px.iter().enumerate() {
                let (x, y) = (i as i32 % CARD.0, i as i32 / CARD.0);
                Canvas::new(&mut small).fill(x * 4, y * 4, 4, 4, p);
            }
            std::fs::write(format!("{dir}/card-{name}-{w}x{h}.bmp"), crate::shot::bmp(&small)).unwrap();
        }
    }
}

#[cfg(test)]
mod shared_cell_tests {
    use super::*;

    #[test]
    fn a_figure_cell_is_shared_with_its_drawing() {
        let g = crate::game::Game::new(&world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() }, 32);
        let d = Dress { who: of(&g, g.player), seed: seed_of(g.player), facing: Facing::Down, step: 0, light: 0 };
        let mut f = platform::Frame::new(64, 64);
        draw(&mut Canvas::new(&mut f), 32, 60, 32, &d);
        let drawn = cache_state();
        let (w, foot) = with_cell(&d, 32, |cell, foot| (cell.w, foot));
        assert_eq!(cache_state(), drawn, "the cell is found in the cache, not drawn again");
        let (left, top, _, _) = bounds(32, 60, 32);
        assert_eq!(foot, (32 - left, 60 - top), "the foot is where draw puts the feet");
        assert!(w > 0);
    }
}
