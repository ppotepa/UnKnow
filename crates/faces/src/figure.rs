//! The whole person in the world: the character engine's figure on its skeleton, small, in the game's palette.
//!
//! A figure is one of a finite set of pictures: for a walk they go by the ground passed, so that the feet stand still
//! on it, and for the rest by the clock. The game keeps each picture it has shown. The figure has a style of its own,
//! apart from the portrait's, over the engine's shared profiles.

use crate::person::{color, gear, hat, outfit, pick, wear, IRIS};
use crate::retro;
use art::cell::Cell;
use art::people::{self, Action, BodyWear, Garment, Gear, Healing, Held, HurtPart, Mood};
use present::palette as pal;
use procedural_characters::character as pc;
use procedural_characters::figure::actor::{Action as Act, Actor, Passing};
use procedural_characters::figure::person::{self as fp, Feelings, Wound, WoundPart};
use procedural_characters::figure::picture::{Frame, Painter};
use procedural_characters::figure::style::{shapes, Style, Value, View};
use procedural_characters::figure::{paint, pass_time, tempo_of, travel, Seen, Settings};
use std::cell::RefCell;
use std::sync::OnceLock;

/// How far down the camera looks on the people of a room, in degrees. On the street it is the `pitch` of the style.
const ROOM_PITCH: f64 = 20.0;
/// A grown person beside the width of a tile: 96 pixels at a tile of 64.
const TALL: f64 = 1.5;
/// The room round a figure, in heights of a grown person: its width, over the foot and under it. A spear held up, one who
/// lies and a blow toward the viewer all fit, seen from 45 degrees above.
const ROOM: [f64; 3] = [2.4, 1.75, 0.7];
/// The game's steps in a second.
const SECOND: f64 = 60.0;

/// What a person does and which picture of it is shown.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Moment {
    pub action: Action,
    pub picture: u16,
}

/// How a person stands in the world now.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Stance {
    /// Eighths of a turn: 0 to the viewer, 2 to the right, 4 away, 6 to the left.
    pub turn: u8,
    /// Seen in a room, where the camera comes down and faces show; the street is seen from high above.
    pub indoors: bool,
    pub now: Moment,
    /// On the way from what they did before: that, and how much of the way is done, in sixteenths.
    pub from: Option<(Moment, u8)>,
}

impl Stance {
    pub fn at(turn: u8, action: Action) -> Stance {
        Stance { turn, indoors: false, now: Moment { action, picture: 0 }, from: None }
    }
}

/// What follows the last picture.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum After {
    /// The first again.
    Again,
    /// The same pictures backward: for what has no beat, so that nothing jumps.
    Back,
    /// It stays.
    Stay,
}

/// When the next picture is due.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pace {
    /// By the ground passed, in 256ths of a tile.
    Ground { way: u64, count: u16 },
    /// By the game's steps.
    Clock { hold: u64, count: u16, after: After },
}

impl Pace {
    pub fn picture(self, steps: u64, ground: u64) -> u16 {
        let (n, count, after) = match self {
            Pace::Ground { way, count } => (ground / way.max(1), u64::from(count), After::Again),
            Pace::Clock { hold, count, after } => (steps / hold.max(1), u64::from(count), after),
        };
        let count = count.max(1);
        let at = match after {
            After::Again => n % count,
            After::Stay => n.min(count - 1),
            After::Back => {
                let round = (2 * (count - 1)).max(1);
                let k = n % round;
                if k < count { k } else { round - k }
            }
        };
        at as u16
    }
}

/// How the pictures of an action lie on its time.
enum Plan {
    /// Pictures to a cycle of the legs, and cycles before the first comes again.
    Steps(u16, u16),
    /// The steps a picture is held, the cycles shown, and what follows.
    Beats(u64, f64, After),
    /// Once, from one phase to another: the steps a picture is held, and how many there are.
    Once(u64, u16, [f64; 2]),
}

fn plan(action: Action) -> Plan {
    match action {
        Action::Walk | Action::Run => Plan::Steps(12, 2),
        Action::Idle | Action::Talk | Action::Listen => Plan::Beats(10, 4.0, After::Back),
        Action::Stunned => Plan::Beats(6, 2.0, After::Again),
        Action::Sleep => Plan::Beats(12, 2.0, After::Again),
        Action::Death => Plan::Once(1, 1, [0.0, 0.0]),
        // the game shows a blow as it falls: the end of the swing, the hit, the way out of it
        Action::Attack => Plan::Once(3, 10, [0.32, 0.8]),
        Action::Chop => Plan::Once(3, 14, [0.42, 0.95]),
        Action::Hit => Plan::Once(3, 14, [0.02, 0.62]),
        Action::Defend => Plan::Once(4, 10, [0.0, 0.4]),
        Action::Hammer | Action::Dig | Action::Tend | Action::Saw | Action::Sew => Plan::Beats(5, 3.0, After::Again),
        Action::Serve => Plan::Beats(5, 4.0, After::Again),
    }
}

