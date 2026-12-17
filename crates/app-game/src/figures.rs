//! People drawn by the art crate: the layered figure in the world, on the card and in the chat.
//!
//! `person_of` is the one place where a person's record (their look, age and what they hold) becomes
//! the art crate's description. It is a pure function: the same person always gives the same
//! description, and equipment worn or held changes only the layers it belongs to, so a change of
//! equipment shows at once in every picture. Pictures are drawn through the art crate's cache
//! (`art::cache::Cache`): one figure is drawn once for a description, a facing, a step and a size.

use art::asset::person_key;
use art::cache::Cache;
use art::people::{self, Action, Accessory, Age, BodyWear, Build, Clothing, Facing, HairStyle, HeadWear, Held, Mood, Person};
use art::Cell;
use kernel::PersonId;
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

/// The art crate's description of a person from their record: `look` and `age` as the world has
/// them, `goods` for what is worn on the body (a jerkin; a coat shows as mail, the grey armour the
/// crate has) and wielded (a knife, a spear or a bow in the hand). A person whose hair is covered
/// wears a cap in the cloth colour.
pub(crate) fn person_of(id: PersonId, look: Look, age: u8, goods: &Holdings) -> Person {
    let h = mix(id);
    let age = match age {
        0..=15 => Age::Child,
        16..=59 => Age::Adult,
        _ => Age::Old,
    };
    let adult = age != Age::Child;
    let clothing = [Clothing::Tunic, Clothing::Tunic, Clothing::Coat, Clothing::Dress, Clothing::Dress, Clothing::Robe][(h % 6) as usize];
    let spare = (h >> 8) & 1 == 1;
    let (hair_style, head, head_color) = match look.hair_style % 4 {
        0 => (if spare { HairStyle::Curly } else { HairStyle::Short }, HeadWear::Bare, 0),
        1 => (if spare { HairStyle::Tied } else { HairStyle::Long }, HeadWear::Bare, 0),
        2 => (HairStyle::Bald, HeadWear::Bare, 0),
        _ => (HairStyle::Short, HeadWear::Hat, look.cloth % 8),
    };
    Person {
        build: [Build::Slight, Build::Average, Build::Stocky][(look.build % 3) as usize],
        age,
        skin: look.skin % 4,
        hair_style,
        hair: look.hair % 8,
        beard: adult && !matches!(clothing, Clothing::Dress) && (h >> 16) % 5 < 2,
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
    }
}

