//! People: one description, drawn as a figure in the world (four facings, a walk) and as a portrait.
//! Both are built from the same layers (see `layers`): skin, face, hair, clothing, armour, headwear,
//! accessories and the item held. Each layer comes from the description, so a change of one value
//! changes that layer on both pictures.

pub mod equip;
pub mod figure;
pub mod head;
pub mod layers;
pub mod portrait;
pub mod torso;

use crate::cell::{Cell, Dice};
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

/// How the hair is worn.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HairStyle {
    Bald,
    Short,
    Long,
    Tied,
    Curly,
}

/// The kind of garment worn on the body.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Clothing {
    Tunic,
    Coat,
    Dress,
    Robe,
}

/// What is held in the hand.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Held {
    Nothing,
    Axe,
    Spear,
    Knife,
    Bow,
    Basket,
}

/// What is worn on the head.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HeadWear {
    Bare,
    Hat,
    Helmet,
    Hood,
}

/// What is worn over the garment.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BodyWear {
    Nothing,
    Jerkin,
    Mail,
}

/// What is worn besides the garment and armour: nothing, a belt pouch, a scarf.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Accessory {
    Nothing,
    Pouch,
    Scarf,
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
}

/// What a person is doing, as the figure shows it. A figure has four frames of each action (`step`
/// 0 to 3 in `figure`); the game picks the action from the person's real state and the frame from
/// its clock. `Idle` is a stand with the breath and the blink.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Action {
    /// Standing; the breath and the blink are the game's flags.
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
    /// An axe swung at a tree.
    Chop,
    /// A blow struck: the weapon drawn back, thrust forward and brought home.
    Attack,
    /// A guard: both arms up before the chest.
    Defend,
    /// A blow taken: the head thrown back, the arms flung out, the mouth open.
    Hit,
    /// Dazed: the head hangs and sways, the arms dangle, stars go round the head.
    Stunned,
    /// Asleep: lying down, the eyes shut, the chest rising and falling.
    Sleep,
    /// Dead: lying down still, the arms flung out.
    Death,
}

/// Every action, in the order of the studio's sheet.
pub const ACTIONS: [Action; 15] = [Action::Idle, Action::Walk, Action::Run, Action::Talk, Action::Listen, Action::Hammer, Action::Dig, Action::Tend, Action::Chop, Action::Attack, Action::Defend, Action::Hit, Action::Stunned, Action::Sleep, Action::Death];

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

/// Which way a figure faces.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Facing {
    Down,
    Up,
    Left,
    Right,
}

/// The four facings.
pub const FACINGS: [Facing; 4] = [Facing::Down, Facing::Up, Facing::Left, Facing::Right];

/// Everything that decides how one person looks.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Person {
    pub build: Build,
    pub age: Age,
    /// Skin tone, 0 to 3.
    pub skin: u8,
    pub hair_style: HairStyle,
    /// Hair colour, 0 to 7.
    pub hair: u8,
    pub beard: bool,
    pub clothing: Clothing,
    /// Cloth colour, 0 to 7.
    pub cloth: u8,
    pub held: Held,
    pub head: HeadWear,
    /// Colour of a hat or hood, 0 to 7.
    pub head_color: u8,
    pub body: BodyWear,
    pub accessory: Accessory,
    /// The expression now. The game sets it from the person's feelings; a person made from a seed is calm.
    pub mood: Mood,
    /// The eyes are shut in this picture (a blink).
    pub blink: bool,
    /// The upper body is a pixel higher in this picture (a breath), for a standing figure.
    pub breath: bool,
    /// What the person is doing now; the frame of it is the `step` of `figure`.
    pub action: Action,
    /// The person carries a load in both arms (a pile held at the chest), whatever else they do.
    pub carrying: bool,
}

impl Person {
    /// A person made entirely from a seed.
    pub fn from_seed(seed: u64) -> Person {
        let mut d = Dice::new(seed, 40);
        let age = d.pick(&[Age::Child, Age::Adult, Age::Adult, Age::Adult, Age::Adult, Age::Old]);
        let clothing = d.pick(&[Clothing::Tunic, Clothing::Tunic, Clothing::Coat, Clothing::Dress, Clothing::Dress, Clothing::Robe]);
        let hair = match age {
            Age::Old => 6 + d.below(2) as u8,
            _ => d.below(6) as u8,
        };
        let adult = age != Age::Child;
        Person {
            build: d.pick(&[Build::Slight, Build::Average, Build::Average, Build::Stocky]),
            age,
            skin: d.below(4) as u8,
            hair_style: d.pick(&[HairStyle::Bald, HairStyle::Short, HairStyle::Short, HairStyle::Long, HairStyle::Tied, HairStyle::Curly]),
            hair,
            beard: adult && matches!(clothing, Clothing::Tunic | Clothing::Coat | Clothing::Robe) && d.chance(2, 5),
            clothing,
            cloth: d.below(8) as u8,
            held: if adult { d.pick(&[Held::Nothing, Held::Nothing, Held::Axe, Held::Spear, Held::Knife, Held::Bow, Held::Basket]) } else { Held::Nothing },
            head: d.pick(&[HeadWear::Bare, HeadWear::Bare, HeadWear::Hat, HeadWear::Helmet, HeadWear::Hood]),
            head_color: d.below(8) as u8,
            body: if adult { d.pick(&[BodyWear::Nothing, BodyWear::Nothing, BodyWear::Jerkin, BodyWear::Mail]) } else { BodyWear::Nothing },
            accessory: d.pick(&[Accessory::Nothing, Accessory::Nothing, Accessory::Nothing, Accessory::Pouch, Accessory::Scarf]),
            mood: Mood::Neutral,
            blink: false,
            breath: false,
            action: Action::Walk,
            carrying: false,
        }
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

    /// Hair colour.
    pub fn hair_color(&self) -> u8 {
        p::HAIR + self.hair.min(7)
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

/// The pixel size of a figure's cell for a native tile size: one tile wide, one and a half high.
pub fn figure_size(size: i32) -> (i32, i32) {
    (size, size * 3 / 2)
}

/// The pixel row of a figure's cell where the feet stand, for a native tile size: a game that puts
/// the middle of the feet at (x, y) draws the cell with its top left at (x - size / 2, y - foot_row(size)).
pub fn foot_row(size: i32) -> i32 {
    figure::foot_row(figure_size(size).1)
}

/// The figure of a person in the world.
pub fn figure(person: &Person, facing: Facing, step: u8, seed: u64, size: i32) -> Cell {
    figure::draw(person, facing, step, seed, size)
}

/// The mark of a shadow's pixels in the cell `shadow` returns.
pub const SHADOW_MARK: u8 = 1;

/// The shadow of a standing figure of this size, in the figure's cell: the pixels to darken on the
/// ground under the feet (`SHADOW_MARK`), none of them the figure's.
pub fn shadow(person: &Person, size: i32) -> Cell {
    figure::shadow(person, size)
}

/// The portrait of a person, `size` pixels square.
pub fn portrait(person: &Person, seed: u64, size: i32) -> Cell {
    portrait::draw(person, seed, size)
}