fn act(action: Action) -> Act {
    match action {
        Action::Idle | Action::Talk => Act::Idle,
        Action::Walk => Act::Walk,
        Action::Run => Act::Run,
        Action::Listen => Act::Listen,
        Action::Hammer => Act::Hammer,
        Action::Dig => Act::Dig,
        Action::Tend => Act::Tend,
        Action::Serve => Act::Serve,
        Action::Saw => Act::Saw,
        Action::Sew => Act::Sew,
        Action::Chop => Act::Chop,
        Action::Attack => Act::Strike,
        Action::Defend => Act::Defend,
        Action::Hit => Act::Hit,
        Action::Stunned => Act::Stunned,
        Action::Sleep => Act::Sleep,
        Action::Death => Act::Death,
    }
}

/// How the figures are drawn and what kind of people they are, as the page of the prototype writes it. It is set apart
/// from the portraits' (`crate::style`).
const STYLE_FILE: &str = include_str!("figure-style.json");

/// The settings of the style file.
fn settings() -> Settings {
    crate::folk::STYLES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let mut settings = Settings::default();
    let left = settings.read(STYLE_FILE).expect("figure-style.json is JSON");
    assert!(left.is_empty(), "figure-style.json: not known {left:?}");
    settings
}

/// The style of the figures; with `build` people are built like that and not as the file says. How people move is no
/// part of it: that comes from who they are.
fn style(build: Option<usize>) -> Style {
    let mut settings = settings();
    if let Some(shape) = build.and_then(|n| shapes().into_iter().nth(n)) {
        settings.styles.figure.shape = shape.name;
    }
    let own = &mut settings.styles.figure.own;
    own.retain(|(name, _)| !Style::NUMBERS.iter().any(|n| n.group == "motion" && n.name == name));
    // The town walks fast for its size: longer steps, so that the legs need not hurry.
    own.push(("stride".into(), Value::Number(1.35)));
    settings.styles.style(View::Figure)
}

/// The styles of people of one build.
pub(crate) struct Build {
    pub(crate) usual: Style,
    /// Of those who walk: no two steps differ, so that one cycle makes all of a walk.
    pub(crate) striding: Style,
}

/// How people may be built, as the character engine names it: a build is a place in this list.
pub fn builds() -> Vec<String> {
    shapes().into_iter().map(|s| s.title.into_owned()).collect()
}

/// The styles of a build, or of the one the style file says; made once for all threads.
fn build(n: Option<usize>) -> &'static Build {
    const MOST: usize = 16;
    static ALL: [OnceLock<Build>; MOST] = [const { OnceLock::new() }; MOST];
    // the first place is the file's own
    ALL[n.map_or(0, |n| (n + 1).min(MOST - 1))].get_or_init(|| {
        let usual = style(n);
        Build { striding: Style { vary: 0.0, ..usual.clone() }, usual }
    })
}

thread_local! {
    static PAINTER: RefCell<Painter> = RefCell::new(Painter::default());
}

/// A person of the game as the engine's figure takes them.
pub(crate) struct Known {
    pub(crate) person: fp::Person,
    pub(crate) feel: Feelings,
    pub(crate) build: &'static Build,
}

impl Known {
    /// The person, of a build of `builds`, or of the game's own.
    pub(crate) fn new(who: &people::Person, seed: u64, of: Option<usize>) -> Known {
        Known { person: person_of(who, seed), feel: feelings_of(who), build: build(of) }
    }

    pub(crate) fn actor<'a>(&'a self, style: &'a Style, action: Action) -> Actor<'a> {
        Actor {
            talk: action == Action::Talk,
            // the tree that is felled stands in the world already
            place: action != Action::Chop,
            ..Actor::new(style, &self.person, &self.feel, act(action))
        }
    }