/// The description of a person of the game, the player included: their record, and the expression
/// their feelings show now (the player's own tension for the player).
pub(crate) fn of(g: &crate::game::Game, who: PersonId) -> Person {
    let goods = g.soc.goods[who.index()];
    if who == g.player {
        Person { mood: mood_of(g.player_tension.expression()), ..person_of(who, g.look, PLAYER_AGE, &goods) }
    } else {
        let p = g.sim.world().person(who);
        Person { mood: mood_of(g.sim.tension(who).expression()), ..person_of(who, p.look, p.age, &goods) }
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

/// What a figure is doing, from the real state of the person: the body's motion, the town's talk around
/// them, their routine and what they hold. `action_of` picks the animation from it, and nothing here is
/// random: the same state gives the same action.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) struct Doing {
    /// Walking (the body moves).
    pub moving: bool,
    /// Moving at the faster pace: the player running, a resident hurrying (anxious).
    pub hurrying: bool,
    /// A bubble of the person's speech is up, or they are in the player's conversation as the one who answers.
    pub speaking: bool,
    /// Standing near someone who speaks.
    pub listening: bool,
    /// At work at their place, by the trade: hammer, dig or tend.
    pub working: Option<Action>,
    /// Swinging an axe at a tree (the player, after a tree is felled).
    pub chopping: bool,
}

/// The action of the figure for a state: a blow at a tree before everything, then motion, then speech,
/// then attention, then work, and standing when none of these.
pub(crate) fn action_of(d: &Doing) -> Action {
    if d.chopping {
        Action::Chop
    } else if d.moving {
        if d.hurrying { Action::Run } else { Action::Walk }
    } else if d.speaking {
        Action::Talk
    } else if d.listening {
        Action::Listen
    } else if let Some(work) = d.working {
        work
    } else {
        Action::Idle
    }
}

/// The action of a trade at work: a smith or a carpenter hammers, a farmer digs, anyone else tends
/// (a counter, a hearth, a bench).
pub(crate) fn craft_of(trade: &str) -> Action {
    match trade {
        "smith" | "carpenter" => Action::Hammer,
        "farmer" => Action::Dig,
        _ => Action::Tend,
    }
}

/// The frame, 0 to 3, of an action at the animation clock `tick`, each person out of step with the
/// rest by their id. Pure: the same clock gives the same frame. A walk changes frame every 6 ticks (as
/// it always has), a run every 4, a speaker's mouth every 8, a listener's nod every 20.
pub(crate) fn frame_of(action: Action, tick: u64, id: PersonId) -> u8 {
    let per = match action {
        Action::Idle => return 0,
        Action::Walk => 6,
        Action::Run => 4,
        Action::Talk => 8,
        Action::Listen => 20,
        Action::Hammer => 10,
        Action::Dig => 14,
        Action::Tend => 12,
        Action::Chop => 6,
    };
    ((tick / per + id.0 as u64) % 4) as u8
}

/// The turn from one tile to another as a facing: along the longer way, the vertical when equal.
pub(crate) fn turn_to(from: world::Pos, to: world::Pos) -> Option<sim::Facing> {
    let (dx, dy) = (to.x - from.x, to.y - from.y);
    match (dx, dy) {
        (0, 0) => None,
        _ if dx.abs() > dy.abs() => Some(if dx < 0 { sim::Facing::Left } else { sim::Facing::Right }),
        _ => Some(if dy < 0 { sim::Facing::Up } else { sim::Facing::Down }),
    }
}

/// How near, in tiles, a person stands to hear a speaker and turn to them.
const EARSHOT: i32 = 3;

/// Who is speaking now and where: the people with a bubble up and the one who answers the player.
pub(crate) fn speakers(g: &crate::game::Game) -> Vec<(PersonId, world::Pos)> {
    let mut out: Vec<(PersonId, world::Pos)> = g.bubbles.iter().filter(|b| b.until > g.age).map(|b| (b.who, g.tile_of(b.who))).collect();
    if let Some(c) = &g.conv {
        if !out.iter().any(|s| s.0 == c.who) {
            out.push((c.who, g.tile_of(c.who)));
        }
    }
    out
}

/// The real state of a person now, and the way they turn to a speaker if they listen. `moving` and
/// `hurrying` come from the body (the player's from the keys); the rest from the town and the game.
pub(crate) fn doing_of(g: &crate::game::Game, who: PersonId, moving: bool, hurrying: bool, speakers: &[(PersonId, world::Pos)]) -> (Doing, Option<sim::Facing>) {
    let here = g.tile_of(who);
    let speaking = speakers.iter().any(|s| s.0 == who);
    let nearest = speakers.iter().filter(|s| s.0 != who && s.1.steps_to(here) <= EARSHOT).min_by_key(|s| (s.1.steps_to(here), s.0));
    let listening = !moving && !speaking && nearest.is_some();
    let turn = nearest.filter(|_| listening).and_then(|s| turn_to(here, s.1));
    let working = (!moving && g.room.is_none() && who != g.player && g.sim.bodies()[who.index()].activity == world::Activity::Work).then(|| craft_of(&g.sim.world().person(who).trade));
    let chopping = who == g.player && g.chop.is_some_and(|(at, _)| g.anim.saturating_sub(at) < CHOP_FRAMES && g.anim >= at);
    (Doing { moving, hurrying: moving && hurrying, speaking, listening, working, chopping }, turn)
}

/// How long the swing of an axe at a felled tree lasts, in animation frames: two rounds of four frames.
pub(crate) const CHOP_FRAMES: u64 = 48;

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
    static CACHE: RefCell<Cache> = RefCell::new(Cache::new());
}

