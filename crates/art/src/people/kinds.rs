//! The fine choices of a person's look: the exact cut, headgear and garment, the marks of their life and the shape of
//! their face. The street figure draws the broad kinds (`HairStyle`, `HeadWear`, `Clothing`) and as much of these as its
//! size allows; the portraits draw all of them.

use super::{Clothing, HairStyle, HeadWear};

/// The exact cut. Each belongs to one `HairStyle`, which the figure and the words for a stranger go by.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Cut {
    Buzz,
    #[default]
    Crop,
    SidePart,
    Tousled,
    CloseCurls,
    Curls,
    Bowl,
    ShavedSides,
    Long,
    Waves,
    Ringlets,
    CentrePart,
    HalfUp,
    Bob,
    Ponytail,
    HighTail,
    Braid,
    TwinBraids,
    /// A plait laid round the head.
    Crown,
    LowBun,
    Bun,
    Receding,
    /// Bare on the top, a wreath of hair round it.
    Tonsure,
    /// Bare but for a lock in front and short sides.
    Forelock,
    Shaved,
}

impl Cut {
    pub fn style(self) -> HairStyle {
        match self {
            Cut::Buzz | Cut::Crop | Cut::SidePart | Cut::Tousled => HairStyle::Short,
            Cut::CloseCurls | Cut::Curls => HairStyle::Curly,
            Cut::Bowl => HairStyle::LongFringe,
            Cut::ShavedSides => HairStyle::ShavedSides,
            Cut::Long | Cut::Waves | Cut::Ringlets | Cut::CentrePart | Cut::HalfUp | Cut::Bob => HairStyle::Long,
            Cut::Ponytail | Cut::HighTail => HairStyle::Tied,
            Cut::Braid | Cut::TwinBraids => HairStyle::Braid,
            Cut::Crown | Cut::LowBun | Cut::Bun => HairStyle::Bun,
            Cut::Receding | Cut::Tonsure | Cut::Forelock => HairStyle::Receding,
            Cut::Shaved => HairStyle::Bald,
        }
    }

    /// The plainest cut of a style, for a person described by the style alone.
    pub fn of(style: HairStyle) -> Cut {
        match style {
            HairStyle::Bald => Cut::Shaved,
            HairStyle::Short => Cut::Crop,
            HairStyle::Long => Cut::Long,
            HairStyle::Tied => Cut::Ponytail,
            HairStyle::Curly => Cut::Curls,
            HairStyle::Braid => Cut::Braid,
            HairStyle::Bun => Cut::Bun,
            HairStyle::Receding => Cut::Receding,
            HairStyle::LongFringe => Cut::Bowl,
            HairStyle::ShavedSides => Cut::ShavedSides,
        }
    }
}

/// The exact headgear. Each belongs to one `HeadWear`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Gear {
    #[default]
    None,
    /// Close white linen over the ears, tied under the chin.
    Coif,
    /// A cloth over the hair, knotted at the nape.
    Kerchief,
    /// A cloth over hair and ears, knotted under the chin.
    Headscarf,
    Hood,
    /// A tall soft cap with a turned-up edge.
    FeltCap,
    Beret,
    /// A broad round brim and a low crown.
    Brimmed,
    Straw,
    /// A round steel cap with a nose guard.
    Helmet,
}

impl Gear {
    pub fn wear(self) -> HeadWear {
        match self {
            Gear::None => HeadWear::Bare,
            Gear::Hood | Gear::Headscarf => HeadWear::Hood,
            Gear::Helmet => HeadWear::Helmet,
            Gear::Coif | Gear::Kerchief | Gear::FeltCap | Gear::Beret | Gear::Brimmed | Gear::Straw => HeadWear::Hat,
        }
    }

    /// The plainest gear of a kind.
    pub fn of(wear: HeadWear) -> Gear {
        match wear {
            HeadWear::Bare => Gear::None,
            HeadWear::Hat => Gear::FeltCap,
            HeadWear::Helmet => Gear::Helmet,
            HeadWear::Hood => Gear::Hood,
        }
    }
}

/// The exact garment. Each belongs to one `Clothing`; a jerkin or mail worn over it is `BodyWear`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Garment {
    /// A plain round-necked shirt.
    #[default]
    Shirt,
    /// A slit neck with a border.
    Tunic,
    LacedShirt,
    /// Closed down the middle with clasps, a standing collar.
    Kaftan,
    /// A low wide neck over a shift.
    Gown,
    /// Loose folds crossed in front.
    Robe,
    /// A cloak with a broad fur collar.
    FurCoat,
}

impl Garment {
    pub fn clothing(self) -> Clothing {
        match self {
            Garment::Shirt | Garment::Tunic | Garment::LacedShirt => Clothing::Tunic,
            Garment::Kaftan | Garment::FurCoat => Clothing::Coat,
            Garment::Gown => Clothing::Dress,
            Garment::Robe => Clothing::Robe,
        }
    }

    /// The plainest garment of a kind.
    pub fn of(clothing: Clothing) -> Garment {
        match clothing {
            Clothing::Tunic => Garment::Tunic,
            Clothing::Coat => Garment::Kaftan,
            Clothing::Dress => Garment::Gown,
            Clothing::Robe => Garment::Robe,
        }
    }
}

/// What a trade leaves on the hands and the face.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Dirt {
    #[default]
    Soot,
    Flour,
    Clay,
    Sawdust,
    Ink,
    Soil,
}

/// What made a hurt.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum HurtKind {
    Bruise,
    #[default]
    Cut,
    /// A tusk's tear.
    Gore,
}

/// Where a hurt sits. A portrait shows the first three and, as a sling, an arm that is dressed.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum HurtPart {
    #[default]
    Brow,
    Cheek,
    Jaw,
    Arm,
    Body,
    Leg,
}

/// How far a hurt has healed.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Healing {
    #[default]
    Fresh,
    Dressed,
    Scab,
    Fading,
    Scar,
}

/// One hurt; none when `depth` is 0.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Hurt {
    pub kind: HurtKind,
    pub part: HurtPart,
    /// On the person's right side: the left of a picture seen from the front.
    pub right: bool,
    /// 1 light, 2 middling, 3 heavy.
    pub depth: u8,
    pub healing: Healing,
}

/// The marks of a person's life. Each is 0 (none) to 3 (plain to see).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Marks {
    /// A pale scar down one cheek.
    pub scar: u8,
    /// A bandage round the head: the person is hurt.
    pub bandage: u8,
    pub bruise: u8,
    pub pallor: u8,
    /// Dark rings under the eyes.
    pub rings: u8,
    /// Hollow cheeks of hunger.
    pub hollow: u8,
    /// Cheeks and nose red with cold.
    pub flush: u8,
    pub wet: u8,
    pub dirt: u8,
    pub dirt_kind: Dirt,
    /// The hurts to be seen, the worst first.
    pub hurts: [Hurt; 3],
}

/// Fine choices of the features, each -2 to 2 with 0 in the middle.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Shape {
    /// The nose from snub to hooked.
    pub bridge: i8,
    /// The lips from thin to full.
    pub lips: i8,
    /// The outer corners of the eyes from low to high.
    pub eye_tilt: i8,
    /// The chin from round to pointed.
    pub chin: i8,
    /// The ears from close to the head to standing out.
    pub ears: i8,
}