    /// The person in a moment, and the seconds that go with it.
    pub(crate) fn at<'a>(&'a self, style: &'a Style, moment: Moment) -> (Actor<'a>, f64) {
        let mut who = self.actor(style, moment.action);
        let n = f64::from(moment.picture);
        let cycle = who.action.time() / tempo_of(&who);
        let cycles = match plan(moment.action) {
            Plan::Steps(to_cycle, _) => n / f64::from(to_cycle),
            Plan::Beats(hold, rounds, _) => n / f64::from(beats(cycle, hold, rounds)) * rounds,
            Plan::Once(_, count, [from, to]) => from + (to - from) * n / f64::from(count),
        };
        (who.cycle, who.phase) = (cycles.floor(), cycles - cycles.floor());
        (who, cycles * cycle)
    }
}

/// How many pictures some cycles take.
fn beats(cycle: f64, hold: u64, rounds: f64) -> u16 {
    ((rounds * cycle * SECOND / hold as f64).round() as u16).max(1)
}

impl Known {
    /// How the pictures of what the person does follow each other.
    pub(crate) fn pace(&self, action: Action) -> Pace {
        let one = self.actor(&self.build.usual, action);
        match plan(action) {
            Plan::Steps(to_cycle, rounds) => {
                let cycle = (travel(&one, f64::from(rounds)) - travel(&one, 0.0)) / f64::from(rounds);
                let tiles = cycle * TALL / f64::from(to_cycle);
                Pace::Ground { way: (tiles * 256.0).round() as u64, count: to_cycle * rounds }
            }
            Plan::Beats(hold, rounds, after) => {
                let count = beats(one.action.time() / tempo_of(&one), hold, rounds);
                Pace::Clock { hold, count, after }
            }
            Plan::Once(hold, count, _) => Pace::Clock { hold, count, after: After::Stay },
        }
    }

    /// How many steps of the game it takes to go over from one action to another. A blow does not wait, and neither do
    /// legs that have to be off.
    pub(crate) fn passing(&self, was: Action, now: Action) -> u64 {
        if was == now {
            return 0;
        }
        let style = &self.build.usual;
        let time = pass_time(&self.actor(style, was), &self.actor(style, now));
        let most = match now {
            Action::Attack | Action::Hit | Action::Defend | Action::Chop => 0.1,
            _ if was.strides() || now.strides() => 0.25,
            _ => 1.2,
        };
        (time.min(most) * SECOND).round() as u64
    }
}

/// A drawn figure and the pixel of it that stands on the ground.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Drawn {
    pub cell: Cell,
    pub foot: (i32, i32),
}

/// The size of the box that holds every figure of tile size `t`, and the foot in it.
pub fn room(t: i32) -> ((i32, i32), (i32, i32)) {
    let tall = f64::from(t) * TALL;
    let [w, over, under] = ROOM.map(|share| (tall * share).ceil() as i32);
    ((w, over + under), (w / 2, over))
}

/// The figure of a person at tile size `t`, cut to what is drawn of it.
pub fn figure(who: &people::Person, seed: u64, stance: &Stance, t: i32) -> Drawn {
    let ((w, h), foot) = room(t);
    let known = Known::new(who, seed, None);
    let style = &known.build.usual;
    let picture = {
        let (mut one, clock) = known.at(style, stance.now);
        if let Some((was, share)) = stance.from {
            let was = Box::new(known.at(style, was).0);
            one.from = Some(Passing { was, share: f64::from(share) / 16.0 });
        }
        let pitch = if stance.indoors { ROOM_PITCH } else { style.pitch };
        let seen = Seen { yaw: f64::from(stance.turn % 8) * 45.0, pitch };
        let frame = Frame { width: w as usize, height: h as usize, under: (h - foot.1) as usize, tall: f64::from(t) * TALL, close: None };
        PAINTER.with(|painter| paint(&mut painter.borrow_mut(), &[one], clock, &seen, frame))
    };
    let mut cell = Cell::new(w, h);
    if let Some(picture) = picture {
        cell.px = retro::figure(&picture.rgba);
    }
    cut(cell, foot)
}

/// A cell without its empty border, and the foot in it.
fn cut(cell: Cell, (fx, fy): (i32, i32)) -> Drawn {
    let full = |x: i32, y: i32| cell.get(x, y) != art::CLEAR;
    let columns: Vec<i32> = (0..cell.w).filter(|&x| (0..cell.h).any(|y| full(x, y))).collect();
    let rows: Vec<i32> = (0..cell.h).filter(|&y| (0..cell.w).any(|x| full(x, y))).collect();
    let (Some(&x0), Some(&y0)) = (columns.first(), rows.first()) else {
        return Drawn { cell: Cell::new(1, 1), foot: (0, 0) };
    };
    let (x1, y1) = (columns[columns.len() - 1], rows[rows.len() - 1]);
    let mut out = Cell::new(x1 - x0 + 1, y1 - y0 + 1);
    for y in y0..=y1 {
        for x in x0..=x1 {
            out.set(x - x0, y - y0, cell.get(x, y));
        }
    }
    Drawn { cell: out, foot: (fx - x0, fy - y0) }
}