/// Runs `f` on the cell of a key, drawn once and kept.
fn cached<R>(key: &art::asset::Key, f: impl FnOnce(&Cell) -> R) -> R {
    CACHE.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() >= CACHE_LIMIT {
            *c = Cache::new();
        }
        f(c.get(key).expect("a key of a person is valid"))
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
    let key = person_key("figure", d.seed, t, d.facing, d.step, &d.who);
    let (left, top, _, _) = bounds(x, y, t);
    let shadow = art::people::shadow(&d.who, t);
    cached(&key, |cell| {
        // The ground under the feet takes one step darker, whatever it is; the figure is drawn over it.
        for (k, &m) in shadow.px.iter().enumerate() {
            if m == art::people::SHADOW_MARK {
                let (i, j) = (k as i32 % shadow.w, k as i32 / shadow.w);
                if let Some(v) = c.at(left + i, top + j).and_then(pal::shaded) {
                    c.pixel(left + i, top + j, v);
                }
            }
        }
        for j in 0..cell.h {
            for i in 0..cell.w {
                let v = cell.px[(j * cell.w + i) as usize];
                if v != art::CLEAR {
                    c.pixel(left + i, top + j, v);
                }
            }
        }
    });
}

/// The size of the card's picture, and the tile size its figure is drawn at.
pub(crate) const CARD: (i32, i32) = (42, 60);
const CARD_TILE: i32 = 40;

