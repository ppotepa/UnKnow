//! People: the one description that every picture of a person is drawn from, on the street and on the card (the `faces`
//! crate draws both).

pub mod equip;
pub mod kinds;

pub use kinds::{Cut, Dirt, Garment, Gear, Healing, Hurt, HurtKind, HurtPart, Marks, Shape};

use crate::cell::Dice;
use present::palette as p;

/// How broad a person is built.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Build {
    Slight,
    Average,
    Stocky,
}

/// A person's age band.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Age {
    Child,
    Adult,
    Old,
}

/// The pattern of the cloth over the garment's colour.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Pattern {
    #[default]
    Plain,
    Stripes,
    Patches,
    Check,
}

/// Facial hair.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum FacialHair {
    #[default]
    None,
    Stubble,
    Beard,
    Moustache,
    /// A moustache whose ends hang to the jaw.
    LongMoustache,
    /// Hair before the ears down to the jaw.
    Sideburns,
    /// A chin beard with a moustache.
    Goatee,
    /// A beard cut close along the jaw.
    Trimmed,
    /// A beard down to the chest.
    LongBeard,
    /// A long beard with its end in a plait.
    BraidedBeard,
}

/// What is worn over the body for a trade: a plain garment, or one of the working ones.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Outfit {
    #[default]
    Plain,
    Apron,
    StrawHat,
    Hood,
    Tabard,
    Smock,
    LeatherApron,
    /// Two open fronts over the garment.
    Waistcoat,
}

/// What is held in the hand.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Held {
    Nothing,
    Spear,
    Knife,
    Bow,
}

/// What is worn over the garment.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BodyWear {
    Nothing,
    Jerkin,
    Mail,
}

/// What is worn besides the garment and armour.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Accessory {
    Nothing,
    /// A pouch on a strap or the belt.
    Pouch,
    Scarf,
    /// A tailor's tape round the neck.
    Tape,
    /// A chain of office.
    Chain,
}

/// What a face shows: the expression of the person's feelings, drawn by the expression layer (brows and
/// mouth) and by the eyes of the face layer. The game maps its own expressions onto these.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Mood {
    /// Calm and flat.
    #[default]
    Neutral,
    /// Corners of the mouth up, at ease.
    Smile,
    /// Brows down toward the nose, corners of the mouth down.
    Frown,
    /// Brows up, mouth open: alarm or surprise.
    Surprise,
    /// One brow up, the mouth to one side.
    Wary,
    /// Eyes half shut, teeth set.
    Pain,
    /// Eyes wide, brows up and together.
    Fear,
    /// Inner brows up, corners of the mouth down.
    Sad,
    /// Eyes down, head low.
    Ashamed,
    /// Lids heavy, the mouth slack.
    Tired,
}

/// What a person is doing, as the figure shows it. The game picks the action from the person's real state.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Action {
    /// Standing.
    #[default]
    Idle,
    /// A walk: the legs stride and the arms swing.
    Walk,
    /// A run: a wider stride, the arms bent and pumping.
    Run,
    /// Speaking: the mouth opens and shuts and the near hand gestures.
    Talk,
    /// Listening: a nod of the head (the facing is turned to the speaker by the game).
    Listen,
    /// A smith's or builder's work: a hammer raised and brought down.
    Hammer,
    /// A farmer's work: a hoe lifted and driven in.
    Dig,
    /// Work at a counter, hearth or bench: the hands at chest height, moving by turns.
    Tend,
    /// Serving behind a counter: the hands on its top, wiping it, setting things down and handing them over.
    Serve,
    /// A carpenter's work: a saw drawn through a plank.
    Saw,
    /// A tailor's work: a needle drawn through cloth.
    Sew,
    /// An axe swung at a tree.
    Chop,
    /// A blow struck: the weapon drawn back, thrust forward and brought home.
    Attack,
    /// A guard: the weapon across before the body.
    Defend,
    /// A blow taken: the head thrown back, the arms flung out, the mouth open.
    Hit,
    /// Dazed: the head hangs and rolls, the arms dangle.
    Stunned,
    /// Asleep: lying down, the eyes shut, the chest rising and falling.
    Sleep,
    /// Dead: lying down still, the arms flung out.
    Death,
}

/// Every action, each at the place its own number says: a pose is kept by that number.
pub const ACTIONS: [Action; 18] = [Action::Idle, Action::Walk, Action::Run, Action::Talk, Action::Listen, Action::Hammer, Action::Dig, Action::Tend, Action::Serve, Action::Saw, Action::Sew, Action::Chop, Action::Attack, Action::Defend, Action::Hit, Action::Stunned, Action::Sleep, Action::Death];
const _: () = {
    let mut n = 0;
    while n < ACTIONS.len() {
        assert!(ACTIONS[n] as usize == n, "an action is not at its own place in ACTIONS");
        n += 1;
    }
};