/// What a face and a body show of the mood and the marks of a life.
fn feelings_of(who: &people::Person) -> Feelings {
    let mut feel = Feelings::default();
    match who.mood {
        Mood::Neutral | Mood::Smile => {}
        Mood::Frown => feel.anger = 65.0,
        Mood::Surprise => feel.anxiety = 70.0,
        Mood::Wary => (feel.anxiety, feel.fear) = (35.0, 20.0),
        Mood::Pain => (feel.sadness, feel.tired) = (40.0, 50.0),
        Mood::Fear => feel.fear = 75.0,
        Mood::Sad => feel.sadness = 75.0,
        Mood::Ashamed => feel.shame = 75.0,
        Mood::Tired => feel.tired = 75.0,
    }
    let share = |level: u8| f64::from(level.min(3)) * 25.0;
    feel.hungry = share(who.marks.hollow);
    feel.cold = share(who.marks.flush);
    // one who is unwell drags the feet as a tired one does
    feel.tired = feel.tired.max(share(who.marks.rings)).max(share(who.marks.pallor));
    let open = who.marks.hurts.iter().filter(|h| h.depth > 0 && matches!(h.healing, Healing::Fresh | Healing::Dressed));
    feel.wounds = open
        .map(|h| Wound {
            part: match h.part {
                HurtPart::Brow => WoundPart::Head,
                HurtPart::Cheek | HurtPart::Jaw => WoundPart::Face,
                HurtPart::Arm => WoundPart::Arm,
                HurtPart::Body => WoundPart::Body,
                HurtPart::Leg => WoundPart::Leg,
            },
            right: h.right,
            depth: h.depth.min(3),
        })
        .collect();
    feel
}