/// The card's picture of a person: the figure, front on, standing on grass with a strip of path,
/// with what they wear and hold.
pub(crate) fn card(who: &Person, seed: u64) -> Portrait {
    const CLEAR: u8 = 255;
    let (w, h) = CARD;
    let key = person_key("figure", seed, CARD_TILE, Facing::Down, 0, who);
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
            if let Some(v) = pal::shaded(px[at]) {
                px[at] = v;
            }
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
    let key = person_key("portrait", seed, 6, Facing::Down, 0, who);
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Game;

    fn game() -> Game {
        Game::new(&world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() }, 32)
    }

    fn dress(who: Person) -> Dress {
        Dress { who, seed: 1, facing: Facing::Down, step: 0 }
    }

    fn pixels(d: &Dress, t: i32) -> Vec<u8> {
        let mut f = platform::Frame::new(64, 80);
        let mut c = Canvas::new(&mut f);
        c.clear(255);
        draw(&mut c, 32, 60, t, d);
        f.pixels
    }

    #[test]
    fn the_same_person_always_gives_the_same_description() {
        let g = game();
        for i in 0..g.sim.world().people.len() as u32 {
            let who = PersonId(i);
            assert_eq!(of(&g, who), of(&g, who));
            let p = g.sim.world().person(who);
            let described = person_of(who, p.look, p.age, &g.soc.goods[i as usize]);
            assert_eq!(of(&g, who), Person { mood: of(&g, who).mood, ..described }, "the record, and the face it shows");
        }
    }

    #[test]
    fn each_expression_of_the_game_has_its_own_face() {
        let moods: Vec<Mood> = [Expression::Content, Expression::Neutral, Expression::Worried, Expression::Angry, Expression::Wary].into_iter().map(mood_of).collect();
        assert_eq!(moods, [Mood::Smile, Mood::Neutral, Mood::Surprise, Mood::Frown, Mood::Wary]);
        // Each mood draws its own face in the figure; the calm one is the neutral face.
        let bare = person_of(PersonId(4), Look { skin: 1, hair: 2, hair_style: 0, cloth: 3, build: 1 }, 30, &Holdings::default());
        let calm = pixels(&dress(bare), 32);
        for m in moods {
            assert_eq!(pixels(&dress(Person { mood: m, ..bare }), 32) == calm, m == Mood::Neutral, "{m:?} draws its own face");
        }
    }

    #[test]
    fn a_blink_is_one_frame_in_210_and_out_of_step_by_id() {
        let who = person_of(PersonId(2), Look::default(), 30, &Holdings::default());
        let blinks = |id: u32| -> Vec<u64> {
            (0..2100).filter(|&a| {
                let mut p = who;
                alive(&mut p, a, PersonId(id), true);
                p.blink
            }).collect()
        };
        let (a, b) = (blinks(1), blinks(2));
        assert_eq!(a.len(), 10, "one frame in 210");
        assert_ne!(a, b, "people blink out of step");
        let mut walking = who;
        alive(&mut walking, 0, PersonId(1), false);
        assert!(!walking.blink && !walking.breath, "a walker neither blinks nor breathes");
    }

    #[test]
    fn a_standing_figure_breathes_on_a_slow_cycle() {
        let who = person_of(PersonId(2), Look::default(), 30, &Holdings::default());
        let breath: Vec<bool> = (0..360).map(|a| {
            let mut p = who;
            alive(&mut p, a, PersonId(3), true);
            p.breath
        }).collect();
        let runs = breath.windows(2).filter(|w| w[0] != w[1]).count();
        assert!((6..=8).contains(&runs), "a breath every 90 frames: {runs} changes in 360 frames");
    }

    #[test]
    fn the_villagers_are_told_apart() {
        let g = game();
        let all: Vec<Person> = (0..g.sim.world().people.len() as u32).map(|i| of(&g, PersonId(i))).collect();
        for (i, a) in all.iter().enumerate() {
            for b in &all[i + 1..] {
                assert_ne!(a, b);
            }
        }
    }

    #[test]
    fn equipment_worn_and_held_maps_to_its_layers() {
        let look = Look { skin: 1, hair: 2, hair_style: 0, cloth: 3, build: 1 };
        let bare = person_of(PersonId(4), look, 30, &Holdings::default());
        assert_eq!((bare.held, bare.body), (Held::Nothing, BodyWear::Nothing));
        for (item, held) in [(Item::Knife, Held::Knife), (Item::Spear, Held::Spear), (Item::Bow, Held::Bow)] {
            let p = person_of(PersonId(4), look, 30, &Holdings { wielded: Some(item), ..Default::default() });
            assert_eq!((p.held, Person { held: Held::Nothing, ..p }), (held, bare), "{item:?} changes the held layer only");
        }
        for (item, body) in [(Item::Jerkin, BodyWear::Jerkin), (Item::Coat, BodyWear::Mail)] {
            let p = person_of(PersonId(4), look, 30, &Holdings { worn: Some(item), ..Default::default() });
            assert_eq!((p.body, Person { body: BodyWear::Nothing, ..p }), (body, bare), "{item:?} changes the body layer only");
        }
        // What cannot be held or worn changes nothing.
        assert_eq!(person_of(PersonId(4), look, 30, &Holdings { wielded: Some(Item::Bread), ..Default::default() }), bare);
        assert_ne!(pixels(&dress(bare), 32), pixels(&dress(Person { held: Held::Knife, ..bare }), 32));
    }

    #[test]
    fn a_figure_is_drawn_once_and_keeps_its_tile_footprint_and_feet() {
        let who = person_of(PersonId(2), Look { skin: 0, hair: 1, hair_style: 1, cloth: 5, build: 2 }, 40, &Holdings::default());
        let d = dress(who);
        for t in [16, 32, 48] {
            let before = cache_state().1;
            let first = pixels(&d, t);
            assert_eq!(cache_state().1, before + 1, "the first draw at {t}");
            assert_eq!(first, pixels(&d, t));
            assert_eq!(cache_state().1, before + 1, "the second draw at {t} came from the cache");
            let (w, h) = (64usize, 80usize);
            let cols: Vec<usize> = (0..w).filter(|&x| (0..h).any(|y| first[y * w + x] != 255)).collect();
            let rows: Vec<usize> = (0..h).filter(|&y| (0..w).any(|x| first[y * w + x] != 255)).collect();
            let t = t as usize;
            assert!(cols.last().unwrap() - cols[0] < t, "wider than a tile at {t}");
            assert!(cols[0] >= 32 - t / 2 && *cols.last().unwrap() < 32 + t / 2, "outside the tile's columns at {t}");
            assert!((60..=60 + t / 8).contains(rows.last().unwrap()), "the feet moved at {t}: last row {}", rows.last().unwrap());
        }
    }

    #[test]
    fn the_card_follows_what_the_player_holds_at_once() {
        let mut g = game();
        let before = crate::side::focus::model(&g).portrait.unwrap();
        assert_eq!(before, crate::side::focus::model(&g).portrait.unwrap());
        g.soc.goods[g.player.index()].wielded = Some(Item::Knife);
        let after = crate::side::focus::model(&g).portrait.unwrap();
        assert_ne!(before, after, "a knife in the hand shows on the card");
        let me = Dress { who: of(&g, g.player), seed: seed_of(g.player), facing: Facing::Down, step: 0 };
        assert_eq!(me.who.held, Held::Knife);
        g.soc.goods[g.player.index()].wielded = None;
        assert_eq!(before, crate::side::focus::model(&g).portrait.unwrap(), "put away, the card is as it was");
    }

    /// The shadow is the ground beneath the feet one step darker: on grass it is the grass's shade,
    /// on the path the path's, and never the old green of the figure's own shadow.
    #[test]
    fn the_shadow_takes_the_colour_of_the_ground_beneath() {
        let who = person_of(PersonId(2), Look { skin: 0, hair: 1, hair_style: 1, cloth: 5, build: 2 }, 40, &Holdings::default());
        let (t, d) = (32, dress(who));
        let shadow = art::people::shadow(&who, t);
        let figure = art::people::figure(&who, Facing::Down, 0, d.seed, t);
        let (left, top, _, _) = bounds(32, 60, t);
        let under = |ground: u8| -> Vec<(u8, u8)> {
            let mut f = platform::Frame::new(64, 80);
            let mut c = Canvas::new(&mut f);
            c.clear(ground);
            draw(&mut c, 32, 60, t, &d);
            let mut out = Vec::new();
            for j in 0..shadow.h {
                for i in 0..shadow.w {
                    if shadow.get(i, j) == art::people::SHADOW_MARK && figure.get(i, j) == art::CLEAR {
                        out.push((ground, f.pixels[((top + j) * 64 + left + i) as usize]));
                    }
                }
            }
            out
        };
        let (grass, path) = (under(present::palette::GRASS), under(present::palette::PATH));
        assert!(grass.len() > 10, "the figure has a shadow beyond its own pixels: {}", grass.len());
        assert!(grass.iter().all(|&(_, p)| p == present::palette::SHADE_GRASS), "grass shadow {grass:?}");
        assert!(path.iter().all(|&(_, p)| p == present::palette::SHADE_PATH), "path shadow {path:?}");
        assert!(grass.iter().chain(&path).all(|&(_, p)| p != present::palette::LEAF_ALT));
    }

    #[test]
    fn the_chat_portrait_is_ten_by_ten_and_clear_of_nothing() {
        let g = game();
        let c = chip(&of(&g, PersonId(3)), seed_of(PersonId(3)));
        assert_eq!((c.w, c.px.len()), (10, 100));
        assert!(c.px.iter().all(|&p| p != 255));
        assert_ne!(c, chip(&of(&g, PersonId(4)), seed_of(PersonId(4))));
    }
}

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