impl Action {
    /// The name of an action, lower case.
    pub fn name(self) -> &'static str {
        match self {
            Action::Idle => "idle",
            Action::Walk => "walk",
            Action::Run => "run",
            Action::Talk => "talk",
            Action::Listen => "listen",
            Action::Hammer => "hammer",
            Action::Dig => "dig",
            Action::Tend => "tend",
            Action::Serve => "serve",
            Action::Saw => "saw",
            Action::Sew => "sew",
            Action::Chop => "chop",
            Action::Attack => "attack",
            Action::Defend => "defend",
            Action::Hit => "hit",
            Action::Stunned => "stunned",
            Action::Sleep => "sleep",
            Action::Death => "death",
        }
    }

    /// The action whose name this is.
    pub fn named(name: &str) -> Option<Action> {
        ACTIONS.into_iter().find(|a| a.name() == name)
    }

    /// Whether the legs move: a walk or a run.
    pub fn strides(self) -> bool {
        matches!(self, Action::Walk | Action::Run)
    }

    /// Whether the body lies on the ground: asleep or dead.
    pub fn lying(self) -> bool {
        matches!(self, Action::Sleep | Action::Death)
    }
}

/// How a person carries themselves and moves, from what they do in life. Age, build, feelings and wounds come on top of it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Bearing {
    #[default]
    Plain,
    /// Upright and even, with long steps.
    Guard,
    /// Heavy, the feet apart, the arms swinging.
    Labourer,
    /// Brisk and springy.
    Trader,
    /// Short steps, the eyes on the ground, the arms still.
    Scholar,
    /// Slow, the chest out.
    Proud,
}

/// Everything that decides how one person looks.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Person {
    pub build: Build,
    pub age: Age,
    /// A woman's face, cuts and garments.
    pub woman: bool,
    /// The age itself, which the portraits go by.
    pub years: u8,
    /// Skin tone, 0 to 3.
    pub skin: u8,
    pub cut: Cut,
    /// Hair colour, 0 to 7; 8 to 11 is a colour of `HAIR_AGE`.
    pub hair: u8,
    /// How far age has greyed the hair: 0 not at all, 1 at the temples, 2 grey, 3 white.
    pub grey: u8,
    pub garment: Garment,
    /// Cloth colour, 0 to 7.
    pub cloth: u8,
    pub held: Held,
    pub gear: Gear,
    /// Colour of a hat or hood, 0 to 7.
    pub head_color: u8,
    pub body: BodyWear,
    pub accessory: Accessory,
    /// The expression now. The game sets it from the person's feelings; a person made from a seed is calm.
    pub mood: Mood,
    /// The person carries a load on the back, whatever else they do.
    pub carrying: bool,
    /// Brow shape, 0 to 2: flat, arched, heavy.
    pub brow: u8,
    /// Nose shape, 0 to 3.
    pub nose: u8,
    /// Iris colour, 0 to 3.
    pub eyes: u8,
    /// Freckles across the cheeks.
    pub freckles: bool,
    /// Scars, wounds, health and dirt.
    pub marks: Marks,
    pub shape: Shape,
    /// What the family shares: people with the same number have the nose, the brows and the jaw alike. 0 is none.
    pub family: u32,
    /// Lines in the skin: 0 none, 1 on the brow, 2 also on the cheeks.
    pub wrinkles: u8,
    /// The trim of the garment's hem and collar: a palette index from `p::TRIM` to `p::TRIM + 7`, or 0 for none.
    pub trim: u8,
    /// The pattern of the cloth.
    pub pattern: Pattern,
    pub facial: FacialHair,
    /// What is worn over the body for the person's trade.
    pub outfit: Outfit,
    /// Bare feet, with no boots: a person without much to their name.
    pub barefoot: bool,
    pub bearing: Bearing,
}