fn person_of(who: &people::Person, seed: u64) -> fp::Person {
    let wear = wear(who);
    let line = if who.family == 0 { seed } else { u64::from(who.family) };
    let scarred = who.marks.hurts.iter().any(|h| h.depth > 0 && h.healing == Healing::Scar && matches!(h.part, HurtPart::Brow | HurtPart::Cheek | HurtPart::Jaw));
    let grown = who.age != people::Age::Child;
    fp::Person {
        build: match who.build {
            people::Build::Slight => 0.86,
            people::Build::Average => 1.0,
            people::Build::Stocky => 1.24,
        },
        // as far apart as grown people are on average
        shoulders: if who.woman && grown { 0.90 } else { 1.04 },
        hips: if who.woman && grown { 1.10 } else { 0.96 },
        // the engine sizes a child by its age
        height: match (grown, who.woman) {
            (false, _) => 1.0,
            (true, true) => 0.90 + 0.02 * pick(seed, 23, &[0.0, 1.0, 2.0, 3.0]),
            (true, false) => 0.97 + 0.025 * pick(seed, 23, &[0.0, 1.0, 2.0, 3.0]),
        },
        bust: match who.build {
            _ if !(who.woman && grown) => 0.0,
            people::Build::Slight => 0.5,
            people::Build::Average => 0.7,
            people::Build::Stocky => 0.9,
        },
        waist: if who.woman && grown { 0.86 } else { 1.0 } + if who.build == people::Build::Stocky { 0.08 } else { 0.0 },
        neck: match (grown, who.woman) {
            (false, _) => 0.8,
            (true, true) => 0.84,
            (true, false) => 1.0,
        },
        age: f64::from(who.years.clamp(3, 85)),
        // how far the engine greys the hair; the colour it is given is the one before
        grey: Some([0.0, 0.25, 0.7, 1.0][usize::from(who.grey.min(3))]),
        balding: 0.0,
        gait: pick(seed, 20, &[0.0, 100.0, 200.0, 300.0, 400.0, 500.0, 600.0, 700.0, 800.0, 900.0]) + (seed % 97) as f64,
        bearing: match who.bearing {
            people::Bearing::Plain => fp::Bearing::Plain,
            people::Bearing::Guard => fp::Bearing::Guard,
            people::Bearing::Labourer => fp::Bearing::Labourer,
            people::Bearing::Trader => fp::Bearing::Trader,
            people::Bearing::Scholar => fp::Bearing::Scholar,
            people::Bearing::Proud => fp::Bearing::Proud,
        },
        // a hand is learnt by the years
        skill: (35.0 + 2.0 * (f64::from(who.years) - 16.0)).clamp(20.0, 90.0),
        brows: [1.0, 0.8, 1.35][usize::from(who.brow % 3)],
        // a family has one jaw and one build of cheek
        jawline: if who.woman { pick(line, 24, &[0.82, 0.88, 0.94, 0.98]) } else { pick(line, 24, &[0.98, 1.04, 1.1, 1.16]) },
        chin: 1.0 + 0.2 * f64::from(who.shape.chin.clamp(-2, 2)),
        cheeks: pick(line, 25, &[0.6, 0.9, 1.2, 1.5]),
        cut: cut_of(who.cut),
        hat: hat_of(gear(who)),
        beard: beard_of(who.facial),
        outfit: outfit_of(who),
        over: match wear.over {
            None => fp::Over::None,
            Some(pc::Over::Apron | pc::Over::Smock) => fp::Over::Apron,
            Some(pc::Over::LeatherApron) => fp::Over::LeatherApron,
            Some(pc::Over::Tabard) => fp::Over::Tabard,
            Some(pc::Over::Waistcoat) => fp::Over::Waistcoat,
        },
        weave: match wear.weave {
            pc::Weave::Plain => fp::Weave::Plain,
            pc::Weave::Stripes => fp::Weave::Stripes,
            pc::Weave::Check => fp::Weave::Check,
            pc::Weave::Patches => fp::Weave::Patches,
        },
        eyes: match (who.shape.eye_tilt, who.eyes % 4) {
            (i8::MIN..=-1, _) => fp::Eyes::Drooping,
            (0, 3) => fp::Eyes::Wide,
            (0, _) => fp::Eyes::Round,
            (_, 3) => fp::Eyes::Narrow,
            _ => fp::Eyes::Almond,
        },
        nose: match (who.shape.bridge, who.nose % 2) {
            (2.., _) => fp::Nose::Hooked,
            (i8::MIN..=-2, _) => fp::Nose::Button,
            (_, 1) => fp::Nose::Broad,
            _ => fp::Nose::Straight,
        },
        mouth: match (who.mood, who.shape.lips) {
            (Mood::Smile, _) => fp::Mouth::Smile,
            (Mood::Frown, _) => fp::Mouth::Stern,
            (_, 1..) => fp::Mouth::Full,
            (_, i8::MIN..=-1) => fp::Mouth::Thin,
            _ => fp::Mouth::Plain,
        },
        scar: who.marks.scar > 0 || scarred,
        bandage: who.marks.bandage > 0,
        freckles: who.freckles,
        flush: who.marks.flush > 0,
        carry: if who.carrying { fp::Carry::Sack } else { fp::Carry::None },
        held: match who.held {
            Held::Nothing => fp::Held::None,
            Held::Knife => fp::Held::Knife,
            Held::Spear => fp::Held::Spear,
            Held::Bow => fp::Held::Bow,
        },
        colors: colors_of(who, seed, line, &wear),
    }
}

fn colors_of(who: &people::Person, seed: u64, line: u64, wear: &pc::Wear) -> fp::Colors {
    let plain = fp::Colors::PLAIN;
    let head = hat(who).map_or(plain.cloth, |(_, c)| c.0);
    let skin = color(who.skin_color()).0;
    let over = |of: pc::Over, usual: fp::Rgb| if wear.over == Some(of) { wear.over_color.0 } else { usual };
    fp::Colors {
        skin,
        hair: color(who.own_hair_color()).0,
        eyes: pc::Color::hex(pick(line, 7, &IRIS[who.eyes as usize % 4])).0,
        coat: outfit(who).1 .0,
        trousers: pick(seed, 21, &[plain.trousers, [0x4a, 0x4a, 0x5c], [0x7d, 0x6a, 0x4a]]),
        // Who has no boots goes barefoot.
        boots: if who.barefoot { skin } else { plain.boots },
        leather: over(pc::Over::LeatherApron, plain.leather),
        linen: over(pc::Over::Apron, over(pc::Over::Smock, color(pal::PLASTER).0)),
        trim: color(if who.trim == 0 { pal::PLASTER + 1 } else { who.trim }).0,
        cloth: head,
        wool: head,
        felt: head,
        straw: color(pal::THATCH + 2).0,
        ..plain
    }
}

