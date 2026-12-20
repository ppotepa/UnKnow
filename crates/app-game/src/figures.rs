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

    /// The trade at its work makes the motion of that trade; the watchers stand.
    #[test]
    fn each_trade_has_its_motion() {
        assert_eq!(work_action("smith"), Action::Hammer);
        assert_eq!(work_action("farmer"), Action::Dig);
        assert_eq!(work_action("host"), Action::Tend);
        assert_eq!(work_action("warden"), Action::Idle);
        for &t in world::social::TRADES {
            assert_eq!(work_action(t) == Action::Idle, matches!(t, "newcomer" | "warden" | "acolyte"), "{t}");
        }
    }

    /// The player's action follows the game: a walk, a run, the swing after a felling, a talk open.
    #[test]
    fn the_players_action_follows_the_state_of_the_game() {
        let mut g = game();
        let me = g.player;
        assert_eq!(action_of(&g, me, false), Action::Idle);
        assert_eq!(action_of(&g, me, true), Action::Walk);
        g.running = true;
        assert_eq!(action_of(&g, me, true), Action::Run);
        assert_eq!(action_of(&g, me, false), Action::Idle, "running on the spot is a stand");
        g.running = false;
        g.anim = 100;
        g.swing_until = 140;
        assert_eq!(action_of(&g, me, false), Action::Chop);
        g.anim = 140;
        assert_eq!(action_of(&g, me, false), Action::Idle, "the swing ends");
    }

    /// The blow the player struck shows in their body: the swing at once, then the throw-back when a beast gored
    /// them; a blow long past shows nothing. The probe's rows and the picture read the same `action_of`.
    #[test]
    fn the_players_blows_and_wounds_show() {
        use overmind::Blow;
        let mut g = game();
        let me = g.player;
        g.anim = 500;
        g.struck = Some((0, Blow::Killed, 500));
        assert_eq!(action_of(&g, me, false), Action::Attack);
        g.anim = 520;
        assert_eq!(action_of(&g, me, false), Action::Idle, "a kill leaves only the swing");
        g.struck = Some((0, Blow::Wounded(6), 500));
        assert_eq!(action_of(&g, me, false), Action::Hit, "gored: thrown back after the swing");
        g.anim = 560;
        assert_eq!(action_of(&g, me, false), Action::Idle);
        #[cfg(feature = "probe")]
        assert!(crate::probe::state(&g).iter().any(|l| l.starts_with("player") && l.contains("action=idle")), "the player row carries the action");
    }

    /// Defend, stunned and death have a state (6G4): armour braces against a goring, little health dazes, none lies dead;
    /// the same for the people of the town.
    #[test]
    fn defend_stunned_and_death_follow_health_and_armour() {
        use overmind::Blow;
        let mut g = game();
        let me = g.player;
        g.anim = 500;
        g.struck = Some((0, Blow::Wounded(6), 500 - 20));
        assert_eq!(action_of(&g, me, false), Action::Hit, "bare: thrown back");
        g.soc.goods[me.index()].worn = Some(world::items::Item::Coat);
        assert_eq!(action_of(&g, me, false), Action::Defend, "armoured: braced");
        g.struck = None;
        g.soc.health[me.index()] = 5;
        assert_eq!(action_of(&g, me, false), Action::Stunned);
        g.soc.health[me.index()] = 0;
        assert_eq!(action_of(&g, me, false), Action::Death);
        assert_eq!(action_of(&g, me, true), Action::Death, "the dead do not walk");
        let other = PersonId(0);
        g.soc.health[other.index()] = 60;
        let calm = action_of(&g, other, false);
        assert_ne!(calm, Action::Death);
        g.soc.health[other.index()] = 3;
        assert_eq!(action_of(&g, other, false), Action::Stunned);
        g.soc.health[other.index()] = 0;
        assert_eq!(action_of(&g, other, false), Action::Death);
    }

    /// A person asleep (their routine says so, and they stand) lies down: the action is sleep, the picture is the
    /// lying figure, and the probe row says so.
    #[test]
    fn people_asleep_lie_down() {
        let mut g = game();
        let mut seen = 0;
        for _ in 0..40 {
            for _ in 0..600 {
                g.step();
            }
            for i in 0..g.player.0 {
                let who = PersonId(i);
                let body = g.sim.bodies()[i as usize];
                if body.activity != world::Activity::Sleep || body.moving {
                    continue;
                }
                seen += 1;
                assert_eq!(action_of(&g, who, false), Action::Sleep, "person {i}");
                let up = pixels(&crate::view::dress_for(&g, who, sim::Facing::Down, 0, Action::Idle), 32);
                let down = pixels(&crate::view::dress_for(&g, who, sim::Facing::Down, 0, Action::Sleep), 32);
                assert_ne!(up, down);
            }
            if seen > 0 {
                break;
            }
        }
        assert!(seen > 0, "somebody sleeps in forty rounds");
    }

    /// A person drawn lying draws the same way through the game's cache: each of the six new actions is a picture
    /// of its own on the canvas.
    #[test]
    fn each_new_action_is_a_picture_of_its_own() {
        let g = game();
        let who = g.player;
        let all = [Action::Attack, Action::Defend, Action::Hit, Action::Stunned, Action::Sleep, Action::Death];
        let pics: Vec<Vec<u8>> = all.iter().map(|&a| pixels(&crate::view::dress_for(&g, who, sim::Facing::Right, 0, a), 32)).collect();
        for i in 0..pics.len() {
            for j in i + 1..pics.len() {
                assert_ne!(pics[i], pics[j], "{:?} and {:?} are drawn alike", all[i], all[j]);
            }
        }
    }

    /// A person at their work, standing, shows the motion of their trade, and the picture is not the idle one.
    #[test]
    fn people_at_work_show_their_trade_and_differ_from_idle() {
        let mut g = game();
        let mut seen = 0;
        for _ in 0..60 {
            for _ in 0..600 {
                g.step();
            }
            for i in 0..g.player.0 {
                let who = PersonId(i);
                let body = g.sim.bodies()[i as usize];
                if body.activity != world::Activity::Work || body.moving || !g.with_player(who) {
                    continue;
                }
                let want = work_action(&g.sim.world().person(who).trade);
                assert_eq!(action_of(&g, who, false), want, "person {i}");
                if want != Action::Idle {
                    seen += 1;
                    let idle = crate::view::dress_for(&g, who, sim::Facing::Right, 0, Action::Idle);
                    let work: Vec<Vec<u8>> = (0..4).map(|f| pixels(&Dress { step: f, ..crate::view::dress_for(&g, who, sim::Facing::Right, 0, want) }, 32)).collect();
                    assert!(work.iter().any(|w| *w != pixels(&idle, 32)), "{want:?} differs from idle");
                    assert!(work.iter().any(|w| *w != work[0]), "{want:?} moves");
                }
            }
            if seen > 0 {
                break;
            }
        }
        assert!(seen > 0, "somebody was seen at work");
    }

    /// The player's frames: the walk, the run and the chop each draw their own figure.
    #[test]
    fn walk_run_and_chop_draw_different_figures() {
        let g = game();
        let me = g.player;
        let pic = |a: Action, step: u8| pixels(&Dress { step, ..crate::view::dress_for(&g, me, sim::Facing::Right, 1, a) }, 32);
        assert_ne!(pic(Action::Walk, 1), pic(Action::Run, 1));
        assert_ne!(pic(Action::Walk, 1), pic(Action::Chop, 2));
        assert_ne!(pic(Action::Idle, 0), pic(Action::Talk, 1));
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