impl Person {
    /// A person made entirely from a seed.
    pub fn from_seed(seed: u64) -> Person {
        let mut d = Dice::new(seed, 40);
        let age = d.pick(&[Age::Child, Age::Adult, Age::Adult, Age::Adult, Age::Adult, Age::Old]);
        let garment = d.pick(&[Garment::Tunic, Garment::Tunic, Garment::Kaftan, Garment::Gown, Garment::Gown, Garment::Robe]);
        let woman = garment == Garment::Gown;
        let hair = match age {
            Age::Old => 6 + d.below(2) as u8,
            _ => d.below(6) as u8,
        };
        let adult = age != Age::Child;
        let mut who = Person {
            build: d.pick(&[Build::Slight, Build::Average, Build::Average, Build::Stocky]),
            age,
            woman,
            years: [8, 32, 68][age as usize],
            skin: d.below(4) as u8,
            cut: d.pick(&[Cut::Shaved, Cut::Crop, Cut::Crop, Cut::Long, Cut::Ponytail, Cut::Curls]),
            hair,
            grey: 0,
            facial: if adult && !woman && d.chance(2, 5) { FacialHair::Beard } else { FacialHair::None },
            garment,
            cloth: d.below(8) as u8,
            held: if adult { d.pick(&[Held::Nothing, Held::Nothing, Held::Spear, Held::Knife, Held::Bow]) } else { Held::Nothing },
            gear: d.pick(&[Gear::None, Gear::None, Gear::FeltCap, Gear::Helmet, Gear::Hood]),
            head_color: d.below(8) as u8,
            body: if adult { d.pick(&[BodyWear::Nothing, BodyWear::Nothing, BodyWear::Jerkin, BodyWear::Mail]) } else { BodyWear::Nothing },
            accessory: d.pick(&[Accessory::Nothing, Accessory::Nothing, Accessory::Nothing, Accessory::Pouch, Accessory::Scarf]),
            mood: Mood::Neutral,
            carrying: false,
            brow: 0,
            nose: 0,
            eyes: 0,
            freckles: false,
            marks: Marks::default(),
            shape: Shape::default(),
            family: 0,
            wrinkles: 0,
            trim: 0,
            pattern: Pattern::Plain,
            outfit: Outfit::Plain,
            barefoot: false,
            bearing: Bearing::Plain,
        };
        // The features and the working clothes come from their own draws, so the parts above keep theirs.
        let mut f = Dice::new(seed, 42);
        who.brow = f.below(3) as u8;
        who.nose = f.below(4) as u8;
        who.eyes = f.below(4) as u8;
        who.freckles = f.chance(1, 4);
        who.marks.scar = if f.chance(1, 8) { 2 } else { 0 };
        who.wrinkles = if age == Age::Old { 2 } else { 0 };
        who.trim = p::TRIM + f.below(8) as u8;
        who.pattern = f.pick(&[Pattern::Plain, Pattern::Plain, Pattern::Stripes, Pattern::Patches, Pattern::Check]);
        if adult && !woman && who.facial == FacialHair::None && f.chance(1, 3) {
            who.facial = f.pick(&[FacialHair::Stubble, FacialHair::Moustache]);
        }
        who.outfit = f.pick(&[Outfit::Plain, Outfit::Plain, Outfit::Plain, Outfit::Apron, Outfit::Tabard, Outfit::Smock]);
        who
    }

    /// The same person holding what the game's item is, when it is something held.
    pub fn holding(mut self, item: world::items::Item) -> Person {
        use world::items::Item;
        match item {
            Item::Knife => self.held = Held::Knife,
            Item::Spear => self.held = Held::Spear,
            Item::Bow => self.held = Held::Bow,
            Item::Jerkin => self.body = BodyWear::Jerkin,
            _ => {}
        }
        self
    }

    /// Skin colour.
    pub fn skin_color(&self) -> u8 {
        p::SKIN + self.skin.min(3)
    }

    /// A darker skin colour for shade.
    pub fn skin_shade(&self) -> u8 {
        if self.skin >= 3 {
            p::TRUNK
        } else {
            p::SKIN + self.skin + 1
        }
    }

    /// Hair colour, that of age when most of the hair has greyed.
    pub fn hair_color(&self) -> u8 {
        match self.grey {
            0 | 1 => self.own_hair_color(),
            2 => p::HAIR_AGE,
            _ => p::HAIR + 7,
        }
    }

    /// The hair's colour before it greyed.
    pub fn own_hair_color(&self) -> u8 {
        if self.hair >= 8 {
            p::HAIR_AGE + (self.hair - 8).min(3)
        } else {
            p::HAIR + self.hair.min(7)
        }
    }

    /// Cloth colour.
    pub fn cloth_color(&self) -> u8 {
        p::CLOTH + self.cloth.min(7)
    }

    /// Darker cloth colour.
    pub fn cloth_shade(&self) -> u8 {
        p::CLOTH_DARK + self.cloth.min(7)
    }
}