fn cut_of(of: people::Cut) -> fp::Cut {
    use {fp::Cut as F, people::Cut as C};
    match of {
        C::Buzz => F::Buzz,
        C::Crop => F::Crop,
        C::SidePart => F::SidePart,
        C::Tousled => F::Pixie,
        C::CloseCurls => F::CloseCurls,
        C::Curls => F::Curls,
        C::Bowl => F::Bowl,
        C::ShavedSides => F::Undercut,
        C::Long => F::Long,
        C::Waves => F::Waves,
        C::Ringlets => F::Ringlets,
        C::CentrePart => F::CentrePart,
        C::HalfUp => F::HalfUp,
        C::Bob => F::Bob,
        C::Ponytail => F::Ponytail,
        C::HighTail => F::HighTail,
        C::Braid => F::Braid,
        C::TwinBraids => F::TwinBraids,
        C::Crown => F::Crown,
        C::LowBun => F::LowBun,
        C::Bun => F::Bun,
        C::Receding => F::Receding,
        C::Tonsure => F::Tonsure,
        C::Forelock => F::Forelock,
        C::Shaved => F::Shaved,
    }
}

fn hat_of(of: Gear) -> fp::Hat {
    match of {
        Gear::None => fp::Hat::None,
        Gear::Coif => fp::Hat::Coif,
        Gear::Kerchief => fp::Hat::Kerchief,
        Gear::Headscarf => fp::Hat::Headscarf,
        Gear::Hood => fp::Hat::Hood,
        Gear::FeltCap => fp::Hat::FeltCap,
        Gear::Beret => fp::Hat::Beret,
        Gear::Brimmed => fp::Hat::Brimmed,
        Gear::Straw => fp::Hat::Straw,
        Gear::Helmet => fp::Hat::Helmet,
    }
}

fn beard_of(of: people::FacialHair) -> fp::Beard {
    use people::FacialHair as F;
    match of {
        F::None => fp::Beard::None,
        F::Stubble => fp::Beard::Stubble,
        F::Beard => fp::Beard::Full,
        F::Moustache => fp::Beard::Moustache,
        F::LongMoustache => fp::Beard::LongMoustache,
        F::Sideburns => fp::Beard::Sideburns,
        F::Goatee => fp::Beard::Goatee,
        F::Trimmed => fp::Beard::Trimmed,
        F::LongBeard => fp::Beard::Long,
        F::BraidedBeard => fp::Beard::Braided,
    }
}

/// The garment; armour is worn in its place.
fn outfit_of(who: &people::Person) -> fp::Outfit {
    match (who.body, who.garment) {
        (BodyWear::Mail, _) => fp::Outfit::Mail,
        (BodyWear::Jerkin, _) => fp::Outfit::Jerkin,
        (_, Garment::Shirt | Garment::Tunic) => fp::Outfit::Tunic,
        (_, Garment::LacedShirt) => fp::Outfit::LacedShirt,
        (_, Garment::Kaftan) => fp::Outfit::Kaftan,
        (_, Garment::Gown) => fp::Outfit::Gown,
        (_, Garment::Robe) => fp::Outfit::Robe,
        (_, Garment::FurCoat) => fp::Outfit::FurCoat,
    }
}

#[cfg(test)]
mod person_tests {
    use super::*;
    use art::people::{Age, Person};

    fn grown(woman: bool, seed: u64) -> Person {
        Person { woman, age: Age::Adult, years: 30, ..Person::from_seed(seed) }
    }

    #[test]
    fn a_woman_is_shorter_and_narrower_in_the_shoulders_than_a_man() {
        for seed in 0..40 {
            let (woman, man) = (person_of(&grown(true, seed), seed), person_of(&grown(false, seed), seed));
            assert!(woman.height < man.height && woman.shoulders < man.shoulders, "{seed}");
        }
    }

    #[test]
    fn grey_hair_is_greyed_once() {
        let who = Person { grey: 2, hair: 1, ..grown(false, 5) };
        let made = person_of(&who, 5);
        assert_eq!(made.grey, Some(0.7));
        assert_eq!(made.colors.hair, color(who.own_hair_color()).0);
        assert_ne!(made.colors.hair, color(who.hair_color()).0);
    }

    #[test]
    fn one_family_has_one_jaw() {
        for woman in [false, true] {
            let jaw = |seed| person_of(&Person { family: 7, ..grown(woman, seed) }, seed).jawline;
            assert!((2..20).all(|seed| jaw(seed) == jaw(1)));
        }
    }
}
